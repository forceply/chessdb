//! Independent native-key and payload interoperability.
use chessdb::{GameId, query::*};
use chessdb_exec::query::{ExplorerCollector, ExplorerOutput, PageCollector, RankedPage};

struct Year(Option<u32>);
impl MetadataView for Year {
    fn text(&self, _: TextField) -> Fact<&str> {
        Fact::Missing
    }
    fn number(&self, field: NumberField) -> Fact<u32> {
        assert_eq!(field, NumberField::Year);
        self.0.map_or(Fact::Missing, Fact::Value)
    }
}

#[test]
fn native_keys_preserve_payload_ties_missing_and_continuation() {
    let q = Query::new(Expr::True).with_sort(Sort::YearDescending);
    let snapshot = Snapshot {
        source: [12; 16],
        generation: 7,
    };
    let records = [(4, None), (3, Some(2025)), (2, Some(2025)), (1, Some(1999))];
    let first = PageRequest::new(2).unwrap().with_total();
    let collect = |req: &PageRequest| {
        let mut p = RankedPage::new(snapshot, &q, req, None).unwrap();
        let mut ids = PageCollector::new(snapshot, &q, req).unwrap();
        for (id, year) in records {
            let id = GameId(id);
            let view = Year(year);
            p.push_ranked(q.sort().key(id, &view).unwrap(), (id, year))
                .unwrap();
            ids.push(id, &view).unwrap();
        }
        let result = p.finish().unwrap();
        assert_eq!(result.0, ids.finish().unwrap());
        result
    };
    let (page, payloads) = collect(&first);
    assert_eq!(page.ids, [GameId(2), GameId(3)]);
    assert_eq!(payloads, [(GameId(2), Some(2025)), (GameId(3), Some(2025))]);
    assert_eq!(page.exact_total, Some(4));
    let cursor = page.next.unwrap();
    assert_eq!(
        Cursor::decode(&cursor.encode().unwrap(), snapshot, &q, None).unwrap(),
        cursor
    );
    let next = first.after(cursor);
    let (page, payloads) = collect(&next);
    assert_eq!(page.ids, [GameId(1), GameId(4)]);
    assert_eq!(payloads, [(GameId(1), Some(1999)), (GameId(4), None)]);
    assert_eq!(page.exact_total, Some(4));
    assert!(page.next.is_none());
    assert!(matches!(
        RankedPage::<()>::new(snapshot, &Query::new(Expr::True), &next, None),
        Err(QueryError::CursorQueryMismatch)
    ));
}

#[test]
fn count_only_never_projects_rank_metadata() {
    struct NoFields;
    impl MetadataView for NoFields {
        fn text(&self, _: TextField) -> Fact<&str> {
            panic!("unexpected text projection")
        }
        fn number(&self, _: NumberField) -> Fact<u32> {
            panic!("unexpected numeric projection")
        }
    }
    let q = Query::new(Expr::True).with_sort(Sort::StrongestDescending);
    let snapshot = Snapshot {
        source: [0; 16],
        generation: 0,
    };
    let request = PageRequest::count_only();
    let mut collector = PageCollector::new(snapshot, &q, &request).unwrap();
    for id in [0, 19, u64::MAX] {
        collector.push(GameId(id), &NoFields).unwrap();
    }
    assert_eq!(
        collector.finish().unwrap(),
        Page {
            ids: Vec::new(),
            next: None,
            exact_total: Some(3)
        }
    );
}

#[test]
fn explorer_count_only_does_not_read_rank_or_score_facts() {
    struct Caps;
    impl Capabilities for Caps {
        fn field(&self, _: Field) -> bool {
            true
        }
        fn eligibility(&self, _: Eligibility) -> bool {
            true
        }
        fn sort(&self, _: Sort) -> bool {
            true
        }
        fn projection(&self, p: Projection) -> bool {
            p == Projection::Ids
        }
    }
    struct NoFields;
    impl MetadataView for NoFields {
        fn text(&self, _: TextField) -> Fact<&str> {
            panic!("unexpected text")
        }
        fn number(&self, _: NumberField) -> Fact<u32> {
            panic!("unexpected number")
        }
        fn score(&self) -> Fact<Score> {
            panic!("unexpected score")
        }
    }
    let q = Query::new(Expr::True).with_sort(Sort::StrongestDescending);
    let snapshot = Snapshot {
        source: [0; 16],
        generation: 0,
    };
    let request = PageRequest::count_only();
    let target = ExactPosition::from_board(&gigachess::Board::startpos());
    let mut c =
        ExplorerCollector::new_mode(snapshot, &q, &target, &request, &Caps, ExplorerOutput::Rows)
            .unwrap();
    for id in [0, 19, u64::MAX] {
        c.push(GameId(id), 513, None, &NoFields).unwrap();
    }
    let page = c.finish().unwrap();
    assert_eq!(page.total, 3);
    assert_eq!(page.page.exact_total, Some(3));
    assert!(page.rows.is_empty() && page.continuations.is_empty());
}

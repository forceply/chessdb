use chessdb::{
    GameId,
    annotation::{Criterion, Inventory, Predicate, Scope},
    query::{self as q, Cancellation, Capabilities, PageRequest, Query, QueryPages, SortKey},
    read::{Consistency, Database, DriverDescriptor, ErrorKind, Session},
    record::{Cancel, Error},
};
use chessdb_conformance::{GoldenAnnotationOutcome, GoldenAnnotationQuery, check_annotation_query};

// A deliberately scripted fixture tests the checker, not native annotation
// decoding. Expected memberships below are manually specified.
struct Fixture {
    rows: Vec<(Query, Option<Vec<GameId>>)>,
    wrong_total: bool,
    ignore_cancel: bool,
}
struct Reader<'a>(&'a Fixture);
struct Caps;
impl Capabilities for Caps {
    fn field(&self, _: q::Field) -> bool {
        true
    }
    fn eligibility(&self, _: q::Eligibility) -> bool {
        true
    }
    fn sort(&self, _: q::Sort) -> bool {
        true
    }
}
impl Session for Reader<'_> {
    type Error = Error;
    fn profiles(&self) -> &[chessdb::profile::SupportedProfile] {
        &[]
    }
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("golden.annotation", "Golden annotation")
    }
    fn snapshot(&self) -> q::Snapshot {
        q::Snapshot {
            source: [9; 16],
            generation: 3,
        }
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableSnapshot
    }
}
impl Database for Fixture {
    type Error = Error;
    type Session<'a> = Reader<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        f: impl FnOnce(&Reader<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        cancel.check()?;
        f(&Reader(self))
    }
}
impl QueryPages for Reader<'_> {
    fn capabilities(&self) -> impl Capabilities + '_ {
        Caps
    }
    fn page(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
    ) -> Result<q::Page, Error> {
        if !self.0.ignore_cancel {
            cancel.check()?;
        }
        let ids = self
            .0
            .rows
            .iter()
            .find(|(q, _)| q == query)
            .and_then(|(_, ids)| ids.as_ref())
            .ok_or(Error::Unsupported("fixture inventory"))?;
        let prepared = request.prepare(self.snapshot(), query, None)?;
        let boundary = prepared.boundary();
        let mut keys: Vec<_> = ids
            .iter()
            .copied()
            .map(SortKey::by_id)
            .filter(|k| boundary.is_none_or(|b| *k > b))
            .collect();
        let more = !request.is_count_only() && keys.len() > request.limit();
        keys.truncate(request.limit());
        let total = request
            .wants_total()
            .then_some(ids.len() as u64 + u64::from(self.0.wrong_total));
        Ok(prepared.finish_ordered(keys.into_iter(), more, total)?)
    }
}
fn annotation(criterion: Criterion) -> q::Expr<q::RecordAtom> {
    q::Expr::atom(q::RecordAtom::Annotation(Predicate::new(
        Scope::Any,
        criterion,
    )))
}
#[test]
fn checker_catches_wrong_membership_totals_and_cancellation() {
    // Independently described record IDs:
    // 2 and 7 have folded café as a word; 7 and 11 carry NAG 3;
    // 13 has a known complete empty inventory. No native decoder is involved.
    let cafe = annotation(Criterion::WholeWord("café".into()));
    let nag = annotation(Criterion::Symbol(3));
    let query = Query::new(cafe.clone().or(nag.clone()))
        .with_annotation_inventory(Inventory::StoredLogical);
    let both = Query::new(cafe.and(nag)).with_annotation_inventory(Inventory::StoredLogical);
    let no_annotations = Query::new(annotation(Criterion::Any).negate())
        .with_annotation_inventory(Inventory::StoredLogical);
    let unsupported = query
        .clone()
        .with_annotation_inventory(Inventory::NativeSource);
    let mut db = Fixture {
        rows: vec![
            (query.clone(), Some(vec![GameId(2), GameId(7), GameId(11)])),
            (both.clone(), Some(vec![GameId(7)])),
            (no_annotations.clone(), Some(vec![GameId(13)])),
            (unsupported.clone(), None),
        ],
        wrong_total: false,
        ignore_cancel: false,
    };
    let expected = [GameId(2), GameId(7), GameId(11)];
    let golden = GoldenAnnotationQuery {
        query: &query,
        outcome: GoldenAnnotationOutcome::Ids(&expected),
    };
    check_annotation_query(&db, &golden).unwrap();
    check_annotation_query(
        &db,
        &GoldenAnnotationQuery {
            query: &both,
            outcome: GoldenAnnotationOutcome::Ids(&[GameId(7)]),
        },
    )
    .unwrap();
    check_annotation_query(
        &db,
        &GoldenAnnotationQuery {
            query: &no_annotations,
            outcome: GoldenAnnotationOutcome::Ids(&[GameId(13)]),
        },
    )
    .unwrap();
    check_annotation_query(
        &db,
        &GoldenAnnotationQuery {
            query: &unsupported,
            outcome: GoldenAnnotationOutcome::Error(ErrorKind::Unsupported),
        },
    )
    .unwrap();
    assert!(
        check_annotation_query(
            &db,
            &GoldenAnnotationQuery {
                query: &query,
                outcome: GoldenAnnotationOutcome::Ids(&[GameId(2), GameId(8), GameId(11)])
            }
        )
        .is_err()
    );
    db.wrong_total = true;
    assert!(check_annotation_query(&db, &golden).is_err());
    db.wrong_total = false;
    db.ignore_cancel = true;
    assert!(check_annotation_query(&db, &golden).is_err());
}

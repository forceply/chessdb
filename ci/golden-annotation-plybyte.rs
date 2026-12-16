#[test]
fn shared_golden_annotation_query_pages_native() {
    use chessdb::{
        annotation::{Criterion, Inventory, Predicate, Scope},
        query as q,
        read::ErrorKind,
    };
    use chessdb_conformance::{
        GoldenAnnotationOutcome as O, GoldenAnnotationQuery as G, check_annotation_query,
    };
    let root = scratch();
    let db = NativeDatabase::create(
        &root.0.join("golden-annotation"),
        IndexOptions::PERSONAL,
        opts(),
    )
    .unwrap();
    let c = Cancel::default();
    // Independent authored truth: records 1 and 3 have folded cafe,
    // record 2 is empty, only 1 has mainline NAG 3 and branch NAG 2;
    // record 3 contains a longer word, not a standalone cafe.
    let pgn = r#"[Event "Target"]
[Result "*"]

1. e4!! {Café} (1. d4? {branch note} d5) e5 *

[Event "Quiet"]
[Result "*"]

1. d4 d5 *

[Event "Other"]
[Result "*"]

1. d4 {cafeteria} d5 *
"#;
    assert_eq!(db.import_pgn(Input::new(pgn), 3, &c).unwrap().committed, 3);
    let a = |scope, criterion| {
        q::Expr::atom(q::RecordAtom::Annotation(Predicate::new(scope, criterion)))
    };
    let word = a(Scope::Any, Criterion::WholeWord("cafe".into()));
    let text = a(
        Scope::Any,
        Criterion::Text {
            value: "cafe".into(),
            mode: chessdb::text::TextMatch::Contains,
        },
    );
    let any = a(Scope::Any, Criterion::Any);
    let branch = a(Scope::VariationMove, Criterion::Symbol(2));
    let e4 = q::Expr::atom(q::RecordAtom::Exists(
        q::PositionSearch::new(
            q::Expr::atom(q::BoardAtom::Fragment(q::FragmentCondition::new(
                chessdb::parse::parse_fragment("Pe4").unwrap(),
            ))),
            q::Window::new(
                1,
                40,
                1,
                chessdb::MoveNumbering::Relative,
                q::VariationScope::Mainline,
            )
            .unwrap(),
        )
        .unwrap(),
    ));
    let target = q::Expr::atom(q::RecordAtom::Metadata(q::MetadataAtom::Text {
        field: q::TextField::Event,
        mode: chessdb::text::TextMatch::Exact,
        value: "Target".into(),
    }));
    let cases = [
        (text.clone(), vec![1, 3]),
        (word.clone(), vec![1]),
        (any.clone().negate(), vec![2]),
        (branch.clone(), vec![1]),
        (a(Scope::MainlineMove, Criterion::Symbol(3)), vec![1]),
        (text.clone().and(e4.clone()), vec![1]),
        (text.clone().and(e4.negate()), vec![3]),
        (word.and(target), vec![1]),
        (branch.or(any.clone().negate()), vec![1, 2]),
        (a(Scope::Any, Criterion::Symbol(999)), vec![]),
    ];
    for (expr, ids) in cases {
        let query = q::Query::new(expr).with_annotation_inventory(Inventory::StoredLogical);
        let ids: Vec<_> = ids.into_iter().map(chessdb::GameId).collect();
        check_annotation_query(
            &db,
            &G {
                query: &query,
                outcome: O::Ids(&ids),
            },
        )
        .unwrap();
    }
    let query = q::Query::new(any).with_annotation_inventory(Inventory::NativeSource);
    check_annotation_query(
        &db,
        &G {
            query: &query,
            outcome: O::Error(ErrorKind::Unsupported),
        },
    )
    .unwrap();
    db.close();
}

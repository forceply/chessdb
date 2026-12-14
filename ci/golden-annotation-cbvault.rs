#[test]
fn shared_golden_annotation_query_pages_native() {
    use chessdb::{GameId, annotation::Inventory, read::ErrorKind};
    use chessdb_conformance::{
        GoldenAnnotationOutcome as O, GoldenAnnotationQuery as G, check_annotation_query,
    };
    // Reuse independently authored native fixture: 1 has Café + NAG3,
    // 2 cafeteria + NAG5, 3 known empty. All three play e4.
    for fixture in [
        classic_fixture(false, "golden-pages"),
        native_fixture(false, "golden-pages"),
    ] {
        for mode in [ReadMode::MappedPreferred, ReadMode::Positioned] {
            let db = Database::open_with_mode(fixture.base(), mode).unwrap();
            let any = atom(Scope::Any, Criterion::Any);
            let cafe = atom(Scope::Any, text("cafe"));
            let word = atom(Scope::Any, Criterion::WholeWord("cafe".into()));
            let nag = atom(Scope::Any, Criterion::Symbol(3));
            let e4 = q::Expr::atom(q::RecordAtom::Exists(
                q::PositionSearch::new(
                    q::Expr::atom(q::BoardAtom::Fragment(q::FragmentCondition::new(
                        cbvault::query::parse_fragment("Pe4").unwrap(),
                    ))),
                    q::Window::new(
                        1,
                        40,
                        1,
                        cbvault::query::MoveNumbering::Relative,
                        q::VariationScope::Mainline,
                    )
                    .unwrap(),
                )
                .unwrap(),
            ));
            for (expr, ids) in [
                (cafe.clone(), vec![1, 2]),
                (word, vec![1]),
                (any.clone().negate(), vec![3]),
                (cafe.clone().and(nag.clone()), vec![1]),
                (cafe.clone().and(nag.clone().negate()), vec![2]),
                (nag.or(any.clone().negate()), vec![1, 3]),
                (cafe.clone().and(e4.clone()), vec![1, 2]),
                (cafe.and(e4.negate()), vec![]),
                (atom(Scope::Any, Criterion::Symbol(999)), vec![]),
            ] {
                let query = q::Query::new(expr).with_annotation_inventory(Inventory::NativeSource);
                let ids: Vec<_> = ids.into_iter().map(GameId).collect();
                check_annotation_query(
                    &db,
                    &G {
                        query: &query,
                        outcome: O::Ids(&ids),
                    },
                )
                .unwrap();
            }
            let query = q::Query::new(any).with_annotation_inventory(Inventory::StoredLogical);
            check_annotation_query(
                &db,
                &G {
                    query: &query,
                    outcome: O::Error(ErrorKind::Unsupported),
                },
            )
            .unwrap();
        }
    }
    // A no-hit query necessarily reaches the corrupt third record, including
    // uncounted pages. Do not require corruption from an intentionally skipped suffix.
    for fixture in [
        classic_fixture(true, "golden-error"),
        native_fixture(true, "golden-error"),
    ] {
        let db = Database::open(fixture.base()).unwrap();
        let query = q::Query::new(atom(Scope::Any, Criterion::Symbol(999)))
            .with_annotation_inventory(Inventory::NativeSource);
        check_annotation_query(
            &db,
            &G {
                query: &query,
                outcome: O::Error(ErrorKind::Corrupt),
            },
        )
        .unwrap();
    }
}

use chessdb::{GameId, header, metadata::*, query::*};
use chessdb_exec::query::CompiledMetadata;
struct Caps(bool);
impl Capabilities for Caps {
    fn field(&self, f: Field) -> bool {
        self.0 || f != Field::AwardMethod
    }
    fn eligibility(&self, _: Eligibility) -> bool {
        true
    }
    fn sort(&self, _: Sort) -> bool {
        true
    }
    fn projection(&self, _: Projection) -> bool {
        true
    }
    fn record_atom(&self, _: &RecordAtom) -> bool {
        true
    }
}
struct View {
    award: Fact<AwardMethod>,
    rating: Fact<u32>,
    count: Fact<ReportedCount>,
}
impl MetadataView for View {
    fn text(&self, _: TextField) -> Fact<&str> {
        panic!("unrequested text")
    }
    fn number(&self, _: NumberField) -> Fact<u32> {
        panic!("unrequested numeric fact")
    }
    fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        assert_eq!(side, PlayerSide::White);
        assert_eq!(kind, RatingKind::ELO);
        self.rating
    }
    fn reported_count(&self, unit: CountUnit) -> Fact<ReportedCount> {
        assert_eq!(unit, CountUnit::FullMoves);
        self.count
    }
    fn award_method(&self) -> Fact<AwardMethod> {
        self.award
    }
    fn score(&self) -> Fact<Score> {
        panic!("award must not require score retrieval")
    }
}
fn atom(m: MetadataAtom) -> Expr<RecordAtom> {
    Expr::atom(RecordAtom::Metadata(m))
}
fn eval(e: Expr<RecordAtom>, v: &View) -> Result<Truth> {
    CompiledMetadata::new(&Query::new(e), &Caps(true))?.evaluate(v, &mut String::new())
}
#[test]
fn award_is_an_independent_fact_with_fail_closed_selection() {
    for (award, expected) in [
        (Fact::Value(AwardMethod::Forfeit), Ok(Truth::Yes)),
        (Fact::Value(AwardMethod::NonForfeit), Ok(Truth::No)),
        (Fact::Missing, Ok(Truth::Unknown)),
        (
            Fact::Undecodable,
            Err(QueryError::Undecodable("metadata field")),
        ),
        (
            Fact::Unsupported,
            Err(QueryError::Unsupported("metadata field")),
        ),
    ] {
        let v = View {
            award,
            rating: Fact::Unsupported,
            count: Fact::Unsupported,
        };
        let a = atom(MetadataAtom::AwardMethod(AwardMethod::Forfeit));
        assert_eq!(eval(a.clone(), &v), expected);
        assert_eq!(eval(a.negate(), &v), expected.map(Truth::negate));
        assert_eq!(
            header::Projection::new(&[Field::AwardMethod], &v).get(Field::AwardMethod),
            Some(header::Value::AwardMethod(award))
        );
    }
    let q = Query::new(Expr::True.or(atom(MetadataAtom::AwardMethod(AwardMethod::Forfeit))));
    assert!(matches!(
        CompiledMetadata::new(&q, &Caps(false)),
        Err(QueryError::Unsupported(_))
    ));
}
#[test]
fn canonical_rating_and_reported_precision_are_not_numeric_aliases() {
    let v = View {
        award: Fact::Missing,
        rating: Fact::Value(u32::MAX),
        count: Fact::Value(ReportedCount {
            value: 255,
            unit: CountUnit::FullMoves,
            precision: CountPrecision::Saturated,
        }),
    };
    assert_eq!(
        eval(
            atom(MetadataAtom::Rating {
                side: PlayerSide::White,
                kind: RatingKind::ELO,
                min: Some(2400),
                max: None
            }),
            &v
        ),
        Ok(Truth::Yes)
    );
    let count = |min, max| {
        atom(MetadataAtom::ReportedCount {
            unit: CountUnit::FullMoves,
            min,
            max,
        })
    };
    assert_eq!(eval(count(None, Some(254)), &v), Ok(Truth::No));
    assert_eq!(eval(count(Some(255), None), &v), Ok(Truth::Yes));
    assert_eq!(eval(count(None, Some(255)), &v), Ok(Truth::Unknown));
    assert_eq!(
        eval(count(None, Some(255)).negate(), &v),
        Ok(Truth::Unknown)
    );
    assert_eq!(
        Sort::WhiteEloDescending.key(GameId(0), &v).unwrap(),
        SortKey::by_elo(GameId(0), Some(u32::MAX))
    );
}
#[test]
fn award_cursor_binding_and_version_are_distinct() {
    let snapshot = Snapshot {
        source: [5; 16],
        generation: 1,
    };
    let q = Query::new(atom(MetadataAtom::AwardMethod(AwardMethod::Forfeit)));
    let page = PageRequest::new(1)
        .unwrap()
        .finish_ordered(snapshot, &q, None, &[SortKey::by_id(GameId(0))], true, None)
        .unwrap();
    let token = page.next.unwrap().encode().unwrap();
    assert!(Cursor::decode(&token, snapshot, &q, None).is_ok());
    let other = Query::new(atom(MetadataAtom::AwardMethod(AwardMethod::NonForfeit)));
    assert_eq!(
        Cursor::decode(&token, snapshot, &other, None),
        Err(QueryError::CursorQueryMismatch)
    );
    let mut old = token;
    old[7] = b'3';
    assert_eq!(
        Cursor::decode(&old, snapshot, &q, None),
        Err(QueryError::Unsupported("cursor wire version"))
    );
}

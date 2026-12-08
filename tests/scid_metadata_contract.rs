use chessdb::{GameId, metadata::*, query as q};
#[cfg(feature = "reference-execution")]
mod evaluator {
    use super::*;
    use q::{
        Capabilities, CompiledMetadata, Expr, MetadataAtom as M, Query, QueryError, RecordAtom,
        Truth,
    };
    use std::num::NonZeroU32;

    struct Caps(bool);
    impl Capabilities for Caps {
        fn field(&self, _: Field) -> bool {
            true
        }
        fn eco_scheme(&self, s: EcoScheme) -> bool {
            self.0 || s == EcoScheme::ChessBase
        }
        fn eligibility(&self, _: q::Eligibility) -> bool {
            true
        }
        fn sort(&self, _: q::Sort) -> bool {
            true
        }
        fn projection(&self, _: q::Projection) -> bool {
            true
        }
        fn record_atom(&self, _: &RecordAtom) -> bool {
            true
        }
    }
    struct View {
        eco: Fact<EcoCode>,
        rating: Fact<u32>,
        date: Fact<PartialDate>,
        count: Fact<ReportedCount>,
        score: Fact<Score>,
    }
    impl MetadataView for View {
        fn text(&self, _: TextField) -> Fact<&str> {
            Fact::Unsupported
        }
        fn number(&self, _: NumberField) -> Fact<u32> {
            Fact::Missing
        }
        fn eco_code(&self) -> Fact<EcoCode> {
            self.eco
        }
        fn event_date(&self) -> Fact<PartialDate> {
            self.date
        }
        fn rating(&self, _: PlayerSide, k: RatingKind) -> Fact<u32> {
            if k.system == RatingSystem::Uscf {
                self.rating
            } else {
                Fact::Missing
            }
        }
        fn reported_count(&self, _: CountUnit) -> Fact<ReportedCount> {
            self.count
        }
        fn score(&self) -> Fact<Score> {
            self.score
        }
    }
    fn v() -> View {
        View {
            eco: Fact::Missing,
            rating: Fact::Missing,
            date: Fact::Missing,
            count: Fact::Missing,
            score: Fact::Missing,
        }
    }
    fn eval(v: &View, a: M, negate: bool) -> q::Result<Truth> {
        let e = Expr::atom(RecordAtom::Metadata(a));
        let q = Query::new(if negate { e.negate() } else { e });
        CompiledMetadata::new(&q, &Caps(true))?.evaluate(v, &mut String::new())
    }
    #[test]
    fn scheme_qualified_eco_boundary_and_base_range() {
        for (text, sub) in [
            ("B20a", 1),
            ("B20z1", 127),
            ("B20z2", 128),
            ("B20z3", 129),
            ("B20z4", 130),
            ("E99z4", 130),
        ] {
            let code: EcoCode = text.parse().unwrap();
            assert_eq!(
                code.extension,
                Some(EcoExtension {
                    scheme: EcoScheme::Scid,
                    subdivision: sub
                })
            );
            let view = View {
                eco: Fact::Value(code),
                ..v()
            };
            assert_eq!(
                eval(&view, M::EcoRange("A00-E99".parse().unwrap()), false),
                Ok(Truth::Yes)
            );
            assert_eq!(
                eval(&view, M::EcoRange(text.parse().unwrap()), false),
                Ok(Truth::Yes)
            );
        }
        let view = View {
            eco: Fact::Value("B20z1".parse().unwrap()),
            ..v()
        };
        for negate in [false, true] {
            assert_eq!(
                eval(&view, M::EcoRange("B20/127".parse().unwrap()), negate),
                Ok(Truth::Unknown)
            );
        }
        let q = Query::new(Expr::True.or(Expr::atom(RecordAtom::Metadata(M::EcoRange(
            "B20z4".parse().unwrap(),
        )))));
        assert!(matches!(
            CompiledMetadata::new(&q, &Caps(false)),
            Err(QueryError::Unsupported(_))
        ));
        assert!("B20/128".parse::<EcoCode>().is_err());
        assert!("B20z5".parse::<EcoCode>().is_err());
        assert!(matches!(
            eval(&view, M::EcoRange("B20/3-B20z4".parse().unwrap()), false),
            Err(QueryError::Invalid(_))
        ));
    }
    #[test]
    fn rating_date_and_uncertainty() {
        let k = RatingKind {
            system: RatingSystem::Uscf,
            category: RatingCategory::Unspecified,
        };
        let view = View {
            rating: Fact::Value(2400),
            date: Fact::Value("2024.02".parse().unwrap()),
            ..v()
        };
        let a = |kind| M::Rating {
            side: PlayerSide::White,
            kind,
            min: Some(2000),
            max: None,
        };
        assert_eq!(eval(&view, a(k), false), Ok(Truth::Yes));
        assert_eq!(eval(&view, a(RatingKind::ELO), true), Ok(Truth::Unknown));
        assert_eq!(
            eval(&view, M::EventDate("2024.02".parse().unwrap()), false),
            Ok(Truth::Yes)
        );
        assert_eq!(
            eval(&view, M::Score(Score::Unfinished), true),
            Ok(Truth::Unknown)
        );
        let invalid = View {
            date: Fact::Undecodable,
            ..v()
        };
        assert!(matches!(
            eval(&invalid, M::EventDate("2024".parse().unwrap()), true),
            Err(QueryError::Undecodable(_))
        ));
    }
    #[test]
    fn count_bounds_never_prune_possible_wrapped_values() {
        let c = ReportedCount {
            value: 4,
            unit: CountUnit::Plies,
            precision: CountPrecision::Modulo(NonZeroU32::new(1024).unwrap()),
        };
        let view = View {
            count: Fact::Value(c),
            ..v()
        };
        for (lo, hi, expected) in [
            (1028, 1028, Truth::Unknown),
            (1029, 2049, Truth::No),
            (0, 1023, Truth::Unknown),
        ] {
            assert_eq!(
                eval(
                    &view,
                    M::ReportedCount {
                        unit: CountUnit::Plies,
                        min: Some(lo),
                        max: Some(hi)
                    },
                    false
                ),
                Ok(expected)
            );
        }
        assert_eq!(
            ReportedCount {
                value: 1023,
                precision: CountPrecision::Saturated,
                ..c
            }
            .matches(Some(1000), None),
            Ok(Truth::Yes)
        );
        assert_eq!(c.matches(Some(0), None), Ok(Truth::Yes));
    }
}
#[test]
fn native_provenance_borrows_large_payload_and_origin() {
    static SCHEMA: ProvenanceSchema = ProvenanceSchema::new("org.example.scid", "index", 1);
    let bytes = [0u8; 47];
    let origin = q::Snapshot {
        source: [1; 16],
        generation: 3,
    };
    let p = ProvenanceView::from_static(&SCHEMA, Some(origin), Some(GameId(0)), &bytes).unwrap();
    assert_eq!(p.bytes.as_ptr(), bytes.as_ptr());
    assert_eq!(p.origin, Some(origin));
    let owned = SourceProvenance::from_static(&SCHEMA, Some(GameId(0)), &bytes)
        .unwrap()
        .with_origin(origin);
    assert_eq!(owned.view(), p);
    #[cfg(feature = "serde")]
    assert_eq!(
        bincode::deserialize::<SourceProvenance>(&bincode::serialize(&owned).unwrap()).unwrap(),
        owned
    );
}

#[test]
fn single_authoritative_score_preserves_uncertainty() {
    use chessdb::record::{
        Entity, Game, Header, Line, Start,
        records::{PlayableRecord, RecordAttributes},
    };
    for result in [
        Fact::Value(Score::WhiteWin),
        Fact::Value(Score::BlackWin),
        Fact::Value(Score::Draw),
        Fact::Value(Score::BothLost),
        Fact::Value(Score::Unfinished),
        Fact::Missing,
        Fact::Undecodable,
        Fact::Unsupported,
    ] {
        let game = Game {
            header: Header {
                id: GameId(0),
                white: Entity::default(),
                black: Entity::default(),
                event: Entity::default(),
                site: Entity::default(),
                date: PartialDate::default(),
                white_elo: None,
                black_elo: None,
                result,
                eco: None,
                round: None,
                tags: Default::default(),
                mainline_plies: 0,
            },
            start: Start::Standard,
            line: Line::default(),
        };
        let r = PlayableRecord {
            attributes: RecordAttributes::authored(&game).unwrap(),
            game,
        };
        assert_eq!(r.score(), result);
        #[cfg(feature = "serde")]
        {
            let bytes = bincode::serialize(&r).unwrap();
            assert_eq!(
                bincode::deserialize::<PlayableRecord>(&bytes)
                    .unwrap()
                    .score(),
                result
            );
        }
    }
}

#[test]
fn owned_additional_facts_preserve_award_and_rating_identity() {
    use chessdb::record::{
        Entity, Game, Header, Line, Start,
        records::{PlayableRecord, RecordAttributes},
    };
    let game = Game {
        header: Header {
            id: GameId(0),
            white: Entity::default(),
            black: Entity::default(),
            event: Entity::default(),
            site: Entity::default(),
            date: PartialDate::default(),
            white_elo: Some(2300),
            black_elo: None,
            result: Fact::Value(Score::WhiteWin),
            eco: None,
            round: None,
            tags: Default::default(),
            mainline_plies: 0,
        },
        start: Start::Standard,
        line: Line::default(),
    };
    let kind = RatingKind {
        system: RatingSystem::Uscf,
        category: RatingCategory::Unspecified,
    };
    let mut attributes = RecordAttributes::authored(&game).unwrap();
    let mut extra = AdditionalMetadata {
        event_date: Fact::Value("2024.02".parse().unwrap()),
        award_method: Fact::Value(AwardMethod::Forfeit),
        ..Default::default()
    };
    extra.ratings[0].push(Rating {
        kind,
        value: Fact::Value(2400),
    });
    attributes.additional = Some(Box::new(extra));
    attributes.validate_playable(&game).unwrap();
    let mut r = PlayableRecord { game, attributes };
    assert_eq!(r.award_method(), Fact::Value(AwardMethod::Forfeit));
    assert_eq!(r.rating(PlayerSide::White, kind), Fact::Value(2400));
    assert_eq!(
        r.rating(PlayerSide::White, RatingKind::ELO),
        Fact::Value(2300)
    );
    #[cfg(feature = "serde")]
    assert_eq!(
        bincode::deserialize::<PlayableRecord>(&bincode::serialize(&r).unwrap()).unwrap(),
        r
    );
    r.game.header.result = Fact::Missing;
    assert!(r.attributes.validate_playable(&r.game).is_err());
    r.game.header.result = Fact::Value(Score::WhiteWin);
    r.attributes.additional.as_mut().unwrap().ratings[0].push(Rating {
        kind: RatingKind::ELO,
        value: Fact::Value(2500),
    });
    assert!(r.attributes.validate_playable(&r.game).is_err());
}

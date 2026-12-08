use chessdb::{GameId, metadata::*, query as q};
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
                white_elo: Fact::Missing,
                black_elo: Fact::Missing,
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
            white_elo: Fact::Value(2300),
            black_elo: Fact::Missing,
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
    extra.details_mut().ratings[0]
        .set(kind, Fact::Value(2400))
        .unwrap();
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
    assert!(
        r.attributes
            .additional
            .as_mut()
            .unwrap()
            .details_mut()
            .ratings[0]
            .set(RatingKind::ELO, Fact::Value(2500))
            .is_err()
    );
    assert!(r.attributes.validate_playable(&r.game).is_ok());
}

#[test]
fn owned_elo_facts_preserve_full_range_and_uncertainty() {
    use chessdb::record::{
        Cancel, Entity, Game, Header, Line, Start,
        projection::validate_game,
        records::{PlayableRecord, RecordAttributes},
    };
    for fact in [
        Fact::Missing,
        Fact::Undecodable,
        Fact::Unsupported,
        Fact::Value(1),
        Fact::Value(u32::MAX),
    ] {
        let game = Game {
            header: Header {
                id: GameId(0),
                white: Entity::default(),
                black: Entity::default(),
                event: Entity::default(),
                site: Entity::default(),
                date: PartialDate::default(),
                white_elo: fact,
                black_elo: fact,
                result: Fact::Missing,
                eco: None,
                round: None,
                tags: Default::default(),
                mainline_plies: 0,
            },
            start: Start::Standard,
            line: Line::default(),
        };
        validate_game(&game, &Cancel::default()).unwrap();
        let r = PlayableRecord {
            attributes: RecordAttributes::authored(&game).unwrap(),
            game,
        };
        for side in [PlayerSide::White, PlayerSide::Black] {
            assert_eq!(r.rating(side, RatingKind::ELO), fact);
        }
        #[cfg(feature = "serde")]
        assert_eq!(
            bincode::deserialize::<PlayableRecord>(&bincode::serialize(&r).unwrap()).unwrap(),
            r
        );
        let mut bad = r;
        bad.game.header.white_elo = Fact::Value(0);
        assert!(validate_game(&bad.game, &Cancel::default()).is_err());
    }
}

use chessdb::{GameId, query::*};
struct Facts {
    year: Fact<u32>,
    white: Fact<u32>,
    black: Fact<u32>,
    date: Fact<PartialDate>,
}
impl MetadataView for Facts {
    fn text(&self, _: TextField) -> Fact<&str> {
        Fact::Unsupported
    }
    fn number(&self, f: NumberField) -> Fact<u32> {
        match f {
            NumberField::Year => self.year,
            _ => Fact::Unsupported,
        }
    }
    fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        if kind != RatingKind::ELO {
            return Fact::Unsupported;
        }
        match side {
            PlayerSide::White => self.white,
            PlayerSide::Black => self.black,
        }
    }
    fn date(&self) -> Fact<PartialDate> {
        self.date
    }
}
#[test]
fn native_keys_match_golden_order_and_metadata_path() {
    let fixtures = [
        (0, None, None, None, None),
        (
            19,
            Some(2020),
            Some(2300),
            Some(2100),
            Some(PartialDate {
                year: 2020,
                month: None,
                day: None,
            }),
        ),
        (
            8,
            Some(2020),
            Some(2100),
            Some(2300),
            Some(PartialDate {
                year: 2020,
                month: Some(2),
                day: None,
            }),
        ),
        (
            u64::MAX,
            Some(2024),
            Some(2200),
            None,
            Some(PartialDate {
                year: 2024,
                month: Some(2),
                day: Some(29),
            }),
        ),
        (
            4,
            Some(1999),
            Some(0),
            Some(u32::MAX),
            Some(PartialDate {
                year: 1999,
                month: Some(1),
                day: Some(1),
            }),
        ),
    ];
    use Direction::{Ascending as A, Descending as D};
    for (sort, expected) in [
        (Sort::Id, vec![0, 4, 8, 19, u64::MAX]),
        (Sort::YearAscending, vec![4, 8, 19, u64::MAX, 0]),
        (Sort::YearDescending, vec![u64::MAX, 8, 19, 4, 0]),
        (Sort::WhiteEloDescending, vec![19, u64::MAX, 8, 0, 4]),
        (Sort::BlackEloDescending, vec![4, 8, 19, 0, u64::MAX]),
        (Sort::StrongestDescending, vec![4, 8, 19, u64::MAX, 0]),
        (Sort::DateAscending, vec![4, 19, 8, u64::MAX, 0]),
        (Sort::DateDescending, vec![u64::MAX, 8, 19, 4, 0]),
    ] {
        let mut keys = vec![];
        for (id, y, w, b, d) in fixtures {
            let id = GameId(id);
            let v = Facts {
                year: y.map_or(Fact::Missing, Fact::Value),
                white: w.map_or(Fact::Missing, Fact::Value),
                black: b.map_or(Fact::Missing, Fact::Value),
                date: d.map_or(Fact::Missing, Fact::Value),
            };
            let key = match sort {
                Sort::Id => SortKey::by_id(id),
                Sort::YearAscending => SortKey::by_year(id, y, A),
                Sort::YearDescending => SortKey::by_year(id, y, D),
                Sort::WhiteEloDescending => SortKey::by_elo(id, w),
                Sort::BlackEloDescending => SortKey::by_elo(id, b),
                Sort::StrongestDescending => SortKey::by_strength(id, w, b),
                Sort::DateAscending => SortKey::by_date(id, d, A).unwrap(),
                Sort::DateDescending => SortKey::by_date(id, d, D).unwrap(),
                _ => panic!("unknown sort"),
            };
            assert_eq!(key, sort.key(id, &v).unwrap());
            keys.push(key);
        }
        keys.sort_unstable();
        assert_eq!(
            keys.into_iter().map(|k| k.id().0).collect::<Vec<_>>(),
            expected,
            "{sort:?}"
        );
    }
}
#[test]
fn malformed_or_unsupported_facts_cannot_become_missing() {
    let id = GameId(19);
    let d = PartialDate {
        year: 2023,
        month: Some(2),
        day: Some(29),
    };
    assert!(matches!(
        SortKey::by_date(id, Some(d), Direction::Ascending),
        Err(QueryError::Undecodable(_))
    ));
    let facts = Facts {
        year: Fact::Unsupported,
        white: Fact::Undecodable,
        black: Fact::Missing,
        date: Fact::Value(d),
    };
    assert!(matches!(
        Sort::YearAscending.key(id, &facts),
        Err(QueryError::Unsupported(_))
    ));
    assert!(matches!(
        Sort::StrongestDescending.key(id, &facts),
        Err(QueryError::Undecodable(_))
    ));
    assert!(matches!(
        Sort::DateDescending.key(id, &facts),
        Err(QueryError::Undecodable(_))
    ));
}

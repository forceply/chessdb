use chessdb::metadata::*;
fn kinds() -> [RatingKind; 7] {
    use RatingCategory::{Rapid, Unspecified};
    use RatingSystem::*;
    [
        RatingKind::ELO,
        RatingKind {
            system: Generic,
            category: Unspecified,
        },
        RatingKind {
            system: Generic,
            category: Rapid,
        },
        RatingKind {
            system: Iccf,
            category: Unspecified,
        },
        RatingKind {
            system: Uscf,
            category: Unspecified,
        },
        RatingKind {
            system: Dwz,
            category: Unspecified,
        },
        RatingKind {
            system: Ecf,
            category: Unspecified,
        },
    ]
}
#[test]
fn scid_coverage_requires_no_missing_value_entries() {
    let kinds = kinds();
    let mut details = MetadataDetails::default();
    let w = &mut details.ratings[0];
    for &k in &kinds[1..] {
        w.set(k, Fact::Missing).unwrap();
    }
    assert!(w.values().is_empty());
    w.set(kinds[2], Fact::Value(2100)).unwrap();
    assert_eq!(w.values().len(), 1);
    for &k in &kinds[1..] {
        assert_eq!(
            w.get(k),
            if k == kinds[2] {
                Fact::Value(2100)
            } else {
                Fact::Missing
            }
        );
    }
    assert_eq!(
        w.get(RatingKind {
            system: RatingSystem::Elo,
            category: RatingCategory::Blitz
        }),
        Fact::Unsupported
    );
    for &k in &kinds[1..] {
        w.set(k, Fact::Undecodable).unwrap();
    }
    assert!(w.values().is_empty());
    for &k in &kinds[1..] {
        assert_eq!(w.get(k), Fact::Undecodable);
    }
    let extra = AdditionalMetadata::new(MetadataScalars::default(), details);
    assert_eq!(extra.rating(PlayerSide::Black, kinds[2]), Fact::Unsupported);
    assert!(extra.valid());
    #[cfg(feature = "serde")]
    assert_eq!(
        bincode::deserialize::<AdditionalMetadata>(&bincode::serialize(&extra).unwrap()).unwrap(),
        extra
    );
}
#[test]
fn sparse_values_are_canonical_and_replace_states() {
    let k = kinds();
    let mut a = SparseRatings::default();
    let mut b = SparseRatings::default();
    for &i in &[6, 2, 1] {
        a.set(k[i], Fact::Value(u32::MAX)).unwrap();
    }
    for &i in &[1, 2, 6] {
        b.set(k[i], Fact::Value(u32::MAX)).unwrap();
    }
    assert_eq!(a, b);
    a.set(k[2], Fact::Missing).unwrap();
    assert_eq!(a.get(k[2]), Fact::Missing);
    a.set(k[2], Fact::Unsupported).unwrap();
    assert_eq!(a.get(k[2]), Fact::Unsupported);
    assert_eq!(a.values().len(), 2);
    assert!(a.set(k[0], Fact::Value(1)).is_err());
    assert!(a.set(k[2], Fact::Value(0)).is_err());
}

use chessdb::{
    metadata::{self, Fact, PartialDate},
    query, record,
};

#[test]
fn one_date_identity_and_missing_invalid_distinction() {
    let d: record::PartialDate = metadata::PartialDate {
        year: 2024,
        month: Some(2),
        day: Some(29),
    };
    let qd: query::PartialDate = d;
    assert_eq!(
        query::date_fact(d.year_opt(), d.month, d.day),
        Fact::Value(qd)
    );
    assert_eq!(query::date_fact(None, None, None), Fact::Missing);
    assert_eq!(query::date_fact(None, Some(2), None), Fact::Undecodable);
    assert_eq!(
        query::date_fact(Some(2023), Some(2), Some(29)),
        Fact::Undecodable
    );
    assert!(!PartialDate::default().valid());
}
#[cfg(feature = "serde")]
#[test]
fn portable_date_preserves_legacy_record_bytes() {
    #[derive(serde::Serialize)]
    struct OldDate {
        year: Option<u16>,
        month: Option<u8>,
        day: Option<u8>,
    }
    for year in [None, Some(0), Some(2024), Some(u16::MAX)] {
        for month in [None, Some(2), Some(13)] {
            for day in [None, Some(29), Some(31)] {
                let old = bincode::serialize(&OldDate { year, month, day }).unwrap();
                if year == Some(0) {
                    assert!(bincode::deserialize::<PartialDate>(&old).is_err());
                    continue;
                }
                let d = PartialDate {
                    year: year.unwrap_or(0),
                    month,
                    day,
                };
                assert_eq!(bincode::serialize(&d).unwrap(), old);
                assert_eq!(bincode::deserialize::<PartialDate>(&old).unwrap(), d);
            }
        }
    }
}

#[test]
fn provenance_is_versioned_and_validated() {
    use chessdb::metadata::SourceProvenance;
    let p = SourceProvenance::new(
        "org.example.driver",
        "record-facts",
        1,
        Some(chessdb::GameId(0)),
        &[1, 2, 3],
    )
    .unwrap();
    assert!(p.matches("org.example.driver", "record-facts", 1));
    assert!(!p.matches("org.example.driver", "record-facts", 2));
    assert_eq!(p.bytes(), &[1, 2, 3]);
    assert_eq!(p.source_record(), Some(chessdb::GameId(0)));
    assert!(SourceProvenance::new("invalid", "record-facts", 1, None, &[]).is_err());
    assert!(SourceProvenance::new("org.example.driver", "record-facts", 0, None, &[]).is_err());
    #[cfg(feature = "serde")]
    {
        for bytes in [vec![42; 13], vec![19; 32]] {
            let p = SourceProvenance::new("org.example.driver", "record-facts", 1, None, &bytes)
                .unwrap();
            let encoded = bincode::serialize(&p).unwrap();
            assert_eq!(
                bincode::deserialize::<SourceProvenance>(&encoded).unwrap(),
                p
            );
        }
    }
}

#[test]
fn static_provenance_and_dynamic_schema_have_identical_meaning() {
    use chessdb::metadata::{ProvenanceSchema, SourceProvenance};
    static SCHEMA: ProvenanceSchema =
        ProvenanceSchema::new("org.example.driver", "record-facts", 1);
    let bytes = [13u8; 13];
    let p = SourceProvenance::from_static(&SCHEMA, Some(chessdb::GameId(0)), &bytes).unwrap();
    let q = SourceProvenance::new(
        "org.example.driver",
        "record-facts",
        1,
        Some(chessdb::GameId(0)),
        &bytes,
    )
    .unwrap();
    assert_eq!(p, q);
    #[cfg(feature = "serde")]
    assert_eq!(
        bincode::serialize(&p).unwrap(),
        bincode::serialize(&q).unwrap()
    );
    // The date shape must stay as compact as the qualified query scalar.
    assert_eq!(std::mem::size_of::<PartialDate>(), 6);
}

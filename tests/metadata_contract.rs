use chessdb::{
    metadata::{self, Fact, PartialDate},
    query, record,
};

#[test]
fn one_date_identity_and_missing_invalid_distinction() {
    let d: record::PartialDate = metadata::PartialDate {
        year: Some(2024),
        month: Some(2),
        day: Some(29),
    };
    let qd: query::PartialDate = d;
    assert_eq!(query::date_fact(d.year, d.month, d.day), Fact::Value(qd));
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
                let d = PartialDate { year, month, day };
                assert_eq!(bincode::serialize(&d).unwrap(), old);
                assert_eq!(bincode::deserialize::<PartialDate>(&old).unwrap(), d);
            }
        }
    }
}

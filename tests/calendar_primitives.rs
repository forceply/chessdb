use chessdb::{
    metadata::{CompiledDateRange, DateRange, Fact, PartialDate},
    query::{QueryError, Truth},
};

// Independent reference: walk a Gregorian month table instead of the
// implementation's arithmetic date key.
type CalendarDay = (u16, u8, u8);
fn endpoints(d: PartialDate) -> Option<(CalendarDay, CalendarDay)> {
    if d.year == 0 || d.month.is_none() && d.day.is_some() {
        return None;
    }
    let m = d.month.unwrap_or(12);
    let mut days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if d.year.is_multiple_of(4) && (!d.year.is_multiple_of(100) || d.year.is_multiple_of(400)) {
        days[1] = 29;
    }
    let last = *days.get(usize::from(m.checked_sub(1)?))?;
    if d.day.is_some_and(|n| n == 0 || n > last) {
        return None;
    }
    Some((
        (d.year, d.month.unwrap_or(1), d.day.unwrap_or(1)),
        (d.year, m, d.day.unwrap_or(last)),
    ))
}
fn oracle(d: PartialDate, r: DateRange) -> Result<Truth, QueryError> {
    let (a, b) = endpoints(d).ok_or(QueryError::Undecodable("date"))?;
    let lo = r.from.map_or((0, 0, 0), |x| endpoints(x).unwrap().0);
    let hi = r.to.map_or((u16::MAX, 12, 31), |x| endpoints(x).unwrap().1);
    Ok(if a >= lo && b <= hi {
        Truth::Yes
    } else if b < lo || a > hi {
        Truth::No
    } else {
        Truth::Unknown
    })
}
#[test]
fn calendar_primitive_matches_independent_oracle() {
    let bounds = [
        "1900-2030",
        "2000.02",
        "2000.02.29",
        "2100.02.28",
        "1999.12-2000.03",
    ];
    let ranges: Vec<DateRange> = bounds.into_iter().map(|s| s.parse().unwrap()).collect();
    let years = [
        0,
        1,
        1899,
        1900,
        1999,
        2000,
        2001,
        2024,
        2030,
        2031,
        2100,
        2400,
        u16::MAX,
    ];
    let mut checked = 0;
    for r in ranges {
        let c = CompiledDateRange::new(r).unwrap();
        for year in years {
            for month in std::iter::once(None).chain((0..=13).map(Some)) {
                for day in std::iter::once(None).chain((0..=32).map(Some)) {
                    let d = PartialDate { year, month, day };
                    assert_eq!(c.evaluate(Fact::Value(d)), oracle(d, r), "{d:?}, {r:?}");
                    assert_eq!(
                        c.evaluate_parts(Some(year), month, day),
                        c.evaluate(Fact::Value(d))
                    );
                    assert_eq!(
                        c.evaluate_parts(d.year_opt(), month, day),
                        c.evaluate(chessdb::metadata::date_fact(d.year_opt(), month, day))
                    );

                    checked += 1;
                }
            }
        }
        assert_eq!(c.evaluate(Fact::Missing), Ok(Truth::Unknown));
        assert!(matches!(
            c.evaluate(Fact::Unsupported),
            Err(QueryError::Unsupported(_))
        ));
        assert!(matches!(
            c.evaluate(Fact::Undecodable),
            Err(QueryError::Undecodable(_))
        ));
    }
    assert_eq!(checked, 33150);
}
#[test]
fn open_and_invalid_bounds() {
    let d: PartialDate = "2024.02".parse().unwrap();
    let r = CompiledDateRange::new(DateRange {
        from: Some(d),
        to: None,
    })
    .unwrap();
    assert_eq!(
        r.evaluate(Fact::Value("2024".parse().unwrap())),
        Ok(Truth::Unknown)
    );
    assert_eq!(
        r.evaluate(Fact::Value("2025".parse().unwrap())),
        Ok(Truth::Yes)
    );
    assert!(CompiledDateRange::new(DateRange::default()).is_err());
    assert!(
        CompiledDateRange::new(DateRange {
            from: Some("2025".parse().unwrap()),
            to: Some(d)
        })
        .is_err()
    );
}

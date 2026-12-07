//! Same-binary diagnostic of the independently usable calendar primitive.
//! Baseline scalar implementation copied from ea96b99. Not release evidence.
use chessdb::{
    metadata::{CompiledDateRange, DateRange, Fact, PartialDate},
    query::{QueryError, Result, Truth},
};
use std::{hint::black_box, time::Instant};
fn date_interval(d: PartialDate) -> (i32, i32) {
    let month = d.month.unwrap_or(12);
    let last = match month {
        2 if d.year.is_multiple_of(4)
            && (!d.year.is_multiple_of(100) || d.year.is_multiple_of(400)) =>
        {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (
        chessdb::metadata::date_key(d.year, d.month.unwrap_or(1), d.day.unwrap_or(1)),
        chessdb::metadata::date_key(d.year, month, d.day.unwrap_or(last)),
    )
}
fn date_matches(value: PartialDate, range: DateRange) -> Result<Truth> {
    if !value.valid() {
        return Err(QueryError::Undecodable("date"));
    }
    let (lo, hi) = date_interval(value);
    let from = range.from.map_or(i32::MIN, |d| date_interval(d).0);
    let to = range.to.map_or(i32::MAX, |d| date_interval(d).1);
    // Partial overlap is uncertain, including under NOT.
    Ok(if lo >= from && hi <= to {
        Truth::Yes
    } else if hi < from || lo > to {
        Truth::No
    } else {
        Truth::Unknown
    })
}

#[inline(never)]
fn original(dates: &[PartialDate], r: DateRange) -> [u64; 4] {
    let mut counts = [0; 4];
    for &d in dates {
        counts[bucket(date_matches(d, r))] += 1;
    }
    counts
}
#[inline(never)]
fn compiled(dates: &[PartialDate], r: CompiledDateRange) -> [u64; 4] {
    let mut counts = [0; 4];
    for &d in dates {
        counts[bucket(r.evaluate(Fact::Value(d)))] += 1;
    }
    counts
}
fn bucket(t: Result<Truth>) -> usize {
    match t {
        Ok(Truth::Yes) => 0,
        Ok(Truth::No) => 1,
        Ok(Truth::Unknown) => 2,
        Err(QueryError::Undecodable(_)) => 3,
        _ => panic!("unexpected result"),
    }
}
fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    *seed >> 32
}
fn main() {
    let mut seed = 0x58b0a13d;
    let dates: Vec<_> = (0..400_000)
        .map(|i| {
            let year = 1890 + (next(&mut seed) % 160) as u16;
            let month = (next(&mut seed) % 12 + 1) as u8;
            let day = (next(&mut seed) % 28 + 1) as u8;
            match i % 32 {
                0 => PartialDate {
                    year,
                    month: None,
                    day: None,
                },
                1..=7 => PartialDate {
                    year,
                    month: Some(month),
                    day: None,
                },
                8 => PartialDate {
                    year,
                    month: Some(13),
                    day: Some(day),
                },
                _ => PartialDate {
                    year,
                    month: Some(month),
                    day: Some(day),
                },
            }
        })
        .collect();
    let range: DateRange = "1900.02-2030.03".parse().unwrap();
    let plan = CompiledDateRange::new(range).unwrap();
    let expected = original(&dates, range);
    assert_eq!(compiled(&dates, plan), expected);
    println!("records={} counts={:?}", dates.len(), expected);
    println!("pair,old,old_repeat,compiled");
    for pair in 0..40 {
        let mut order = [0, 1, 2];
        for i in (1..3).rev() {
            order.swap(i, (next(&mut seed) as usize) % (i + 1));
        }
        let mut ns = [0; 3];
        for arm in order {
            let t = Instant::now();
            let result = if arm == 2 {
                compiled(black_box(&dates), black_box(plan))
            } else {
                original(black_box(&dates), black_box(range))
            };
            ns[arm] = t.elapsed().as_nanos();
            assert_eq!(black_box(result), expected);
        }
        println!("{pair},{},{},{}", ns[0], ns[1], ns[2]);
    }
}

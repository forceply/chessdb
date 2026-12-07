//! Calendar semantics independently usable by specialized driver plans.
use super::{DateRange, Fact, PartialDate};
use crate::query::{QueryError, Result, Truth};

/// Validate and construct inclusive real-calendar endpoints in one pass.
/// An exact day needs one key, not two independently computed endpoints.
#[inline]
fn checked_interval(d: PartialDate) -> Option<(i32, i32)> {
    if d.year == 0 {
        return None;
    }
    let base = i32::from(d.year) * 10_000;
    let Some(month) = d.month else {
        return d.day.is_none().then_some((base + 101, base + 1231));
    };
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if d.year.is_multiple_of(4)
                && (!d.year.is_multiple_of(100) || d.year.is_multiple_of(400))
            {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    let base = base + i32::from(month) * 100;
    match d.day {
        Some(day) if day > 0 && day <= last => {
            let key = base + i32::from(day);
            Some((key, key))
        }
        Some(_) => None,
        None => Some((base + 1, base + i32::from(last))),
    }
}

/// Validate a decoded date. Entirely absent dates stay absent; contradictory
/// components are undecodable. Native import adapters normalize the same way.
pub fn date_fact(year: Option<u16>, month: Option<u8>, day: Option<u8>) -> Fact<PartialDate> {
    match year {
        None if month.is_none() && day.is_none() => Fact::Missing,
        None => Fact::Undecodable,
        Some(year) => {
            let d = PartialDate { year, month, day };
            if d.valid() {
                Fact::Value(d)
            } else {
                Fact::Undecodable
            }
        }
    }
}

/// Inclusive calendar bounds compiled once, not once per record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompiledDateRange {
    from: i32,
    to: i32,
}
impl CompiledDateRange {
    pub fn new(range: DateRange) -> Result<Self> {
        if range.from.is_none() && range.to.is_none() {
            return Err(QueryError::Invalid("empty date range"));
        }
        let invalid = || QueryError::Invalid("invalid or reversed date range");
        let from = match range.from {
            Some(d) => checked_interval(d).ok_or_else(invalid)?.0,
            None => i32::MIN,
        };
        let to = match range.to {
            Some(d) => checked_interval(d).ok_or_else(invalid)?.1,
            None => i32::MAX,
        };
        if from > to {
            return Err(QueryError::Invalid("invalid or reversed date range"));
        }
        Ok(Self { from, to })
    }
    /// Match native decoded components without first constructing a separately
    /// validated date fact. This performs exactly one calendar validation.
    #[inline]
    pub fn evaluate_parts(
        self,
        year: Option<u16>,
        month: Option<u8>,
        day: Option<u8>,
    ) -> Result<Truth> {
        match year {
            None if month.is_none() && day.is_none() => Ok(Truth::Unknown),
            None => Err(QueryError::Undecodable("date")),
            Some(year) => self.evaluate(Fact::Value(PartialDate { year, month, day })),
        }
    }
    /// Match an independently decoded fact. Missing cannot become a match
    /// under negation, and malformed dates never become missing.
    #[inline]
    pub fn evaluate(self, value: Fact<PartialDate>) -> Result<Truth> {
        let value = match value {
            Fact::Value(d) => d,
            Fact::Missing => return Ok(Truth::Unknown),
            Fact::Undecodable => return Err(QueryError::Undecodable("date")),
            Fact::Unsupported => return Err(QueryError::Unsupported("date")),
        };
        let (lo, hi) = checked_interval(value).ok_or(QueryError::Undecodable("date"))?;
        Ok(if lo >= self.from && hi <= self.to {
            Truth::Yes
        } else if hi < self.from || lo > self.to {
            Truth::No
        } else {
            Truth::Unknown
        })
    }
}

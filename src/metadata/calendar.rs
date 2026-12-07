//! Calendar semantics independently usable by specialized driver plans.
use super::{DateRange, Fact, PartialDate, date_key};
use crate::query::{QueryError, Result, Truth};

/// Inclusive real-calendar interval for a valid partial date.
pub(crate) fn date_interval(d: PartialDate) -> (i32, i32) {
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
        date_key(d.year, d.month.unwrap_or(1), d.day.unwrap_or(1)),
        date_key(d.year, month, d.day.unwrap_or(last)),
    )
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
        if [range.from, range.to]
            .into_iter()
            .flatten()
            .any(|d| !d.valid())
        {
            return Err(QueryError::Invalid("invalid or reversed date range"));
        }
        let from = range.from.map_or(i32::MIN, |d| date_interval(d).0);
        let to = range.to.map_or(i32::MAX, |d| date_interval(d).1);
        if from > to {
            return Err(QueryError::Invalid("invalid or reversed date range"));
        }
        Ok(Self { from, to })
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
        if !value.valid() {
            return Err(QueryError::Undecodable("date"));
        }
        let (lo, hi) = date_interval(value);
        Ok(if lo >= self.from && hi <= self.to {
            Truth::Yes
        } else if hi < self.from || lo > self.to {
            Truth::No
        } else {
            Truth::Unknown
        })
    }
}

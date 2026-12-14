//! Calendar semantics independently usable by specialized driver plans.
use super::{DateRange, Fact, PartialDate};
use crate::query::{QueryError, Result, Truth};

const MAX_DAYS: [u8; 16] = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31, 0, 0, 0];

#[inline]
const fn is_leap_year(year: u16) -> bool {
    (year & 3 == 0) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Validate and construct inclusive real-calendar endpoints in one pass from
/// raw `(year, month, day)` components where `0` denotes an absent component.
#[inline]
const fn checked_ymd_interval(year: u16, month: u8, day: u8) -> Option<(i32, i32)> {
    if year == 0 {
        return None;
    }
    let y_base = (year as i32) * 10_000;
    if month == 0 {
        return if day == 0 {
            Some((y_base + 101, y_base + 1231))
        } else {
            None
        };
    }
    if month > 12 {
        return None;
    }
    let last = MAX_DAYS[month as usize] + ((month == 2 && is_leap_year(year)) as u8);
    let m_base = y_base + (month as i32) * 100;
    if day == 0 {
        Some((m_base + 1, m_base + (last as i32)))
    } else if day <= last {
        let key = m_base + (day as i32);
        Some((key, key))
    } else {
        None
    }
}

/// Validate and construct inclusive real-calendar endpoints in one pass.
/// An exact day needs one key, not two independently computed endpoints.
#[inline]
fn checked_interval(d: PartialDate) -> Option<(i32, i32)> {
    let month = match d.month {
        Some(0) => return None,
        Some(m) => m,
        None => 0,
    };
    let day = match d.day {
        Some(0) => return None,
        Some(day) => day,
        None => 0,
    };
    checked_ymd_interval(d.year, month, day)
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
    /// Branch-minimal evaluation of raw native `(year, month, day)` components
    /// where `0` represents an absent component, avoiding `Option` and `Fact`
    /// construction in columnar or packed-header scans.
    #[inline]
    pub const fn evaluate_ymd(self, year: u16, month: u8, day: u8) -> Result<Truth> {
        if year == 0 {
            return if (month | day) == 0 {
                Ok(Truth::Unknown)
            } else {
                Err(QueryError::Undecodable("date"))
            };
        }
        let Some((lo, hi)) = checked_ymd_interval(year, month, day) else {
            return Err(QueryError::Undecodable("date"));
        };
        Ok(if lo >= self.from && hi <= self.to {
            Truth::Yes
        } else if hi < self.from || lo > self.to {
            Truth::No
        } else {
            Truth::Unknown
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_ymd_matches_evaluate_parts_across_all_calendar_shapes() {
        let range = CompiledDateRange::new(DateRange {
            from: Some(PartialDate {
                year: 2000,
                month: Some(2),
                day: Some(15),
            }),
            to: Some(PartialDate {
                year: 2024,
                month: Some(2),
                day: Some(29),
            }),
        })
        .unwrap();
        for year in [0u16, 1900, 1999, 2000, 2023, 2024, 2025, 2100] {
            for month in [0u8, 1, 2, 3, 4, 12, 13, 15] {
                for day in [0u8, 1, 14, 15, 28, 29, 30, 31, 32] {
                    let expected = range.evaluate_parts(
                        (year != 0).then_some(year),
                        (month != 0).then_some(month),
                        (day != 0).then_some(day),
                    );
                    assert_eq!(
                        range.evaluate_ymd(year, month, day),
                        expected,
                        "ymd=({year},{month},{day})"
                    );
                }
            }
        }
        // Explicit Some(0) in PartialDate remains rejected as undecodable.
        assert_eq!(
            range.evaluate_parts(Some(2024), Some(0), None),
            Err(QueryError::Undecodable("date"))
        );
        assert_eq!(
            range.evaluate_parts(Some(2024), Some(2), Some(0)),
            Err(QueryError::Undecodable("date"))
        );
    }
}

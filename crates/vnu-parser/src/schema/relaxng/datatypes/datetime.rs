//! `AbstractDatetime` and its types (`Date`, `Time`, `DatetimeTz`, `DatetimeLocal`,
//! `TimeDatetime`), plus `Month` and `Week`, which have checks of their own.
//!
//! The patterns are Java's, group numbers included; v.Nu runs with
//! `nu.validator.datatype.warn=true` (the `vnu` command, the servlet's `build.py`
//! arguments and TestRunner), so the "may be mistyped" checks are warnings.

use super::{Html5Datatype, bad, warning};
use regex::{Captures, Regex};
use std::sync::LazyLock;
use vnu_relaxng::DatatypeException;

const DAYS_IN_MONTHS: [i32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// `Integer.parseInt` on a group of ASCII digits (with an optional sign).
fn parse_int(s: &str) -> Option<i32> {
    s.parse().ok()
}

struct Check(&'static str);

impl Check {
    fn year(&self, year: i32) -> Result<(), DatatypeException> {
        if year < 1 {
            Err(bad(self.0, "Year cannot be less than 1."))
        } else if !(1000..3000).contains(&year) {
            Err(warning(bad(self.0, "Year may be mistyped.")))
        } else {
            Ok(())
        }
    }

    fn month_range(&self, month: i32) -> Result<(), DatatypeException> {
        if month < 1 {
            Err(bad(self.0, "Month cannot be less than 1."))
        } else if month > 12 {
            Err(bad(self.0, "Month cannot be greater than 12."))
        } else {
            Ok(())
        }
    }

    fn month(&self, year: &str, month: &str) -> Result<(), DatatypeException> {
        let (Some(year), Some(month)) = (parse_int(year), parse_int(month)) else {
            return Err(bad(self.0, "Year or month out of range."));
        };
        self.month_range(month)?;
        self.year(year)
    }

    fn date(&self, year: &str, month: &str, day: &str) -> Result<(), DatatypeException> {
        let (Some(year), Some(month), Some(day)) =
            (parse_int(year), parse_int(month), parse_int(day))
        else {
            return Err(bad(self.0, "Year, month, or day out of range."));
        };
        self.month_range(month)?;
        if day < 1 {
            return Err(bad(self.0, "Day cannot be less than 1."));
        }
        let leap = year % 400 == 0 || (year % 4 == 0 && year % 100 != 0);
        if day > DAYS_IN_MONTHS[month as usize - 1] && !(day == 29 && month == 2 && leap) {
            return Err(bad(self.0, "Day out of range."));
        }
        self.year(year)
    }

    fn yearless_date(&self, month: &str, day: &str) -> Result<(), DatatypeException> {
        let (Some(month), Some(day)) = (parse_int(month), parse_int(day)) else {
            return Err(bad(self.0, "Month or day out of range."));
        };
        self.month_range(month)?;
        if day < 1 {
            return Err(bad(self.0, "Day cannot be less than 1."));
        }
        Ok(())
    }

    fn week(&self, year: &str, week: &str) -> Result<(), DatatypeException> {
        let (Some(year), Some(week)) = (parse_int(year), parse_int(week)) else {
            return Err(bad(self.0, "Year or week out of range."));
        };
        if week < 1 {
            return Err(bad(self.0, "Week cannot be less than 1."));
        }
        if week > 53 {
            return Err(bad(self.0, "Week cannot be greater than 53."));
        }
        self.year(year)
    }

    fn hour(&self, hour: &str) -> Result<(), DatatypeException> {
        match parse_int(hour) {
            None => Err(bad(self.0, "Hour out of range.")),
            Some(h) if h > 23 => Err(bad(self.0, "Hour cannot be greater than 23.")),
            Some(_) => Ok(()),
        }
    }

    fn minute(&self, minute: &str) -> Result<(), DatatypeException> {
        match parse_int(minute) {
            None => Err(bad(self.0, "Minute out of range.")),
            Some(m) if m > 59 => Err(bad(self.0, "Minute cannot be greater than 59.")),
            Some(_) => Ok(()),
        }
    }

    fn second(&self, second: &str) -> Result<(), DatatypeException> {
        match parse_int(second) {
            None => Err(bad(self.0, "Seconds out of range.")),
            Some(s) if s > 59 => Err(bad(self.0, "Second cannot be greater than 59.")),
            Some(_) => Ok(()),
        }
    }

    fn millisecond(&self, ms: &str) -> Result<(), DatatypeException> {
        if ms.len() > 3 {
            return Err(bad(
                self.0,
                "A fraction of a second must be one, two, or three digits.",
            ));
        }
        Ok(())
    }

    /// Hour, minute and the optional seconds and fraction, groups `first..first + 4`.
    fn time(&self, m: &Captures, first: usize) -> Result<(), DatatypeException> {
        self.hour(&m[first])?;
        self.minute(&m[first + 1])?;
        if let Some(s) = m.get(first + 2) {
            self.second(s.as_str())?;
        }
        if let Some(ms) = m.get(first + 3) {
            self.millisecond(ms.as_str())?;
        }
        Ok(())
    }

    fn tzd(&self, hours: &str, minutes: &str) -> Result<(), DatatypeException> {
        let negative = hours.starts_with('-');
        let hours = hours.strip_prefix('+').unwrap_or(hours);
        let (Some(hours), Some(minutes)) = (parse_int(hours), parse_int(minutes)) else {
            return Err(bad(self.0, "Hours or minutes out of range."));
        };
        if negative && hours == 0 && minutes == 0 {
            return Err(bad(
                self.0,
                "Minus sign not allowed in time zone designator when offset is zero. Use plus sign instead.",
            ));
        }
        if !(-23..=23).contains(&hours) {
            return Err(bad(self.0, "Hours out of range in time zone designator."));
        }
        if minutes > 59 {
            return Err(bad(self.0, "Minutes out of range in time zone designator."));
        }
        if !(-12..=14).contains(&hours) {
            return Err(warning(bad(
                self.0,
                "Hours in time zone designator should be from “-12:00” to ”+14:00”",
            )));
        }
        if !matches!(minutes, 0 | 30 | 45) {
            return Err(warning(bad(
                self.0,
                "Minutes in time zone designator should be either “00”, “30”, or “45”.",
            )));
        }
        Ok(())
    }

    /// `AbstractDatetime.checkValid`.
    fn datetime(&self, pattern: &Regex, s: &str) -> Result<(), DatatypeException> {
        let Some(m) = pattern.captures(s) else {
            return Err(bad(
                self.0,
                format!("The literal did not satisfy the {} format.", self.0),
            ));
        };
        let g = |i: usize| m.get(i).map(|g| g.as_str());
        if let Some(year) = g(1) {
            return self.month(year, &m[2]);
        }
        if let Some(year) = g(3) {
            return self.date(year, &m[4], &m[5]);
        }
        if let Some(month) = g(6) {
            return self.yearless_date(month, &m[7]);
        }
        if g(8).is_some() {
            return self.time(&m, 8);
        }
        if let Some(year) = g(12) {
            self.date(year, &m[13], &m[14])?;
            return self.time(&m, 15);
        }
        if let Some(hours) = g(19) {
            return self.tzd(hours, &m[20]);
        }
        if let Some(year) = g(21) {
            self.date(year, &m[22], &m[23])?;
            self.time(&m, 24)?;
            if let Some(hours) = g(28) {
                self.tzd(hours, &m[29])?;
            }
            return Ok(());
        }
        if let Some(year) = g(30) {
            self.week(year, &m[31])?;
        }
        if let Some(year) = g(32) {
            match parse_int(year) {
                Some(year) => self.year(year)?,
                None => return Err(bad(self.0, "Year out of range.")),
            }
        }
        match g(33).or(g(34)) {
            Some(ms) => self.millisecond(ms),
            None => Ok(()),
        }
    }
}

fn pattern(re: &str) -> Regex {
    Regex::new(re).expect("datetime pattern")
}

static DATE: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^(.){0}(.){0}([0-9]{4,})-([0-9]{2})-([0-9]{2})$"));

static DATETIME_TZ: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"^(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}",
        r"(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}",
        r"([0-9]{4,})-([0-9]{2})-([0-9]{2})[T ]([0-9]{2}):([0-9]{2})",
        r"(?::([0-9]{2})(?:\.([0-9]+))?)?(?:Z|(?:([+-][0-9]{2}):?([0-9]{2})))$"
    ))
});

static DATETIME_LOCAL: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"^(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}(.){0}",
        r"([0-9]{4,})-([0-9]{2})-([0-9]{2})[T ]([0-9]{2}):([0-9]{2})",
        r"(?::([0-9]{2})(?:\.([0-9]{1,3}))?)?$"
    ))
});

static TIME_DATETIME: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"^[ \t\r\n\f]*(?:",
        r"(?:([0-9]{4,})-([0-9]{2}))",
        r"|(?:([0-9]{4,})-([0-9]{2})-([0-9]{2}))",
        r"|(?:([0-9]{2})-([0-9]{2}))",
        r"|(?:([0-9]{2}):([0-9]{2})(?::([0-9]{2})(?:\.([0-9]+))?)?)",
        r"|(?:([0-9]{4,})-([0-9]{2})-([0-9]{2})(?:T| )([0-9]{2}):([0-9]{2})(?::([0-9]{2})(?:\.([0-9]+))?)?)",
        r"|(?:Z|(?:([+-][0-9]{2}):?([0-9]{2})))",
        r"|(?:([0-9]{4,})-([0-9]{2})-([0-9]{2})(?:T| )([0-9]{2}):([0-9]{2})(?::([0-9]{2})(?:\.([0-9]+))?)?(?:Z|(?:([+-][0-9]{2}):?([0-9]{2}))))",
        r"|(?:([0-9]{4,})-W([0-9]{2}))",
        r"|(?:([0-9]{4,}))",
        r"|(?:P(?:(?:[0-9]+D)|(?:(?:[0-9]+D)?T[0-9]+H)|(?:(?:[0-9]+D)?T(?:[0-9]+H)?[0-9]+M)",
        r"|(?:(?:[0-9]+D)?T(?:(?:[0-9]+)H)?(?:(?:[0-9]+)M)?(?:[0-9]+(?:\.([0-9]+))?S))))",
        r"|(?:[ \t\r\n\f]*[0-9]+(?:(?:[ \t\r\n\f]*(?:[Ww]|[Dd]|[Hh]|[Mm]))",
        r"|(?:(?:\.([0-9]+))?[ \t\r\n\f]*[Ss])))+",
        r")[ \t\r\n\f]*$"
    ))
});

static TIME: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^([0-9]{2}):([0-9]{2})(?::([0-9]{2})(?:\.[0-9]{1,3})?)?$"));

static MONTH: LazyLock<Regex> = LazyLock::new(|| pattern(r"^([0-9]{4,})-([0-9]{2})$"));

static WEEK: LazyLock<Regex> = LazyLock::new(|| pattern(r"^([0-9]{4,})-W([0-9]{2})$"));

/// The `AbstractDatetime` types: name and pattern.
pub struct Datetime(pub &'static str, pub &'static LazyLock<Regex>);

pub const DATE_TYPE: Datetime = Datetime("date", &DATE);
pub const DATETIME_TZ_TYPE: Datetime = Datetime("datetime with timezone", &DATETIME_TZ);
pub const DATETIME_LOCAL_TYPE: Datetime = Datetime("local datetime", &DATETIME_LOCAL);
pub const TIME_DATETIME_TYPE: Datetime = Datetime("time-datetime", &TIME_DATETIME);

impl Html5Datatype for Datetime {
    fn name(&self) -> &'static str {
        self.0
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        Check(self.0).datetime(self.1, s)
    }
}

/// `Time` overrides `checkValid`: no fraction check.
pub struct Time;

impl Html5Datatype for Time {
    fn name(&self) -> &'static str {
        "time"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let c = Check(self.name());
        let Some(m) = TIME.captures(s) else {
            return Err(bad(
                self.name(),
                "The literal did not satisfy the format for time.",
            ));
        };
        c.hour(&m[1])?;
        c.minute(&m[2])?;
        if let Some(sec) = m.get(3) {
            c.second(sec.as_str())?;
        }
        Ok(())
    }
}

/// `Month`: an `AbstractDatatype` without the year warning.
pub struct Month;

impl Html5Datatype for Month {
    fn name(&self) -> &'static str {
        "month"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let Some(m) = MONTH.captures(s) else {
            return Err(bad(
                self.name(),
                "The literal did not satisfy the format for month.",
            ));
        };
        // Java's `Integer.parseInt` would throw on overflow; a huge year is valid here.
        let year: i64 = m[1].parse().unwrap_or(i64::MAX);
        let month: i32 = m[2].parse().unwrap_or(0);
        if year < 1 {
            return Err(bad(self.name(), "Year cannot be less than 1."));
        }
        Check(self.name()).month_range(month)
    }
}

/// `Week`: week 53 only in the years that have one.
pub struct Week;

/// `Week.SPECIAL_YEARS`: the years modulo 400 with 53 weeks.
const SPECIAL_YEARS: [i64; 71] = [
    4, 9, 15, 20, 26, 32, 37, 43, 48, 54, 60, 65, 71, 76, 82, 88, 93, 99, 105, 111, 116, 122, 128,
    133, 139, 144, 150, 156, 161, 167, 172, 178, 184, 189, 195, 201, 207, 212, 218, 224, 229, 235,
    240, 246, 252, 257, 263, 268, 274, 280, 285, 291, 296, 303, 308, 314, 320, 325, 331, 336, 342,
    348, 353, 359, 364, 370, 376, 381, 387, 392, 398,
];

impl Html5Datatype for Week {
    fn name(&self) -> &'static str {
        "week"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let Some(m) = WEEK.captures(s) else {
            return Err(bad(
                self.name(),
                "The literal did not satisfy the format for week.",
            ));
        };
        let year: i64 = m[1].parse().unwrap_or(i64::MAX);
        let week: i32 = m[2].parse().unwrap_or(0);
        if year < 1 {
            return Err(bad(self.name(), "Year cannot be less than 1."));
        }
        if week < 1 {
            return Err(bad(self.name(), "Week cannot be less than 1."));
        }
        if week > 53 || (week == 53 && SPECIAL_YEARS.binary_search(&(year % 400)).is_err()) {
            return Err(bad(self.name(), "Week out of range."));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result<T: Html5Datatype>(t: &T, s: &str) -> Option<(String, bool)> {
        t.check(s)
            .err()
            .map(|e| (e.message.unwrap_or_default(), e.warning))
    }

    #[test]
    fn dates() {
        assert_eq!(result(&DATE_TYPE, "2014-02-28"), None);
        assert_eq!(
            result(&DATE_TYPE, "0004-02-29"),
            Some(("Bad date: Year may be mistyped.".into(), true))
        );
        assert_eq!(
            result(&DATE_TYPE, "2014-02-29"),
            Some(("Bad date: Day out of range.".into(), false))
        );
        assert_eq!(
            result(&DATE_TYPE, "2014-2-1"),
            Some((
                "Bad date: The literal did not satisfy the date format.".into(),
                false
            ))
        );
    }

    #[test]
    fn time_datetime() {
        assert_eq!(
            result(&TIME_DATETIME_TYPE, "2011-11-12T00:00:00+08:00"),
            None
        );
        assert_eq!(result(&TIME_DATETIME_TYPE, " PT4H18M3S "), None);
        assert_eq!(result(&TIME_DATETIME_TYPE, "4h 18m 3.5s"), None);
        assert_eq!(
            result(&TIME_DATETIME_TYPE, "2011-11-12T00:00:00-1300"),
            Some((
                "Bad time-datetime: Hours in time zone designator should be from “-12:00” to ”+14:00”".into(),
                true
            ))
        );
        assert_eq!(
            result(&DATETIME_TZ_TYPE, "2011-11-12T00:00:00-00:00").map(|r| r.1),
            Some(false)
        );
    }

    #[test]
    fn weeks() {
        assert_eq!(result(&Week, "2015-W53"), None);
        assert_eq!(
            result(&Week, "2014-W53"),
            Some(("Bad week: Week out of range.".into(), false))
        );
    }
}

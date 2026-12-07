//! The dates a notification's sentence prints, on Copenhagen's clock and in
//! the reader's language. Ported from `formatSuspensionEnd`
//! (`backend/src/modules/groups/suspension.ts`) and `seriesDay` / `seriesWhen`
//! (`backend/src/modules/events/series.ts`).
//!
//! The original asks `Intl` (ICU) to format with the tag `da-DK` for Danish
//! and for Greenlandic (the translator's decision: a date on its own is
//! written as in Danish) and `en-GB` for English. The few patterns it asks for
//! are written out here; the vectors hold them to what ICU printed.

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, Timelike, Utc, Weekday};

use super::Declined;
use crate::locale::Locale;

/// The first year whose clock changes follow today's rule. From 1996 the
/// whole EU turns its clocks at 01:00 UTC on the last Sunday of March and of
/// October; Denmark ended summer time in September before that.
const FIRST_YEAR: i32 = 1996;

/// `new Date(text)` for the one spelling the producers store: an RFC 3339
/// instant (`2026-12-24T10:26:00.000Z`). Anything else is declined: JavaScript
/// reads many more spellings, some of them in the server's own time zone.
pub(super) fn parse_instant(text: &str) -> Result<DateTime<Utc>, Declined> {
    let not_an_instant = || Declined::Date(text.to_owned());
    let bytes = text.as_bytes();
    // `YYYY-MM-DDTHH:MM:SS`, then an optional fraction, then `Z` or `±HH:MM`.
    let shape_ok = bytes.len() >= 20
        && bytes[..19].iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            10 => *b == b'T',
            13 | 16 => *b == b':',
            _ => b.is_ascii_digit(),
        });
    // JavaScript has no leap second: `:60` is an invalid date there.
    if !shape_ok || &bytes[17..19] == b"60" {
        return Err(not_an_instant());
    }
    let rest = &text[19..];
    let zone = match rest.strip_prefix('.') {
        Some(fraction) => {
            let digits = fraction.bytes().take_while(u8::is_ascii_digit).count();
            if digits == 0 {
                return Err(not_an_instant());
            }
            &fraction[digits..]
        }
        None => rest,
    };
    let zone_ok = zone == "Z" || {
        let z = zone.as_bytes();
        z.len() == 6
            && (z[0] == b'+' || z[0] == b'-')
            && z[3] == b':'
            && [1, 2, 4, 5].iter().all(|i| z[*i].is_ascii_digit())
    };
    if !zone_ok {
        return Err(not_an_instant());
    }
    let at = DateTime::parse_from_rfc3339(text)
        .map_err(|_| not_an_instant())?
        .with_timezone(&Utc);
    if at.year() < FIRST_YEAR || at.year() > 9998 {
        return Err(not_an_instant());
    }
    Ok(at)
}

/// The last Sunday of `month`, at 01:00 UTC: when the EU's clocks change.
fn clock_change(year: i32, month: u32) -> Option<NaiveDateTime> {
    let last_day = NaiveDate::from_ymd_opt(year, month + 1, 1)?.pred_opt()?;
    let back = i64::from(last_day.weekday().num_days_from_sunday());
    (last_day - Duration::days(back)).and_hms_opt(1, 0, 0)
}

/// Copenhagen's wall clock at `at`: UTC+1, and UTC+2 in summer time.
fn copenhagen(at: DateTime<Utc>) -> NaiveDateTime {
    let utc = at.naive_utc();
    let summer = match (clock_change(utc.year(), 3), clock_change(utc.year(), 10)) {
        (Some(start), Some(end)) => utc >= start && utc < end,
        _ => false,
    };
    utc + Duration::hours(if summer { 2 } else { 1 })
}

const DA_MONTHS: [&str; 12] = [
    "januar",
    "februar",
    "marts",
    "april",
    "maj",
    "juni",
    "juli",
    "august",
    "september",
    "oktober",
    "november",
    "december",
];
const EN_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// From Monday.
const DA_WEEKDAYS: [&str; 7] = [
    "mandag", "tirsdag", "onsdag", "torsdag", "fredag", "lørdag", "søndag",
];
const EN_WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// `INTL_TAG`: Greenlandic formats a date as Danish does.
fn english(locale: Locale) -> bool {
    locale == Locale::En
}

/// `{day: "numeric", month: "long"}`, with the year when asked: "5. december
/// 2027", "5 December 2027".
fn day_and_month(local: NaiveDateTime, with_year: bool, locale: Locale) -> String {
    let month = local.month0() as usize;
    let mut out = if english(locale) {
        format!("{} {}", local.day(), EN_MONTHS[month])
    } else {
        format!("{}. {}", local.day(), DA_MONTHS[month])
    };
    if with_year {
        out.push_str(&format!(" {}", local.year()));
    }
    out
}

/// `{hour: "2-digit", minute: "2-digit"}`: "17.00", "17:00".
fn time_of_day(local: NaiveDateTime, locale: Locale) -> String {
    let separator = if english(locale) { ':' } else { '.' };
    format!("{:02}{separator}{:02}", local.hour(), local.minute())
}

/// `formatSuspensionEnd`: "22. oktober kl. 11.26", with the year when it is
/// not this one. The years compared are UTC's, as in the original.
pub(super) fn suspension_end(until: DateTime<Utc>, now: DateTime<Utc>, locale: Locale) -> String {
    let local = copenhagen(until);
    let date = day_and_month(local, until.year() != now.year(), locale);
    let at = if english(locale) { "at" } else { "kl." };
    format!("{date} {at} {}", time_of_day(local, locale))
}

/// `seriesDay`: "5. december", with the year when it is not this one. The
/// years compared are Copenhagen's, as in the original.
pub(super) fn series_day(at: DateTime<Utc>, now: DateTime<Utc>, locale: Locale) -> String {
    let local = copenhagen(at);
    day_and_month(local, local.year() != copenhagen(now).year(), locale)
}

/// What `seriesWhen` hands the `seriesWhen` message: the weekday in the
/// reader's language, its position in its month and the time of day.
pub(super) struct SeriesStart {
    /// As the locale's `Intl` tag names it: "tirsdag", "Tuesday".
    pub weekday: &'static str,
    /// 2 for the month's second Tuesday.
    pub nth: u32,
    pub time: String,
}

pub(super) fn series_start(start: DateTime<Utc>, locale: Locale) -> SeriesStart {
    let local = copenhagen(start);
    let weekday = match local.weekday() {
        Weekday::Mon => 0,
        Weekday::Tue => 1,
        Weekday::Wed => 2,
        Weekday::Thu => 3,
        Weekday::Fri => 4,
        Weekday::Sat => 5,
        Weekday::Sun => 6,
    };
    SeriesStart {
        weekday: if english(locale) {
            EN_WEEKDAYS[weekday]
        } else {
            DA_WEEKDAYS[weekday]
        },
        nth: local.day().div_ceil(7),
        time: time_of_day(local, locale),
    }
}

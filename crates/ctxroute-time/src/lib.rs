//! Instants as Node writes them: `new Date(ms).toISOString()`, the one clock format every journal
//! and store of ctxroute records. The civil date is computed from the epoch day count (Howard
//! Hinnant's `civil_from_days`, proleptic Gregorian calendar, exactly ECMA-262's date model).
//! Years outside 0..=9999 take ECMAScript's expanded form: a sign and six digits.
#![forbid(unsafe_code)]

use std::time::{SystemTime, UNIX_EPOCH};

/// ECMA-262's time value bound: 8.64e15 ms on either side of the epoch.
pub const MAX_TIME_MS: i64 = 8_640_000_000_000_000;

/// Milliseconds since the epoch, as `Date.now()`.
pub fn now_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_millis() as i64,
        Err(e) => -(e.duration().as_millis() as i64),
    }
}

/// `new Date().toISOString()`.
pub fn iso_now() -> String {
    iso_from_ms(now_ms()).unwrap_or_default()
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// `new Date(ms).toISOString()`, or `None` where Node throws `RangeError: Invalid time value`.
pub fn iso_from_ms(ms: i64) -> Option<String> {
    if !(-MAX_TIME_MS..=MAX_TIME_MS).contains(&ms) {
        return None;
    }
    let days = ms.div_euclid(86_400_000);
    let in_day = ms.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let (h, mi, s, milli) = (in_day / 3_600_000, in_day / 60_000 % 60, in_day / 1000 % 60, in_day % 1000);
    let year = if (0..=9999).contains(&y) { format!("{y:04}") } else { format!("{}{:06}", if y < 0 { '-' } else { '+' }, y.abs()) };
    Some(format!("{year}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{milli:03}Z"))
}

//! Date / time utilities for the global `Date` builtin.
//!
//! ECMAScript models time as an IEEE-754 epoch-millisecond number; `NaN`
//! denotes an invalid date.  This module is deliberately timezone-free:
//! without a tz database the host is treated as UTC, so the "local" accessors
//! mirror the UTC ones.  All component arithmetic is done in integers and is
//! normalised the same way `MakeDay` / `MakeTime` in the spec normalise it.

const MS_PER_DAY: i64 = 86_400_000;
/// `TimeClip` limit (100,000,000 days either side of the epoch).
const MAX_TIME: f64 = 8.64e15;

const WEEKDAY_NAMES: [&str; 7] = [
    "Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat",
];
const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun",
    "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Broken-down date components.  `month` is 1..=12, `day` is 1..=31 and
/// `weekday` is 0 (Sunday) ..= 6 (Saturday).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateComponents {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub millisecond: u32,
    pub weekday: u32,
}

/// Howard Hinnant's civil-from-days algorithm (proleptic Gregorian, UTC).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m, d)
}

/// Inverse of `civil_from_days`.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month as i64 + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// ECMAScript `TimeClip`: truncate to an integer, and map anything outside
/// the representable range (or non-finite) to NaN.
pub fn clip(t: f64) -> f64 {
    if t.is_finite() && t.abs() <= MAX_TIME {
        let v = t.trunc();
        if v == 0.0 { 0.0 } else { v }
    } else {
        f64::NAN
    }
}

/// Split an epoch-millisecond time value into components (UTC / host-local).
/// Returns `None` for an invalid date.
pub fn components_from_ms(ms: f64) -> Option<DateComponents> {
    if !ms.is_finite() {
        return None;
    }
    let value = ms.trunc() as i64;
    let days = value.div_euclid(MS_PER_DAY);
    let rem = value.rem_euclid(MS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    Some(DateComponents {
        year,
        month,
        day,
        hour: (rem / 3_600_000) as u32,
        minute: ((rem % 3_600_000) / 60_000) as u32,
        second: ((rem % 60_000) / 1_000) as u32,
        millisecond: (rem % 1_000) as u32,
        weekday: (days + 4).rem_euclid(7) as u32,
    })
}

/// Build a time value from components, normalising out-of-range fields the
/// way the spec's `MakeDay` / `MakeTime` do.  `month_index` is 0-based.
pub fn normalize_time(
    year: i64,
    month_index: i64,
    date: i64,
    hour: i64,
    minute: i64,
    second: i64,
    millisecond: i64,
) -> f64 {
    // Guard against saturating i64 conversions for absurd inputs; such dates
    // are outside the representable range anyway.
    if !(-1_000_000_000..=1_000_000_000).contains(&year) {
        return f64::NAN;
    }
    let month_zero = month_index.rem_euclid(12);
    let years = year + month_index.div_euclid(12);
    let days = days_from_civil(years, month_zero as u32 + 1, 1) as i128 + date as i128 - 1;
    let total = days * MS_PER_DAY as i128
        + hour as i128 * 3_600_000
        + minute as i128 * 60_000
        + second as i128 * 1_000
        + millisecond as i128;
    clip(total as f64)
}

/// Build a time value from components (no 0..99 -> 1900 remapping).
pub fn time_from_components(c: &DateComponents) -> f64 {
    normalize_time(
        c.year,
        c.month as i64 - 1,
        c.day as i64,
        c.hour as i64,
        c.minute as i64,
        c.second as i64,
        c.millisecond as i64,
    )
}

/// `MakeTime` / `Date` constructor with the 0..99 -> 1900 year remapping.
/// Each argument is already converted to a number by the caller; a non-finite
/// argument yields an invalid date.
pub fn make_time(args: &[f64]) -> f64 {
    if args.iter().any(|n| !n.is_finite()) {
        return f64::NAN;
    }
    let mut values = [0.0f64; 7];
    if args.len() <= 2 {
        values[2] = 1.0;
    }
    for (i, slot) in values.iter_mut().enumerate() {
        if let Some(n) = args.get(i) {
            *slot = n.trunc();
        }
    }
    let year = values[0] as i64;
    let year = if (0..=99).contains(&year) { year + 1900 } else { year };
    normalize_time(
        year,
        values[1] as i64,
        values[2] as i64,
        values[3] as i64,
        values[4] as i64,
        values[5] as i64,
        values[6] as i64,
    )
}

fn pad(value: u64, width: usize) -> String {
    format!("{value:0width$}")
}

fn year_string(year: i64) -> String {
    if (0..=9999).contains(&year) {
        pad(year as u64, 4)
    } else {
        let sign = if year < 0 { '-' } else { '+' };
        let magnitude = year.unsigned_abs();
        let digits = pad(magnitude, 6);
        format!("{sign}{digits}")
    }
}

/// `Date.prototype.toISOString` (`YYYY-MM-DDTHH:mm:ss.sssZ`).
pub fn to_iso_string(ms: f64) -> String {
    match components_from_ms(ms) {
        None => "Invalid Date".to_string(),
        Some(c) => format!(
            "{}-{}-{}T{}:{}:{}.{}Z",
            year_string(c.year),
            pad(c.month as u64, 2),
            pad(c.day as u64, 2),
            pad(c.hour as u64, 2),
            pad(c.minute as u64, 2),
            pad(c.second as u64, 2),
            pad(c.millisecond as u64, 3),
        ),
    }
}

/// `Date.prototype.toUTCString` (RFC 1123 / HTTP-date).
pub fn to_utc_string(ms: f64) -> String {
    match components_from_ms(ms) {
        None => "Invalid Date".to_string(),
        Some(c) => format!(
            "{}, {} {} {} {:02}:{:02}:{:02} GMT",
            WEEKDAY_NAMES[c.weekday as usize],
            c.day,
            MONTH_NAMES[(c.month - 1) as usize],
            year_string(c.year),
            c.hour,
            c.minute,
            c.second,
        ),
    }
}

/// `Date.prototype.toDateString`.
pub fn to_date_string(ms: f64) -> String {
    match components_from_ms(ms) {
        None => "Invalid Date".to_string(),
        Some(c) => format!(
            "{} {} {} {}",
            WEEKDAY_NAMES[c.weekday as usize],
            MONTH_NAMES[(c.month - 1) as usize],
            pad(c.day as u64, 2),
            year_string(c.year),
        ),
    }
}

/// `Date.prototype.toTimeString` (the host is UTC, so the offset is +0000).
pub fn to_time_string(ms: f64) -> String {
    match components_from_ms(ms) {
        None => "Invalid Date".to_string(),
        Some(c) => format!(
            "{:02}:{:02}:{:02} GMT+0000 (Coordinated Universal Time)",
            c.hour, c.minute, c.second,
        ),
    }
}

/// `Date.prototype.toString`.
pub fn to_string(ms: f64) -> String {
    if !ms.is_finite() {
        return "Invalid Date".to_string();
    }
    format!("{} {}", to_date_string(ms), to_time_string(ms))
}

fn read_digits(bytes: &[u8], pos: &mut usize, min: usize, max: usize) -> Option<i64> {
    let start = *pos;
    while *pos < bytes.len() && bytes[*pos].is_ascii_digit() && *pos - start < max {
        *pos += 1;
    }
    if *pos - start < min {
        return None;
    }
    let mut value = 0i64;
    for &b in &bytes[start..*pos] {
        value = value.checked_mul(10)?.checked_add((b - b'0') as i64)?;
    }
    Some(value)
}

fn month_index(name: &[u8]) -> Option<i64> {
    MONTH_NAMES.iter().position(|m| m.as_bytes() == name).map(|i| i as i64)
}

/// Parse an ISO-8601 date/time string (the subset required by ECMAScript),
/// with a few common legacy forms accepted as a convenience.
pub fn parse(input: &str) -> f64 {
    let s = input.trim();
    if s.is_empty() {
        return f64::NAN;
    }
    if let Some(ms) = parse_iso(s) {
        return clip(ms);
    }
    parse_legacy(s).map(clip).unwrap_or(f64::NAN)
}

fn parse_iso(s: &str) -> Option<f64> {
    let bytes = s.as_bytes();
    let mut pos = 0usize;
    // Extended years carry an explicit sign; plain years are 4 digits.
    let sign = match bytes.first() {
        Some(b'+') => { pos = 1; 1i64 }
        Some(b'-') => { pos = 1; -1i64 }
        _ => 1i64,
    };
    let (min_year, max_year) = if pos == 1 { (4, 6) } else { (4, 4) };
    let year = sign * read_digits(bytes, &mut pos, min_year, max_year)?;

    let mut month = 1i64;
    let mut date = 1i64;
    if bytes.get(pos) == Some(&b'-') {
        pos += 1;
        month = read_digits(bytes, &mut pos, 2, 2)? - 1;
        if bytes.get(pos) == Some(&b'-') {
            pos += 1;
            date = read_digits(bytes, &mut pos, 2, 2)?;
        }
    }

    let (mut hour, mut minute, mut second, mut millisecond) = (0i64, 0i64, 0i64, 0i64);
    if matches!(bytes.get(pos), Some(b'T') | Some(b' ')) {
        pos += 1;
        hour = read_digits(bytes, &mut pos, 2, 2)?;
        if bytes.get(pos) == Some(&b':') {
            pos += 1;
            minute = read_digits(bytes, &mut pos, 2, 2)?;
            if bytes.get(pos) == Some(&b':') {
                pos += 1;
                second = read_digits(bytes, &mut pos, 2, 2)?;
                if bytes.get(pos) == Some(&b'.') {
                    pos += 1;
                    millisecond = read_digits(bytes, &mut pos, 1, 3)?;
                    while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                        pos += 1; // extra fractional digits are ignored
                    }
                }
            }
        }
    }

    // Timezone designator: Z, +HH:MM / -HH:MM (or +HHMM).
    let mut offset_minutes = 0i64;
    match bytes.get(pos) {
        Some(b'Z') => pos += 1,
        Some(b'+') | Some(b'-') => {
            let tz_sign = if bytes[pos] == b'-' { -1 } else { 1 };
            pos += 1;
            let tz_hour = read_digits(bytes, &mut pos, 2, 2)?;
            let tz_minute = if bytes.get(pos) == Some(&b':') {
                pos += 1;
                read_digits(bytes, &mut pos, 2, 2)?
            } else {
                read_digits(bytes, &mut pos, 2, 2)?
            };
            offset_minutes = tz_sign * (tz_hour * 60 + tz_minute);
        }
        _ => {}
    }
    if pos != bytes.len() {
        return None;
    }

    let base = make_time(&[
        year as f64,
        month as f64,
        date as f64,
        hour as f64,
        minute as f64,
        second as f64,
        millisecond as f64,
    ]);
    if base.is_nan() {
        return None;
    }
    Some(base - offset_minutes as f64 * 60_000.0)
}

/// Accept `Wed, 21 Oct 2015 07:28:00 GMT`, `21 Oct 2015 07:28:00 GMT` and
/// `Oct 21 2015` / `21 Oct 2015` / `2015/10/21`.
fn parse_legacy(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.split(|c: char| c == ' ' || c == ',' || c == '/').filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    // Numeric YYYY/MM/DD form.
    if parts.len() == 3 && parts[0].len() == 4 && parts[0].bytes().all(|b| b.is_ascii_digit()) {
        let y: f64 = parts[0].parse().ok()?;
        let m: f64 = parts[1].parse().ok()?;
        let d: f64 = parts[2].parse().ok()?;
        return Some(make_time(&[y, m - 1.0, d, 0.0, 0.0, 0.0, 0.0]));
    }
    let mut idx = 0usize;
    // Optional weekday prefix ("Wed").
    if month_index(parts[0].as_bytes()).is_none() && parts[0].len() == 3 && parts[0].bytes().all(|b| b.is_ascii_alphabetic()) {
        idx += 1;
    }
    let day: f64;
    let month: i64;
    let year: f64;
    if let Some(m) = month_index(parts[idx].as_bytes()) {
        month = m;
        day = parts[idx + 1].trim_end_matches(',').parse().ok()?;
        year = parts[idx + 2].parse().ok()?;
    } else {
        day = parts[idx].parse().ok()?;
        month = month_index(parts[idx + 1].as_bytes())?;
        year = parts[idx + 2].parse().ok()?;
    }
    idx += 3;
    let mut hour = 0.0;
    let mut minute = 0.0;
    let mut second = 0.0;
    if parts.len() > idx && parts[idx].contains(':') {
        let clock: Vec<&str> = parts[idx].split(':').collect();
        hour = clock.first()?.parse().ok()?;
        minute = clock.get(1)?.parse().ok()?;
        second = clock.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    Some(make_time(&[year, month as f64, day, hour, minute, second, 0.0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_components() {
        let c = components_from_ms(0.0).unwrap();
        assert_eq!((c.year, c.month, c.day, c.hour), (1970, 1, 1, 0));
        assert_eq!(c.weekday, 4); // Thursday
        assert_eq!(to_iso_string(0.0), "1970-01-01T00:00:00.000Z");
    }

    #[test]
    fn iso_roundtrip() {
        let ms = parse("2015-10-21T07:28:00.000Z");
        assert_eq!(to_iso_string(ms), "2015-10-21T07:28:00.000Z");
        assert_eq!(to_utc_string(ms), "Wed, 21 Oct 2015 07:28:00 GMT");
    }

    #[test]
    fn normalisation() {
        assert_eq!(to_iso_string(make_time(&[2020.0, 1.0, 30.0, 0.0, 0.0, 0.0, 0.0])), "2020-03-01T00:00:00.000Z");
        assert_eq!(to_iso_string(make_time(&[99.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0])), "1999-01-01T00:00:00.000Z");
    }
}

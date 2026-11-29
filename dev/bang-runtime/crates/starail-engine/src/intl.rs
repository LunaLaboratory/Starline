//! Minimal, ICU-free `Intl` helpers used by `vm.rs`.
//!
//! This module is intentionally deterministic and dependency-light. It implements
//! only the supported subset documented in `dev/bang-runtime/INTL.md`:
//!
//! - `NumberFormat`: decimal / percent / currency with grouping and fraction digits.
//! - `DateTimeFormat`: numeric/2-digit UTC date & time components from an epoch-ms
//!   number or an ISO-8601 date string.
//! - `Collator`: code-unit comparison with `sensitivity`, `numeric` and `caseFirst`.
//!
//! All functions here are pure (no VM / heap access) so they can be unit tested in
//! isolation. Locale strings are canonicalised structurally (BCP-47 shape only);
//! no locale data or translations are consulted.

/// Which Intl constructor an instance belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntlKind {
    NumberFormat,
    DateTimeFormat,
    Collator,
}

/// Resolved options for a single Intl instance. Stored in the VM side table keyed
/// by the instance's heap index.
#[derive(Debug, Clone)]
pub struct IntlConfig {
    pub kind: IntlKind,
    pub locale: String,

    // NumberFormat
    pub style: String,
    pub currency: Option<String>,
    pub min_fraction: u32,
    pub max_fraction: u32,
    /// True when the caller explicitly supplied `maximumFractionDigits`.
    pub max_fraction_explicit: bool,
    pub use_grouping: bool,

    // DateTimeFormat ("numeric" | "2-digit" | None)
    pub year: Option<String>,
    pub month: Option<String>,
    pub day: Option<String>,
    pub hour: Option<String>,
    pub minute: Option<String>,
    pub second: Option<String>,
    pub hour12: bool,

    // Collator
    pub sensitivity: String,
    pub numeric: bool,
    pub case_first: String,
}

impl IntlConfig {
    /// Defaults for the given constructor, before user options are applied.
    pub fn new(kind: IntlKind) -> Self {
        Self {
            kind,
            locale: "en-US".to_string(),
            style: "decimal".to_string(),
            currency: None,
            min_fraction: 0,
            max_fraction: 3,
            max_fraction_explicit: false,
            use_grouping: true,
            year: None,
            month: None,
            day: None,
            hour: None,
            minute: None,
            second: None,
            hour12: false,
            sensitivity: "variant".to_string(),
            numeric: false,
            case_first: "default".to_string(),
        }
    }

    /// Finalise NumberFormat fraction limits: the spec clamps `max` up to `min`,
    /// and the default maxima differ by style.
    pub fn finalize_number_format(&mut self) {
        let default_max = match self.style.as_str() {
            "percent" => 0,
            "currency" => 2,
            _ => 3,
        };
        if !self.max_fraction_explicit && self.max_fraction != default_max {
            self.max_fraction = default_max;
        }
        if self.min_fraction > self.max_fraction {
            self.max_fraction = self.min_fraction;
        }
    }

    pub fn has_date_components(&self) -> bool {
        self.year.is_some() || self.month.is_some() || self.day.is_some()
    }

    pub fn has_time_components(&self) -> bool {
        self.hour.is_some() || self.minute.is_some() || self.second.is_some()
    }
}

/// Structurally canonicalise a BCP-47-like tag. Returns `Err` for malformed
/// input (caller converts that to a JS `RangeError`).
pub fn canonicalize_locale(tag: &str) -> Result<String, ()> {
    let tag = tag.trim();
    if tag.is_empty() {
        return Err(());
    }
    let parts: Vec<&str> = tag.split('-').collect();
    if parts.is_empty() || parts.len() > 4 {
        return Err(());
    }
    let first = parts[0];
    if first.len() < 2 || first.len() > 3 || !first.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(());
    }
    let mut out: Vec<String> = Vec::new();
    out.push(first.to_ascii_lowercase());
    for (i, part) in parts.iter().enumerate().skip(1) {
        if part.is_empty() || part.len() > 8 || !part.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(());
        }
        if i == 1 && part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()) {
            out.push(part.to_ascii_uppercase()); // region
        } else {
            out.push(part.to_string());
        }
    }
    Ok(out.join("-"))
}

/// Insert thousands separators into an unsigned integer digit string.
fn group_digits(digits: &str) -> String {
    if digits.len() <= 3 {
        return digits.to_string();
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Format a number according to the resolved NumberFormat config.
pub fn format_number(cfg: &IntlConfig, n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n.is_sign_negative() { "-∞" } else { "∞" }.to_string();
    }
    let negative = n.is_sign_negative() && n != 0.0;
    let mut value = n.abs();
    if cfg.style == "percent" {
        value *= 100.0;
    }

    let max = cfg.max_fraction as usize;
    let min = cfg.min_fraction as usize;
    // Round half-up (ECMAScript's Number::toFixed-style behaviour) before the
    // fixed-precision formatting, which itself would round half-to-even.
    let factor = 10f64.powi(max as i32);
    value = (value * factor).round() / factor;
    let mut body = format!("{:.*}", max, value);
    if max > 0 {
        let cut = body.find('.').unwrap_or(body.len());
        let frac_len = body.len() - cut - 1;
        if frac_len > min {
            // Trim trailing zeros, but keep at least `min` fraction digits.
            let trimmed = body[cut + 1..].trim_end_matches('0').len();
            body.truncate(cut + 1 + trimmed.max(min));
        }
    }
    let (int_part, frac_part) = match body.find('.') {
        Some(p) => (&body[..p], Some(&body[p + 1..])),
        None => (body.as_str(), None),
    };
    let int_out = if cfg.use_grouping {
        group_digits(int_part)
    } else {
        int_part.to_string()
    };
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    out.push_str(&int_out);
    if let Some(frac) = frac_part {
        if !frac.is_empty() {
            out.push('.');
            out.push_str(frac);
        }
    }
    match cfg.style.as_str() {
        "percent" => out.push('%'),
        "currency" => {
            let code = cfg.currency.as_deref().unwrap_or("USD");
            out = format!("{code} {out}");
        }
        _ => {}
    }
    out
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
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month as i64 + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn pad(value: u64, digits: u32) -> String {
    if digits == 2 {
        format!("{value:02}")
    } else {
        value.to_string()
    }
}

/// Format an epoch-millisecond timestamp according to the resolved
/// DateTimeFormat config. All components are UTC (no locale data / time zones).
pub fn format_date(cfg: &IntlConfig, epoch_ms: f64) -> String {
    if !epoch_ms.is_finite() {
        return "Invalid Date".to_string();
    }
    let ms = epoch_ms as i64;
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    let hour = (rem / 3_600_000) as u32;
    let minute = ((rem % 3_600_000) / 60_000) as u32;
    let second = ((rem % 60_000) / 1_000) as u32;

    let (show_date, show_time) = if !cfg.has_date_components() && !cfg.has_time_components() {
        (true, false) // spec default: numeric year/month/day
    } else {
        (cfg.has_date_components(), cfg.has_time_components())
    };

    let mut date_parts: Vec<String> = Vec::new();
    if show_date {
        let yopt = cfg.year.as_deref().unwrap_or("numeric");
        let mopt = cfg.month.as_deref().unwrap_or("numeric");
        let dopt = cfg.day.as_deref().unwrap_or("numeric");
        if yopt == "2-digit" {
            date_parts.push(format!("{:02}", year.rem_euclid(100)));
        } else {
            date_parts.push(year.to_string());
        }
        date_parts.push(pad(month as u64, if mopt == "2-digit" { 2 } else { 0 }));
        date_parts.push(pad(day as u64, if dopt == "2-digit" { 2 } else { 0 }));
    }

    let mut time_parts: Vec<String> = Vec::new();
    let mut am_pm: Option<&str> = None;
    if show_time {
        // Only explicitly requested time components are emitted.
        if let Some(hopt) = cfg.hour.as_deref() {
            if cfg.hour12 {
                let h12 = if hour % 12 == 0 { 12 } else { hour % 12 };
                am_pm = Some(if hour < 12 { "AM" } else { "PM" });
                time_parts.push(pad(h12 as u64, if hopt == "2-digit" { 2 } else { 0 }));
            } else {
                time_parts.push(pad(hour as u64, if hopt == "2-digit" { 2 } else { 0 }));
            }
        }
        if let Some(mopt) = cfg.minute.as_deref() {
            time_parts.push(pad(minute as u64, if mopt == "2-digit" { 2 } else { 0 }));
        }
        if let Some(sopt) = cfg.second.as_deref() {
            time_parts.push(pad(second as u64, if sopt == "2-digit" { 2 } else { 0 }));
        }
    }

    let mut out = String::new();
    if !date_parts.is_empty() {
        out.push_str(&date_parts.join("-"));
    }
    if !time_parts.is_empty() {
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push_str(&time_parts.join(":"));
        if let Some(suffix) = am_pm {
            out.push(' ');
            out.push_str(suffix);
        }
    }
    out
}

/// Parse a minimal ISO-8601 date / datetime string into epoch milliseconds (UTC).
/// Timezone suffixes are accepted but ignored (treated as UTC).
pub fn parse_iso_date(s: &str) -> Option<f64> {
    let s = s.trim();
    let date = s.get(0..10)?;
    let bytes = date.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: i64 = date.get(0..4)?.parse().ok()?;
    let month: u32 = date.get(5..7)?.parse().ok()?;
    let day: u32 = date.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut hour = 0u32;
    let mut minute = 0u32;
    let mut second = 0u32;
    if s.len() > 10 {
        let rest = &s[10..];
        if !rest.starts_with('T') && !rest.starts_with(' ') {
            return None;
        }
        let time = &rest[1..];
        let h: u32 = time.get(0..2)?.parse().ok()?;
        let m: u32 = time.get(3..5)?.parse().ok()?;
        let sec: u32 = time.get(6..8)?.parse().ok()?;
        if time.as_bytes().get(2) != Some(&b':') || time.as_bytes().get(5) != Some(&b':') {
            return None;
        }
        if h > 23 || m > 59 || sec > 59 {
            return None;
        }
        hour = h;
        minute = m;
        second = sec;
    }
    let days = days_from_civil(year, month, day);
    Some((days as f64) * 86_400_000.0 + (hour as f64) * 3_600_000.0
        + (minute as f64) * 60_000.0 + (second as f64) * 1_000.0)
}

fn is_combining(c: char) -> bool {
    let u = c as u32;
    (0x0300..=0x036f).contains(&u) || (0x1ab0..=0x1aff).contains(&u)
}

fn normalize_for_compare(cfg: &IntlConfig, s: &str) -> String {
    let ignore_case = matches!(cfg.sensitivity.as_str(), "base" | "case");
    let ignore_accents = matches!(cfg.sensitivity.as_str(), "base" | "accent");
    let mut out = String::new();
    for ch in s.chars() {
        if ignore_accents && is_combining(ch) {
            continue;
        }
        if ignore_case {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn cmp_numeric(a: &str, b: &str) -> i8 {
    // Compare digit runs numerically, other runs lexicographically.
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let (mut i, mut j) = (0usize, 0usize);
    while i < ac.len() && j < bc.len() {
        if ac[i].is_ascii_digit() && bc[j].is_ascii_digit() {
            let si = i;
            let sj = j;
            while i < ac.len() && ac[i].is_ascii_digit() { i += 1; }
            while j < bc.len() && bc[j].is_ascii_digit() { j += 1; }
            let na: u128 = ac[si..i].iter().collect::<String>().parse().unwrap_or(u128::MAX);
            let nb: u128 = bc[sj..j].iter().collect::<String>().parse().unwrap_or(u128::MAX);
            if na < nb { return -1; }
            if na > nb { return 1; }
        } else {
            if ac[i] < bc[j] { return -1; }
            if ac[i] > bc[j] { return 1; }
            i += 1;
            j += 1;
        }
    }
    if ac.len() < bc.len() { -1 } else if ac.len() > bc.len() { 1 } else { 0 }
}

/// Compare two strings with the resolved Collator config. Returns -1, 0 or 1.
pub fn compare_strings(cfg: &IntlConfig, a: &str, b: &str) -> i8 {
    let na = normalize_for_compare(cfg, a);
    let nb = normalize_for_compare(cfg, b);
    let ord = if cfg.numeric {
        cmp_numeric(&na, &nb)
    } else if na < nb {
        -1
    } else if na > nb {
        1
    } else {
        0
    };
    if ord != 0 {
        return ord;
    }
    // caseFirst is only observable when case was ignored by sensitivity.
    if matches!(cfg.sensitivity.as_str(), "base" | "accent") && cfg.case_first != "default" {
        // ASCII upper-case code points are smaller than lower-case ones, so a
        // plain comparison gives upper-first; reversing gives lower-first.
        if cfg.case_first == "upper" {
            if a < b { return -1; }
            if a > b { return 1; }
        } else {
            if b < a { return -1; }
            if b > a { return 1; }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_canonicalization() {
        assert_eq!(canonicalize_locale("ja-jp").unwrap(), "ja-JP");
        assert_eq!(canonicalize_locale("EN-us").unwrap(), "en-US");
        assert!(canonicalize_locale("!bad").is_err());
    }

    #[test]
    fn number_formats() {
        let mut cfg = IntlConfig::new(IntlKind::NumberFormat);
        cfg.finalize_number_format();
        assert_eq!(format_number(&cfg, 1234.5678), "1,234.568");
        cfg.use_grouping = false;
        assert_eq!(format_number(&cfg, 1234.5), "1234.5");
        cfg.style = "percent".into();
        cfg.max_fraction = 0;
        assert_eq!(format_number(&cfg, 0.125), "13%");
        cfg.style = "currency".into();
        cfg.currency = Some("JPY".into());
        cfg.use_grouping = true;
        cfg.min_fraction = 0;
        cfg.max_fraction = 0;
        assert_eq!(format_number(&cfg, 1234.0), "JPY 1,234");
    }

    #[test]
    fn date_roundtrip_and_components() {
        let ms = parse_iso_date("2024-02-29T12:34:56Z").unwrap();
        let mut cfg = IntlConfig::new(IntlKind::DateTimeFormat);
        assert_eq!(format_date(&cfg, ms), "2024-2-29");
        cfg.year = Some("numeric".into());
        cfg.month = Some("2-digit".into());
        cfg.day = Some("2-digit".into());
        cfg.hour = Some("2-digit".into());
        cfg.minute = Some("2-digit".into());
        cfg.second = Some("2-digit".into());
        assert_eq!(format_date(&cfg, ms), "2024-02-29, 12:34:56");
    }

    #[test]
    fn collator_sensitivity_and_numeric() {
        let mut cfg = IntlConfig::new(IntlKind::Collator);
        cfg.sensitivity = "base".into();
        assert_eq!(compare_strings(&cfg, "a", "A"), 0);
        cfg.sensitivity = "variant".into();
        // Code-unit order puts upper-case before lower-case.
        assert_eq!(compare_strings(&cfg, "a", "A"), 1);
        cfg.numeric = true;
        assert_eq!(compare_strings(&cfg, "item2", "item10"), -1);
    }
}

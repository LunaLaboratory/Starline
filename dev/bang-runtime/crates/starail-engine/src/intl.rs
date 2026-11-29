//! ICU-free `Intl` helpers used by `vm.rs` (conformance-expanded subset).
//!
//! This module is intentionally deterministic and dependency-light. It implements
//! the supported subset documented in `dev/bang-runtime/INTL.md`:
//!
//! - `NumberFormat`: decimal / percent / currency / scientific / engineering /
//!   compact notation, fraction / integer digits, grouping, sign display,
//!   currency display and `formatToParts`.
//! - `DateTimeFormat`: numeric/2-digit/named date & time components, weekday,
//!   era, quarter, fractional seconds, `dateStyle`/`timeStyle`, fixed offsets
//!   and a small IANA zone table (with US/EU daylight-saving rules), and
//!   `formatToParts`.
//! - `Collator`: code-unit comparison with `sensitivity`, `numeric`,
//!   `caseFirst` and `ignorePunctuation`.
//!
//! All functions here are pure (no VM / heap access) so they can be unit tested in
//! isolation. Locale strings are canonicalised structurally (BCP-47 shape only);
//! no locale data or translations are consulted beyond the small English
//! month/weekday tables.

/// Which Intl constructor an instance belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntlKind {
    NumberFormat,
    DateTimeFormat,
    Collator,
}

/// `useGrouping` values. `Auto` is the locale-driven default; the legacy
/// boolean option maps `true` to `Always` and `false` to `Off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grouping {
    Always,
    Auto,
    Min2,
    Off,
}

impl Grouping {
    pub fn is_off(self) -> bool {
        self == Grouping::Off
    }

    pub fn applies_to(self, integer_digits: usize) -> bool {
        match self {
            Grouping::Always | Grouping::Auto => true,
            Grouping::Min2 => integer_digits > 2,
            Grouping::Off => false,
        }
    }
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
    pub currency_display: String,
    pub currency_sign: String,
    pub notation: String,
    pub compact_display: String,
    pub sign_display: String,
    pub min_integer: u32,
    pub min_fraction: u32,
    pub max_fraction: u32,
    /// True when the caller explicitly supplied `minimumFractionDigits`.
    pub min_fraction_explicit: bool,
    /// True when the caller explicitly supplied `maximumFractionDigits`.
    pub max_fraction_explicit: bool,
    /// Legacy boolean mirror of `useGrouping` (kept for resolvedOptions).
    pub use_grouping: bool,
    pub grouping: Grouping,
    pub numbering_system: String,

    // DateTimeFormat ("numeric" | "2-digit" | "narrow" | "short" | "long")
    pub year: Option<String>,
    pub month: Option<String>,
    pub day: Option<String>,
    pub hour: Option<String>,
    pub minute: Option<String>,
    pub second: Option<String>,
    pub weekday: Option<String>,
    pub era: Option<String>,
    pub quarter: Option<String>,
    pub fractional_second_digits: Option<u32>,
    pub hour12: bool,
    pub hour_cycle: Option<String>,
    pub time_zone: String,
    pub time_zone_name: Option<String>,
    pub calendar: String,
    pub date_style: Option<String>,
    pub time_style: Option<String>,

    // Collator
    pub sensitivity: String,
    pub numeric: bool,
    pub case_first: String,
    pub ignore_punctuation: bool,
    pub usage: String,
    pub collation: String,
    pub locale_matcher: String,
}

impl IntlConfig {
    /// Defaults for the given constructor, before user options are applied.
    pub fn new(kind: IntlKind) -> Self {
        Self {
            kind,
            locale: "en-US".to_string(),

            style: "decimal".to_string(),
            currency: None,
            currency_display: "code".to_string(),
            currency_sign: "standard".to_string(),
            notation: "standard".to_string(),
            compact_display: "short".to_string(),
            sign_display: "auto".to_string(),
            min_integer: 1,
            min_fraction: 0,
            max_fraction: 3,
            min_fraction_explicit: false,
            max_fraction_explicit: false,
            use_grouping: true,
            grouping: Grouping::Auto,
            numbering_system: "latn".to_string(),

            year: None,
            month: None,
            day: None,
            hour: None,
            minute: None,
            second: None,
            weekday: None,
            era: None,
            quarter: None,
            fractional_second_digits: None,
            hour12: false,
            hour_cycle: None,
            time_zone: "UTC".to_string(),
            time_zone_name: None,
            calendar: "gregory".to_string(),
            date_style: None,
            time_style: None,

            sensitivity: "variant".to_string(),
            numeric: false,
            case_first: "default".to_string(),
            ignore_punctuation: false,
            usage: "sort".to_string(),
            collation: "default".to_string(),
            locale_matcher: "best fit".to_string(),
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
        // Spec: currency defaults `minimumFractionDigits` to the currency's
        // digits (2 in this subset) unless the caller supplied it.
        if !self.min_fraction_explicit && self.style == "currency" {
            self.min_fraction = default_max;
        }
        if self.min_fraction > self.max_fraction {
            self.max_fraction = self.min_fraction;
        }
        if self.min_integer < 1 {
            self.min_integer = 1;
        }
    }

    pub fn has_date_components(&self) -> bool {
        self.year.is_some()
            || self.month.is_some()
            || self.day.is_some()
            || self.weekday.is_some()
            || self.era.is_some()
            || self.quarter.is_some()
    }

    pub fn has_time_components(&self) -> bool {
        self.hour.is_some()
            || self.minute.is_some()
            || self.second.is_some()
            || self.fractional_second_digits.is_some()
            || self.time_zone_name.is_some()
    }

    pub fn has_styles(&self) -> bool {
        self.date_style.is_some() || self.time_style.is_some()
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

/// Canonicalise a locale list, dropping structurally invalid tags and
/// duplicates (ES2023 CanonicalizeLocaleList).
pub fn canonicalize_locale_list(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        if let Ok(canon) = canonicalize_locale(tag) {
            if !out.contains(&canon) {
                out.push(canon);
            }
        }
    }
    out
}

/// A single part of a `formatToParts()` result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatPart {
    pub kind: &'static str,
    pub value: String,
}

fn push_part(parts: &mut Vec<FormatPart>, kind: &'static str, value: impl Into<String>) {
    parts.push(FormatPart { kind, value: value.into() });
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

/// Currency symbol for the small built-in table. Falls back to the ISO code.
fn currency_symbol(code: &str) -> String {
    match code {
        "USD" | "CAD" | "AUD" | "NZD" => "$".to_string(),
        "EUR" => "€".to_string(),
        "GBP" => "£".to_string(),
        "JPY" => "¥".to_string(),
        "CNY" => "¥".to_string(),
        "INR" => "₹".to_string(),
        "KRW" => "₩".to_string(),
        "RUB" => "₽".to_string(),
        "BRL" => "R$".to_string(),
        _ => code.to_string(),
    }
}

/// Currency long name for the small built-in table. Falls back to the ISO code.
fn currency_name(code: &str) -> String {
    match code {
        "USD" => "US dollar".to_string(),
        "EUR" => "euro".to_string(),
        "GBP" => "British pound".to_string(),
        "JPY" => "Japanese yen".to_string(),
        "CNY" => "Chinese yuan".to_string(),
        "INR" => "Indian rupee".to_string(),
        _ => code.to_string(),
    }
}

/// Build the parts of a NumberFormat result. Calling `format_number` joins
/// these values; `formatToParts` exposes them directly.
pub fn format_number_parts(cfg: &IntlConfig, n: f64) -> Vec<FormatPart> {
    let mut parts: Vec<FormatPart> = Vec::new();
    if n.is_nan() {
        push_part(&mut parts, "literal", "NaN");
        return parts;
    }
    if n.is_infinite() {
        push_part(&mut parts, "literal", if n.is_sign_negative() { "-∞" } else { "∞" });
        return parts;
    }

    let negative = n.is_sign_negative();
    let value_is_zero = n == 0.0;
    let accounting = negative && cfg.currency_sign == "accounting" && cfg.style == "currency";
    if accounting {
        push_part(&mut parts, "literal", "(");
    }
    // Sign display.
    match cfg.sign_display.as_str() {
        "never" => {}
        "negative" => {
            if negative {
                push_part(&mut parts, "minusSign", "-");
            }
        }
        "always" => {
            if negative {
                push_part(&mut parts, "minusSign", "-");
            } else {
                push_part(&mut parts, "plusSign", "+");
            }
        }
        "exceptZero" => {
            if !value_is_zero {
                if negative {
                    push_part(&mut parts, "minusSign", "-");
                } else {
                    push_part(&mut parts, "plusSign", "+");
                }
            }
        }
        _ => {
            if negative && !value_is_zero {
                push_part(&mut parts, "minusSign", "-");
            }
        }
    }

    // Currency code / symbol is a prefix in this subset (en-US like).
    if cfg.style == "currency" {
        let code = cfg.currency.as_deref().unwrap_or("USD");
        let prefix = match cfg.currency_display.as_str() {
            "symbol" | "narrowSymbol" => currency_symbol(code),
            "name" => format!("{} ", currency_name(code)),
            _ => format!("{code} "),
        };
        push_part(&mut parts, "currency", prefix);
    }

    let mut value = n.abs();
    if cfg.style == "percent" {
        value *= 100.0;
    }

    // Notation: reduce to a mantissa plus an optional exponent.
    let mut exponent: Option<i32> = None;
    if cfg.notation == "scientific" || cfg.notation == "engineering" || cfg.notation == "compact" {
        if value > 0.0 {
            let e = value.log10().floor() as i32;
            if cfg.notation == "compact" {
                if e >= 3 {
                    exponent = Some(e);
                    value /= 10f64.powi(e);
                }
            } else {
                let adj = if cfg.notation == "engineering" {
                    e.div_euclid(3) * 3
                } else {
                    e
                };
                exponent = Some(adj);
                value /= 10f64.powi(adj);
            }
        }
    }

    let mut max = cfg.max_fraction as usize;
    let mut min = cfg.min_fraction as usize;
    if exponent.is_some() {
        if cfg.notation == "compact" && !cfg.max_fraction_explicit {
            min = 0;
            max = if cfg.compact_display == "long" { 1 } else { 0 };
        }
    }
    max = max.min(20);
    min = min.min(max);

    // Round half-up before fixed formatting (Rust formats half-to-even).
    let factor = 10f64.powi(max as i32);
    value = (value * factor).round() / factor;
    let mut body = format!("{:.*}", max, value);
    if max > 0 {
        let cut = body.find('.').unwrap_or(body.len());
        let frac_len = body.len() - cut - 1;
        if frac_len > min {
            let trimmed = body[cut + 1..].trim_end_matches('0').len();
            body.truncate(cut + 1 + trimmed.max(min));
        }
    }
    let (int_part, frac_part) = match body.find('.') {
        Some(p) => (&body[..p], Some(&body[p + 1..])),
        None => (body.as_str(), None),
    };
    let int_part = if int_part.is_empty() { "0" } else { int_part };
    let padded = format!("{:0>width$}", int_part, width = cfg.min_integer.max(1) as usize);
    if cfg.grouping.applies_to(padded.len()) {
        let grouped = group_digits(&padded);
        let mut start = 0;
        for (i, ch) in grouped.char_indices() {
            if ch == ',' {
                if i > start {
                    push_part(&mut parts, "integer", &grouped[start..i]);
                }
                push_part(&mut parts, "group", ",");
                start = i + 1;
            }
        }
        if start < grouped.len() {
            push_part(&mut parts, "integer", &grouped[start..]);
        }
    } else {
        push_part(&mut parts, "integer", padded);
    }
    if let Some(frac) = frac_part {
        if !frac.is_empty() {
            push_part(&mut parts, "decimal", ".");
            push_part(&mut parts, "fraction", frac);
        }
    }
    if let Some(e) = exponent {
        if cfg.notation != "compact" {
            push_part(&mut parts, "literal", "E");
            push_part(&mut parts, "exponentInteger", if e >= 0 { format!("+{e}") } else { e.to_string() });
        }
        if cfg.notation == "compact" {
            let suffix = match (e, cfg.compact_display.as_str()) {
                (3..=5, "short") => "K",
                (6..=8, "short") => "M",
                (9..=11, "short") => "B",
                (12.., "short") => "T",
                (3..=5, _) => " thousand",
                (6..=8, _) => " million",
                (9..=11, _) => " billion",
                (12.., _) => " trillion",
                _ => "",
            };
            if !suffix.is_empty() {
                push_part(&mut parts, "compact", suffix);
            }
        }
    }

    if cfg.style == "percent" {
        push_part(&mut parts, "percentSign", "%");
    }
    if accounting {
        push_part(&mut parts, "literal", ")");
    }
    parts
}

/// Format a number according to the resolved NumberFormat config.
pub fn format_number(cfg: &IntlConfig, n: f64) -> String {
    format_number_parts(cfg, n)
        .iter()
        .map(|p| p.value.as_str())
        .collect::<String>()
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

/// Day of week: 0 = Sunday, computed from days since 1970-01-01.
fn weekday_from_days(days: i64) -> u32 {
    (days + 4).rem_euclid(7) as u32
}

fn pad(value: u64, digits: u32) -> String {
    if digits == 2 {
        format!("{value:02}")
    } else {
        value.to_string()
    }
}

/// The `n`-th Sunday of a month (n = 5 means the last Sunday), as days since
/// 1970-01-01. Used for the US/EU daylight-saving transition rules.
fn nth_sunday(year: i64, month: u32, n: u32) -> i64 {
    let days_in_month = match month {
        2 => if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) { 29 } else { 28 },
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let first = days_from_civil(year, month, 1);
    let first_wd = weekday_from_days(first);
    let first_sunday = 1 + ((7 - first_wd) % 7) as u32;
    let day = if n == 5 {
        let mut d = first_sunday;
        while d + 7 <= days_in_month {
            d += 7;
        }
        d
    } else {
        first_sunday + (n - 1) * 7
    };
    first + (day - 1) as i64
}

/// Resolve an IANA-ish time zone to a UTC offset (seconds) at `epoch_ms`.
/// Returns `None` for an unknown/invalid zone.
pub fn zone_offset_seconds(zone: &str, epoch_ms: f64) -> Option<i32> {
    let zone = zone.trim();
    let fixed = |s: &str| -> Option<i32> {
        let (sign, rest) = if let Some(r) = s.strip_prefix('-') {
            (-1i32, r)
        } else if let Some(r) = s.strip_prefix('+') {
            (1i32, r)
        } else {
            return None;
        };
        let (h, m) = rest.split_once(':')?;
        let hh: i32 = h.parse().ok()?;
        let mm: i32 = m.parse().ok()?;
        if hh > 23 || mm > 59 || rest.len() != 5 {
            return None;
        }
        Some(sign * (hh * 3600 + mm * 60))
    };
    if let Some(off) = fixed(zone) {
        return Some(off);
    }
    let (base, rule): (i32, u8) = match zone {
        "UTC" | "GMT" | "Etc/UTC" | "Etc/GMT" | "Etc/GMT+0" | "Z" => (0, 0),
        "Asia/Tokyo" => (32400, 0),
        "Asia/Shanghai" | "Asia/Hong_Kong" | "Asia/Singapore" => (28800, 0),
        "Asia/Kolkata" | "Asia/Calcutta" => (19800, 0),
        "Asia/Kathmandu" => (20700, 0),
        "Europe/London" => (0, 2),
        "Europe/Paris" | "Europe/Berlin" | "Europe/Rome" | "Europe/Madrid" => (3600, 2),
        "America/New_York" => (-18000, 1),
        "America/Chicago" => (-21600, 1),
        "America/Denver" => (-25200, 1),
        "America/Los_Angeles" => (-28800, 1),
        "Australia/Sydney" => (36000, 0),
        "Pacific/Auckland" => (43200, 0),
        _ => return None,
    };
    if rule == 0 {
        return Some(base);
    }
    if !epoch_ms.is_finite() {
        return Some(base);
    }
    let utc_days = (epoch_ms as i64).div_euclid(86_400_000);
    let (year, _, _) = civil_from_days(utc_days);
    let (start, end) = if rule == 1 {
        // US: 2nd Sunday of March 02:00 standard -> 1st Sunday of November
        // 02:00 daylight.
        (
            nth_sunday(year, 3, 2) * 86_400 + 2 * 3600 - base as i64,
            nth_sunday(year, 11, 1) * 86_400 + 2 * 3600 - (base as i64 + 3600),
        )
    } else {
        // EU: last Sunday of March 01:00 UTC -> last Sunday of October 01:00 UTC.
        (
            nth_sunday(year, 3, 5) * 86_400 + 3600,
            nth_sunday(year, 10, 5) * 86_400 + 3600,
        )
    };
    let secs = epoch_ms as i64 / 1000;
    let active = secs >= start && secs < end;
    Some(base + if active { 3600 } else { 0 })
}

/// Validate a time zone string without needing a date.
pub fn is_valid_time_zone(zone: &str) -> bool {
    zone_offset_seconds(zone, 0.0).is_some()
}

fn month_name(month: u32, width: &str) -> String {
    const LONG: [&str; 12] = [
        "January", "February", "March", "April", "May", "June",
        "July", "August", "September", "October", "November", "December",
    ];
    let full = LONG.get((month - 1) as usize).copied().unwrap_or("");
    match width {
        "narrow" => full.chars().next().map(|c| c.to_string()).unwrap_or_default(),
        "short" => full.chars().take(3).collect(),
        _ => full.to_string(),
    }
}

fn weekday_name(wd: u32, width: &str) -> String {
    const LONG: [&str; 7] = [
        "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
    ];
    let full = LONG.get(wd as usize).copied().unwrap_or("");
    match width {
        "narrow" => full.chars().next().map(|c| c.to_string()).unwrap_or_default(),
        "short" => full.chars().take(3).collect(),
        _ => full.to_string(),
    }
}

/// Build the parts of a DateTimeFormat result.
pub fn format_date_parts(cfg: &IntlConfig, epoch_ms: f64) -> Vec<FormatPart> {
    let mut parts: Vec<FormatPart> = Vec::new();
    if !epoch_ms.is_finite() {
        push_part(&mut parts, "literal", "Invalid Date");
        return parts;
    }
    let offset = zone_offset_seconds(&cfg.time_zone, epoch_ms).unwrap_or(0);
    let local_ms = epoch_ms as i64 + offset as i64 * 1000;
    let days = local_ms.div_euclid(86_400_000);
    let rem = local_ms.rem_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    let wd = weekday_from_days(days);
    let hour = (rem / 3_600_000) as u32;
    let minute = ((rem % 3_600_000) / 60_000) as u32;
    let second = ((rem % 60_000) / 1_000) as u32;
    let millis = (rem % 1_000) as u32;

    let (show_date, show_time) = if cfg.has_styles() {
        (
            cfg.date_style.is_some() || cfg.time_style.is_none(),
            cfg.time_style.is_some() || cfg.date_style.is_none(),
        )
    } else if !cfg.has_date_components() && !cfg.has_time_components() {
        (true, false) // spec default: numeric year/month/day
    } else {
        (cfg.has_date_components(), cfg.has_time_components())
    };

    // Styles use English patterns (the only locale data we carry).
    if let Some(style) = cfg.date_style.as_deref() {
        let sep = match style {
            "full" | "long" => ", ",
            _ => "/",
        };
        if style == "full" {
            push_part(&mut parts, "weekday", weekday_name(wd, "long"));
            push_part(&mut parts, "literal", sep);
        }
        let mw = match style {
            "full" | "long" => "long",
            "medium" => "short",
            _ => "numeric",
        };
        if mw == "numeric" {
            push_part(&mut parts, "month", month.to_string());
        } else {
            push_part(&mut parts, "month", month_name(month, mw));
        }
        push_part(&mut parts, "literal", sep);
        push_part(&mut parts, "day", day.to_string());
        push_part(&mut parts, "literal", sep);
        if style == "short" {
            push_part(&mut parts, "year", format!("{:02}", year.rem_euclid(100)));
        } else {
            push_part(&mut parts, "year", year.to_string());
        }
        if cfg.time_style.is_some() {
            push_part(&mut parts, "literal", ", ");
        }
    } else if show_date {
        if let Some(w) = cfg.weekday.as_deref() {
            push_part(&mut parts, "weekday", weekday_name(wd, w));
            push_part(&mut parts, "literal", ", ");
        }
        if let Some(e) = cfg.era.as_deref() {
            let text = match e {
                "narrow" => "A",
                "short" => "AD",
                _ => "Anno Domini",
            };
            push_part(&mut parts, "era", if year >= 0 { text } else { "BC" });
            push_part(&mut parts, "literal", " ");
        }
        if let Some(q) = cfg.quarter.as_deref() {
            let qnum = (month - 1) / 3 + 1;
            let text = if q == "2-digit" { format!("Q{qnum:02}") } else { format!("Q{qnum}") };
            push_part(&mut parts, "quarter", text);
            push_part(&mut parts, "literal", " ");
        }
        let yopt = cfg.year.as_deref().unwrap_or("numeric");
        let mopt = cfg.month.as_deref().unwrap_or("numeric");
        let dopt = cfg.day.as_deref().unwrap_or("numeric");
        if yopt == "2-digit" {
            push_part(&mut parts, "year", format!("{:02}", year.rem_euclid(100)));
        } else {
            push_part(&mut parts, "year", year.to_string());
        }
        push_part(&mut parts, "literal", "-");
        if matches!(mopt, "narrow" | "short" | "long") {
            push_part(&mut parts, "month", month_name(month, mopt));
        } else {
            push_part(&mut parts, "month", pad(month as u64, if mopt == "2-digit" { 2 } else { 0 }));
        }
        push_part(&mut parts, "literal", "-");
        push_part(&mut parts, "day", pad(day as u64, if dopt == "2-digit" { 2 } else { 0 }));
    }

    let mut time_started = false;
    let emit_time_sep = |parts: &mut Vec<FormatPart>| {
        if !parts.is_empty() {
            push_part(parts, "literal", ", ");
        }
    };
    if let Some(style) = cfg.time_style.as_deref() {
        if !parts.is_empty() && !matches!(parts.last().map(|p| p.value.as_str()), Some(", ")) {
            emit_time_sep(&mut parts);
        }
        let hopt = if style == "short" { "numeric" } else { "2-digit" };
        let use12 = cfg.hour12;
        let h = if use12 { if hour % 12 == 0 { 12 } else { hour % 12 } } else { hour };
        push_part(&mut parts, "hour", pad(h as u64, if hopt == "2-digit" && use12 { 2 } else { 0 }));
        time_started = true;
        if style != "short" {
            push_part(&mut parts, "literal", ":");
            push_part(&mut parts, "minute", format!("{minute:02}"));
            push_part(&mut parts, "literal", ":");
            push_part(&mut parts, "second", format!("{second:02}"));
        } else {
            push_part(&mut parts, "literal", ":");
            push_part(&mut parts, "minute", format!("{minute:02}"));
        }
        if use12 {
            push_part(&mut parts, "literal", " ");
            push_part(&mut parts, "dayPeriod", if hour < 12 { "AM" } else { "PM" });
        }
    } else if show_time {
        emit_time_sep(&mut parts);
        // Only explicitly requested time components are emitted.
        if let Some(hopt) = cfg.hour.as_deref() {
            if cfg.hour12 {
                let h12 = if hour % 12 == 0 { 12 } else { hour % 12 };
                push_part(&mut parts, "hour", pad(h12 as u64, if hopt == "2-digit" { 2 } else { 0 }));
            } else if cfg.hour_cycle.as_deref() == Some("h24") {
                push_part(&mut parts, "hour", pad(if hour == 0 { 24 } else { hour } as u64, if hopt == "2-digit" { 2 } else { 0 }));
            } else {
                push_part(&mut parts, "hour", pad(hour as u64, if hopt == "2-digit" { 2 } else { 0 }));
            }
            time_started = true;
        }
        if let Some(mopt) = cfg.minute.as_deref() {
            if time_started {
                push_part(&mut parts, "literal", ":");
            }
            push_part(&mut parts, "minute", pad(minute as u64, if mopt == "2-digit" { 2 } else { 0 }));
            time_started = true;
        }
        if let Some(sopt) = cfg.second.as_deref() {
            if time_started {
                push_part(&mut parts, "literal", ":");
            }
            push_part(&mut parts, "second", pad(second as u64, if sopt == "2-digit" { 2 } else { 0 }));
            time_started = true;
        }
        if let Some(digits) = cfg.fractional_second_digits {
            let text = format!("{:0width$}", millis, width = 3);
            let text = &text[..digits.min(3) as usize];
            if time_started {
                push_part(&mut parts, "literal", ".");
            }
            push_part(&mut parts, "fractionalSecond", text);
            time_started = true;
        }
        if cfg.hour12 && cfg.hour.is_some() {
            push_part(&mut parts, "literal", " ");
            push_part(&mut parts, "dayPeriod", if hour < 12 { "AM" } else { "PM" });
        }
        if let Some(tzn) = cfg.time_zone_name.as_deref() {
            if time_started {
                push_part(&mut parts, "literal", " ");
            }
            let text = if cfg.time_zone == "UTC" {
                "UTC".to_string()
            } else {
                let sign = if offset < 0 { '-' } else { '+' };
                let o = offset.abs();
                format!("GMT{sign}{}:{:02}", o / 3600, (o % 3600) / 60)
            };
            push_part(&mut parts, "timeZoneName", if tzn == "short" { text } else { text });
        }
    }
    parts
}

/// Format an epoch-millisecond timestamp according to the resolved
/// DateTimeFormat config.
pub fn format_date(cfg: &IntlConfig, epoch_ms: f64) -> String {
    format_date_parts(cfg, epoch_ms)
        .iter()
        .map(|p| p.value.as_str())
        .collect::<String>()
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

fn is_punctuation(c: char) -> bool {
    let u = c as u32;
    c.is_ascii_punctuation()
        || (0x2000..=0x206f).contains(&u)
        || (0x3000..=0x303f).contains(&u)
}

fn normalize_for_compare(cfg: &IntlConfig, s: &str) -> String {
    let ignore_case = matches!(cfg.sensitivity.as_str(), "base" | "case");
    let ignore_accents = matches!(cfg.sensitivity.as_str(), "base" | "accent");
    let mut out = String::new();
    for ch in s.chars() {
        if ignore_accents && is_combining(ch) {
            continue;
        }
        if cfg.ignore_punctuation && is_punctuation(ch) {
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
    fn locale_list_dedupes_and_skips_invalid() {
        let tags = vec!["en-us".into(), "!!".into(), "EN-us".into(), "ja-jp".into()];
        assert_eq!(canonicalize_locale_list(&tags), vec!["en-US", "ja-JP"]);
    }

    #[test]
    fn number_formats() {
        let mut cfg = IntlConfig::new(IntlKind::NumberFormat);
        cfg.finalize_number_format();
        assert_eq!(format_number(&cfg, 1234.5678), "1,234.568");
        cfg.use_grouping = false;
        cfg.grouping = Grouping::Off;
        assert_eq!(format_number(&cfg, 1234.5), "1234.5");
        cfg.style = "percent".into();
        cfg.max_fraction = 0;
        assert_eq!(format_number(&cfg, 0.125), "13%");
        cfg.style = "currency".into();
        cfg.currency = Some("JPY".into());
        cfg.use_grouping = true;
        cfg.grouping = Grouping::Auto;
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

    #[test]
    fn number_sign_display_and_digits() {
        let mut cfg = IntlConfig::new(IntlKind::NumberFormat);
        cfg.finalize_number_format();
        cfg.sign_display = "always".into();
        assert_eq!(format_number(&cfg, 12.0), "+12");
        assert_eq!(format_number(&cfg, -12.0), "-12");
        cfg.sign_display = "never".into();
        assert_eq!(format_number(&cfg, -12.0), "12");
        cfg.sign_display = "auto".into();
        cfg.min_integer = 5;
        assert_eq!(format_number(&cfg, 12.0), "00,012");
    }

    #[test]
    fn number_currency_display_and_compact() {
        let mut cfg = IntlConfig::new(IntlKind::NumberFormat);
        cfg.style = "currency".into();
        cfg.currency = Some("USD".into());
        cfg.currency_display = "symbol".into();
        cfg.max_fraction = 2;
        cfg.finalize_number_format();
        assert_eq!(format_number(&cfg, 1234.5), "$1,234.50");
        cfg.style = "decimal".into();
        cfg.notation = "compact".into();
        cfg.use_grouping = false;
        cfg.grouping = Grouping::Off;
        assert_eq!(format_number(&cfg, 1_250_000.0), "1M");
    }

    #[test]
    fn number_format_to_parts_types() {
        let cfg = IntlConfig::new(IntlKind::NumberFormat);
        let parts = format_number_parts(&cfg, -1234.5);
        let kinds: Vec<&str> = parts.iter().map(|p| p.kind).collect();
        assert!(kinds.contains(&"minusSign"));
        assert!(kinds.contains(&"integer"));
        assert!(kinds.contains(&"group"));
        assert!(kinds.contains(&"decimal"));
        assert!(kinds.contains(&"fraction"));
    }

    #[test]
    fn date_time_zone_offset() {
        let ms = parse_iso_date("2024-01-01T00:00:00Z").unwrap();
        let mut cfg = IntlConfig::new(IntlKind::DateTimeFormat);
        cfg.time_zone = "+09:00".into();
        cfg.year = Some("numeric".into());
        cfg.month = Some("numeric".into());
        cfg.day = Some("numeric".into());
        cfg.hour = Some("numeric".into());
        assert_eq!(format_date(&cfg, ms), "2024-1-1, 9");
        cfg.time_zone = "Asia/Tokyo".into();
        assert_eq!(format_date(&cfg, ms), "2024-1-1, 9");
        cfg.time_zone = "America/New_York".into();
        assert_eq!(format_date(&cfg, ms), "2023-12-31, 19");
    }

    #[test]
    fn date_named_month_and_styles() {
        let ms = parse_iso_date("2024-02-29T12:34:56Z").unwrap();
        let mut cfg = IntlConfig::new(IntlKind::DateTimeFormat);
        cfg.year = Some("numeric".into());
        cfg.month = Some("long".into());
        cfg.day = Some("numeric".into());
        assert_eq!(format_date(&cfg, ms), "2024-February-29");
        cfg.month = None;
        cfg.year = None;
        cfg.day = None;
        cfg.date_style = Some("short".into());
        assert_eq!(format_date(&cfg, ms), "2/29/24");
    }

    #[test]
    fn collator_ignore_punctuation() {
        let mut cfg = IntlConfig::new(IntlKind::Collator);
        cfg.sensitivity = "variant".into();
        assert_ne!(compare_strings(&cfg, "a-b", "ab"), 0);
        cfg.ignore_punctuation = true;
        assert_eq!(compare_strings(&cfg, "a-b", "ab"), 0);
    }

    #[test]
    fn time_zone_validation() {
        assert!(is_valid_time_zone("UTC"));
        assert!(is_valid_time_zone("+05:30"));
        assert!(is_valid_time_zone("Asia/Tokyo"));
        assert!(!is_valid_time_zone("Mars/Olympus"));
        assert!(!is_valid_time_zone("+99:99"));
    }
}

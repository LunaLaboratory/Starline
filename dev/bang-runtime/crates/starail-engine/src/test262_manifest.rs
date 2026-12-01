//! ES2022 Test262 manifest generation and negative-test validation.
//!
//! Runner/tooling support only: this module parses Test262 frontmatter, builds
//! a deterministic per-test manifest for the ES2022 subset, publishes a
//! SHA-256 manifest hash plus per-test skip reasons, and validates negative
//! tests against their declared `phase` and error class.
//!
//! Engine semantics are untouched.  The staged observation helper reuses the
//! existing parser / compiler / VM entry points without modifying them; it
//! reports in which phase an error occurred and which error class the engine
//! surfaced, so a runner can check a negative test against its frontmatter
//! expectation instead of treating "any error" as a pass.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::test262_harness::{
    frontmatter, is_supported_include, is_supported_include_v1, normalized_frontmatter,
};

/// Frozen manifest format version.
pub const SCHEMA_VERSION: u32 = 1;

/// Candidate format version. v2 adds explicit fixture-exclusion accounting.
pub const CANDIDATE_SCHEMA_VERSION: u32 = 2;

/// Default harness policy identifier published in the frozen manifest.
pub const HARNESS_POLICY: &str = "starail-test262-prelude-v1";

/// Opt-in candidate policy. It is never written over the frozen v1 artifact.
pub const HARNESS_POLICY_V2: &str = "starail-test262-prelude-v2-candidate";

/// Legal values of a Test262 `negative: phase:` field.
pub const NEGATIVE_PHASES: &[&str] = &["parse", "early", "resolution", "runtime"];

/// Recognised error constructors for `negative: type:` and for classifying
/// engine error strings.
pub const ERROR_CLASSES: &[&str] = &[
    "Error",
    "EvalError",
    "RangeError",
    "ReferenceError",
    "SyntaxError",
    "TypeError",
    "URIError",
    "InternalError",
    "AggregateError",
    "Test262Error",
];

/// Standard features that were published *after* ES2022. They carry a
/// `features:` flag in the corpus's "Standard language features" section but
/// must not be counted in the frozen ES2022 manifest.
///
/// ECMA-402 (`Intl.*`) is a separate gate and is excluded by `feature_scope`.
pub const POST_ES2022_STANDARD_FEATURES: &[&str] = &[
    "array-find-from-last",
    "Array.fromAsync",
    "array-grouping",
    "arraybuffer-transfer",
    "Atomics.pause",
    "Atomics.waitAsync",
    "canonical-tz",
    "change-array-by-copy",
    "Error.isError",
    "explicit-resource-management",
    "Float16Array",
    "hashbang",
    "import-attributes",
    "iterator-chunking",
    "iterator-helpers",
    "iterator-includes",
    "iterator-sequencing",
    "joint-iteration",
    "json-modules",
    "json-parse-with-source",
    "Math.sumPrecise",
    "promise-with-resolvers",
    "promise-try",
    "RegExp.escape",
    "regexp-modifiers",
    "regexp-v-flag",
    "resizable-arraybuffer",
    "set-methods",
    "String.prototype.isWellFormed",
    "String.prototype.toWellFormed",
    "uint8array-base64",
    "upsert",
    "well-formed-json-stringify",
];

// ---------------------------------------------------------------------------
// Feature config
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureSection {
    Proposed,
    Standard,
    Harness,
    Unknown,
}

#[derive(Clone, Debug, Default)]
pub struct FeatureConfig {
    /// Where the feature names came from (audited and published in the manifest).
    pub source: String,
    pub features: BTreeMap<String, FeatureSection>,
}

/// Load the corpus feature config.
///
/// Preference order:
///   1. `test/config/features.json` (older corpora) - all keys are treated as
///      standardized flags; the bundled post-ES2022 list still applies.
///   2. `features.txt` - the section headers distinguish proposed features
///      from published "Standard language features" and harness-only flags.
///   3. bundled lists only (no corpus config available).
pub fn load_feature_config(root: &Path) -> FeatureConfig {
    let json_path = root.join("test/config/features.json");
    if let Ok(text) = fs::read_to_string(&json_path) {
        let mut cfg = FeatureConfig {
            source: "test/config/features.json".to_string(),
            ..Default::default()
        };
        for line in text.lines() {
            let line = line.trim();
            let Some(pos) = line.find(':') else { continue };
            let key = line[..pos]
                .trim()
                .trim_matches(|c| c == '"' || c == '\'' || c == '{' || c == '}');
            if key.is_empty() || key.contains(' ') {
                continue;
            }
            cfg.features
                .insert(key.to_string(), FeatureSection::Standard);
        }
        if !cfg.features.is_empty() {
            return cfg;
        }
    }

    let txt_path = root.join("features.txt");
    if let Ok(text) = fs::read_to_string(&txt_path) {
        let mut cfg = FeatureConfig {
            source: "features.txt".to_string(),
            ..Default::default()
        };
        let mut section = FeatureSection::Unknown;
        for line in text.lines() {
            let line = line.trim();
            if let Some(header) = line.strip_prefix("## ") {
                let h = header.to_ascii_lowercase();
                if h.contains("proposed") {
                    section = FeatureSection::Proposed;
                } else if h.contains("standard") {
                    section = FeatureSection::Standard;
                } else if h.contains("harness") {
                    section = FeatureSection::Harness;
                }
                // Unknown "## https://..." lines keep the current section.
                continue;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let name = line.split('#').next().unwrap_or("").trim();
            if name.is_empty() {
                continue;
            }
            cfg.features.insert(name.to_string(), section);
        }
        if !cfg.features.is_empty() {
            return cfg;
        }
    }

    FeatureConfig {
        source: "bundled".to_string(),
        ..Default::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureScope {
    InScope,
    PostEs2022,
    Proposal,
    Intl,
}

impl FeatureScope {
    pub fn skip_code(self) -> &'static str {
        match self {
            FeatureScope::InScope => "",
            FeatureScope::PostEs2022 => "feature:post-es2022",
            FeatureScope::Proposal => "feature:proposal",
            FeatureScope::Intl => "feature:intl-separate-gate",
        }
    }
}

/// Decide whether a `features:` flag is inside the frozen ES2022 scope.
pub fn feature_scope(feature: &str, cfg: &FeatureConfig) -> FeatureScope {
    if feature.starts_with("Intl.")
        || feature.starts_with("Intl-")
        || feature.starts_with("intl-")
    {
        return FeatureScope::Intl;
    }
    // The curated post-ES2022 list is authoritative even when the corpus
    // config does not declare the flag (older corpora / bundled fallback).
    if POST_ES2022_STANDARD_FEATURES.contains(&feature) {
        return FeatureScope::PostEs2022;
    }
    match cfg.features.get(feature) {
        Some(FeatureSection::Proposed) => FeatureScope::Proposal,
        _ => FeatureScope::InScope,
    }
}

// ---------------------------------------------------------------------------
// Frontmatter (small YAML subset; only the keys the manifest needs)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frontmatter {
    pub esid: String,
    pub description: String,
    pub features: Vec<String>,
    pub flags: Vec<String>,
    pub includes: Vec<String>,
    pub negative: Option<NegativeExpectation>,
}

fn clean_token(token: &str) -> String {
    token
        .trim()
        .trim_matches(|c| c == '\'' || c == '"' || c == ',' || c == ' ' || c == '\t')
        .trim()
        .to_string()
}

fn parse_list(inline: &str, lines: &[&str], i: &mut usize) -> Vec<String> {
    let mut out = Vec::new();
    let inline = inline.trim();
    if inline.starts_with('[') {
        let end = inline.find(']').unwrap_or(inline.len());
        for token in inline[1..end].split(',') {
            let token = clean_token(token);
            if !token.is_empty() {
                out.push(token);
            }
        }
        *i += 1;
        return out;
    }
    if !inline.is_empty() {
        let token = clean_token(inline);
        if !token.is_empty() {
            out.push(token);
        }
        *i += 1;
        return out;
    }
    *i += 1;
    while *i < lines.len() {
        let line = lines[*i];
        if line.trim().is_empty() {
            *i += 1;
            continue;
        }
        if !line.starts_with(char::is_whitespace) {
            break;
        }
        let trimmed = line.trim();
        let value = if let Some(rest) = trimmed.strip_prefix("- ") {
            rest
        } else if let Some(rest) = trimmed.strip_prefix('-') {
            rest
        } else {
            break;
        };
        let value = clean_token(value);
        if !value.is_empty() {
            out.push(value);
        }
        *i += 1;
    }
    out
}

/// Parse `negative:` either as an inline map or as indented `phase:` / `type:`
/// sub-keys. Missing values are preserved as empty strings so `validate()`
/// can report a precise issue.
fn parse_negative(inline: &str, lines: &[&str], i: &mut usize) -> NegativeExpectation {
    let mut phase = String::new();
    let mut error_class = String::new();
    let inline = inline.trim();

    if inline.starts_with('{') {
        let end = inline.find('}').unwrap_or(inline.len());
        for part in inline[1..end].split(',') {
            if let Some((k, v)) = part.split_once(':') {
                match k.trim() {
                    "phase" => phase = clean_token(v),
                    "type" => error_class = clean_token(v),
                    _ => {}
                }
            }
        }
        *i += 1;
        return NegativeExpectation { phase, error_class };
    }

    if !inline.is_empty() {
        // `negative: parse` without a type is malformed but still recorded.
        error_class = clean_token(inline);
        *i += 1;
        return NegativeExpectation { phase, error_class };
    }

    *i += 1;
    while *i < lines.len() {
        let line = lines[*i];
        if line.trim().is_empty() {
            *i += 1;
            continue;
        }
        if !line.starts_with(char::is_whitespace) {
            break;
        }
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once(':') {
            match k.trim() {
                "phase" => phase = clean_token(v),
                "type" => error_class = clean_token(v),
                _ => {}
            }
        }
        *i += 1;
    }
    NegativeExpectation { phase, error_class }
}

/// Parse frontmatter fields relevant to the manifest, accepting LF, CRLF and
/// CR-only line endings.
pub fn parse_frontmatter(src: &str) -> Frontmatter {
    parse_frontmatter_impl(src, true)
}

/// Frozen v1 parser. Its CR-only blind spot is retained solely to reproduce the
/// published v1 manifest hash; new runs use `parse_frontmatter`.
pub fn parse_frontmatter_v1(src: &str) -> Frontmatter {
    parse_frontmatter_impl(src, false)
}

fn parse_frontmatter_impl(src: &str, normalize_line_endings: bool) -> Frontmatter {
    let fm = if normalize_line_endings {
        normalized_frontmatter(src)
    } else {
        std::borrow::Cow::Borrowed(frontmatter(src))
    };
    let lines: Vec<&str> = fm.lines().collect();
    let mut out = Frontmatter::default();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            i += 1;
            continue;
        }
        // Top-level keys only; indented lines belong to the previous key.
        if line.starts_with(char::is_whitespace) {
            i += 1;
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            i += 1;
            continue;
        };
        match key.trim() {
            "features" => out.features = parse_list(value, &lines, &mut i),
            "flags" => out.flags = parse_list(value, &lines, &mut i),
            "includes" => out.includes = parse_list(value, &lines, &mut i),
            "negative" => out.negative = Some(parse_negative(value, &lines, &mut i)),
            "esid" => {
                out.esid = clean_token(value);
                i += 1;
            }
            "description" => {
                out.description = clean_token(value);
                i += 1;
            }
            _ => i += 1,
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Negative phase / error-class validation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NegativeExpectation {
    pub phase: String,
    pub error_class: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NegativeIssue {
    pub code: &'static str,
    pub detail: String,
}

impl fmt::Display for NegativeIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl NegativeExpectation {
    pub fn validate(&self) -> Result<(), NegativeIssue> {
        if self.phase.is_empty() {
            return Err(NegativeIssue {
                code: "missing-phase",
                detail: "negative phase is missing".to_string(),
            });
        }
        if !NEGATIVE_PHASES.contains(&self.phase.as_str()) {
            return Err(NegativeIssue {
                code: "unknown-phase",
                detail: format!("unknown negative phase '{}'", self.phase),
            });
        }
        if self.error_class.is_empty() {
            return Err(NegativeIssue {
                code: "missing-error-class",
                detail: "negative error class is missing".to_string(),
            });
        }
        if !ERROR_CLASSES.contains(&self.error_class.as_str()) {
            return Err(NegativeIssue {
                code: "unknown-error-class",
                detail: format!("unknown negative error class '{}'", self.error_class),
            });
        }
        Ok(())
    }
}

/// Best-effort classification of an engine error string. The engine exposes
/// errors as strings; standard builtin throws use the `<Class>: <message>`
/// prefix, which is enough to validate `negative: type:` without changing the
/// engine.
pub fn classify_error(message: &str) -> Option<&'static str> {
    // Engine errors are strings. Builtin throws surface as `<Class>: <msg>`,
    // but uncaught exceptions are wrapped by the VM as
    // `捕捉されなかった例外: <Class>: <msg>`. Look for the earliest `<Class>:`
    // token so both forms classify identically. Picking the earliest match
    // also avoids mistaking the `Error:` suffix of `TypeError:` for `Error`.
    let mut best: Option<(usize, &'static str)> = None;
    for &class in ERROR_CLASSES {
        let needle = format!("{}:", class);
        if let Some(position) = message.find(&needle) {
            if best.map_or(true, |(best_position, _)| position < best_position) {
                best = Some((position, class));
            }
        }
    }
    best.map(|(_, class)| class)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NegativeObservation {
    /// One of `parse`, `early`, `runtime`, `none`.
    pub phase: &'static str,
    /// Observed error class, or `unknown` / `none`.
    pub error_class: String,
    pub raw: String,
}

impl NegativeObservation {
    pub fn matches(&self, expected: &NegativeExpectation) -> bool {
        self.phase == expected.phase && self.error_class == expected.error_class
    }
}

fn observation_from_error(phase: &'static str, raw: String) -> NegativeObservation {
    let error_class = classify_error(&raw).unwrap_or("unknown").to_string();
    NegativeObservation {
        phase,
        error_class,
        raw,
    }
}

/// Run a source file in stages and report the phase in which it failed plus
/// the error class of the failure. This is a *test harness* observation: the
/// parser, compiler and VM are the unmodified engine entry points.
pub fn observe_negative(src: &str) -> NegativeObservation {
    let preprocessed = crate::test262_harness::preprocess(src);
    let ast = match crate::parser::parse(&preprocessed) {
        Ok(ast) => ast,
        Err(err) => {
            return NegativeObservation {
                phase: "parse",
                error_class: "SyntaxError".to_string(),
                raw: err,
            }
        }
    };
    let ops = match crate::compiler::compile(&ast) {
        Ok(ops) => ops,
        Err(err) => return observation_from_error("early", err),
    };
    let mut vm = crate::vm::Vm::new(crate::vm::StdHost);
    vm.install_test262();
    match vm.run(&ops) {
        Err(err) => observation_from_error("runtime", err),
        Ok(()) => NegativeObservation {
            phase: "none",
            error_class: "none".to_string(),
            raw: String::new(),
        },
    }
}

// ---------------------------------------------------------------------------
// Manifest
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestEntry {
    /// Path relative to the corpus root, always with `/` separators.
    pub path: String,
    pub esid: String,
    pub features: Vec<String>,
    pub flags: Vec<String>,
    pub includes: Vec<String>,
    pub negative: Option<NegativeExpectation>,
    /// Human-readable negative validation issue, empty when valid.
    pub negative_issue: String,
    /// Empty when the test is runnable under the frozen harness policy.
    pub skip_reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkipReason {
    pub path: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub schema_version: u32,
    pub corpus: String,
    pub corpus_commit: String,
    pub harness_policy: String,
    pub feature_config: String,
    /// Features observed on in-scope tests (sorted).
    pub es2022_features: Vec<String>,
    /// Tests excluded because they declare a post-ES2022 / Intl feature.
    pub excluded_post_es2022: usize,
    /// Candidate-only: `*_FIXTURE.js` files are support files, not tests.
    pub excluded_fixtures: usize,
    pub entries: Vec<ManifestEntry>,
    pub skip_reasons: Vec<SkipReason>,
}

fn collect_js(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("read_dir {}: {}", dir.display(), e))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_js(&path, out)?;
        } else if path.extension().and_then(|x| x.to_str()) == Some("js") {
            out.push(path);
        }
    }
    Ok(())
}

fn clean_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Generate the ES2022 manifest for a test262 checkout.
pub fn generate(
    corpus_root: &Path,
    corpus_commit: &str,
    harness_policy: &str,
) -> Result<Manifest, String> {
    let config = load_feature_config(corpus_root);
    let test_root = corpus_root.join("test");
    if !test_root.is_dir() {
        return Err(format!("test262 test dir not found: {}", test_root.display()));
    }
    let mut paths = Vec::new();
    collect_js(&test_root, &mut paths)?;

    let candidate = harness_policy == HARNESS_POLICY_V2;
    let mut entries = Vec::new();
    let mut skip_reasons = Vec::new();
    let mut excluded = 0usize;
    let mut excluded_fixtures = 0usize;
    let mut seen_features = BTreeSet::new();

    for path in paths {
        let relative = clean_path(path.strip_prefix(corpus_root).unwrap_or(&path));
        if candidate && relative.ends_with("_FIXTURE.js") {
            excluded_fixtures += 1;
            continue;
        }
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(_) => continue,
        };
        let fm = if candidate {
            parse_frontmatter(&source)
        } else {
            parse_frontmatter_v1(&source)
        };

        let mut out_of_scope = None;
        for feature in &fm.features {
            match feature_scope(feature, &config) {
                FeatureScope::InScope => {}
                scope => {
                    out_of_scope = Some(scope);
                    break;
                }
            }
        }
        if let Some(scope) = out_of_scope {
            excluded += 1;
            skip_reasons.push(SkipReason {
                path: relative,
                reason: format!("{}:{}", scope.skip_code(), fm.features.join(",")),
            });
            continue;
        }

        let mut reasons = Vec::new();
        for include in &fm.includes {
            let supported = if candidate {
                is_supported_include(include)
            } else {
                is_supported_include_v1(include)
            };
            if !supported {
                reasons.push(format!("harness:unsupported-include:{}", include));
            }
        }
        for flag in &fm.flags {
            if flag == "module" || flag == "async" {
                reasons.push(format!("flag:{}", flag));
            }
        }
        let mut negative_issue = String::new();
        if let Some(negative) = &fm.negative {
            if let Err(issue) = negative.validate() {
                negative_issue = issue.to_string();
                reasons.push(format!("negative:{}", issue.code));
            }
        }
        let skip_reason = reasons.join("; ");
        if !skip_reason.is_empty() {
            skip_reasons.push(SkipReason {
                path: relative.clone(),
                reason: skip_reason.clone(),
            });
        }
        for feature in &fm.features {
            seen_features.insert(feature.clone());
        }
        entries.push(ManifestEntry {
            path: relative,
            esid: fm.esid,
            features: fm.features,
            flags: fm.flags,
            includes: fm.includes,
            negative: fm.negative,
            negative_issue,
            skip_reason,
        });
    }

    entries.sort_by(|a, b| a.path.cmp(&b.path));
    skip_reasons.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(Manifest {
        schema_version: if candidate {
            CANDIDATE_SCHEMA_VERSION
        } else {
            SCHEMA_VERSION
        },
        corpus: clean_path(corpus_root),
        corpus_commit: corpus_commit.to_string(),
        harness_policy: harness_policy.to_string(),
        feature_config: config.source,
        es2022_features: seen_features.into_iter().collect(),
        excluded_post_es2022: excluded,
        excluded_fixtures,
        entries,
        skip_reasons,
    })
}

impl Manifest {
    pub fn runnable(&self) -> usize {
        self.entries.iter().filter(|e| e.skip_reason.is_empty()).count()
    }

    pub fn negative_tests(&self) -> usize {
        self.entries.iter().filter(|e| e.negative.is_some()).count()
    }

    pub fn negative_invalid(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| !e.negative_issue.is_empty())
            .count()
    }

    pub fn skip_histogram(&self) -> BTreeMap<String, usize> {
        let mut histogram = BTreeMap::new();
        for skip in &self.skip_reasons {
            let code = skip
                .reason
                .split(';')
                .next()
                .unwrap_or(&skip.reason)
                .trim()
                .split(':')
                .take(2)
                .collect::<Vec<_>>()
                .join(":");
            *histogram.entry(code).or_insert(0) += 1;
        }
        histogram
    }

    pub fn summary(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("schema_version={}\n", self.schema_version));
        out.push_str(&format!("corpus={}\n", self.corpus));
        out.push_str(&format!("corpus_commit={}\n", self.corpus_commit));
        out.push_str(&format!("harness_policy={}\n", self.harness_policy));
        out.push_str(&format!("feature_config={}\n", self.feature_config));
        out.push_str(&format!("es2022_in_scope={}\n", self.entries.len()));
        out.push_str(&format!("runnable={}\n", self.runnable()));
        out.push_str(&format!(
            "excluded_post_es2022={}\n",
            self.excluded_post_es2022
        ));
        if self.schema_version >= CANDIDATE_SCHEMA_VERSION {
            out.push_str(&format!("excluded_fixtures={}\n", self.excluded_fixtures));
        }
        out.push_str(&format!("skip_reasons={}\n", self.skip_reasons.len()));
        out.push_str(&format!("negative_tests={}\n", self.negative_tests()));
        out.push_str(&format!("negative_invalid={}\n", self.negative_invalid()));
        for (code, count) in self.skip_histogram() {
            out.push_str(&format!("skip[{}]={}\n", code, count));
        }
        out.push_str(&format!("manifest_hash={}\n", self.hash()));
        out
    }
}

// ---------------------------------------------------------------------------
// Canonical JSON + SHA-256 (no external dependencies)
// ---------------------------------------------------------------------------

fn json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn json_array(out: &mut String, values: &[String]) {
    out.push('[');
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        json_string(out, value);
    }
    out.push(']');
}

fn json_negative(out: &mut String, negative: &Option<NegativeExpectation>) {
    match negative {
        None => out.push_str("null"),
        Some(n) => {
            out.push_str("{\"phase\":");
            json_string(out, &n.phase);
            out.push_str(",\"type\":");
            json_string(out, &n.error_class);
            out.push('}');
        }
    }
}

/// Deterministic JSON serialisation. Entries and skip reasons are already
/// sorted by path; arrays derived from sets are sorted as well.
pub fn canonical_json(manifest: &Manifest) -> String {
    let mut out = String::from("{");
    out.push_str(&format!("\"schema_version\":{},", manifest.schema_version));
    out.push_str("\"corpus\":");
    json_string(&mut out, &manifest.corpus);
    out.push_str(",\"corpus_commit\":");
    json_string(&mut out, &manifest.corpus_commit);
    out.push_str(",\"harness_policy\":");
    json_string(&mut out, &manifest.harness_policy);
    out.push_str(",\"feature_config\":");
    json_string(&mut out, &manifest.feature_config);
    out.push_str(&format!(
        ",\"excluded_post_es2022\":{}",
        manifest.excluded_post_es2022
    ));
    if manifest.schema_version >= CANDIDATE_SCHEMA_VERSION {
        out.push_str(&format!(
            ",\"excluded_fixtures\":{}",
            manifest.excluded_fixtures
        ));
    }
    out.push_str(",\"es2022_features\":");
    json_array(&mut out, &manifest.es2022_features);
    out.push_str(",\"entries\":[");
    for (i, entry) in manifest.entries.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"path\":");
        json_string(&mut out, &entry.path);
        out.push_str(",\"esid\":");
        json_string(&mut out, &entry.esid);
        out.push_str(",\"features\":");
        json_array(&mut out, &entry.features);
        out.push_str(",\"flags\":");
        json_array(&mut out, &entry.flags);
        out.push_str(",\"includes\":");
        json_array(&mut out, &entry.includes);
        out.push_str(",\"negative\":");
        json_negative(&mut out, &entry.negative);
        out.push_str(",\"negative_issue\":");
        json_string(&mut out, &entry.negative_issue);
        out.push_str(",\"skip_reason\":");
        json_string(&mut out, &entry.skip_reason);
        out.push('}');
    }
    out.push_str("],\"skip_reasons\":[");
    for (i, skip) in manifest.skip_reasons.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"path\":");
        json_string(&mut out, &skip.path);
        out.push_str(",\"reason\":");
        json_string(&mut out, &skip.reason);
        out.push('}');
    }
    out.push_str("]}");
    out
}

impl Manifest {
    /// SHA-256 of the canonical JSON, used to freeze the manifest.
    pub fn hash(&self) -> String {
        sha256_hex(canonical_json(self).as_bytes())
    }
}

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    let bit_len = (message.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in message.chunks_exact(64) {
        let mut words = [0u32; 64];
        for i in 0..16 {
            words[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = words[i - 15].rotate_right(7)
                ^ words[i - 15].rotate_right(18)
                ^ (words[i - 15] >> 3);
            let s1 = words[i - 2].rotate_right(17)
                ^ words[i - 2].rotate_right(19)
                ^ (words[i - 2] >> 10);
            words[i] = words[i - 16]
                .wrapping_add(s0)
                .wrapping_add(words[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(words[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(majority);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|word| format!("{:08x}", word)).collect()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_features_flags_and_includes() {
        let src = "/*---\nfeatures: [class-static-block, error-cause]\nflags: [onlyStrict, noStrict]\nincludes: [assert.js, propertyHelper.js]\n---*/\n";
        let fm = parse_frontmatter(src);
        assert_eq!(fm.features, vec!["class-static-block", "error-cause"]);
        assert_eq!(fm.flags, vec!["onlyStrict", "noStrict"]);
        assert_eq!(fm.includes, vec!["assert.js", "propertyHelper.js"]);
    }

    #[test]
    fn parses_multiline_lists() {
        let src = "/*---\nfeatures:\n  - class-static-block\n  - top-level-await\nesid: sec-class-definitions\n---*/\n";
        let fm = parse_frontmatter(src);
        assert_eq!(fm.features, vec!["class-static-block", "top-level-await"]);
        assert_eq!(fm.esid, "sec-class-definitions");
    }

    #[test]
    fn parses_multiline_flags() {
        let src = "/*---\nflags:\n  - onlyStrict\n  - generated\nincludes: [assert.js]\n---*/\n";
        let fm = parse_frontmatter(src);
        assert_eq!(fm.flags, vec!["onlyStrict", "generated"]);
        assert_eq!(fm.includes, vec!["assert.js"]);
    }

    #[test]
    fn parses_cr_only_frontmatter() {
        let src = "/*---\rflags:\r  - onlyStrict\r  - async\rnegative:\r  phase: parse\r  type: SyntaxError\r---*/\r";
        let fm = parse_frontmatter(src);
        assert_eq!(fm.flags, vec!["onlyStrict", "async"]);
        let negative = fm.negative.expect("negative expectation");
        assert_eq!(negative.phase, "parse");
        assert_eq!(negative.error_class, "SyntaxError");
    }

    #[test]
    fn parses_multiline_negative() {
        let src = "/*---\nnegative:\n  phase: parse\n  type: SyntaxError\nflags: [onlyStrict]\n---*/\n";
        let fm = parse_frontmatter(src);
        let negative = fm.negative.expect("negative expectation");
        assert_eq!(negative.phase, "parse");
        assert_eq!(negative.error_class, "SyntaxError");
        assert!(negative.validate().is_ok());
    }

    #[test]
    fn parses_inline_negative() {
        let src = "/*---\nnegative: { phase: runtime, type: TypeError }\n---*/\n";
        let fm = parse_frontmatter(src);
        let negative = fm.negative.expect("negative expectation");
        assert_eq!(negative.phase, "runtime");
        assert_eq!(negative.error_class, "TypeError");
    }

    #[test]
    fn negative_validation_accepts_resolution_phase() {
        // Test262 uses `resolution` for module linking/instantiation errors.
        let negative = NegativeExpectation {
            phase: "resolution".to_string(),
            error_class: "SyntaxError".to_string(),
        };
        assert!(negative.validate().is_ok());
    }

    #[test]
    fn negative_validation_rejects_bad_phase() {
        let negative = NegativeExpectation {
            phase: "compile".to_string(),
            error_class: "SyntaxError".to_string(),
        };
        let issue = negative.validate().unwrap_err();
        assert_eq!(issue.code, "unknown-phase");
    }

    #[test]
    fn negative_validation_rejects_bad_error_class() {
        let negative = NegativeExpectation {
            phase: "runtime".to_string(),
            error_class: "MakeBelieveError".to_string(),
        };
        let issue = negative.validate().unwrap_err();
        assert_eq!(issue.code, "unknown-error-class");
    }

    #[test]
    fn negative_validation_rejects_missing_fields() {
        let negative = NegativeExpectation {
            phase: String::new(),
            error_class: String::new(),
        };
        assert_eq!(negative.validate().unwrap_err().code, "missing-phase");
    }

    #[test]
    fn classifies_engine_error_strings() {
        assert_eq!(classify_error("TypeError: cannot read x"), Some("TypeError"));
        assert_eq!(
            classify_error("bang error: SyntaxError: unexpected token"),
            Some("SyntaxError")
        );
        assert_eq!(classify_error("未対応の文: X"), None);
    }

    #[test]
    fn observes_runtime_type_error() {
        let observation = observe_negative("throw new TypeError('boom');");
        assert_eq!(observation.phase, "runtime");
        assert_eq!(observation.error_class, "TypeError");
        let expected = NegativeExpectation {
            phase: "runtime".to_string(),
            error_class: "TypeError".to_string(),
        };
        assert!(observation.matches(&expected));
    }

    #[test]
    fn observes_parse_failure_without_erroring() {
        let observation = observe_negative("var = ;");
        assert_ne!(observation.phase, "none");
        assert_ne!(observation.phase, "runtime");
    }

    #[test]
    fn observes_parse_phase_for_syntax_error() {
        let observation = observe_negative("var = ;");
        assert_eq!(observation.phase, "parse");
        // Parse errors are SyntaxErrors by definition, even though the parser's
        // message has no `<Class>:` prefix.  Strict validation requires the
        // observed class to match the Test262 expectation exactly.
        assert_eq!(observation.error_class, "SyntaxError");
    }

    #[test]
    fn observes_early_phase_for_compile_time_error() {
        // A duplicate lexical declaration is an early error surfaced by the
        // compiler, not by the parser or the VM.
        let observation = observe_negative("let x = 1; let x = 2;");
        assert_eq!(observation.phase, "early");
    }

    #[test]
    fn classify_error_prefers_earliest_class_token() {
        assert_eq!(
            classify_error("wrapped: TypeError: boom"),
            Some("TypeError")
        );
        assert_eq!(classify_error("ReferenceError: x is not defined"), Some("ReferenceError"));
    }

    #[test]
    fn negative_observation_matches_requires_both_fields() {
        let observation = NegativeObservation {
            phase: "parse",
            error_class: "SyntaxError".to_string(),
            raw: String::new(),
        };
        let expected = NegativeExpectation {
            phase: "parse".to_string(),
            error_class: "SyntaxError".to_string(),
        };
        assert!(observation.matches(&expected));
        let wrong = NegativeExpectation {
            phase: "runtime".to_string(),
            error_class: "SyntaxError".to_string(),
        };
        assert!(!observation.matches(&wrong));
    }

    #[test]
    fn feature_config_sections_and_scope() {
        let mut cfg = FeatureConfig::default();
        cfg.features.insert(
            "class-static-block".to_string(),
            FeatureSection::Standard,
        );
        cfg.features
            .insert("Temporal".to_string(), FeatureSection::Proposed);
        assert_eq!(
            feature_scope("class-static-block", &cfg),
            FeatureScope::InScope
        );
        assert_eq!(feature_scope("Temporal", &cfg), FeatureScope::Proposal);
        assert_eq!(
            feature_scope("change-array-by-copy", &cfg),
            FeatureScope::PostEs2022
        );
        assert_eq!(
            feature_scope("Intl.Segmenter", &cfg),
            FeatureScope::Intl
        );
    }

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    fn test_manifest() -> Manifest {
        Manifest {
            schema_version: SCHEMA_VERSION,
            corpus: "/mnt/d/test262".to_string(),
            corpus_commit: "abc123".to_string(),
            harness_policy: HARNESS_POLICY.to_string(),
            feature_config: "features.txt".to_string(),
            es2022_features: vec!["error-cause".to_string()],
            excluded_post_es2022: 1,
            excluded_fixtures: 0,
            entries: vec![ManifestEntry {
                path: "test/built-ins/Error/cause.js".to_string(),
                esid: "sec-error-constructor".to_string(),
                features: vec!["error-cause".to_string()],
                flags: vec![],
                includes: vec!["assert.js".to_string()],
                negative: None,
                negative_issue: String::new(),
                skip_reason: String::new(),
            }],
            skip_reasons: vec![],
        }
    }

    #[test]
    fn manifest_hash_is_stable() {
        let manifest = test_manifest();
        assert_eq!(manifest.hash(), manifest.hash());
        assert_eq!(manifest.hash().len(), 64);
        let json = canonical_json(&manifest);
        assert!(json.contains("\"schema_version\":1"));
        // Regression: a stray comma here previously made the frozen artifact
        // invalid JSON even though it was byte-stable and hashed cleanly.
        assert!(!json.contains(",,"), "canonical JSON must not contain a double comma");
        assert!(json.ends_with('}'));
    }

    #[test]
    fn canonical_json_escapes_control_characters() {
        let mut out = String::new();
        json_string(&mut out, "a\"b\\c\nd\te");
        assert_eq!(out, "\"a\\\"b\\\\c\\nd\\te\"");
    }

    #[test]
    fn loads_feature_config_sections() {
        let root = std::env::temp_dir().join(format!("t262-config-test-{}", std::process::id()));
        fs::create_dir_all(&root).expect("create synthetic config dir");
        fs::write(
            root.join("features.txt"),
            "## Proposed language features\nTemporal\n## https://example.invalid/\ndecorators\n## Standard language features\nerror-cause\n## Test-Harness Features\nIsHTMLDDA\n",
        )
        .expect("write synthetic config");
        let config = load_feature_config(&root);
        assert_eq!(config.source, "features.txt");
        assert_eq!(
            config.features.get("Temporal"),
            Some(&FeatureSection::Proposed)
        );
        // A non-section "## https://..." header keeps the current section.
        assert_eq!(
            config.features.get("decorators"),
            Some(&FeatureSection::Proposed)
        );
        assert_eq!(
            config.features.get("error-cause"),
            Some(&FeatureSection::Standard)
        );
        assert_eq!(
            config.features.get("IsHTMLDDA"),
            Some(&FeatureSection::Harness)
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn generates_manifest_from_synthetic_corpus() {
        let root = std::env::temp_dir().join(format!("t262-manifest-test-{}", std::process::id()));
        let test_dir = root.join("test/built-ins/example");
        fs::create_dir_all(&test_dir).expect("create synthetic corpus");
        fs::write(
            root.join("features.txt"),
            "## Standard language features\nerror-cause\n## Proposed language features\nTemporal\n",
        )
        .expect("write synthetic feature config");
        fs::write(
            test_dir.join("a.js"),
            "/*---\nesid: sec-example\nfeatures: [error-cause]\n---*/\nassert(true);",
        )
        .expect("write in-scope test");
        fs::write(
            test_dir.join("b.js"),
            "/*---\nfeatures: [Temporal]\n---*/\n",
        )
        .expect("write out-of-scope test");
        fs::write(
            test_dir.join("c.js"),
            "/*---\nnegative:\n  phase: parse\n  type: SyntaxError\nincludes: [asyncHelpers.js]\n---*/\n",
        )
        .expect("write negative test with unsupported include");

        let manifest = generate(&root, "deadbeef", HARNESS_POLICY).expect("generate manifest");
        assert_eq!(manifest.entries.len(), 2);
        assert_eq!(manifest.excluded_post_es2022, 1);
        assert_eq!(manifest.negative_tests(), 1);
        assert_eq!(manifest.negative_invalid(), 0);
        assert_eq!(manifest.skip_reasons.len(), 2);
        assert!(manifest.skip_reasons.iter().any(|s| s
            .reason
            .starts_with("harness:unsupported-include:asyncHelpers.js")));
        let first_hash = manifest.hash();
        let second = generate(&root, "deadbeef", HARNESS_POLICY).expect("regenerate manifest");
        assert_eq!(second.hash(), first_hash);
        fs::remove_dir_all(&root).ok();
    }
}

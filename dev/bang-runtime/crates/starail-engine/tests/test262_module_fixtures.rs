//! Regressions for the Test262 module runner entry point: sibling fixture
//! resolution and harness-guard behavior.  These exercise the same C API used
//! by `run_file --test262-module`, not internal VM helpers.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn fixture_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "starail-t262-modfix-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, src).unwrap();
    path
}

#[test]
fn relative_fixture_specifier_resolves_and_binding_is_live() {
    let dir = fixture_dir("resolve");
    write(
        &dir,
        "helper_FIXTURE.js",
        "export let v = 1; export function bump() { v = 2; }",
    );
    let entry = write(
        &dir,
        "main.js",
        "import { v, bump } from './helper_FIXTURE.js';\n\
         assert.sameValue(v, 1); bump(); assert.sameValue(v, 2);",
    );
    let result = starail_engine::capi::run_module_test262_file(entry.to_str().unwrap());
    assert!(result.is_ok(), "fixture import failed: {result:?}");
}

#[test]
fn sibling_without_import_is_still_registered() {
    // A fixture may be imported under its bare name (no `./`).
    let dir = fixture_dir("bare");
    write(&dir, "dep.js", "export const x = 41;");
    let entry = write(
        &dir,
        "main.js",
        "import { x } from 'dep.js'; assert.sameValue(x, 41);",
    );
    let result = starail_engine::capi::run_module_test262_file(entry.to_str().unwrap());
    assert!(result.is_ok(), "bare fixture import failed: {result:?}");
}

#[test]
fn virtual_specifier_is_a_runner_artifact_error() {
    // Test262 uses placeholder specifiers such as `<module source>` that no
    // filesystem fixture can satisfy; the runner classifies these as artifacts.
    let dir = fixture_dir("virtual");
    let entry = write(
        &dir,
        "main.js",
        "import x from '<module source>';",
    );
    let err = starail_engine::capi::run_module_test262_file(entry.to_str().unwrap())
        .expect_err("virtual specifier should not resolve");
    assert!(err.contains("Module not found: <module source>"), "{err}");
}

#[test]
fn donotevaluate_guard_throws_test262_error() {
    let err = starail_engine::capi::run_source_test262("$DONOTEVALUATE();")
        .expect_err("guard must fail when reached");
    assert!(err.contains("DONOTEVALUATE"), "{err}");
}

#[test]
fn module_early_error_duplicate_export_is_rejected() {
    let dir = fixture_dir("early");
    let entry = write(&dir, "main.js", "export const x = 1; export const x = 2;");
    assert!(starail_engine::capi::run_module_test262_file(entry.to_str().unwrap()).is_err());
}

#[test]
fn module_early_errors_duplicate_import_and_forbidden_binding() {
    let dir = fixture_dir("early-import");
    for (label, source) in [
        ("dup-local", "import { a, b as a } from 'm';"),
        ("eval-binding", "import eval from 'm';"),
        ("arguments-binding", "import * as arguments from 'm';"),
        ("dup-default", "export default 1; export default 2;"),
        (
            "dup-reexport",
            "export { x as v } from 'a'; export { y as v } from 'b';",
        ),
    ] {
        let entry = write(&dir, &format!("{label}.js"), source);
        let err = starail_engine::capi::run_module_test262_file(entry.to_str().unwrap())
            .expect_err("{label} should be a module early error");
        // oxc surfaces some of these early errors itself with its own wording;
        // accept either the oxc diagnostic or the parser-postcheck diagnostic.
        let ok = match label {
            "dup-local" => err.contains("Duplicate import binding: a"),
            "eval-binding" => err.contains("Invalid import binding: eval"),
            "arguments-binding" => err.contains("Invalid import binding: arguments"),
            "dup-default" => err.contains("default"),
            _ => err.contains("Duplicate export name: v") || err.contains("Duplicated export 'v'"),
        };
        assert!(ok, "{label}: {err}");
    }
}

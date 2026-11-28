// Go Host から通る入口 (bang_run) と同じ内部経路の検証。
use starail_engine::capi::run_source_stdhost;

#[test]
fn stdhost_path_runs_arithmetic() {
    run_source_stdhost("let x = 1 + 2; console.log(x);").unwrap();
}

#[test]
fn stdhost_path_runs_recursion() {
    run_source_stdhost(
        "function fact(n) { if (n < 1) { return 1; } return n * fact(n - 1); } console.log(fact(5));",
    )
    .unwrap();
}

#[test]
fn error_is_reported() {
    assert!(run_source_stdhost("console.log(undefinedVar);").is_err());
}

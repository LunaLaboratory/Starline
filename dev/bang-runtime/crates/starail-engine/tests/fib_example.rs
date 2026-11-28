// examples/fib.js と同じソースで、staticlib 経由と同じ内部経路を検証する。
use starail_engine::capi::run_source_stdhost;

const FIB: &str = r#"
function fib(n) {
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

let i = 0;
while (i < 10) {
    console.log(fib(i));
    i = i + 1;
}
"#;

#[test]
fn fib_example_runs() {
    run_source_stdhost(FIB).unwrap();
}

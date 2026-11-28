// BigInt 値・算術・BigInt()・リテラルの最小実装を検証する。
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host};
use starail_engine::Vm;

struct CaptureHost {
    lines: Rc<RefCell<Vec<String>>>,
}

impl Host for CaptureHost {
    fn call(&mut self, _module: &str, _op: &str, args: &[Value]) -> Value {
        self.lines.borrow_mut().push(
            args.iter()
                .map(display_host_value)
                .collect::<Vec<_>>()
                .join(" "),
        );
        Value::Undefined
    }
}

fn run(src: &str) -> Vec<String> {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn literals_and_arithmetic() {
    let out = run("console.log(1n + 2n, 5n - 3n, 6n * 7n, 10n / 3n, 10n % 3n);");
    assert_eq!(out, vec!["3 2 42 3 1"]);
}

#[test]
fn typeof_bigint() {
    let out = run("console.log(typeof 1n);");
    assert_eq!(out, vec!["bigint"]);
}

#[test]
fn bigint_constructor() {
    let out = run(
        "console.log(BigInt(123), BigInt(\"456\"), BigInt(true), BigInt(\"0x10\"), BigInt(0n));",
    );
    assert_eq!(out, vec!["123 456 1 16 0"]);
}

#[test]
fn large_values_are_exact() {
    let out = run(
        "console.log(9007199254740993n + 1n, 123456789012345678901234567890n * 2n);",
    );
    assert_eq!(out, vec!["9007199254740994 246913578024691357802469135780"]);
}

#[test]
fn comparisons_and_equality() {
    let out = run("console.log(1n < 2n, 2n >= 2n, 1n === 1n, 1n === 1, 1n !== 2n);");
    assert_eq!(out, vec!["true true true false true"]);
}

#[test]
fn unary_negation_and_truthiness() {
    let out = run("console.log(-5n, !0n, !1n);");
    assert_eq!(out, vec!["-5 true false"]);
}

#[test]
fn string_conversion() {
    let out = run("console.log(\"\" + 42n, String(7n));");
    assert_eq!(out, vec!["42 7"]);
}

#[test]
fn mixing_with_number_throws() {
    let out = run("try { let x = 1n + 1; } catch (e) { console.log(\"caught\"); }");
    assert_eq!(out, vec!["caught"]);
}

#[test]
fn invalid_conversions_throw() {
    let out = run(
        "try { BigInt(1.5); } catch (e) { console.log(\"range\"); } \
         try { BigInt(\"oops\"); } catch (e) { console.log(\"syntax\"); } \
         try { let x = +1n; } catch (e) { console.log(\"unary\"); }",
    );
    assert_eq!(out, vec!["range", "syntax", "unary"]);
}

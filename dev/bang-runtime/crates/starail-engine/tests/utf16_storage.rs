// True UTF-16 string storage: lone surrogates survive and all
// length / indexing / slice operations are UTF-16 code-unit based.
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
fn lone_surrogate_survives_json_parse() {
    let out = run(
        r#"
        var s = JSON.parse('"\\uD800"');
        console.log(s.length, s.charCodeAt(0));
        console.log(s[0] === s[0], s[0] === JSON.parse('"\\uDC00"')[0]);
        console.log(JSON.stringify(s));
        "#,
    );
    assert_eq!(out, vec!["1 55296", "true false", r#""\ud800""#]);
}

#[test]
fn length_and_index_are_code_units_not_scalars() {
    let out = run(
        r#"
        var s = "😀A";
        console.log(s.length, s.charCodeAt(0), s.charCodeAt(1), s.charCodeAt(2));
        console.log(s[0] === s[1], s[1] === s[2]);
        console.log(s.slice(0, 1).charCodeAt(0));
        console.log(s.at(-2).charCodeAt(0));
        "#,
    );
    assert_eq!(
        out,
        vec!["3 55357 56832 65", "false false", "55357", "56832"]
    );
}

#[test]
fn slice_family_preserves_lone_surrogates() {
    let out = run(
        r#"
        var s = JSON.parse('"\\uD800A\\uDC00"');
        console.log(s.length);
        console.log(s.slice(0, 1).charCodeAt(0));
        console.log(s.substring(1, 2) === "A");
        console.log(s.substr(2, 1).charCodeAt(0));
        console.log(s.at(-1).charCodeAt(0));
        "#,
    );
    assert_eq!(out, vec!["3", "55296", "true", "56320", "56320"]);
}

#[test]
fn search_uses_utf16_code_units() {
    let out = run(
        r#"
        var s = JSON.parse('"A\\uD800B"');
        var needle = JSON.parse('"\\uD800"');
        console.log(s.indexOf(needle), s.includes(needle), s.lastIndexOf(needle));
        console.log(s.indexOf("B"), s.indexOf(needle, 2));
        "#,
    );
    assert_eq!(out, vec!["1 true 1", "2 -1"]);
}

#[test]
fn json_stringify_uses_wellformed_surrogate_escapes() {
    let out = run(
        r#"
        console.log(JSON.stringify(JSON.parse('"\\uDC00"')));
        console.log(JSON.stringify(JSON.parse('"\\uD800\\uD800"')));
        console.log(JSON.stringify(JSON.parse('"\\uD83D\\uDE00"')));
        "#,
    );
    assert_eq!(
        out,
        vec![r#""\udc00""#, r#""\ud800\ud800""#, r#""😀""#]
    );
}

#[test]
fn regexp_match_object_is_utf16_based() {
    let out = run(
        r#"
        var s = "x😀y";
        var m = /😀/.exec(s);
        console.log(m.index, m[0].length, m.input.length);
        console.log(/😀/u.test(s));
        "#,
    );
    assert_eq!(out, vec!["1 2 4", "true"]);
}

#[test]
fn concatenation_preserves_lone_surrogates() {
    let out = run(
        r#"
        var s = JSON.parse('"\\uD800"');
        var t = s + "A";
        console.log(t.length, t.charCodeAt(0), t.charCodeAt(1));
        var u = `${s}A`;
        console.log(u.length, u.charCodeAt(0), u.charCodeAt(1));
        "#,
    );
    assert_eq!(out, vec!["2 55296 65", "2 55296 65"]);
}

#[test]
fn host_abi_boundary_is_lossy_but_internal_units_are_not() {
    // Host ABI (console.log) では UTF-8 へ落とすため孤立サロゲートは U+FFFD になる。
    // 内部のコードユニットは保持されているため charCodeAt は元の値を返す。
    let out = run(
        r#"
        var s = JSON.parse('"\\uD800"');
        console.log(s.charAt(0));
        console.log(s.charCodeAt(0));
        "#,
    );
    assert_eq!(out, vec!["\u{FFFD}", "55296"]);
}

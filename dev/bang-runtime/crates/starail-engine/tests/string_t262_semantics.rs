// crash31-06: String Test262 ES2022 semantics (UTF-16 / coercion / descriptors / prototype).
// ES2024 isWellFormed / toWellFormed are intentionally out of scope.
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
        .unwrap_or_else(|e| panic!("execution error: {e}\n--- source ---\n{src}"));
    let out = lines.borrow().clone();
    out
}

fn thrown(src: &str) -> String {
    run(&format!(
        "function t(f) {{ try {{ f(); return 'no'; }} catch (e) {{ return e.name; }} }} console.log(t(function () {{ {src} }}));"
    ))
    .into_iter()
    .next()
    .unwrap_or_default()
}

// ------------------------------------------------ receiver ToString coercion

#[test]
fn string_methods_coerce_receiver() {
    let out = run(
        r#"
        var o = { toString: function () { return 'a\uD83D\uDE00b'; } };
        var P = String.prototype;
        console.log(P.slice.call(o, 1, 3) === '\uD83D\uDE00',
                    P.substring.call(o, 1, 2).length, P.substr.call(o, 1, 1).length);
        console.log(P.indexOf.call(o, '\uD83D\uDE00') === 1,
                    P.includes.call(o, '\uD83D\uDE00'), P.lastIndexOf.call(o, 'b') === 3);
        console.log(P.at.call(o, 1).charCodeAt(0) === 0xD83D,
                    P.startsWith.call(o, 'a'), P.endsWith.call(o, 'b'));
        console.log(P.padStart.call(o, 5, '-').length, P.repeat.call(o, 2).length,
                    P.trim.call(o).length, P.concat.call(o, '!') === 'a\uD83D\uDE00b!');
        "#,
    );
    assert_eq!(
        out,
        vec!["true 1 1", "true true true", "true true true", "5 8 4 true"]
    );
}

#[test]
fn string_methods_reject_null_and_symbol_receiver() {
    assert_eq!(thrown("String.prototype.slice.call(null, 0);"), "TypeError");
    assert_eq!(thrown("String.prototype.indexOf.call(undefined, 'a');"), "TypeError");
    assert_eq!(thrown("String.prototype.repeat.call(Symbol(), 2);"), "TypeError");
    assert_eq!(thrown("String.prototype.startsWith.call(Symbol('x'), 'S');"), "TypeError");
    assert_eq!(thrown("'abc'.concat(Symbol());"), "TypeError");
    assert_eq!(thrown("String.prototype.split.call(Symbol(), '');"), "TypeError");
}

// ------------------------------------------------ numeric / string argument coercion

#[test]
fn string_method_args_use_tointegerorinfinity() {
    let out = run(
        r#"
        var one = { valueOf: function () { return 1; } };
        console.log('abc'.slice(one).charCodeAt(0) === 98);
        console.log('abc'.indexOf('b', one) === 1);
        console.log('abc'.substring(one) === 'bc');
        console.log('abc'.at(one) === 'b');
        console.log('abc'.startsWith('b', one), 'abc'.endsWith('b', one));
        console.log('a'.padStart(3, { toString: function () { return 'xy'; } }) === 'xya');
        console.log('ab'.repeat({ valueOf: function () { return 2; } }) === 'abab');
        "#,
    );
    assert_eq!(
        out,
        vec!["true", "true", "true", "true", "true false", "true", "true"]
    );
}

#[test]
fn string_split_limit_coercion() {
    let out = run(
        r#"
        console.log('abc'.split('', { valueOf: function () { return 2; } }).length);
        console.log('abc'.split('', NaN).length);
        console.log('abc'.split('', undefined).length);
        "#,
    );
    assert_eq!(out, vec!["2", "0", "3"]);
}

// ------------------------------------------------ UTF-16 code-unit semantics

#[test]
fn string_methods_count_utf16_code_units() {
    let out = run(
        r#"
        var s = '\uD83D\uDE00';
        console.log(s.length, s.at(0).charCodeAt(0), s.at(1).charCodeAt(0));
        console.log(s.padStart(3, '-').length, s.padEnd(4, '\uD83D\uDE00').length);
        console.log(s.repeat(2).length, s.split('').length, s.trim().length);
        console.log(s.startsWith('\uD83D'), s.endsWith('\uDE00'));
        console.log(s.indexOf('\uDE00') === 1, s.lastIndexOf('\uD83D') === 0);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "2 55357 56832",
            "3 4",
            "4 2 2",
            "true true",
            "true true",
        ]
    );
}

#[test]
fn trim_preserves_lone_surrogates_and_uses_es_whitespace() {
    let out = run(
        r#"
        var s = '\uFEFF \uD800\u00A0';
        var t = s.trim();
        console.log(t.length, t.charCodeAt(0));
        console.log(s.trimStart().length, s.trimEnd().length);
        "#,
    );
    assert_eq!(out, vec!["1 55296", "2 3"]);
}

// ------------------------------------------------ builtin descriptors (ES2022 lengths)

#[test]
fn string_builtin_length_values_match_es2022() {
    let out = run(
        r#"
        console.log(String.fromCharCode.length, String.raw.length,
                    String.prototype.padStart.length, String.prototype.padEnd.length);
        "#,
    );
    assert_eq!(out, vec!["1 1 1 1"]);
}

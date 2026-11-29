// crash30-16: String UTF-16 code-unit coercion and builtin name/length descriptor residuals.
// Mirrors Test262 String/prototype/codePointAt and built-in propertyHelper cases.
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

fn err_name(src: &str) -> String {
    run(src).into_iter().next().unwrap_or_default()
}

// ------------------------------------------------- codePointAt position coercion

#[test]
fn codepointat_coerces_position_to_integer() {
    let out = run(
        r#"
        var s = "\uD800\uDC00";
        console.log(s.codePointAt(''), s.codePointAt('0'), s.codePointAt(NaN),
                    s.codePointAt(false), s.codePointAt(null), s.codePointAt(undefined),
                    s.codePointAt([]));
        console.log(s.codePointAt('1'), s.codePointAt(true), s.codePointAt([1]));
        console.log('abc'.codePointAt(1.9), 'abc'.codePointAt(-0.9),
                    'abc'.codePointAt(-1), 'abc'.codePointAt(Infinity),
                    'abc'.codePointAt(-Infinity), 'abc'.codePointAt());
        console.log('abc'.codePointAt({ valueOf: function () { return 2; } }),
                    'abc'.codePointAt({ toString: function () { return '1'; } }));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "65536 65536 65536 65536 65536 65536 65536",
            "56320 56320 56320",
            "98 97 undefined undefined undefined 97",
            "99 98",
        ]
    );
}

#[test]
fn codepointat_lone_surrogate_paths() {
    let out = run(
        r#"
        console.log("\uD800".codePointAt(0), "\uDC00".codePointAt(0));
        console.log("123\uD800".codePointAt(3), "123\uDAAA".codePointAt(3));
        console.log("\uD800\uDBFF".codePointAt(0), "\uD800\uE000".codePointAt(0));
        console.log("\uDAAA\u0000".codePointAt(0), "\uDBFF\uFFFF".codePointAt(0));
        console.log("\uD800\uDC00".codePointAt(0), "\uD800\uDC00".codePointAt(1));
        console.log("\uDBFF\uDFFF".codePointAt(0));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "55296 56320",
            "55296 55978",
            "55296 55296",
            "55978 56319",
            "65536 56320",
            "1114111",
        ]
    );
}

#[test]
fn codepointat_receiver_is_tostring_coerced() {
    let out = run(
        r#"
        console.log(String.prototype.codePointAt.call(123, 0));
        console.log(String.prototype.codePointAt.call(true, 0));
        console.log(String.prototype.charCodeAt.call(123, 0));
        console.log(String.prototype.charAt.call(123, 0));
        console.log(String.prototype.codePointAt.call({ toString: function () { return 'A\uD800'; } }, 1));
        "#,
    );
    assert_eq!(out, vec!["49", "116", "49", "1", "55296"]);
}

#[test]
fn codepointat_throws_on_symbol_and_nullish_receiver() {
    let throws = |src: &str| {
        err_name(&format!(
            "function t(f) {{ try {{ f(); return 'no'; }} catch (e) {{ return e.name; }} }} console.log(t(function () {{ {src} }}));"
        ))
    };
    assert_eq!(throws("String.prototype.codePointAt.call(null, 1);"), "TypeError");
    assert_eq!(throws("String.prototype.codePointAt.call(undefined, 1);"), "TypeError");
    assert_eq!(throws("String.prototype.codePointAt.call(Symbol(), 1);"), "TypeError");
    assert_eq!(throws("'abc'.codePointAt(Symbol());"), "TypeError");
    assert_eq!(throws("'abc'.codePointAt(1n);"), "TypeError");
}

// ------------------------------------------------ static String coercion / surrogates

#[test]
fn fromcodepoint_and_fromcharcode_coerce_and_preserve_surrogates() {
    let out = run(
        r#"
        console.log(String.fromCodePoint(0xD800).charCodeAt(0),
                    String.fromCodePoint(0xDC00).charCodeAt(0));
        var s = String.fromCodePoint(0x1F600);
        console.log(s.length, s.charCodeAt(0), s.charCodeAt(1));
        console.log(String.fromCodePoint('65'), String.fromCodePoint([66]),
                    String.fromCodePoint(undefined).charCodeAt(0),
                    String.fromCodePoint(NaN).charCodeAt(0));
        console.log(String.fromCharCode(65537).charCodeAt(0),
                    String.fromCharCode(NaN, Infinity).charCodeAt(1));
        "#,
    );
    assert_eq!(out, vec!["55296 56320", "2 55357 56832", "A B 0 0", "1 0"]);
}

#[test]
fn fromcodepoint_rejects_out_of_range_and_symbol() {
    let throws = |src: &str| {
        err_name(&format!(
            "function t(f) {{ try {{ f(); return 'no'; }} catch (e) {{ return e.name; }} }} console.log(t(function () {{ {src} }}));"
        ))
    };
    assert_eq!(throws("String.fromCodePoint(0x110000);"), "RangeError");
    assert_eq!(throws("String.fromCodePoint(-1);"), "RangeError");
    assert_eq!(throws("String.fromCodePoint(Symbol());"), "TypeError");
}

// ------------------------------------------------ builtin name / length descriptors

#[test]
fn string_builtin_length_and_name_values() {
    let out = run(
        r#"
        console.log(String.fromCodePoint.length, String.fromCharCode.length, String.raw.length);
        console.log(String.prototype.codePointAt.length, String.prototype.charAt.length,
                    String.prototype.charCodeAt.length, String.prototype.slice.length,
                    String.prototype.replaceAll.length, String.prototype.trim.length);
        console.log(String.fromCodePoint.name, String.prototype.codePointAt.name);
        console.log('abc'.charAt.name, 'abc'.charAt.length);
        console.log([1].map.name, [1].map.length);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "1 1 1",
            "1 1 1 2 2 0",
            "fromCodePoint codePointAt",
            "charAt 1",
            "map 1",
        ]
    );
}

#[test]
fn string_builtin_length_and_name_descriptors() {
    let out = run(
        r#"
        var l = Object.getOwnPropertyDescriptor(String.prototype.codePointAt, 'length');
        var n = Object.getOwnPropertyDescriptor(String.prototype.codePointAt, 'name');
        console.log(l.value, l.writable, l.enumerable, l.configurable);
        console.log(n.value, n.writable, n.enumerable, n.configurable);
        var fl = Object.getOwnPropertyDescriptor(String.fromCodePoint, 'length');
        console.log(fl.value, fl.writable, fl.enumerable, fl.configurable);
        var bl = Object.getOwnPropertyDescriptor('abc'.charAt, 'length');
        console.log(bl.value, bl.writable, bl.enumerable, bl.configurable);
        console.log(Object.getOwnPropertyNames(String.prototype.codePointAt).join(','));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "1 false false true",
            "codePointAt false false true",
            "1 false false true",
            "1 false false true",
            "length,name",
        ]
    );
}

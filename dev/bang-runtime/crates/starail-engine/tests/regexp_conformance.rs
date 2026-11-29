// RegExp ES2022 conformance: compile(), Unicode sets/property escapes,
// match indices (`d`) と lastIndex のエッジケース。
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
fn prototype_has_compile() {
    let out = run(
        r#"
        console.log(typeof RegExp.prototype.compile);
        var r = /a/;
        console.log(typeof r.compile);
        "#,
    );
    assert_eq!(out, vec!["function", "function"]);
}

#[test]
fn compile_reinitializes_in_place_and_returns_this() {
    let out = run(
        r#"
        var r = /a/gi;
        r.lastIndex = 5;
        var x = r.compile('b', 'g');
        console.log(x === undefined, r.source, r.flags, r.lastIndex);
        console.log(r.test('b'), r.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["true b g 0", "true 1"]);
}

#[test]
fn compile_from_regexp_copies_source_and_flags() {
    let out = run(
        r#"
        var r = /a/gi;
        var x = r.compile(/c/i);
        console.log(x === undefined, r.source, r.flags);
        try { r.compile(/d/i, 'g'); console.log('no-throw'); }
        catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["true c i", "TypeError"]);
}

#[test]
fn compile_and_constructor_reject_bad_flags_and_patterns() {
    let out = run(
        r#"
        var r = /a/;
        try { r.compile('x', 'gg'); } catch (e) { console.log(e.name); }
        try { r.compile('x', 'q'); } catch (e) { console.log(e.name); }
        try { r.compile('\\p{Bogus}', 'u'); } catch (e) { console.log(e.name); }
        try { new RegExp('a', 'uv'); } catch (e) { console.log(e.name); }
        try { new RegExp('\\p{Bogus}', 'u'); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["SyntaxError", "SyntaxError", "SyntaxError", "SyntaxError", "SyntaxError"]);
}

#[test]
fn flags_are_canonical_and_getters_are_precise() {
    let out = run(
        r#"
        console.log(new RegExp('a', 'ysimgd').flags);
        console.log(/a/u.unicode, /a/v.unicode, /a/v.unicodeSets, /a/d.hasIndices);
        console.log(/a/gi.global, /a/gi.ignoreCase, /a/m.multiline, /a/s.dotAll, /a/y.sticky);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "dgimsy",
            "true false true true",
            "true true true true true",
        ]
    );
}

#[test]
fn unicode_property_escapes_with_u_and_v() {
    let out = run(
        r#"
        console.log(/\p{L}/u.test('x'), /\P{L}/u.test('1'));
        console.log(/\p{Script=Greek}/u.test('\u03b1'), /\p{Sc}/u.test('$'));
        console.log(/\p{L}/v.test('x'), /\p{Script=Greek}/v.test('\u03b1'));
        "#,
    );
    assert_eq!(out, vec!["true true", "true true", "true true"]);
}

#[test]
fn unicode_set_operations_and_string_of() {
    let out = run(
        r#"
        console.log(/[[\p{L}]--[a-z]]/v.test('A'));
        console.log(/[[\p{L}]--[a-z]]/v.test('a'));
        console.log(/[\p{L}&&\p{ASCII}]/v.test('A'));
        console.log(/[\p{L}&&\p{ASCII}]/v.test('\u03b1'));
        console.log(/[\q{ab|cd}]/v.test('cd'), /[\q{ab|cd}]/v.test('xy'));
        "#,
    );
    assert_eq!(out, vec!["true", "false", "true", "false", "true false"]);
}

#[test]
fn exec_match_object_exposes_indices_and_named_groups() {
    let out = run(
        r#"
        var m = /(?<x>a)(b)/d.exec('zab');
        console.log(m.index, m.indices[0][0], m.indices[0][1]);
        console.log(m.indices[1][0], m.indices[1][1], m.indices[2][0], m.indices[2][1]);
        console.log(m.groups.x, m.indices.groups.x[0], m.indices.groups.x[1]);
        "#,
    );
    assert_eq!(out, vec!["1 1 3", "1 2 2 3", "a 1 2"]);
}

#[test]
fn string_match_and_matchall_propagate_indices() {
    let out = run(
        r#"
        var sm = 'zab'.match(/(a)(b)/d);
        console.log(sm.indices[0][0], sm.indices[1][0], sm.indices[2][1]);
        var a = [...'a1b2'.matchAll(/\d/gd)];
        console.log(a.length, a[0].indices[0][0], a[0].indices[0][1]);
        console.log(a[1].indices[0][0], a[1].indices[0][1]);
        "#,
    );
    assert_eq!(out, vec!["1 1 3", "2 1 2", "3 4"]);
}

#[test]
fn sticky_regex_matches_only_at_last_index() {
    let out = run(
        r#"
        console.log(/b/y.test('abc'));
        var r = /b/y; r.lastIndex = 1; console.log(r.test('abc'), r.lastIndex);
        var r2 = /b/y; r2.lastIndex = 2; console.log(r2.test('abc'), r2.lastIndex);
        var r3 = /ab/y; r3.lastIndex = 1; console.log(r3.test('zab'), r3.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["false", "true 2", "false 0", "true 3"]);
}

#[test]
fn last_index_fractional_negative_nan_and_past_end() {
    let out = run(
        r#"
        var a = /a/g; a.lastIndex = -3; console.log(a.test('a'), a.lastIndex);
        var b = /a/g; b.lastIndex = 2.9; console.log(b.test('a'), b.lastIndex);
        var c = /a/g; c.lastIndex = NaN; console.log(c.test('a'), c.lastIndex);
        var d = /a/g; d.lastIndex = 99; console.log(d.test('a'), d.lastIndex);
        var e = /a/; e.lastIndex = 5; console.log(e.test('a'), e.lastIndex);
        "#,
    );
    assert_eq!(
        out,
        vec!["true 1", "false 0", "true 1", "false 0", "true 5"]
    );
}

#[test]
fn compile_then_sticky_last_index_starts_fresh() {
    let out = run(
        r#"
        var r = /a/g;
        r.lastIndex = 9;
        r.compile('a', 'y');
        console.log(r.source, r.flags, r.lastIndex);
        console.log(r.test('ab'), r.lastIndex);
        console.log(r.test('ab'), r.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["a y 0", "true 1", "false 0"]);
}

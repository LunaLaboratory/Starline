// Deep regress-wrapper semantics: lastIndex coercion, zero-length match
// advancement, UTF-16 preservation, named groups / indices, set operations,
// String/RegExp integration and backtracking.
// Expected values were cross-checked against Node 24 for each case.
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
    let result: Vec<String> = lines.borrow().clone();
    result
}

#[test]
fn last_index_is_coerced_with_to_integer_or_infinity() {
    let out = run(
        r#"
        var a = /a/g; a.lastIndex = "2"; console.log(a.test("ba"), a.lastIndex);
        var b = /a/g; b.lastIndex = true; console.log(b.test("a"), b.lastIndex);
        var c = /a/g; c.lastIndex = { valueOf: function () { return 2; } };
        console.log(c.test("ba"), c.lastIndex);
        var d = /a/g; d.lastIndex = Infinity; console.log(d.test("a"), d.lastIndex);
        var e = /a/g; e.lastIndex = -Infinity; console.log(e.test("a"), e.lastIndex);
        var f = /a/g; f.lastIndex = NaN; console.log(f.test("a"), f.lastIndex);
        var g = /a/g; g.lastIndex = 1.9; console.log(g.test("ba"), g.lastIndex);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "false 0",
            "false 0",
            "false 0",
            "false 0",
            "true 1",
            "true 1",
            "true 2",
        ]
    );
}

#[test]
fn empty_match_advances_by_code_point_under_unicode_flags() {
    let out = run(
        r#"
        console.log([..."😀".matchAll(/(?:)/gu)].map(function (m) { return m.index; }).join(","));
        console.log([..."😀".matchAll(/(?:)/gv)].map(function (m) { return m.index; }).join(","));
        console.log([..."😀".matchAll(/(?:)/g)].map(function (m) { return m.index; }).join(","));
        "#,
    );
    assert_eq!(out, vec!["0,2", "0,2", "0,1,2"]);
}

#[test]
fn global_match_with_empty_regex_terminates() {
    let out = run(
        r#"
        var a = "😀".match(/(?:)/gu);
        var b = "😀".match(/(?:)/g);
        console.log(a.length, b.length, a[0] === "", b[0] === "");
        "#,
    );
    assert_eq!(out, vec!["2 3 true true"]);
}

#[test]
fn replace_empty_matches_preserve_utf16_units() {
    let out = run(
        r#"
        var u = "😀".replace(/(?:)/gu, ".");
        var n = "😀".replace(/(?:)/g, ".");
        console.log(u.length, u === ".😀.");
        console.log(n.length);
        "#,
    );
    assert_eq!(out, vec!["4 true", "5"]);
}

#[test]
fn split_keeps_trailing_empty_and_captures() {
    let out = run(
        r#"
        var a = "a1b2".split(/(\d)/);
        console.log(a.length, a.join("|"));
        var b = "a1".split(/(\d)/);
        console.log(b.length, b.join("|"));
        "#,
    );
    assert_eq!(out, vec!["5 a|1|b|2|", "3 a|1|"]);
}

#[test]
fn split_empty_separator_respects_unicode_flag() {
    let out = run(
        r#"
        var u = "😀".split(/(?:)/u);
        var n = "😀".split(/(?:)/);
        var lit = "😀".split("");
        console.log(u.length, u[0] === "😀");
        console.log(n.length, n[0].length, n[1].length);
        console.log(lit.length, lit[0].length, lit[1].length);
        "#,
    );
    assert_eq!(out, vec!["1 true", "2 1 1", "2 1 1"]);
}

#[test]
fn direct_symbol_match_all_requires_global() {
    // ES2022: RegExp.prototype[Symbol.matchAll] throws TypeError when g is absent.
    let out = run(
        r#"
        try { [.../a/[Symbol.matchAll]("a")]; console.log("no-throw"); }
        catch (e) { console.log(e.name); }
        console.log([.../a/g[Symbol.matchAll]("aa")].length);
        var r = /a/y; r.lastIndex = 1;
        try { [...r[Symbol.matchAll]("aa")]; console.log("no-throw"); }
        catch (e) { console.log(e.name); }
        try { [..."a".matchAll(/a/)]; console.log("no-throw"); }
        catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["TypeError", "2", "TypeError", "TypeError"]);
}

#[test]
fn match_all_snapshots_coerced_last_index_without_mutating() {
    let out = run(
        r#"
        var r = /a/g;
        r.lastIndex = "1";
        var a = [...r[Symbol.matchAll]("aa")];
        console.log(a.length, r.lastIndex);
        var s = /a/g; s.lastIndex = 2;
        var b = [...s[Symbol.matchAll]("aa")];
        console.log(b.length, s.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["1 1", "0 2"]);
}

#[test]
fn sticky_global_and_failure_reset_last_index() {
    let out = run(
        r#"
        var r = /a/gy;
        r.lastIndex = 1;
        console.log(r.test("ba"), r.lastIndex);
        console.log(r.test("ba"), r.lastIndex);
        var s = /a/y; s.lastIndex = 99;
        console.log(s.test("a"), s.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["true 2", "false 0", "false 0"]);
}

#[test]
fn named_groups_and_indices_survive_match_all() {
    let out = run(
        r#"
        var all = [..."a1b2".matchAll(/(?<k>[a-z])(?<d>\d)/gd)];
        console.log(all.length, all[0].indices.groups.k[0], all[1].indices.groups.d[1]);
        var m = /(?<x>a)|(?<y>b)/d.exec("b");
        console.log(m.groups.x, m.groups.y, m.indices[1], m.indices[2][0], m.indices[2][1]);
        "#,
    );
    assert_eq!(out, vec!["2 0 4", "undefined b undefined 0 1"]);
}

#[test]
fn unicode_property_escapes_and_set_operations() {
    let out = run(
        r#"
        console.log(/\p{Letter}/u.test("x"), /\P{Letter}/u.test("1"));
        console.log(/[[\p{L}]--[a-z]]/v.test("A"), /[[\p{L}]--[a-z]]/v.test("a"));
        console.log(/[\q{ab|cd}]/v.test("cd"), /[\q{ab|cd}]/v.test("xy"));
        console.log(/\p{L}/.test("p{L}"), /\p{L}/.test("x"));
        "#,
    );
    assert_eq!(out, vec!["true true", "true false", "true false", "true false"]);
}

#[test]
fn backtracking_greedy_lazy_backref_and_lookaround() {
    let out = run(
        r#"
        console.log(/a.*b/.exec("a1b2b")[0]);
        console.log(/a.*?b/.exec("a1b2b")[0]);
        console.log(/(\w)\1/.exec("aab")[0]);
        console.log(/\d+(?=px)/.exec("12px34")[0]);
        console.log(/(?<=@)\w+/.exec("a@b")[0]);
        console.log(/(a+)+$/.exec("aaaa")[0].length);
        "#,
    );
    assert_eq!(out, vec!["a1b2b", "a1b", "aa", "12", "b", "4"]);
}

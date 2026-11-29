// String/RegExp edge cases: matchAll iterator protocol, callable substitutions,
// Unicode property escapes, lastIndex, named groups/indices, UTF-16 indices,
// locale methods.  These are spec-oriented regression tests for the conformance
// work on branch `string-regexp-conformance2`.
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
    let result = lines.borrow().clone();
    result
}

#[test]
fn match_all_is_an_iterator_not_an_array() {
    let out = run(
        r#"
        const it = "a1b2".matchAll(/\d/g);
        console.log(typeof it.next, Array.isArray(it));
        console.log(it[Symbol.iterator]() === it);
        console.log(it.next().value[0], it.next().value[0], it.next().done);
        "#,
    );
    assert_eq!(out, vec!["function false", "true", "1 2 true"]);
}

#[test]
fn match_all_iterator_works_with_for_of_and_spread() {
    let out = run(
        r#"
        let sum = 0;
        for (const m of "a1b2".matchAll(/\d/g)) sum += Number(m[0]);
        console.log(sum);
        console.log([..."x3y4".matchAll(/\d/g)].length);
        "#,
    );
    assert_eq!(out, vec!["3", "2"]);
}

#[test]
fn replace_callable_receives_match_captures_position_and_input() {
    let out = run(
        r#"
        console.log("abc".replace(/b/, (m, i, s) => m.toUpperCase() + ":" + i + ":" + s));
        console.log("a1b22".replace(/([a-z])(\d+)/g, (m, a, b, i) => a + b + "@" + i));
        "#,
    );
    assert_eq!(out, vec!["aB:1:abcc", "a1@0b22@2"]);
}

#[test]
fn replace_callable_receives_named_groups_object() {
    let out = run(
        r#"
        console.log("ab".replace(/(?<x>a)(?<y>b)/, (m, x, y, i, s, g) => g.x + g.y + "/" + x + y));
        "#,
    );
    assert_eq!(out, vec!["ab/ab"]);
}

#[test]
fn callback_thrown_exception_is_catchable_from_builtin() {
    let out = run(
        r#"
        let caught = "none";
        try { [1].map(() => { throw new TypeError("boom"); }); }
        catch (e) { caught = e.name; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["TypeError"]);
}

#[test]
fn replace_callable_exception_propagates_to_catch() {
    let out = run(
        r#"
        let caught = false;
        try { "abc".replace(/b/, () => { throw new TypeError("boom"); }); }
        catch (e) { caught = e.name; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["TypeError"]);
}

#[test]
fn replace_string_substitution_patterns() {
    let out = run(
        r#"
        console.log("abc".replace(/b/, "[$&][$`][$']"));
        console.log("a1b2".replace(/([a-z])(\d)/g, "$2$1"));
        console.log("ab".replace(/(?<x>a)(?<y>b)/, "$<y>$<x>"));
        console.log("abc".replace(/b/, "$$"));
        "#,
    );
    assert_eq!(out, vec!["a[b][a][c]c", "1a2b", "ba", "a$c"]);
}

#[test]
fn replace_all_string_and_regexp() {
    let out = run(
        r#"
        console.log("a-b-c".replaceAll("-", "+"));
        console.log("aaa".replaceAll(/a/g, "X"));
        console.log("aaa".replaceAll(/a/g, () => "X"));
        console.log("aaa".replaceAll("a", (m) => m.toUpperCase()));
        console.log("".replaceAll("", "-"));
        "#,
    );
    assert_eq!(out, vec!["a+b+c", "XXX", "XXX", "AAA", "-"]);
}

#[test]
fn replace_all_rejects_non_global_regexp() {
    let out = run(
        r#"
        let caught = false;
        try { "aaa".replaceAll(/a/, "X"); } catch (e) { caught = e.name; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["TypeError"]);
}

#[test]
fn string_search_and_match_use_utf16_indices() {
    let out = run(
        r#"
        console.log("😀b".search("b"));
        console.log("😀b".match("b").index);
        console.log("😀b😀".replace("b", "X"));
        console.log("😀b😀".indexOf("b"));
        "#,
    );
    assert_eq!(out, vec!["2", "2", "😀X😀", "2"]);
}

#[test]
fn named_groups_and_indices_in_exec_and_match_all() {
    let out = run(
        r#"
        const m = /(?<x>a)(?<y>b)/d.exec("zab");
        console.log(m.groups.x, m.groups.y, m.indices.groups.x[0], m.indices.groups.y[1]);
        const all = [..."a1b2".matchAll(/(?<k>[a-z])(?<d>\d)/gd)];
        console.log(all.length, all[0].groups.k, all[1].indices.groups.d[0]);
        "#,
    );
    assert_eq!(out, vec!["a b 1 3", "2 a 3"]);
}

#[test]
fn global_exec_loop_resets_last_index_on_failure() {
    let out = run(
        r#"
        const re = /a/g;
        const seen = [];
        let m;
        while ((m = re.exec("a a")) !== null) seen.push(m.index);
        console.log(seen.join(","), re.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["0,2 0"]);
}

#[test]
fn unicode_property_escapes_broad_categories() {
    let out = run(
        r#"
        console.log(/\p{Letter}/u.test("x"), /\p{Number}/u.test("7"));
        console.log(/\p{White_Space}/u.test(" "), /\P{Letter}/u.test("1"));
        console.log(/\p{Script=Latin}/u.test("a"), /\p{Script=Cyrillic}/u.test("Я"));
        "#,
    );
    assert_eq!(out, vec!["true true", "true true", "true true"]);
}

#[test]
fn match_all_snapshots_last_index_at_creation() {
    let out = run(
        r#"
        const re = /a/g;
        re.lastIndex = 2;
        const it = "a a a".matchAll(re);
        re.lastIndex = 0;
        console.log([...it].map(m => m.index).join(","), re.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["2,4 0"]);
}

#[test]
fn regex_unicode_flag_uses_code_point_indices() {
    let out = run(
        r#"
        const all = [..."😀a".matchAll(/./gu)];
        console.log(all.length, all[0].index, all[1].index);
        console.log("a😀b".replace(/😀/gu, "X"));
        "#,
    );
    assert_eq!(out, vec!["2 0 2", "aXb"]);
}

#[test]
fn replace_coerces_non_string_replacement_results() {
    let out = run(
        r#"
        console.log("ab".replace(/b/, () => 42));
        console.log("ab".replace(/b/, () => undefined));
        console.log("ab".replace(/b/));
        "#,
    );
    assert_eq!(out, vec!["a42", "aundefined", "aundefined"]);
}

#[test]
fn locale_methods_are_available_and_ignore_unknown_locales() {
    let out = run(
        r#"
        console.log(typeof "a".toLocaleLowerCase, typeof "A".toLocaleUpperCase);
        console.log("Ä".toLocaleLowerCase("tr"), "ä".toLocaleUpperCase("en-US"));
        console.log("a".localeCompare("b", "en", { sensitivity: "base" }) < 0);
        "#,
    );
    assert_eq!(out, vec!["function function", "ä Ä", "true"]);
}

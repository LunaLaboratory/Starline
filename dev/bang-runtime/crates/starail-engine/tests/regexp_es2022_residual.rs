// Focused ES2022 RegExp residual regressions:
//   - dotAll / supplementary-plane code-unit semantics
//   - RegExp constructor return (call vs construct) semantics
//   - RegExp.prototype accessor + lastIndex data descriptors
//   - RegExpBuiltinExec legacy lastIndex / match-array semantics
// Expected values were cross-checked against ES2022 / Node 24 behaviour.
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
fn dotall_matches_one_code_unit_without_unicode_flag() {
    let out = run(
        r#"
        console.log(/^.$/s.test("a"), /^.$/s.test("\u{10300}"), /^.$/su.test("\u{10300}"));
        console.log(/^.$/.test("\u{10300}"), /^.$/u.test("\u{10300}"));
        console.log(/^.$/s.test("\n"), /^.$/s.test("\uD800"), /^.$/.test("\n"));
        "#,
    );
    assert_eq!(out, vec!["true false true", "false true", "true true false"]);
}

#[test]
fn constructor_call_form_returns_same_regexp_like_object() {
    let out = run(
        r#"
        var obj = { constructor: RegExp };
        obj[Symbol.match] = true;
        console.log(RegExp(obj) === obj);
        console.log(RegExp(obj, "") === obj);
        "#,
    );
    assert_eq!(out, vec!["true", "false"]);
}

#[test]
fn constructor_form_copies_source_and_flags_but_resets_last_index() {
    let out = run(
        r#"
        var re = /a/gi;
        re.lastIndex = 3;
        var copy = new RegExp(re);
        console.log(copy !== re, copy.source, copy.flags, copy.lastIndex, re.lastIndex);
        var flagged = RegExp(re, "s");
        console.log(flagged !== re, flagged.source, flagged.flags);
        console.log(RegExp().toString(), RegExp().source);
        console.log(RegExp("a").source);
        "#,
    );
    assert_eq!(
        out,
        vec!["true a gi 0 3", "true a s", "/(?:)/ (?:)", "a"]
    );
}

#[test]
fn prototype_accessors_have_spec_descriptors() {
    let out = run(
        r#"
        var names = ["source", "flags", "global", "ignoreCase", "multiline",
                     "dotAll", "unicode", "sticky", "hasIndices"];
        for (var i = 0; i < names.length; i++) {
          var d = Object.getOwnPropertyDescriptor(RegExp.prototype, names[i]);
          console.log(names[i], typeof d.get, d.enumerable, d.configurable);
        }
        var protoLi = Object.getOwnPropertyDescriptor(RegExp.prototype, "lastIndex");
        console.log("proto-lastIndex", protoLi.value, protoLi.writable,
                    protoLi.enumerable, protoLi.configurable);
        var re = /a/;
        var ownLi = Object.getOwnPropertyDescriptor(re, "lastIndex");
        console.log("own-lastIndex", ownLi.value, ownLi.writable,
                    ownLi.enumerable, ownLi.configurable);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "source function false true",
            "flags function false true",
            "global function false true",
            "ignoreCase function false true",
            "multiline function false true",
            "dotAll function false true",
            "unicode function false true",
            "sticky function false true",
            "hasIndices function false true",
            "proto-lastIndex 0 true false false",
            "own-lastIndex 0 true false false",
        ]
    );
}

#[test]
fn flags_getter_coerces_and_reads_properties_in_order() {
    let out = run(
        r#"
        var calls = "";
        var re = {
          get hasIndices() { calls += "d"; },
          get global() { calls += "g"; },
          get ignoreCase() { calls += "i"; },
          get multiline() { calls += "m"; },
          get dotAll() { calls += "s"; },
          get unicode() { calls += "u"; },
          get sticky() { calls += "y"; }
        };
        var get = Object.getOwnPropertyDescriptor(RegExp.prototype, "flags").get;
        console.log(JSON.stringify(get.call(re)), calls);
        var plain = {};
        plain.dotAll = "string";
        plain.global = 86;
        console.log(JSON.stringify(get.call(plain)));
        console.log(JSON.stringify(get.call(RegExp.prototype)));
        "#,
    );
    assert_eq!(out, vec!["\"\" dgimsuy", "\"gs\"", "\"\""]);
}

#[test]
fn boolean_flag_getters_return_undefined_on_prototype() {
    let out = run(
        r#"
        var re = /a/dgimsuy;
        console.log(re.global, re.ignoreCase, re.multiline, re.dotAll,
                    re.unicode, re.sticky, re.hasIndices);
        var get = Object.getOwnPropertyDescriptor(RegExp.prototype, "dotAll").get;
        console.log(get.call(/a/s), get.call(/a/), get.call(RegExp.prototype));
        "#,
    );
    assert_eq!(out, vec!["true true true true true true true", "true false undefined"]);
}

#[test]
fn exec_result_is_a_real_array_with_named_fields() {
    let out = run(
        r#"
        var m = /a(b)?/.exec("za");
        console.log(Array.isArray(m), m instanceof Array, m.length,
                    m[0], m[1], m.index, m.input, typeof m.groups);
        var n = /(?<x>a)/d.exec("a");
        console.log(Array.isArray(n), n.length, n[0], n.groups.x,
                    n.indices[0][0], n.indices[0][1], n.indices.groups.x[0]);
        "#,
    );
    // `(?<x>a)` has one capture group, so the match array has two elements.
    assert_eq!(
        out,
        vec!["true true 2 a undefined 1 za undefined", "true 2 a a 0 1 0"]
    );
}

#[test]
fn exec_last_index_read_once_and_only_written_for_global_or_sticky() {
    let out = run(
        r#"
        var gets = 0;
        var counter = { valueOf: function () { gets++; return 0; } };
        var r = /./;
        r.lastIndex = counter;
        var result = r.exec("abc");
        console.log(result[0], r.lastIndex === counter, gets);

        var gReads = 0;
        var rg = /./g;
        rg.lastIndex = { valueOf: function () { gReads++; return 0; } };
        var gres = rg.exec("abc");
        console.log(gres[0], rg.lastIndex, gReads);
        "#,
    );
    assert_eq!(out, vec!["a true 1", "a 1 1"]);
}

#[test]
fn exec_global_resets_last_index_on_failure() {
    let out = run(
        r#"
        var re = /a/g;
        console.log(re.exec("a")[0], re.lastIndex);
        // exec sets lastIndex to the match end; zero-length matches do not
        // advance here (AdvanceStringIndex belongs to matchAll / string loops).
        var empty = /(?:)/g;
        console.log(empty.exec("ab").index, empty.lastIndex);
        console.log(empty.exec("ab").index, empty.lastIndex);
        var fail = /z/g;
        fail.lastIndex = 3;
        console.log(fail.exec("abc"), fail.lastIndex);
        var plain = /a/;
        plain.lastIndex = 5;
        console.log(plain.exec("a").index, plain.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["a 1", "0 0", "0 0", "null 0", "0 5"]);
}

#[test]
fn exec_coerces_argument_to_string() {
    let out = run(
        r#"
        var m = /1|12/.exec(1.01);
        console.log(Array.isArray(m), m[0], m.index, m.input);
        var t = /a/.test(12345);
        console.log(t);
        var got = "";
        /x/.exec({ toString: function() { got += "s"; return "x"; } });
        console.log(got);
        try { /a/.exec(Symbol("s")); console.log("bad"); } catch (e) { console.log(e.name); }
        try { /a/.test(Symbol("s")); console.log("bad"); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["true 1 0 1.01", "false", "s", "TypeError", "TypeError"]);
}

#[test]
fn exec_and_test_reject_non_regexp_receiver() {
    let out = run(
        r#"
        var obj = {};
        obj.exec = RegExp.prototype.exec;
        obj.test = RegExp.prototype.test;
        try { obj.exec("a"); console.log("bad"); } catch (e) { console.log(e.name); }
        try { obj.test("a"); console.log("bad"); } catch (e) { console.log(e.name); }
        try { RegExp.prototype.exec.call(1, "a"); console.log("bad"); } catch (e) { console.log(e.name); }
        try { RegExp.prototype.test.call(undefined, "a"); console.log("bad"); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError", "TypeError"]);
}

#[test]
fn match_result_named_properties_are_own_enumerable_data() {
    let out = run(
        r#"
        var m = /a/.exec("ba");
        console.log(m.hasOwnProperty("index"), m.hasOwnProperty("input"), m.hasOwnProperty("groups"));
        var di = Object.getOwnPropertyDescriptor(m, "index");
        var dp = Object.getOwnPropertyDescriptor(m, "input");
        var dg = Object.getOwnPropertyDescriptor(m, "groups");
        console.log(di.writable, di.enumerable, di.configurable);
        console.log(dp.writable, dp.enumerable, dp.configurable);
        console.log(dg.writable, dg.enumerable, dg.configurable, dg.value);
        var keys = Object.keys(m);
        console.log(keys.indexOf("index") >= 0, keys.indexOf("input") >= 0, keys.indexOf("groups") >= 0);
        var md = /(?<x>a)/d.exec("a");
        var didx = Object.getOwnPropertyDescriptor(md, "indices");
        console.log(md.hasOwnProperty("indices"), didx.enumerable, didx.writable, didx.configurable);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "true true true",
            "true true true",
            "true true true",
            "true true true undefined",
            "true true true",
            "true true true true",
        ]
    );
}

#[test]
fn symbol_match_and_search_coerce_argument() {
    let out = run(
        r#"
        var m = /1/.exec;
        // direct Symbol.match coercion
        var r = /a/[Symbol.match](12345);
        console.log(r === null ? "null" : r[0]);
        try { /a/[Symbol.match](Symbol("x")); console.log("bad"); } catch (e) { console.log(e.name); }
        var s = /2/[Symbol.search]("a2b");
        console.log(s);
        try { /a/[Symbol.search](Symbol("x")); console.log("bad"); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["null", "TypeError", "1", "TypeError"]);
}

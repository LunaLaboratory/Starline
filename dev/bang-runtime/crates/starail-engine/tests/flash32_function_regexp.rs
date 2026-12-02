// flash32: shared function-metadata initializer and RegExp semantics regressions.
// Covers function-metadata, function-call-bind, function-this-binding,
// regexp-exec-test and regexp-match-semantics common causes.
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
    drop(vm);
    let result = lines.borrow().clone();
    result
}

#[test]
fn constructor_name_and_length_use_one_shared_initializer() {
    let out = run(
        r#"
        for (const n of ["Symbol", "DataView", "ArrayBuffer", "Uint8Array", "Error", "Object"]) {
          const c = globalThis[n];
          const dn = Object.getOwnPropertyDescriptor(c, "name");
          const dl = Object.getOwnPropertyDescriptor(c, "length");
          console.log(c.name === n, dn.value, dn.writable, dn.enumerable, dn.configurable,
                      dl.writable, dl.enumerable, dl.configurable);
        }
        "#,
    );
    assert_eq!(
        out,
        vec![
            "true Symbol false false true false false true",
            "true DataView false false true false false true",
            "true ArrayBuffer false false true false false true",
            "true Uint8Array false false true false false true",
            "true Error false false true false false true",
            "true Object false false true false false true",
        ]
    );
}

#[test]
fn constructor_lengths_follow_es2022_table() {
    let out = run(
        "console.log(Symbol.length, DataView.length, Uint8Array.length, Error.length, AggregateError.length); \
         console.log(Date.UTC.length, Date.parse.length, Array.of.length, Array.from.length);",
    );
    assert_eq!(out, vec!["0 1 3 1 2", "7 1 1 1"]);
}

#[test]
fn bound_function_name_and_length_use_shared_metadata() {
    let out = run(
        r#"
        function f(a, b, c) {}
        const b0 = f.bind(null);
        const b1 = f.bind(null, 1);
        const d = Object.getOwnPropertyDescriptor(b0, "name");
        const l = Object.getOwnPropertyDescriptor(b0, "length");
        console.log(b0.name, b0.length, b1.name, b1.length);
        console.log(d.writable, d.enumerable, d.configurable,
                    l.writable, l.enumerable, l.configurable);
        "#,
    );
    assert_eq!(
        out,
        vec!["bound f 3 bound f 2", "false false true false false true"]
    );
}

#[test]
fn sloppy_call_boxes_this_but_strict_preserves_it() {
    let out = run(
        r#"
        function sloppy() { return this; }
        function strict() { "use strict"; return this; }
        console.log(typeof sloppy.call(5), sloppy.call(5) instanceof Number,
                    sloppy.call("x") instanceof String, sloppy.call(true) instanceof Boolean);
        console.log(strict.call(5) === 5, strict.call(undefined) === undefined,
                    sloppy.call(undefined) === globalThis, sloppy.apply(null) === globalThis);
        "#,
    );
    assert_eq!(out, vec!["object true true true", "true true true true"]);
}

#[test]
fn regexp_exec_and_test_share_result_and_last_index_semantics() {
    let out = run(
        r#"
        var m = /a|ab/.exec("abc");
        console.log(Array.isArray(m), m.length, m[0], m.index, m.input);
        var g = /a/g;
        console.log(g.exec("aba")[0], g.lastIndex, g.exec("aba")[0], g.lastIndex, g.exec("aba"), g.lastIndex);
        var gets = 0;
        var r = /a/;
        r.lastIndex = { valueOf: function () { gets++; return 0; } };
        r.exec("a"); r.test("a");
        console.log(gets);
        "#,
    );
    assert_eq!(
        out,
        vec!["true 1 a 0 abc", "a 1 a 3 null 0", "2"]
    );
}

#[test]
fn array_named_properties_are_ordinary_own_data_properties() {
    // Legacy RegExp tests build an expected match array with .index/.input.
    let out = run(
        r#"
        var a = ["a"];
        a.index = 0;
        a.input = "abc";
        var d = Object.getOwnPropertyDescriptor(a, "index");
        console.log(a.index, a.input, d.writable, d.enumerable, d.configurable,
                    Object.keys(a).join(","));
        var m = /a/.exec("za");
        m.custom = 7;
        console.log(m.custom, m.index, m.input, Object.keys(m).join(","));
        "#,
    );
    assert_eq!(
        out,
        vec!["0 abc true true true 0,index,input", "7 1 za 0,custom,groups,index,input"]
    );
}

#[test]
fn regexp_call_short_circuit_and_matchall_require_global() {
    let out = run(
        r#"
        var re = /a/g;
        console.log(RegExp(re) === re);
        var copy = new RegExp(re);
        console.log(copy.source, copy.flags, copy.lastIndex, copy !== re);
        try { re[Symbol.matchAll]("aba"); console.log("global ok"); }
        catch (e) { console.log(e.name); }
        try { /a/[Symbol.matchAll]("aba"); console.log("bad"); }
        catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["true", "a g 0 true", "global ok", "TypeError"]);
}

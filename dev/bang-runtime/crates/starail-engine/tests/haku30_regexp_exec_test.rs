// haku30: remaining RegExp.prototype.exec/test conformance regressions.
// Covers the receiver brand check, lastIndex range/Set semantics and ordinary
// named-property operations on Array results (the legacy exec fixtures rely
// on the latter).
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
fn brand_check_precedes_argument_coercion_and_throws_type_error() {
    let out = run(
        r#"
        var coerces = 0;
        var arg = { toString: function () { coerces++; return "a"; } };
        function f() {}
        f.exec = RegExp.prototype.exec;
        f.test = RegExp.prototype.test;
        try { f.exec(arg); console.log("bad"); }
        catch (e) { console.log(e instanceof TypeError, e.name); }
        try { f.test(arg); console.log("bad"); }
        catch (e) { console.log(e instanceof TypeError, e.name); }
        try { RegExp.prototype.exec.call(1, arg); console.log("bad"); }
        catch (e) { console.log(e instanceof TypeError); }
        console.log(coerces);
        "#,
    );
    assert_eq!(out, vec!["true TypeError", "true TypeError", "true", "0"]);
}

#[test]
fn last_index_beyond_length_suppresses_match_and_resets() {
    let out = run(
        r#"
        var g = /$/g;
        g.lastIndex = 10;
        console.log(g.exec("abc"), g.lastIndex);
        var y = /$/y;
        y.lastIndex = 10;
        console.log(y.test("abc"), y.lastIndex);
        var past = /a/g;
        past.lastIndex = 3;
        console.log(past.exec("abc"), past.lastIndex);
        var atEnd = /$/g;
        atEnd.lastIndex = 3;
        console.log(atEnd.exec("abc").index, atEnd.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["null 0", "false 0", "null 0", "3 3"]);
}

#[test]
fn non_writable_last_index_set_failure_throws() {
    let out = run(
        r#"
        var r = /./y;
        Object.defineProperty(r, "lastIndex", { writable: false });
        try { r.exec("abc"); console.log("bad"); }
        catch (e) { console.log(e instanceof TypeError, e.name); }
        var s = /a/g;
        Object.defineProperty(s, "lastIndex", {
          get: function () { return 0; }, set: undefined, configurable: true
        });
        try { s.exec("a"); console.log("bad"); }
        catch (e) { console.log(e instanceof TypeError); }
        "#,
    );
    assert_eq!(out, vec!["true TypeError", "true"]);
}

#[test]
fn named_properties_on_arrays_support_define_property_and_delete() {
    let out = run(
        r#"
        var a = [];
        Object.defineProperty(a, "index", {
          value: 42, writable: true, enumerable: true, configurable: true
        });
        var da = Object.getOwnPropertyDescriptor(a, "index");
        console.log(a.index, da.value, da.writable, da.enumerable, da.configurable);
        console.log(Object.keys(a).join(","));
        console.log(delete a.index, a.index, ("index" in a));

        var m = /a(b)?/.exec("xab");
        var d = Object.getOwnPropertyDescriptor(m, "index");
        console.log(d.value, d.writable, d.enumerable, d.configurable);
        Object.defineProperty(m, "index", {
          value: 9, writable: false, enumerable: false, configurable: true
        });
        var d2 = Object.getOwnPropertyDescriptor(m, "index");
        console.log(m.index, d2.value, d2.writable, d2.enumerable, d2.configurable);
        console.log(Object.keys(m).join(","));
        console.log(delete m.index, m.index, ("index" in m));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "42 42 true true true",
            "index",
            "true undefined false",
            "1 true true true",
            "9 9 false false true",
            "0,1,groups,input",
            "true undefined false",
        ]
    );
}

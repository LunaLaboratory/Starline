// Focused regressions for ES2022 Promise/with common root causes.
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
    let mut vm = Vm::new(CaptureHost {
        lines: lines.clone(),
    });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn promise_static_methods_require_constructor_receiver() {
    let out = run(
        r#"
        function check(name, fn) {
          try { fn(); console.log(name + ":no"); }
          catch (e) { console.log(name + ":" + (e instanceof TypeError)); }
        }
        check("resolve", function(){ Promise.resolve.call({}, 1); });
        check("reject", function(){ Promise.reject.call({}, 1); });
        check("all", function(){ Promise.all.call({}, []); });
        check("race", function(){ Promise.race.call({}, []); });
        check("allSettled", function(){ Promise.allSettled.call({}, []); });
        check("any", function(){ Promise.any.call({}, []); });
        "#,
    );
    assert_eq!(
        out,
        vec![
            "resolve:true",
            "reject:true",
            "all:true",
            "race:true",
            "allSettled:true",
            "any:true",
        ]
    );
}

#[test]
fn promise_then_non_promise_receiver_throws_catchable_typeerror() {
    let out = run(
        r#"
        try { Promise.prototype.then.call({}, function(){}); console.log("no"); }
        catch (e) { console.log(e instanceof TypeError); }
        try { Promise.prototype.catch.call(undefined, function(){}); console.log("no"); }
        catch (e) { console.log(e instanceof TypeError); }
        try { Promise.prototype.finally.call(1, function(){}); console.log("no"); }
        catch (e) { console.log(e instanceof TypeError); }
        "#,
    );
    assert_eq!(out, vec!["true", "true", "true"]);
}

#[test]
fn with_unscopables_blocks_object_binding() {
    let out = run(
        r#"
        var x = "outer";
        var obj = { x: "inner" };
        obj[Symbol.unscopables] = { x: true };
        with (obj) { console.log(x); }
        "#,
    );
    assert_eq!(out, vec!["outer"]);
}

#[test]
fn with_undeclared_assignment_does_not_leak_into_with_env() {
    let out = run(
        r#"
        var obj = { a: 1 };
        with (obj) { p5 = "x5"; }
        console.log(p5);
        console.log(obj.p5 === undefined);
        "#,
    );
    assert_eq!(out, vec!["x5", "true"]);
}

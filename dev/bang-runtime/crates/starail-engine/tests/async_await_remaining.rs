// ES2022 async/await remaining semantics conformance (subagent kagetsu).
// Scope: thenable assimilation, rejection/exception propagation, nested await,
// async function constructor/call behavior, Promise subclass species/executor.
// Does not overlap generator-async-conformance (generator-derived async).
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host, Vm};

type Shared<T> = Rc<RefCell<T>>;

#[derive(Clone)]
struct LogHost {
    lines: Shared<Vec<String>>,
    errs: Shared<Vec<String>>,
}

impl LogHost {
    fn new() -> Self {
        Self {
            lines: Rc::new(RefCell::new(Vec::new())),
            errs: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

impl Host for LogHost {
    fn call(&mut self, module: &str, op: &str, args: &[Value]) -> Value {
        if module == "console" && op == "log" {
            self.lines.borrow_mut().push(
                args.iter()
                    .map(display_host_value)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        Value::Undefined
    }
    fn on_unhandled_rejection(&mut self, reason: &Value, _promise: &Value) {
        self.errs
            .borrow_mut()
            .push(format!("unhandled:{}", display_host_value(reason)));
    }
    fn on_rejection_handled(&mut self, reason: &Value, _promise: &Value) {
        self.errs
            .borrow_mut()
            .push(format!("handled:{}", display_host_value(reason)));
    }
}

fn run(src: &str) -> (Vec<String>, Vec<String>) {
    let host = LogHost::new();
    let lines = host.lines.clone();
    let errs = host.errs.clone();
    let mut vm = Vm::new(host);
    vm.run_source(src).expect("run_source failed");
    let result = (lines.borrow().clone(), errs.borrow().clone());
    result
}

fn out(src: &str) -> Vec<String> {
    run(src).0
}

// ---- thenable assimilation ----

#[test]
fn await_assimilates_object_thenable() {
    assert_eq!(
        out(r#"async function f(){ var x = await { then: function(res,rej){ res(42); } }; console.log("v", x); } f();"#),
        vec!["v 42"]
    );
}

#[test]
fn await_thenable_rejection_propagates() {
    let (lines, errs) = run(
        r#"async function f(){ try { await { then: function(res,rej){ rej("boom"); } }; } catch(e){ console.log("caught", e); } } f();"#,
    );
    assert_eq!(lines, vec!["caught boom"]);
    assert!(errs.is_empty(), "unexpected rejection events: {:?}", errs);
}

#[test]
fn await_thenable_getter_throw_is_caught() {
    let (lines, errs) = run(
        r#"async function f(){ var t = {}; Object.defineProperty(t, "then", { get: function(){ throw "getter"; } }); try { await t; } catch(e){ console.log("getter-caught", e); } } f();"#,
    );
    assert_eq!(lines, vec!["getter-caught getter"]);
    assert!(errs.is_empty(), "unexpected rejection events: {:?}", errs);
}

#[test]
fn await_thenable_resolve_is_idempotent() {
    assert_eq!(
        out(r#"async function f(){ var v = await { then: function(r,j){ r(1); r(2); j("no"); } }; console.log("double", v); } f();"#),
        vec!["double 1"]
    );
}

// ---- rejection / exception propagation ----

#[test]
fn executor_exception_rejects_promise() {
    let (lines, errs) = run(
        r#"var p = new Promise(function(res,rej){ throw "exec"; }); p.catch(function(e){ console.log("caught", e); });"#,
    );
    assert_eq!(lines, vec!["caught exec"]);
    assert!(errs.is_empty(), "unexpected rejection events: {:?}", errs);
}

#[test]
fn executor_exception_is_not_seen_by_outer_try() {
    assert_eq!(
        out(r#"try { new Promise(function(){ throw "inner"; }); console.log("after"); } catch(e){ console.log("outer"); }"#),
        vec!["after"]
    );
}

#[test]
fn executor_non_callable_throws_type_error() {
    assert_eq!(
        out(r#"try { new Promise(123); } catch(e){ console.log("threw", typeof e, e instanceof TypeError); }"#),
        vec!["threw object true"]
    );
}

#[test]
fn rejection_propagates_through_then_chain() {
    assert_eq!(
        out(r#"Promise.reject("x").then(null, function(e){ return e + "!"; }).then(function(v){ console.log("chain", v); }, function(e){ console.log("chain-err", e); });"#),
        vec!["chain x!"]
    );
}

#[test]
fn async_throw_after_await_rejects() {
    assert_eq!(
        out(r#"async function f(){ await 1; throw "late"; } f().catch(function(e){ console.log("late", e); });"#),
        vec!["late late"]
    );
}

#[test]
fn async_try_catch_recovers_from_awaited_rejection() {
    let (lines, errs) = run(
        r#"async function f(){ try { await Promise.reject("a"); } catch(e){ return "caught:"+e; } } f().then(function(v){ console.log("recovered", v); });"#,
    );
    assert_eq!(lines, vec!["recovered caught:a"]);
    assert!(errs.is_empty(), "unexpected rejection events: {:?}", errs);
}

// ---- await in nested expressions ----

#[test]
fn await_in_nested_promise_expression() {
    assert_eq!(
        out(r#"async function g(){ return 2; } async function f(){ var x = await (await g()) + (await 3); console.log("sum", x); } f();"#),
        vec!["sum 5"]
    );
}

#[test]
fn await_in_nested_call_arguments() {
    assert_eq!(
        out(r#"async function h(x){ return x + 1; } async function g(x){ return x * 2; } async function f(){ var v = await g(await h(2)); console.log("nested-calls", v); } f();"#),
        vec!["nested-calls 6"]
    );
}

#[test]
fn await_in_array_and_logical_expressions() {
    assert_eq!(
        out(r#"async function f(){ var a=[await 1, await 2]; console.log("arr", a[0], a[1]); } f();"#),
        vec!["arr 1 2"]
    );
    assert_eq!(
        out(r#"async function f(){ var x = (await 1) && (await 2) || (await 3); console.log("logical", x); } f();"#),
        vec!["logical 2"]
    );
}

// ---- async function constructor / call behavior ----

#[test]
fn async_call_returns_promise_with_return_value() {
    assert_eq!(
        out(r#"async function f(){ return 7; } f().then(function(v){ console.log("ret", v); });"#),
        vec!["ret 7"]
    );
}

#[test]
fn async_throw_rejects_returned_promise() {
    assert_eq!(
        out(r#"async function f(){ throw "oops"; } f().catch(function(e){ console.log("throw", e); });"#),
        vec!["throw oops"]
    );
}

#[test]
fn async_function_is_not_constructible() {
    assert_eq!(
        out(r#"try { var g = new (async function(){})(); console.log("new-ok", typeof g); } catch(e){ console.log("new-threw", e instanceof TypeError); }"#),
        vec!["new-threw true"]
    );
}

// ---- Promise subclass species / executor errors ----

#[test]
fn promise_resolve_uses_subclass_this() {
    let (lines, errs) = run(
        r#"class P extends Promise {} var p = P.resolve(5); console.log("species", p instanceof P); p.then(function(v){ console.log("val", v); });"#,
    );
    assert_eq!(lines, vec!["species true", "val 5"]);
    assert!(errs.is_empty(), "unexpected rejection events: {:?}", errs);
}

#[test]
fn then_uses_subclass_species() {
    let (lines, errs) = run(
        r#"class P extends Promise {} var p = P.resolve(1).then(function(v){return v;}); console.log("species-then", p instanceof P); p.then(function(v){ console.log("then-val", v); });"#,
    );
    assert_eq!(lines, vec!["species-then true", "then-val 1"]);
    assert!(errs.is_empty(), "unexpected rejection events: {:?}", errs);
}

#[test]
fn subclass_executor_exception_rejects() {
    let (lines, errs) = run(
        r#"class P extends Promise {} var p = new P(function(res, rej){ rej("sub"); }); console.log("sub-inst", p instanceof P); p.catch(function(e){ console.log("sub-catch", e); });"#,
    );
    assert_eq!(lines, vec!["sub-inst true", "sub-catch sub"]);
    assert!(errs.is_empty(), "unexpected rejection events: {:?}", errs);
}

#[test]
fn promise_resolve_returns_same_promise_for_same_constructor() {
    assert_eq!(
        out(r#"var p = Promise.resolve(1); console.log("same", Promise.resolve(p) === p);"#),
        vec!["same true"]
    );
}

// ES2022 Promise/async conformance regressions (subagent crash31-05).
// Targeted at Test262 failure families: capability, combinator, thenable, ordering.
// ES2024+ additions (withResolvers / try / allKeyed) are intentionally out of scope.
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host, Vm};

type Shared<T> = Rc<RefCell<T>>;

#[derive(Clone)]
struct LogHost {
    lines: Shared<Vec<String>>,
}

impl LogHost {
    fn new() -> Self {
        Self { lines: Rc::new(RefCell::new(Vec::new())) }
    }
}

impl Host for LogHost {
    fn call(&mut self, module: &str, op: &str, args: &[Value]) -> Value {
        if module == "console" && op == "log" {
            self.lines.borrow_mut().push(
                args.iter().map(display_host_value).collect::<Vec<_>>().join(" "),
            );
        }
        Value::Undefined
    }
}

fn out(src: &str) -> Vec<String> {
    let host = LogHost::new();
    let lines = host.lines.clone();
    let mut vm = Vm::new(host);
    vm.run_source(src).expect("run_source failed");
    let result = lines.borrow().clone();
    result
}

// ---- capability ----

#[test]
fn all_uses_this_capability_constructor() {
    let o = out(
        r#"
        var calls = 0, executor;
        class Sub extends Promise {
          constructor(a) { super(a); calls++; executor = a; }
        }
        var p = Promise.all.call(Sub, []);
        console.log(p instanceof Sub);
        console.log(calls);
        console.log(typeof executor);
        console.log(executor.length);
        "#,
    );
    assert_eq!(o, vec!["true", "1", "function", "2"]);
}

#[test]
fn race_uses_this_capability_constructor() {
    let o = out(
        r#"
        var calls = 0;
        class Sub extends Promise { constructor(a) { super(a); calls++; } }
        Promise.race.call(Sub, []);
        console.log(calls);
        "#,
    );
    assert_eq!(o, vec!["1"]);
}

// ---- combinator ----

#[test]
fn all_invokes_then_once_per_element() {
    let o = out(
        r#"
        var p1 = new Promise(function() {});
        var p2 = new Promise(function() {});
        var p3 = new Promise(function() {});
        var count = 0, argLen = -1, okLen = -1, errLen = -1;
        p1.then = p2.then = p3.then = function(a, b) {
          count++; argLen = arguments.length; okLen = a.length; errLen = b.length;
        };
        Promise.all([p1, p2, p3]);
        console.log(count);
        console.log(argLen);
        console.log(okLen);
        console.log(errLen);
        "#,
    );
    assert_eq!(o, vec!["3", "2", "1", "1"]);
}

#[test]
fn all_settles_fulfilled_values_in_order() {
    let o = out(
        r#"
        Promise.all([Promise.resolve(1), 2, Promise.resolve(3)])
          .then(function(a) { console.log(a.join(',')); });
        "#,
    );
    assert_eq!(o, vec!["1,2,3"]);
}

#[test]
fn all_rejects_on_first_rejection() {
    let o = out(
        r#"
        Promise.all([Promise.resolve(1), Promise.reject('x'), Promise.resolve(3)])
          .catch(function(e) { console.log(e); });
        "#,
    );
    assert_eq!(o, vec!["x"]);
}

#[test]
fn all_settled_reports_status_and_value() {
    let o = out(
        r#"
        Promise.allSettled([Promise.resolve(1), Promise.reject('bad')])
          .then(function(a) { console.log(a[0].status, a[0].value, a[1].status, a[1].reason); });
        "#,
    );
    assert_eq!(o, vec!["fulfilled 1 rejected bad"]);
}

#[test]
fn race_settles_with_first_fulfilled() {
    let o = out(
        r#"
        Promise.race([new Promise(function() {}), Promise.resolve(7)])
          .then(function(v) { console.log(v); });
        "#,
    );
    assert_eq!(o, vec!["7"]);
}

#[test]
fn any_rejects_with_aggregate_when_all_reject() {
    let o = out(
        r#"
        Promise.any([Promise.reject('a'), Promise.reject('b')])
          .catch(function(e) { console.log(e instanceof Error); });
        "#,
    );
    assert_eq!(o, vec!["true"]);
}

// ---- thenable ----

#[test]
fn thenable_then_accessor_is_read_once() {
    let o = out(
        r#"
        var count = 0;
        var thenable = {
          get then() { count++; return function(resolve) { resolve('ok'); }; }
        };
        Promise.resolve(thenable).then(function(v) { console.log(v); });
        console.log(count);
        "#,
    );
    assert_eq!(o, vec!["1", "ok"]);
}

#[test]
fn promise_resolve_honours_overridden_then() {
    let o = out(
        r#"
        var target = {};
        var thenable = new Promise(function(resolve) { resolve(); });
        thenable.then = function(resolve) { resolve(target); };
        Promise.resolve(thenable).then(function(v) { console.log(v === target); });
        "#,
    );
    assert_eq!(o, vec!["true"]);
}

// ---- async ordering ----

#[test]
fn await_resume_uses_single_fifo_microtask_queue() {
    let o = out(
        r#"
        var log = [];
        Promise.resolve().then(function() { log.push(1); });
        async function a() { await 0; log.push(2); }
        a();
        Promise.resolve().then(function() { log.push(3); });
        Promise.resolve().then(function() { console.log(log.join(',')); });
        "#,
    );
    assert_eq!(o, vec!["1,2,3"]);
}

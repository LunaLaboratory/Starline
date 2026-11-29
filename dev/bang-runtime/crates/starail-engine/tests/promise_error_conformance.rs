// Promise / async / Error conformance: rejection hooks, AggregateError
// descriptors, finally thenables, thenable cycles, async iterators and GC
// rooting of promise state.
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host, Vm};

type Shared<T> = Rc<RefCell<T>>;

#[derive(Clone)]
struct HookHost {
    lines: Shared<Vec<String>>,
    events: Shared<Vec<String>>,
}

impl HookHost {
    fn new() -> Self {
        Self {
            lines: Rc::new(RefCell::new(Vec::new())),
            events: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

impl Host for HookHost {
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
        self.events
            .borrow_mut()
            .push(format!("unhandled:{}", display_host_value(reason)));
    }

    fn on_rejection_handled(&mut self, reason: &Value, _promise: &Value) {
        self.events
            .borrow_mut()
            .push(format!("handled:{}", display_host_value(reason)));
    }
}

fn setup() -> (Vm<HookHost>, Shared<Vec<String>>, Shared<Vec<String>>) {
    let host = HookHost::new();
    let lines = host.lines.clone();
    let events = host.events.clone();
    (Vm::new(host), lines, events)
}

fn run(src: &str) -> Vec<String> {
    let (mut vm, lines, _) = setup();
    vm.run_source(src).unwrap();
    let out = lines.borrow().clone();
    out
}

// ---- AggregateError descriptors ----

#[test]
fn promise_any_errors_is_non_enumerable_data_property() {
    let lines = run(
        r#"Promise.any([Promise.reject(1), Promise.reject(2)]).catch(function (e) {
              var d = Object.getOwnPropertyDescriptor(e, "errors");
              console.log(d.writable, d.enumerable, d.configurable,
                          Object.keys(e).length, e.errors[0], e.errors[1]);
            });"#,
    );
    assert_eq!(lines, vec!["true false true 0 1 2"]);
}

// ---- thenable cycles / throwing then getters ----

#[test]
fn thenable_cycle_rejects_with_typeerror_instead_of_hanging() {
    let lines = run(
        r#"var t = {};
           t.then = function (resolve) { resolve(t); };
           Promise.resolve(t).catch(function (e) {
             console.log(e.name, String(e));
           });"#,
    );
    assert_eq!(lines, vec!["TypeError TypeError: Promise chaining cycle (thenable)"]);
}

#[test]
fn finally_propagates_original_after_adopting_thenable() {
    let mut lines = run(
        r#"Promise.resolve("orig").finally(function () {
             return { then: function (resolve) { resolve("ignored"); } };
           }).then(function (v) { console.log("ok", v); });
           Promise.reject("origErr").finally(function () {
             return { then: function (resolve, reject) { reject("cbErr"); } };
           }).catch(function (v) { console.log("err", v); });"#,
    );
    lines.sort();
    assert_eq!(lines, vec!["err cbErr", "ok orig"]);
}

#[test]
fn finally_rejects_when_callback_result_then_getter_throws() {
    let lines = run(
        r#"var t = {};
           Object.defineProperty(t, "then", {
             get: function () { throw "finally getter"; }
           });
           Promise.resolve("orig").finally(function () { return t; })
             .catch(function (e) { console.log("rejected", e); });"#,
    );
    assert_eq!(lines, vec!["rejected finally getter"]);
}

// ---- async iterator protocol ----

#[test]
fn for_await_uses_symbol_async_iterator_and_awaits_results() {
    let lines = run(
        r#"async function main() {
             var ai = {};
             ai[Symbol.asyncIterator] = function () {
               var n = 0;
               return {
                 next: function () {
                   n += 1;
                   return Promise.resolve(
                     n <= 3 ? { value: n, done: false }
                            : { value: undefined, done: true });
                 }
               };
             };
             for await (var x of ai) { console.log("x", x); }
             console.log("after");
           }
           main();"#,
    );
    assert_eq!(lines, vec!["x 1", "x 2", "x 3", "after"]);
}

#[test]
fn for_await_closes_async_iterator_on_break() {
    let lines = run(
        r#"async function main() {
             var ai = {};
             ai[Symbol.asyncIterator] = function () {
               var n = 0;
               return {
                 next: function () {
                   n += 1;
                   return Promise.resolve({ value: n, done: false });
                 },
                 return: function () {
                   console.log("closed");
                   return Promise.resolve({ done: true });
                 }
               };
             };
             for await (var x of ai) {
               console.log("x", x);
               if (x === 2) break;
             }
             console.log("after");
           }
           main();"#,
    );
    assert_eq!(lines, vec!["x 1", "x 2", "closed", "after"]);
}

#[test]
fn for_await_awaits_values_from_sync_iterable() {
    let lines = run(
        r#"async function main() {
             for await (var v of [Promise.resolve(5), 7]) { console.log(v); }
           }
           main();"#,
    );
    assert_eq!(lines, vec!["5", "7"]);
}

// ---- host-level rejection hooks ----

#[test]
fn host_rejection_hooks_fire_for_unhandled_and_late_handled() {
    let (mut vm, lines, events) = setup();
    vm.run_source("globalThis.p = Promise.reject(42);").unwrap();
    assert_eq!(*events.borrow(), vec!["unhandled:42".to_string()]);
    let _ = vm.take_unhandled_rejections();

    vm.run_source("globalThis.p.catch((e) => console.log(e));")
        .unwrap();
    assert!(vm.take_unhandled_rejections().is_empty());
    assert_eq!(
        *events.borrow(),
        vec!["unhandled:42".to_string(), "handled:42".to_string()]
    );
    assert_eq!(*lines.borrow(), vec!["42".to_string()]);
}

// ---- GC rooting of promise state ----

#[test]
fn gc_between_settlement_and_handler_keeps_value_alive() {
    let (mut vm, lines, _) = setup();
    vm.run_source("globalThis.p = Promise.resolve('payload');")
        .unwrap();
    vm.gc();
    vm.run_source("globalThis.p.then(function (v) { console.log(v); });")
        .unwrap();
    assert_eq!(*lines.borrow(), vec!["payload".to_string()]);
}

#[test]
fn gc_keeps_pending_promise_reaction_handlers_alive() {
    let (mut vm, lines, _) = setup();
    vm.run_source(
        r#"globalThis.r = null;
           globalThis.p = new Promise(function (resolve) { globalThis.r = resolve; });
           globalThis.p.then(function (v) { console.log("got", v); });
           globalThis.payload = 'kept';"#,
    )
    .unwrap();
    vm.gc();
    vm.run_source("globalThis.r(globalThis.payload);").unwrap();
    assert_eq!(*lines.borrow(), vec!["got kept".to_string()]);
}

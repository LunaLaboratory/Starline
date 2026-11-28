// Promise + async/await の動作確認。
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{Host, Vm};

type Log = Rc<RefCell<Vec<String>>>;

#[derive(Clone)]
struct LogHost(Log);

impl Host for LogHost {
    fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value {
        if module == "console" && operation == "log" {
            let line = args
                .iter()
                .map(|v| match v {
                    Value::Number(n) => starail_engine::gc::number_to_js_string(*n),
                    Value::Bool(b) => b.to_string(),
                    Value::StrHost(s) => s.clone(),
                    Value::Null => "null".into(),
                    Value::Undefined => "undefined".into(),
                    _ => "?".into(),
                })
                .collect::<Vec<_>>()
                .join(" ");
            self.0.borrow_mut().push(line);
        }
        Value::Undefined
    }
}

fn run(src: &str) -> Result<Vec<String>, String> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(LogHost(log.clone()));
    vm.run_source(src)?;
    let out = log.borrow().clone();
    Ok(out)
}

#[test]
fn promise_constructor_then_is_microtask() {
    let out = run(
        r#"
        new Promise((resolve) => { console.log(1); resolve(42); })
          .then((v) => { console.log(v); });
        console.log(3);
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["1", "3", "42"]);
}

#[test]
fn promise_resolve_then_chain() {
    let out = run(
        r#"
        Promise.resolve(1).then((v) => v + 1).then((v) => console.log(v));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["2"]);
}

#[test]
fn promise_reject_and_catch() {
    let out = run(
        r#"
        new Promise((_, reject) => reject(7)).catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["7"]);
}

#[test]
fn async_await_basic() {
    let out = run(
        r#"
        async function f() {
          let v = await Promise.resolve(10);
          return v + 1;
        }
        f().then((x) => console.log(x));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["11"]);
}

#[test]
fn async_await_yields_to_microtask() {
    let out = run(
        r#"
        async function f() {
          console.log(1);
          await null;
          console.log(3);
        }
        f();
        console.log(2);
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["1", "2", "3"]);
}

#[test]
fn async_throw_rejects_promise() {
    let out = run(
        r#"
        async function f() { throw 99; }
        f().catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["99"]);
}

#[test]
fn await_pending_promise() {
    let out = run(
        r#"
        let resume;
        let p = new Promise((resolve) => { resume = resolve; });
        async function f() { let v = await p; console.log(v); }
        f();
        console.log(8);
        resume(9);
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["8", "9"]);
}

#[test]
fn promise_all() {
    let out = run(
        r#"
        Promise.all([Promise.resolve(1), Promise.resolve(2)])
          .then((a) => console.log(a[0] + a[1]));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["3"]);
}

#[test]
fn await_rejection_is_catchable_inside_async() {
    let out = run(
        r#"
        async function f() {
          try {
            await Promise.reject(5);
          } catch (e) {
            console.log(e);
          }
          return 1;
        }
        f().then((v) => console.log(v));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["5", "1"]);
}

#[test]
fn async_functions_can_await_each_other() {
    let out = run(
        r#"
        async function g() { return 3; }
        async function f() { let v = await g(); return v + 1; }
        f().then((v) => console.log(v));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["4"]);
}

#[test]
fn async_arrow_function() {
    let out = run(
        r#"
        let f = async (x) => { let v = await Promise.resolve(x); return v * 2; };
        f(4).then((v) => console.log(v));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["8"]);
}

#[test]
fn promise_race() {
    let out = run(
        r#"
        Promise.race([Promise.resolve(11), new Promise(() => {})])
          .then((v) => console.log(v));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["11"]);
}

// ---- conformance gaps ----

#[test]
fn finally_callback_is_a_microtask() {
    let out = run(
        r#"
        Promise.resolve(1)
          .finally(() => { console.log("f"); })
          .then((v) => console.log(v));
        console.log("sync");
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["sync", "f", "1"]);
}

#[test]
fn finally_waits_for_thenable_returned_by_callback() {
    let out = run(
        r#"
        Promise.resolve(1)
          .finally(() => Promise.resolve().then(() => { console.log("cb"); }))
          .then((v) => console.log(v));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["cb", "1"]);
}

#[test]
fn finally_preserves_rejection() {
    let out = run(
        r#"
        Promise.reject(9)
          .finally(() => { console.log("f"); })
          .catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["f", "9"]);
}

#[test]
fn finally_preserves_rejection_after_thenable() {
    let out = run(
        r#"
        Promise.reject(7)
          .finally(() => Promise.resolve().then(() => { console.log("cb"); }))
          .catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["cb", "7"]);
}

#[test]
fn finally_callback_throw_replaces_reason() {
    let out = run(
        r#"
        Promise.resolve(1)
          .finally(() => { throw 2; })
          .catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["2"]);
}

#[test]
fn finally_thenable_rejection_replaces_reason() {
    let out = run(
        r#"
        Promise.resolve(1)
          .finally(() => Promise.reject(3))
          .catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["3"]);
}

#[test]
fn thenable_adoption_is_deferred_to_microtask() {
    let out = run(
        r#"
        let t = { then(resolve) { console.log("then"); resolve(5); } };
        Promise.resolve(t).then((v) => console.log(v));
        console.log("sync");
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["sync", "then", "5"]);
}

#[test]
fn thenable_double_resolve_is_ignored() {
    let out = run(
        r#"
        let t = { then(resolve) { resolve(1); resolve(2); } };
        Promise.resolve(t).then((v) => console.log(v));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["1"]);
}

#[test]
fn promise_self_resolution_rejects_with_cycle_error() {
    let out = run(
        r#"
        let resolve;
        let p = new Promise((r) => { resolve = r; });
        resolve(p);
        p.catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["TypeError: Promise chaining cycle"]);
}

#[test]
fn rejection_and_fulfillment_microtasks_are_fifo() {
    let out = run(
        r#"
        Promise.reject(1)
          .catch((e) => { console.log("a"); throw 2; })
          .catch((e) => console.log("b"));
        Promise.resolve().then(() => console.log("c"));
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["a", "c", "b"]);
}

#[test]
fn for_await_of_awaits_each_item() {
    let out = run(
        r#"
        async function f() {
          for await (const v of [Promise.resolve(1), Promise.resolve(2)]) {
            console.log(v);
          }
          console.log("done");
        }
        f();
        console.log("sync");
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["sync", "1", "2", "done"]);
}

#[test]
fn for_await_of_awaits_plain_values() {
    let out = run(
        r#"
        async function f() {
          for await (const v of [1, 2]) { console.log(v); }
          console.log("end");
        }
        f();
        console.log("sync");
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["sync", "1", "2", "end"]);
}

#[test]
fn for_await_of_rejection_is_catchable() {
    let out = run(
        r#"
        async function f() {
          try {
            for await (const v of [Promise.reject(3)]) { console.log(v); }
          } catch (e) {
            console.log("caught", e);
          }
        }
        f();
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["caught 3"]);
}

#[test]
fn for_await_of_over_generator() {
    let out = run(
        r#"
        function* g() { yield Promise.resolve(1); yield Promise.resolve(2); }
        async function f() {
          for await (const v of g()) { console.log(v); }
        }
        f();
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["1", "2"]);
}

#[test]
fn top_level_await() {
    let out = run(
        r#"
        console.log("a");
        let v = await Promise.resolve(7);
        console.log(v);
        console.log("b");
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["a", "7", "b"]);
}

#[test]
fn top_level_await_of_async_function() {
    let out = run(
        r#"
        async function g() { return 5; }
        console.log("a");
        let v = await g();
        console.log(v);
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["a", "5"]);
}

#[test]
fn top_level_await_catches_rejection() {
    let out = run(
        r#"
        try {
          await Promise.reject(8);
        } catch (e) {
          console.log(e);
        }
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["8"]);
}

#[test]
fn top_level_for_await_of() {
    let out = run(
        r#"
        console.log("s");
        for await (const v of [Promise.resolve(1), Promise.resolve(2)]) {
          console.log(v);
        }
        console.log("e");
        "#,
    )
    .unwrap();
    assert_eq!(out, vec!["s", "1", "2", "e"]);
}

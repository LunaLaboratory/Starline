// Promise unhandled-rejection tracking / AggregateError / combinator edge cases.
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

fn setup() -> (Vm<LogHost>, Log) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let vm = Vm::new(LogHost(log.clone()));
    (vm, log)
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

// ---- unhandled rejection tracking ----

#[test]
fn unhandled_rejection_is_reported_at_checkpoint() {
    let (mut vm, _) = setup();
    vm.run_source("Promise.reject(42);").unwrap();

    let reasons = vm.take_unhandled_rejections();
    assert_eq!(reasons.len(), 1, "exactly one unhandled rejection");
    assert_eq!(number(&reasons[0]), Some(42.0));
    // 報告は一度だけ。
    assert!(vm.take_unhandled_rejections().is_empty());
}

#[test]
fn caught_rejection_is_not_reported() {
    let (mut vm, log) = setup();
    vm.run_source("Promise.reject(42).catch((e) => console.log(e));")
        .unwrap();

    assert!(vm.take_unhandled_rejections().is_empty());
    assert_eq!(*log.borrow(), vec!["42"]);
}

#[test]
fn rejection_forwarded_by_then_is_reported_once_on_derived_promise() {
    let (mut vm, _) = setup();
    vm.run_source("Promise.reject(1).then((v) => v + 1);")
        .unwrap();

    let reasons = vm.take_unhandled_rejections();
    assert_eq!(reasons.len(), 1, "derived promise is the unhandled one");
    assert_eq!(number(&reasons[0]), Some(1.0));
}

#[test]
fn async_throw_is_tracked_as_unhandled_rejection() {
    let (mut vm, _) = setup();
    vm.run_source("async function f() { throw 5; } f();").unwrap();

    let reasons = vm.take_unhandled_rejections();
    assert_eq!(reasons.len(), 1);
    assert_eq!(number(&reasons[0]), Some(5.0));
}

#[test]
fn late_handler_is_tracked_as_rejection_handled() {
    let (mut vm, log) = setup();
    vm.run_source("globalThis.p = Promise.reject(7);").unwrap();
    let reasons = vm.take_unhandled_rejections();
    assert_eq!(reasons.len(), 1);
    assert_eq!(number(&reasons[0]), Some(7.0));

    // 次の turn でハンドラを取り付けると rejectionHandled が発生する。
    vm.run_source("globalThis.p.catch((e) => console.log(e));")
        .unwrap();
    let handled = vm.take_handled_rejections();
    assert_eq!(handled.len(), 1);
    assert_eq!(number(&handled[0]), Some(7.0));
    assert_eq!(*log.borrow(), vec!["7"]);
}

#[test]
fn process_on_unhandled_rejection_listener_is_called() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        process.on("unhandledRejection", (reason, promise) => {
          console.log("unhandled", reason);
        });
        Promise.reject(8);
        "#,
    )
    .unwrap();

    assert_eq!(*log.borrow(), vec!["unhandled 8"]);
    assert_eq!(vm.take_unhandled_rejections().len(), 1);
}

#[test]
fn process_on_rejection_handled_listener_is_called() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        process.on("rejectionHandled", (reason) => {
          console.log("handled", reason);
        });
        globalThis.q = Promise.reject(11);
        "#,
    )
    .unwrap();
    assert_eq!(*log.borrow(), Vec::<String>::new());

    vm.run_source("globalThis.q.catch((e) => console.log(e));")
        .unwrap();
    assert_eq!(*log.borrow(), vec!["handled 11", "11"]);
}

// ---- AggregateError ----

#[test]
fn promise_any_all_rejected_uses_real_aggregate_error() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        Promise.any([
          Promise.reject(1),
          Promise.reject(2),
          Promise.reject(3),
        ]).catch((e) => {
          console.log(e.name);
          console.log(e.message);
          console.log(String(e));
          console.log(e.errors.length);
          console.log(e.errors[0], e.errors[1], e.errors[2]);
          console.log(e instanceof AggregateError);
        });
        "#,
    )
    .unwrap();

    assert_eq!(
        *log.borrow(),
        vec![
            "AggregateError",
            "All promises were rejected",
            "AggregateError: All promises were rejected",
            "3",
            "1 2 3",
            "true",
        ]
    );
    // 入力 promise は combinator が処理するため未処理にならない。
    assert!(vm.take_unhandled_rejections().is_empty());
}

#[test]
fn promise_any_empty_uses_aggregate_error_with_empty_errors() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        Promise.any([]).catch((e) => {
          console.log(String(e), e.errors.length);
        });
        "#,
    )
    .unwrap();

    assert_eq!(
        *log.borrow(),
        vec!["AggregateError: All promises were rejected 0"]
    );
}

#[test]
fn promise_any_first_fulfillment_wins() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        Promise.any([
          Promise.reject(1),
          Promise.resolve(2),
          Promise.reject(3),
        ]).then((v) => console.log(v));
        "#,
    )
    .unwrap();

    assert_eq!(*log.borrow(), vec!["2"]);
}

// ---- combinator edge cases ----

#[test]
fn promise_all_empty_fulfills_with_empty_array() {
    let (mut vm, log) = setup();
    vm.run_source("Promise.all([]).then((a) => console.log(a.length));")
        .unwrap();
    assert_eq!(*log.borrow(), vec!["0"]);
}

#[test]
fn promise_race_empty_stays_pending() {
    let (mut vm, log) = setup();
    vm.run_source("Promise.race([]).then((v) => console.log(v));")
        .unwrap();
    assert_eq!(*log.borrow(), Vec::<String>::new());
    assert!(vm.take_unhandled_rejections().is_empty());
}

#[test]
fn promise_all_rejects_with_first_reason() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        Promise.all([Promise.resolve(1), Promise.reject(9), Promise.resolve(3)])
          .catch((e) => console.log(e));
        "#,
    )
    .unwrap();
    assert_eq!(*log.borrow(), vec!["9"]);
}

#[test]
fn promise_all_settled_always_fulfills_with_status_objects() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        Promise.allSettled([Promise.resolve(1), Promise.reject(2)])
          .then((a) => console.log(a[0].status, a[0].value, a[1].status, a[1].reason));
        "#,
    )
    .unwrap();
    assert_eq!(*log.borrow(), vec!["fulfilled 1 rejected 2"]);
}

#[test]
fn promise_all_with_plain_values_wraps_them() {
    let (mut vm, log) = setup();
    vm.run_source(
        r#"
        Promise.all([1, "x", true])
          .then((a) => console.log(a[0], a[1], a[2]));
        "#,
    )
    .unwrap();
    assert_eq!(*log.borrow(), vec!["1 x true"]);
}

#[test]
fn promise_combinators_reject_on_non_iterable_input() {
    for src in [
        "Promise.all(42).catch((e) => console.log(e.name, String(e)));",
        "Promise.any(null).catch((e) => console.log(e.name, String(e)));",
        "Promise.race().catch((e) => console.log(e.name, String(e)));",
    ] {
        let (mut vm, log) = setup();
        vm.run_source(src).unwrap();
        assert_eq!(
            *log.borrow(),
            vec!["TypeError TypeError: Promise combinators require an iterable"],
            "src: {src}"
        );
        assert!(vm.take_unhandled_rejections().is_empty());
    }
}

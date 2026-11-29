// Async generator: auto-await of yielded Promise values and `yield*` delegation
// over async iterables, while preserving the `.next()` / `.return()` / `.throw()`
// Promise protocol.
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host, Vm};

#[derive(Clone)]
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
        .unwrap_or_else(|e| panic!("execution error: {e}\n--- source ---\n{src}"));
    lines.borrow().clone()
}

// ---------------------------------------------------------------------------
// auto-await of yielded Promise values
// ---------------------------------------------------------------------------

#[test]
fn async_generator_auto_awaits_yielded_promise() {
    let lines = run(
        r#"
        async function* ag() {
          yield Promise.resolve(1);
          yield Promise.resolve(2);
        }
        var it = ag();
        async function main() {
          var r1 = await it.next();
          console.log(r1.value, r1.done);
          var r2 = await it.next();
          console.log(r2.value, r2.done);
          var r3 = await it.next();
          console.log(r3.value, r3.done);
        }
        main();
        "#,
    );
    assert_eq!(lines, vec!["1 false", "2 false", "undefined true"]);
}

#[test]
fn async_generator_nowrap_yield_still_returns_promise_protocol() {
    // A plain (non-Promise) yield must go through the same protocol and produce
    // the same result objects as before auto-await was introduced.
    let lines = run(
        r#"
        async function* ag() {
          var got = yield 'x';
          console.log('got', got);
        }
        var it = ag();
        console.log(typeof it.next, typeof it.return, typeof it.throw);
        async function main() {
          var r1 = await it.next();
          console.log(r1.value, r1.done);
          var r2 = await it.next('A');
          console.log(r2.value, r2.done);
        }
        main();
        "#,
    );
    assert_eq!(
        lines,
        vec!["function function function", "x false", "got A", "undefined true"]
    );
}

// ---------------------------------------------------------------------------
// yield* over async iterables
// ---------------------------------------------------------------------------

#[test]
fn yield_star_over_async_iterable_awaits_results_and_forwards_sent_values() {
    let lines = run(
        r#"
        var log = [];
        var asyncIterable = {};
        asyncIterable[Symbol.asyncIterator] = function () {
          var i = 0;
          return {
            next: function (v) {
              log.push('next' + (v === undefined ? '' : v));
              var done = i >= 3;
              return Promise.resolve(done ? { value: 'done', done: true }
                                          : { value: i++, done: false });
            },
          };
        };
        async function* outer() {
          var r = yield* asyncIterable;
          console.log('result', r);
          return 'outer';
        }
        var it = outer();
        async function main() {
          console.log((await it.next()).value);
          console.log((await it.next('A')).value);
          console.log((await it.next('B')).value);
          var r4 = await it.next();
          console.log(r4.value, r4.done);
          var r5 = await it.next();
          console.log(r5.value, r5.done);
          console.log(log.join(','));
        }
        main();
        "#,
    );
    assert_eq!(
        lines,
        vec![
            "0",
            "1",
            "2",
            "outer true",
            "undefined true",
            "next,nextA,nextB,next",
        ]
    );
}

#[test]
fn yield_star_over_async_generator_delegates() {
    let lines = run(
        r#"
        async function* inner() {
          var a = yield 1;
          console.log('inner', a);
          yield 2;
          return 'ir';
        }
        async function* outer() {
          var r = yield* inner();
          console.log('outer', r);
        }
        var it = outer();
        async function main() {
          console.log((await it.next()).value);
          console.log((await it.next('X')).value);
          console.log((await it.next()).value);
          var r = await it.next();
          console.log(r.value, r.done);
        }
        main();
        "#,
    );
    assert_eq!(lines, vec!["1", "inner X", "2", "outer ir", "undefined true"]);
}

// ---------------------------------------------------------------------------
// return / throw Promise protocol preserved
// ---------------------------------------------------------------------------

#[test]
fn async_generator_throw_and_return_still_resolve_promises() {
    let lines = run(
        r#"
        async function* ag() {
          try { yield 'x'; }
          catch (e) { console.log('caught', e); yield 'y'; }
          finally { console.log('finally'); }
        }
        var it = ag();
        async function main() {
          console.log((await it.next()).value);
          console.log((await it.throw('BOOM')).value);
          var r = await it.return('R');
          console.log(r.value, r.done);
        }
        main();
        "#,
    );
    assert_eq!(
        lines,
        vec!["x", "caught BOOM", "y", "finally", "R true"]
    );
}

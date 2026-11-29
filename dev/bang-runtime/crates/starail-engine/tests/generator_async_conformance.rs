// Generator / async generator conformance: yield* delegation, iterator protocol,
// return/throw forwarding, finally/cleanup and async iterator consumption.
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
    let out = lines.borrow().clone();
    out
}

// ---------------------------------------------------------------------------
// yield* delegation
// ---------------------------------------------------------------------------

#[test]
fn yield_star_forwards_sent_values_to_inner_generator() {
    let lines = run(
        r#"
        function* inner() {
          var a = yield 'a';
          console.log('inner', a);
          var b = yield 'b';
          console.log('inner', b);
          return 'ir';
        }
        function* outer() {
          var r = yield* inner();
          console.log('outer', r);
          return 'or';
        }
        var it = outer();
        console.log(it.next().value);
        console.log(it.next('A').value);
        console.log(it.next('B').value);
        console.log(it.next().value, it.next().done);
        "#,
    );
    assert_eq!(
        lines,
        vec!["a", "inner A", "b", "inner B", "outer ir", "or", "undefined true"]
    );
}

#[test]
fn yield_star_throw_delegates_to_inner_generator_catch() {
    let lines = run(
        r#"
        function* inner() {
          try { yield 't1'; } catch (e) { console.log('caught', e); yield 't2'; }
          return 'ir';
        }
        function* outer() { var r = yield* inner(); console.log('result', r); }
        var it = outer();
        console.log(it.next().value);
        console.log(it.throw('BOOM').value);
        console.log(it.next().value);
        console.log(it.next().value, it.next().done);
        "#,
    );
    assert_eq!(
        lines,
        vec!["t1", "caught BOOM", "t2", "result ir", "undefined", "undefined true"]
    );
}

#[test]
fn yield_star_over_custom_iterable_forwards_protocol() {
    let lines = run(
        r#"
        var log = [];
        var iterable = {};
        iterable[Symbol.iterator] = function () {
          var i = 0;
          return {
            next: function (v) {
              log.push('next' + (v === undefined ? '' : v));
              return i < 3 ? { value: i++, done: false } : { value: 'done', done: true };
            },
            return: function (v) { log.push('return' + v); return { value: v, done: true }; },
            throw: function (e) { log.push('throw' + e); return { value: 'caught-' + e, done: false }; },
          };
        };
        function* delegate() { var r = yield* iterable; console.log('result', r); }
        var it = delegate();
        console.log(it.next().value);
        console.log(it.next('X').value);
        console.log(it.throw('E').value);
        console.log(it.return('R').value, it.return('R').done);
        console.log(log.join(','));
        "#,
    );
    assert_eq!(
        lines,
        vec![
            "0",
            "1",
            "caught-E",
            "R true",
            "next,nextX,throwE,returnR",
        ]
    );
}

#[test]
fn generator_return_closes_delegated_iterator_and_runs_finally() {
    let lines = run(
        r#"
        var log = [];
        var iterable = {};
        iterable[Symbol.iterator] = function () {
          return {
            next: function () { return { value: 1, done: false }; },
            return: function () { log.push('inner-return'); return { done: true }; },
          };
        };
        function* gen() {
          try { yield* iterable; } finally { log.push('outer-finally'); }
        }
        var it = gen();
        console.log(it.next().value);
        console.log(it.return('R').value, it.return('R').done);
        console.log(log.join(','));
        "#,
    );
    assert_eq!(lines, vec!["1", "R true", "inner-return,outer-finally"]);
}

// ---------------------------------------------------------------------------
// Generator iterator protocol
// ---------------------------------------------------------------------------

#[test]
fn generator_object_implements_iterator_protocol() {
    let lines = run(
        r#"
        function* g() { yield 1; yield 2; }
        var it = g();
        console.log(it[Symbol.iterator]() === it);
        console.log(it[Symbol.toStringTag]);
        console.log([...g()].join(','));
        "#,
    );
    assert_eq!(lines, vec!["true", "Generator", "1,2"]);
}

// ---------------------------------------------------------------------------
// Async generators
// ---------------------------------------------------------------------------

#[test]
fn async_generator_next_returns_promise_and_async_iterator() {
    let lines = run(
        r#"
        async function* ag() {
          var a = yield 1;
          console.log('got', a);
          return 3;
        }
        var it = ag();
        console.log(typeof it.next, typeof it.return, typeof it.throw);
        console.log(it[Symbol.asyncIterator]() === it);
        console.log(it[Symbol.toStringTag]);
        async function main() {
          var r1 = await it.next();
          console.log(r1.value, r1.done);
          var r2 = await it.next('A');
          console.log(r2.value, r2.done);
          var r3 = await it.next();
          console.log(r3.value, r3.done);
        }
        main();
        "#,
    );
    assert_eq!(
        lines,
        vec![
            "function function function",
            "true",
            "AsyncGenerator",
            "1 false",
            "got A",
            "3 true",
            "undefined true",
        ]
    );
}

#[test]
fn async_generator_return_runs_finally() {
    let lines = run(
        r#"
        async function* ag() {
          try { yield 'x'; } finally { console.log('finally'); }
        }
        var it = ag();
        async function main() {
          var r1 = await it.next();
          console.log(r1.value, r1.done);
          var r2 = await it.return('R');
          console.log(r2.value, r2.done);
        }
        main();
        "#,
    );
    assert_eq!(lines, vec!["x false", "finally", "R true"]);
}

#[test]
fn for_await_of_consumes_async_generator() {
    let lines = run(
        r#"
        async function* ag() {
          var x = yield await Promise.resolve(1);
          console.log('sent', x);
          yield 2;
        }
        async function main() {
          var out = [];
          for await (const x of ag()) { out.push(x); }
          console.log(out.join(','));
        }
        main();
        "#,
    );
    assert_eq!(lines, vec!["sent undefined", "1,2"]);
}

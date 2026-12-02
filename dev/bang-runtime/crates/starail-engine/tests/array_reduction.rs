// Array.prototype.reduce / reduceRight regressions (ES2022):
// holes, seed/initial value, accumulator order and abrupt completion.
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
        .unwrap_or_else(|e| panic!("execution error: {e}\n--- source ---\n{src}"));
    let out = lines.borrow().clone();
    out
}

#[test]
fn reduce_holes_skipped_in_both_directions() {
    let out = run(
        r#"
        var log = [];
        console.log([1, , 3].reduce(function(acc, v, i) {
            log.push(i + ':' + v); return acc + v;
        }, 0));
        console.log(log.join(','));
        var log2 = [];
        console.log([1, , 3].reduce(function(acc, v, i) {
            log2.push(i + ':' + acc + ':' + v); return acc + v;
        }));
        console.log(log2.join(','));
        var log3 = [];
        console.log([1, , 3].reduceRight(function(acc, v, i) {
            log3.push(i + ':' + acc + ':' + v); return acc + v;
        }, ''));
        console.log(log3.join(','));
        var log4 = [];
        console.log([1, , 3].reduceRight(function(acc, v, i) {
            log4.push(i); return acc + v;
        }));
        console.log(log4.join(','));
        "#,
    );
    assert_eq!(
        out,
        vec!["4", "0:1,2:3", "4", "2:1:3", "31", "2::3,0:3:1", "4", "0"]
    );
}

#[test]
fn reduce_seed_is_read_once_and_iteration_starts_past_it() {
    // The seed element's getter must run exactly once. A property that becomes
    // present at an earlier index while the seed is read must not be revisited.
    let out = run(
        r#"
        var reads = 0;
        var obj = { length: 2 };
        Object.defineProperty(obj, '0', {
            get: function() { reads++; return 10; }, configurable: true
        });
        obj[1] = 20;
        var log = [];
        console.log(Array.prototype.reduce.call(obj, function(acc, v, i) {
            log.push(i + ':' + acc + ':' + v); return acc + v;
        }), reads, log.join('|'));

        var seen = [];
        var other = { length: 3 };
        Object.defineProperty(other, '1', {
            get: function() { other[0] = 100; return 2; }, configurable: true
        });
        other[2] = 3;
        Array.prototype.reduce.call(other, function(acc, v, i) {
            seen.push(i + ':' + acc + ':' + v); return acc + v;
        });
        console.log(seen.join('|'));
        "#,
    );
    assert_eq!(out, vec!["30 1 1:10:20", "2:2:3"]);
}

#[test]
fn reduce_initial_value_semantics() {
    let out = run(
        r#"
        var calls = 0;
        function cb(acc, v) { calls++; return acc + v; }
        console.log([].reduce(cb, 7), calls);
        console.log([, ,].reduce(cb, 8), calls);
        console.log([5].reduce(cb), calls);
        console.log([, ,].reduce(cb, undefined), calls);
        console.log([5].reduceRight(cb), calls);
        try { [].reduce(cb); } catch (e) { console.log(e.name); }
        try { [, ,].reduceRight(cb); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(
        out,
        vec!["7 0", "8 0", "5 0", "undefined 0", "5 0", "TypeError", "TypeError"]
    );
}

#[test]
fn reduce_accumulator_is_first_callback_argument_in_right_to_left_order() {
    let out = run(
        r#"
        var a = [1, 2, 3];
        var fwd = [];
        console.log(a.reduce(function(acc, v, i, arr) {
            fwd.push(i + ':' + acc + ':' + v + ':' + (arr === a));
            return acc + v;
        }, 0));
        console.log(fwd.join('|'));
        var rev = [];
        console.log(a.reduceRight(function(acc, v, i, arr) {
            rev.push(i + ':' + acc + ':' + v + ':' + (arr === a));
            return acc + '' + v;
        }, ''));
        console.log(rev.join('|'));
        var bare = [];
        console.log(a.reduceRight(function(acc, v, i) {
            bare.push(i + ':' + acc + ':' + v); return acc + v;
        }));
        console.log(bare.join('|'));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "6",
            "0:0:1:true|1:1:2:true|2:3:3:true",
            "321",
            "2::3:true|1:3:2:true|0:32:1:true",
            "6",
            "1:3:2|0:5:1",
        ]
    );
}

#[test]
fn reduce_abrupt_completions_are_not_swallowed() {
    let out = run(
        r#"
        try {
            [1, 2, 3].reduce(function(acc, v) {
                if (v === 2) { throw new RangeError('callback boom'); }
                return acc + v;
            }, 0);
        } catch (e) { console.log(e.name, e.message); }

        try { [1].reduce(undefined); } catch (e) { console.log(e.name); }

        var p = { length: 1 };
        Object.defineProperty(p, '0', {
            get: function() { throw new RangeError('get boom'); }, configurable: true
        });
        try { Array.prototype.reduce.call(p, function(a, b) { return a + b; }); }
        catch (e) { console.log(e.name, e.message); }
        "#,
    );
    assert_eq!(
        out,
        vec!["RangeError callback boom", "TypeError", "RangeError get boom"]
    );
}

#[test]
fn reduce_on_array_subclass_uses_receiver_length_and_initial_value() {
    // Test262 15.4.4.21-7-*: a `length` override on the actual receiver must
    // be used (length 0 + initial value -> initial value, callback not called).
    let out = run(
        r#"
        function foo() {}
        foo.prototype = new Array(1, 2, 3);
        var f = new foo();
        f.length = null;
        function cb() { return 42; }
        var calls = 0;
        function counted() { calls++; return 42; }
        console.log(f.reduce(counted, 1), calls);
        console.log(f.reduceRight(counted, undefined), calls);
        try { f.reduce(cb); } catch (e) { console.log(e.name); }
        try { f.reduceRight(cb); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["1 0", "undefined 0", "TypeError", "TypeError"]);
}

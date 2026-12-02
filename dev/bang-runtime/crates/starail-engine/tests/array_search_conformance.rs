// Array search methods (ES2022): fromIndex coercion, negative clamping, holes.
// Covers indexOf / lastIndexOf / includes / findIndex / find / findLast.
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
fn from_index_uses_full_to_number_and_reports_coercion_errors() {
    // ToIntegerOrInfinity(fromIndex) must go through ToPrimitive: string, bool,
    // null and objects with valueOf/toString all coerce; Symbol/BigInt throw.
    let out = run(
        r#"
        var a = [1, 2, 3, 2];
        console.log(a.indexOf(2, '2'), a.indexOf(2, true), a.indexOf(2, 2.9));
        console.log(a.indexOf(2, NaN), a.indexOf(2, null), a.indexOf(2, undefined));
        console.log(a.includes(2, '2'), a.includes(2, -2));
        console.log(a.lastIndexOf(2, '2'), a.lastIndexOf(2, true));

        var obj = { valueOf: function () { return -2; } };
        console.log(a.indexOf(2, obj), a.includes(2, obj), a.lastIndexOf(2, obj));

        var touched = [];
        var coerce = {
          valueOf: function () { touched.push('valueOf'); return this; },
          toString: function () { touched.push('toString'); return '2'; }
        };
        console.log(a.indexOf(2, coerce), touched.join(','));

        var kinds = [];
        try { a.indexOf(2, Symbol('s')); } catch (e) { kinds.push(e.name); }
        try { a.includes(2, 1n); } catch (e) { kinds.push(e.name); }
        try { a.lastIndexOf(2, Symbol('s')); } catch (e) { kinds.push(e.name); }
        console.log(kinds.join(','));

        var msg = '';
        try {
          a.indexOf(2, { valueOf: function () { throw new TypeError('boom'); } });
        } catch (e) { msg = e.name + ':' + e.message; }
        console.log(msg);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "3 1 3",
            "1 1 1",
            "true true",
            "1 1",
            "3 true 1",
            "3 valueOf,toString",
            "TypeError,TypeError,TypeError",
            "TypeError:boom",
        ]
    );
}

#[test]
fn negative_from_index_counts_from_end_and_clamps_at_zero() {
    let out = run(
        r#"
        var b = [0, 1, 2, 3, 4];
        console.log(b.indexOf(0, -99), b.indexOf(0, -5), b.indexOf(0, -6));
        console.log(b.indexOf(4, -1), b.indexOf(4, 1e30), b.indexOf(4, -Infinity));
        console.log(b.includes(0, -99), b.includes(0, -5), b.includes(0, -6));
        console.log(b.includes(4, -1), b.includes(4, 1e30), b.includes(4, Infinity));
        console.log(b.lastIndexOf(0, -5), b.lastIndexOf(0, -6));
        console.log(b.lastIndexOf(3, -2), b.lastIndexOf(4, -1));
        console.log(b.lastIndexOf(4, 1e30), b.lastIndexOf(4, -Infinity));
        console.log(b.lastIndexOf(4, Infinity));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "0 0 0",
            "4 -1 4",
            "true true true",
            "true false false",
            "0 -1",
            "3 4",
            "4 -1",
            "4",
        ]
    );
}

#[test]
fn holes_are_skipped_by_index_and_find_but_read_by_includes() {
    let out = run(
        r#"
        var h = [10, , 30, , 50];
        console.log(h.indexOf(undefined), h.lastIndexOf(undefined));
        console.log(h.includes(undefined), h.includes(undefined, 3));

        var seen = [];
        console.log(String(h.find(function (v, i) { seen.push(i); return v === undefined; })));
        console.log(seen.join(','));
        seen = [];
        console.log(h.findLast(function (v, i) { seen.push(i); return true; }), seen.join(','));
        seen = [];
        console.log(h.findIndex(function (v, i) { seen.push(i); return v === 30; }), seen.join(','));
        seen = [];
        console.log(h.findLastIndex(function (v, i) { seen.push(i); return v > 0; }), seen.join(','));

        // An explicit undefined is a real element and must be visited.
        var e = [1, undefined, 3];
        seen = [];
        console.log(String(e.find(function (v, i) { seen.push(i); return v === undefined; })), seen.join(','));
        console.log(e.indexOf(undefined), e.includes(undefined));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "-1 -1",
            "true true",
            "undefined",
            "0,2,4",
            "50 4",
            "2 0,2",
            "4 4",
            "undefined 0,1",
            "1 true",
        ]
    );
}

#[test]
fn inherited_and_generic_receiver_indices_follow_has_property() {
    let out = run(
        r#"
        Object.defineProperty(Array.prototype, '1', { value: 42, configurable: true });
        var p = new Array(2); p[0] = 10;
        console.log(p.indexOf(42), p.lastIndexOf(42), p.includes(42));
        var seen = [];
        console.log(p.find(function (v, i) { seen.push(i); return v === 42; }), seen.join(','));

        var al = { 0: 'a', 2: 'c', length: 3 };
        console.log(Array.prototype.indexOf.call(al, 'c', -1));
        console.log(Array.prototype.lastIndexOf.call(al, undefined, 1));
        console.log(Array.prototype.includes.call(al, undefined, 1));
        "#,
    );
    assert_eq!(
        out,
        vec!["1 1 true", "42 0,1", "2", "-1", "true"]
    );
}

#[test]
fn find_family_second_argument_is_this_arg_not_from_index() {
    // find/findLast/findIndex (and findLastIndex) take no fromIndex: the second
    // argument is thisArg and must never be coerced into a scan start.
    let out = run(
        r#"
        var f = [1, 2, 3];
        console.log(f.find(function (v) { return v === this.t; }, { t: 1 }));
        console.log(f.findIndex(function (v) { return v === this.t; }, { t: 3 }));
        console.log(f.findLast(function (v) { return v === this.t; }, { t: 2 }));
        console.log(f.findLastIndex(function (v) { return v === this.t; }, { t: 1 }));
        "#,
    );
    assert_eq!(out, vec!["1", "2", "2", "0"]);
}

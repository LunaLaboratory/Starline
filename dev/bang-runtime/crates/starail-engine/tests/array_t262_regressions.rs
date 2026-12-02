// Test262 Array (ES2022) regressions: hole visitation and ArraySpeciesCreate.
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
fn includes_and_find_visit_holes_while_index_of_skips_them() {
    // ES2022: includes reads every index via Get (hole -> undefined);
    // find/findLast/findLastIndex skip holes (HasProperty). indexOf/lastIndexOf skip holes.
    let out = run(
        r#"
        var a = [1, , 3];
        console.log(a.indexOf(undefined));
        console.log(a.includes(undefined));
        var calls = [];
        var found = a.find(function (v, i) { calls.push(i + ':' + String(v)); return v === undefined; });
        console.log(String(found), calls.join(','));
        var lastCalls = [];
        console.log(String(a.findLast(function (v, i) { lastCalls.push(i); return v === undefined; })));
        console.log(lastCalls.join(','));
        console.log(a.findLastIndex(function (v) { return v === undefined; }));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "-1",
            "true",
            "undefined 0:1,2:3",
            "undefined",
            "2,0",
            "-1"
        ]
    );
}

#[test]
fn species_get_error_propagates() {
    // Get(original, "constructor") throwing must not be swallowed into a
    // freshly created plain array; the TypeError must reach user catch.
    let out = run(
        r#"
        var caught = '';
        Object.defineProperty(Array.prototype, 'constructor', {
          get: function () { throw new TypeError('species ctor boom'); },
          configurable: true
        });
        try { [1, 2].slice(0); } catch (e) { caught = e.name + ':' + e.message; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["TypeError:species ctor boom"]);
}

#[test]
fn non_constructor_species_uses_intrinsic_array_not_shadowed_global() {
    // ArraySpeciesCreate falls back to the intrinsic %Array% (a real array),
    // never to a user-overwritten `Array` global binding.
    let out = run(
        r#"
        var IntrinsicArray = Array;
        function Sub(len) { this.tag = 'S'; this.length = len; }
        Object.defineProperty(Array.prototype, 'constructor', { value: Sub, configurable: true });
        Sub[Symbol.species] = 42;
        Array = function () { throw new Error('shadowed Array must not be called'); };
        var m = [1, 2].map(function (x) { return x * 2; });
        console.log(m instanceof IntrinsicArray, m.join(','));
        Array = IntrinsicArray;
        "#,
    );
    assert_eq!(out, vec!["true 2,4"]);
}

#[test]
fn array_length_assignment_truncates_grows_with_holes_and_rejects_bad_lengths() {
    let out = run(
        r#"
        var a = [1, 2, 3];
        a.length = 1;
        console.log(a.length, a.join(','));
        a.length = 3;
        console.log(a.length, 1 in a, String(a[1]));
        var caught = [];
        try { a.length = 4294967296; } catch (e) { caught.push(e.name); }
        try { a.length = -1; } catch (e) { caught.push(e.name); }
        console.log(caught.join(','));
        "#,
    );
    assert_eq!(
        out,
        vec!["1 1", "3 false undefined", "RangeError,RangeError"]
    );
}

#[test]
fn array_of_creates_dense_array_from_arguments() {
    let out = run(
        r#"
        var a = Array.of('Mike', 'Rick', 'Leo');
        console.log(a.length, a.join(','));
        console.log(Array.of().length);
        console.log(Array.of(undefined, false, null).join('|'));
        "#,
    );
    assert_eq!(out, vec!["3 Mike,Rick,Leo", "0", "|false|"]);
}


#[test]
fn array_callback_methods_toobject_receiver() {
    // Array.prototype.every/map/filter/forEach/some/find/findLast/reduce/reduceRight
    // must ToObject(this value). null/undefined throw TypeError; primitives are boxed.
    let out = run(
        r#"
        var kinds = [];
        try { Array.prototype.every.call(undefined, function(){ return true; }); }
        catch (e) { kinds.push(e.name); }
        try { Array.prototype.map.call(null, function(x){ return x; }); }
        catch (e) { kinds.push(e.name); }
        console.log(kinds.join(','));

        Number.prototype[0] = 1;
        Number.prototype.length = 1;
        var seen;
        var ok = Array.prototype.every.call(2.5, function(v, i, obj) {
            seen = obj instanceof Number;
            return v === 1;
        });
        console.log(ok, seen);

        var mapped = Array.prototype.map.call('ab', function(ch) { return ch.toUpperCase(); });
        console.log(mapped.join(','));
        "#,
    );
    assert_eq!(out, vec!["TypeError,TypeError", "true true", "A,B"]);
}

#[test]
fn array_search_methods_toobject_receiver() {
    let out = run(
        r#"
        var kinds = [];
        try { Array.prototype.indexOf.call(undefined, 1); } catch (e) { kinds.push(e.name); }
        try { Array.prototype.includes.call(null, 1); } catch (e) { kinds.push(e.name); }
        console.log(kinds.join(','));
        console.log(Array.prototype.includes.call('abc', 'b'));
        console.log(Array.prototype.indexOf.call({0: 'x', length: 1}, 'x'));
        "#,
    );
    assert_eq!(out, vec!["TypeError,TypeError", "true", "0"]);
}

#[test]
fn array_reduce_toobject_receiver() {
    let out = run(
        r#"
        try { Array.prototype.reduce.call(null, function(a,b){ return a+b; }, 0); }
        catch (e) { console.log(e.name); }
        var sum = Array.prototype.reduce.call({0:1,1:2,length:2}, function(a,b){ return a+b; }, 0);
        console.log(sum);
        "#,
    );
    assert_eq!(out, vec!["TypeError", "3"]);
}

#[test]
fn index_of_and_includes_respect_from_index() {
    // ES2022: ToIntegerOrInfinity(fromIndex); negative counts back from the end.
    let out = run(
        r#"
        var a = [1, 2, 3, 2];
        console.log(a.indexOf(2), a.indexOf(2, 2), a.indexOf(2, -2), a.indexOf(2, -1));
        console.log(a.indexOf(1, 5), a.indexOf(1, NaN), a.indexOf(1, -Infinity));
        console.log(a.includes(1, -2), a.includes(2, -2), a.includes(3, 5));
        console.log([,].includes(undefined, 0), [,].indexOf(undefined));
        console.log(Array.prototype.indexOf.name, Array.prototype.indexOf.length);
        console.log(Array.prototype.includes.name, Array.prototype.includes.length);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "1 3 3 3",
            "-1 0 0",
            "false true false",
            "true -1",
            "indexOf 1",
            "includes 1",
        ]
    );
}

#[test]
fn last_index_of_and_find_index_are_installed() {
    // These two ES2022 search methods were absent from Array.prototype; their
    // absence was a large source of array-search/callback Test262 failures.
    let out = run(
        r#"
        console.log(Array.prototype.lastIndexOf.name, Array.prototype.lastIndexOf.length);
        console.log(Array.prototype.findIndex.name, Array.prototype.findIndex.length);
        var a = [1, 2, 3, 2];
        console.log(a.lastIndexOf(2), a.lastIndexOf(2, 2), a.lastIndexOf(2, -2));
        console.log(a.lastIndexOf(9), a.lastIndexOf(2, -Infinity));
        console.log([,1,,'x'].lastIndexOf(undefined));
        console.log(Array.prototype.lastIndexOf.call({0:'x',1:'y',length:2}, 'x'));
        console.log(a.findIndex(function(x){ return x > 1; }));
        console.log(a.findIndex(function(x){ return x > 9; }));
        console.log([,2].findIndex(function(v){ return v === undefined; }));
        console.log(Array.prototype.findIndex.call([1,2], function(v){ return v === this.x; }, {x:2}));
        try { Array.prototype.findIndex.call(null, function(){ return true; }); }
        catch (e) { console.log(e.name); }
        try { Array.prototype.lastIndexOf.call(undefined, 1); }
        catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(
        out,
        vec![
            "lastIndexOf 1",
            "findIndex 1",
            "3 1 1",
            "-1 -1",
            "-1",
            "0",
            "1",
            "-1",
            "-1",
            "1",
            "TypeError",
            "TypeError",
        ]
    );
}


#[test]
fn haku08_callback_holes_and_live_mutation_count() {
    // ES2022: len is captured once; HasProperty/Get are re-read per index.
    // Holes are skipped; a deletion during iteration skips that index, and an
    // index appended beyond the captured length is never visited.
    let out = run(
        r#"
        var a = [1, , 3];
        var seen = [];
        var m = a.map(function (v, i) { seen.push(i + ':' + String(v)); return v * 2; });
        console.log(m.length, 0 in m, 1 in m, 2 in m, m.join(','), seen.join(','));

        var b = [1, 2, 3, 4];
        var calls = [];
        b.forEach(function (v, i) {
            calls.push(i);
            if (i === 0) { delete b[2]; b[4] = 5; }
        });
        console.log(calls.join(','));
        "#,
    );
    assert_eq!(
        out,
        vec!["3 true false true 2,,6 0:1,2:3", "0,1,3"]
    );
}

#[test]
fn haku08_callback_this_arg_binding() {
    // thisArg must be forwarded to the callback with the same strict/sloppy
    // binding rules as Function.prototype.call.
    let out = run(
        r#"
        var obj = { tag: 'T' };
        var hits = [];
        [1].forEach(function (v) { hits.push(this === obj ? 'obj' : 'bad'); }, obj);
        console.log(hits.join(','));

        var sloppy = [];
        [1].forEach(function (v) { sloppy.push(typeof this + ':' + (this === undefined)); });
        [1].forEach(function (v) { sloppy.push(String(this === globalThis)); }, undefined);
        [1].forEach(function (v) { sloppy.push(String(this === globalThis)); }, null);
        console.log(sloppy.join(','));
        "#,
    );
    assert_eq!(out, vec!["obj", "object:false,true,true"]);

    let out = run(
        r#"
        'use strict';
        var vals = [];
        [1].forEach(function (v) { vals.push(String(this)); }, 7);
        [1].forEach(function (v) { vals.push(String(this)); });
        console.log(vals.join(','));
        "#,
    );
    assert_eq!(out, vec!["7,undefined"]);
}

#[test]
fn haku08_some_every_early_exit() {
    let out = run(
        r#"
        var calls = [];
        var r = [1, 2, 3].some(function (v, i) { calls.push(i); return v === 2; });
        console.log(r, calls.join(','));
        calls = [];
        var r2 = [1, 2, 3].every(function (v, i) { calls.push(i); return v < 2; });
        console.log(r2, calls.join(','));
        calls = [];
        var r3 = [1, , 3].some(function (v, i) { calls.push(i); return true; });
        console.log(r3, calls.join(','));
        "#,
    );
    assert_eq!(out, vec!["true 0,1", "false 0,1", "true 0"]);
}

#[test]
fn haku08_filter_callback_count_and_holes() {
    let out = run(
        r#"
        var a = [1, , 3, 4];
        var seen = [];
        var f = a.filter(function (v, i) { seen.push(i); return v > 2; });
        console.log(f.length, f.join(','), seen.join(','));
        "#,
    );
    assert_eq!(out, vec!["2 3,4 0,2,3"]);
}


#[test]
fn haku08_inherited_callback_methods_bind_to_receiver() {
    // An inherited array callback method must traverse the original receiver,
    // not the prototype array that supplied the method. Otherwise a receiver's
    // own `length`/holes are ignored and the callback count/early exit are wrong.
    let out = run(
        r#"
        function foo() {}
        foo.prototype = new Array(1, 2, 3);
        var f = new foo();
        f.length = null;
        var calls = 0;
        var r = f.every(function (v, i, arr) { calls++; return false; });
        console.log(String(r), calls);

        var g = new foo();
        g.length = 0;
        var calls2 = 0;
        g.forEach(function () { calls2++; });
        console.log(calls2);

        var h = new foo();
        var seen = [];
        var m = h.map(function (v, i, arr) {
            seen.push(i + ':' + String(v) + ':' + String(arr === h));
            return v;
        });
        console.log(m.length, seen.join(','));
        "#,
    );
    assert_eq!(
        out,
        vec!["true 0", "0", "3 0:1:true,1:2:true,2:3:true"]
    );
}

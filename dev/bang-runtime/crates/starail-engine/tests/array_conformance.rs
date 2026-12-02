// Array 仕様適合 (array-conformance2): sparse / prototype index / callback / species /
// sort / splice / reverse / fill / iterator closing。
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
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let out = lines.borrow().clone();
    out
}

#[test]
fn new_array_length_creates_holes_not_undefined() {
    let out = run(
        r#"
        var a = new Array(3);
        console.log(a.length, 0 in a, a.join('|'));
        var seen = [];
        a.forEach(function (v, i) { seen.push(i); });
        console.log(seen.join(','));
        a.map(function () { return 'x'; });
        console.log(a.map(function () { return 'x'; }).join('|'));
        "#,
    );
    assert_eq!(out, vec!["3 false ||", "", "||"]);
}

#[test]
fn sparse_holes_use_prototype_index_get_has_and_set() {
    let out = run(
        r#"
        // このエンジンでは配列の既定の [[Prototype]] は Array.prototype。
        Object.defineProperty(Array.prototype, '1', { value: 42, configurable: true });
        var log = [];
        Object.defineProperty(Array.prototype, '5', {
          get: function () { return 99; },
          set: function (v) { log.push('set:' + v); },
          configurable: true
        });
        var a = [10];
        console.log(a.length, 1 in a, a[1]);
        var seen = [];
        a.forEach(function (v, i) { seen.push(i + ':' + v); });
        console.log(seen.join(','));
        a[5] = 7;
        console.log(a[5], log.join(','));
        console.log(5 in a);
        "#,
    );
    assert_eq!(out, vec!["1 true 42", "0:10", "99 set:7", "true"]);
}

#[test]
fn callback_methods_this_arg_callability_and_holes() {
    let out = run(
        r#"
        var obj = { tag: 'T', f: function (v) { return this.tag + v; } };
        console.log([1, 2].map(obj.f, obj).join(','));
        var caught = '';
        try { [1].map(undefined); } catch (e) { caught = e.name; }
        console.log(caught);
        console.log([1, , 3].filter(function (v) { return v > 1; }).join(','));
        console.log([1, , 3].findLastIndex(function (v) { return v === 3; }));
        console.log([1, , 3].reduce(function (a, b) { return a + b; }, 0));
        "#,
    );
    assert_eq!(out, vec!["T1,T2", "TypeError", "3", "2", "4"]);
}

#[test]
fn species_is_used_by_map_slice_and_splice() {
    let out = run(
        r#"
        var calls = 0;
        function Sub(len) { calls++; return new Array(len); }
        // constructor を Array.prototype に置き、Sub[Symbol.species] を Sub にする。
        Object.defineProperty(Array.prototype, 'constructor', { value: Sub, configurable: true });
        // このエンジンでは関数への Symbol キー prop は文字列表現で保存される。
        Object.defineProperty(Sub, 'Symbol(Symbol.species)', { value: Sub, configurable: true });
        var a = [1, 2, 3];
        console.log(a.map(function (x) { return x * 2; }).join(','));
        console.log(a.slice(1).join(','));
        console.log(a.splice(0, 1).join(','));
        console.log(calls);
        "#,
    );
    assert_eq!(out, vec!["2,4,6", "2,3", "1", "3"]);
}

#[test]
fn sort_is_stable_coerces_comparator_and_moves_missing_to_end() {
    let out = run(
        r#"
        var items = [{ k: 1, n: 'a' }, { k: 1, n: 'b' }, { k: 0, n: 'c' }];
        var sorted = items.sort(function (x, y) { return x.k - y.k; });
        console.log(sorted.map(function (x) { return x.n; }).join(','));
        console.log(['10', '2', '1'].sort().join(','));
        console.log([3, undefined, 1].sort().join(','));
        var bad = 0;
        [1, undefined, 2].sort(function (a, b) {
          if (a === undefined || b === undefined) { bad++; }
          return a - b;
        });
        console.log(bad);
        console.log([1, 2, 3].sort(function () { return '1'; }).length);
        var caught = '';
        try { [1, 2].sort(null); } catch (e) { caught = e.name; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["c,a,b", "1,10,2", "1,3,", "0", "3", "TypeError"]);
}

#[test]
fn splice_delete_count_coercion() {
    let out = run(
        r#"
        var a = [1, 2, 3, 4];
        console.log(a.splice(1, undefined).join(','), a.join(','));
        var b = [1, 2, 3, 4];
        console.log(b.splice(1, '2').join(','), b.join(','));
        var c = [1, 2, 3, 4];
        console.log(c.splice(1, NaN).join(','), c.join(','));
        var d = [1, 2, 3, 4];
        console.log(d.splice(-2).join(','), d.join(','));
        "#,
    );
    // ES2022: deleteCount === undefined means "omit" (delete through the end),
    // while NaN is ToIntegerOrInfinity(NaN) = 0.
    assert_eq!(out, vec!["2,3,4 1", "2,3 1,4", " 1,2,3,4", "3,4 1,2"]);
}

#[test]
fn reverse_and_fill_edge_indices() {
    let out = run(
        r#"
        console.log([1, , 3].reverse().join('|'));
        console.log([1, 2, 3, 4].fill(9, -2, -1).join(','));
        console.log([1, 2, 3].fill(0, 5).join(','));
        var a = [1, 2, 3];
        console.log(a.fill(7) === a, a.join(','));
        "#,
    );
    assert_eq!(out, vec!["3||1", "1,2,9,4", "1,2,3", "true 7,7,7"]);
}

#[test]
fn constructor_explicit_array_or_function_return_is_honored() {
    let out = run(
        r#"
        function Ctor() { return [1, 2, 3]; }
        var c = new Ctor();
        console.log(c.join(','), Array.isArray(c));
        function Fn() { return function () { return 7; }; }
        console.log(new Fn()());
        "#,
    );
    assert_eq!(out, vec!["1,2,3 true", "7"]);
}

#[test]
fn iterator_return_value_and_for_of_break_closes() {
    let out = run(
        r#"
        var it = [1, 2].values();
        var r = it.return(42);
        console.log(r.value, r.done, it.next().done);
        var closed = 0;
        var iterable = {};
        iterable[Symbol.iterator] = function () {
          var i = 0;
          return {
            next: function () { i++; return { value: i, done: i > 3 }; },
            return: function () { closed++; return { value: 0, done: true }; }
          };
        };
        for (var v of iterable) { if (v === 2) { break; } }
        console.log(closed);
        "#,
    );
    assert_eq!(out, vec!["42 true true", "1"]);
}

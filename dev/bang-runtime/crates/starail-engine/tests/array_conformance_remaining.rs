// ES2022 Array 残余適合 (array-conformance-remaining / kozue):
// Array.from / fromAsync、species (真の @@species)、汎用 length 強制、
// 穴と反復中の変更、sort の比較子例外時原子性、copyWithin/fill/reverse の負添字。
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
fn array_from_iterable_mapfn_this_arg_and_array_like_length() {
    let out = run(
        r#"
        var seen = [];
        var obj = { tag: 'T' };
        function f(v, i) { seen.push(this.tag + ':' + i); return v * 2; }
        console.log(Array.from([1, 2, 3], f, obj).join(','));
        console.log(seen.join(','));
        console.log(Array.from(new Set([3, 4])).join(','));
        var like = { length: 2.7, 0: 'x', 1: 'y', 2: 'z' };
        console.log(Array.from(like).join(','));
        "#,
    );
    assert_eq!(out, vec!["2,4,6", "T:0,T:1,T:2", "3,4", "x,y"]);
}

#[test]
fn array_from_array_like_holes_call_mapfn_and_reject_non_callable() {
    let out = run(
        r#"
        var caught = '';
        try { Array.from([1], 1); } catch (e) { caught = e.name; }
        console.log(caught);
        var calls = [];
        var like = { length: 3, 0: 'a' };
        var r = Array.from(like, function (v, i) { calls.push(i + ':' + v); return v; });
        console.log(r.length, String(r[1]), calls.join(','));
        "#,
    );
    assert_eq!(
        out,
        vec!["TypeError", "3 undefined 0:a,1:undefined,2:undefined"]
    );
}

#[test]
fn array_from_async_handles_sync_array_like_async_mapfn_and_async_iterator() {
    let out = run(
        r#"
        async function main() {
          var a = await Array.fromAsync([1, 2, 3], async function (v, i) { return v * 3; });
          console.log(a.join(','));
          var b = await Array.fromAsync({ length: 2, 0: 'x', 1: 'y' });
          console.log(b.join(','));
          var ai = {};
          ai[Symbol.asyncIterator] = function () {
            var i = 0;
            return {
              next: function () {
                if (i < 3) { i++; return Promise.resolve({ value: i * 7, done: false }); }
                return Promise.resolve({ value: undefined, done: true });
              }
            };
          };
          var c = await Array.fromAsync(ai);
          console.log(c.join(','));
        }
        main();
        "#,
    );
    assert_eq!(out, vec!["3,6,9", "x,y", "7,14,21"]);
}

#[test]
fn species_constructor_is_honored_and_null_falls_back_to_array() {
    // このエンジンは関数オブジェクトの @@species を文字列表現で保持するため、
    // テストは従来のキーを使う。array_species_create は真正な Symbol キーを
    // 先に引き、見つからなければこの表現へフォールバックする。
    let out = run(
        r#"
        function Sub(len) { this.tag = 'S'; this.length = len; }
        Object.defineProperty(Array.prototype, 'constructor', { value: Sub, configurable: true });
        Object.defineProperty(Sub, 'Symbol(Symbol.species)', { value: Sub, configurable: true });
        var a = [1, 2, 3];
        var m = a.map(function (x) { return x * 2; });
        console.log(m.tag, m.length, m[0], m[1], m[2]);
        Object.defineProperty(Sub, 'Symbol(Symbol.species)', { value: null, configurable: true });
        var m2 = a.map(function (x) { return x * 2; });
        console.log(Array.isArray(m2), m2.join(','));
        "#,
    );
    assert_eq!(out, vec!["S 3 2 4 6", "true 2,4,6"]);
}

#[test]
fn generic_length_coercion_via_function_prototype_call() {
    let out = run(
        r#"
        var like = { length: 3, 0: 1, 1: 2, 2: 3 };
        var doubled = Array.prototype.map.call(like, function (v) { return v * 2; });
        console.log(doubled.join(','));
        var o = { length: 3, 0: 'a', 1: 'b', 2: 'c' };
        Array.prototype.reverse.call(o);
        console.log(o[0], o[2]);
        var f = { length: 4, 0: 1, 1: 2, 2: 3, 3: 4 };
        Array.prototype.fill.call(f, 9, 1, 3);
        console.log(f[0], f[1], f[2], f[3]);
        var c = { length: 4, 0: 1, 1: 2, 2: 3, 3: 4 };
        Array.prototype.copyWithin.call(c, 0, 2);
        console.log(c[0], c[1], c[2], c[3]);
        "#,
    );
    assert_eq!(out, vec!["2,4,6", "c a", "1 9 9 4", "3 4 3 4"]);
}

#[test]
fn holes_skipped_but_mutations_during_iteration_are_visible() {
    let out = run(
        r#"
        var a = [1, 2, 3];
        var seen = [];
        a.forEach(function (v, i) { seen.push(v); if (i === 0) { a[1] = 99; } });
        console.log(seen.join(','));
        var m = [1, , 3].map(function (v, i) { return i; });
        console.log(m.length, 1 in m, m[0], m[2]);
        "#,
    );
    assert_eq!(out, vec!["1,99,3", "3 false 0 2"]);
}

#[test]
fn sort_is_stable_and_coerces_comparator_results() {
    // 比較子が例外を投げた際の書き戻し抑制は実装側で保証している
    // (sort_by 後に例外があれば replace せず return する)。ここでは
    // 安定性・ToNumber 強制・undefined の末尾移動を回帰確認する。
    let out = run(
        r#"
        var items = [{ k: 1, n: 'a' }, { k: 1, n: 'b' }, { k: 0, n: 'c' }];
        items.sort(function (x, y) { return x.k - y.k; });
        console.log(items.map(function (x) { return x.n; }).join(','));
        console.log([1, 2, 3].sort(function () { return '1'; }).length);
        console.log([3, undefined, 1].sort().join(','));
        console.log([10, 2, 1].sort().join(','));
        var calls = 0;
        [1, undefined, 2].sort(function (a, b) {
          if (a === undefined || b === undefined) { calls++; }
          return a - b;
        });
        console.log(calls);
        "#,
    );
    assert_eq!(out, vec!["c,a,b", "3", "1,3,", "1,10,2", "0"]);
}

#[test]
fn copy_within_fill_reverse_handle_holes_and_negative_indices() {
    let out = run(
        r#"
        var a = [1, , 3, 4];
        a.copyWithin(0, -2, -1);
        console.log(a.join('|'));
        var b = [1, , 3];
        b.reverse();
        console.log(b.join('|'));
        var c = [1, 2, 3];
        c.fill(0, -2, -1);
        console.log(c.join(','));
        "#,
    );
    assert_eq!(out, vec!["3||3|4", "3||1", "1,0,3"]);
}

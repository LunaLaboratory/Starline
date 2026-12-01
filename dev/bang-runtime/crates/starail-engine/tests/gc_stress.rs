// GC stress / fuzz tests.
//
// The VM uses a mark & sweep heap whose roots include the operand stack, frame
// environments, globals, suspended generators, promises, iterators, exceptions
// and several side tables.  Side tables keyed by heap index must be cleaned up
// when their owner is collected, otherwise a recycled index inherits stale
// metadata (frozen flags, RegExp/Date data, ...).  These tests drive GC at a
// very low allocation threshold ("low-memory setting") and use a deterministic
// PRNG so every failure is reproducible.
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::vm::{display_host_value, Host, RecordHost};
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

use starail_engine::gc::Value;

fn new_vm(threshold: usize) -> (Vm<CaptureHost>, Rc<RefCell<Vec<String>>>) {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    vm.set_low_memory_gc(threshold);
    (vm, lines)
}

fn run<H: Host>(vm: &mut Vm<H>, src: &str) {
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
}

fn take(lines: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    std::mem::take(&mut *lines.borrow_mut())
}

/// 決定論的 LCG (xorshift ではなく明示的な乗算 + 加算)。
struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> usize {
        (self.next() % n) as usize
    }
}

/// 1 バッチ = 8 種類の操作をランダムに交ぜ、最後に生きているべき anchor を読む。
/// グローバル名は g0..g7 に再利用するので、バッチ間でヒープが際限なく育たない。
fn gen_batch(rng: &mut Lcg, i: usize) -> String {
    let mut s = format!(
        "globalThis.anchor = {{ tag: {i}, payload: {{ v: {} }} }};\n",
        i + 1
    );
    for j in 0..8 {
        let name = format!("g{j}");
        match rng.below(9) {
            0 => s.push_str(&format!(
                "globalThis.{name} = {{ a: {i}, b: {{ c: {j} }} }};\n"
            )),
            1 => s.push_str(&format!(
                "globalThis.{name} = [{i}, {j}, {{ d: {i} }}]; globalThis.{name}.pop();\n"
            )),
            2 => s.push_str(&format!(
                "globalThis.{name} = new Map(); globalThis.{name}.set({i}, {{ v: {j} }}); globalThis.{name}.get({i});\n"
            )),
            3 => s.push_str(&format!(
                "globalThis.{name} = new Set(); globalThis.{name}.add({i}); globalThis.{name}.add({j});\n"
            )),
            4 => s.push_str(&format!(
                "globalThis.{name} = new WeakMap(); globalThis.{name}.set({{ k: {i} }}, {{ v: {j} }});\n"
            )),
            5 => s.push_str(&format!(
                "globalThis.{name} = new WeakSet(); globalThis.{name}.add({{ k: {i} }});\n"
            )),
            6 => s.push_str(&format!(
                "globalThis.{name} = new WeakRef({{ k: {i} }}); globalThis.{name}.deref();\n"
            )),
            7 => s.push_str(&format!(
                "globalThis.{name} = Promise.resolve({i}).then(function (v) {{ return v + {j}; }});\n"
            )),
            _ => s.push_str(&format!(
                "try {{ throw new Error('e{i}'); }} catch (e) {{ globalThis.{name} = e.message; }}\n"
            )),
        }
    }
    // iterator + for-of/exception mixed in independently of the random branch.
    s.push_str(&format!(
        "for (const x of [{i}, {}]) {{ globalThis.acc = x; }} var _done_{i} = 0;\n",
        i + 1
    ));
    s.push_str("console.log(globalThis.anchor.tag, globalThis.anchor.payload.v);\n");
    s
}

#[test]
fn fuzz_objects_arrays_maps_weakrefs_under_low_memory_gc() {
    for seed in [1u64, 7, 99, 4242] {
        let (mut vm, lines) = new_vm(3);
        let mut rng = Lcg::new(seed);
        for i in 0..30usize {
            let src = gen_batch(&mut rng, i);
            run(&mut vm, &src);
            let out = take(&lines);
            assert_eq!(out, vec![format!("{i} {}", i + 1)], "seed={seed} i={i}");
        }
        // Roots are retained; garbage must not accumulate without bound.
        assert!(vm.heap_live() < 400, "seed={seed} live={}", vm.heap_live());
    }
}

#[test]
fn fuzz_promises_iterators_exceptions_under_low_memory_gc() {
    for seed in [11u64, 31, 271] {
        let (mut vm, lines) = new_vm(2);
        let mut rng = Lcg::new(seed);
        for i in 0..24usize {
            let mut s = format!(
                "globalThis.keep = {{ i: {i}, next: {{ v: {} }} }};\n",
                i + 1
            );
            for j in 0..6 {
                match rng.below(5) {
                    0 => s.push_str(&format!(
                        "Promise.resolve({j}).then(function (v) {{ return v + 1; }});\n"
                    )),
                    1 => s.push_str(&format!(
                        "globalThis.it{} = [1, 2, 3][Symbol.iterator](); globalThis.it{}.next();\n",
                        j, j
                    )),
                    2 => s.push_str(&format!(
                        "try {{ null.x; }} catch (e) {{ globalThis.err = e; }}\n"
                    )),
                    3 => s.push_str(&format!(
                        "globalThis.wr{} = new WeakRef({{ n: {j} }}); globalThis.wr{}.deref();\n",
                        j, j
                    )),
                    _ => s.push_str(&format!(
                        "globalThis.m{} = new Map([[{j}, {{ n: {j} }}]]); globalThis.m{}.get({j});\n",
                        j, j
                    )),
                }
            }
            s.push_str("console.log(globalThis.keep.i, globalThis.keep.next.v);\n");
            run(&mut vm, &s);
            let out = take(&lines);
            assert_eq!(out, vec![format!("{i} {}", i + 1)], "seed={seed} i={i}");
        }
    }
}

#[test]
fn fuzz_modules_under_low_memory_gc() {
    let (mut vm, lines) = new_vm(2);
    vm.register_module(
        "gc_dep",
        "export const base = 40; export const make = function (x) { return { v: x + base }; };",
    );
    run(
        &mut vm,
        "import { make } from 'gc_dep'; globalThis.make = make; var _m = 0;",
    );
    for i in 0..20usize {
        let src = format!(
            "globalThis.holder = globalThis.make({i}); globalThis.garbage = {{ a: [{i}, {i}] }}; console.log(globalThis.holder.v); var _s = 0;"
        );
        run(&mut vm, &src);
        let out = take(&lines);
        assert_eq!(out, vec![format!("{}", i + 40)], "i={i}");
    }
}

// ---------------------------------------------------------------------------
// 決定論的回帰テスト: 発見されたバグを固定する。
// ---------------------------------------------------------------------------

#[test]
fn regression_symbol_keyed_reference_survives_gc() {
    let (mut vm, lines) = new_vm(4);
    run(
        &mut vm,
        "globalThis.sym = Symbol('s'); globalThis.owner = { }; globalThis.owner[globalThis.sym] = { tag: 4242 }; 0;",
    );
    vm.gc();
    run(
        &mut vm,
        "console.log(globalThis.owner[globalThis.sym].tag); var _s = 0;",
    );
    assert_eq!(take(&lines), vec!["4242"]);
}

#[test]
fn regression_frozen_flags_do_not_leak_across_reused_idx() {
    let (mut vm, lines) = new_vm(4);
    // 一時オブジェクトを freeze してから捨てる。
    run(
        &mut vm,
        "(function () { var o = Object.freeze({ x: 1 }); })(); 0;",
    );
    vm.gc();
    // 複数のプローブを確保すると、そのうち 1 つが回収済み idx を再利用する。
    // 凍結フラグが継承されていれば delete / 代入が失敗する。
    run(
        &mut vm,
        "globalThis.probes = []; for (var i = 0; i < 32; i++) { globalThis.probes.push({ x: 1 }); } var bad = 0; for (var i = 0; i < globalThis.probes.length; i++) { var p = globalThis.probes[i]; p.x = 2; delete p.x; if (typeof p.x !== 'undefined') { bad = bad + 1; } } console.log(bad); 0;",
    );
    assert_eq!(take(&lines), vec!["0"]);
}

#[test]
fn regression_date_value_does_not_leak_across_reused_idx() {
    let (mut vm, lines) = new_vm(4);
    run(
        &mut vm,
        "(function () { var d = new Date(1234567); })(); 0;",
    );
    vm.gc();
    run(
        &mut vm,
        "globalThis.probes = []; for (var i = 0; i < 32; i++) { globalThis.probes.push({}); } var bad = 0; for (var i = 0; i < globalThis.probes.length; i++) { var p = globalThis.probes[i]; p.getTime = Date.prototype.getTime; try { p.getTime(); } catch (e) { continue; } bad = bad + 1; } console.log(bad); 0;",
    );
    assert_eq!(take(&lines), vec!["0"]);
}

/// 到達可能な Date の内部値は GC を跨いで side table から読めなければならない。
#[test]
fn regression_date_value_of_reachable_instance_survives_gc() {
    let (mut vm, lines) = new_vm(4);
    run(&mut vm, "globalThis.d = new Date(1234567); 0;");
    vm.gc();
    run(&mut vm, "console.log(globalThis.d.getTime()); 0;");
    assert_eq!(take(&lines), vec!["1234567"]);
}

/// `Date.prototype.getTime` を取り出して別の this で呼ぶと、receiver が
/// side table (`date_values`) の参照に使われなければならない。Host の
/// フォールバックへ落ちると例外が投げられず、不正な値が採用される。
/// (GC / idx 再利用に依存しない決定論的回帰テスト)
#[test]
fn regression_date_method_extracted_from_prototype_uses_receiver() {
    let (mut vm, lines) = new_vm(4);
    run(
        &mut vm,
        "globalThis.d = new Date(1234567); globalThis.getTime = Date.prototype.getTime; console.log(globalThis.getTime.call(globalThis.d)); 0;",
    );
    assert_eq!(take(&lines), vec!["1234567"]);
}

/// Date メソッドをプレーンオブジェクトへ適用した場合は TypeError になる。
/// 以前は receiver なしで Host へ転送され、console に空行が積まれていた。
#[test]
fn regression_date_method_rejects_non_date_receiver_deterministically() {
    let (mut vm, lines) = new_vm(4);
    run(
        &mut vm,
        "globalThis.plain = {}; var thrown = 0; try { Date.prototype.getTime.call(globalThis.plain); } catch (e) { thrown = 1; } console.log(thrown); 0;",
    );
    assert_eq!(take(&lines), vec!["1"]);
}

#[test]
fn regression_regexp_data_does_not_leak_across_reused_idx() {
    let (mut vm, lines) = new_vm(4);
    run(&mut vm, "(function () { var r = /stale/; })(); 0;");
    let _ = take(&lines);
    vm.gc();
    // String.match は RegExp 判定に reg_exp_data side table を参照する。
    // 回収済み RegExp の idx が再利用されていれば、ただの {} が RegExp 扱いされる。
    run(
        &mut vm,
        "globalThis.probes = []; for (var i = 0; i < 32; i++) { globalThis.probes.push({}); } var bad = 0; for (var i = 0; i < globalThis.probes.length; i++) { if ('stale'.match(globalThis.probes[i]) !== null) { bad = bad + 1; } } console.log(bad); 0;",
    );
    assert_eq!(take(&lines), vec!["0"]);
}

#[test]
fn regression_weakmap_value_keeps_its_key_alive_until_key_dies() {
    let (mut vm, lines) = new_vm(2);
    run(
        &mut vm,
        "globalThis.wm = new WeakMap(); globalThis.key = { id: 7 }; globalThis.wm.set(globalThis.key, { tag: 99 }); var _s = 0;",
    );
    for _ in 0..12 {
        run(&mut vm, "globalThis.noise = { n: 1 }; var _s = 0;");
    }
    run(
        &mut vm,
        "console.log(globalThis.wm.get(globalThis.key).tag); var _s = 0;",
    );
    assert_eq!(take(&lines), vec!["99"]);
}

#[test]
fn regression_finalization_registry_runs_for_dead_target() {
    let (mut vm, lines) = new_vm(3);
    run(
        &mut vm,
        "globalThis.fr = new FinalizationRegistry(function (h) { console.log('cleanup', h); }); (function () { var t = {}; globalThis.fr.register(t, 'held'); })(); var _s = 0;",
    );
    vm.gc();
    // run_source が finalization jobs を消化する。
    vm.run_source("var _flush = 0;").unwrap();
    assert_eq!(take(&lines), vec!["cleanup held"]);
}

// ---------------------------------------------------------------------------
// 既存の GC テスト (起点 2cdf30ab から復元、改名・削除なし)。
// ---------------------------------------------------------------------------

#[test]
fn gc_cycle_closure_env() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function createCycle() {
            let a = {};
            let b = {};
            a.ref = b;
            b.ref = a;
            function closure() { return a; }
            return closure;
        }
        let fn = createCycle();
        fn = null;
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_nested_closure() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function outer() {
            let x = 10;
            function inner() { return x; }
            return inner;
        }
        let f = outer();
        if (f() !== 10) throw "wrong";
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
        if (f() !== 10) throw "wrong after gc";
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_generator_lifecycle() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function* gen() {
            let x = 42;
            yield x;
            return x;
        }
        let g = gen();
        if (g.next().value !== 42) throw "wrong";
        if (g.next().value !== 42) throw "wrong";
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_closure_escape() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function makeCounter() {
            let count = 0;
            return {
                inc: () => ++count,
                get: () => count
            };
        }
        let c = makeCounter();
        c.inc();
        c.inc();
        if (c.get() !== 2) throw "wrong";
        c = null;
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_long_running() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        for (let i = 0; i < 1000; i++) {
            let obj = { value: i };
            let f = () => obj.value;
        }
    "#;
    vm.run_source(src).unwrap();
}


#[test]
fn regression_descriptor_flags_survive_gc() {
    let (mut vm, lines) = new_vm(4);
    run(
        &mut vm,
        "globalThis.o = {}; Object.defineProperty(globalThis.o, 'x', {value: 5, writable: false, enumerable: true, configurable: false}); 0;",
    );
    vm.gc();
    run(
        &mut vm,
        "var d = Object.getOwnPropertyDescriptor(globalThis.o, 'x'); console.log(d.value, d.writable, d.enumerable, d.configurable); 0;",
    );
    assert_eq!(take(&lines), vec!["5 false true false"]);
}

#[test]
fn regression_array_length_descriptor_survives_gc() {
    let (mut vm, lines) = new_vm(4);
    run(
        &mut vm,
        "globalThis.a = [1,2,3]; Object.defineProperty(globalThis.a, 'length', {writable: false}); 0;",
    );
    vm.gc();
    run(
        &mut vm,
        "console.log(Object.getOwnPropertyDescriptor(globalThis.a, 'length').writable); console.log(globalThis.a.length); 0;",
    );
    assert_eq!(take(&lines), vec!["false", "3"]);
}

#[test]
fn regression_iterator_close_survives_low_memory_gc() {
    let (mut vm, lines) = new_vm(2);
    run(
        &mut vm,
        "globalThis.closeCalls = 0;          function makeIter() { var i = 0; var vals = [1,2,3,4]; return { next: function(){ if (i < vals.length) { var v = vals[i++]; return {value:v, done:false}; } return {value:undefined, done:true}; }, return: function(){ globalThis.closeCalls++; return {value:undefined, done:true}; } }; }          var iterable = {}; iterable[Symbol.iterator] = function(){ return makeIter(); };          for (var x of iterable) { if (x === 2) break; }          console.log('closeCalls', globalThis.closeCalls); 0;",
    );
    assert_eq!(take(&lines), vec!["closeCalls 1"]);
}

#[test]
fn regression_destructuring_iterator_close_survives_low_memory_gc() {
    let (mut vm, lines) = new_vm(2);
    run(
        &mut vm,
        "globalThis.closeCalls = 0;          function makeIter() { var i = 0; var vals = [1,2,3,4]; return { next: function(){ if (i < vals.length) { var v = vals[i++]; return {value:v, done:false}; } return {value:undefined, done:true}; }, return: function(){ globalThis.closeCalls++; return {value:undefined, done:true}; } }; }          var iterable = {}; iterable[Symbol.iterator] = function(){ return makeIter(); };          var a; [a] = iterable;          console.log('a', a, 'closeCalls', globalThis.closeCalls); 0;",
    );
    assert_eq!(take(&lines), vec!["a 1 closeCalls 1"]);
}

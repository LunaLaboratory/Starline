// Object / Reflect の記述子・列挙セマンティクス横断回帰テスト。
// writable/enumerable/configurable、freeze/seal/isFrozen/isSealed、
// ownKeys 順序、values/entries/for-in、globalThis、Proxy 連携を網羅する。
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

fn try_run(src: &str) -> (Vec<String>, Result<(), String>) {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    let res = vm.run_source(src);
    drop(vm);
    let out: Vec<String> = lines.borrow().clone();
    (out, res)
}

fn run(src: &str) -> Vec<String> {
    let (out, res) = try_run(src);
    res.unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    out
}

// ---------------------------------------------------------------- descriptors

#[test]
fn object_and_reflect_descriptors_have_identical_shape() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value:1, writable:true, enumerable:false, configurable:true}); \
         const a = Object.getOwnPropertyDescriptor(o, 'x'); \
         const b = Reflect.getOwnPropertyDescriptor(o, 'x'); \
         console.log(a.value, a.writable, a.enumerable, a.configurable); \
         console.log(b.value, b.writable, b.enumerable, b.configurable);",
    );
    assert_eq!(out, vec!["1 true false true", "1 true false true"]);
}

#[test]
fn nonenumerable_is_skipped_by_keys_values_entries_but_not_names_ownkeys() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'hidden', {value:9, enumerable:false}); \
         o.a = 1; o.b = 2; \
         console.log(Object.keys(o).join(',')); \
         console.log(Object.values(o).join(',')); \
         console.log(Object.entries(o).map(function(e){ return e[0]+'='+e[1]; }).join(',')); \
         console.log(Object.getOwnPropertyNames(o).join(',')); \
         console.log(Reflect.ownKeys(o).join(','));",
    );
    assert_eq!(
        out,
        vec!["a,b", "1,2", "a=1,b=2", "hidden,a,b", "hidden,a,b"]
    );
}

#[test]
fn values_and_entries_invoke_getters_and_ignore_inherited_properties() {
    let out = run(
        "let calls = 0; \
         const proto = {inh: 5}; \
         const o = {own: 1}; \
         Object.defineProperty(proto, 'hidden', {value: 99, enumerable: false}); \
         Object.defineProperty(o, 'acc', {get:function(){ calls++; return 7; }, enumerable:true}); \
         Object.setPrototypeOf(o, proto); \
         console.log(Object.keys(o).join(',')); \
         console.log(Object.values(o).join(',')); \
         console.log(Object.entries(o).length, calls); \
         let seen = []; for (const k in o) { seen.push(k); } \
         console.log(seen.join(','));",
    );
    // values と entries がそれぞれ getter を 1 回ずつ起動する (合計 2 回)。
    assert_eq!(out, vec!["own,acc", "1,7", "2 2", "own,acc,inh"]);
}

// ------------------------------------------------------------ freeze / seal

#[test]
fn freeze_and_seal_integrity_flags() {
    let out = run(
        "const o = {a: 1, b: 2}; \
         console.log(Object.isFrozen(o), Object.isSealed(o), Object.isExtensible(o)); \
         const s = Object.seal(o); \
         console.log(s === o, Object.isSealed(o), Object.isFrozen(o), Object.isExtensible(o)); \
         console.log(Object.getOwnPropertyDescriptor(o,'a').writable, Object.getOwnPropertyDescriptor(o,'a').configurable); \
         Object.freeze(o); \
         console.log(Object.isFrozen(o), Object.isSealed(o), Object.getOwnPropertyDescriptor(o,'a').writable);",
    );
    assert_eq!(
        out,
        vec![
            "false false true",
            "true true false false",
            "true false",
            "true true false",
        ]
    );
}

#[test]
fn freeze_handles_primitives_empty_objects_and_accessors() {
    let out = run(
        "console.log(Object.freeze(42) === 42, Object.isFrozen(42)); \
         console.log(Object.seal('x') === 'x', Object.isSealed('x')); \
         console.log(Object.isFrozen(null), Object.isSealed(undefined), Object.isExtensible(1)); \
         console.log(Object.isFrozen({}), Object.isSealed({})); \
         const o = {get x() { return 1; }}; Object.freeze(o); \
         console.log(Object.isFrozen(o), Object.isSealed(o));",
    );
    assert_eq!(
        out,
        vec!["true true", "true true", "true true false", "false false", "true true"]
    );
}

#[test]
fn freeze_makes_array_length_nonwritable_and_frozen() {
    let out = run(
        "const a = [1, 2, 3]; Object.freeze(a); \
         console.log(Object.isFrozen(a), Object.getOwnPropertyDescriptor(a, 'length').writable); \
         const b = [1, 2, 3]; Object.seal(b); \
         console.log(Object.isSealed(b), Object.isFrozen(b), Object.getOwnPropertyDescriptor(b, 'length').writable);",
    );
    assert_eq!(out, vec!["true false", "true false true"]);
}

#[test]
fn freeze_covers_symbol_keyed_properties() {
    let out = run(
        "const s = Symbol('f'); const o = {}; o[s] = 1; o.x = 2; Object.freeze(o); \
         console.log(Object.isFrozen(o)); \
         console.log(Reflect.getOwnPropertyDescriptor(o, s).writable, Reflect.getOwnPropertyDescriptor(o, s).configurable);",
    );
    assert_eq!(out, vec!["true", "false false"]);
}

#[test]
fn reflect_integrity_methods_mirror_object_methods() {
    let out = run(
        "const o = {}; \
         console.log(Reflect.isExtensible(o)); \
         console.log(Reflect.preventExtensions(o), Object.isExtensible(o)); \
         console.log(Object.preventExtensions({}) instanceof Object);",
    );
    assert_eq!(out, vec!["true", "true false", "true"]);
}

// -------------------------------------------------------------- ownKeys order

#[test]
fn own_keys_orders_integer_indices_before_string_keys() {
    let out = run(
        "const o = {}; \
         o.b = 1; o[2] = 2; o.a = 3; o[1] = 4; o['0'] = 5; \
         console.log(Object.getOwnPropertyNames(o).join(',')); \
         console.log(Reflect.ownKeys(o).join(',')); \
         console.log(Object.keys(o).join(','));",
    );
    assert_eq!(out, vec!["0,1,2,b,a", "0,1,2,b,a", "0,1,2,b,a"]);
}

#[test]
fn own_keys_orders_symbols_by_insertion_order() {
    let out = run(
        "const s1 = Symbol('a'); const s2 = Symbol('b'); \
         const o = {}; o[s2] = 1; o[s1] = 2; o.x = 3; \
         const syms = Object.getOwnPropertySymbols(o); \
         console.log(syms.length, syms[0] === s2, syms[1] === s1); \
         const all = Reflect.ownKeys(o); \
         console.log(all.length, all[1] === s2, all[2] === s1, all[3] === s1);",
    );
    // own keys: "x", s2, s1  (文字列キーが先、その後に挿入順のシンボル)
    assert_eq!(out, vec!["2 true true", "3 true true false"]);
}

#[test]
fn sparse_array_keys_skip_holes_in_keys_names_and_values() {
    let out = run(
        "const a = [10, 20, 30]; delete a[1]; \
         console.log(Object.keys(a).join(',')); \
         console.log(Object.getOwnPropertyNames(a).join(',')); \
         console.log(Object.values(a).join(',')); \
         console.log(Object.entries(a).map(function(e){ return e[0]+'='+e[1]; }).join(','));",
    );
    assert_eq!(out, vec!["0,2", "0,2,length", "10,30", "0=10,2=30"]);
}

// ------------------------------------------------------------- coercion rules

#[test]
fn object_static_methods_reject_null_and_undefined() {
    let checks = [
        ("Object.keys(null)", "keys-null"),
        ("Object.values(undefined)", "values-undef"),
        ("Object.entries(null)", "entries-null"),
        ("Object.getOwnPropertyNames(null)", "names-null"),
        ("Object.getOwnPropertySymbols(undefined)", "syms-undef"),
        ("Reflect.ownKeys(null)", "ownkeys-null"),
        ("Object.getOwnPropertyDescriptor(null, 'x')", "gopd-null"),
        ("Reflect.getOwnPropertyDescriptor(undefined, 'x')", "reflect-gopd-undef"),
    ];
    for (expr, label) in checks {
        let src = format!("try {{ {expr}; console.log('no-throw'); }} catch (e) {{ console.log(e.name); }}");
        let (out, res) = try_run(&src);
        res.unwrap_or_else(|e| panic!("{label}: 実行エラー {e}"));
        assert_eq!(out, vec!["TypeError"], "{label} は TypeError を投げるべき");
    }
}

#[test]
fn nonobject_coercion_for_integrity_predicates() {
    let out = run(
        "console.log(Object.isFrozen(1), Object.isSealed(1), Object.isExtensible(1)); \
         console.log(Object.freeze(1), Object.seal(null));",
    );
    // ES2022: Object.isExtensible は非 Object に対して false。
    assert_eq!(out, vec!["true true false", "1 null"]);
}

// ------------------------------------------------------------------- globalThis

#[test]
fn global_this_descriptor_delete_and_enumeration_stay_consistent() {
    let out = run(
        "globalThis.gc_x = 3; \
         const d = Object.getOwnPropertyDescriptor(globalThis, 'gc_x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         console.log(Object.hasOwn(globalThis, 'gc_x')); \
         let inKeys = false, inNames = false, inForIn = false; \
         const k = Object.keys(globalThis); for (let i=0;i<k.length;i++) if (k[i]==='gc_x') inKeys = true; \
         const n = Object.getOwnPropertyNames(globalThis); for (let i=0;i<n.length;i++) if (n[i]==='gc_x') inNames = true; \
         for (const x in globalThis) if (x === 'gc_x') inForIn = true; \
         console.log(inKeys, inNames, inForIn); \
         console.log(delete globalThis.gc_x, Object.hasOwn(globalThis, 'gc_x'));",
    );
    assert_eq!(
        out,
        vec!["3 true true true", "true", "true true true", "true false"]
    );
}

// ----------------------------------------------------------------------- Proxy

#[test]
fn proxy_own_keys_trap_drives_keys_values_entries_and_forin() {
    let out = run(
        "const target = {a: 1, hidden: 2}; \
         const p = new Proxy(target, { \
           ownKeys: function(){ return ['a', 'extra']; }, \
           getOwnPropertyDescriptor: function(t, k){ \
             return {value: t[k], enumerable: true, configurable: true, writable: true}; \
           }, \
           get: function(t, k){ return k === 'extra' ? 42 : t[k]; } \
         }); \
         console.log(Object.keys(p).join(',')); \
         console.log(Object.values(p).join(',')); \
         console.log(Object.entries(p).map(function(e){ return e[0]+'='+e[1]; }).join(',')); \
         let seen = []; for (const k in p) seen.push(k); \
         console.log(seen.join(','));",
    );
    assert_eq!(
        out,
        vec!["a,extra", "1,42", "a=1,extra=42", "a,extra"]
    );
}

#[test]
fn proxy_define_property_and_freeze_respect_traps() {
    let out = run(
        "const target = {a: 1}; \
         let defs = []; \
         const p = new Proxy(target, { \
           defineProperty: function(t, k, d){ defs.push(k); Object.defineProperty(t, k, d); return true; }, \
           getOwnPropertyDescriptor: function(t, k){ return Object.getOwnPropertyDescriptor(t, k); }, \
           ownKeys: function(t){ return Reflect.ownKeys(t); }, \
           getPrototypeOf: function(){ return null; }, \
           preventExtensions: function(t){ Object.preventExtensions(t); return true; } \
         }); \
         console.log(Reflect.defineProperty(p, 'a', {value: 9, configurable: true})); \
         console.log(target.a, defs.join(',')); \
         Object.freeze(p); \
         console.log(Object.isFrozen(target), Object.getOwnPropertyDescriptor(target, 'a').writable);",
    );
    assert_eq!(out, vec!["true", "9 a", "true false"]);
}

#[test]
fn proxy_freeze_throws_when_prevent_extensions_trap_fails() {
    let out = run(
        "const t = {a: 1}; \
         const p = new Proxy(t, {preventExtensions: function(){ return false; }}); \
         try { Object.freeze(p); console.log('no'); } catch (e) { console.log(e.name); } \
         console.log(Object.isExtensible(t)); \
         console.log(Reflect.preventExtensions(p));",
    );
    assert_eq!(out, vec!["TypeError", "true", "false"]);
}

#[test]
fn proxy_own_keys_invariants_reject_duplicate_and_missing_nonconfigurable() {
    let out = run(
        "const frozen = Object.freeze({a: 1}); \
         const missing = new Proxy(frozen, {ownKeys: function(){ return []; }}); \
         try { Reflect.ownKeys(missing); console.log('no'); } catch (e) { console.log(e.name); } \
         const dup = new Proxy({}, {ownKeys: function(){ return ['a', 'a']; }}); \
         try { Reflect.ownKeys(dup); console.log('no'); } catch (e) { console.log(e.name); } \
         const ok = new Proxy({b: 2}, {ownKeys: function(){ return ['b', Symbol.iterator]; }}); \
         console.log(Reflect.ownKeys(ok).length);",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "2"]);
}

#[test]
fn primitive_get_own_property_symbols_returns_empty_array() {
    let out = run(
        "console.log(Object.getOwnPropertySymbols(42).length, Object.getOwnPropertySymbols('x').length); \
         console.log(Object.getOwnPropertySymbols(true).length);",
    );
    assert_eq!(out, vec!["0 0", "0"]);
}

#[test]
fn proxy_get_own_property_descriptor_invariants_are_checked() {
    let out = run(
        "const t = Object.freeze({x: 1}); \
         const bad = new Proxy(t, { getOwnPropertyDescriptor: function(){ \
           return {value: 2, writable: false, enumerable: true, configurable: false}; \
         }}); \
         try { Object.getOwnPropertyDescriptor(bad, 'x'); console.log('no'); } catch (e) { console.log(e.name); } \
         const good = new Proxy({y: 1}, { getOwnPropertyDescriptor: function(o, k){ \
           return {value: 1, writable: true, enumerable: true, configurable: true}; \
         }}); \
         const d = Reflect.getOwnPropertyDescriptor(good, 'y'); \
         console.log(d.value, d.configurable);",
    );
    assert_eq!(out, vec!["TypeError", "1 true"]);
}

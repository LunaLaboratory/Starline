// Object ES2022 残セマンティクスの回帰テスト。
// getOwnPropertyDescriptors / fromEntries / Object() 型強制 /
// prototype・descriptor edge / Proxy ownKeys・descriptor 不変条件。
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
    let out = lines.borrow().clone();
    (out, res)
}

fn run(src: &str) -> Vec<String> {
    let (out, res) = try_run(src);
    res.unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    out
}

// ------------------------------------------- Object.getOwnPropertyDescriptors

#[test]
fn gopd_returns_complete_descriptors_for_data_and_accessor_properties() {
    let out = run(
        "const o = {a: 1}; \
         Object.defineProperty(o, 'b', {value: 2, enumerable: false}); \
         let hits = 0; \
         Object.defineProperty(o, 'c', {get: function(){ hits++; return 3; }, enumerable: true}); \
         const d = Object.getOwnPropertyDescriptors(o); \
         console.log(Object.keys(o).join(','), Object.keys(d).join(',')); \
         console.log(d.a.value, d.a.writable, d.a.enumerable, d.a.configurable); \
         console.log(d.b.value, d.b.enumerable, d.b.configurable); \
         console.log(typeof d.c.get, typeof d.c.set, d.c.enumerable, hits);",
    );
    assert_eq!(
        out,
        vec![
            "a,c a,b,c",
            "1 true true true",
            "2 false false",
            "function undefined true 0",
        ]
    );
}

#[test]
fn gopd_includes_symbol_keys_and_rejects_non_objects() {
    let out = run(
        "const s = Symbol('k'); \
         const o = {a: 1}; o[s] = 2; \
         const d = Object.getOwnPropertyDescriptors(o); \
         console.log(Object.getOwnPropertySymbols(d).length, d[s].value); \
         try { Object.getOwnPropertyDescriptors(1); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.getOwnPropertyDescriptors(null); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.getOwnPropertyDescriptors(undefined); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["1 2", "TypeError", "TypeError", "TypeError"]);
}

#[test]
fn gopd_routes_through_proxy_own_keys_and_descriptor_traps() {
    let out = run(
        "const t = {a: 1}; \
         let own = 0, desc = 0; \
         const p = new Proxy(t, { \
           ownKeys: function(){ own++; return ['a']; }, \
           getOwnPropertyDescriptor: function(t, k){ desc++; \
             return {value: t[k], writable: true, enumerable: true, configurable: true}; } \
         }); \
         const d = Object.getOwnPropertyDescriptors(p); \
         console.log(own, desc, Object.keys(d).join(','), d.a.value);",
    );
    assert_eq!(out, vec!["1 1 a 1"]);
}

// --------------------------------------------------------- Object.fromEntries

#[test]
fn from_entries_builds_object_with_last_duplicate_win() {
    let out = run(
        "const o = Object.fromEntries([['a', 1], ['b', 2], ['a', 3]]); \
         console.log(Object.keys(o).join(','), o.a, o.b); \
         console.log(Object.keys(Object.fromEntries([[1, 'x'], [0, 'y']])).join(','));",
    );
    assert_eq!(out, vec!["a,b 3 2", "0,1"]);
}

#[test]
fn from_entries_accepts_symbol_keys_maps_and_getter_entries() {
    let out = run(
        "const s = Symbol('s'); \
         const o = Object.fromEntries([[s, 42], ['x', 1]]); \
         console.log(o[s], Object.getOwnPropertySymbols(o).length, Object.keys(o).join(',')); \
         const m = new Map([['m', 7]]); \
         console.log(Object.fromEntries(m).m); \
         const e = {0: 'g', 1: 1}; \
         Object.defineProperty(e, '1', {get: function(){ return 9; }, configurable: true}); \
         console.log(Object.fromEntries([e]).g);",
    );
    assert_eq!(out, vec!["42 1 x", "7", "9"]);
}

#[test]
fn from_entries_rejects_primitives_non_iterables_and_non_object_entries() {
    let out = run(
        "try { Object.fromEntries(1); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.fromEntries({}); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.fromEntries(['ab']); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.fromEntries([null]); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError", "TypeError"]);
}

#[test]
fn from_entries_uses_create_data_property_not_set_for_proto_key() {
    let out = run(
        "const o = Object.fromEntries([['__proto__', 5]]); \
         console.log(Object.getPrototypeOf(o) === Object.prototype, o.__proto__);",
    );
    assert_eq!(out, vec!["true 5"]);
}

#[test]
fn from_entries_reads_through_proxy_get_trap() {
    let out = run(
        "const t = ['k', 11]; \
         const p = new Proxy(t, { get: function(t, k){ \
           return k === '1' ? 99 : t[k]; } }); \
         const o = Object.fromEntries([p]); \
         console.log(o.k);",
    );
    assert_eq!(out, vec!["99"]);
}

// --------------------------------------------------------- Object constructor

#[test]
fn object_ctor_nullish_and_identity_cases() {
    let out = run(
        "const a = Object(undefined), b = Object(null); \
         console.log(typeof a, typeof b, Object.getPrototypeOf(a) === Object.prototype); \
         console.log(Object.getPrototypeOf(b) === Object.prototype); \
         const o = {x: 1}; \
         console.log(Object(o) === o, new Object(o) === o);",
    );
    assert_eq!(out, vec!["object object true", "true", "true true"]);
}

#[test]
fn object_ctor_wraps_primitives_with_correct_prototypes() {
    let out = run(
        "const n = Object(3), s = Object('ab'), bo = Object(true); \
         console.log(typeof n, n.valueOf(), String(n), Object.prototype.toString.call(n)); \
         console.log(s.length, s[0], String(s), Object.prototype.toString.call(s)); \
         console.log(bo.valueOf(), Object.prototype.toString.call(bo));",
    );
    assert_eq!(
        out,
        vec![
            "object 3 3 [object Number]",
            "2 a ab [object String]",
            "true [object Boolean]",
        ]
    );
}

#[test]
fn object_ctor_wraps_symbol_and_bigint() {
    let out = run(
        "const sy = Object(Symbol('x')), bi = Object(1n); \
         console.log(String(sy.valueOf()), Object.prototype.toString.call(sy)); \
         console.log(bi.valueOf(), Object.prototype.toString.call(bi));",
    );
    assert_eq!(out, vec!["Symbol(x) [object Symbol]", "1 [object BigInt]"]);
}

#[test]
fn object_ctor_wrapper_supports_arithmetic_and_property_extension() {
    let out = run(
        "const n = Object(2); n.extra = 'ok'; \
         console.log(n + 3, n.extra); \
         const s = Object('hi'); console.log(s + '!', s.extra = 'x', s.extra);",
    );
    assert_eq!(out, vec!["5 ok", "hi! x x"]);
}

// ----------------------------------------- prototype / descriptor edge cases

#[test]
fn object_static_methods_are_non_enumerable() {
    let out = run(
        "console.log(Object.keys(Object).length, Object.getOwnPropertyNames(Object).length); \
         console.log(Object.getOwnPropertyDescriptor(Object, 'fromEntries').enumerable);",
    );
    assert_eq!(out, vec!["0 25", "false"]);
}

#[test]
fn define_property_validates_descriptor_shape_and_getter_callability() {
    let out = run(
        "const o = {}; \
         try { Object.defineProperty(o, 'a', 1); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.defineProperty(o, 'a', {value: 1, get: function(){}}); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.defineProperty(o, 'a', {get: 3}); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Reflect.defineProperty(o, 'b', {get: 3}); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError", "TypeError"]);
}

#[test]
fn define_properties_covers_symbols_and_non_enumerable_descriptors() {
    let out = run(
        "const s = Symbol('s'); \
         const props = {}; \
         Object.defineProperty(props, 'hidden', {value: {value: 7}, enumerable: false}); \
         Object.defineProperty(props, s, {value: {value: 8}, enumerable: true}); \
         const o = Object.defineProperties({}, props); \
         console.log(o.hidden, o[s], Object.keys(o).join(',')); \
         try { Object.defineProperties({}, undefined); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["undefined 8 ", "TypeError"]);
}

#[test]
fn object_descriptor_methods_coerce_primitives_while_reflect_rejects_them() {
    let out = run(
        "console.log(Object.getOwnPropertyDescriptor('ab', 0).value); \
         console.log(Object.getOwnPropertyDescriptor('ab', 'length').value); \
         console.log(Object.getPrototypeOf(3) === Number.prototype); \
         console.log(Object.isExtensible(1)); \
         console.log(Object.preventExtensions(1)); \
         try { Reflect.getOwnPropertyDescriptor(1, 'x'); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Reflect.getPrototypeOf(1); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Reflect.isExtensible(1); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(
        out,
        vec!["a", "2", "true", "false", "1", "TypeError", "TypeError", "TypeError"]
    );
}

// -------------------------------------- Proxy ownKeys / descriptor invariants

#[test]
fn proxy_descriptor_cannot_hide_or_invent_non_configurable_state() {
    let out = run(
        "const t = {}; Object.defineProperty(t, 'x', {value: 1, configurable: false}); \
         const p1 = new Proxy(t, {getOwnPropertyDescriptor: function(){ return undefined; }}); \
         try { Object.getOwnPropertyDescriptor(p1, 'x'); console.log('no'); } catch (e) { console.log(e.name); } \
         const c = {y: 2}; \
         const p2 = new Proxy(c, {getOwnPropertyDescriptor: function(){ \
           return {value: 2, writable: true, enumerable: true, configurable: false}; }}); \
         try { Object.getOwnPropertyDescriptor(p2, 'y'); console.log('no'); } catch (e) { console.log(e.name); } \
         const p3 = new Proxy({}, {getOwnPropertyDescriptor: function(){ \
           return {value: 5}; }}); \
         try { Object.getOwnPropertyDescriptor(p3, 'z'); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

#[test]
fn proxy_partial_descriptor_is_completed_by_get_own_property_descriptors() {
    let out = run(
        "const t = {}; \
         Object.defineProperty(t, 'x', {value: 4, writable: false, enumerable: true, configurable: false}); \
         const p = new Proxy(t, {getOwnPropertyDescriptor: function(){ \
           return {value: 4, enumerable: true}; }}); \
         const d = Object.getOwnPropertyDescriptors(p).x; \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         const p2 = new Proxy({}, {getOwnPropertyDescriptor: function(){ \
           return {value: 4, enumerable: true}; }}); \
         try { Object.getOwnPropertyDescriptor(p2, 'x'); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["4 false true false", "TypeError"]);
}

#[test]
fn proxy_own_keys_invariants_are_enforced_by_object_static_methods() {
    let out = run(
        "const t = {a: 1}; Object.defineProperty(t, 'a', {configurable: false}); \
         const p1 = new Proxy(t, {ownKeys: function(){ return ['b']; }}); \
         try { Object.getOwnPropertyDescriptors(p1); console.log('no'); } catch (e) { console.log(e.name); } \
         const p2 = new Proxy(t, {ownKeys: function(){ return ['a', 'a']; }}); \
         try { Object.keys(p2); console.log('no'); } catch (e) { console.log(e.name); } \
         Object.preventExtensions(t); \
         const p3 = new Proxy(t, {ownKeys: function(){ return ['a', 'extra']; }}); \
         try { Object.getOwnPropertyDescriptors(p3); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

// Object.create / per-instance [[Prototype]] / getPrototypeOf・setPrototypeOf /
// 循環ガード / Proxy 連携の横断回帰テスト。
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

// ---------------------------------------------------------------- Object.create

#[test]
fn object_create_with_null_proto_has_no_inherited_members() {
    let out = run(
        "const o = Object.create(null); \
         o.x = 3; \
         console.log(Object.getPrototypeOf(o) === null); \
         console.log(o.x, o.toString); \
         console.log(Object.keys(o).join(','));",
    );
    assert_eq!(out, vec!["true", "3 undefined", "x"]);
}

#[test]
fn object_create_inherits_and_tracks_live_proto_changes() {
    let out = run(
        "const a = {x: 1}; const b = {x: 2}; \
         const o = Object.create(a); \
         console.log(Object.getPrototypeOf(o) === a, o.x); \
         a.x = 9; console.log(o.x); \
         Object.setPrototypeOf(o, b); \
         console.log(Object.getPrototypeOf(o) === b, o.x); \
         console.log(a.x, b.x);",
    );
    assert_eq!(out, vec!["true 1", "9", "true 2", "9 2"]);
}

#[test]
fn object_create_with_properties_defines_data_and_accessor_descriptors() {
    let out = run(
        "const props = { \
           a: {value: 1, writable: true, enumerable: true, configurable: true}, \
           b: {value: 2, enumerable: false}, \
           c: {get: function(){ return this.a + 10; }, enumerable: true, configurable: true} \
         }; \
         const o = Object.create(null, props); \
         console.log(o.a, o.c); \
         console.log(Object.keys(o).join(',')); \
         const d = Object.getOwnPropertyDescriptor(o, 'b'); \
         console.log(d.value, d.enumerable, d.configurable);",
    );
    assert_eq!(out, vec!["1 11", "a,c", "2 false false"]);
}

#[test]
fn object_create_copies_symbol_keyed_descriptors() {
    let out = run(
        "const s = Symbol('s'); const t = Symbol('t'); \
         const props = {}; \
         props[s] = {value: 7, enumerable: true, configurable: true}; \
         props[t] = {value: 8, enumerable: false}; \
         const o = Object.create(null, props); \
         console.log(o[s], o[t]); \
         console.log(Object.getOwnPropertySymbols(o).length);",
    );
    assert_eq!(out, vec!["7 8", "2"]);
}

#[test]
fn object_create_rejects_invalid_arguments() {
    let out = run(
        "function check(f){ try { f(); console.log('no'); } catch (e) { console.log(e.name); } } \
         check(function(){ Object.create(1); }); \
         check(function(){ Object.create('x'); }); \
         check(function(){ Object.create({}, 5); }); \
         check(function(){ Object.create(null, null); });",
    );
    assert_eq!(
        out,
        vec!["TypeError", "TypeError", "TypeError", "TypeError"]
    );
}

// --------------------------------------------------- get/setPrototypeOf contract

#[test]
fn get_and_set_prototype_of_return_contract() {
    let out = run(
        "const o = {}; const p = {}; \
         console.log(Object.setPrototypeOf(o, p) === o); \
         console.log(Reflect.setPrototypeOf(o, null) === true); \
         console.log(Object.getPrototypeOf(o) === null, Reflect.getPrototypeOf(o) === null); \
         let name = ''; try { Object.setPrototypeOf(o, 1); } catch (e) { name = e.name; } \
         let rname = ''; try { Reflect.setPrototypeOf(o, 1); } catch (e) { rname = e.name; } \
         console.log(name, rname);",
    );
    // ES2022: Reflect.setPrototypeOf も不正な proto に対して TypeError を投げる。
    assert_eq!(out, vec!["true", "true", "true true", "TypeError TypeError"]);
}

#[test]
fn set_prototype_of_keeps_instances_independent() {
    let out = run(
        "const a = {tag: 'a'}; const b = {tag: 'b'}; \
         const x = Object.create(a); const y = Object.create(a); \
         Object.setPrototypeOf(x, b); \
         console.log(x.tag, y.tag, a.tag, b.tag); \
         console.log(Object.getPrototypeOf(y) === a);",
    );
    assert_eq!(out, vec!["b a a b", "true"]);
}

#[test]
fn prototype_changes_work_on_arrays_and_functions() {
    let out = run(
        "const p = {magic: 42}; \
         const a = [1, 2]; \
         Reflect.setPrototypeOf(a, p); \
         console.log(Object.getPrototypeOf(a) === p, a.magic, 'magic' in a, 'length' in a); \
         function F() {} \
         const sp = {staticX: 7}; \
         Object.setPrototypeOf(F, sp); \
         console.log(F.staticX, Object.getPrototypeOf(F) === sp);",
    );
    assert_eq!(
        out,
        vec!["true 42 true true", "7 true"]
    );
}

#[test]
fn array_instanceof_follows_replaced_prototype() {
    let out = run(
        "function P(){} const proto = P.prototype; proto.magic = 5; \
         const a = []; Object.setPrototypeOf(a, proto); \
         console.log(a instanceof P, a.magic, Object.getPrototypeOf(a) === proto);",
    );
    assert_eq!(out, vec!["true 5 true"]);
}

// ------------------------------------------------------------------ cycle guards

#[test]
fn cycle_guard_rejects_direct_and_indirect_cycles() {
    let out = run(
        "const a = {}; const b = {}; \
         console.log(Reflect.setPrototypeOf(a, b)); \
         console.log(Reflect.setPrototypeOf(b, a)); \
         console.log(Object.getPrototypeOf(a) === b); \
         let name = ''; try { Object.setPrototypeOf(a, a); } catch (e) { name = e.name; } \
         console.log(name); \
         const x = Object.create(a); \
         console.log(Reflect.setPrototypeOf(a, x)); \
         console.log(x.missing);",
    );
    assert_eq!(
        out,
        vec!["true", "false", "true", "TypeError", "false", "undefined"]
    );
}

#[test]
fn cycle_guard_prevents_self_prototype_through_object_create_chain() {
    let out = run(
        "const a = Object.create(null); const b = Object.create(a); \
         console.log(Reflect.setPrototypeOf(a, b)); \
         console.log(Object.getPrototypeOf(a) === null); \
         b.v = 3; console.log(b.v);",
    );
    assert_eq!(out, vec!["false", "true", "3"]);
}

// ------------------------------------------------------------------ Proxy support

#[test]
fn proxy_prototype_traps_are_invoked() {
    let out = run(
        "const t = {}; const hits = []; \
         const h = { \
           getPrototypeOf: function(target){ hits.push('g'); return null; }, \
           setPrototypeOf: function(target, proto){ hits.push('s'); return true; } \
         }; \
         const p = new Proxy(t, h); \
         console.log(Object.getPrototypeOf(p) === null); \
         console.log(Reflect.setPrototypeOf(p, {}) === true); \
         console.log(hits.join(','));",
    );
    assert_eq!(out, vec!["true", "true", "g,s"]);
}

#[test]
fn proxy_prototype_trap_invariants_are_enforced() {
    let out = run(
        "const t = {}; \
         const p = new Proxy(t, { getPrototypeOf: function(){ return {}; } }); \
         Object.preventExtensions(t); \
         let n1 = ''; try { Object.getPrototypeOf(p); } catch (e) { n1 = e.name; } \
         console.log(n1); \
         const q = new Proxy(t, { setPrototypeOf: function(){ return true; } }); \
         let n2 = ''; try { Object.setPrototypeOf(q, {}); } catch (e) { n2 = e.name; } \
         console.log(n2);",
    );
    assert_eq!(out, vec!["TypeError", "TypeError"]);
}

#[test]
fn object_create_uses_proxy_as_prototype_and_properties_source() {
    let out = run(
        "const target = {}; \
         const ph = { get: function(t, k){ if (k === 'via') return 99; return undefined; } }; \
         const pp = new Proxy(target, ph); \
         const o = Object.create(pp); \
         console.log(Object.getPrototypeOf(o) === pp, o.via, o.absent); \
         const src = new Proxy({x: {value: 4, enumerable: true, configurable: true}}, {}); \
         const o2 = Object.create(null, src); \
         console.log(Object.keys(o2).join(','), o2.x);",
    );
    assert_eq!(out, vec!["true 99 undefined", "x 4"]);
}

#[test]
fn object_create_accessors_use_created_object_as_receiver() {
    let out = run(
        "let setterThis = ''; \
         const props = { \
           v: {value: 4, writable: true, enumerable: true, configurable: true}, \
           acc: { \
             get: function(){ return this.v * 2; }, \
             set: function(x){ setterThis = (this === o) ? 'self' : 'other'; this.v = x; }, \
             enumerable: true, configurable: true \
           } \
         }; \
         const o = Object.create(null, props); \
         console.log(o.acc); \
         o.acc = 10; \
         console.log(o.v, o.acc, setterThis);",
    );
    assert_eq!(out, vec!["8", "10 20 self"]);
}

#[test]
fn set_prototype_of_on_nonextensible_object_returns_false() {
    let out = run(
        "const o = {}; Object.preventExtensions(o); \
         console.log(Reflect.setPrototypeOf(o, {}) === false); \
         let n = ''; try { Object.setPrototypeOf(o, {}); } catch (e) { n = e.name; } \
         console.log(n, Object.getPrototypeOf(o) === Object.prototype);",
    );
    assert_eq!(out, vec!["true", "TypeError true"]);
}

#[test]
fn prototype_chain_through_symbol_keys_is_protected_from_cycles() {
    let out = run(
        "const s = Symbol('s'); const a = {}; a[s] = 1; \
         const b = Object.create(a); const c = Object.create(b); \
         console.log(c[s]); \
         console.log(Reflect.setPrototypeOf(a, c)); \
         console.log(c[s]);",
    );
    assert_eq!(out, vec!["1", "false", "1"]);
}

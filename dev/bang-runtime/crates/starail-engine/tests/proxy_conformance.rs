// ES Proxy 不変条件の網羅テスト (proxy-conformance2)。
// get / set / has / delete / ownKeys / descriptor、function / array target、
// newTarget / prototype、Reflect.apply / construct、Function.bind、revoked proxy。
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
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn proxy_get_set_invariants_on_function_and_array_targets() {
    let out = run(
        "function f(a, b) { return a + b; } \
         const fget = new Proxy(f, { get() { return 3; } }); \
         try { fget.length; console.log('no'); } catch (e) { console.log(e.name); } \
         const fget2 = new Proxy(f, { get() { return 2; } }); \
         console.log(fget2.length); \
         const fset = new Proxy(f, { set() { return true; } }); \
         try { fset.length = 9; console.log('no'); } catch (e) { console.log(e.name); } \
         const a = [10, 20]; \
         Object.defineProperty(a, '0', { value: 10, writable: false, configurable: false }); \
         const aget = new Proxy(a, { get() { return 99; } }); \
         try { console.log(aget[0]); } catch (e) { console.log(e.name); } \
         const aset = new Proxy(a, { set() { return true; } }); \
         try { aset[0] = 99; console.log('no'); } catch (e) { console.log(e.name); } \
         const aset2 = new Proxy(a, { set() { return true; } }); \
         aset2[0] = 10; console.log('array-set-ok');",
    );
    // Function.length は {writable:true, enumerable:false, configurable:true} なので、
    // Proxy の get/set trap は length に対して自由に振る舞える (ES2022)。
    assert_eq!(
        out,
        vec!["no", "2", "no", "TypeError", "TypeError", "array-set-ok"]
    );
}

#[test]
fn proxy_ownkeys_has_delete_descriptor_invariants_on_array_target() {
    let out = run(
        "const a = [10, 20]; \
         Object.defineProperty(a, '0', { value: 10, writable: false, configurable: false }); \
         const k = new Proxy(a, { ownKeys() { return ['1', 'length']; } }); \
         try { Reflect.ownKeys(k); console.log('no'); } catch (e) { console.log(e.name); } \
         const k2 = new Proxy(a, { ownKeys() { return ['0', '1', 'length']; } }); \
         console.log(Reflect.ownKeys(k2).join(',')); \
         const h = new Proxy(a, { has() { return false; } }); \
         try { console.log('0' in h); } catch (e) { console.log(e.name); } \
         const d = new Proxy(a, { deleteProperty() { return true; } }); \
         try { console.log(delete d[0]); } catch (e) { console.log(e.name); } \
         const g = new Proxy(a, { getOwnPropertyDescriptor() { \
           return { value: 99, writable: false, enumerable: true, configurable: false }; \
         } }); \
         try { Object.getOwnPropertyDescriptor(g, '0'); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(
        out,
        vec!["TypeError", "0,1,length", "TypeError", "TypeError", "TypeError"]
    );
}

#[test]
fn proxy_get_own_property_descriptor_trap_normalizes_descriptor() {
    let out = run(
        "const t = {}; \
         Object.defineProperty(t, 'x', { value: 1, writable: false, configurable: false }); \
         const p1 = new Proxy(t, { getOwnPropertyDescriptor() { \
           return { value: 1, writable: false, enumerable: true, configurable: 1 }; \
         } }); \
         try { Object.getOwnPropertyDescriptor(p1, 'x'); console.log('no'); } catch (e) { console.log(e.name); } \
         const p2 = new Proxy(t, { getOwnPropertyDescriptor() { \
           return { value: 1, writable: 'yes', enumerable: true, configurable: false }; \
         } }); \
         try { Object.getOwnPropertyDescriptor(p2, 'x'); console.log('no'); } catch (e) { console.log(e.name); } \
         const mix = new Proxy({}, { getOwnPropertyDescriptor() { \
           return { value: 1, get() { return 1; }, configurable: true }; \
         } }); \
         try { Object.getOwnPropertyDescriptor(mix, 'x'); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

#[test]
fn proxy_revoked_throws_catchable_type_error_for_every_internal_method() {
    let out = run(
        "const r = Proxy.revocable(function(){}, {}); \
         r.revoke(); \
         try { r.proxy.x; console.log('no'); } catch (e) { console.log('get', e.name); } \
         try { r.proxy.x = 1; console.log('no'); } catch (e) { console.log('set', e.name); } \
         try { 'x' in r.proxy; console.log('no'); } catch (e) { console.log('has', e.name); } \
         try { delete r.proxy.x; console.log('no'); } catch (e) { console.log('delete', e.name); } \
         try { Reflect.ownKeys(r.proxy); console.log('no'); } catch (e) { console.log('ownKeys', e.name); } \
         try { Object.getOwnPropertyDescriptor(r.proxy, 'x'); console.log('no'); } catch (e) { console.log('getOwnPropertyDescriptor', e.name); } \
         try { Object.defineProperty(r.proxy, 'x', {value: 1}); console.log('no'); } catch (e) { console.log('defineProperty', e.name); } \
         try { Object.getPrototypeOf(r.proxy); console.log('no'); } catch (e) { console.log('getPrototypeOf', e.name); } \
         try { Object.setPrototypeOf(r.proxy, null); console.log('no'); } catch (e) { console.log('setPrototypeOf', e.name); } \
         try { Object.isExtensible(r.proxy); console.log('no'); } catch (e) { console.log('isExtensible', e.name); } \
         try { Object.preventExtensions(r.proxy); console.log('no'); } catch (e) { console.log('preventExtensions', e.name); } \
         try { r.proxy(); console.log('no'); } catch (e) { console.log('call', e.name); } \
         try { new r.proxy(); console.log('no'); } catch (e) { console.log('construct', e.name); } \
         try { Reflect.apply(r.proxy, null, []); console.log('no'); } catch (e) { console.log('Reflect.apply', e.name); } \
         try { Reflect.construct(r.proxy, []); console.log('no'); } catch (e) { console.log('Reflect.construct', e.name); } \
         try { r.revoke(); console.log('revoke-idempotent'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(
        out,
        vec![
            "get TypeError",
            "set TypeError",
            "has TypeError",
            "delete TypeError",
            "ownKeys TypeError",
            "getOwnPropertyDescriptor TypeError",
            "defineProperty TypeError",
            "getPrototypeOf TypeError",
            "setPrototypeOf TypeError",
            "isExtensible TypeError",
            "preventExtensions TypeError",
            "call TypeError",
            "construct TypeError",
            "Reflect.apply TypeError",
            "Reflect.construct TypeError",
            "revoke-idempotent",
        ]
    );
}

#[test]
fn proxy_newtarget_prototype_and_reflect_construct() {
    let out = run(
        "function A(x) { this.x = x; this.ntOk = new.target === nt; } \
         const proto = { mark: 1 }; \
         const nt = function N() {}; \
         nt.prototype = proto; \
         const p = new Proxy(A, {}); \
         const inst = Reflect.construct(p, [5], nt); \
         console.log(inst.x, inst.ntOk, Object.getPrototypeOf(inst) === proto); \
         console.log(new p() instanceof A); \
         const r = Proxy.revocable(function N(){}, {}); \
         const rnt = r.proxy; r.revoke(); \
         try { Reflect.construct(A, [], rnt); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["5 true true", "true", "TypeError"]);
}

#[test]
fn proxy_construct_trap_prototype_invariant_and_new_target() {
    let out = run(
        "function F() {} \
         const other = {}; \
         const p = new Proxy(F, { construct(t, args, nt) { \
           return { nt: nt === p, args: args.join(',') }; \
         } }); \
         const inst = new p(1, 2); \
         console.log(inst.nt, inst.args); \
         Object.defineProperty(F, 'prototype', { writable: false, configurable: false }); \
         const bad = new Proxy(F, { construct() { return other; } }); \
         try { new bad(); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["true 1,2", "TypeError"]);
}

#[test]
fn proxy_reflect_apply_and_function_bind_route_through_apply_trap() {
    let out = run(
        "function f(a, b) { return this.tag + ':' + (a + b); } \
         const o = { tag: 'O' }; \
         console.log(Reflect.apply(f, o, [2, 3])); \
         const p = new Proxy(f, { \
           apply(t, thisArg, args) { return 'trap:' + thisArg.tag + ':' + args.join(','); } \
         }); \
         console.log(Reflect.apply(p, o, [4, 5])); \
         const bf = p.bind(o, 7); \
         console.log(bf(8)); \
         console.log(new bf() instanceof Object); \
         try { Reflect.apply({}, o, []); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(
        out,
        vec!["O:5", "trap:O:4,5", "trap:O:7,8", "true", "TypeError"]
    );
}

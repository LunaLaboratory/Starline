// ES2022 Proxy 残作業の適合性テスト (proxy-remaining-conformance)。
// callable target、ToPropertyDescriptor 検証、ownKeys 順序/一意性、
// defineProperty trap の false、非拡張 target の proto 不変条件、revocation。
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

/// Proxy の callability は target に依存する (ES2022 IsCallable)。
#[test]
fn callable_target_determines_typeof_and_callability() {
    let out = run(
        "function f() { return 7; } \
         const pf = new Proxy(f, {}); \
         const po = new Proxy({}, {}); \
         console.log(typeof pf, typeof po); \
         console.log(pf()); \
         try { po(); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Reflect.apply(po, null, []); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Reflect.construct(po, []); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(
        out,
        vec!["function object", "7", "TypeError", "TypeError", "TypeError"]
    );
}

/// getOwnPropertyDescriptor trap が返すディスクリプタも ToPropertyDescriptor で検証され、
/// get / set は callable または undefined でなければならない。
#[test]
fn get_own_property_descriptor_trap_validates_accessor_callability() {
    let out = run(
        "const p1 = new Proxy({}, { getOwnPropertyDescriptor() { \
           return { get: 1, configurable: true }; } }); \
         try { Object.getOwnPropertyDescriptor(p1, 'x'); console.log('no'); } \
         catch (e) { console.log(e.name); } \
         const p2 = new Proxy({}, { getOwnPropertyDescriptor() { \
           return { set: 1, configurable: true }; } }); \
         try { Object.getOwnPropertyDescriptor(p2, 'x'); console.log('no'); } \
         catch (e) { console.log(e.name); } \
         function g() { return 1; } \
         const p3 = new Proxy({}, { getOwnPropertyDescriptor() { \
           return { get: g, set: undefined, configurable: true }; } }); \
         console.log(typeof Object.getOwnPropertyDescriptor(p3, 'x'));",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "object"]);
}

/// ownKeys trap の結果順は保持され、重複 (Symbol を含む) は TypeError。
#[test]
fn own_keys_trap_preserves_order_and_rejects_duplicate_symbols() {
    let out = run(
        "const ok = new Proxy({}, { ownKeys() { return ['b', '2', 'a', '1']; } }); \
         console.log(Reflect.ownKeys(ok).join(',')); \
         const s = Symbol('s'); \
         const dup = new Proxy({}, { ownKeys() { return [s, s]; } }); \
         try { Reflect.ownKeys(dup); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["b,2,a,1", "TypeError"]);
}

/// defineProperty trap が false を返したら Reflect は false、Object は TypeError。
#[test]
fn define_property_trap_false_is_respected() {
    let out = run(
        "const p = new Proxy({}, { defineProperty() { return false; } }); \
         console.log(Reflect.defineProperty(p, 'x', { value: 1 })); \
         try { Object.defineProperty(p, 'y', { value: 2 }); console.log('no'); } \
         catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["false", "TypeError"]);
}

/// 非拡張 target でも現在の [[Prototype]] と同じ値なら trap は成功できる。
#[test]
fn non_extensible_prototype_invariants_allow_identical_proto() {
    let out = run(
        "const t = {}; const proto = Object.getPrototypeOf(t); \
         Object.preventExtensions(t); \
         const p = new Proxy(t, { \
           getPrototypeOf() { return proto; }, \
           setPrototypeOf() { return true; } \
         }); \
         console.log(Object.getPrototypeOf(p) === proto); \
         console.log(Reflect.setPrototypeOf(p, proto));",
    );
    assert_eq!(out, vec!["true", "true"]);
}

/// revocable な callable proxy は revoke 後も typeof は function のまま、
/// 呼び出しでは catch 可能な TypeError になる。
#[test]
fn revoked_callable_proxy_keeps_typeof_and_throws_on_call() {
    let out = run(
        "const r = Proxy.revocable(function () {}, {}); \
         console.log(typeof r.proxy); \
         r.revoke(); \
         console.log(typeof r.proxy); \
         try { r.proxy(); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["function", "function", "TypeError"]);
}

/// instanceof は Proxy の [[GetPrototypeOf]] / [[Get]] を通し、revocation では TypeError。
#[test]
fn instanceof_routes_through_proxy_and_revocation() {
    let out = run(
        "function F() {} \
         const p = new Proxy(F, {}); \
         const inst = new p(); \
         console.log(inst instanceof p, inst instanceof F); \
         const r = Proxy.revocable(function () {}, {}); \
         r.revoke(); \
         try { inst instanceof r.proxy; console.log('no'); } catch (e) { console.log(e.name); } \
         try { r.proxy instanceof Object; console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.keys(r.proxy); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["true true", "TypeError", "TypeError", "TypeError"]);
}

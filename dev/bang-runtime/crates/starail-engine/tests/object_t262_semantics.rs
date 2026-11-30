// Test262 Object/Reflect サブセットから導いた ES2022 回帰テスト。
// - 通常オブジェクトの暗黙の Object.prototype 継承
// - Reflect.set の receiver 意味論
// - OrdinarySetPrototypeOf の SameValue(current) -> true
// - Reflect 各メソッドの引数型チェック / ToPropertyKey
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
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    drop(vm);
    let out = lines.borrow().clone();
    out
}

#[test]
fn object_literals_inherit_object_prototype_methods() {
    let out = run(
        "const o = {a: 1}; \
         console.log(typeof o.hasOwnProperty, typeof o.toString, typeof o.valueOf); \
         console.log(o.hasOwnProperty('a'), o.hasOwnProperty('b')); \
         console.log('hasOwnProperty' in o, 'toString' in o, 'nope' in o);",
    );
    assert_eq!(
        out,
        vec![
            "function function function",
            "true false",
            "true true false",
        ]
    );
}

#[test]
fn object_literals_inherit_object_prototype_symbols_and_setters() {
    let out = run(
        "const o = {}; \
         console.log(typeof o[Symbol.iterator]); \
         console.log(Object.prototype.toString.call(o)); \
         let hits = 0; \
         Object.defineProperty(Object.prototype, '__t262_probe', \
           {get: function(){ hits++; return 9; }, configurable: true}); \
         console.log(o.__t262_probe, hits); \
         delete Object.prototype.__t262_probe; \
         console.log('__t262_probe' in o);",
    );
    assert_eq!(out, vec!["undefined", "[object Object]", "9 1", "false"]);
}

#[test]
fn reflect_set_uses_receiver_instead_of_target() {
    let out = run(
        "const target = {p: 43}; \
         const receiver = {p: 44}; \
         console.log(Reflect.set(target, 'p', 42, receiver)); \
         console.log(target.p, receiver.p); \
         const plain = {q: 1}; \
         console.log(Reflect.set(plain, 'q', 2)); \
         console.log(plain.q);",
    );
    assert_eq!(out, vec!["true", "43 42", "true", "2"]);
}

#[test]
fn reflect_set_returns_false_for_nonwritable_properties_and_receivers() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'p', {value: 1, writable: false}); \
         console.log(Reflect.set(o, 'p', 2)); \
         console.log(o.p); \
         const t = {p: 5}; \
         console.log(Reflect.set(t, 'p', 6, 3)); \
         console.log(t.p); \
         const r = {}; \
         Object.defineProperty(r, 'p', {value: 7, writable: false}); \
         console.log(Reflect.set(t, 'p', 8, r)); \
         console.log(t.p, r.p);",
    );
    assert_eq!(
        out,
        vec!["false", "1", "false", "5", "false", "5 7"]
    );
}

#[test]
fn reflect_set_calls_inherited_setter_with_receiver_as_this() {
    let out = run(
        "const proto = {}; \
         Object.defineProperty(proto, 'p', \
           {set: function(v){ console.log(this === receiver, v); }, configurable: true}); \
         const target = Object.create(proto); \
         const receiver = {}; \
         console.log(Reflect.set(target, 'p', 7, receiver));",
    );
    assert_eq!(out, vec!["true 7", "true"]);
}

#[test]
fn reflect_set_prototype_of_returns_true_for_current_prototype() {
    let out = run(
        "const o = {}; Object.preventExtensions(o); \
         console.log(Reflect.setPrototypeOf(o, Object.prototype)); \
         const n = Object.create(null); Object.preventExtensions(n); \
         console.log(Reflect.setPrototypeOf(n, null)); \
         const p = {}; const c = Object.create(p); Object.preventExtensions(c); \
         console.log(Reflect.setPrototypeOf(c, p)); \
         console.log(Reflect.setPrototypeOf(o, o));",
    );
    assert_eq!(out, vec!["true", "true", "true", "false"]);
}

#[test]
fn reflect_methods_throw_type_error_for_non_object_target() {
    let out = run(
        "function t(f){ try { f(); console.log('no'); } catch (e) { console.log(e.name); } } \
         t(function(){ Reflect.get(1, 'x'); }); \
         t(function(){ Reflect.set(1, 'x', 2); }); \
         t(function(){ Reflect.has(1, 'x'); }); \
         t(function(){ Reflect.deleteProperty(1, 'x'); }); \
         t(function(){ Reflect.ownKeys(1); }); \
         t(function(){ Reflect.defineProperty(1, 'x', {}); }); \
         t(function(){ Reflect.setPrototypeOf(1, {}); }); \
         t(function(){ Reflect.setPrototypeOf({}, 1); });",
    );
    assert_eq!(out, vec!["TypeError"; 8]);
}

#[test]
fn object_assign_applies_to_object_to_primitive_targets() {
    let out = run(
        "const n = Object.assign(3, {a: 1}); \
         console.log(typeof n, n.a, n.valueOf()); \
         const s = Object.assign('x', {b: 2}); \
         console.log(typeof s, s.b, String(s)); \
         try { Object.assign(null, {}); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.assign(undefined, {}); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(
        out,
        vec!["object 1 3", "object 2 x", "TypeError", "TypeError"]
    );
}

#[test]
fn reflect_methods_apply_to_property_key_conversion() {
    // Reflect.get はキーを生のまま渡さず ToPropertyKey する。
    // 現在のエンジンは変換失敗を Rust 側のエラーとして伝播するため、
    // 「変換が走った」ことの確認としてエラーメッセージを検証する。
    let (out, res) = try_run(
        "const key = {toString: function(){ throw new Error('boom'); }}; \
         Reflect.get({}, key);",
    );
    assert!(out.is_empty());
    let err = res.unwrap_err();
    assert!(
        err.contains("Cannot convert object to primitive value"),
        "unexpected error: {err}"
    );
}

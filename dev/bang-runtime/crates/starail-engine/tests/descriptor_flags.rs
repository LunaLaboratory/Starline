// Object.defineProperty / Reflect.defineProperty の
// writable / enumerable / configurable 追跡と、列挙・freeze / seal への反映を検証する。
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
fn define_property_tracks_all_three_flags() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1, writable: false, enumerable: false, configurable: false}); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         const r = Reflect.getOwnPropertyDescriptor(o, 'x'); \
         console.log(r.writable, r.enumerable, r.configurable);",
    );
    assert_eq!(out, vec!["1 false false false", "false false false"]);
}

#[test]
fn reflect_define_property_tracks_flags() {
    let out = run(
        "const o = {}; \
         console.log(Reflect.defineProperty(o, 'x', {value: 7, writable: false, enumerable: false, configurable: false})); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable);",
    );
    assert_eq!(out, vec!["true", "7 false false false"]);
}

#[test]
fn object_keys_filters_non_enumerable_but_names_does_not() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'hidden', {value: 1, enumerable: false}); \
         o.visible = 2; \
         console.log(Object.keys(o).join(',')); \
         console.log(Object.getOwnPropertyNames(o).join(',')); \
         console.log(Reflect.ownKeys(o).join(','));",
    );
    assert_eq!(out, vec!["visible", "hidden,visible", "hidden,visible"]);
}

#[test]
fn accessor_enumerable_is_honored_by_keys() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'acc', {get() { return 1; }, enumerable: false, configurable: true}); \
         console.log(Object.keys(o).length, Object.getOwnPropertyNames(o).length); \
         const d = Object.getOwnPropertyDescriptor(o, 'acc'); \
         console.log(d.enumerable, d.configurable);",
    );
    assert_eq!(out, vec!["0 1", "false true"]);
}

#[test]
fn writable_false_blocks_assignment() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1, writable: false}); \
         o.x = 42; \
         console.log(o.x); \
         function strictWrite() { 'use strict'; o.x = 99; } \
         try { strictWrite(); } catch (e) { console.log(e.name); } \
         console.log(Object.getOwnPropertyDescriptor(o, 'x').value);",
    );
    assert_eq!(out, vec!["1", "TypeError", "1"]);
}

#[test]
fn configurable_false_blocks_delete() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1, configurable: false}); \
         console.log(delete o.x); \
         console.log(Reflect.deleteProperty(o, 'x')); \
         console.log(Object.getOwnPropertyDescriptor(o, 'x').configurable);",
    );
    assert_eq!(out, vec!["false", "false", "false"]);
}

#[test]
fn freeze_sets_writable_and_configurable_false() {
    let out = run(
        "const o = {a: 1, b: 2}; \
         console.log(Object.isFrozen(o)); \
         const same = Object.freeze(o); \
         console.log(same === o, Object.isFrozen(o), Object.isSealed(o)); \
         const d = Object.getOwnPropertyDescriptor(o, 'a'); \
         console.log(d.writable, d.enumerable, d.configurable); \
         console.log(Object.keys(o).join(',')); \
         console.log(Object.isExtensible(o));",
    );
    assert_eq!(
        out,
        vec!["false", "true true true", "false true false", "a,b", "false"]
    );
}

#[test]
fn seal_keeps_writable_but_clears_configurable() {
    let out = run(
        "const o = {a: 1}; \
         Object.seal(o); \
         console.log(Object.isSealed(o), Object.isFrozen(o)); \
         const d = Object.getOwnPropertyDescriptor(o, 'a'); \
         console.log(d.writable, d.configurable); \
         o.a = 2; \
         console.log(o.a);",
    );
    assert_eq!(out, vec!["true false", "true false", "2"]);
}

#[test]
fn frozen_object_rejects_new_properties() {
    let out = run(
        "const o = {a: 1}; Object.freeze(o); \
         o.b = 2; console.log(Object.hasOwn(o, 'b')); \
         function strictAdd() { 'use strict'; o.b = 2; } \
         try { strictAdd(); } catch (e) { console.log(e.name); } \
         console.log(Reflect.defineProperty(o, 'b', {value: 2})); \
         console.log(Object.isFrozen(o));",
    );
    assert_eq!(out, vec!["false", "TypeError", "false", "true"]);
}

#[test]
fn symbol_key_flags_are_tracked() {
    let out = run(
        "const s = Symbol('k'); const o = {}; \
         Object.defineProperty(o, s, {value: 3, writable: false, enumerable: false, configurable: false}); \
         const d = Reflect.getOwnPropertyDescriptor(o, s); \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         console.log(delete o[s]);",
    );
    assert_eq!(out, vec!["3 false false false", "false"]);
}

#[test]
fn partial_descriptor_preserves_existing_value_and_flags() {
    let out = run(
        "const o = {x: 5}; \
         Object.defineProperty(o, 'x', {enumerable: false}); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable);",
    );
    assert_eq!(out, vec!["5 true false true"]);
}


#[test]
fn define_properties_skips_non_enumerable() {
    let out = run(
        "var src = {}; \
         Object.defineProperty(src, 'a', {value: {value: 1, enumerable: true, writable: true, configurable: true}, enumerable: true}); \
         Object.defineProperty(src, 'b', {value: {value: 2, enumerable: true, writable: true, configurable: true}, enumerable: false}); \
         var o = Object.defineProperties({}, src); \
         console.log(o.a, o.b, Object.prototype.hasOwnProperty.call(o,'b'));",
    );
    assert_eq!(out, vec!["1 undefined false"]);
}

#[test]
fn define_property_accepts_builtin_target() {
    // Builtin functions are objects; Object.defineProperty should not throw
    // "target is not an object". (Define may be a no-op for synthetic props.)
    let out = run(
        "try { Object.defineProperty(Array.isArray, 'x', {value: 1}); console.log(true); } \
         catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["true"]);
}

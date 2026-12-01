// ValidateAndApplyPropertyDescriptor 規則と accessor/data 相互変換の回帰テスト。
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
    let result = lines.borrow().clone();
    result
}

#[test]
fn new_property_uses_false_defaults_when_fields_omitted() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1}); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         console.log(delete o.x); \
         o.x = 2; console.log(o.x);",
    );
    assert_eq!(out, vec!["1 false false false", "false", "1"]);
}

#[test]
fn nonconfigurable_property_rejects_invalid_redefinitions() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1, writable: true, enumerable: true, configurable: false}); \
         console.log(Reflect.defineProperty(o, 'x', {configurable: true})); \
         console.log(Reflect.defineProperty(o, 'x', {enumerable: false})); \
         console.log(Reflect.defineProperty(o, 'x', {value: 2})); \
         console.log(o.x); \
         console.log(Reflect.defineProperty(o, 'x', {writable: false})); \
         console.log(Reflect.defineProperty(o, 'x', {value: 3})); \
         console.log(Reflect.defineProperty(o, 'x', {writable: true})); \
         console.log(o.x);",
    );
    assert_eq!(
        out,
        vec![
            "false", "false", "true", "2", "true", "false", "false", "2"
        ]
    );
}

#[test]
fn object_define_property_throws_on_invalid_transition() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1, configurable: false}); \
         try { Object.defineProperty(o, 'x', {configurable: true}); console.log('no'); } catch (e) { console.log(e.name); } \
         console.log(Object.getOwnPropertyDescriptor(o, 'x').configurable);",
    );
    assert_eq!(out, vec!["TypeError", "false"]);
}

#[test]
fn data_to_accessor_transition_inherits_unspecified_flags() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1, enumerable: true, configurable: true}); \
         Object.defineProperty(o, 'x', {get() { return 7; }}); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(typeof d.get, d.value === undefined, d.enumerable, d.configurable); \
         console.log(o.x);",
    );
    assert_eq!(out, vec!["function true true true", "7"]);
}

#[test]
fn accessor_to_data_transition_uses_false_writable_default() {
    let out = run(
        "let calls = 0; const o = {}; \
         Object.defineProperty(o, 'x', {get() { return 7; }, set(v) { calls = v; }, enumerable: true, configurable: true}); \
         o.x = 9; console.log(calls, o.x); \
         Object.defineProperty(o, 'x', {value: 42, writable: true}); \
         console.log(o.x, Object.getOwnPropertyDescriptor(o, 'x').get === undefined); \
         o.x = 43; console.log(o.x);",
    );
    assert_eq!(out, vec!["9 7", "42 true", "43"]);
}

#[test]
fn nonconfigurable_accessor_rejects_getter_change_and_kind_change() {
    let out = run(
        "function get1() { return 1; } function get2() { return 2; } \
         const o = {}; \
         Object.defineProperty(o, 'x', {get: get1, configurable: false}); \
         console.log(Reflect.defineProperty(o, 'x', {get: get2})); \
         console.log(Reflect.defineProperty(o, 'x', {get: get1})); \
         console.log(Reflect.defineProperty(o, 'x', {value: 5})); \
         console.log(o.x);",
    );
    assert_eq!(out, vec!["false", "true", "false", "1"]);
}

#[test]
fn partial_descriptor_preserves_unspecified_accessor_fields() {
    let out = run(
        "function get1() { return 1; } let stored = 0; const o = {}; \
         Object.defineProperty(o, 'x', {get: get1, set(v) { stored = v; }, enumerable: true, configurable: true}); \
         Object.defineProperty(o, 'x', {enumerable: false}); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.get === get1, typeof d.set, d.enumerable, d.configurable); \
         o.x = 5; console.log(stored, o.x);",
    );
    assert_eq!(out, vec!["true function false true", "5 1"]);
}

#[test]
fn generic_descriptor_updates_flags_only() {
    let out = run(
        "const o = {x: 5}; \
         Object.defineProperty(o, 'x', {configurable: false}); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         console.log(Reflect.defineProperty(o, 'x', {enumerable: false}));",
    );
    assert_eq!(out, vec!["5 true true false", "false"]);
}

#[test]
fn mixed_data_and_accessor_fields_are_rejected() {
    let out = run(
        "const o = {}; function g() { return 1; } \
         try { Reflect.defineProperty(o, 'x', {value: 1, get: g}); console.log('no'); } \
         catch (e) { console.log(e.name); } \
         console.log(Object.hasOwn(o, 'x'));",
    );
    // ES2022 ToPropertyDescriptor: データ/アクセサ併用は TypeError。
    assert_eq!(out, vec!["TypeError", "false"]);
}

#[test]
fn symbol_property_supports_validation_and_transitions() {
    let out = run(
        "const s = Symbol('k'); const o = {}; \
         Object.defineProperty(o, s, {value: 1, writable: true, configurable: true}); \
         Object.defineProperty(o, s, {get() { return 9; }}); \
         console.log(o[s], typeof Reflect.getOwnPropertyDescriptor(o, s).get); \
         Object.defineProperty(o, s, {value: 3, writable: false, configurable: false}); \
         console.log(o[s], Reflect.getOwnPropertyDescriptor(o, s).configurable); \
         console.log(Reflect.defineProperty(o, s, {value: 4}));",
    );
    assert_eq!(out, vec!["9 function", "3 false", "false"]);
}

#[test]
fn nonextensible_target_can_redefine_existing_property() {
    let out = run(
        "const o = {x: 1}; \
         Object.preventExtensions(o); \
         console.log(Reflect.defineProperty(o, 'y', {value: 2})); \
         console.log(Reflect.defineProperty(o, 'x', {value: 5})); \
         console.log(o.x);",
    );
    assert_eq!(out, vec!["false", "true", "5"]);
}

#[test]
fn descriptor_flags_are_to_boolean_coerced() {
    let out = run(
        "const o = {}; \
         Object.defineProperty(o, 'x', {value: 1, writable: 1, enumerable: 0, configurable: 1}); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.writable, d.enumerable, d.configurable);",
    );
    assert_eq!(out, vec!["true false true"]);
}

#[test]
fn function_static_property_follows_the_same_rules() {
    let out = run(
        "function F() {} \
         Object.defineProperty(F, 'x', {value: 1, configurable: false}); \
         console.log(Reflect.defineProperty(F, 'x', {configurable: true})); \
         console.log(F.x); \
         Object.defineProperty(F, 'y', {value: 2, configurable: true}); \
         Object.defineProperty(F, 'y', {get() { return 3; }}); \
         console.log(F.y);",
    );
    assert_eq!(out, vec!["false", "1", "3"]);
}

#[test]
fn array_length_descriptor_validation_preserves_special_case() {
    let out = run(
        "const a = [1,2,3]; \
         console.log(Reflect.defineProperty(a, 'length', {writable: false})); \
         console.log(Object.getOwnPropertyDescriptor(a, 'length').writable); \
         console.log(Reflect.defineProperty(a, 'length', {writable: true})); \
         console.log(Reflect.defineProperty(a, 'length', {value: 1})); \
         console.log(a.length);",
    );
    assert_eq!(out, vec!["true", "false", "false", "false", "3"]);
}

#[test]
fn array_length_nonconfigurable_rejects_configurable_change() {
    let out = run(
        "const a = [1,2,3]; \
         Object.defineProperty(a, 'length', {writable: false, configurable: false}); \
         console.log(Reflect.defineProperty(a, 'length', {configurable: true})); \
         console.log(Object.getOwnPropertyDescriptor(a, 'length').configurable);",
    );
    assert_eq!(out, vec!["false", "false"]);
}

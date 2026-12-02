// descriptor-validation / descriptor-flags 共通経路の回帰テスト。
// 組み込み own property の既定フラグが ValidateAndApplyPropertyDescriptor と
// 代入・列挙・削除の判定で共通して使われることを検証する。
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
fn function_length_uses_builtin_defaults_in_validation() {
    // length は configurable: true なので writable の変更は許されるが、
    // enumerable の既定は false のまま (旧実装は全て true に化けていた)。
    let out = run("function f(a, b) {} \
         const before = Object.getOwnPropertyDescriptor(f, 'length'); \
         console.log(before.value, before.writable, before.enumerable, before.configurable); \
         console.log(Reflect.defineProperty(f, 'length', {writable: true})); \
         const after = Object.getOwnPropertyDescriptor(f, 'length'); \
         console.log(after.writable, after.enumerable, after.configurable);");
    assert_eq!(out, vec!["2 false false true", "true", "true false true"]);
}

#[test]
fn function_prototype_respects_nonconfigurable_builtin_flag() {
    let out = run("function f() {} \
         console.log(Reflect.defineProperty(f, 'prototype', {configurable: true})); \
         console.log(Object.getOwnPropertyDescriptor(f, 'prototype').configurable); \
         console.log(Reflect.defineProperty(f, 'prototype', {enumerable: true})); \
         console.log(Object.getOwnPropertyDescriptor(f, 'prototype').enumerable);");
    assert_eq!(out, vec!["false", "false", "false", "false"]);
}

#[test]
fn strict_assignment_to_nonwritable_function_length_throws() {
    let out = run("'use strict'; \
         function f(a) {} \
         try { f.length = 9; console.log('no'); } catch (e) { console.log(e.name); } \
         console.log(f.length);");
    assert_eq!(out, vec!["TypeError", "1"]);
}

#[test]
fn property_is_enumerable_uses_builtin_defaults() {
    let out = run("function f(a) {} \
         console.log(Object.prototype.propertyIsEnumerable.call(f, 'length')); \
         console.log(Object.prototype.propertyIsEnumerable.call([1], 'length')); \
         const o = {x: 1}; \
         Object.defineProperty(o, 'x', {enumerable: false}); \
         console.log(o.propertyIsEnumerable('x'));");
    assert_eq!(out, vec!["false", "false", "false"]);
}

#[test]
fn array_length_special_case_survives_centralization() {
    let out = run("const a = [1, 2, 3]; \
         console.log(Reflect.defineProperty(a, 'length', {writable: false})); \
         console.log(Reflect.defineProperty(a, 'length', {value: 1})); \
         console.log(a.length); \
         console.log(Object.getOwnPropertyDescriptor(a, 'length').enumerable);");
    assert_eq!(out, vec!["true", "false", "3", "false"]);
}

#[test]
fn user_defined_function_property_still_uses_ordinary_defaults() {
    let out = run(
        "function f() {} \
         Object.defineProperty(f, 'x', {value: 1, writable: true, enumerable: true, configurable: true}); \
         console.log(f.x, Object.getOwnPropertyDescriptor(f, 'x').enumerable); \
         console.log(Reflect.defineProperty(f, 'x', {value: 2})); \
         console.log(f.x);",
    );
    assert_eq!(out, vec!["1 true", "true", "2"]);
}

// 組込み prototype の公開回帰テスト。
// Test262 の `undefined is not a function` / `Builtin.* property access` は、
// メソッドが prototype に実体としてないことと、プロトタイプから取り出した
// Value::Builtin に .call/.apply できないことが主因だった。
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
        .unwrap_or_else(|e| panic!("execution error: {e}\n--- source ---\n{src}"));
    drop(vm);
    let out: Vec<String> = lines.borrow().clone();
    out
}

// ---------------------------------------------------------------- exposure

#[test]
fn object_array_string_prototype_methods_are_exposed() {
    let out = run(
        "console.log(typeof Object.prototype.hasOwnProperty); \
         console.log(typeof Object.prototype.toString); \
         console.log(typeof Object.prototype.valueOf); \
         console.log(typeof Object.prototype.isPrototypeOf); \
         console.log(typeof Array.prototype.map, typeof Array.prototype.push, typeof Array.prototype.values); \
         console.log(typeof String.prototype.charAt, typeof String.prototype.slice, typeof String.prototype.replaceAll);",
    );
    assert_eq!(
        out,
        vec![
            "function",
            "function",
            "function",
            "function",
            "function function function",
            "function function function",
        ]
    );
}

#[test]
fn regexp_promise_error_reflect_prototype_methods_are_exposed() {
    let out = run(
        "console.log(typeof RegExp.prototype.test, typeof RegExp.prototype.exec); \
         console.log(typeof Promise.prototype.then, typeof Promise.prototype.catch, typeof Promise.prototype.finally); \
         console.log(typeof Error.prototype.toString); \
         console.log(typeof Reflect.apply, typeof Reflect.ownKeys); \
         console.log(typeof Promise.prototype);",
    );
    assert_eq!(
        out,
        vec![
            "function function",
            "function function function",
            "function",
            "function function",
            "object",
        ]
    );
}

// -------------------------------------------------------------- call / apply

#[test]
fn prototype_methods_are_callable_with_explicit_receiver() {
    let out = run(
        "const a = [1, 2, 3]; \
         console.log(Array.prototype.map.call(a, function (x) { return x * 2; }).join(',')); \
         console.log(Array.prototype.map.apply(a, [function (x) { return x + 1; }]).join(',')); \
         console.log(Reflect.apply(Array.prototype.map, a, [function (x) { return x + 10; }]).join(',')); \
         console.log(Array.prototype.filter.call(a, function (x) { return x > 1; }).join(',')); \
         console.log(Array.prototype.reduce.call(a, function (acc, x) { return acc + x; }, 0));",
    );
    assert_eq!(out, vec!["2,4,6", "2,3,4", "11,12,13", "2,3", "6"]);
}

#[test]
fn object_prototype_methods_are_callable_with_explicit_receiver() {
    let out = run(
        "const o = { x: 1 }; \
         console.log(Object.prototype.hasOwnProperty.call(o, 'x'), Object.prototype.hasOwnProperty.call(o, 'y')); \
         console.log(Object.prototype.toString.call([]), Object.prototype.toString.call('x'), Object.prototype.toString.call(null)); \
         console.log(Object.prototype.isPrototypeOf.call(Object.prototype, {})); \
         console.log(Object.prototype.propertyIsEnumerable.call(o, 'x'));",
    );
    assert_eq!(
        out,
        vec![
            "true false",
            "[object Array] [object String] [object Null]",
            "true",
            "true",
        ]
    );
}

#[test]
fn string_and_regexp_prototype_methods_are_callable_with_explicit_receiver() {
    let out = run(
        "console.log(String.prototype.charAt.call('abc', 1)); \
         console.log(String.prototype.toUpperCase.call('ab')); \
         console.log(RegExp.prototype.test.call(/a/, 'a')); \
         console.log(RegExp.prototype.exec.call(/a/, 'za')[0]);",
    );
    assert_eq!(out, vec!["b", "AB", "true", "a"]);
}

// --------------------------------------------------------------- descriptors

#[test]
fn prototype_methods_are_non_enumerable_writable_configurable() {
    let out = run(
        "for (const key of ['map', 'push', 'values']) { \
           const d = Object.getOwnPropertyDescriptor(Array.prototype, key); \
           console.log(key, d.writable, d.enumerable, d.configurable); \
         } \
         const od = Object.getOwnPropertyDescriptor(Object.prototype, 'hasOwnProperty'); \
         console.log('hasOwnProperty', od.writable, od.enumerable, od.configurable); \
         console.log(Object.keys(Object.prototype).length, Object.keys(Array.prototype).length, Object.keys(String.prototype).length);",
    );
    assert_eq!(
        out,
        vec![
            "map true false true",
            "push true false true",
            "values true false true",
            "hasOwnProperty true false true",
            "0 0 0",
        ]
    );
}

#[test]
fn constructor_prototype_descriptor_and_backrefs_match_spec_shape() {
    let out = run(
        "for (const name of ['Object', 'Array', 'String', 'RegExp', 'Promise']) { \
           const d = Object.getOwnPropertyDescriptor(globalThis[name], 'prototype'); \
           console.log(name, d.writable, d.enumerable, d.configurable); \
         } \
         console.log(Object.prototype.constructor === Object); \
         console.log(Array.prototype.constructor === Array); \
         console.log(String.prototype.constructor === String); \
         console.log(Promise.prototype.constructor === Promise);",
    );
    assert_eq!(
        out,
        vec![
            "Object false false false",
            "Array false false false",
            "String false false false",
            "RegExp false false false",
            "Promise false false false",
            "true",
            "true",
            "true",
            "true",
        ]
    );
}

#[test]
fn builtin_symbol_tags_are_exposed() {
    let out = run(
        "console.log(Object.prototype[Symbol.toStringTag]); \
         console.log(Array.prototype[Symbol.toStringTag]); \
         console.log(String.prototype[Symbol.toStringTag]); \
         console.log(Reflect[Symbol.toStringTag]); \
         console.log(Promise.prototype[Symbol.toStringTag]); \
         console.log(RegExp.prototype[Symbol.toStringTag]);",
    );
    assert_eq!(
        out,
        vec!["Object", "Array", "String", "Object", "Promise", "RegExp"]
    );
}

#[test]
fn builtin_function_property_access_never_throws() {
    let out = run(
        "console.log(Array.prototype.map.name, Object.prototype.hasOwnProperty.name, String.prototype.charAt.name, Promise.prototype.then.name); \
         console.log(typeof Array.prototype.map.call, typeof Array.prototype.map.apply, typeof Array.prototype.map.bind); \
         console.log(Array.prototype.map.NO_SUCH_PROPERTY);",
    );
    assert_eq!(
        out,
        vec![
            "map hasOwnProperty charAt then",
            "function function function",
            "undefined",
        ]
    );
}

// --------------------------------------------------------------------- GC

#[test]
fn gc_keeps_regexp_indices_groups_side_table_alive() {
    // `indices.groups` は side table からのみ参照されるため、GC ルートに
    // 入れていないと回収されて「オブジェクトでない値」になる。
    let out = run(
        "const m = /(?<x>a)(?<y>b)/d.exec('zab'); \
         for (let i = 0; i < 500; i++) { const tmp = { i: i, s: 'x' + i }; } \
         console.log(m.indices.groups.x[0], m.indices.groups.y[1]);",
    );
    assert_eq!(out, vec!["1 3"]);
}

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

// ------------------------------------------------------ collection prototypes

#[test]
fn collection_prototype_methods_are_exposed() {
    let out = run(
        "console.log(typeof Map.prototype.set, typeof Map.prototype.get, typeof Map.prototype.has, typeof Map.prototype.delete, typeof Map.prototype.clear, typeof Map.prototype.keys, typeof Map.prototype.values, typeof Map.prototype.entries, typeof Map.prototype.forEach); \
         console.log(typeof Set.prototype.add, typeof Set.prototype.has, typeof Set.prototype.delete, typeof Set.prototype.clear, typeof Set.prototype.keys, typeof Set.prototype.values, typeof Set.prototype.entries, typeof Set.prototype.forEach); \
         console.log(typeof WeakMap.prototype.get, typeof WeakMap.prototype.set, typeof WeakMap.prototype.has, typeof WeakMap.prototype.delete); \
         console.log(typeof WeakSet.prototype.add, typeof WeakSet.prototype.has, typeof WeakSet.prototype.delete); \
         console.log(typeof WeakRef.prototype.deref); \
         console.log(typeof FinalizationRegistry.prototype.register, typeof FinalizationRegistry.prototype.unregister, typeof FinalizationRegistry.prototype.cleanupSome);",
    );
    assert_eq!(
        out,
        vec![
            "function function function function function function function function function",
            "function function function function function function function function",
            "function function function function",
            "function function function",
            "function",
            "function function function",
        ]
    );
}

#[test]
fn collection_prototype_method_descriptors_are_correct() {
    let out = run(
        "const names = ['Map','Set','WeakMap','WeakSet','WeakRef','FinalizationRegistry']; \
         const protos = [Map.prototype, Set.prototype, WeakMap.prototype, WeakSet.prototype, WeakRef.prototype, FinalizationRegistry.prototype]; \
         const keys = ['get','add','get','add','deref','register']; \
         for (let i = 0; i < names.length; i++) { \
           const d = Object.getOwnPropertyDescriptor(protos[i], keys[i]); \
           console.log(names[i], keys[i], d.writable, d.enumerable, d.configurable, typeof d.value, d.value === protos[i][keys[i]]); \
         } \
         for (let i = 0; i < protos.length; i++) { \
           console.log(names[i], Object.keys(protos[i]).indexOf('get'), Object.keys(protos[i]).indexOf('add')); \
         }",
    );
    assert_eq!(
        out,
        vec![
            "Map get true false true function true",
            "Set add true false true function true",
            "WeakMap get true false true function true",
            "WeakSet add true false true function true",
            "WeakRef deref true false true function true",
            "FinalizationRegistry register true false true function true",
            "Map -1 -1",
            "Set -1 -1",
            "WeakMap -1 -1",
            "WeakSet -1 -1",
            "WeakRef -1 -1",
            "FinalizationRegistry -1 -1",
        ]
    );
}

#[test]
fn map_set_prototype_methods_work_with_call_and_apply() {
    let out = run(
        "console.log(Map.prototype.get.name, typeof Map.prototype.get.call, typeof Map.prototype.get.apply, typeof Map.prototype.get.bind); \
         const m = new Map(); \
         Map.prototype.set.call(m, 'a', 1); \
         Map.prototype.set.apply(m, ['b', 2]); \
         console.log(Map.prototype.get.call(m, 'a'), Map.prototype.has.apply(m, ['b'])); \
         console.log(Map.prototype.delete.call(m, 'a'), Map.prototype.has.call(m, 'a')); \
         const mk = Map.prototype.keys.call(m); \
         console.log(mk.next().value, mk.next().done); \
         const acc = []; \
         Map.prototype.forEach.apply(m, [function (v, k) { acc.push(k + ':' + v); }]); \
         console.log(acc.join(',')); \
         const s = new Set(); \
         Set.prototype.add.call(s, 1); \
         Set.prototype.add.apply(s, [2]); \
         console.log(Set.prototype.has.call(s, 1), Set.prototype.has.apply(s, [2])); \
         console.log(Set.prototype.delete.call(s, 1), Set.prototype.has.call(s, 1)); \
         const sv = Set.prototype.values.call(s); \
         console.log(sv.next().value, sv.next().done);",
    );
    assert_eq!(
        out,
        vec![
            "get function function function",
            "1 true",
            "true false",
            "b true",
            "b:2",
            "true true",
            "true false",
            "2 true",
        ]
    );
}

#[test]
fn weak_collection_prototype_methods_work_with_call_and_apply() {
    let out = run(
        "const key = { id: 1 }; \
         const wm = new WeakMap(); \
         WeakMap.prototype.set.call(wm, key, 'v'); \
         console.log(WeakMap.prototype.get.call(wm, key), WeakMap.prototype.has.apply(wm, [key])); \
         console.log(WeakMap.prototype.delete.call(wm, key), WeakMap.prototype.has.call(wm, key)); \
         const ws = new WeakSet(); \
         WeakSet.prototype.add.call(ws, key); \
         console.log(WeakSet.prototype.has.call(ws, key), WeakSet.prototype.has.apply(ws, [key])); \
         console.log(WeakSet.prototype.delete.call(ws, key), WeakSet.prototype.has.call(ws, key)); \
         const wr = new WeakRef(key); \
         console.log(WeakRef.prototype.deref.call(wr) === key); \
         const fr = new FinalizationRegistry(function () {}); \
         const tok = {}; \
         FinalizationRegistry.prototype.register.call(fr, key, 'h', tok); \
         console.log(FinalizationRegistry.prototype.unregister.call(fr, tok)); \
         console.log(typeof FinalizationRegistry.prototype.cleanupSome.apply(fr, []));",
    );
    assert_eq!(
        out,
        vec!["v true", "true false", "true true", "true false", "true", "true", "undefined"]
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

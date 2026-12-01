// global Function / Function.prototype と組込み関数の own name/length ディスクリプタ回帰テスト。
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
    let result = lines.borrow().clone();
    result
}

// ------------------------------------------------------- global Function

#[test]
fn global_function_and_function_prototype_are_exposed() {
    let out = run(
        "console.log(typeof Function, typeof Function.prototype); \
         console.log(Function.name, Function.length); \
         console.log(Function.prototype.constructor === Function); \
         console.log(String(Function.prototype()));",
    );
    assert_eq!(out, vec!["function function", "Function 1", "true", "undefined"]);
}

#[test]
fn function_constructor_descriptors_match_spec_shape() {
    let out = run(
        "const d = Object.getOwnPropertyDescriptor(Function, 'prototype'); \
         console.log(d.writable, d.enumerable, d.configurable, d.value === Function.prototype); \
         for (const k of ['name', 'length']) { \
           const x = Object.getOwnPropertyDescriptor(Function, k); \
           console.log(k, x.value, x.writable, x.enumerable, x.configurable); \
         } \
         const pn = Object.getOwnPropertyDescriptor(Function.prototype, 'name'); \
         const pl = Object.getOwnPropertyDescriptor(Function.prototype, 'length'); \
         console.log(JSON.stringify(pn.value), pn.writable, pn.enumerable, pn.configurable); \
         console.log(pl.value, pl.writable, pl.enumerable, pl.configurable);",
    );
    assert_eq!(
        out,
        vec![
            "false false false true",
            "name Function false false true",
            "length 1 false false true",
            "\"\" false false true",
            "0 false false true",
        ]
    );
}

// ----------------------------------------- Function.prototype call/apply/bind

#[test]
fn function_prototype_call_apply_bind_are_exposed_with_descriptors() {
    let out = run(
        "console.log(typeof Function.prototype.call, typeof Function.prototype.apply, typeof Function.prototype.bind); \
         for (const k of ['call', 'apply', 'bind']) { \
           const d = Object.getOwnPropertyDescriptor(Function.prototype, k); \
           console.log(k, d.value.name === k, d.value.length, d.writable, d.enumerable, d.configurable); \
         } \
         console.log(Object.keys(Function.prototype).length);",
    );
    assert_eq!(
        out,
        vec![
            "function function function",
            "call true 1 true false true",
            "apply true 2 true false true",
            "bind true 1 true false true",
            "0",
        ]
    );
}

#[test]
fn function_prototype_call_apply_bind_forward_to_the_target() {
    let out = run(
        "function f(a, b) { return this.tag + ':' + (a + b); } \
         const o = { tag: 'o' }; \
         console.log(Function.prototype.call(f, o, 1, 2)); \
         console.log(Function.prototype.apply(f, o, [3, 4])); \
         console.log(Function.prototype.bind(f, o, 5)(6)); \
         console.log(f.call(o, 1, 1), f.apply(o, [2, 2]));",
    );
    assert_eq!(out, vec!["o:3", "o:7", "o:11", "o:2 o:4"]);
}

// ------------------------------------------- builtin own name/length

#[test]
fn builtin_functions_have_own_name_and_length_descriptors() {
    let out = run(
        "const fns = [ \
           [Array.prototype.map, 'map', 1], \
           [Object.keys, 'keys', 1], \
           [Reflect.apply, 'apply', 3], \
           [Function.prototype.bind, 'bind', 1], \
         ]; \
         for (const [f, name, len] of fns) { \
           const dn = Object.getOwnPropertyDescriptor(f, 'name'); \
           const dl = Object.getOwnPropertyDescriptor(f, 'length'); \
           console.log(f.name, dn.value, dn.writable, dn.enumerable, dn.configurable, \
                       f.length, dl.value, dl.writable, dl.enumerable, dl.configurable); \
         } \
         console.log(Object.getOwnPropertyNames(Array.prototype.map).join(','));",
    );
    assert_eq!(
        out,
        vec![
            "map map false false true 1 1 false false true",
            "keys keys false false true 1 1 false false true",
            "apply apply false false true 3 3 false false true",
            "bind bind false false true 1 1 false false true",
            "length,name",
        ]
    );
}

#[test]
fn builtin_functions_expose_function_prototype_members() {
    let out = run(
        "console.log(typeof Array.prototype.map.call, typeof Array.prototype.map.apply, typeof Array.prototype.map.bind); \
         console.log(Array.prototype.map.constructor === Function); \
         console.log(Object.prototype.toString.call(Function.prototype)); \
         console.log(Function.prototype instanceof Object);",
    );
    assert_eq!(
        out,
        vec!["function function function", "true", "[object Function]", "true"]
    );
}

// ---------------------------------------------------- Function constructor

#[test]
fn function_constructor_creates_callable_functions() {
    let out = run(
        "const add = new Function('a', 'b', 'return a + b;'); \
         console.log(add.name, add.length, add(2, 3)); \
         const f = Function('x', 'return this.v + x;'); \
         console.log(f.call({ v: 10 }, 5)); \
         console.log(add instanceof Function);",
    );
    assert_eq!(out, vec!["anonymous 2 5", "15", "true"]);
}

#[test]
fn user_defined_function_name_and_length_are_non_writable() {
    let out = run(
        "function foo(a, b) {} \
         const dn = Object.getOwnPropertyDescriptor(foo, 'name'); \
         const dl = Object.getOwnPropertyDescriptor(foo, 'length'); \
         console.log(dn.writable, dn.enumerable, dn.configurable); \
         console.log(dl.writable, dl.enumerable, dl.configurable);",
    );
    assert_eq!(out, vec!["false false true", "false false true"]);
}

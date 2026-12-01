// Function / class の ES2022 準拠テスト。
// default / rest 仮引数、arguments オブジェクト、name / length ディスクリプタ、
// class field / static block / private brand、super 呼出、constructor を検証する。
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

// ---- default / rest parameters --------------------------------------------

#[test]
fn rest_parameters_collect_all_remaining_arguments() {
    let out = run(
        "function f(a, b = 10, ...rest) { console.log(a, b, rest.length, rest.join(',')); } \
         f(1); f(1, 2); f(1, 2, 3, 4);",
    );
    assert_eq!(out, vec!["1 10 0 ", "1 2 0 ", "1 2 2 3,4"]);
}

#[test]
fn rest_parameters_work_in_arrow_functions() {
    let out = run(
        "const g = (a, ...rest) => [a, rest.length, rest.join('|')].join(','); \
         console.log(g(1), g(1, 2, 3));",
    );
    assert_eq!(out, vec!["1,0, 1,2,2|3"]);
}

#[test]
fn default_parameters_are_evaluated_left_to_right() {
    let out = run(
        "function f(a, b = a + 1, c = 7) { console.log(a, b, c); } \
         f(2); f(2, 0);",
    );
    assert_eq!(out, vec!["2 3 7", "2 0 7"]);
}

#[test]
fn destructured_and_default_parameters_are_lowered() {
    let out = run(
        "function f({x, y = 2} = {x: 1}, [a, b] = [3, 4]) { console.log(x, y, a, b); } \
         f(); f({x: 9}, [5]);",
    );
    assert_eq!(out, vec!["1 2 3 4", "9 2 5 undefined"]);
}

// ---- function name / length descriptors ------------------------------------

#[test]
fn function_length_stops_at_first_default_or_rest() {
    let out = run(
        "function a(x, y) {} \
         function b(x, y = 1) {} \
         function c(x, ...rest) {} \
         function d(x, [y, z]) {} \
         console.log(a.length, b.length, c.length, d.length);",
    );
    assert_eq!(out, vec!["2 1 1 2"]);
}

#[test]
fn name_and_length_descriptors_use_spec_flags() {
    let out = run(
        "function f(a, b = 1) {} \
         for (const k of ['length', 'name']) { \
           const d = Object.getOwnPropertyDescriptor(f, k); \
           console.log(k, d.value, d.writable, d.enumerable, d.configurable); \
         } \
         console.log(Object.getOwnPropertyNames(f).join(','));",
    );
    assert_eq!(
        out,
        vec![
            "length 1 false false true",
            "name f false false true",
            "length,name,prototype",
        ]
    );
}

#[test]
fn anonymous_and_inferred_function_names() {
    let out = run(
        "console.log(JSON.stringify((function () {}).name)); \
         console.log(JSON.stringify((() => {}).name)); \
         var fn = function () {}; console.log(fn.name); \
         const obj = { meth() {}, val: function () {} }; \
         console.log(obj.meth.name, obj.val.name);",
    );
    assert_eq!(out, vec!["\"\"", "\"\"", "fn", "meth val"]);
}

// ---- arguments object -------------------------------------------------------

#[test]
fn arguments_object_exposes_length_and_callee() {
    let out = run(
        "function g(a, b) { \
           console.log(arguments.length, arguments[0], arguments[1]); \
           console.log(arguments.callee === g); \
         } \
         g(1, 2, 3);",
    );
    assert_eq!(out, vec!["3 1 2", "true"]);
}

#[test]
fn simple_params_are_mapped_to_arguments_in_sloppy_mode() {
    let out = run(
        "function f(a) { arguments[0] = 99; return a; } \
         console.log(f(1)); \
         function g(a) { a = 42; return arguments[0]; } \
         console.log(g(1));",
    );
    assert_eq!(out, vec!["99", "42"]);
}

#[test]
fn non_simple_params_have_unmapped_arguments() {
    let out = run(
        "function f(a = 1) { arguments[0] = 99; return a; } \
         console.log(f());",
    );
    assert_eq!(out, vec!["1"]);
}

// ---- class fields / static blocks / private brands --------------------------

#[test]
fn instance_and_static_fields_are_initialized() {
    let out = run(
        "class C { \
           x = 1; \
           static s = 2; \
           static { this.s += 1; } \
         } \
         const a = new C(), b = new C(); \
         console.log(a.x, b.x, C.s); \
         a.x = 9; console.log(a.x, b.x);",
    );
    assert_eq!(out, vec!["1 1 3", "9 1"]);
}

#[test]
fn private_brands_methods_and_static_private_are_scoped_to_the_class() {
    let out = run(
        "class C { \
           #v = 5; \
           #read() { return this.#v; } \
           static #n = 7; \
           static has(o) { return #v in o; } \
           static getN() { return C.#n; } \
           read() { return this.#read(); } \
         } \
         const c = new C(); \
         console.log(c.read(), C.has(c), C.has({}), C.getN());",
    );
    assert_eq!(out, vec!["5 true false 7"]);
}

// ---- super calls / constructors ---------------------------------------------

#[test]
fn derived_constructor_super_and_method_override() {
    let out = run(
        "class Base { \
           constructor(x) { this.x = x; } \
           greet() { return 'base'; } \
         } \
         class Derived extends Base { \
           constructor(x, y) { super(x); this.y = y; } \
           greet() { return 'derived+' + super.greet(); } \
         } \
         const d = new Derived(1, 2); \
         console.log(d.x, d.y, d.greet()); \
         console.log(d instanceof Base, d instanceof Derived);",
    );
    assert_eq!(out, vec!["1 2 derived+base", "true true"]);
}

#[test]
fn constructor_default_and_rest_parameters_and_new_target() {
    let out = run(
        "class C { \
           constructor(a = 1, ...rest) { \
             this.a = a; this.rest = rest; this.nt = new.target === C; \
           } \
         } \
         const c = new C(); const d = new C(9, 8, 7); \
         console.log(c.a, c.rest.length, c.nt); \
         console.log(d.a, d.rest.join(','), d.nt, C.length);",
    );
    // `a` に既定値があるので C.length は 0 (最初の既定値/rest 以前の仮引数数)。
    assert_eq!(out, vec!["1 0 true", "9 8,7 true 0"]);
}

#[test]
fn default_derived_constructor_forwards_all_arguments() {
    let out = run(
        "class Base { constructor(a, b) { this.a = a; this.b = b; } } \
         class Derived extends Base {} \
         const d = new Derived(1, 2); \
         console.log(d.a, d.b, d instanceof Derived, Derived.length);",
    );
    assert_eq!(out, vec!["1 2 true 0"]);
}

// Object literal の既定 Object.prototype フォールバック、null-prototype 境界、
// 組み込み関数値の Function/Object prototype 到達を検証する focused test。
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

// ------------------------------------------- object literal -> Object.prototype

#[test]
fn object_literal_inherits_object_prototype_members() {
    let out = run(
        "const o = {}; \
         console.log(typeof o.hasOwnProperty, typeof o.toString, typeof o.valueOf); \
         console.log(o.hasOwnProperty('x'), o.toString(), o.valueOf() === o); \
         console.log('hasOwnProperty' in o, 'toString' in o);",
    );
    assert_eq!(
        out,
        vec![
            "function function function",
            "false [object Object] true",
            "true true",
        ]
    );
}

#[test]
fn object_literal_prototype_matches_get_prototype_of() {
    let out = run(
        "const o = {a: 1}; \
         console.log(Object.getPrototypeOf(o) === Object.prototype); \
         console.log(Object.prototype.isPrototypeOf(o)); \
         console.log(Object.prototype.isPrototypeOf(Object.prototype));",
    );
    assert_eq!(out, vec!["true", "true", "false"]);
}

#[test]
fn object_literal_inherits_added_object_prototype_property() {
    let out = run(
        "Object.prototype.shared = 41; \
         const a = {}; const b = {own: 1}; \
         console.log(a.shared, b.shared); \
         delete Object.prototype.shared; \
         console.log(a.shared);",
    );
    assert_eq!(out, vec!["41 41", "undefined"]);
}

// ------------------------------------------------------ null-prototype boundary

#[test]
fn object_create_null_has_no_inherited_members() {
    let out = run(
        "const o = Object.create(null); \
         o.x = 3; \
         console.log(Object.getPrototypeOf(o) === null); \
         console.log(o.x, o.toString, o.hasOwnProperty, o.valueOf); \
         console.log('toString' in o, 'hasOwnProperty' in o, 'x' in o);",
    );
    assert_eq!(
        out,
        vec!["true", "3 undefined undefined undefined", "false false true"]
    );
}

#[test]
fn set_prototype_of_null_cuts_off_object_literal_inheritance() {
    let out = run(
        "const o = {x: 1}; \
         console.log(typeof o.toString); \
         Object.setPrototypeOf(o, null); \
         console.log(Object.getPrototypeOf(o) === null, o.x); \
         console.log(o.toString, o.hasOwnProperty); \
         console.log('toString' in o);",
    );
    assert_eq!(
        out,
        vec!["function", "true 1", "undefined undefined", "false"]
    );
}

#[test]
fn object_create_null_stays_null_when_given_own_properties() {
    let out = run(
        "const props = {a: {value: 1, enumerable: true, configurable: true}}; \
         const o = Object.create(null, props); \
         console.log(o.a, Object.getPrototypeOf(o) === null, o.toString);",
    );
    assert_eq!(out, vec!["1 true undefined"]);
}

// ------------------------------------- builtin function values reach prototypes

#[test]
fn builtin_function_values_have_function_prototype_members() {
    let out = run(
        "console.log(typeof Object.create.call, typeof Object.create.apply, typeof Object.create.bind); \
         console.log(Object.create.name, Object.create.length); \
         console.log(typeof Array.prototype.map.call, Array.prototype.map.name);",
    );
    assert_eq!(
        out,
        vec!["function function function", "create 2", "function map"]
    );
}

#[test]
fn builtin_function_values_reach_object_prototype() {
    let out = run(
        "console.log(Object.create.toString()); \
         console.log(Object.create.hasOwnProperty('x')); \
         console.log(typeof Object.create.valueOf, 'toString' in Object.create);",
    );
    // Builtin values are displayed as [object Function] by Object.prototype.toString,
    // and inheritance is resolved through Object.prototype (not throwing).
    assert_eq!(out, vec!["[object Function]", "false", "function true"]);
}

#[test]
fn bound_method_values_reach_prototypes_without_throwing() {
    let out = run(
        "const m = [1, 2].map; \
         console.log(typeof m, m.name); \
         console.log(m.toString()); \
         console.log(m.hasOwnProperty('x'), typeof m.call, typeof m.bind); \
         console.log(m.call([3, 4], function (x) { return x * 2; }).join(','));",
    );
    assert_eq!(
        out,
        vec![
            "function map",
            "[object Function]",
            "false function function",
            "2,4",
        ]
    );
}

// --------------------- builtin function values accept own data properties

#[test]
fn builtin_function_values_accept_own_property_assignment() {
    let out = run(
        "const f = Object.create; \
         f.answer = 42; \
         console.log(f.answer, f.hasOwnProperty('answer'), 'answer' in f); \
         f.answer = 43; \
         console.log(f.answer); \
         delete f.answer; \
         console.log(f.answer, f.hasOwnProperty('answer'), 'answer' in f);",
    );
    assert_eq!(out, vec!["42 true true", "43", "undefined false false"]);
}

#[test]
fn builtin_own_property_overrides_object_prototype_fallback() {
    let out = run(
        "const f = Object.create; \
         Object.prototype.probeOwn = 'proto'; \
         console.log(f.probeOwn); \
         f.probeOwn = 'own'; \
         console.log(f.probeOwn); \
         delete Object.prototype.probeOwn; \
         console.log(f.probeOwn); \
         delete f.probeOwn;",
    );
    assert_eq!(out, vec!["proto", "own", "own"]);
}

#[test]
fn builtin_own_property_is_keyed_per_builtin_and_respects_null_boundary() {
    let out = run(
        "Object.create.onlyCreate = 1; \
         console.log(Object.create.onlyCreate, Object.assign.onlyCreate); \
         const n = Object.create(null); \
         console.log('onlyCreate' in n, n.onlyCreate);",
    );
    assert_eq!(out, vec!["1 undefined", "false undefined"]);
}

#[test]
fn builtin_function_reserved_properties_are_read_only() {
    let out = run(
        "const f = Object.create; \
         f.name = 'hacked'; \
         f.length = 9; \
         f.call = 1; \
         console.log(f.name, f.length, typeof f.call, typeof f.apply, typeof f.bind);",
    );
    assert_eq!(out, vec!["create 2 function function function"]);
}

#[test]
fn null_prototype_objects_still_reject_derived_builtin_properties() {
    let out = run(
        "Object.create.shared = 7; \
         const n = Object.create(null); \
         const o = {}; \
         console.log(n.shared, o.shared, Object.create.shared); \
         delete Object.create.shared;",
    );
    assert_eq!(out, vec!["undefined undefined 7"]);
}

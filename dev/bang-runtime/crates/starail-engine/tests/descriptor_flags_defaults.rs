// haku30-02: descriptor-flags の既定値と共通 prop_flags 経路の遷移回帰。
// クラス要素 (既定非列挙) / オブジェクトリテラル (既定列挙) の使い分けと、
// 組み込み own property のフラグ・値・部分ディスクリプタ遷移を検証する。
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
        .unwrap_or_else(|e| panic!("execution error: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn class_methods_and_accessors_are_non_enumerable() {
    let out = run("class C { \
           m() {} \
           get g() { return 1; } \
           set g(v) {} \
           static s() {} \
           static get sg() { return 2; } \
           ['comp']() {} \
           [Symbol.iterator]() {} \
         } \
         const dm = Object.getOwnPropertyDescriptor(C.prototype, 'm'); \
         console.log(dm.writable, dm.enumerable, dm.configurable, typeof dm.value); \
         const dg = Object.getOwnPropertyDescriptor(C.prototype, 'g'); \
         console.log(dg.enumerable, dg.configurable, typeof dg.get, typeof dg.set); \
         const ds = Object.getOwnPropertyDescriptor(C, 's'); \
         console.log(ds.writable, ds.enumerable, ds.configurable); \
         const dsg = Object.getOwnPropertyDescriptor(C, 'sg'); \
         console.log(dsg.enumerable, dsg.configurable, typeof dsg.get); \
         const dc = Object.getOwnPropertyDescriptor(C.prototype, 'comp'); \
         console.log(dc.enumerable, dc.configurable); \
         const di = Object.getOwnPropertyDescriptor(C.prototype, Symbol.iterator); \
         console.log(di.enumerable, di.configurable); \
         console.log(Object.prototype.propertyIsEnumerable.call(C.prototype, 'm'), \
                     Object.prototype.propertyIsEnumerable.call(C.prototype, 'g'));");
    assert_eq!(
        out,
        vec![
            "true false true function",
            "false true function function",
            "true false true",
            "false true function",
            "false true",
            "false true",
            "false false",
        ]
    );
}

#[test]
fn object_literal_methods_and_accessors_stay_enumerable() {
    let out = run("const s = Symbol('acc'); \
         const o = { get x() { return 1; }, m() {}, get [s]() { return 2; } }; \
         const dx = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(dx.enumerable, dx.configurable, typeof dx.get); \
         const dm = Object.getOwnPropertyDescriptor(o, 'm'); \
         console.log(dm.enumerable, dm.configurable); \
         const ds = Object.getOwnPropertyDescriptor(o, s); \
         console.log(ds.enumerable, ds.configurable, typeof ds.get); \
         console.log(Object.keys(o).join(','));");
    assert_eq!(
        out,
        vec![
            "true true function",
            "true true",
            "true true function",
            "m,x"
        ]
    );
}

#[test]
fn builtin_function_metadata_flags_follow_shared_defaults() {
    let out = run(
        "const n = Object.getOwnPropertyDescriptor(Array.isArray, 'name'); \
         console.log(n.value, n.writable, n.enumerable, n.configurable); \
         const l = Object.getOwnPropertyDescriptor(Array.isArray, 'length'); \
         console.log(l.value, l.writable, l.enumerable, l.configurable); \
         const p = Object.getOwnPropertyDescriptor(Math, 'PI'); \
         console.log(p.writable, p.enumerable, p.configurable);",
    );
    assert_eq!(
        out,
        vec![
            "isArray false false true",
            "1 false false true",
            "false false false"
        ]
    );
}

#[test]
fn builtin_flag_transitions_are_recorded_in_shared_path() {
    let out = run("function f(a, b) {} \
         console.log(Reflect.defineProperty(f, 'length', {writable: true, enumerable: true})); \
         const d = Object.getOwnPropertyDescriptor(f, 'length'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         console.log(Reflect.defineProperty(f, 'length', {value: 5, writable: false})); \
         const d2 = Object.getOwnPropertyDescriptor(f, 'length'); \
         console.log(d2.value, d2.writable, d2.enumerable, d2.configurable); \
         console.log(Object.prototype.propertyIsEnumerable.call(f, 'length'));");
    assert_eq!(
        out,
        vec![
            "true",
            "2 true true true",
            "true",
            "5 false true true",
            "true"
        ]
    );
}

#[test]
fn ordinary_property_transitions_keep_defaults_and_flags() {
    let out = run("const o = {x: 1}; \
         Object.defineProperty(o, 'x', {configurable: false, enumerable: false}); \
         console.log(Reflect.defineProperty(o, 'x', {configurable: true})); \
         console.log(Reflect.defineProperty(o, 'x', {enumerable: true})); \
         console.log(Object.getOwnPropertyDescriptor(o, 'x').enumerable); \
         Object.defineProperty(o, 'y', {value: 2, writable: false, configurable: true}); \
         console.log(Reflect.defineProperty(o, 'y', {value: 3})); \
         console.log(Reflect.defineProperty(o, 'y', {writable: true})); \
         const d = Object.getOwnPropertyDescriptor(o, 'y'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable);");
    assert_eq!(
        out,
        vec![
            "false",
            "false",
            "false",
            "true",
            "true",
            "3 true false true"
        ]
    );
}

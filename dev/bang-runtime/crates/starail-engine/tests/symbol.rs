// Symbol conformance: registry / description / well-known symbols /
// symbol property keys and enumeration.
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
fn description_and_to_string() {
    let out = run(
        "const s = Symbol('alpha'); const empty = Symbol(); \
         console.log(s.description, empty.description); \
         console.log(s.toString(), empty.toString()); \
         console.log(typeof s, String(s));",
    );
    assert_eq!(out, vec!["alpha undefined", "Symbol(alpha) Symbol()", "symbol Symbol(alpha)"]);
}

#[test]
fn global_registry_shares_identity_and_description() {
    let out = run(
        "const a = Symbol.for('shared'); const b = Symbol.for('shared'); \
         const local = Symbol('shared'); \
         console.log(a === b, a === local); \
         console.log(a.description, b.toString()); \
         console.log(Symbol.keyFor(a), Symbol.keyFor(b), Symbol.keyFor(local)); \
         console.log(Symbol.keyFor('shared'), Symbol.keyFor());",
    );
    assert_eq!(
        out,
        vec!["true false", "shared Symbol(shared)", "shared shared undefined", "undefined undefined"]
    );
}

#[test]
fn registry_key_is_string_coerced() {
    let out = run(
        "console.log(Symbol.for(123) === Symbol.for('123')); \
         console.log(Symbol.for(123).description); \
         try { Symbol.for(Symbol()); } catch (e) { console.log(e.name); } \
         try { Symbol(Symbol()); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["true", "123", "TypeError", "TypeError"]);
}

#[test]
fn well_known_symbols_are_real_symbols() {
    let names = [
        "asyncDispose", "asyncIterator", "dispose", "hasInstance", "isConcatSpreadable",
        "iterator", "match", "matchAll", "replace", "search", "species", "split",
        "toPrimitive", "toStringTag", "unscopables",
    ];
    let mut log = String::new();
    for name in names {
        log.push_str(&format!(
            "console.log(typeof Symbol.{name}, Symbol.{name}.description);"
        ));
    }
    let out = run(&log);
    assert_eq!(out.len(), names.len());
    for (line, name) in out.iter().zip(names.iter()) {
        assert_eq!(line, &format!("symbol Symbol.{name}"));
    }
}

#[test]
fn symbol_prototype_shape() {
    let out = run(
        "console.log(typeof Symbol.prototype); \
         console.log(Symbol.prototype.constructor === Symbol); \
         console.log(Symbol.prototype[Symbol.toStringTag]); \
         console.log(typeof Symbol.prototype.toString, typeof Symbol.prototype.valueOf); \
         const s = Symbol('p'); console.log(s[Symbol.toStringTag]); \
         const d = Object.getOwnPropertyDescriptor(Symbol.prototype, 'description'); \
         console.log(typeof d.get, typeof d.set, d.enumerable, d.configurable);",
    );
    assert_eq!(
        out,
        vec![
            "object",
            "true",
            "Symbol",
            "function function",
            "Symbol",
            "function undefined false true",
        ]
    );
}

#[test]
fn symbol_key_is_not_a_string_key() {
    let out = run(
        "const s = Symbol('k'); const o = {}; o[s] = 1; o.visible = 2; \
         console.log(Object.keys(o).join(',')); \
         console.log(Object.getOwnPropertyNames(o).join(',')); \
         console.log(Object.getOwnPropertySymbols(o).length); \
         console.log(Reflect.ownKeys(o).join(',')); \
         let forin = []; for (const k in o) forin.push(k); console.log(forin.join(',')); \
         console.log(JSON.stringify(o)); \
         console.log(s in o, Object.hasOwn(o, s), o[s]);",
    );
    assert_eq!(
        out,
        vec![
            "visible",
            "visible",
            "1",
            "visible,Symbol(k)",
            "visible",
            "{\"visible\":2}",
            "true true 1",
        ]
    );
}

#[test]
fn symbol_property_descriptor_and_delete() {
    let out = run(
        "const s = Symbol('k'); const o = {}; \
         Object.defineProperty(o, s, {value: 3, writable: false, enumerable: false, configurable: false}); \
         const d = Object.getOwnPropertyDescriptor(o, s); \
         console.log(d.value, d.writable, d.enumerable, d.configurable); \
         console.log(Object.keys(o).length, Object.getOwnPropertySymbols(o).length); \
         console.log(delete o[s], o[s]);",
    );
    assert_eq!(out, vec!["3 false false false", "0 1", "false 3"]);
}

#[test]
fn assign_and_spread_copy_enumerable_symbols() {
    let out = run(
        "const s = Symbol('s'); const hidden = Symbol('h'); \
         const src = {}; src[s] = 1; src[hidden] = 2; src.plain = 3; \
         Object.defineProperty(src, hidden, {enumerable: false}); \
         const a = Object.assign({}, src); const b = {...src}; \
         console.log(a[s], a[hidden], b[s], b[hidden]); \
         console.log(Object.getOwnPropertySymbols(a).length);",
    );
    assert_eq!(out, vec!["1 undefined 1 undefined", "1"]);
}

#[test]
fn symbol_iterator_property_still_drives_destructuring() {
    let out = run(
        "const iterable = {}; \
         iterable[Symbol.iterator] = function () { return [1,2,3][Symbol.iterator](); }; \
         const [a, b, ...rest] = iterable; \
         console.log(a, b, rest.join(','));",
    );
    assert_eq!(out, vec!["1 2 3"]);
}

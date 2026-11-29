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

// ---- symbol-protocol-completion: descriptors / prototype / isolation ----

#[test]
fn symbol_constructor_and_prototype_descriptor_shape() {
    let out = run(
        "const d = Object.getOwnPropertyDescriptor(Symbol, 'iterator'); \
         console.log(d.writable, d.enumerable, d.configurable, d.value === Symbol.iterator); \
         const p = Object.getOwnPropertyDescriptor(Symbol, 'prototype'); \
         console.log(p.writable, p.enumerable, p.configurable, p.value === Symbol.prototype); \
         const f = Object.getOwnPropertyDescriptor(Symbol, 'for'); \
         console.log(f.writable, f.enumerable, f.configurable, typeof f.value); \
         const k = Object.getOwnPropertyDescriptor(Symbol, 'keyFor'); \
         console.log(k.writable, k.enumerable, k.configurable, typeof k.value); \
         const t = Object.getOwnPropertyDescriptor(Symbol.prototype, Symbol.toStringTag); \
         console.log(t.value, t.writable, t.enumerable, t.configurable); \
         console.log(Object.keys(Symbol).join(',')); \
         console.log(Object.getOwnPropertySymbols(Symbol).length);",
    );
    assert_eq!(
        out,
        vec![
            "false false false true",
            "false false false true",
            "true false true function",
            "true false true function",
            "Symbol false false true",
            "",
            "0",
        ]
    );
}

#[test]
fn registry_identity_and_keyfor_edges() {
    let out = run(
        "console.log(Symbol.keyFor(Symbol.iterator)); \
         const e = Symbol.for(''); \
         console.log(Symbol.keyFor(e) === '', e.description === '', e === Symbol.for('')); \
         console.log(Symbol.for('dup') === Symbol.for('dup'), Symbol.keyFor(Symbol.for('dup'))); \
         console.log(Symbol.keyFor(1), Symbol.keyFor(Symbol('x'))); \
         console.log(Symbol.keyFor(Symbol.asyncIterator));",
    );
    assert_eq!(
        out,
        vec![
            "undefined",
            "true true true",
            "true dup",
            "undefined undefined",
            "undefined",
        ]
    );
}

#[test]
fn computed_symbol_method_and_accessor_are_real_symbol_keys() {
    let out = run(
        "const m = Symbol('m'); const tag = Symbol.toStringTag; \
         const o = { [m]() { return 42; }, get [tag]() { return 'Custom'; }, visible: 1 }; \
         console.log(o[m](), o[tag]); \
         console.log(Object.keys(o).join(',')); \
         console.log(Object.getOwnPropertyNames(o).join(',')); \
         console.log(Object.getOwnPropertySymbols(o).length); \
         console.log(JSON.stringify(o)); \
         const d = Object.getOwnPropertyDescriptor(o, m); \
         console.log(d.writable, d.enumerable, d.configurable, typeof d.value); \
         const dt = Object.getOwnPropertyDescriptor(o, tag); \
         console.log(typeof dt.get, dt.enumerable, dt.configurable); \
         console.log('Symbol(m)' in o, 'Symbol(Symbol.toStringTag)' in o);",
    );
    assert_eq!(
        out,
        vec![
            "42 Custom",
            "visible",
            "visible",
            "2",
            "{\"visible\":1}",
            "true false true function",
            "function false true",
            "false false",
        ]
    );
}

#[test]
fn symbol_keys_on_function_and_array_species() {
    let out = run(
        "const sp = Symbol.species; const Custom = function(n) { this.n = n; this.custom = true; }; \
         function Maker(n) { this.n = n; } \
         Maker[sp] = Custom; \
         const d = Object.getOwnPropertyDescriptor(Maker, sp); \
         console.log(d.value === Custom, d.writable, d.enumerable, d.configurable); \
         console.log(Object.getOwnPropertySymbols(Maker).length); \
         class Sub extends Maker { static get [sp]() { return Custom; } } \
         console.log(Sub[sp] === Custom, Object.getOwnPropertySymbols(Sub).length); \
         const sd = Object.getOwnPropertyDescriptor(Sub, sp); \
         console.log(typeof sd.get, sd.enumerable, sd.configurable);",
    );
    assert_eq!(
        out,
        vec!["true true true true", "1", "true 1", "function false true"]
    );
}

#[test]
fn super_symbol_getter_and_setter() {
    let out = run(
        "const s = Symbol('x'); \
         class A { get [s]() { return this._hidden; } set [s](v) { this._hidden = 'set:' + v; } } \
         class B extends A { get [s]() { return super[s]; } set [s](v) { super[s] = v; } } \
         const b = new B(); b[s] = 'ok'; console.log(b[s]); \
         console.log(Object.getOwnPropertySymbols(B.prototype).length);",
    );
    assert_eq!(out, vec!["set:ok", "1"]);
}

#[test]
fn assign_and_spread_use_get_and_skip_non_enumerable() {
    let out = run(
        "const s = Symbol('s'); const g = Symbol('g'); const src = {}; \
         Object.defineProperty(src, 'hidden', {value: 1, enumerable: false}); \
         Object.defineProperty(src, s, {value: 2, enumerable: false}); \
         src.visible = 3; \
         Object.defineProperty(src, g, {get: function() { return 4; }, enumerable: true}); \
         const a = Object.assign({}, src); const b = {...src}; \
         console.log(a.hidden, a.visible, a[s], a[g]); \
         console.log(b.hidden, b.visible, b[s], b[g]); \
         console.log(Object.getOwnPropertySymbols(a).length, Object.getOwnPropertySymbols(b).length);",
    );
    assert_eq!(
        out,
        vec!["undefined 3 undefined 4", "undefined 3 undefined 4", "1 1"]
    );
}

#[test]
fn async_iterator_and_dispose_symbols_as_property_keys() {
    let out = run(
        "const ai = Symbol.asyncIterator, it = Symbol.iterator; \
         const o = {}; o[ai] = function() { return [5,6][it](); }; \
         console.log(typeof o[ai], o[ai] === undefined); \
         const d = Symbol.dispose, ad = Symbol.asyncDispose; \
         const r = { [d]() { return 'd'; }, [ad]() { return 'ad'; } }; \
         console.log(r[d](), r[ad]()); \
         console.log(Object.getOwnPropertySymbols(r).length, Object.keys(r).length); \
         console.log(d.description, ad.description);",
    );
    assert_eq!(
        out,
        vec!["function false", "d ad", "2 0", "Symbol.dispose Symbol.asyncDispose"]
    );
}

#[test]
fn for_await_uses_async_iterator_symbol() {
    let out = run(
        "const ai = Symbol.asyncIterator, it = Symbol.iterator; \
         const o = {}; o[ai] = function() { return [7,8][it](); }; \
         async function f() { const acc = []; for await (const x of o) acc.push(x); return acc.join(','); } \
         f().then(function(v) { console.log(v); });",
    );
    assert_eq!(out, vec!["7,8"]);
}

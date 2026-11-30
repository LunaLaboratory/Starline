// Collection ES2022 conformance regressions (crash31-08).
// Test262 Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry で観測された
// prototype / descriptor / iteration / receiver の不具合を固定する。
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

#[test]
fn collection_constructor_metadata_descriptors() {
    let out = run(
        "console.log(Map.name, Map.length, Set.name, Set.length); \
         console.log(WeakMap.length, WeakSet.length, WeakRef.length, FinalizationRegistry.length); \
         var d = Object.getOwnPropertyDescriptor(Map, 'prototype'); \
         console.log(d.writable, d.enumerable, d.configurable); \
         var c = Object.getOwnPropertyDescriptor(Map.prototype, 'constructor'); \
         console.log(c.writable, c.enumerable, c.configurable, Map.prototype.constructor === Map);",
    );
    assert_eq!(
        out,
        vec![
            "Map 0 Set 0",
            "0 0 1 1",
            "false false false",
            "true false true true",
        ]
    );
}

#[test]
fn collection_method_name_length_and_bound_call() {
    let out = run(
        "console.log(Map.prototype.set.name, Map.prototype.set.length); \
         console.log(Map.prototype.get.length, Map.prototype.clear.length, Map.prototype.forEach.length); \
         console.log(Set.prototype.add.length, Set.prototype.entries.length); \
         var m = new Map(); \
         console.log(m.set.call(m, 'k', 7).get('k')); \
         console.log(m.get.call(m, 'k'));",
    );
    assert_eq!(
        out,
        vec![
            "set 2",
            "1 0 1",
            "1 0",
            "7",
            "7",
        ]
    );
}

#[test]
fn collection_size_is_non_enumerable_accessor() {
    let out = run(
        "var d = Object.getOwnPropertyDescriptor(Map.prototype, 'size'); \
         console.log(typeof d.get, typeof d.set, d.enumerable, d.configurable); \
         var s = Object.getOwnPropertyDescriptor(Set.prototype, 'size'); \
         console.log(typeof s.get, typeof s.set, s.enumerable, s.configurable); \
         console.log(d.get.call(new Map([['a', 1], ['b', 2]])), s.get.call(new Set([1, 2, 2])));",
    );
    assert_eq!(
        out,
        vec!["function undefined false true", "function undefined false true", "2 2"]
    );
}

#[test]
fn collection_symbol_iterator_and_to_string_tag() {
    let out = run(
        "console.log(Map.prototype[Symbol.iterator] === Map.prototype.entries); \
         console.log(Set.prototype[Symbol.iterator] === Set.prototype.values); \
         var d = Object.getOwnPropertyDescriptor(Map.prototype, Symbol.iterator); \
         console.log(d.writable, d.enumerable, d.configurable); \
         console.log(Map.prototype[Symbol.toStringTag], Set.prototype[Symbol.toStringTag], \
                     WeakMap.prototype[Symbol.toStringTag], WeakSet.prototype[Symbol.toStringTag], \
                     WeakRef.prototype[Symbol.toStringTag], FinalizationRegistry.prototype[Symbol.toStringTag]);",
    );
    assert_eq!(
        out,
        vec![
            "true",
            "true",
            "true false true",
            "Map Set WeakMap WeakSet WeakRef FinalizationRegistry",
        ]
    );
}

#[test]
fn collection_iterators_are_live_and_have_iterator_prototypes() {
    let out = run(
        "var m = new Map([['a', 1], ['b', 2]]); \
         var it = m.entries(); console.log(it.next().value[0]); \
         m.delete('b'); console.log(it.next().done); \
         var s = new Set([1, 2]); var si = s.values(); \
         console.log(si.next().value); s.add(3); console.log(si.next().value, si.next().value); \
         console.log(Object.getPrototypeOf(m.keys()) === Object.getPrototypeOf(m.values())); \
         console.log(Object.getPrototypeOf(s.keys()) === Object.getPrototypeOf(s.values())); \
         console.log(Object.getPrototypeOf(m.keys()) !== Object.getPrototypeOf(s.values()));",
    );
    assert_eq!(out, vec!["a", "true", "1", "2 3", "true", "true", "true"]);
}

#[test]
fn collection_foreach_is_live_and_validates_callback() {
    let out = run(
        "var m = new Map([['a', 1], ['b', 2]]); var seen = []; \
         m.forEach(function (v, k) { seen.push(k); if (k === 'a') { m.set('c', 3); } }); \
         console.log(seen.join(',')); \
         var threw = false; try { m.forEach(null); } catch (e) { threw = e.name === 'TypeError'; } \
         console.log(threw);",
    );
    assert_eq!(out, vec!["a,b,c", "true"]);
}

#[test]
fn weak_collection_receivers_are_validated() {
    let out = run(
        "console.log(typeof WeakMap.prototype.get, typeof WeakSet.prototype.add); \
         console.log(typeof WeakMap.prototype.get.call, typeof WeakRef.prototype.deref.call); \
         var t = false; try { WeakMap.prototype.get.call(1, {}); } catch (e) { t = e.name === 'TypeError'; } console.log(t); \
         t = false; try { WeakSet.prototype.add.call({}, {}); } catch (e) { t = e.name === 'TypeError'; } console.log(t); \
         t = false; try { WeakRef.prototype.deref.call(1); } catch (e) { t = e.name === 'TypeError'; } console.log(t); \
         t = false; try { FinalizationRegistry.prototype.register.call(1, {}, 1); } catch (e) { t = e.name === 'TypeError'; } console.log(t);",
    );
    assert_eq!(
        out,
        vec!["function function", "function function", "true", "true", "true", "true"]
    );
}

#[test]
fn weak_collections_accept_iterables_and_validate_targets() {
    let out = run(
        "var k1 = {}, k2 = {}; \
         var wm = new WeakMap([[k1, 1], [k2, 2]]); console.log(wm.get(k1), wm.get(k2)); \
         var ws = new WeakSet([k1, k2]); console.log(ws.has(k1), ws.has(k2)); \
         var t = false; try { new WeakMap({}); } catch (e) { t = e.name === 'TypeError'; } console.log(t); \
         var r = new FinalizationRegistry(function () {}); \
         t = false; try { r.register(k1, k1); } catch (e) { t = e.name === 'TypeError'; } console.log(t);",
    );
    assert_eq!(out, vec!["1 2", "true true", "true", "true"]);
}

#[test]
fn method_property_access_on_bound_methods() {
    let out = run(
        "var m = new Map(); var f = m.set; \
         console.log(f.name, f.length, typeof f.call, typeof f.apply); \
         var set = new Set(); var threw = false; \
         try { m.entries.call(set); } catch (e) { threw = e.name === 'TypeError'; } console.log(threw);",
    );
    assert_eq!(out, vec!["set 2 function function", "true"]);
}

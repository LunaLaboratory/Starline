// ES2022 module namespace / live binding / export * / TLA conformance extensions.
// Base: integration-round2 @ a3720572 (existing modules.rs / dynamic_import.rs).
use starail_engine::vm::RecordHost;
use starail_engine::Vm;

fn run(entry: &str, modules: &[(&str, &str)]) -> Vec<String> {
    let mut vm = Vm::new(RecordHost::new());
    for (name, src) in modules {
        vm.register_module(name, src);
    }
    vm.run_source(entry).unwrap();
    vm.host().lines.clone()
}

fn run_result(entry: &str, modules: &[(&str, &str)]) -> Result<Vec<String>, String> {
    let mut vm = Vm::new(RecordHost::new());
    for (name, src) in modules {
        vm.register_module(name, src);
    }
    vm.run_source(entry)?;
    Ok(vm.host().lines.clone())
}

// ---- namespace exotic object ----

#[test]
fn namespace_tostringtag_descriptor_is_immutable() {
    // Per spec the module namespace @@toStringTag is a non-writable,
    // non-enumerable, non-configurable data property with the value "Module".
    let lines = run(
        "import * as ns from 'm';
         const d = Object.getOwnPropertyDescriptor(ns, Symbol.toStringTag);
         console.log(d.value, d.writable, d.enumerable, d.configurable);
         console.log(Object.prototype.toString.call(ns));",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(lines, vec!["Module false false false", "[object Module]"]);
}

#[test]
fn namespace_freeze_and_seal_throw() {
    // [[PreventExtensions]] of a module namespace always returns false, so the
    // integrity-level builtins must throw TypeError instead of silently passing.
    let lines = run(
        "import * as ns from 'm';
         for (const f of [Object.freeze, Object.seal, Object.preventExtensions]) {
           try { f(ns); console.log('no'); } catch (e) { console.log(e.name); }
         }",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(lines, vec!["TypeError", "TypeError", "TypeError"]);
}

#[test]
fn namespace_has_and_own_keys() {
    let lines = run(
        "import * as ns from 'm';
         console.log('x' in ns, Reflect.has(ns, 'default'), 'nope' in ns);
         console.log(Object.prototype.hasOwnProperty.call(ns, 'x'), Object.prototype.hasOwnProperty.call(ns, 'nope'));
         console.log(Object.getOwnPropertyNames(ns).join(','));",
        &[("m", "export const x = 1; export default 2;")],
    );
    assert_eq!(
        lines,
        vec!["true true false", "true false", "default,x"]
    );
}

#[test]
fn namespace_for_in_enumerates_sorted_exports() {
    // A namespace fixes the export-name order (sorted), like Object.keys.
    let lines = run(
        "import * as ns from 'm'; let out = ''; for (const k in ns) out += k + ':'; console.log(out);",
        &[("m", "export const z = 1; export const a = 2; export const m = 3;")],
    );
    assert_eq!(lines, vec!["a:m:z:"]);
}

// ---- export * / ambiguous resolution ----

#[test]
fn cyclic_self_namespace_sees_star_exports_after_evaluation() {
    // A namespace captured while the module is still loading must be refreshed
    // with star-exported names once evaluation completes. Regression test:
    // finalization must run before the namespace refresh.
    let lines = run(
        "import { keys } from 'a'; console.log(keys());",
        &[
            (
                "a",
                "import * as self from 'a'; export * from 'c'; export const marker = 1;
                 export function keys() { return Object.keys(self).join(','); }",
            ),
            ("c", "export const starred = 9;"),
        ],
    );
    assert_eq!(lines, vec!["keys,marker,starred"]);
}

#[test]
fn star_exports_are_live_through_two_hops() {
    let lines = run(
        "import { v, set } from 'm'; console.log(v); set(12); console.log(v);",
        &[
            ("m", "export * from 'a';"),
            ("a", "export * from 'b';"),
            (
                "b",
                "export let v = 3; export function set(x) { v = x; }",
            ),
        ],
    );
    assert_eq!(lines, vec!["3", "12"]);
}

#[test]
fn explicit_reexport_from_overrides_ambiguous_star() {
    let lines = run(
        "import { shared, onlyA, onlyB } from 'm'; console.log(shared, onlyA, onlyB);",
        &[
            (
                "m",
                "export { shared } from 'a'; export * from 'a'; export * from 'b';",
            ),
            ("a", "export const shared = 1; export const onlyA = 2;"),
            ("b", "export const shared = 3; export const onlyB = 4;"),
        ],
    );
    assert_eq!(lines, vec!["1 2 4"]);
}

#[test]
fn star_export_never_forwards_default_to_namespace() {
    let lines = run(
        "import * as ns from 'm'; console.log(Object.keys(ns).join(','), ns.default);",
        &[
            ("m", "export * from 'a';"),
            ("a", "export const v = 1; export default 2;"),
        ],
    );
    assert_eq!(lines, vec!["v undefined"]);
}

// ---- default exports ----

#[test]
fn default_alias_export_is_live() {
    // `export { v as default }` exports a binding, unlike `export default expr`
    // which captures a value, so the importer observes later assignments.
    let lines = run(
        "import d, { bump } from 'm'; console.log(d); bump(); console.log(d);",
        &[(
            "m",
            "export let v = 5; export function bump() { v += 1; } export { v as default };",
        )],
    );
    assert_eq!(lines, vec!["5", "6"]);
}

#[test]
fn combined_default_named_and_namespace_imports() {
    let lines = run(
        "import d, { x } from 'm'; import e, * as ns from 'n'; console.log(d, x, e, ns.y);",
        &[
            ("m", "export default 1; export const x = 2;"),
            ("n", "export default 3; export const y = 4;"),
        ],
    );
    assert_eq!(lines, vec!["1 2 3 4"]);
}

// ---- cyclic TDZ ----

#[test]
fn cyclic_import_binding_resolves_and_stays_live() {
    // A binding imported while the provider is still loading is a deferred
    // placeholder: reading it after evaluation returns the initialized value,
    // and subsequent writes in the provider remain visible.
    let lines = run(
        "import { read, callBump } from 'a'; import { check } from 'b';
         console.log(check()); console.log(read()); callBump(); console.log(read());",
        &[
            (
                "a",
                "import { v, bump } from 'b';
                 export function read() { return v; }
                 export function callBump() { bump(); }",
            ),
            (
                "b",
                "import { read } from 'a'; export let v = 1;
                 export function bump() { v++; }
                 export function check() { return typeof read; }",
            ),
        ],
    );
    assert_eq!(lines, vec!["function", "1", "2"]);
}

// ---- top-level await + Promise/dynamic import coordination ----

#[test]
fn dynamic_import_inside_top_level_await_module() {
    let lines = run(
        "import { v, order } from 'm'; console.log(v, order.join(','));",
        &[
            (
                "m",
                "const ns = await import('d'); export const v = ns.v; export const order = ['before', ns.tag, 'after'];",
            ),
            ("d", "export const v = 6; export const tag = 'loaded';"),
        ],
    );
    assert_eq!(lines, vec!["6 before,loaded,after"]);
}

#[test]
fn top_level_await_promise_chain_runs_in_order() {
    let lines = run(
        "import { log } from 'm'; console.log(log.join(','));",
        &[(
            "m",
            "export const log = [];
             await Promise.resolve(1).then(v => log.push(v));
             await new Promise(r => { log.push(2); r(); });
             log.push(3);",
        )],
    );
    assert_eq!(lines, vec!["1,2,3"]);
}

#[test]
fn dynamic_import_of_missing_module_rejects_with_error() {
    let res = run_result("import('missing').catch(e => console.log(e.name));", &[]);
    assert!(res.is_ok());
    assert_eq!(res.unwrap(), vec!["TypeError"]);
}

// ---- ES2022 namespace exotic object: [[GetOwnProperty]] / [[IsExtensible]]
//     / [[DefineOwnProperty]] (crash31-09) ----

#[test]
fn namespace_own_property_is_writable_data_descriptor_with_live_value() {
    // Module namespace exotic [[GetOwnProperty]] must return a data
    // descriptor (not an accessor descriptor) with value = current binding
    // value, writable/enumerable true and configurable false.
    let lines = run(
        "import * as ns from 'm';
         var d = Object.getOwnPropertyDescriptor(ns, 'x');
         console.log(typeof d.value, d.value, d.writable, d.enumerable, d.configurable, typeof d.get);
         ns.bump();
         console.log(Object.getOwnPropertyDescriptor(ns, 'x').value);",
        &[(
            "m",
            "export let x = 1; export function bump() { x = 2; }",
        )],
    );
    assert_eq!(lines, vec!["number 1 true true false undefined", "2"]);
}

#[test]
fn namespace_is_not_extensible() {
    let lines = run(
        "import * as ns from 'm'; console.log(Object.isExtensible(ns), Reflect.isExtensible(ns));",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(lines, vec!["false false"]);
}

#[test]
fn namespace_delete_rejects_exports_but_allows_absent_keys() {
    let lines = run(
        "import * as ns from 'm';
         console.log(Reflect.deleteProperty(ns, 'x'));
         try { delete ns.x; console.log('no-throw'); } catch (e) { console.log(e.name); }
         console.log(ns.x, Reflect.deleteProperty(ns, 'missing'));",
        &[("m", "export const x = 7;")],
    );
    assert_eq!(lines, vec!["false", "TypeError", "7 true"]);
}

#[test]
fn namespace_define_property_accepts_no_change_only() {
    let lines = run(
        "import * as ns from 'm';
         console.log(Reflect.defineProperty(ns, 'x', {}));
         console.log(Object.defineProperty(ns, 'x', {}) === ns);
         console.log(Reflect.defineProperty(ns, 'x', {value: 99}));
         console.log(Reflect.defineProperty(ns, 'missing', {}));
         console.log(Reflect.defineProperty(ns, Symbol.toStringTag,
           {value: 'Module', writable: false, enumerable: false, configurable: false}));
         console.log(Reflect.defineProperty(ns, Symbol.toStringTag, {value: 'other'}));",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(
        lines,
        vec!["true", "true", "false", "false", "true", "false"]
    );
}

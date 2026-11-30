// 譛蟆城剞縺ｮ ES modules (import/export) 縺ｮ parse繝ｻ螳溯｡後ユ繧ｹ繝医・
use starail_engine::ast::{ImportBinding, Stmt};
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

#[test]
fn parse_import_and_export() {
    let ast = starail_engine::parse("import { a as b } from 'm'; export const x = 1;").unwrap();
    assert!(matches!(
        &ast[0],
        Stmt::Import { source, bindings }
            if source == "m"
                && matches!(&bindings[0], ImportBinding::Named { imported, local } if imported == "a" && local == "b")
    ));
    // `export const x = 1` -> 螳｣險 + ExportNamed 縺ｮ2譁・(scoped 縺ｧ縺ｪ縺・Block)縲・
    assert!(matches!(
        &ast[1],
        Stmt::Block { body, scoped: false }
            if body.len() == 2
                && matches!(&body[1], Stmt::ExportNamed { names, source }
                    if source.is_none() && names[0].0 == "x" && names[0].1 == "x")
    ));
}

#[test]
fn parse_default_namespace_and_side_effect_imports() {
    let ast = starail_engine::parse(
        "import d from 'a'; import * as ns from 'b'; import 'c'; export default 1; export * from 'd';",
    )
    .unwrap();
    assert!(matches!(&ast[0], Stmt::Import { bindings, .. } if matches!(&bindings[0], ImportBinding::Default { local } if local == "d")));
    assert!(matches!(&ast[1], Stmt::Import { bindings, .. } if matches!(&bindings[0], ImportBinding::Namespace { local } if local == "ns")));
    assert!(matches!(&ast[2], Stmt::Import { bindings, .. } if bindings.is_empty()));
    assert!(matches!(&ast[3], Stmt::ExportDefault { .. }));
    assert!(matches!(&ast[4], Stmt::ExportAll { source, namespace } if source == "d" && namespace.is_none()));
}

#[test]
fn named_import_export() {
    let lines = run(
        "import { x } from 'm'; console.log(x);",
        &[("m", "export const x = 42;")],
    );
    assert_eq!(lines, vec!["42"]);
}

#[test]
fn aliased_import_export() {
    let lines = run(
        "import { y as z } from 'm'; console.log(z);",
        &[("m", "const y = 7; export { y };")],
    );
    assert_eq!(lines, vec!["7"]);
}

#[test]
fn default_import_export() {
    let lines = run("import d from 'm'; console.log(d);", &[("m", "export default 9;")]);
    assert_eq!(lines, vec!["9"]);
}

#[test]
fn default_named_function_export() {
    let lines = run(
        "import d from 'm'; console.log(d());",
        &[("m", "export default function foo() { return 6; }")],
    );
    assert_eq!(lines, vec!["6"]);
}

#[test]
fn namespace_import() {
    let lines = run(
        "import * as ns from 'm'; console.log(ns.a, ns.b);",
        &[("m", "export const a = 1; export const b = 2;")],
    );
    assert_eq!(lines, vec!["1 2"]);
}

#[test]
fn side_effect_import_evaluates_once() {
    let lines = run(
        "import 'm'; import 'm'; console.log('after');",
        &[("m", "console.log('side');")],
    );
    assert_eq!(lines, vec!["side", "after"]);
}

#[test]
fn exported_function() {
    let lines = run(
        "import { f } from 'm'; console.log(f(3));",
        &[("m", "export function f(x) { return x + 1; }")],
    );
    assert_eq!(lines, vec!["4"]);
}

#[test]
fn reexport_from() {
    let lines = run(
        "import { v } from 'm'; console.log(v);",
        &[
            ("m", "export { a as v } from 'n';"),
            ("n", "export const a = 5;"),
        ],
    );
    assert_eq!(lines, vec!["5"]);
}

#[test]
fn export_star() {
    let lines = run(
        "import { p } from 'm'; console.log(p);",
        &[
            ("m", "export * from 'n';"),
            ("n", "export const p = 11; export default 0;"),
        ],
    );
    assert_eq!(lines, vec!["11"]);
}

#[test]
fn export_star_as_namespace() {
    let lines = run(
        "import { ns } from 'm'; console.log(ns.a, ns.b);",
        &[
            ("m", "export * as ns from 'n';"),
            ("n", "export const a = 1; export const b = 2;"),
        ],
    );
    assert_eq!(lines, vec!["1 2"]);
}

#[test]
fn export_as_default_alias() {
    let lines = run(
        "import d from 'm'; console.log(d);",
        &[("m", "const v = 21; export { v as default };")],
    );
    assert_eq!(lines, vec!["21"]);
}

#[test]
fn default_class_export() {
    let lines = run(
        "import C from 'm'; console.log(new C().v);",
        &[("m", "export default class { constructor() { this.v = 8; } }")],
    );
    assert_eq!(lines, vec!["8"]);
}

#[test]
fn chained_imports() {
    let lines = run(
        "import { final } from 'a'; console.log(final);",
        &[
            ("a", "export { v as final } from 'b';"),
            ("b", "import { x } from 'c'; export const v = x * 2;"),
            ("c", "export const x = 5;"),
        ],
    );
    assert_eq!(lines, vec!["10"]);
}

#[test]
fn cyclic_import_terminates() {
    let lines = run(
        "import { a } from 'm1'; console.log(a);",
        &[
            ("m1", "import { b } from 'm2'; export const a = 1;"),
            ("m2", "import { a } from 'm1'; export const b = 2;"),
        ],
    );
    assert_eq!(lines, vec!["1"]);
}

#[test]
fn eval_module_as_entry() {
    let mut vm = Vm::new(RecordHost::new());
    vm.register_module("m", "export const x = 1; console.log('entry');");
    vm.eval_module("m").unwrap();
    assert_eq!(vm.host().lines, vec!["entry"]);
}

#[test]
fn reregister_module_replaces_source() {
    let mut vm = Vm::new(RecordHost::new());
    vm.register_module("m", "export const x = 1;");
    vm.run_source("import { x } from 'm'; console.log(x);").unwrap();
    vm.register_module("m", "export const x = 2;");
    vm.run_source("import { x } from 'm'; console.log(x);").unwrap();
    assert_eq!(vm.host().lines, vec!["1", "2"]);
}

#[test]
fn missing_module_is_an_error() {
    let mut vm = Vm::new(RecordHost::new());
    assert!(vm.run_source("import 'missing';").is_err());
}

#[test]
fn module_bindings_are_isolated() {
    // module 蜀・・繝ｭ繝ｼ繧ｫ繝ｫ螟画焚縺ｯ entry 縺ｮ繧ｰ繝ｭ繝ｼ繝舌Ν縺ｸ貍上ｌ縺ｪ縺・・
    let lines = run(
        "import { x } from 'm'; console.log(typeof secret);",
        &[("m", "const secret = 1; export const x = 2;")],
    );
    assert_eq!(lines, vec!["undefined"]);
}

// ---- module conformance: live bindings / namespace / errors ----

#[test]
fn named_import_is_a_live_binding() {
    let lines = run(
        "import { count, inc } from 'm'; console.log(count); inc(); console.log(count); inc(); console.log(count);",
        &[("m", "export let count = 0; export function inc() { count++; }")],
    );
    assert_eq!(lines, vec!["0", "1", "2"]);
}

#[test]
fn namespace_properties_are_live() {
    let lines = run(
        "import * as ns from 'm'; console.log(ns.value); ns.set(7); console.log(ns.value);",
        &[(
            "m",
            "export let value = 1; export function set(v) { value = v; }",
        )],
    );
    assert_eq!(lines, vec!["1", "7"]);
}

#[test]
fn reexport_preserves_live_binding() {
    let lines = run(
        "import { value, bump } from 'a'; console.log(value); bump(); console.log(value);",
        &[
            ("a", "export { value, bump } from 'b';"),
            (
                "b",
                "export let value = 3; export function bump() { value += 2; }",
            ),
        ],
    );
    assert_eq!(lines, vec!["3", "5"]);
}

#[test]
fn namespace_has_module_tag_and_sorted_keys() {
    let lines = run(
        "import * as ns from 'm'; console.log(ns[Symbol.toStringTag]); console.log(Object.keys(ns).join(','));",
        &[("m", "export const b = 2; export const a = 1;")],
    );
    assert_eq!(lines, vec!["Module", "a,b"]);
}

#[test]
fn export_star_as_namespace_is_live() {
    let lines = run(
        "import { ns } from 'm'; console.log(ns.value); ns.set(9); console.log(ns.value);",
        &[
            ("m", "export * as ns from 'n';"),
            (
                "n",
                "export let value = 4; export function set(v) { value = v; }",
            ),
        ],
    );
    assert_eq!(lines, vec!["4", "9"]);
}

#[test]
fn default_reexport() {
    let lines = run(
        "import d from 'a'; console.log(d);",
        &[
            ("a", "export { default } from 'b';"),
            ("b", "export default 42;"),
        ],
    );
    assert_eq!(lines, vec!["42"]);
}

#[test]
fn imported_binding_is_readonly() {
    let res = run_result(
        "import { x } from 'm'; x = 2;",
        &[("m", "export let x = 1;")],
    );
    assert!(res.is_err());
}

#[test]
fn namespace_properties_are_readonly() {
    let res = run_result(
        "import * as ns from 'm'; ns.x = 2;",
        &[("m", "export let x = 1;")],
    );
    assert!(res.is_err());
}

#[test]
fn missing_named_export_is_an_error() {
    let res = run_result(
        "import { nope } from 'm'; console.log('unreachable');",
        &[("m", "export const yes = 1;")],
    );
    assert!(res.is_err());
}

#[test]
fn missing_default_export_is_an_error() {
    let res = run_result("import d from 'm';", &[("m", "export const yes = 1;")]);
    assert!(res.is_err());
}

#[test]
fn reexport_of_missing_name_is_an_error() {
    let res = run_result(
        "import { x } from 'a';",
        &[
            ("a", "export { nope } from 'b';"),
            ("b", "export const yes = 1;"),
        ],
    );
    assert!(res.is_err());
}

#[test]
fn module_evaluation_error_is_cached() {
    let mut vm = Vm::new(RecordHost::new());
    vm.register_module("m", "console.log('run'); throw new Error('boom');");
    assert!(vm.run_source("import 'm';").is_err());
    assert!(vm.run_source("import 'm';").is_err());
    // 失敗した module は再評価されない (副作用は1回だけ)。
    assert_eq!(vm.host().lines, vec!["run"]);
}

#[test]
fn module_syntax_error_propagates() {
    let mut vm = Vm::new(RecordHost::new());
    vm.register_module("bad", "export const = ;");
    assert!(vm.run_source("import 'bad';").is_err());
}

// ---- SE-EARLY: module early errors / ambiguous export * / cyclic TDZ ----

#[test]
fn duplicate_export_names_are_early_errors() {
    let res = run_result("import 'm';", &[("m", "const x = 1; export { x }; export { x };")]);
    assert!(res.is_err());
}

#[test]
fn duplicate_default_export_name_is_an_early_error() {
    let res = run_result(
        "import 'm';",
        &[("m", "const x = 1; export default 2; export { x as default };")],
    );
    assert!(res.is_err());
}

#[test]
fn duplicate_import_local_bindings_are_early_errors() {
    let res = run_result(
        "import { x } from 'a'; import { x } from 'b'; console.log(x);",
        &[("a", "export const x = 1;"), ("b", "export const x = 2;")],
    );
    assert!(res.is_err());
}

#[test]
fn import_binding_conflicting_with_declaration_is_an_early_error() {
    let res = run_result(
        "import { x } from 'a'; const x = 1;",
        &[("a", "export const x = 2;")],
    );
    assert!(res.is_err());
}

#[test]
fn duplicate_reexport_names_are_early_errors() {
    let res = run_result(
        "import 'm';",
        &[
            ("m", "export { a as x } from 'a'; export { b as x } from 'b';"),
            ("a", "export const a = 1;"),
            ("b", "export const b = 2;"),
        ],
    );
    assert!(res.is_err());
}

#[test]
fn ambiguous_star_export_names_are_excluded() {
    let lines = run(
        "import * as ns from 'm'; console.log(Object.keys(ns).join(','));",
        &[
            ("m", "export * from 'a'; export * from 'b';"),
            ("a", "export const shared = 1; export const onlyA = 2;"),
            ("b", "export const shared = 3; export const onlyB = 4;"),
        ],
    );
    assert_eq!(lines, vec!["onlyA,onlyB"]);

    let res = run_result(
        "import { shared } from 'm';",
        &[
            ("m", "export * from 'a'; export * from 'b';"),
            ("a", "export const shared = 1;"),
            ("b", "export const shared = 3;"),
        ],
    );
    assert!(res.is_err());
}

#[test]
fn explicit_export_overrides_ambiguous_star() {
    let lines = run(
        "import { shared } from 'm'; console.log(shared);",
        &[
            ("m", "export const shared = 9; export * from 'a'; export * from 'b';"),
            ("a", "export const shared = 1;"),
            ("b", "export const shared = 3;"),
        ],
    );
    assert_eq!(lines, vec!["9"]);
}

#[test]
fn star_exports_pointing_to_same_binding_are_not_ambiguous() {
    let lines = run(
        "import { shared } from 'm'; console.log(shared);",
        &[
            ("m", "export * from 'a'; export * from 'b';"),
            ("a", "export { shared } from 'c';"),
            ("b", "export { shared } from 'c';"),
            ("c", "export const shared = 5;"),
        ],
    );
    assert_eq!(lines, vec!["5"]);
}

#[test]
fn nested_star_exports_of_same_module_are_not_ambiguous() {
    let lines = run(
        "import * as ns from 'm'; console.log(Object.keys(ns).join(','));",
        &[
            ("m", "export * from 'a'; export * from 'b';"),
            ("a", "export * from 'shared';"),
            ("b", "export * from 'shared';"),
            ("shared", "export const dup = 1; export const keep = 2;"),
        ],
    );
    assert_eq!(lines, vec!["dup,keep"]);
}

#[test]
fn cyclic_import_reads_uninitialized_binding_as_tdz_error() {
    let res = run_result(
        "import { a } from 'm1'; console.log(a);",
        &[
            ("m1", "import { b } from 'm2'; export const a = b;"),
            ("m2", "import { a } from 'm1'; export const b = a;"),
        ],
    );
    let err = res.unwrap_err();
    assert!(err.contains("before initialization"), "unexpected error: {err}");
}

#[test]
fn cyclic_import_can_read_live_binding_after_initialization() {
    // import は本文より前に評価される (spec)。循環先の関数は、呼出時点で
    // 初期化済みの live binding を読むことができる。
    let lines = run(
        "import { c } from 'm1'; console.log(c);",
        &[
            (
                "m1",
                "import { getB } from 'm2'; export const a = 1; export const c = getB();",
            ),
            (
                "m2",
                "import { a } from 'm1'; export function getB() { return a + 1; }",
            ),
        ],
    );
    assert_eq!(lines, vec!["2"]);
}

#[test]
fn deferred_cyclic_reexport_resolves_after_initialization() {
    let lines = run(
        "import { b } from 'm1'; console.log(b);",
        &[
            ("m1", "export { b } from 'm2';"),
            ("m2", "export { a } from 'm1'; export const b = 7;"),
        ],
    );
    assert_eq!(lines, vec!["7"]);
}

// ---- modules-conformance2: ordering / namespace / dynamic import / import.meta / TLA ----

#[test]
fn static_import_is_hoisted_before_module_body() {
    let lines = run(
        "import { v } from 'm'; console.log('entry', v);",
        &[
            (
                "m",
                "console.log('body-before'); import 'dep'; console.log('body-after'); export const v = 1;",
            ),
            ("dep", "console.log('dep');"),
        ],
    );
    assert_eq!(lines, vec!["dep", "body-before", "body-after", "entry 1"]);
}

#[test]
fn export_from_is_hoisted_before_module_body() {
    let lines = run(
        "import { v } from 'm'; console.log(v);",
        &[
            ("m", "console.log('body'); export { v } from 'dep';"),
            ("dep", "console.log('dep'); export const v = 5;"),
        ],
    );
    assert_eq!(lines, vec!["dep", "body", "5"]);
}

#[test]
fn namespace_objects_are_identical_per_module() {
    let lines = run(
        "import * as ns from 'm'; import * as ns2 from 'm'; console.log(ns === ns2);",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(lines, vec!["true"]);
}

#[test]
fn dynamic_import_resolves_same_namespace_as_static_import() {
    let lines = run(
        "import * as ns from 'm'; import('m').then(d => console.log(ns === d));",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(lines, vec!["true"]);
}

#[test]
fn dynamic_import_returns_fresh_promise() {
    let lines = run(
        "const p = import('m'); const q = import('m'); console.log(p === q); p.then(a => q.then(b => console.log(a === b)));",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(lines, vec!["false", "true"]);
}

#[test]
fn dynamic_import_rejection_reason_is_error() {
    let lines = run(
        "import('missing').then(() => console.log('no')).catch(e => console.log(e.name, typeof e.message));",
        &[],
    );
    assert_eq!(lines, vec!["TypeError string"]);
}

#[test]
fn dynamic_import_caches_evaluation_failure() {
    let lines = run(
        "import('bad').catch(e => console.log('first', e.name)); import('bad').catch(e => console.log('second', e.name));",
        &[("bad", "console.log('run'); throw new Error('boom');")],
    );
    assert_eq!(lines, vec!["run", "first TypeError", "second TypeError"]);
}

#[test]
fn namespace_exotic_object_invariants() {
    let lines = run(
        "import * as ns from 'm';
         console.log(Object.getPrototypeOf(ns) === null);
         console.log(Reflect.preventExtensions(ns), Reflect.defineProperty(ns, 'x', {value: 1}), Reflect.deleteProperty(ns, 'x'), Reflect.setPrototypeOf(ns, null));
         try { Object.preventExtensions(ns); } catch (e) { console.log(e.name); }
         try { Object.defineProperty(ns, 'x', {value: 1}); } catch (e) { console.log(e.name); }
         try { delete ns.x; } catch (e) { console.log(e.name); }
         try { Object.setPrototypeOf(ns, null); } catch (e) { console.log(e.name); }",
        &[("m", "export const x = 1;")],
    );
    // `Reflect.defineProperty(ns, 'x', {value: 1})` requests no change because
    // the binding already holds 1, so it succeeds (and the Object form does
    // not throw).  All three integrity/deletion/setPrototypeOf operations
    // still fail as required by the namespace exotic internal methods.
    assert_eq!(
        lines,
        vec!["true", "false true false false", "TypeError", "TypeError", "TypeError"]
    );
}

#[test]
fn namespace_own_property_descriptor_is_data_property() {
    // [[GetOwnProperty]] reports a data descriptor whose value tracks the
    // live binding, not the internal accessor used to implement liveness.
    let lines = run(
        "import * as ns from 'm'; const d = Object.getOwnPropertyDescriptor(ns, 'x'); console.log(typeof d.get, typeof d.value, d.set === undefined, d.writable, d.enumerable, d.configurable);",
        &[("m", "export const x = 1;")],
    );
    assert_eq!(lines, vec!["undefined number true true true false"]);
}

#[test]
fn import_meta_url_and_identity() {
    let lines = run(
        "import { u, same } from 'm'; console.log(u); console.log(same());",
        &[(
            "m",
            "export const u = import.meta.url; export function same() { return import.meta === import.meta; }",
        )],
    );
    assert_eq!(lines, vec!["m", "true"]);
}

#[test]
fn module_top_level_await_resolves_before_importer_continues() {
    let lines = run(
        "import { v, order } from 'm'; console.log(v, order.join(','));",
        &[(
            "m",
            "const order = ['start']; export const v = await Promise.resolve(42); order.push('end'); export { order };",
        )],
    );
    assert_eq!(lines, vec!["42 start,end"]);
}

#[test]
fn dynamic_import_of_top_level_await_module() {
    let lines = run(
        "import('m').then(ns => console.log(ns.v));",
        &[("m", "export const v = await Promise.resolve(7);")],
    );
    assert_eq!(lines, vec!["7"]);
}

#[test]
fn duplicate_default_exports_are_early_errors() {
    let res = run_result("import 'm';", &[("m", "export default 1; export default 2;")]);
    assert!(res.is_err());
}

#[test]
fn duplicate_import_local_alias_is_an_early_error() {
    let res = run_result(
        "import { x as y, z as y } from 'm';",
        &[("m", "export const x = 1; export const z = 2;")],
    );
    assert!(res.is_err());
}

#[test]
fn cyclic_tdz_applies_to_typeof() {
    let res = run_result(
        "import { a } from 'm1'; console.log(a);",
        &[
            ("m1", "import { b } from 'm2'; export const a = typeof b;"),
            ("m2", "import { a } from 'm1'; export const b = a;"),
        ],
    );
    assert!(res.is_err());
    assert!(res.unwrap_err().contains("before initialization"));
}

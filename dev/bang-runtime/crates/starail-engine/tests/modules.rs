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


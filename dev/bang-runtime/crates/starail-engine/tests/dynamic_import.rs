// 動的 import() / import.meta の動作確認 (Promise + modules 統合基盤の上)。
use starail_engine::ast::{Expr, Stmt};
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
fn parse_dynamic_import_and_import_meta() {
    let ast = starail_engine::parse("import('m'); console.log(import.meta.url);").unwrap();
    assert!(matches!(&ast[0], Stmt::Expression(Expr::ImportDynamic(_))));
    assert!(matches!(
        &ast[1],
        Stmt::Expression(Expr::Call { args, .. })
            if matches!(&args[0],
                Expr::Member { object, .. } if matches!(object.as_ref(), Expr::ImportMeta))
    ));
}

#[test]
fn dynamic_import_resolves_to_namespace() {
    let lines = run(
        "import('m').then((ns) => console.log(ns.x, ns.default));",
        &[("m", "export const x = 42; export default 7;")],
    );
    assert_eq!(lines, vec!["42 7"]);
}

#[test]
fn dynamic_import_reaction_is_a_microtask() {
    let lines = run(
        "import('m').then(() => console.log('then')); console.log('sync');",
        &[("m", "console.log('eval');")],
    );
    // module 本体は同期評価、Promise 反応は同期コードの後。
    assert_eq!(lines, vec!["eval", "sync", "then"]);
}

#[test]
fn await_dynamic_import() {
    let lines = run(
        "async function f() { const ns = await import('m'); console.log(ns.v); } f();",
        &[("m", "export const v = 11;")],
    );
    assert_eq!(lines, vec!["11"]);
}

#[test]
fn dynamic_import_uses_runtime_specifier() {
    let lines = run(
        "const name = 'm'; import(name).then((ns) => console.log(ns.v));",
        &[("m", "export const v = 3;")],
    );
    assert_eq!(lines, vec!["3"]);
}

#[test]
fn dynamic_import_evaluates_module_once() {
    let lines = run(
        "import('m').then(() => import('m')).then(() => console.log('done'));",
        &[("m", "console.log('side');")],
    );
    assert_eq!(lines, vec!["side", "done"]);
}

#[test]
fn missing_module_rejects_instead_of_throwing() {
    // rejection reason は文字列ではなく TypeError オブジェクト (spec 準拠)。
    let lines = run(
        "import('missing').catch((e) => console.log('caught', e.name, e.message));",
        &[],
    );
    assert_eq!(lines, vec!["caught TypeError Module not found: missing"]);
}

#[test]
fn module_error_rejects_the_import_promise() {
    let lines = run(
        "import('bad').catch((e) => console.log('caught')); console.log('sync');",
        &[("bad", "throw new Error('boom');")],
    );
    assert_eq!(lines, vec!["sync", "caught"]);
}

#[test]
fn dynamic_namespace_exports_are_live() {
    let lines = run(
        "import('m').then((ns) => { console.log(ns.value); ns.set(9); console.log(ns.value); });",
        &[(
            "m",
            "export let value = 4; export function set(v) { value = v; }",
        )],
    );
    assert_eq!(lines, vec!["4", "9"]);
}

#[test]
fn import_meta_url_is_the_registered_specifier() {
    let lines = run(
        "import { url } from 'm'; console.log(url);",
        &[("m", "export const url = import.meta.url;")],
    );
    assert_eq!(lines, vec!["m"]);
}

#[test]
fn import_meta_url_in_entry_is_a_sentinel() {
    let lines = run("console.log(import.meta.url);", &[]);
    assert_eq!(lines, vec!["<entry>"]);
}

#[test]
fn import_meta_is_bound_to_the_defining_module() {
    let lines = run(
        "import { url, same } from 'm'; console.log(url(), same());",
        &[(
            "m",
            "export function url() { return import.meta.url; }\n\
             export function same() { return import.meta === import.meta; }",
        )],
    );
    // entry から呼び出しても定義元 module の url と同一オブジェクトが見える。
    assert_eq!(lines, vec!["m true"]);
}

#[test]
fn import_meta_is_stable_across_async_callbacks() {
    let lines = run(
        "async function f() { await null; console.log(import.meta.url); } f();",
        &[],
    );
    assert_eq!(lines, vec!["<entry>"]);
}

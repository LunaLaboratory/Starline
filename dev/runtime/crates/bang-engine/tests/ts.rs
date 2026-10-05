// TypeScript: 型消去して Bang内部AST へ落ちることを確認する。
use bang_engine::capi::run_source_ts_stdhost;

fn run(src: &str) {
    if let Err(e) = run_source_ts_stdhost(src) {
        panic!("TS実行エラー: {e}\n--- source ---\n{src}");
    }
}

#[test]
fn type_annotations_are_erased() {
    run("const n: number = 1; function f(a: string): number { return 1; } console.log(n);");
}

#[test]
fn interface_and_type_alias_are_dropped() {
    run("interface P { x: number; }\ntype T = number;\nconsole.log(2);");
}

#[test]
fn as_expression_is_stripped() {
    run("const v = ({ x: 3 } as { x: number }).x; console.log(v);");
}

#[test]
fn generic_call_is_stripped() {
    run("function id<T>(x: T): T { return x; }\nconsole.log(id<number>(7));");
}

#[test]
fn ts_control_flow_and_functions() {
    run(
        "interface Item { v: number; }\nfunction sum(xs: Item[]): number {\n  let t = 0;\n  for (const x of xs) { t = t + x.v; }\n  return t;\n}\nconsole.log(sum([{ v: 1 }, { v: 2 }]));",
    );
}

#[test]
fn ts_ternary_and_try() {
    run("const n: number = 4;\nconsole.log(n > 3 ? \"hi\" : \"lo\");\ntry { throw 1; } catch (e) { console.log(e); }");
}

#[test]
fn enum_is_not_supported_yet() {
    assert!(run_source_ts_stdhost("enum E { A, B }").is_err());
}

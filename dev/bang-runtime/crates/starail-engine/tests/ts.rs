// TypeScript: 型消去して Bang内部AST へ落ちることを確認する。
use starail_engine::capi::run_source_ts_stdhost;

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
fn numeric_enum_expands_with_reverse_mapping() {
    run("enum Color { Red, Green, Blue }\nconsole.log(Color.Red);\nconsole.log(Color.Green);\nconsole.log(Color[1]);");
}

#[test]
fn enum_with_explicit_values() {
    run("enum E { A = 5, B, C = 10 }\nconsole.log(E.A);\nconsole.log(E.B);\nconsole.log(E[10]);");
}

#[test]
fn string_enum_has_no_reverse_mapping() {
    run("enum S { A = \"a\", B = \"b\" }\nconsole.log(S.A);\nconsole.log(S.B);");
}

#[test]
fn enum_inside_namespace_like_usage() {
    run("enum Level { Low = 1, High = 2 }\nlet l = Level.High;\nconsole.log(l);");
}

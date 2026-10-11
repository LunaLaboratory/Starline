//! Normal cases: every supported TypeScript feature must produce the
//! expected JavaScript output (SPEC.md "Codegen policy").

use swcmini::compile;

fn ok(src: &str) -> String {
    match compile(src) {
        Ok(js) => js,
        Err(e) => panic!("expected success for {:?}, got: {}", src, e.render("in.ts")),
    }
}

fn eq(src: &str, expected: &str) {
    let js = ok(src);
    assert_eq!(js, expected, "input:\n{}\n--- output was:\n{}", src, js);
}

#[test]
fn let_const_var_declarations() {
    eq("let a = 1;\n", "let a = 1;\n");
    eq("const b: string = \"x\";\n", "const b = \"x\";\n");
    eq("var c = 1, d = 2;\n", "var c = 1, d = 2;\n");
    eq("let e: number;\n", "let e;\n");
    eq("let f: number = 1;\nlet g = f + 1;\n", "let f = 1;\nlet g = f + 1;\n");
}

#[test]
fn definite_assignment_is_erased() {
    eq("let x!: number;\nx = 1;\n", "let x;\nx = 1;\n");
}

#[test]
fn function_declaration_erases_annotations() {
    eq(
        "function add(a: number, b: number): number {\n  return a + b;\n}\n",
        "function add(a, b) {\n  return a + b;\n}\n",
    );
    eq(
        "function id<T>(x: T): T {\n  return x;\n}\n",
        "function id(x) {\n  return x;\n}\n",
    );
}

#[test]
fn async_function() {
    eq(
        "async function f(a: string): Promise<void> {\n  return;\n}\n",
        "async function f(a) {\n  return;\n}\n",
    );
}

#[test]
fn overload_signatures_are_dropped() {
    eq(
        "function f(a: number): number;\nfunction f(a: string): string;\nfunction f(a: any): any {\n  return a;\n}\n",
        "function f(a) {\n  return a;\n}\n",
    );
    // A signature-only overload set emits nothing at all.
    eq("function f(a: number): number;\n", "");
}

#[test]
fn parameters_keep_defaults_and_rest() {
    eq(
        "function f(a: number, b: string = \"x\", ...rest: number[]): void {}\n",
        "function f(a, b = \"x\", ...rest) {}\n",
    );
    // The `?` optional marker is erased.
    eq("function f(a?: number) {}\n", "function f(a) {}\n");
}

#[test]
fn arrow_functions() {
    eq("const inc = (n: number): number => n + 1;\n", "const inc = (n) => n + 1;\n");
    eq("const f = (n) => { return n; };\n", "const f = (n) => {\n  return n;\n};\n");
    eq("const g = x => x * 2;\n", "const g = (x) => x * 2;\n");
    eq("const h = () => ({ a: 1 });\n", "const h = () => ({ a: 1 });\n");
    eq("const k = async (a) => a;\n", "const k = async (a) => a;\n");
}

#[test]
fn interface_is_erased() {
    eq(
        "interface Point {\n  x: number;\n  y: number;\n}\nconst p: Point = { x: 1, y: 2 };\n",
        "const p = { x: 1, y: 2 };\n",
    );
}

#[test]
fn interface_advanced_forms_parse_and_erase() {
    eq(
        "interface Box<T> extends Base, Other<T> {\n  readonly size: number;\n  name?: string;\n  method(a: T): void;\n  [key: string]: unknown;\n  (a: number): string;\n  new (b: string): Box<T>;\n  get value(): number;\n}\n",
        "",
    );
}

#[test]
fn type_alias_is_erased() {
    eq("type Id = string | number;\nconst id: Id = 1;\n", "const id = 1;\n");
    eq(
        "type Pair<A, B> = { first: A; second: B };\ntype Fn = (a: string) => void;\n",
        "",
    );
}

#[test]
fn declare_is_erased() {
    eq("declare const VERSION: string;\ndeclare function log(m: string): void;\n", "");
    eq("declare interface I { a: number }\n", "");
    eq("declare enum E { A }\n", "");
}

#[test]
fn enum_numeric_lowering() {
    eq(
        "enum Color { Red, Green, Blue }\n",
        "var Color;\n(function (Color) {\n  Color[Color[\"Red\"] = 0] = \"Red\";\n  Color[Color[\"Green\"] = 1] = \"Green\";\n  Color[Color[\"Blue\"] = 2] = \"Blue\";\n})(Color || (Color = {}));\n",
    );
}

#[test]
fn enum_with_initializers() {
    eq(
        "enum Color { Red, Green = 2, Blue = \"blue\" }\n",
        "var Color;\n(function (Color) {\n  Color[Color[\"Red\"] = 0] = \"Red\";\n  Color[Color[\"Green\"] = 2] = \"Green\";\n  Color[\"Blue\"] = \"blue\";\n})(Color || (Color = {}));\n",
    );
}

#[test]
fn const_enum_lowered_like_enum() {
    // const enums are lowered identically (documented deviation: swcmini
    // does not inline member accesses).
    eq(
        "const enum E { A, B }\n",
        "var E;\n(function (E) {\n  E[E[\"A\"] = 0] = \"A\";\n  E[E[\"B\"] = 1] = \"B\";\n})(E || (E = {}));\n",
    );
}

#[test]
fn as_and_non_null_assertions_are_erased() {
    eq("const x = y as number;\n", "const x = y;\n");
    eq("const x = y!;\n", "const x = y;\n");
    eq("const x = (y as any).z!;\n", "const x = y.z;\n");
    eq("const x = [1, 2] as const;\n", "const x = [1, 2];\n");
}

#[test]
fn import_forms() {
    eq("import \"mod\";\n", "import \"mod\";\n");
    eq("import { a, b as c } from \"mod\";\n", "import { a, b as c } from \"mod\";\n");
    eq("import d from \"mod\";\n", "import d from \"mod\";\n");
    eq("import * as ns from \"mod\";\n", "import * as ns from \"mod\";\n");
    eq("import d, { a } from \"mod\";\n", "import d, { a } from \"mod\";\n");
    eq("import d, * as ns from \"mod\";\n", "import d, * as ns from \"mod\";\n");
}

#[test]
fn type_only_imports_are_erased() {
    eq("import type { A } from \"m\";\n", "");
    eq("import { type A, b } from \"m\";\n", "import { b } from \"m\";\n");
    eq("import { type A } from \"m\";\n", "");
    eq("import type A from \"m\";\n", "");
}

#[test]
fn export_forms() {
    eq("export { a, b as c };\n", "export { a, b as c };\n");
    eq("export { a } from \"m\";\n", "export { a } from \"m\";\n");
    eq("export * from \"m\";\n", "export * from \"m\";\n");
    eq("export * as ns from \"m\";\n", "export * as ns from \"m\";\n");
    eq("export default 42;\n", "export default 42;\n");
    eq("export function f() {}\n", "export function f() {}\n");
    eq("export let x = 1;\n", "export let x = 1;\n");
    eq("export default function f() {}\n", "export default function f() {}\n");
}

#[test]
fn type_only_exports_are_erased() {
    eq("export type { A } from \"m\";\n", "");
    eq("export { type A, b };\n", "export { b };\n");
    eq("export { type A };\n", "");
}

#[test]
fn control_flow() {
    eq(
        "if (a > 1) {\n  f();\n} else {\n  g();\n}\n",
        "if (a > 1) {\n  f();\n} else {\n  g();\n}\n",
    );
    eq(
        "if (a) {\n  f();\n} else if (b) {\n  g();\n} else {\n  h();\n}\n",
        "if (a) {\n  f();\n} else if (b) {\n  g();\n} else {\n  h();\n}\n",
    );
    eq("if (a) f();\n", "if (a)\n  f();\n");
    eq("if (a) f(); else g();\n", "if (a)\n  f();\nelse\n  g();\n");
    eq(
        "for (let i = 0; i < 3; i = i + 1) {\n  f(i);\n}\n",
        "for (let i = 0; i < 3; i = i + 1) {\n  f(i);\n}\n",
    );
    eq("for (;;) {\n  f();\n}\n", "for (; ; ) {\n  f();\n}\n");
    eq(
        "for (const x of list) {\n  f(x);\n}\n",
        "for (const x of list) {\n  f(x);\n}\n",
    );
    eq(
        "for (const k in obj) {\n  f(k);\n}\n",
        "for (const k in obj) {\n  f(k);\n}\n",
    );
    eq("while (a) {\n  b();\n}\n", "while (a) {\n  b();\n}\n");
    eq("do {\n  b();\n} while (a);\n", "do {\n  b();\n} while (a);\n");
    eq("return;\n", "return;\n");
    eq("function f() {\n  return 1;\n}\n", "function f() {\n  return 1;\n}\n");
    eq("function f() {\n  return\n  1;\n}\n", "function f() {\n  return;\n  1;\n}\n");
    eq("throw new Error(\"x\");\n", "throw new Error(\"x\");\n");
    eq("for (;;) {\n  break;\n}\n", "for (; ; ) {\n  break;\n}\n");
    eq("for (;;) {\n  continue outer;\n}\n", "for (; ; ) {\n  continue outer;\n}\n");
}

#[test]
fn object_and_array_literals() {
    eq("const o = { a: 1, b: \"x\", c: [1, 2] };\n", "const o = { a: 1, b: \"x\", c: [1, 2] };\n");
    eq("const o = {};\n", "const o = {};\n");
    eq("const o = { a };\n", "const o = { a };\n");
    eq("const a = [1, , 3];\n", "const a = [1, , 3];\n");
    // Trailing commas are semantically irrelevant and are not preserved.
    eq("const a = [1, 2, ];\n", "const a = [1, 2];\n");
    eq("const o = { \"a-b\": 1 };\n", "const o = { [\"a-b\"]: 1 };\n");
    eq("const o = { 0: 1 };\n", "const o = { [0]: 1 };\n");
    eq("const o = { [k]: 1 };\n", "const o = { [k]: 1 };\n");
    eq("const o = { ...rest, a: 1 };\n", "const o = { ...rest, a: 1 };\n");
    eq("const a = [...rest, 1];\n", "const a = [...rest, 1];\n");
}

#[test]
fn methods_getters_setters() {
    eq(
        "const o = { m(a) { return a; } };\n",
        "const o = {\n  m(a) {\n    return a;\n  },\n};\n",
    );
    eq(
        "const o = { get x() { return 1; }, set x(v) {} };\n",
        "const o = {\n  get x() {\n    return 1;\n  },\n  set x(v) {},\n};\n",
    );
}

#[test]
fn member_call_and_new() {
    eq("f();\n", "f();\n");
    eq("a.b.c();\n", "a.b.c();\n");
    eq("a[0].b;\n", "a[0].b;\n");
    eq("new A();\n", "new A();\n");
    eq("new A;\n", "new A;\n");
    eq("new a.b.C(1, 2);\n", "new a.b.C(1, 2);\n");
    eq("f(...args);\n", "f(...args);\n");
    eq("a?.b;\n", "a?.b;\n");
    eq("a?.b();\n", "a?.b();\n");
    eq("a?.[0];\n", "a?.[0];\n");
}

#[test]
fn optional_params_in_types() {
    // Regression: `a?: T` inside type-level parameter lists.
    assert_eq!(compile("type F = (a?: number) => void;\n").expect("fn type"), "");
    assert_eq!(
        compile("interface I { m(a?: number): void }\n").expect("method"),
        ""
    );
    eq(
        "interface I { m(a?: number, b: string): void }\n",
        "",
    );
}

#[test]
fn export_enum_lowers_in_place() {
    eq(
        "export enum E { A, B = 2 }\n",
        "export var E;\n(function (E) {\n  E[E[\"A\"] = 0] = \"A\";\n  E[E[\"B\"] = 2] = \"B\";\n})(E || (E = {}));\n",
    );
    // `export interface` / `export type` erase completely.
    eq("export interface I { a: 1 }\n", "");
    eq("export type T = string;\n", "");
}

#[test]
fn operators_and_precedence_parens() {
    eq("const x = a + b * c;\n", "const x = a + b * c;\n");
    eq("const x = (a + b) * c;\n", "const x = (a + b) * c;\n");
    eq("const x = a - (b - c);\n", "const x = a - (b - c);\n");
    eq("const x = 2 ** 3 ** 2;\n", "const x = 2 ** 3 ** 2;\n");
    eq("const x = !a && b;\n", "const x = !a && b;\n");
    eq("const x = -(-1);\n", "const x = -(-1);\n");
    eq("const x = typeof a === \"string\";\n", "const x = typeof a === \"string\";\n");
    eq("const x = void 0;\n", "const x = void 0;\n");
    eq("const x = delete a.b;\n", "const x = delete a.b;\n");
    eq("const x = a ?? b;\n", "const x = a ?? b;\n");
    eq("const x = (a || b) && c;\n", "const x = (a || b) && c;\n");
    eq("const x = a | b ^ c & d;\n", "const x = a | b ^ c & d;\n");
    eq("const x = 1 << 2 >> 3;\n", "const x = 1 << 2 >> 3;\n");
    eq("const x = a instanceof B;\n", "const x = a instanceof B;\n");
    eq("const x = \"k\" in o;\n", "const x = \"k\" in o;\n");
    eq("const x = a ? b : c ? d : e;\n", "const x = a ? b : c ? d : e;\n");
    eq("const x = (a ? b : c) ? d : e;\n", "const x = (a ? b : c) ? d : e;\n");
    eq("let x = 1;\nx += 2;\nx **= 2;\nx ??= 3;\n", "let x = 1;\nx += 2;\nx **= 2;\nx ??= 3;\n");
    eq("let x = (a = b) = c;\n", "let x = (a = b) = c;\n");
    eq("const x = i++ + ++j;\n", "const x = i++ + ++j;\n");
    eq("const x = (a + b).c;\n", "const x = (a + b).c;\n");
    eq("const x = (function () { return 1; })();\n", "const x = (function () {\n  return 1;\n})();\n");
    eq("const x = (() => 1)();\n", "const x = (() => 1)();\n");
    eq("const x = a, y = b;\n", "const x = a, y = b;\n");
}

#[test]
fn literals() {
    eq("const x = 1;\n", "const x = 1;\n");
    eq("const x = 0xFF;\n", "const x = 0xFF;\n");
    eq("const x = 1e3;\n", "const x = 1e3;\n");
    eq("const x = 1_000;\n", "const x = 1_000;\n");
    eq("const x = 123n;\n", "const x = 123n;\n");
    eq("const x = \"a\\\"b\";\n", "const x = \"a\\\"b\";\n");
    eq("const x = 'a';\n", "const x = \"a\";\n");
    eq("const x = \"\\u{48}\\x49\";\n", "const x = \"HI\";\n");
    eq("const x = true;\nconst y = false;\nconst z = null;\n", "const x = true;\nconst y = false;\nconst z = null;\n");
    eq("this.x = 1;\n", "this.x = 1;\n");
}

#[test]
fn comments_are_dropped() {
    eq("// line\nlet x = 1; // trailing\n/* block */ let y = 2;\n", "let x = 1;\nlet y = 2;\n");
    eq("/* multi\n   line */\nlet x = 1;\n", "let x = 1;\n");
}

#[test]
fn semicolon_policy() {
    // Statements that need one get one...
    eq("let x = 1\n", "let x = 1;\n");
    // ...block-bodied statements never do.
    eq("function f() {}\nif (a) {}\nfor (;;) {}\nwhile (a) {}\n", "function f() {}\nif (a) {}\nfor (; ; ) {}\nwhile (a) {}\n");
    eq("let x = 1;;;\n", "let x = 1;\n");
}

#[test]
fn nested_functions_and_blocks() {
    eq(
        "function outer() {\n  function inner() {\n    return 1;\n  }\n  return inner();\n}\n",
        "function outer() {\n  function inner() {\n    return 1;\n  }\n  return inner();\n}\n",
    );
}

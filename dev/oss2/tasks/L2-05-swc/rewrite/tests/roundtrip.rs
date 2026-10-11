//! Round-trip consistency: parse → erase → codegen → parse.
//!
//! Two invariants are checked for every corpus entry:
//!
//! 1. **Idempotence** — `emit(parse(compile(src))) == compile(src)`: the
//!    printed JavaScript, when compiled again, is byte-identical (boyscout
//!    rule: the printer's output is a fixed point).
//! 2. **AST stability** — `parse(compile(src))` parses to the same AST as the
//!    erased AST of the original source (the printer decides parentheses
//!    purely from precedence, so no spurious or missing parens appear).

use swcmini::{compile, emit, erase, parse};

fn corpus() -> Vec<(&'static str, &'static str)> {
    vec![
        ("empty", ""),
        ("let", "let x = 1;\n"),
        (
            "function",
            "function add(a: number, b: number): number {\n  return a + b;\n}\n",
        ),
        (
            "generics",
            "function id<T>(x: T): T {\n  return x;\n}\nconst a = id<number>(1);\n",
        ),
        (
            "arrows",
            "const f = (a: number): number => a * 2;\nconst g = (b) => {\n  return b;\n};\nconst h = (c) => c;\n",
        ),
        (
            "enum",
            "enum Color { Red, Green = 2, Blue = \"blue\" }\n",
        ),
        (
            "interface+alias",
            "interface P { x: number; y: number }\ntype Q = P[];\nconst p: P = { x: 1, y: 2 };\n",
        ),
        (
            "as+nonnull",
            "const a = x as number;\nconst b = y!;\nconst c = (z as any).w!;\n",
        ),
        (
            "control flow",
            "if (a) {\n  f();\n} else if (b) {\n  g();\n} else {\n  h();\n}\nfor (let i = 0; i < 3; i = i + 1) {\n  f(i);\n}\nwhile (a) {\n  b();\n}\ndo {\n  c();\n} while (d);\nfor (const x of xs) {\n  f(x);\n}\nfor (const k in o) {\n  g(k);\n}\n",
        ),
        (
            "imports/exports",
            "import { a, b as c } from \"m\";\nimport d, * as ns from \"lib\";\nimport type { T } from \"t\";\nexport { a };\nexport * from \"all\";\nexport default f;\nexport function g() {}\nexport const q = 1;\n",
        ),
        (
            "operators",
            "const a = b + c * d - e / f;\nconst g = (h || i) && j;\nconst k = l ?? m;\nconst n = o ? p : q;\nconst r = s ** t ** u;\nconst v = !w && ~x;\nconst y = z++ + ++aa;\nconst ab = ac instanceof B;\nconst ad = \"k\" in ae;\nconst af = ag << 2 >> 3;\nconst ah = ai |= 1;\n",
        ),
        (
            "objects/arrays",
            "const o = { a: 1, b: \"x\", c: [1, , 3], d: { e: true }, ...rest };\nconst p = [1, 2, 3];\nconst q = o.a.b[0].c;\nconst r = new A(1, 2).b;\nconst s = a?.b?.(c);\n",
        ),
        (
            "strings",
            "const a = \"x\";\nconst b = 'y';\nconst c = \"tab\\there\";\nconst d = \"nl\\n\";\nconst e = \"q\\\"q\";\nconst f = \"\\u{48}\\x49\";\n",
        ),
        (
            "comments",
            "// hi\nlet x = 1; /* mid */ let y = 2;\n",
        ),
        (
            "methods",
            "const o = {\n  m(a) {\n    return a;\n  },\n  get x() {\n    return 1;\n  },\n  set x(v) {},\n};\n",
        ),
        (
            "nested functions",
            "function outer() {\n  function inner() {\n    return 1;\n  }\n  return inner();\n}\n",
        ),
        (
            "overloads",
            "function f(a: number): number;\nfunction f(a: string): string;\nfunction f(a: any): any {\n  return a;\n}\n",
        ),
        (
            "declare",
            "declare const V: string;\ndeclare function log(m: string): void;\nlet w = 1;\n",
        ),
        ("semicolons", "let a = 1\nlet b = 2\nf()\n"),
        (
            "unicode",
            "const é = \"日本語\";\nconst λ = (x) => x;\n",
        ),
    ]
}

#[test]
fn compile_is_idempotent_and_ast_stable() {
    for (name, src) in corpus() {
        let js = compile(src).unwrap_or_else(|e| panic!("[{}] compile failed: {}", name, e.to_string_short()));

        // 1. Idempotence: compiling the output again changes nothing.
        let js2 = compile(&js)
            .unwrap_or_else(|e| panic!("[{}] recompile failed: {}\n{}", name, e.to_string_short(), js));
        assert_eq!(js, js2, "[{}] output is not a fixed point", name);

        // 2. The output is already type-free: erasing it changes nothing
        //    observable. (Spans are positions in the *output*, so we compare
        //    the printed text rather than the ASTs.)
        let reparsed = parse(&js).unwrap_or_else(|e| panic!("[{}] parse of output failed: {}", name, e.to_string_short()));
        assert_eq!(
            emit(&erase(reparsed.clone())),
            js,
            "[{}] output still contains TypeScript syntax",
            name
        );

        // 3. Erase + emit equals the pipeline output.
        let erased_src = erase(parse(src).expect("parse src"));
        assert_eq!(emit(&erased_src), js, "[{}] erase+emit != compile", name);

        // 4. emit(parse(js)) == js (printer fixed point at the AST level).
        assert_eq!(emit(&reparsed), js, "[{}] printer is not idempotent", name);
    }
}

#[test]
fn roundtrip_erases_all_type_syntax() {
    for (name, src) in corpus() {
        let js = compile(src).unwrap_or_else(|e| panic!("[{}] {}", name, e.to_string_short()));
        assert!(!js.contains("interface "), "[{}] interface leaked:\n{}", name, js);
        assert!(!js.contains(": number"), "[{}] type annotation leaked:\n{}", name, js);
        // `as` only survives inside import/export specifier lists (`b as c`),
        // never as a TS assertion.
        assert!(!js.contains("as number"), "[{}] as-expression leaked:\n{}", name, js);
        assert!(!js.contains("as any"), "[{}] as-expression leaked:\n{}", name, js);
        assert!(!js.contains("as const"), "[{}] as-const leaked:\n{}", name, js);
        assert!(!js.contains("type {"), "[{}] type specifier leaked:\n{}", name, js);
        assert!(!js.contains("declare "), "[{}] declare leaked:\n{}", name, js);
        assert!(!js.contains(" as const"), "[{}] as-const leaked:\n{}", name, js);
    }
}

#[test]
fn roundtrip_handles_long_flat_chains() {
    // A long left-associative chain must not overflow (parser, transform and
    // printer all handle flat chains without recursion).
    let mut src = String::from("let x = 0");
    for i in 1..3000 {
        src.push_str(&format!(" + {}", i));
    }
    src.push_str(";\n");
    let js = compile(&src).expect("compile long chain");
    let js2 = compile(&js).expect("recompile long chain");
    assert_eq!(js, js2);

    // Long member chains.
    let mut src = String::from("let y = a");
    for _ in 0..3000 {
        src.push_str(".b");
    }
    src.push_str(";\n");
    let js = compile(&src).expect("compile member chain");
    assert!(js.ends_with(".b;\n"));

    // Long assertion chains.
    let src = format!("let z = w{};\n", "!".repeat(3000));
    let js = compile(&src).expect("compile assertion chain");
    assert_eq!(js, "let z = w;\n");
}

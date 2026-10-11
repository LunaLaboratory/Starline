//! Error cases: each diagnostic kind must carry the right code and position.

use swcmini::{parse, DiagnosticKind};

fn err(src: &str) -> swcmini::Diagnostic {
    match parse(src) {
        Ok(_) => panic!("expected a parse error for {:?}", src),
        Err(e) => e,
    }
}

fn check(src: &str, kind: DiagnosticKind, line: u32, col: u32) {
    let e = err(src);
    assert_eq!(
        e.kind, kind,
        "input {:?}: expected {:?}, got {:?}",
        src, kind, e.kind
    );
    assert_eq!(
        (e.span.start.line, e.span.start.col),
        (line, col),
        "input {:?}: expected {}:{}, got {}",
        src,
        line,
        col,
        e.span.start
    );
}

#[test]
fn expected_expression() {
    check(
        "let x = ;\n",
        DiagnosticKind::ExpectedExpression {
            found: "`;`".to_string(),
        },
        1,
        9,
    );
}

#[test]
fn expected_expression_after_binary_operator() {
    check(
        "let x = 1 +",
        DiagnosticKind::ExpectedExpression {
            found: "<eof>".to_string(),
        },
        1,
        12,
    );
}

#[test]
fn unexpected_eof_in_params() {
    check(
        "function f(",
        DiagnosticKind::UnexpectedEof {
            expected: "parameter name",
        },
        1,
        12,
    );
}

#[test]
fn unexpected_eof_in_block() {
    check(
        "function f() {",
        DiagnosticKind::UnexpectedEof { expected: "`}`" },
        1,
        15,
    );
    check(
        "interface Foo {",
        DiagnosticKind::UnexpectedEof { expected: "`}`" },
        1,
        16,
    );
}

#[test]
fn unexpected_eof_in_for_header() {
    // The missing `)` is reached while parsing the update expression.
    check(
        "for (;;",
        DiagnosticKind::ExpectedExpression {
            found: "<eof>".to_string(),
        },
        1,
        8,
    );
}

#[test]
fn unterminated_string() {
    check("let s = \"abc", DiagnosticKind::UnterminatedString, 1, 9);
    check("let s = 'abc", DiagnosticKind::UnterminatedString, 1, 9);
    // A raw newline also terminates the (failed) scan.
    check("let s = \"abc\nlet t = 1;", DiagnosticKind::UnterminatedString, 1, 9);
}

#[test]
fn unterminated_comment() {
    check("/*", DiagnosticKind::UnterminatedComment, 1, 1);
    check("let x = 1;\n/* nope", DiagnosticKind::UnterminatedComment, 2, 1);
}

#[test]
fn invalid_number() {
    check(
        "let n = 123abc",
        DiagnosticKind::InvalidNumber {
            text: "123abc".to_string(),
        },
        1,
        9,
    );
    check(
        "let n = 1_000x",
        DiagnosticKind::InvalidNumber {
            text: "1_000x".to_string(),
        },
        1,
        9,
    );
}

#[test]
fn unexpected_char() {
    check(
        "let x = @",
        DiagnosticKind::UnexpectedChar { ch: '@' },
        1,
        9,
    );
    check(
        "let x = 1 # 2",
        DiagnosticKind::UnexpectedChar { ch: '#' },
        1,
        11,
    );
}

#[test]
fn unexpected_token() {
    check(
        "let = 1;",
        DiagnosticKind::UnexpectedToken {
            found: "`=`".to_string(),
        },
        1,
        5,
    );
    check(
        "let x = (1 +;",
        DiagnosticKind::ExpectedExpression {
            found: "`;`".to_string(),
        },
        1,
        13,
    );
}

#[test]
fn position_spans_multiple_lines() {
    check(
        "let a = 1;\nlet b = 2;\nlet c = ;\n",
        DiagnosticKind::ExpectedExpression {
            found: "`;`".to_string(),
        },
        3,
        9,
    );
    check(
        "\n\n\nlet x = ;\n",
        DiagnosticKind::ExpectedExpression {
            found: "`;`".to_string(),
        },
        4,
        9,
    );
}

#[test]
fn nesting_too_deep() {
    // The recursion budget is MAX_DEPTH = 192 frames, shared by the
    // recursive-descent chain (each parenthesised expression costs several
    // frames, each prefix unary one, each nested block one).
    let parens = |n: usize| format!("({}1{})", "(".repeat(n), ")".repeat(n));
    assert!(parse(&parens(61)).is_ok(), "61 nested parens must parse");
    check(&parens(62), DiagnosticKind::NestingTooDeep { limit: 192 }, 1, 64);

    // Prefix unary operators.
    let unary = |n: usize| format!("{}x", "!".repeat(n));
    assert!(parse(&unary(188)).is_ok(), "188 prefix `!` must parse");
    check(&unary(189), DiagnosticKind::NestingTooDeep { limit: 192 }, 1, 190);

    // Nested blocks: 192 levels parse (and then hit EOF); 193 overflow.
    assert!(parse(&"{".repeat(192)).is_err(), "unterminated at EOF");
    check(
        &"{".repeat(193),
        DiagnosticKind::NestingTooDeep { limit: 192 },
        1,
        193,
    );
}

#[test]
fn diagnostics_render_with_source_line_and_caret() {
    let src = "let x = ;\n";
    let e = err(src);
    let rendered = e.render(src);
    let expected = "error[E0103]: expected an expression, found `;`\n  --> test.ts:1:9\n  1 | let x = ;\n    |         ^";
    assert_eq!(rendered, expected);
}

#[test]
fn diagnostic_codes_are_stable() {
    assert_eq!(
        err("let x = ;\n").kind.code(),
        "E0103",
        "expected-expression code"
    );
    assert_eq!(
        err("function f(").kind.code(),
        "E0102",
        "unexpected-eof code"
    );
    assert_eq!(err("let s = \"a").kind.code(), "E0201", "string code");
    assert_eq!(err("/*").kind.code(), "E0202", "comment code");
    assert_eq!(err("let n = 1a").kind.code(), "E0203", "number code");
    assert_eq!(err("let x = @").kind.code(), "E0204", "char code");
    assert_eq!(
        err(&format!("({}1{})", "(".repeat(193), ")".repeat(193)))
            .kind
            .code(),
        "E0301",
        "nesting code"
    );
}

#[test]
fn keywords_cannot_be_binding_names() {
    check(
        "let function = 1;",
        DiagnosticKind::UnexpectedToken {
            found: "`function`".to_string(),
        },
        1,
        5,
    );
}

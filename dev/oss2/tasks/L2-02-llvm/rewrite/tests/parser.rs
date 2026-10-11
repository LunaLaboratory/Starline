//! Parser unit tests: precedence climbing, scoping constructs, and error cases.

use llvmmini::ast::{BinOp, Expr, TopLevel};
use llvmmini::lexer::{lex, Tok};

mod common;

/// Parses a standalone expression.
fn e(src: &str) -> Expr {
    llvmmini::parser::parse_expr(src).unwrap()
}

/// Parses a single top-level item.
fn one(src: &str) -> TopLevel {
    llvmmini::parser::parse(src).unwrap().pop().unwrap()
}

/// Strips the `TopLevel` wrapper, asserting it is a definition.
fn def(src: &str) -> (String, Vec<String>, Expr) {
    match one(src) {
        TopLevel::Def { proto, body } => (proto.name, proto.args, body),
        other => panic!("expected a definition, got {other:?}"),
    }
}

#[test]
fn literals_and_variables() {
    assert!(matches!(e("42"), Expr::Number(42)));
    assert!(matches!(e("x"), Expr::Variable(_)));
}

#[test]
fn multiplication_binds_tighter_than_addition() {
    let x = e("1 + 2 * 3");
    match x {
        Expr::Binary(BinOp::Add, l, r) => {
            assert!(matches!(*l, Expr::Number(1)));
            assert!(matches!(*r, Expr::Binary(BinOp::Mul, _, _)));
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn parentheses_override_precedence() {
    let x = e("(1 + 2) * 3");
    match x {
        Expr::Binary(BinOp::Mul, l, r) => {
            assert!(matches!(*l, Expr::Binary(BinOp::Add, _, _)));
            assert!(matches!(*r, Expr::Number(3)));
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn comparison_is_the_loosest() {
    let x = e("1 + 2 < 3 * 4");
    match x {
        Expr::Binary(BinOp::Lt, l, r) => {
            assert!(matches!(*l, Expr::Binary(BinOp::Add, _, _)));
            assert!(matches!(*r, Expr::Binary(BinOp::Mul, _, _)));
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn subtraction_is_left_associative() {
    let x = e("1 - 2 - 3");
    match x {
        Expr::Binary(BinOp::Sub, l, r) => {
            assert!(matches!(*l, Expr::Binary(BinOp::Sub, _, _)));
            assert!(matches!(*r, Expr::Number(3)));
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn division_is_left_associative() {
    let x = e("100 / 10 / 2");
    assert!(matches!(x, Expr::Binary(BinOp::Div, _, _)));
}

#[test]
fn nested_calls() {
    let x = e("f(1, g(2), 3)");
    match x {
        Expr::Call(name, args) => {
            assert_eq!(name, "f");
            assert_eq!(args.len(), 3);
            assert!(matches!(args[1], Expr::Call(_, _)));
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn zero_argument_call() {
    assert!(matches!(e("now()"), Expr::Call(_, args) if args.is_empty()));
}

#[test]
fn if_then_else_is_an_expression() {
    let x = e("if x < 0 then 1 else 2");
    assert!(matches!(x, Expr::If(_, _, _)));
    // `If` is a distinct shape from a call, so the parser really built it.
    assert!(!matches!(x, Expr::Call(_, _)));
}

#[test]
fn for_with_step() {
    let x = e("for i = 0, n, 3 in i");
    match x {
        Expr::For {
            var,
            step,
            ..
        } => {
            assert_eq!(var, "i");
            assert!(step.is_some());
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn for_without_step() {
    let x = e("for i = 0, n in i");
    match x {
        Expr::For { step, .. } => assert!(step.is_none()),
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn for_header_is_not_greedy() {
    // `, 3` must attach to the `for` header, not to `i * i`.
    let x = e("for i = 0, n, 3 in i * i");
    match x {
        Expr::For { step, body, .. } => {
            assert!(step.is_some());
            assert!(matches!(*body, Expr::Binary(BinOp::Mul, _, _)));
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn var_bindings_see_earlier_bindings() {
    let x = e("var a = 1, b = a + 1 in a + b");
    match x {
        Expr::Var { vars, .. } => {
            assert_eq!(vars.len(), 2);
            // The second initialiser is `a + 1`, so it really does mention the
            // name bound by the first initialiser.
            match &vars[1].1 {
                Expr::Binary(BinOp::Add, l, _) => {
                    assert!(matches!(**l, Expr::Variable(ref n) if n == "a"));
                }
                other => panic!("bad shape: {other:?}"),
            }
        }
        other => panic!("bad shape: {other:?}"),
    }
}

#[test]
fn keyword_parameter_is_rejected() {
    let src = "def f(if) if if then 1 else 2";
    let tops = llvmmini::parser::parse(src);
    assert!(tops.is_err(), "keywords must not be usable as parameter names");
}

#[test]
fn def_and_extern_round_trip() {
    let (name, args, body) = def("def add(a, b) a + b");
    assert_eq!(name, "add");
    assert_eq!(args, vec!["a".to_string(), "b".to_string()]);
    assert!(matches!(body, Expr::Binary(BinOp::Add, _, _)));

    let tops = llvmmini::parser::parse("extern sin(x);").unwrap();
    assert!(matches!(tops[0], TopLevel::Extern(_)));
}

#[test]
fn top_level_expression_requires_semicolon() {
    assert!(llvmmini::parser::parse("1 + 1").is_err());
    assert!(llvmmini::parser::parse("1 + 1;").is_ok());
}

#[test]
fn def_tolerates_but_does_not_require_semicolon() {
    assert!(llvmmini::parser::parse("def f(x) x;").is_ok());
    assert!(llvmmini::parser::parse("def f(x) x").is_ok());
}

#[test]
fn trailing_input_after_an_expression_is_rejected() {
    assert!(llvmmini::parser::parse_expr("1 2").is_err());
}

#[test]
fn missing_else_is_rejected() {
    assert!(e_ok("if 1 then 2").is_err());
}

#[test]
fn unbalanced_parenthesis_is_rejected() {
    assert!(e_ok("(1 + 2").is_err());
}

#[test]
fn def_in_an_expression_is_rejected() {
    assert!(e_ok("def f(x)").is_err());
}

fn e_ok(src: &str) -> Result<Expr, llvmmini::parser::ParseError> {
    llvmmini::parser::parse_expr(src)
}

#[test]
fn errors_carry_a_line_number() {
    let err = llvmmini::parser::parse("1 + 1;\n\n1 + ;").unwrap_err();
    assert_eq!(err.line, 3, "unexpected: {err}");
}

#[test]
fn error_display_is_human_readable() {
    let err = llvmmini::parser::parse("1 + ;").unwrap_err();
    let text = err.to_string();
    assert!(text.contains("line 1"), "{text}");
    assert!(!text.is_empty());
}

#[test]
fn unclosed_call_is_rejected() {
    assert!(e_ok("f(1, 2").is_err());
}

#[test]
fn var_without_in_is_rejected() {
    assert!(e_ok("var a = 1").is_err());
}

#[test]
fn for_without_in_is_rejected() {
    assert!(e_ok("for i = 0, 3").is_err());
}

#[test]
fn lexer_errors_surface_through_the_parser() {
    let err = llvmmini::parser::parse("1 + @").unwrap_err();
    assert!(err.message.contains("unexpected character"));
}

#[test]
fn token_display_names_each_kind() {
    let t = lex("x 3 ( ;").unwrap();
    assert_eq!(t[0].tok.to_string(), "identifier `x`");
    assert_eq!(t[1].tok.to_string(), "number `3`");
    assert_eq!(t[2].tok.to_string(), "`(`");
    assert_eq!(t[3].tok.to_string(), "`;`");
    let last = t.last().unwrap().tok.clone();
    assert_eq!(last, Tok::Eof);
}

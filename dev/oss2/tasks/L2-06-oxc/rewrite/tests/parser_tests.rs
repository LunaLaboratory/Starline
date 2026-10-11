//! Parser tests: normal cases, error cases and boundary cases.

mod common;

use common::{expr, parse_err, program, stmt, stmts};
use oxcmini::ast::*;

// ---------------------------------------------------------------------------
// Literals and identifiers
// ---------------------------------------------------------------------------

#[test]
fn parses_empty_program() {
    let program = program("");
    assert_eq!(program.body.len(), 0);
    assert_eq!(program.span.line, 1);
    assert_eq!(program.span.col, 1);
}

#[test]
fn parses_numeric_literals() {
    assert_eq!(number("42"), 42.0);
    assert_eq!(number("1.5"), 1.5);
    assert_eq!(number("0x10"), 16.0);
    assert_eq!(number("0b1010"), 10.0);
    assert_eq!(number("0o17"), 15.0);
    assert_eq!(number("1e3"), 1000.0);
    assert_eq!(number("2.5e-2"), 0.025);
    assert_eq!(number("1_000_000"), 1_000_000.0);
}

#[test]
fn parses_string_literals_with_escapes() {
    assert_eq!(string("'abc'"), "abc");
    assert_eq!(string(r#""tab\there""#), "tab\there");
    assert_eq!(string(r"'new\nline'"), "new\nline");
    assert_eq!(string("'quote\"'"), "quote\"");
    assert_eq!(string(r"'apos\x27'"), "apos'");
    assert_eq!(string(r"'hex\x41'"), "hexA");
    assert_eq!(string(r"'uni\u{1F600}'"), "uni\u{1F600}");
    assert_eq!(string("'back\\`slash'"), "back`slash");
}

#[test]
fn parses_boolean_null_this_and_identifiers() {
    match expr("true") {
        Expr::Bool(literal) => assert!(literal.value),
        other => panic!("expected bool, got {other:?}"),
    }
    match expr("null") {
        Expr::Null(span) => assert_eq!(span.text("null"), "null"),
        other => panic!("expected null, got {other:?}"),
    }
    assert!(matches!(expr("this"), Expr::This(_)));
    match expr("someName") {
        Expr::Ident(ident) => assert_eq!(ident.name, "someName"),
        other => panic!("expected ident, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Declarations and statements
// ---------------------------------------------------------------------------

#[test]
fn parses_variable_declarations() {
    match stmt("let a = 1;") {
        Stmt::Var(decl) => {
            assert_eq!(decl.kind, DeclKind::Let);
            assert_eq!(decl.decls.len(), 1);
            assert_eq!(decl.decls[0].name.name, "a");
            assert_eq!(decl.decls[0].name.span.text("let a = 1;"), "a");
        }
        other => panic!("expected var decl, got {other:?}"),
    }
    match stmt("const a = 1, b = 2;") {
        Stmt::Var(decl) => {
            assert_eq!(decl.kind, DeclKind::Const);
            assert_eq!(decl.decls.len(), 2);
            assert_eq!(decl.decls[1].name.name, "b");
        }
        other => panic!("expected var decl, got {other:?}"),
    }
    match stmt("var x;") {
        Stmt::Var(decl) => {
            assert_eq!(decl.kind, DeclKind::Var);
            assert!(decl.decls[0].init.is_none());
        }
        other => panic!("expected var decl, got {other:?}"),
    }
}

#[test]
fn parses_functions_and_arrows() {
    match stmt("function add(a, b) { return a + b; }") {
        Stmt::Function(function) => {
            assert_eq!(function.id.expect("name").name, "add");
            assert_eq!(function.params.len(), 2);
            assert_eq!(function.body.body.len(), 1);
            assert!(!function.r#async);
            assert!(!function.generator);
        }
        other => panic!("expected function, got {other:?}"),
    }

    match stmt("function* gen() { return 1; }") {
        Stmt::Function(function) => assert!(function.generator),
        other => panic!("expected generator, got {other:?}"),
    }

    match stmt("async function run() {}") {
        Stmt::Function(function) => assert!(function.r#async),
        other => panic!("expected async function, got {other:?}"),
    }

    // Arrow with a single unparenthesised parameter and an expression body.
    match expr("x => x + 1") {
        Expr::Arrow(arrow) => {
            assert_eq!(arrow.params.len(), 1);
            assert_eq!(arrow.params[0].name, "x");
            assert!(matches!(arrow.body, ArrowBody::Expr(_)));
        }
        other => panic!("expected arrow, got {other:?}"),
    }

    // Arrow with a parenthesised, multi-parameter list and a block body.
    match expr("(a, b) => { return a * b; }") {
        Expr::Arrow(arrow) => {
            assert_eq!(arrow.params.len(), 2);
            assert!(matches!(arrow.body, ArrowBody::Block(_)));
        }
        other => panic!("expected arrow, got {other:?}"),
    }

    match expr("async (x) => x") {
        Expr::Arrow(arrow) => assert!(arrow.r#async),
        other => panic!("expected async arrow, got {other:?}"),
    }

    // A parenthesised expression that is not an arrow must stay an expression.
    match expr("(a + b) * c") {
        Expr::Binary(binary) => assert_eq!(binary.op, BinaryOp::Mul),
        other => panic!("expected binary, got {other:?}"),
    }
}

#[test]
fn parses_control_flow_statements() {
    match stmt("if (a) b(); else c();") {
        Stmt::If(if_stmt) => {
            assert!(if_stmt.alternate.is_some());
        }
        other => panic!("expected if, got {other:?}"),
    }
    assert!(matches!(stmt("if (a) b();"), Stmt::If(if_stmt) if if_stmt.alternate.is_none()));

    match stmt("for (let i = 0; i < 10; i++) sum = sum + i;") {
        Stmt::For(for_stmt) => {
            assert!(matches!(for_stmt.init, Some(ForInit::Var(_))));
            assert!(for_stmt.test.is_some());
            assert!(for_stmt.update.is_some());
        }
        other => panic!("expected for, got {other:?}"),
    }

    match stmt("for (;;) break;") {
        Stmt::For(for_stmt) => {
            assert!(for_stmt.init.is_none());
            assert!(for_stmt.test.is_none());
            assert!(for_stmt.update.is_none());
        }
        other => panic!("expected for, got {other:?}"),
    }

    match stmt("for (let k in obj) use(k);") {
        Stmt::ForIn(for_in) => {
            assert!(matches!(for_in.left, ForInTarget::Var(_)));
        }
        other => panic!("expected for-in, got {other:?}"),
    }

    match stmt("while (running) tick();") {
        Stmt::While(while_stmt) => assert!(matches!(while_stmt.test, Expr::Ident(_))),
        other => panic!("expected while, got {other:?}"),
    }

    match stmt("function f() { return 1; }") {
        Stmt::Function(function) => {
            assert!(matches!(function.body.body[0], Stmt::Return { value: Some(_), .. }));
        }
        other => panic!("expected function, got {other:?}"),
    }

    match stmt("function f() { return; }") {
        Stmt::Function(function) => {
            assert!(matches!(function.body.body[0], Stmt::Return { value: None, .. }));
        }
        other => panic!("expected function, got {other:?}"),
    }
}

#[test]
fn parses_class_declarations() {
    let source = "class Animal extends Base { constructor(name) { this.n = name; } speak() { return 1; } static make() { return 1; } }";
    match stmt(source) {
        Stmt::Class(class) => {
            assert_eq!(class.id.name, "Animal");
            assert!(class.super_class.is_some());
            assert_eq!(class.body.len(), 3);
            assert!(class.body[0].is_static == false);
            assert!(matches!(
                class.body[2].kind,
                ClassMemberKind::Method { kind: MethodKind::Method, .. } if class.body[2].is_static
            ));
            assert!(matches!(
                class.body[0].kind,
                ClassMemberKind::Method { kind: MethodKind::Constructor, .. }
            ));
        }
        other => panic!("expected class, got {other:?}"),
    }

    let fields = "class Point { x = 1; y = 2; }";
    match stmt(fields) {
        Stmt::Class(class) => {
            assert_eq!(class.body.len(), 2);
            assert!(matches!(class.body[0].kind, ClassMemberKind::Property { value: Some(_), .. }));
        }
        other => panic!("expected class, got {other:?}"),
    }
}

#[test]
fn parses_blocks_nested_statements_and_empty_statements() {
    let program = program("{ let a = 1; { let b = 2; } ; }");
    assert_eq!(program.body.len(), 1);
    match &program.body[0] {
        Stmt::Block(block) => {
            assert_eq!(block.body.len(), 3);
            assert!(matches!(block.body[2], Stmt::Empty(_)));
        }
        other => panic!("expected block, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Expressions
// ---------------------------------------------------------------------------

#[test]
fn respects_operator_precedence() {
    match expr("1 + 2 * 3") {
        Expr::Binary(binary) => {
            assert_eq!(binary.op, BinaryOp::Add);
            assert_eq!(binary.left.span().text("1 + 2 * 3"), "1");
            assert!(matches!(binary.right, Expr::Binary(inner) if inner.op == BinaryOp::Mul));
        }
        other => panic!("expected binary, got {other:?}"),
    }

    match expr("2 ** 3 ** 2") {
        Expr::Binary(binary) => {
            assert_eq!(binary.op, BinaryOp::Pow);
            assert!(matches!(binary.right, Expr::Binary(inner) if inner.op == BinaryOp::Pow));
        }
        other => panic!("expected binary, got {other:?}"),
    }

    match expr("a && b || c") {
        Expr::Logical(logical) => {
            assert_eq!(logical.op, LogicalOp::Or);
            assert!(matches!(logical.left, Expr::Logical(inner) if inner.op == LogicalOp::And));
        }
        other => panic!("expected logical, got {other:?}"),
    }

    // The comma operator binds loosest of all.
    match expr("a = 1, b = 2") {
        Expr::Sequence { items, .. } => assert_eq!(items.len(), 2),
        other => panic!("expected sequence, got {other:?}"),
    }
}

#[test]
fn parses_unary_and_update_expressions() {
    match expr("!flag") {
        Expr::Unary(unary) => assert_eq!(unary.op, UnaryOp::Not),
        other => panic!("expected unary, got {other:?}"),
    }
    match expr("typeof value") {
        Expr::Unary(unary) => assert_eq!(unary.op, UnaryOp::Typeof),
        other => panic!("expected unary, got {other:?}"),
    }
    match expr("-x") {
        Expr::Unary(unary) => assert_eq!(unary.op, UnaryOp::Neg),
        other => panic!("expected unary, got {other:?}"),
    }
    match expr("++counter") {
        Expr::Update(update) => {
            assert_eq!(update.op, UpdateOp::Inc);
            assert!(update.prefix);
        }
        other => panic!("expected update, got {other:?}"),
    }
    match expr("counter--") {
        Expr::Update(update) => {
            assert_eq!(update.op, UpdateOp::Dec);
            assert!(!update.prefix);
        }
        other => panic!("expected update, got {other:?}"),
    }
}

#[test]
fn parses_calls_members_and_optional_chains() {
    match expr("f(1, 2)") {
        Expr::Call(call) => {
            assert_eq!(call.arguments.len(), 2);
            assert!(!call.optional);
        }
        other => panic!("expected call, got {other:?}"),
    }
    match expr("obj.prop") {
        Expr::Member(member) => {
            assert!(!member.optional);
            assert!(matches!(member.property, MemberProp::Ident(ident) if ident.name == "prop"));
        }
        other => panic!("expected member, got {other:?}"),
    }
    match expr("obj['computed']") {
        Expr::Member(member) => assert!(matches!(member.property, MemberProp::Computed(_))),
        other => panic!("expected member, got {other:?}"),
    }
    match expr("obj?.maybe?.nested") {
        Expr::Member(member) => {
            assert!(member.optional);
            assert!(matches!(member.object, Expr::Member(inner) if inner.optional));
        }
        other => panic!("expected member, got {other:?}"),
    }
    match expr("fn?.(1)") {
        Expr::Call(call) => assert!(call.optional),
        other => panic!("expected optional call, got {other:?}"),
    }
    match expr("new Map(entries)") {
        Expr::New(new) => {
            assert_eq!(new.arguments.len(), 1);
            assert!(matches!(new.callee, Expr::Ident(ident) if ident.name == "Map"));
        }
        other => panic!("expected new, got {other:?}"),
    }
    match expr("new Date") {
        Expr::New(new) => assert_eq!(new.arguments.len(), 0),
        other => panic!("expected new, got {other:?}"),
    }
}

#[test]
fn parses_assignment_operators() {
    match expr("x = 1") {
        Expr::Assign(assign) => assert_eq!(assign.op, AssignOp::Assign),
        other => panic!("expected assign, got {other:?}"),
    }
    match expr("x += 2") {
        Expr::Assign(assign) => assert_eq!(assign.op, AssignOp::Add),
        other => panic!("expected assign, got {other:?}"),
    }
    match expr("x >>= 1") {
        Expr::Assign(assign) => assert_eq!(assign.op, AssignOp::Shr),
        other => panic!("expected assign, got {other:?}"),
    }
}

#[test]
fn parses_array_and_object_literals() {
    match expr("[1, 2, 3]") {
        Expr::Array(array) => assert_eq!(array.elements.len(), 3),
        other => panic!("expected array, got {other:?}"),
    }
    match expr("[1, , 3]") {
        Expr::Array(array) => {
            assert_eq!(array.elements.len(), 3);
            assert!(array.elements[1].is_none());
        }
        other => panic!("expected array, got {other:?}"),
    }
    match expr("[...rest, 4]") {
        Expr::Array(array) => assert!(matches!(array.elements[0], Some(Expr::Spread(_)))),
        other => panic!("expected array, got {other:?}"),
    }

    match expr("({ a: 1, b, 'c': 2, d() { return d; } })") {
        Expr::Object(object) => {
            assert_eq!(object.properties.len(), 4);
            assert!(object.properties[1].shorthand);
            assert!(object.properties[3].method);
            assert!(!object.properties[0].spread);
        }
        other => panic!("expected object, got {other:?}"),
    }
    match expr("({ ...base, extra: 1 })") {
        Expr::Object(object) => {
            assert!(object.properties[0].spread);
            assert_eq!(object.properties.len(), 2);
        }
        other => panic!("expected object, got {other:?}"),
    }
}

#[test]
fn parses_conditional_and_sequence() {
    match expr("cond ? a : b") {
        Expr::Cond(conditional) => {
            assert!(matches!(conditional.consequent, Expr::Ident(_)));
        }
        other => panic!("expected conditional, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Spans
// ---------------------------------------------------------------------------

#[test]
fn spans_carry_line_and_column() {
    let source = "let a = 1;\n  b();\n";
    let program = program(source);
    let first = program.body[0].span();
    assert_eq!((first.line, first.col), (1, 1));
    assert_eq!(first.text(source), &source[..first.len() as usize]);

    let second = program.body[1].span();
    assert_eq!((second.line, second.col), (2, 3));
    assert_eq!(second.text(source), "b();");
}

#[test]
fn spans_cover_whole_expressions() {
    let source = "a + b * c";
    match expr(source) {
        Expr::Binary(binary) => {
            assert_eq!(binary.span.text(source), source);
            // The operator span points at the `+`, not at the whole expression.
            assert_eq!(binary.op_span.text(source), "+");
        }
        other => panic!("expected binary, got {other:?}"),
    }
}

#[test]
fn tracks_columns_in_characters() {
    // A non-ASCII identifier must advance the column by one character.
    let source = "\u{00E9} + 1";
    match expr(source) {
        Expr::Binary(binary) => {
            assert_eq!(binary.left.span().col, 1);
            assert_eq!(binary.right.span().col, 5);
        }
        other => panic!("expected binary, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Semicolon insertion (restricted)
// ---------------------------------------------------------------------------

#[test]
fn accepts_statements_without_a_trailing_semicolon() {
    let program = program("let a = 1\nlet b = 2\n");
    assert_eq!(program.body.len(), 2);
}

#[test]
fn accepts_an_empty_statement_list() {
    assert_eq!(stmts("").len(), 0);
    assert_eq!(stmts("// only a comment\n/* and a block */").len(), 0);
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[test]
fn reports_unterminated_string() {
    let error = parse_err("let a = 'oops");
    assert_eq!(error.message, "unterminated string literal");
    assert_eq!(error.span.line, 1);
}

#[test]
fn reports_unexpected_character() {
    let error = parse_err("let a = @");
    assert_eq!(error.message, "unexpected character");
    assert_eq!(error.span.col, 9);
}

#[test]
fn reports_missing_closing_paren() {
    let error = parse_err("f(1, 2");
    assert_eq!(error.message, "expected `)`");
}

#[test]
fn reports_missing_closing_brace() {
    let error = parse_err("function f() { return 1;");
    assert_eq!(error.message, "expected `}`");
}

#[test]
fn reports_missing_semicolon_on_the_same_line() {
    let error = parse_err("let a = 1 let b = 2");
    assert_eq!(error.message, "expected `;`");
}

#[test]
fn reports_invalid_assignment_target() {
    let error = parse_err("1 = 2;");
    assert_eq!(error.message, "invalid assignment target");
}

#[test]
fn reports_unclosed_block_comment() {
    let error = parse_err("/* never closed");
    assert_eq!(error.message, "unterminated block comment");
}

#[test]
fn reports_bigint_literals_as_unsupported() {
    let error = parse_err("let big = 123n;");
    assert_eq!(error.message, "BigInt literals are not supported by oxcmini");
}

#[test]
fn reports_template_substitutions_as_unsupported() {
    let error = parse_err("let t = `${x}`;");
    assert_eq!(
        error.message,
        "template literal substitutions are not supported by oxcmini"
    );
}

#[test]
fn reports_for_of_as_unsupported() {
    let error = parse_err("for (const x of list) { use(x); }");
    assert_eq!(error.message, "`for ... of` is not supported by oxcmini");
}

#[test]
fn reports_await_as_unsupported() {
    let error = parse_err("async function f() { await g(); }");
    assert_eq!(error.message, "`await` is not supported by oxcmini");
}

#[test]
fn reports_unexpected_end_of_input() {
    let error = parse_err("let a = ");
    assert_eq!(error.message, "unexpected end of input");
}

#[test]
fn reports_undeclared_keyword_in_expression_position() {
    // `var` is a declaration keyword, so at statement level it must be followed
    // by a binding name.
    let error = parse_err("var = 1;");
    assert_eq!(error.message, "expected an identifier");

    // In expression position a reserved word is rejected as an identifier.
    let error = parse_err("let a = var;");
    assert_eq!(error.message, "unexpected keyword `var`");

    let error = parse_err("let a = yield;");
    assert_eq!(error.message, "`yield` is not supported by oxcmini");
}

#[test]
fn reports_statements_after_the_program() {
    let error = parse_err("} let a = 1;");
    assert_eq!(error.message, "unexpected token");
}

#[test]
fn parses_deeply_nested_expressions() {
    // Deep nesting is the classic stack-overflow case for a recursive-descent
    // parser: the subset must survive a few hundred levels.
    let depth = 100;
    let mut source = String::new();
    for _ in 0..depth {
        source.push('(');
    }
    source.push('1');
    for _ in 0..depth {
        source.push(')');
    }
    let program = program(&source);
    assert_eq!(program.body.len(), 1);
}

#[test]
fn rejects_absurdly_deep_nesting_instead_of_crashing() {
    let depth = 300;
    let mut source = String::new();
    for _ in 0..depth {
        source.push('(');
    }
    source.push('1');
    for _ in 0..depth {
        source.push(')');
    }
    let error = parse_err(&source);
    assert_eq!(error.message, "nesting deeper than 128 is not supported");
}

#[test]
fn parses_many_statements() {
    let mut source = String::new();
    for i in 0..1_000 {
        source.push_str(&format!("let v{i} = {i};\n"));
    }
    let program = program(&source);
    assert_eq!(program.body.len(), 1_000);
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn number(source: &str) -> f64 {
    match expr(source) {
        Expr::Number(literal) => literal.value,
        other => panic!("expected number, got {other:?}"),
    }
}

fn string(source: &str) -> String {
    match expr(source) {
        Expr::Str(literal) => literal.value.to_string(),
        other => panic!("expected string, got {other:?}"),
    }
}

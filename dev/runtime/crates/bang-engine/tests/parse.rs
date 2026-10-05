use bang_engine::{BinOp, Expr, Stmt, VarKind};

#[test]
fn parse_hello_call() {
    let ast = bang_engine::parse(r#"console.log("hello");"#).unwrap();
    assert_eq!(ast.len(), 1);
    match &ast[0] {
        Stmt::Expression(Expr::Call { callee, args }) => {
            assert!(matches!(**callee, Expr::Member { .. }));
            assert_eq!(args, &vec![Expr::String("hello".to_string())]);
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_var_decl() {
    let ast = bang_engine::parse("let x = 1 + 2;").unwrap();
    match &ast[0] {
        Stmt::VarDecl { kind, name, init } => {
            assert_eq!(*kind, VarKind::Let);
            assert_eq!(name, "x");
            assert!(matches!(
                init,
                Some(Expr::Binary { op: BinOp::Add, .. })
            ));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_block() {
    let ast = bang_engine::parse("{ const a = 1; }").unwrap();
    assert!(matches!(&ast[0], Stmt::Block(v) if v.len() == 1));
}

#[test]
fn parse_assignment() {
    let ast = bang_engine::parse("x = 1;").unwrap();
    assert!(matches!(&ast[0], Stmt::Assign { name, .. } if name == "x"));
}

#[test]
fn parse_if_else() {
    let ast = bang_engine::parse("if (a) { b(); } else { c(); }").unwrap();
    match &ast[0] {
        Stmt::If { cons, alt, .. } => {
            assert_eq!(cons.len(), 1);
            assert_eq!(alt.len(), 1);
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_while() {
    let ast = bang_engine::parse("while (a) { b(); }").unwrap();
    assert!(matches!(&ast[0], Stmt::While { body, .. } if body.len() == 1));
}

#[test]
fn parse_function_and_return() {
    let ast = bang_engine::parse("function f(a, b) { return a + b; }").unwrap();
    match &ast[0] {
        Stmt::Function {
            name,
            params,
            body,
        } => {
            assert_eq!(name, "f");
            assert_eq!(params, &vec!["a".to_string(), "b".to_string()]);
            assert!(matches!(&body[0], Stmt::Return(Some(_))));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_break_continue() {
    let ast = bang_engine::parse("while (a) { break; continue; }").unwrap();
    match &ast[0] {
        Stmt::While { body, .. } => {
            assert!(matches!(body[0], Stmt::Break));
            assert!(matches!(body[1], Stmt::Continue));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn unsupported_syntax_is_error() {
    // ES2022 の機能は未実装でも「明示エラー」になること (黙って無視しない)。
    assert!(bang_engine::parse("class A {}").is_err());
    assert!(bang_engine::parse("for (;;) {}").is_err());
}

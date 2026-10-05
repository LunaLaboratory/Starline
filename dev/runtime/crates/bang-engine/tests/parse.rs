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

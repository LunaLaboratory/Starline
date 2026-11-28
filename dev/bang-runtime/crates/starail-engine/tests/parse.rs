use starail_engine::ast::AssignTarget;
use starail_engine::{BinOp, Expr, Stmt, VarKind};

#[test]
fn parse_hello_call() {
    let ast = starail_engine::parse(r#"console.log("hello");"#).unwrap();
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
    let ast = starail_engine::parse("let x = 1 + 2;").unwrap();
    match &ast[0] {
        Stmt::VarDecl { kind, target, init } => {
            assert_eq!(*kind, VarKind::Let);
            assert!(matches!(target, starail_engine::ast::BindPattern::Ident(n) if n == "x"));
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
    let ast = starail_engine::parse("{ const a = 1; }").unwrap();
    assert!(matches!(&ast[0], Stmt::Block { body: v, .. } if v.len() == 1));
}

#[test]
fn parse_assignment() {
    let ast = starail_engine::parse("x = 1;").unwrap();
    assert!(matches!(
        &ast[0],
        Stmt::Assign {
            target: AssignTarget::Var(n),
            ..
        } if n == "x"
    ));
}

#[test]
fn parse_member_and_index_assignment() {
    let ast = starail_engine::parse("o.p = 1; a[0] = 2;").unwrap();
    assert!(matches!(
        &ast[0],
        Stmt::Assign {
            target: AssignTarget::Member { property, .. },
            ..
        } if property == "p"
    ));
    assert!(matches!(
        &ast[1],
        Stmt::Assign {
            target: AssignTarget::Index { .. },
            ..
        }
    ));
}

#[test]
fn parse_for_statement() {
    let ast = starail_engine::parse("for (let i = 0; i < 3; i = i + 1) { f(i); }").unwrap();
    match &ast[0] {
        Stmt::For { init, test, update, body } => {
            assert!(init.is_some());
            assert!(test.is_some());
            assert!(update.is_some());
            assert_eq!(body.len(), 1);
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_for_in() {
    let ast = starail_engine::parse("for (const k in o) { f(k); }").unwrap();
    assert!(matches!(
        &ast[0],
        Stmt::ForIn { target, .. } if matches!(target, starail_engine::ast::BindPattern::Ident(n) if n == "k")
    ));
}

#[test]
fn parse_switch() {
    let ast = starail_engine::parse("switch (x) { case 1: f(); break; default: g(); }").unwrap();
    match &ast[0] {
        Stmt::Switch { cases, .. } => {
            assert_eq!(cases.len(), 2);
            assert!(matches!(cases[0], starail_engine::ast::SwitchCase::Case(_, _)));
            assert!(matches!(cases[1], starail_engine::ast::SwitchCase::Default(_)));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_function_expression_and_arrow() {
    let ast = starail_engine::parse("const f = function (x) { return x; }; const g = (x) => x * 2;")
        .unwrap();
    assert!(matches!(
        &ast[0],
        Stmt::VarDecl {
            init: Some(Expr::Function { .. }),
            ..
        }
    ));
    assert!(matches!(
        &ast[1],
        Stmt::VarDecl {
            init: Some(Expr::Arrow { .. }),
            ..
        }
    ));
}

#[test]
fn parse_try_catch_and_throw() {
    let ast = starail_engine::parse("try { throw 1; } catch (e) { f(e); }").unwrap();
    match &ast[0] {
        Stmt::Try {
            body,
            param,
            handler,
            finally,
        } => {
            assert!(matches!(body[0], Stmt::Throw(_)));
            assert_eq!(param.as_deref(), Some("e"));
            assert_eq!(handler.len(), 1);
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn finally_is_now_supported() {
    let ast = starail_engine::parse("try { f(); } finally { g(); }").unwrap();
    match &ast[0] {
        Stmt::Try { finally, .. } => assert_eq!(finally.len(), 1),
        other => panic!("unexpected: {other:?}"),
    }
    let ast = starail_engine::parse("try { f(); } catch (e) { g(); } finally { h(); }").unwrap();
    match &ast[0] {
        Stmt::Try { finally, .. } => assert_eq!(finally.len(), 1),
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_array_object_template() {
    let ast = starail_engine::parse("let a = [1, 2]; let o = { k: 1 }; let s = `v=${a[0]}`;").unwrap();
    assert!(matches!(&ast[0], Stmt::VarDecl { init: Some(Expr::Array(_)), .. }));
    assert!(matches!(&ast[1], Stmt::VarDecl { init: Some(Expr::Object(_)), .. }));
    assert!(matches!(&ast[2], Stmt::VarDecl { init: Some(Expr::Template(_)), .. }));
}

#[test]
fn parse_if_else() {
    let ast = starail_engine::parse("if (a) { b(); } else { c(); }").unwrap();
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
    let ast = starail_engine::parse("while (a) { b(); }").unwrap();
    assert!(matches!(&ast[0], Stmt::While { body, .. } if body.len() == 1));
}

#[test]
fn parse_function_and_return() {
    let ast = starail_engine::parse("function f(a, b) { return a + b; }").unwrap();
    match &ast[0] {
        Stmt::Function {
            name,
            params,
            body,
            is_generator,
            is_async,
            is_arrow,
            is_strict: _,
        } => {
            assert_eq!(name, "f");
            assert!(!is_generator, "通常関数は generator ではない");
            assert!(!is_async, "通常関数は async ではない");
            assert!(!is_arrow, "通常関数は arrow ではない");
            assert_eq!(params, &vec!["a".to_string(), "b".to_string()]);
            assert!(matches!(&body[0], Stmt::Return(Some(_))));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_break_continue() {
    let ast = starail_engine::parse("while (a) { break; continue; }").unwrap();
    match &ast[0] {
        Stmt::While { body, .. } => {
            assert!(matches!(body[0], Stmt::Break(None)));
            assert!(matches!(body[1], Stmt::Continue(None)));
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn parse_compound_assignments() {
    for src in [
        "x += 1;",
        "x -= 1;",
        "x *= 2;",
        "x /= 2;",
        "x %= 2;",
        "o.p += 1;",
        "a[0] += 1;",
    ] {
        let ast = starail_engine::parse(src).unwrap();
        assert!(
            matches!(&ast[0], Stmt::Assign { op: Some(_), .. }),
            "複合代入として解析されるべき: {src}"
        );
    }
}

#[test]
fn unsupported_syntax_is_error() {
    // ES2022 の機能は未実装でも「明示エラー」になること (黙って無視しない)。
    // class 宣言は実装済み (Phase 6G: ClassDeclaration)。
    assert!(starail_engine::parse("class A {}").is_ok());
    assert!(starail_engine::parse("class B extends A {}").is_ok());
    // 配列/オブジェクトの spread は実装済み。
    assert!(starail_engine::parse("let a = [...b];").is_ok());
    assert!(starail_engine::parse("let c = {...d};").is_ok());
    // ビット演算系の複合代入は実装済み、論理代入 (`||=` 等) は未対応。
    assert!(starail_engine::parse("x &= 1;").is_ok());
    assert!(starail_engine::parse("x ||= 1;").is_err());
    assert!(starail_engine::parse("x ??= 1;").is_err());
}

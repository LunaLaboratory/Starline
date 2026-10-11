//! Parser-level tests: spans, line/column computation, and AST shape.

use swcmini::parse;
use swcmini::ast::*;

fn prog(src: &str) -> Program {
    match parse(src) {
        Ok(p) => p,
        Err(e) => panic!("parse failed for {:?}: {}", src, e.to_string_short()),
    }
}

#[test]
fn statement_spans_cover_the_source() {
    let src = "let a = 1;\nlet b = 2;\n";
    let p = prog(src);
    assert_eq!(p.body.len(), 2);
    assert_eq!(p.body[0].span.text(src), "let a = 1;");
    assert_eq!(p.body[1].span.text(src), "let b = 2;");
}

#[test]
fn block_span_covers_braces() {
    let src = "function f() {\n  return 1;\n}\n";
    let p = prog(src);
    match &p.body[0].kind {
        StmtKind::Func(f) => {
            assert_eq!(f.span.text(src), "function f() {\n  return 1;\n}");
            match &f.body {
                FunctionBody::Block(b) => assert_eq!(b.len(), 1),
                _ => panic!("expected block body"),
            }
        }
        other => panic!("expected function, got {:?}", other),
    }
}

#[test]
fn statement_span_positions() {
    let src = "let x = 1;\nif (a) {\n  b();\n}\n";
    let p = prog(src);
    // `let x = 1;` starts at 1:1 and ends after the `;` (line 1, col 12).
    assert_eq!(p.body[0].span.start.line, 1);
    assert_eq!(p.body[0].span.start.col, 1);
    assert_eq!(p.body[0].span.end.line, 1);
    assert_eq!(p.body[0].span.end.col, 11);
    // The `if` starts on line 2 and its span ends after the closing brace on
    // line 4.
    assert_eq!(p.body[1].span.start.line, 2);
    assert_eq!(p.body[1].span.start.col, 1);
    assert_eq!(p.body[1].span.end.line, 4);
    assert_eq!(p.body[1].span.end.col, 2);
}

#[test]
fn positions_count_characters_not_bytes() {
    // Multi-byte characters must not shift columns.
    let src = "let s = 1;\nlet t = 2;\n";
    let p = prog(src);
    assert_eq!(p.body[1].span.start.line, 2);
    assert_eq!(p.body[1].span.start.col, 1);
    // Direct check through the public LineIndex.
    let idx = swcmini::LineIndex::new("aé€z");
    assert_eq!(idx.pos(0).col, 1); // 'a'
    assert_eq!(idx.pos(1).col, 2); // 'e' (2 bytes)
    assert_eq!(idx.pos(3).col, 3); // euro sign (3 bytes)
    assert_eq!(idx.pos(6).col, 4); // 'z'
    assert_eq!(idx.pos(9).col, 5); // end of input
}

#[test]
fn crlf_line_endings_count_as_one_line_break() {
    let src = "let a = 1;\r\nlet b = ;\r\n";
    let e = parse(src).expect_err("expected error on line 2");
    assert_eq!(e.span.start.line, 2);
    assert_eq!(e.span.start.col, 9);
}

#[test]
fn span_text_extracts_enum_and_interface() {
    let src = "interface I { a: number }\nenum E { A }\n";
    let p = prog(src);
    assert_eq!(p.body[0].span.text(src), "interface I { a: number }");
    assert_eq!(p.body[1].span.text(src), "enum E { A }");
}

#[test]
fn ast_shape_for_enum_and_alias() {
    let p = prog("enum E { A, B = 2 }\ntype T = E;\n");
    match &p.body[0].kind {
        StmtKind::Enum(e) => {
            assert_eq!(e.name, "E");
            assert_eq!(e.members.len(), 2);
            assert!(e.members[0].init.is_none());
            match &e.members[1].init {
                Some(Expr::Num(n)) => assert_eq!(n, "2"),
                other => panic!("expected numeric initialiser, got {:?}", other),
            }
        }
        other => panic!("expected enum, got {:?}", other),
    }
    match &p.body[1].kind {
        StmtKind::TypeAlias { name, ty, .. } => {
            assert_eq!(name, "T");
            match &**ty {
                swcmini::types::Type::Ref { name, .. } => assert_eq!(name, "E"),
                other => panic!("expected ref type, got {:?}", other),
            }
        }
        other => panic!("expected type alias, got {:?}", other),
    }
}

#[test]
fn ast_shape_for_types_and_as_assertions() {
    use swcmini::types::Type;
    let p = prog("let a = x as Array<string>;\nlet b = y!;\n");
    match &p.body[0].kind {
        StmtKind::Var(v) => match &v.decls[0].init {
            Some(Expr::As(_, ty)) => match &**ty {
                Type::Ref { name, args } => {
                    assert_eq!(name, "Array");
                    assert_eq!(args.len(), 1);
                }
                other => panic!("expected Array<string>, got {:?}", other),
            },
            other => panic!("expected as-expression, got {:?}", other),
        },
        other => panic!("expected var, got {:?}", other),
    }
    match &p.body[1].kind {
        StmtKind::Var(v) => match &v.decls[0].init {
            Some(Expr::NonNull(inner)) => assert!(matches!(**inner, Expr::Ident(_))),
            other => panic!("expected non-null, got {:?}", other),
        },
        other => panic!("expected var, got {:?}", other),
    }
}

#[test]
fn import_export_ast_shapes() {
    let p = prog("import { a, b as c } from \"m\";\nexport { a };\nexport default 1;\n");
    match &p.body[0].kind {
        StmtKind::Import(ImportDecl::Named { specifiers, src, .. }) => {
            assert_eq!(specifiers.len(), 2);
            assert_eq!(specifiers[1].imported, "b");
            assert_eq!(specifiers[1].local, "c");
            assert_eq!(src, "m");
        }
        other => panic!("expected named import, got {:?}", other),
    }
    match &p.body[1].kind {
        StmtKind::Export(ExportDecl {
            kind: ExportKind::Named { specifiers, src },
        }) => {
            assert_eq!(specifiers[0].local, "a");
            assert!(src.is_none());
        }
        other => panic!("expected named export, got {:?}", other),
    }
    match &p.body[2].kind {
        StmtKind::Export(ExportDecl {
            kind: ExportKind::Default(e),
        }) => assert!(matches!(e, Expr::Num(_))),
        other => panic!("expected default export, got {:?}", other),
    }
}

#[test]
fn empty_program() {
    let p = prog("");
    assert!(p.body.is_empty());
}

#[test]
fn tokenize_exposes_positions() {
    let toks = swcmini::tokenize("let x = 1;\n").expect("lex");
    assert_eq!(toks.len(), 6); // let x = 1 ; <eof>
    assert_eq!(toks[0].text, "let");
    assert_eq!(toks[0].span.start.line, 1);
    assert_eq!(toks[0].span.start.col, 1);
    assert_eq!(toks[3].text, "1");
    assert_eq!(toks[3].span.start.col, 9);
    assert_eq!(toks.last().expect("eof").kind, swcmini::TokenKind::Eof);
}

#[test]
fn keyword_recognition() {
    assert!(swcmini::is_keyword("function"));
    assert!(swcmini::is_keyword("interface"));
    assert!(!swcmini::is_keyword("value"));
    assert!(!swcmini::is_keyword("undefined"));
}

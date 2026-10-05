//! oxc_parser で構文解析し、Bang内部ASTへ変換する。

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::ast::{BinOp, Expr, Stmt, VarKind};

pub fn parse(source: &str) -> Result<Vec<Stmt>, String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    if !parsed.diagnostics.is_empty() {
        let msgs: Vec<String> = parsed.diagnostics.iter().map(|e| e.to_string()).collect();
        return Err(msgs.join("\n"));
    }
    let mut out = Vec::new();
    for stmt in &parsed.program.body {
        out.push(convert_stmt(stmt)?);
    }
    Ok(out)
}

fn convert_stmt(s: &oxc_ast::ast::Statement) -> Result<Stmt, String> {
    use oxc_ast::ast::Statement;
    match s {
        Statement::ExpressionStatement(es) => Ok(Stmt::Expression(convert_expr(&es.expression)?)),
        Statement::VariableDeclaration(vd) => {
            if vd.declarations.len() != 1 {
                return Err("宣言子が1個でないものは未対応".into());
            }
            let d = &vd.declarations[0];
            let name = match &d.id {
                oxc_ast::ast::BindingPattern::BindingIdentifier(id) => id.name.to_string(),
                _ => return Err("識別子パターン以外は未対応".into()),
            };
            let init = match &d.init {
                Some(e) => Some(convert_expr(e)?),
                None => None,
            };
            let kind = match vd.kind {
                oxc_ast::ast::VariableDeclarationKind::Var => VarKind::Var,
                oxc_ast::ast::VariableDeclarationKind::Let => VarKind::Let,
                oxc_ast::ast::VariableDeclarationKind::Const => VarKind::Const,
                _ => return Err("未対応の変数種別".into()),
            };
            Ok(Stmt::VarDecl { kind, name, init })
        }
        Statement::BlockStatement(b) => {
            let mut v = Vec::new();
            for s2 in &b.body {
                v.push(convert_stmt(s2)?);
            }
            Ok(Stmt::Block(v))
        }
        other => Err(format!("未対応の文: {other:?}")),
    }
}

fn convert_expr(e: &oxc_ast::ast::Expression) -> Result<Expr, String> {
    use oxc_ast::ast::Expression;
    match e {
        Expression::NumericLiteral(n) => Ok(Expr::Number(n.value)),
        Expression::StringLiteral(s) => Ok(Expr::String(s.value.to_string())),
        Expression::BooleanLiteral(b) => Ok(Expr::Bool(b.value)),
        Expression::NullLiteral(_) => Ok(Expr::Null),
        Expression::Identifier(id) => Ok(Expr::Identifier(id.name.to_string())),
        Expression::BinaryExpression(b) => {
            let op = match b.operator {
                oxc_ast::ast::BinaryOperator::Addition => BinOp::Add,
                oxc_ast::ast::BinaryOperator::Subtraction => BinOp::Sub,
                oxc_ast::ast::BinaryOperator::Multiplication => BinOp::Mul,
                oxc_ast::ast::BinaryOperator::Division => BinOp::Div,
                oxc_ast::ast::BinaryOperator::Equality => BinOp::Eq,
                oxc_ast::ast::BinaryOperator::Inequality => BinOp::Ne,
                other => return Err(format!("未対応の二項演算子: {other:?}")),
            };
            Ok(Expr::Binary {
                op,
                left: Box::new(convert_expr(&b.left)?),
                right: Box::new(convert_expr(&b.right)?),
            })
        }
        Expression::CallExpression(c) => {
            let mut args = Vec::new();
            for a in &c.arguments {
                match a.as_expression() {
                    Some(e2) => args.push(convert_expr(e2)?),
                    None => return Err("スプレッド等の引数は未対応".into()),
                }
            }
            Ok(Expr::Call {
                callee: Box::new(convert_expr(&c.callee)?),
                args,
            })
        }
        Expression::StaticMemberExpression(m) => Ok(Expr::Member {
            object: Box::new(convert_expr(&m.object)?),
            property: m.property.name.to_string(),
        }),
        other => Err(format!("未対応の式: {other:?}")),
    }
}

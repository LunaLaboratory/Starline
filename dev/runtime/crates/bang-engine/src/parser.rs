//! oxc_parser で構文解析し、Bang内部ASTへ変換する。

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::ast::{BinOp, Expr, LogicOp, Stmt, VarKind};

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
        Statement::ExpressionStatement(es) => {
            // `x = expr;` は代入文として扱う。
            if let oxc_ast::ast::Expression::AssignmentExpression(a) = &es.expression {
                if a.operator == oxc_ast::ast::AssignmentOperator::Assign {
                    if let oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left {
                        let value = convert_expr(&a.right)?;
                        return Ok(Stmt::Assign {
                            name: id.name.to_string(),
                            value,
                        });
                    }
                }
            }
            Ok(Stmt::Expression(convert_expr(&es.expression)?))
        }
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
        Statement::BlockStatement(b) => Ok(Stmt::Block(convert_body(&b.body)?)),
        Statement::IfStatement(i) => {
            let test = convert_expr(&i.test)?;
            let cons = match &i.consequent {
                Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            let alt = match &i.alternate {
                Some(Statement::BlockStatement(b)) => convert_body(&b.body)?,
                Some(other) => vec![convert_stmt(other)?],
                None => Vec::new(),
            };
            Ok(Stmt::If { test, cons, alt })
        }
        Statement::WhileStatement(w) => {
            let test = convert_expr(&w.test)?;
            let body = match &w.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::While { test, body })
        }
        Statement::FunctionDeclaration(f) => {
            let name = match &f.id {
                Some(id) => id.name.to_string(),
                None => return Err("無名関数宣言は未対応".into()),
            };
            let mut params = Vec::new();
            for p in &f.params.items {
                match &p.pattern {
                    oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                        params.push(id.name.to_string())
                    }
                    _ => return Err("引数の非識別子パターンは未対応".into()),
                }
            }
            let body = match &f.body {
                Some(b) => convert_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            Ok(Stmt::Function {
                name,
                params,
                body,
            })
        }
        Statement::ReturnStatement(r) => {
            let arg = match &r.argument {
                Some(e) => Some(convert_expr(e)?),
                None => None,
            };
            Ok(Stmt::Return(arg))
        }
        Statement::BreakStatement(_) => Ok(Stmt::Break),
        Statement::ContinueStatement(_) => Ok(Stmt::Continue),
        other => Err(format!("未対応の文: {other:?}")),
    }
}

fn convert_body(body: &[oxc_ast::ast::Statement]) -> Result<Vec<Stmt>, String> {
    let mut v = Vec::new();
    for s in body {
        v.push(convert_stmt(s)?);
    }
    Ok(v)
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
                oxc_ast::ast::BinaryOperator::LessThan => BinOp::Lt,
                oxc_ast::ast::BinaryOperator::GreaterThan => BinOp::Gt,
                other => return Err(format!("未対応の二項演算子: {other:?}")),
            };
            Ok(Expr::Binary {
                op,
                left: Box::new(convert_expr(&b.left)?),
                right: Box::new(convert_expr(&b.right)?),
            })
        }
        Expression::LogicalExpression(l) => {
            let op = match l.operator {
                oxc_ast::ast::LogicalOperator::And => LogicOp::And,
                oxc_ast::ast::LogicalOperator::Or => LogicOp::Or,
                other => return Err(format!("未対応の論理演算子: {other:?}")),
            };
            Ok(Expr::Logical {
                op,
                left: Box::new(convert_expr(&l.left)?),
                right: Box::new(convert_expr(&l.right)?),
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

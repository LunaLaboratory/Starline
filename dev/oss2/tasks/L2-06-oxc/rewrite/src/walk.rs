//! AST traversal shared by the lint rules.
//!
//! Rules only need to look at nodes; they do not need to re-implement the
//! recursion. [`walk`] visits every statement and expression in pre-order and
//! hands them to two closures, which keeps the rules themselves tiny and makes
//! it impossible for a rule to miss a nested node.

use crate::ast::*;

/// Walks the whole program, calling `visit_stmt` for every statement and
/// `visit_expr` for every expression (each node is visited before its
/// children).
pub fn walk<'a, F, G>(program: &Program<'a>, mut visit_stmt: F, mut visit_expr: G)
where
    F: FnMut(&Stmt<'a>),
    G: FnMut(&Expr<'a>),
{
    for stmt in program.body {
        walk_stmt(stmt, &mut visit_stmt, &mut visit_expr);
    }
}

/// Walks one statement subtree.
pub fn walk_stmt<'a, F, G>(stmt: &Stmt<'a>, visit_stmt: &mut F, visit_expr: &mut G)
where
    F: FnMut(&Stmt<'a>),
    G: FnMut(&Expr<'a>),
{
    visit_stmt(stmt);
    match stmt {
        Stmt::Expr { expr, .. } => walk_expr(expr, visit_stmt, visit_expr),
        Stmt::Var(decl) => {
            for declarator in decl.decls {
                if let Some(init) = declarator.init {
                    walk_expr(init, visit_stmt, visit_expr);
                }
            }
        }
        Stmt::Function(function) => {
            for stmt in function.body.body {
                walk_stmt(stmt, visit_stmt, visit_expr);
            }
        }
        Stmt::Class(class) => {
            if let Some(super_class) = class.super_class {
                walk_expr(super_class, visit_stmt, visit_expr);
            }
            for member in class.body {
                walk_class_member(member, visit_stmt, visit_expr);
            }
        }
        Stmt::If(if_stmt) => {
            walk_expr(if_stmt.test, visit_stmt, visit_expr);
            walk_stmt(if_stmt.consequent, visit_stmt, visit_expr);
            if let Some(alternate) = if_stmt.alternate {
                walk_stmt(alternate, visit_stmt, visit_expr);
            }
        }
        Stmt::For(for_stmt) => {
            match &for_stmt.init {
                Some(ForInit::Var(decl)) => {
                    for declarator in decl.decls {
                        if let Some(init) = declarator.init {
                            walk_expr(init, visit_stmt, visit_expr);
                        }
                    }
                }
                Some(ForInit::Expr(expr)) => walk_expr(expr, visit_stmt, visit_expr),
                None => {}
            }
            if let Some(test) = for_stmt.test {
                walk_expr(test, visit_stmt, visit_expr);
            }
            if let Some(update) = for_stmt.update {
                walk_expr(update, visit_stmt, visit_expr);
            }
            walk_stmt(for_stmt.body, visit_stmt, visit_expr);
        }
        Stmt::ForIn(for_in) => {
            if let ForInTarget::Expr(expr) = &for_in.left {
                walk_expr(expr, visit_stmt, visit_expr);
            }
            walk_expr(for_in.right, visit_stmt, visit_expr);
            walk_stmt(for_in.body, visit_stmt, visit_expr);
        }
        Stmt::While(while_stmt) => {
            walk_expr(while_stmt.test, visit_stmt, visit_expr);
            walk_stmt(while_stmt.body, visit_stmt, visit_expr);
        }
        Stmt::Return { value, .. } => {
            if let Some(value) = value {
                walk_expr(value, visit_stmt, visit_expr);
            }
        }
        Stmt::Block(block) => {
            for stmt in block.body {
                walk_stmt(stmt, visit_stmt, visit_expr);
            }
        }
        Stmt::Debugger(_) | Stmt::Break(_) | Stmt::Continue(_) | Stmt::Empty(_) => {}
    }
}

/// Walks one expression subtree.
pub fn walk_expr<'a, F, G>(expr: &Expr<'a>, visit_stmt: &mut F, visit_expr: &mut G)
where
    F: FnMut(&Stmt<'a>),
    G: FnMut(&Expr<'a>),
{
    visit_expr(expr);
    match expr {
        Expr::Ident(_)
        | Expr::Number(_)
        | Expr::Str(_)
        | Expr::Bool(_)
        | Expr::Null(_)
        | Expr::This(_) => {}
        Expr::Array(array) => {
            for element in array.elements.iter().flatten() {
                walk_expr(element, visit_stmt, visit_expr);
            }
        }
        Expr::Object(object) => {
            for property in object.properties {
                if let Some(value) = property.value {
                    walk_expr(value, visit_stmt, visit_expr);
                }
            }
        }
        Expr::Function(function) => {
            for stmt in function.body.body {
                walk_stmt(stmt, visit_stmt, visit_expr);
            }
        }
        Expr::Arrow(arrow) => match arrow.body {
            ArrowBody::Block(block) => {
                for stmt in block.body {
                    walk_stmt(stmt, visit_stmt, visit_expr);
                }
            }
            ArrowBody::Expr(expr) => walk_expr(expr, visit_stmt, visit_expr),
        },
        Expr::Class(class) => {
            if let Some(super_class) = class.super_class {
                walk_expr(super_class, visit_stmt, visit_expr);
            }
            for member in class.body {
                walk_class_member(member, visit_stmt, visit_expr);
            }
        }
        Expr::Unary(unary) => walk_expr(unary.argument, visit_stmt, visit_expr),
        Expr::Update(update) => walk_expr(update.argument, visit_stmt, visit_expr),
        Expr::Binary(binary) => {
            walk_expr(binary.left, visit_stmt, visit_expr);
            walk_expr(binary.right, visit_stmt, visit_expr);
        }
        Expr::Logical(logical) => {
            walk_expr(logical.left, visit_stmt, visit_expr);
            walk_expr(logical.right, visit_stmt, visit_expr);
        }
        Expr::Assign(assign) => {
            walk_expr(assign.target, visit_stmt, visit_expr);
            walk_expr(assign.value, visit_stmt, visit_expr);
        }
        Expr::Cond(cond) => {
            walk_expr(cond.test, visit_stmt, visit_expr);
            walk_expr(cond.consequent, visit_stmt, visit_expr);
            walk_expr(cond.alternate, visit_stmt, visit_expr);
        }
        Expr::Call(call) => {
            walk_expr(call.callee, visit_stmt, visit_expr);
            for argument in call.arguments {
                walk_expr(argument, visit_stmt, visit_expr);
            }
        }
        Expr::New(new) => {
            walk_expr(new.callee, visit_stmt, visit_expr);
            for argument in new.arguments {
                walk_expr(argument, visit_stmt, visit_expr);
            }
        }
        Expr::Member(member) => walk_expr(member.object, visit_stmt, visit_expr),
        Expr::Spread(spread) => walk_expr(spread.argument, visit_stmt, visit_expr),
        Expr::Sequence { items, .. } => {
            for item in *items {
                walk_expr(item, visit_stmt, visit_expr);
            }
        }
    }
}

/// Walks the statements inside a class member body plus its initialiser.
fn walk_class_member<'a, F, G>(member: &ClassMember<'a>, visit_stmt: &mut F, visit_expr: &mut G)
where
    F: FnMut(&Stmt<'a>),
    G: FnMut(&Expr<'a>),
{
    match &member.kind {
        ClassMemberKind::Method { body, .. } => {
            for stmt in body.body {
                walk_stmt(stmt, visit_stmt, visit_expr);
            }
        }
        ClassMemberKind::Property { value, .. } => {
            if let Some(value) = value {
                walk_expr(value, visit_stmt, visit_expr);
            }
        }
    }
}

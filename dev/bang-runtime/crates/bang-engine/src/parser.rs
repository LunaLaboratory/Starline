//! oxc_parser で構文解析し、Bang内部ASTへ変換する。

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::ast::{
    AssignTarget, BinOp, BindPattern, Expr, LogicOp, ObjectBindMember, ObjectProp, Stmt,
    SwitchCase, TemplatePart, UnaryOp, VarKind,
};

/// TypeScript ソースをパースし、型を剥がして Bang内部AST へ変換する。
/// JS と同じ構文解析 (oxc) を使い、TS固有構文の消去は自前で行う。
pub fn parse_ts(source: &str) -> Result<Vec<Stmt>, String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if !parsed.diagnostics.is_empty() {
        let msgs: Vec<String> = parsed.diagnostics.iter().map(|e| e.to_string()).collect();
        return Err(msgs.join("\n"));
    }
    let mut out = Vec::new();
    for stmt in &parsed.program.body {
        if let Some(s) = convert_ts_stmt(stmt)? {
            out.push(s);
        }
    }
    Ok(out)
}

/// TS文の変換。型定義系 (interface/type alias) は実行時に対応するものが無いので消去する。
fn convert_ts_stmt(s: &oxc_ast::ast::Statement) -> Result<Option<Stmt>, String> {
    use oxc_ast::ast::Statement;
    match s {
        Statement::TSInterfaceDeclaration(_) | Statement::TSTypeAliasDeclaration(_) => Ok(None),
        Statement::TSEnumDeclaration(e) => convert_ts_enum(e).map(Some),
        other => convert_ts_stmt_inner(other).map(Some),
    }
}

/// `enum E { A, B = 5, C = "x" }` をオブジェクトリテラルへ展開する。
/// 数値 member には逆引き (value → name) も作る (TypeScript と同じ挙動)。
fn convert_ts_enum(decl: &oxc_ast::ast::TSEnumDeclaration) -> Result<Stmt, String> {
    let mut props: Vec<ObjectProp> = Vec::new();
    let mut reverse: Vec<(String, String)> = Vec::new();
    let mut next_value = 0f64;
    for m in &decl.body.members {
        let name = match &m.id {
            oxc_ast::ast::TSEnumMemberName::Identifier(id) => id.name.to_string(),
            oxc_ast::ast::TSEnumMemberName::String(s) => s.value.to_string(),
            oxc_ast::ast::TSEnumMemberName::ComputedString(s) => s.value.to_string(),
            other => return Err(format!("未対応のenumキー: {other:?}")),
        };
        match &m.initializer {
            Some(oxc_ast::ast::Expression::NumericLiteral(n)) => {
                next_value = n.value;
                props.push(ObjectProp::KeyValue(name.clone(), Expr::Number(next_value)));
                reverse.push((crate::gc::number_to_index_key(next_value), name));
            }
            Some(oxc_ast::ast::Expression::StringLiteral(s)) => {
                props.push(ObjectProp::KeyValue(
                    name.clone(),
                    Expr::String(s.value.to_string()),
                ));
            }
            None => {
                props.push(ObjectProp::KeyValue(name.clone(), Expr::Number(next_value)));
                reverse.push((crate::gc::number_to_index_key(next_value), name));
            }
            Some(other) => return Err(format!("未対応のenum初期値: {other:?}")),
        }
        next_value += 1.0;
    }
    for (value, name) in reverse {
        props.push(ObjectProp::KeyValue(value, Expr::String(name)));
    }
    Ok(Stmt::Enum {
        name: decl.id.name.to_string(),
        props,
    })
}

/// TS文のうちJS文と同じ形的东西を処理する (式はTS版変換器を使う)。
fn convert_ts_stmt_inner(s: &oxc_ast::ast::Statement) -> Result<Stmt, String> {
    use oxc_ast::ast::Statement;
    match s {
        Statement::BlockStatement(b) => Ok(Stmt::Block(convert_ts_body(&b.body)?)),
        Statement::IfStatement(i) => {
            let test = convert_ts_expr(&i.test)?;
            let cons = convert_ts_body_or_stmt(&i.consequent)?;
            let alt = match &i.alternate {
                Some(Statement::BlockStatement(b)) => convert_ts_body(&b.body)?,
                Some(other) => vec![convert_ts_stmt_inner(other)?],
                None => Vec::new(),
            };
            Ok(Stmt::If { test, cons, alt })
        }
        Statement::WhileStatement(w) => {
            let test = convert_ts_expr(&w.test)?;
            let body = convert_ts_body_or_stmt(&w.body)?;
            Ok(Stmt::While { test, body })
        }
        Statement::LabeledStatement(l) => Ok(Stmt::Labeled {
            label: l.label.name.to_string(),
            body: Box::new(convert_ts_stmt_inner(&l.body)?),
        }),
        Statement::DoWhileStatement(d) => {
            let test = convert_ts_expr(&d.test)?;
            let body = convert_ts_body_or_stmt(&d.body)?;
            Ok(Stmt::DoWhile { body, test: Box::new(test) })
        }
        Statement::ForStatement(f) => {
            let init = match &f.init {
                Some(oxc_ast::ast::ForStatementInit::VariableDeclaration(vd)) => {
                    Some(Box::new(convert_ts_var_decl(vd)?))
                }
                Some(init) => match init.as_expression() {
                    Some(e) => Some(Box::new(Stmt::Expression(convert_ts_expr(e)?))),
                    None => return Err("for初期化式の未対応形式".into()),
                },
                None => None,
            };
            let test = match &f.test {
                Some(e) => Some(convert_ts_expr(e)?),
                None => None,
            };
            let update = match &f.update {
                Some(e) => Some(convert_ts_expr(e)?),
                None => None,
            };
            let body = convert_ts_body_or_stmt(&f.body)?;
            Ok(Stmt::For {
                init,
                test,
                update,
                body,
            })
        }
        Statement::ForInStatement(f) => {
            let (kind, pat) = convert_for_head(&f.left)?;
            let object = convert_ts_expr(&f.right)?;
            let body = convert_ts_body_or_stmt(&f.body)?;
            Ok(Stmt::ForIn {
                decl: kind,
                target: pat,
                object,
                body,
            })
        }
        Statement::ExpressionStatement(es) => match &es.expression {
            oxc_ast::ast::Expression::AssignmentExpression(a) => Ok(Stmt::Assign {
                target: convert_assign_target(&a.left)?,
                op: convert_assign_op(a.operator)?,
                value: convert_ts_expr(&a.right)?,
            }),
            other => Ok(Stmt::Expression(convert_ts_expr(other)?)),
        },
        Statement::ReturnStatement(r) => {
            let arg = match &r.argument {
                Some(e) => Some(convert_ts_expr(e)?),
                None => None,
            };
            Ok(Stmt::Return(arg))
        }
        Statement::ThrowStatement(t) => Ok(Stmt::Throw(convert_ts_expr(&t.argument)?)),
        Statement::BreakStatement(b) => Ok(Stmt::Break(
            b.label.as_ref().map(|l| l.name.to_string()),
        )),
        Statement::ContinueStatement(c) => Ok(Stmt::Continue(
            c.label.as_ref().map(|l| l.name.to_string()),
        )),
        Statement::FunctionDeclaration(f) => {
            let name = f
                .id
                .as_ref()
                .map(|id| id.name.to_string())
                .ok_or_else(|| "無名関数宣言は未対応".to_string())?;
            let (params, mut prologue) = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_ts_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            prologue.extend(body);
            let body = prologue;
            Ok(Stmt::Function {
                name,
                params,
                body,
                is_generator: f.generator,
            })
        }
        Statement::TryStatement(t) => {
            let finally = match &t.finalizer {
                Some(b) => convert_ts_body(&b.body)?,
                None => Vec::new(),
            };
            let body = convert_ts_body(&t.block.body)?;
            let (param, handler) = match &t.handler {
                Some(h) => {
                    let (name, mut prologue) = convert_catch_param(&h.param)?;
                    prologue.extend(convert_ts_body(&h.body.body)?);
                    (Some(name), prologue)
                }
                None => (None, Vec::new()),
            };
            Ok(Stmt::Try {
                body,
                param,
                handler,
                finally,
            })
        }
        Statement::ForOfStatement(f) => {
            let (kind, pat) = convert_for_head(&f.left)?;
            let iterable = convert_ts_expr(&f.right)?;
            let body = convert_ts_body_or_stmt(&f.body)?;
            Ok(Stmt::ForOf {
                decl: kind,
                target: pat,
                iterable,
                body,
            })
        }
        // 空文 `;` は何もしない。
        Statement::EmptyStatement(_) => Ok(Stmt::Block(Vec::new())),
        Statement::VariableDeclaration(vd) => convert_ts_var_decl(vd),
        other => convert_stmt(other),
    }
}

fn convert_ts_body_or_stmt(s: &oxc_ast::ast::Statement) -> Result<Vec<Stmt>, String> {
    match s {
        oxc_ast::ast::Statement::BlockStatement(b) => convert_ts_body(&b.body),
        other => Ok(vec![convert_ts_stmt_inner(other)?]),
    }
}

fn convert_ts_body(body: &[oxc_ast::ast::Statement]) -> Result<Vec<Stmt>, String> {
    let mut v = Vec::new();
    for s in body {
        if let Some(x) = convert_ts_stmt(s)? {
            v.push(x);
        }
    }
    Ok(v)
}

fn convert_ts_var_decl(vd: &oxc_ast::ast::VariableDeclaration) -> Result<Stmt, String> {
    if vd.declarations.is_empty() {
        return Err("空の変数宣言".into());
    }
    // 複数宣言子 (`let a = 1, b = 2;`) は同一スコープの並びとしてブロックに束ねる。
    if vd.declarations.len() > 1 {
        let mut body = Vec::new();
        for d in &vd.declarations {
            let target = convert_bind_pattern(&d.id)?;
            body.push(Stmt::VarDecl {
                kind: convert_var_kind(vd.kind)?,
                target,
                init: match &d.init {
                    Some(e) => Some(convert_ts_expr(e)?),
                    None => None,
                },
            });
        }
        return Ok(Stmt::Block(body));
    }
    let d = &vd.declarations[0];
    let target = convert_bind_pattern(&d.id)?;
    let init = match &d.init {
        Some(e) => Some(convert_ts_expr(e)?),
        None => None,
    };
    Ok(Stmt::VarDecl {
        kind: convert_var_kind(vd.kind)?,
        target,
        init,
    })
}

/// oxc の BindingPattern を Bang の BindPattern へ変換する。
fn convert_bind_pattern(bp: &oxc_ast::ast::BindingPattern) -> Result<BindPattern, String> {
    match bp {
        oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        oxc_ast::ast::BindingPattern::ObjectPattern(o) => {
            let mut members = Vec::new();
            for prop in &o.properties {
                let property = match &prop.key {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
                    oxc_ast::ast::PropertyKey::StringLiteral(s) => Some(s.value.to_string()),
                    oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                        Some(crate::gc::number_to_index_key(n.value))
                    }
                    _ => None,
                };
                let computed = match &prop.key {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(_)
                    | oxc_ast::ast::PropertyKey::StringLiteral(_)
                    | oxc_ast::ast::PropertyKey::NumericLiteral(_) => None,
                    other => Some(Box::new(convert_expr_binding_key(other)?)),
                };
                members.push(ObjectBindMember {
                    property,
                    computed,
                    target: convert_bind_pattern(&prop.value)?,
                    rest: false,
                });
            }
            if let Some(rest) = &o.rest {
                // オブジェクト rest は識別子のみ (`{a, ...r} = x`)。
                // (oxc が `...{b}` のような形を構文エラーにするため、ここには来ない)
                match &rest.argument {
                    oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                        members.push(ObjectBindMember {
                            property: Some(id.name.to_string()),
                            computed: None,
                            target: BindPattern::Ident(id.name.to_string()),
                            rest: true,
                        });
                    }
                    _ => return Err("オブジェクト rest は識別子のみ対応".into()),
                }
            }
            Ok(BindPattern::Object(members))
        }
        oxc_ast::ast::BindingPattern::ArrayPattern(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el {
                    Some(e) => items.push(Some(convert_bind_pattern(e)?)),
                    None => items.push(None),
                }
            }
            if let Some(r) = &a.rest {
                // rest は識別子とは限らない (`[...[a, b]] = x` も合法)。
                match &r.argument {
                    oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                        items.push(Some(BindPattern::ArrayRest(id.name.to_string())));
                    }
                    other => items.push(Some(BindPattern::ArrayRestPat(Box::new(
                        convert_bind_pattern(other)?,
                    )))),
                }
            }
            Ok(BindPattern::Array(items))
        }
        oxc_ast::ast::BindingPattern::AssignmentPattern(ap) => {
            // `a = 1` / `[a = 1]` / `{x = 1}` などの既定値。
            // パターン側の既定値は BindPattern::Default として持ち、
            // 仮引数の既定値は convert_param_items が一時名+prologue で扱う。
            let inner = convert_bind_pattern(&ap.left)?;
            let default = convert_expr(&ap.right)?;
            Ok(BindPattern::Default(Box::new(inner), Box::new(default)))
        }
    }
}

/// パターン内の式変換 (TS 対応)。
fn convert_expr_binding(e: &oxc_ast::ast::Expression) -> Result<Expr, String> {
    convert_ts_expr(e)
}

/// オブジェクトパターンの計算キーを式へ。
fn convert_expr_binding_key(k: &oxc_ast::ast::PropertyKey) -> Result<Expr, String> {
    match k {
        oxc_ast::ast::PropertyKey::StaticIdentifier(id) => Ok(Expr::String(id.name.to_string())),
        other => Err(format!("未対応のパターンキー: {other:?}")),
    }
}

/// 代入文の配列パターン (`[a, b] = arr`) を BindPattern へ。
fn convert_bind_array_pattern(
    a: &oxc_ast::ast::ArrayAssignmentTarget,
) -> Result<Vec<Option<BindPattern>>, String> {
    let mut items = Vec::new();
    for el in a.elements.iter() {
        match el {
            Some(e) => items.push(Some(convert_maybe_default(e)?)),
            None => items.push(None),
        }
    }
    if let Some(r) = &a.rest {
        items.push(Some(BindPattern::ArrayRest(match &r.target {
            oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) => {
                id.name.to_string()
            }
            _ => return Err("配列 rest は識別子のみ対応".into()),
        })));
    }
    Ok(items)
}

/// AssignmentTargetMaybeDefault → BindPattern (配列要素用)。
fn convert_maybe_default(
    t: &oxc_ast::ast::AssignmentTargetMaybeDefault,
) -> Result<BindPattern, String> {
    match t {
        oxc_ast::ast::AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
            let inner = convert_assignment_target_to_bind(&d.binding)?;
            let def = convert_expr_binding(&d.init)?;
            Ok(BindPattern::Default(Box::new(inner), Box::new(def)))
        }
        oxc_ast::ast::AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        oxc_ast::ast::AssignmentTargetMaybeDefault::StaticMemberExpression(m) => {
            Ok(BindPattern::Ident(m.property.name.to_string()))
        }
        oxc_ast::ast::AssignmentTargetMaybeDefault::ArrayAssignmentTarget(a) => {
            Ok(BindPattern::Array(convert_bind_array_pattern(a)?))
        }
        oxc_ast::ast::AssignmentTargetMaybeDefault::ObjectAssignmentTarget(o) => {
            Ok(BindPattern::Object(convert_bind_object_pattern(o)?))
        }
        other => Err(format!("未対応の分割代入要素: {other:?}")),
    }
}

/// 代入文のオブジェクトパターン (`{a} = o`) を BindPattern へ。
fn convert_bind_object_pattern(
    o: &oxc_ast::ast::ObjectAssignmentTarget,
) -> Result<Vec<ObjectBindMember>, String> {
    let mut members = Vec::new();
    for prop in &o.properties {
        let (property, computed, target) = match prop {
            oxc_ast::ast::AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                let prop_name = p.binding.name.to_string();
                let t = match &p.init {
                    Some(e) => BindPattern::Default(
                        Box::new(BindPattern::Ident(prop_name.clone())),
                        Box::new(convert_expr_binding(e)?),
                    ),
                    None => BindPattern::Ident(prop_name.clone()),
                };
                (Some(prop_name), None, t)
            }
            oxc_ast::ast::AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                let k = match &p.name {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
                    oxc_ast::ast::PropertyKey::StringLiteral(s) => Some(s.value.to_string()),
                    oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                        Some(crate::gc::number_to_index_key(n.value))
                    }
                    _ => None,
                };
                let c = match &p.name {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(_)
                    | oxc_ast::ast::PropertyKey::StringLiteral(_)
                    | oxc_ast::ast::PropertyKey::NumericLiteral(_) => None,
                    other => Some(Box::new(convert_expr_binding_key(other)?)),
                };
                (k, c, convert_maybe_default(&p.binding)?)
            }
        };
        members.push(ObjectBindMember {
            property,
            computed,
            target,
            rest: false,
        });
    }
    if let Some(rest) = &o.rest {
        let name = match &rest.target {
            oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) => id.name.to_string(),
            other => return Err(format!("オブジェクト rest は識別子のみ対応: {other:?}")),
        };
        members.push(ObjectBindMember {
            property: Some(name.clone()),
            computed: None,
            target: BindPattern::Ident(name),
            rest: true,
        });
    }
    Ok(members)
}

fn convert_assign_op(op: oxc_ast::ast::AssignmentOperator) -> Result<Option<BinOp>, String> {
    use oxc_ast::ast::AssignmentOperator;
    match op {
        AssignmentOperator::Assign => Ok(None),
        AssignmentOperator::Addition => Ok(Some(BinOp::Add)),
        AssignmentOperator::Subtraction => Ok(Some(BinOp::Sub)),
        AssignmentOperator::Multiplication => Ok(Some(BinOp::Mul)),
        AssignmentOperator::Division => Ok(Some(BinOp::Div)),
        AssignmentOperator::Remainder => Ok(Some(BinOp::Remainder)),
        other => Err(format!("未対応の代入演算子: {other:?}")),
    }
}

/// 任意チェーン (`a?.b`) の内側要素。JS/TS どちらの入口からでも同じ規則を使う。
fn convert_chain(c: &oxc_ast::ast::ChainElement) -> Result<Expr, String> {
    match c {
        oxc_ast::ast::ChainElement::CallExpression(call) => {
            let mut args = Vec::new();
            for a in &call.arguments {
                match a.as_expression() {
                    Some(e) => args.push(convert_ts_expr(e)?),
                    None => return Err("スプレッド等の引数は未対応".into()),
                }
            }
            Ok(Expr::OptionalCall {
                callee: Box::new(convert_ts_expr(&call.callee)?),
                args,
            })
        }
        oxc_ast::ast::ChainElement::TSNonNullExpression(n) => convert_ts_expr(&n.expression),
        oxc_ast::ast::ChainElement::StaticMemberExpression(m) => Ok(Expr::OptionalMember {
            object: Box::new(convert_ts_expr(&m.object)?),
            property: m.property.name.to_string(),
        }),
        oxc_ast::ast::ChainElement::ComputedMemberExpression(_) => {
            Err("計算プロパティの任意チェーンは未対応".into())
        }
        oxc_ast::ast::ChainElement::PrivateFieldExpression(_) => {
            Err("private フィールドは未対応".into())
        }
    }
}

/// TS式の変換。型注釈の消去 ( `as` / `satisfies` / `!` / `<T>expr` / `f<T>()` ) は内側だけを残す。
fn convert_ts_expr(e: &oxc_ast::ast::Expression) -> Result<Expr, String> {
    use oxc_ast::ast::Expression;
    match e {
        Expression::TSAsExpression(a) => convert_ts_expr(&a.expression),
        Expression::TSSatisfiesExpression(a) => convert_ts_expr(&a.expression),
        Expression::TSNonNullExpression(a) => convert_ts_expr(&a.expression),
        Expression::TSTypeAssertion(a) => convert_ts_expr(&a.expression),
        Expression::TSInstantiationExpression(a) => convert_ts_expr(&a.expression),
        Expression::ParenthesizedExpression(p) => convert_ts_expr(&p.expression),
        Expression::ChainExpression(c) => convert_chain(&c.expression),
        Expression::YieldExpression(y) => Ok(Expr::Yield {
            delegate: y.delegate,
            value: match &y.argument {
                Some(e) => Some(Box::new(convert_ts_expr(e)?)),
                None => None,
            },
        }),
        Expression::FunctionExpression(f) => {
            let name = f
                .id
                .as_ref()
                .map(|id| id.name.to_string())
                .unwrap_or_else(|| "<anonymous>".into());
            let (params, mut prologue) = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_ts_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            prologue.extend(body);
            let body = prologue;
            Ok(Expr::Function {
                name,
                params,
                body,
                is_generator: f.generator,
            })
        }
        Expression::ArrowFunctionExpression(a) => {
            let (params, mut prologue) = arrow_params(a)?;
            let body = match &a.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => {
                    convert_ts_body(&b.statements)?
                }
                other => match other.as_expression() {
                    Some(x) => vec![Stmt::Return(Some(convert_ts_expr(x)?))],
                    None => return Err("アロー関数の本体は未対応".into()),
                },
            };
            prologue.extend(body);
            let body = prologue;
            Ok(Expr::Arrow { params, body })
        }
        Expression::CallExpression(c) => {
            let mut args = Vec::new();
            for a in &c.arguments {
                match a.as_expression() {
                    Some(e2) => args.push(convert_ts_expr(e2)?),
                    None => return Err("スプレッド等の引数は未対応".into()),
                }
            }
            let callee = Box::new(convert_ts_expr(&c.callee)?);
            if c.optional {
                Ok(Expr::OptionalCall { callee, args })
            } else {
                Ok(Expr::Call { callee, args })
            }
        }
        Expression::BinaryExpression(b) => {
            let op = match b.operator {
                oxc_ast::ast::BinaryOperator::Addition => BinOp::Add,
                oxc_ast::ast::BinaryOperator::Subtraction => BinOp::Sub,
                oxc_ast::ast::BinaryOperator::Multiplication => BinOp::Mul,
                oxc_ast::ast::BinaryOperator::Division => BinOp::Div,
                oxc_ast::ast::BinaryOperator::Equality => BinOp::Eq,
                oxc_ast::ast::BinaryOperator::Inequality => BinOp::Ne,
                oxc_ast::ast::BinaryOperator::StrictEquality => BinOp::StrictEq,
                oxc_ast::ast::BinaryOperator::StrictInequality => BinOp::StrictNe,
                oxc_ast::ast::BinaryOperator::LessThan => BinOp::Lt,
                oxc_ast::ast::BinaryOperator::LessEqualThan => BinOp::Le,
                oxc_ast::ast::BinaryOperator::GreaterThan => BinOp::Gt,
                oxc_ast::ast::BinaryOperator::GreaterEqualThan => BinOp::Ge,
                oxc_ast::ast::BinaryOperator::Remainder => BinOp::Remainder,
                other => return Err(format!("未対応の二項演算子: {other:?}")),
            };
            Ok(Expr::Binary {
                op,
                left: Box::new(convert_ts_expr(&b.left)?),
                right: Box::new(convert_ts_expr(&b.right)?),
            })
        }
        Expression::LogicalExpression(l) => {
            let op = match l.operator {
                oxc_ast::ast::LogicalOperator::And => LogicOp::And,
                oxc_ast::ast::LogicalOperator::Or => LogicOp::Or,
                oxc_ast::ast::LogicalOperator::Coalesce => LogicOp::Nullish,
            };
            Ok(Expr::Logical {
                op,
                left: Box::new(convert_ts_expr(&l.left)?),
                right: Box::new(convert_ts_expr(&l.right)?),
            })
        }
        Expression::UnaryExpression(u) => {
            let op = match u.operator {
                oxc_ast::ast::UnaryOperator::LogicalNot => UnaryOp::Not,
                oxc_ast::ast::UnaryOperator::UnaryNegation => UnaryOp::Neg,
                oxc_ast::ast::UnaryOperator::Typeof => UnaryOp::Typeof,
                other => return Err(format!("未対応の単項演算子: {other:?}")),
            };
            Ok(Expr::Unary {
                op,
                expr: Box::new(convert_ts_expr(&u.argument)?),
            })
        }
        Expression::AssignmentExpression(a) => Ok(Expr::Assign {
            target: convert_assign_target(&a.left)?,
            op: convert_assign_op(a.operator)?,
            value: Box::new(convert_ts_expr(&a.right)?),
        }),
        Expression::ConditionalExpression(c) => Ok(Expr::Conditional {
            test: Box::new(convert_ts_expr(&c.test)?),
            cons: Box::new(convert_ts_expr(&c.consequent)?),
            alt: Box::new(convert_ts_expr(&c.alternate)?),
        }),
        Expression::UpdateExpression(u) => {
            let target = convert_update_target(&u.argument)?;
            Ok(Expr::Update {
                target,
                inc: u.operator == oxc_ast::ast::UpdateOperator::Increment,
                prefix: u.prefix,
            })
        }
        Expression::ThisExpression(_) => Ok(Expr::This),
        Expression::NumericLiteral(n) => Ok(Expr::Number(n.value)),
        Expression::StringLiteral(s) => Ok(Expr::String(s.value.to_string())),
        Expression::BooleanLiteral(b) => Ok(Expr::Bool(b.value)),
        Expression::NullLiteral(_) => Ok(Expr::Null),
        Expression::Identifier(id) => Ok(Expr::Identifier(id.name.to_string())),
        Expression::StaticMemberExpression(m) => {
            if m.optional {
                Ok(Expr::OptionalMember {
                    object: Box::new(convert_ts_expr(&m.object)?),
                    property: m.property.name.to_string(),
                })
            } else {
                Ok(Expr::Member {
                    object: Box::new(convert_ts_expr(&m.object)?),
                    property: m.property.name.to_string(),
                })
            }
        }
        Expression::ComputedMemberExpression(m) => Ok(Expr::Index {
            object: Box::new(convert_ts_expr(&m.object)?),
            index: Box::new(convert_ts_expr(&m.expression)?),
        }),
        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el.as_expression() {
                    Some(e) => items.push(convert_ts_expr(e)?),
                    None => return Err("配列の穴(spread/elision)は未対応".into()),
                }
            }
            Ok(Expr::Array(items))
        }
        Expression::SequenceExpression(seq) => {
            // カンマ演算子: 各式を順に評評価し、最後の値を返す。
            let mut items = Vec::new();
            for e in seq.expressions.iter() {
                items.push(convert_ts_expr(e)?);
            }
            Ok(Expr::Sequence(items))
        }
        Expression::ObjectExpression(o) => {
            let mut props = Vec::new();
            for p in &o.properties {
                match p {
                    oxc_ast::ast::ObjectPropertyKind::ObjectProperty(op) => {
                        let key = match &op.key {
                            oxc_ast::ast::PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                            oxc_ast::ast::PropertyKey::StringLiteral(s) => s.value.to_string(),
                            oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                                crate::gc::number_to_index_key(n.value)
                            }
                            _ => return Err("計算プロパティキーは未対応".into()),
                        };
                        props.push(ObjectProp::KeyValue(key, convert_ts_expr(&op.value)?));
                    }
                    _ => return Err("getter/setter/spread は未対応".into()),
                }
            }
            Ok(Expr::Object(props))
        }
        Expression::TemplateLiteral(t) => {
            let mut parts = Vec::new();
            for (i, x) in t.expressions.iter().enumerate() {
                if let Some(q) = t.quasis.get(i) {
                    parts.push(TemplatePart::Str(q.value.raw.to_string()));
                }
                parts.push(TemplatePart::Expr(convert_ts_expr(x)?));
            }
            if let Some(q) = t.quasis.last() {
                parts.push(TemplatePart::Str(q.value.raw.to_string()));
            }
            Ok(Expr::Template(parts))
        }
        other => Err(format!("未対応のTS式: {other:?}")),
    }
}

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
            // `x = expr;` / `o.p = expr;` / `a[i] = expr;` は代入文として扱う。
            if let oxc_ast::ast::Expression::AssignmentExpression(a) = &es.expression {
                return Ok(Stmt::Assign {
                    target: convert_assign_target(&a.left)?,
                    op: convert_assign_op(a.operator)?,
                    value: convert_expr(&a.right)?,
                });
            }
            Ok(Stmt::Expression(convert_expr(&es.expression)?))
        }
        Statement::VariableDeclaration(vd) => convert_var_decl(vd),
        Statement::BlockStatement(b) => Ok(Stmt::Block(convert_body(&b.body)?)),
        // 空文 `;` は何もしない (ブロックで表現)。
        Statement::EmptyStatement(_) => Ok(Stmt::Block(Vec::new())),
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
        Statement::LabeledStatement(l) => Ok(Stmt::Labeled {
            label: l.label.name.to_string(),
            body: Box::new(convert_stmt(&l.body)?),
        }),
        Statement::DoWhileStatement(d) => {
            let test = convert_expr(&d.test)?;
            let body = match &d.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::DoWhile { body, test: Box::new(test) })
        }
        Statement::FunctionDeclaration(f) => {
            let name = match &f.id {
                Some(id) => id.name.to_string(),
                None => return Err("無名関数宣言は未対応".into()),
            };
            let (params, mut prologue) = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            prologue.extend(body);
            let body = prologue;
            Ok(Stmt::Function {
                name,
                params,
                body,
                is_generator: f.generator,
            })
        }
        Statement::ReturnStatement(r) => {
            let arg = match &r.argument {
                Some(e) => Some(convert_expr(e)?),
                None => None,
            };
            Ok(Stmt::Return(arg))
        }
        Statement::ForStatement(f) => {
            let init = match &f.init {
                Some(oxc_ast::ast::ForStatementInit::VariableDeclaration(vd)) => {
                    Some(Box::new(convert_var_decl(vd)?))
                }
                Some(init) => match init.as_expression() {
                    Some(e) => Some(Box::new(Stmt::Expression(convert_expr(e)?))),
                    None => return Err("for初期化式の未対応形式".into()),
                },
                None => None,
            };
            let test = match &f.test {
                Some(e) => Some(convert_expr(e)?),
                None => None,
            };
            let update = match &f.update {
                Some(e) => Some(convert_expr(e)?),
                None => None,
            };
            let body = match &f.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::For {
                init,
                test,
                update,
                body,
            })
        }
        Statement::ForInStatement(f) => {
            let (kind, pat) = convert_for_head(&f.left)?;
            let object = convert_expr(&f.right)?;
            let body = match &f.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::ForIn {
                decl: kind,
                target: pat,
                object,
                body,
            })
        }
        Statement::ForOfStatement(f) => {
            let (kind, pat) = convert_for_head(&f.left)?;
            let iterable = convert_expr(&f.right)?;
            let body = match &f.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::ForOf {
                decl: kind,
                target: pat,
                iterable,
                body,
            })
        }
        Statement::SwitchStatement(sw) => {
            let discriminant = convert_expr(&sw.discriminant)?;
            let mut cases = Vec::new();
            for c in &sw.cases {
                match &c.test {
                    Some(t) => cases.push(SwitchCase::Case(convert_expr(t)?, convert_body(&c.consequent)?)),
                    None => cases.push(SwitchCase::Default(convert_body(&c.consequent)?)),
                }
            }
            Ok(Stmt::Switch { discriminant, cases })
        }
        Statement::ThrowStatement(t) => Ok(Stmt::Throw(convert_expr(&t.argument)?)),
        Statement::TryStatement(t) => {
            let finally = match &t.finalizer {
                Some(b) => convert_body(&b.body)?,
                None => Vec::new(),
            };
            let body = convert_body(&t.block.body)?;
            let (param, handler) = match &t.handler {
                Some(h) => {
                    let (name, mut prologue) = convert_catch_param(&h.param)?;
                    prologue.extend(convert_body(&h.body.body)?);
                    (Some(name), prologue)
                }
                None => (None, Vec::new()),
            };
            Ok(Stmt::Try {
                body,
                param,
                handler,
                finally,
            })
        }
        Statement::BreakStatement(b) => Ok(Stmt::Break(
            b.label.as_ref().map(|l| l.name.to_string()),
        )),
        Statement::ContinueStatement(c) => Ok(Stmt::Continue(
            c.label.as_ref().map(|l| l.name.to_string()),
        )),
        other => Err(format!("未対応の文: {other:?}")),
    }
}

/// AssignmentTarget → BindPattern (既定値のネストに使う)。
fn convert_assignment_target_to_bind(
    t: &oxc_ast::ast::AssignmentTarget,
) -> Result<BindPattern, String> {
    match t {
        oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(a) => {
            Ok(BindPattern::Array(convert_bind_array_pattern(a)?))
        }
        oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(o) => {
            Ok(BindPattern::Object(convert_bind_object_pattern(o)?))
        }
        other => Err(format!("未対応の代入先: {other:?}")),
    }
}

fn convert_assign_target(
    t: &oxc_ast::ast::AssignmentTarget,
) -> Result<AssignTarget, String> {
    match t {
        oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(a) => {
            Ok(AssignTarget::Destructure(BindPattern::Array(
                convert_bind_array_pattern(a)?,
            )))
        }
        oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(o) => {
            Ok(AssignTarget::Destructure(BindPattern::Object(
                convert_bind_object_pattern(o)?,
            )))
        }
        oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) => {
            Ok(AssignTarget::Var(id.name.to_string()))
        }
        oxc_ast::ast::AssignmentTarget::StaticMemberExpression(m) => Ok(AssignTarget::Member {
            object: Box::new(convert_expr(&m.object)?),
            property: m.property.name.to_string(),
        }),
        oxc_ast::ast::AssignmentTarget::ComputedMemberExpression(m) => {
            Ok(AssignTarget::Index {
                object: Box::new(convert_expr(&m.object)?),
                index: Box::new(convert_expr(&m.expression)?),
            })
        }
        other => Err(format!("未対応の代入先: {other:?}")),
    }
}

/// 関数パラメータを変換する。分割代入パターンは一時名 (`__bang_argN`) を割り当て、
/// 本体先頭で分配する文 (prologue) を返す。
fn convert_params(
    params: &oxc_ast::ast::FormalParameters,
) -> Result<(Vec<String>, Vec<Stmt>), String> {
    convert_param_items(&params.items)
}

/// 仮引数リストの共通処理。識別子はそのまま、パターンは一時名+分配文にする。
fn convert_param_items(
    items: &[oxc_ast::ast::FormalParameter<'_>],
) -> Result<(Vec<String>, Vec<Stmt>), String> {
    let mut out = Vec::new();
    let mut prologue = Vec::new();
    for (i, p) in items.iter().enumerate() {
        let pat = convert_bind_pattern(&p.pattern)?;
        // 既定値 (`b = 10`) は oxc では FormalParameter::initializer に入る。
        // パターン側に織り込んで BindPattern::Default にする。
        let pat = match &p.initializer {
            Some(def) => BindPattern::Default(Box::new(pat), Box::new(convert_expr(def)?)),
            None => pat,
        };
        match pat {
            // 識別子で既定値も無ければ、そのまま引数名に使う。
            BindPattern::Ident(name) => out.push(name),
            // パターン (または既定値付き) は一時名で受け取り、
            // 本体先頭の prologue で分配する。
            pat => {
                let tmp = format!("__bang_arg{i}");
                out.push(tmp.clone());
                prologue.push(Stmt::Assign {
                    target: AssignTarget::Destructure(pat),
                    op: None,
                    value: Expr::Identifier(tmp),
                });
            }
        }
    }
    Ok((out, prologue))
}

/// アロー関数の引数 (`x` / `(a, b)` の両形式)。
fn arrow_params(
    a: &oxc_ast::ast::ArrowFunctionExpression,
) -> Result<(Vec<String>, Vec<Stmt>), String> {
    convert_param_items(&a.params.items)
}

/// `++`/`--` の対象 (SimpleAssignmentTarget) を AssignTarget へ変換する。
fn convert_update_target(
    t: &oxc_ast::ast::SimpleAssignmentTarget,
) -> Result<AssignTarget, String> {
    match t {
        oxc_ast::ast::SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
            Ok(AssignTarget::Var(id.name.to_string()))
        }
        oxc_ast::ast::SimpleAssignmentTarget::StaticMemberExpression(m) => Ok(AssignTarget::Member {
            object: Box::new(convert_ts_expr(&m.object)?),
            property: m.property.name.to_string(),
        }),
        oxc_ast::ast::SimpleAssignmentTarget::ComputedMemberExpression(m) => {
            Ok(AssignTarget::Index {
                object: Box::new(convert_ts_expr(&m.object)?),
                index: Box::new(convert_ts_expr(&m.expression)?),
            })
        }
        other => Err(format!("未対応の更新対象: {other:?}")),
    }
}

fn convert_var_decl(vd: &oxc_ast::ast::VariableDeclaration) -> Result<Stmt, String> {
    if vd.declarations.is_empty() {
        return Err("空の変数宣言".into());
    }
    // 複数宣言子 (`let a = 1, b = 2;`) は同一スコープの並びとしてブロックに束ねる。
    if vd.declarations.len() > 1 {
        let mut body = Vec::new();
        for d in &vd.declarations {
            let target = convert_bind_pattern(&d.id)?;
            body.push(Stmt::VarDecl {
                kind: convert_var_kind(vd.kind)?,
                target,
                init: match &d.init {
                    Some(e) => Some(convert_expr(e)?),
                    None => None,
                },
            });
        }
        return Ok(Stmt::Block(body));
    }
    let d = &vd.declarations[0];
    let target = convert_bind_pattern(&d.id)?;
    let init = match &d.init {
        Some(e) => Some(convert_expr(e)?),
        None => None,
    };
    Ok(Stmt::VarDecl {
        kind: convert_var_kind(vd.kind)?,
        target,
        init,
    })
}

fn convert_var_kind(k: oxc_ast::ast::VariableDeclarationKind) -> Result<VarKind, String> {
    match k {
        oxc_ast::ast::VariableDeclarationKind::Var => Ok(VarKind::Var),
        oxc_ast::ast::VariableDeclarationKind::Let => Ok(VarKind::Let),
        oxc_ast::ast::VariableDeclarationKind::Const => Ok(VarKind::Const),
        _ => Err("未対応の変数種別".into()),
    }
}

/// `for (k in obj)` / `for (const k of arr)` の左辺を変換する。
/// catch パラメータを変換する。分割代入パターンは一時名 + 本体先頭分配にする
/// (関数パラメータと同じ方式)。戻り値は (束縛名, 先行文リスト)。
fn convert_catch_param(
    param: &Option<oxc_ast::ast::CatchParameter>,
) -> Result<(String, Vec<Stmt>), String> {
    match param {
        Some(p) => match &p.pattern {
            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                Ok((id.name.to_string(), Vec::new()))
            }
            other => {
                let tmp = "__bang_catch".to_string();
                let pat = convert_bind_pattern(other)?;
                let prologue = vec![Stmt::Assign {
                    target: AssignTarget::Destructure(pat),
                    op: None,
                    value: Expr::Identifier(tmp.clone()),
                }];
                Ok((tmp, prologue))
            }
        },
        None => Ok(("__bang_exc".to_string(), Vec::new())),
    }
}

fn convert_for_head(
    left: &oxc_ast::ast::ForStatementLeft,
) -> Result<(VarKind, BindPattern), String> {
    match left {
        oxc_ast::ast::ForStatementLeft::VariableDeclaration(vd) => {
            let kind = convert_var_kind(vd.kind)?;
            if vd.declarations.len() != 1 {
                return Err("for宣言子は1個のみ対応".into());
            }
            let pat = convert_bind_pattern(&vd.declarations[0].id)?;
            Ok((kind, pat))
        }
        // `for ([a, b] of x)` / `for ({a} of x)` など宣言を使わない形。
        // target は束縛パターンに変換できる (メンバ代入は未対応)。
        oxc_ast::ast::ForStatementLeft::ArrayAssignmentTarget(a) => {
            Ok((VarKind::Assign, convert_array_assign_target(a)?))
        }
        oxc_ast::ast::ForStatementLeft::ObjectAssignmentTarget(o) => {
            Ok((VarKind::Assign, convert_object_assign_target(o)?))
        }
        oxc_ast::ast::ForStatementLeft::AssignmentTargetIdentifier(id) => Ok((
            VarKind::Assign,
            BindPattern::Ident(id.name.to_string()),
        )),
        other => Err(format!("for Headsの未対応形式: {other:?}")),
    }
}

/// 配列の代入ターゲット (`[a, b] = x` の左辺) を束縛パターンへ。
fn convert_array_assign_target(
    a: &oxc_ast::ast::ArrayAssignmentTarget<'_>,
) -> Result<BindPattern, String> {
    let mut items = Vec::new();
    for el in a.elements.iter() {
        match el {
            Some(e) => items.push(Some(convert_assign_target_maybe_default(e)?)),
            None => items.push(None),
        }
    }
    if let Some(r) = &a.rest {
        // rest は最後の要素。パターンごと ArrayRestPat に入れる。
        let inner = convert_assign_target_pattern(&r.target)?;
        items.push(Some(BindPattern::ArrayRestPat(Box::new(inner))));
    }
    Ok(BindPattern::Array(items))
}

/// オブジェクトの代入ターゲット (`{a, b: c} = x` の左辺) を束縛パターンへ。
fn convert_object_assign_target(
    o: &oxc_ast::ast::ObjectAssignmentTarget<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTargetProperty;
    let mut members = Vec::new();
    for prop in &o.properties {
        match prop {
            // `{a}` / `{a = 1}`
            AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                let inner = match &p.init {
                    Some(e) => BindPattern::Default(
                        Box::new(BindPattern::Ident(p.binding.name.to_string())),
                        Box::new(convert_expr(e)?),
                    ),
                    None => BindPattern::Ident(p.binding.name.to_string()),
                };
                members.push(ObjectBindMember {
                    property: Some(p.binding.name.to_string()),
                    computed: None,
                    target: inner,
                    rest: false,
                });
            }
            // `{k: v}` / `{k: v = 1}`
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                let property = match &p.name {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
                    oxc_ast::ast::PropertyKey::StringLiteral(s) => Some(s.value.to_string()),
                    oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                        Some(crate::gc::number_to_index_key(n.value))
                    }
                    _ => None,
                };
                let computed = match &p.name {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(_)
                    | oxc_ast::ast::PropertyKey::StringLiteral(_)
                    | oxc_ast::ast::PropertyKey::NumericLiteral(_) => None,
                    other => Some(Box::new(convert_expr_binding_key(other)?)),
                };
                members.push(ObjectBindMember {
                    property,
                    computed,
                    target: convert_assign_target_maybe_default(&p.binding)?,
                    rest: false,
                });
            }
        }
    }
    if let Some(rest) = &o.rest {
        match &rest.target {
            oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) => {
                members.push(ObjectBindMember {
                    property: Some(id.name.to_string()),
                    computed: None,
                    target: BindPattern::Ident(id.name.to_string()),
                    rest: true,
                });
            }
            _ => return Err("オブジェクト rest は識別子のみ対応".into()),
        }
    }
    Ok(BindPattern::Object(members))
}

/// 代入ターゲット (宣言なしの `[a] = x` / `{a} = x` の左辺) を
/// 束縛パターンへ変換する。メンバ代入 (`o.p` / `a[i]`) は未対応。
fn convert_assign_target_pattern(
    t: &oxc_ast::ast::AssignmentTarget<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTarget;
    match t {
        AssignmentTarget::AssignmentTargetIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        AssignmentTarget::ArrayAssignmentTarget(a) => convert_array_assign_target(a),
        AssignmentTarget::ObjectAssignmentTarget(o) => convert_object_assign_target(o),
        // `for (o.p of x)` のようなメンバ代入は未対応。
        other => Err(format!("代入ターゲット未対応: {other:?}")),
    }
}

/// `a` または `a = 既定値` の形を束縛パターンへ。
fn convert_assign_target_maybe_default(
    t: &oxc_ast::ast::AssignmentTargetMaybeDefault<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTargetMaybeDefault;
    match t {
        AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
            // 既定値付き (`[a = 1] = x`)。左辺をパターンに、右辺を既定値にする。
            let inner = convert_assign_target_pattern(&d.binding)?;
            let default = convert_expr(&d.init)?;
            Ok(BindPattern::Default(Box::new(inner), Box::new(default)))
        }
        AssignmentTargetMaybeDefault::ArrayAssignmentTarget(a) => convert_array_assign_target(a),
        AssignmentTargetMaybeDefault::ObjectAssignmentTarget(o) => convert_object_assign_target(o),
        AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        other => Err(format!("代入ターゲット未対応: {other:?}")),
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
        Expression::ParenthesizedExpression(p) => convert_expr(&p.expression),
        Expression::ChainExpression(c) => convert_chain(&c.expression),
        Expression::YieldExpression(y) => Ok(Expr::Yield {
            delegate: y.delegate,
            value: match &y.argument {
                Some(e) => Some(Box::new(convert_expr(e)?)),
                None => None,
            },
        }),
        Expression::ConditionalExpression(c) => Ok(Expr::Conditional {
            test: Box::new(convert_expr(&c.test)?),
            cons: Box::new(convert_expr(&c.consequent)?),
            alt: Box::new(convert_expr(&c.alternate)?),
        }),
        Expression::UpdateExpression(u) => {
            let target = convert_update_target(&u.argument)?;
            Ok(Expr::Update {
                target,
                inc: u.operator == oxc_ast::ast::UpdateOperator::Increment,
                prefix: u.prefix,
            })
        }
        Expression::ThisExpression(_) => Ok(Expr::This),
        Expression::BinaryExpression(b) => {
            let op = match b.operator {
                oxc_ast::ast::BinaryOperator::Addition => BinOp::Add,
                oxc_ast::ast::BinaryOperator::Subtraction => BinOp::Sub,
                oxc_ast::ast::BinaryOperator::Multiplication => BinOp::Mul,
                oxc_ast::ast::BinaryOperator::Division => BinOp::Div,
                oxc_ast::ast::BinaryOperator::Equality => BinOp::Eq,
                oxc_ast::ast::BinaryOperator::Inequality => BinOp::Ne,
                oxc_ast::ast::BinaryOperator::StrictEquality => BinOp::StrictEq,
                oxc_ast::ast::BinaryOperator::StrictInequality => BinOp::StrictNe,
                oxc_ast::ast::BinaryOperator::LessThan => BinOp::Lt,
                oxc_ast::ast::BinaryOperator::LessEqualThan => BinOp::Le,
                oxc_ast::ast::BinaryOperator::GreaterThan => BinOp::Gt,
                oxc_ast::ast::BinaryOperator::GreaterEqualThan => BinOp::Ge,
                oxc_ast::ast::BinaryOperator::Remainder => BinOp::Remainder,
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
                oxc_ast::ast::LogicalOperator::Coalesce => LogicOp::Nullish,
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
            let callee = Box::new(convert_expr(&c.callee)?);
            if c.optional {
                Ok(Expr::OptionalCall { callee, args })
            } else {
                Ok(Expr::Call { callee, args })
            }
        }
        Expression::NewExpression(n) => {
            let mut args = Vec::new();
            for a in &n.arguments {
                match a.as_expression() {
                    Some(e2) => args.push(convert_expr(e2)?),
                    None => return Err("スプレッド等の引数は未対応".into()),
                }
            }
            // Test262 の `new Test262Error(msg)` だけは呼出に desugar する
            // (組込みに this 束縛の意味が無いため)。
            if matches!(
                &n.callee,
                oxc_ast::ast::Expression::Identifier(id) if id.name.as_str() == "Test262Error"
            ) {
                return Ok(Expr::Call {
                    callee: Box::new(Expr::Identifier("Test262Error".to_string())),
                    args,
                });
            }
            Ok(Expr::New {
                callee: Box::new(convert_expr(&n.callee)?),
                args,
            })
        }
        Expression::StaticMemberExpression(m) => {
            if m.optional {
                Ok(Expr::OptionalMember {
                    object: Box::new(convert_expr(&m.object)?),
                    property: m.property.name.to_string(),
                })
            } else {
                Ok(Expr::Member {
                    object: Box::new(convert_expr(&m.object)?),
                    property: m.property.name.to_string(),
                })
            }
        }
        Expression::ComputedMemberExpression(m) => Ok(Expr::Index {
            object: Box::new(convert_expr(&m.object)?),
            index: Box::new(convert_expr(&m.expression)?),
        }),
        Expression::FunctionExpression(f) => {
            let name = match &f.id {
                Some(id) => id.name.to_string(),
                None => "<anonymous>".to_string(),
            };
            let (params, mut prologue) = convert_params(&f.params)?;
            let body = match &f.body {
                Some(b) => convert_body(&b.statements)?,
                None => return Err("関数ボディ無しは未対応".into()),
            };
            prologue.extend(body);
            let body = prologue;
            Ok(Expr::Function {
                name,
                params,
                body,
                is_generator: f.generator,
            })
        }
        Expression::ArrowFunctionExpression(a) => {
            let (params, mut prologue) = arrow_params(a)?;
            let body = match &a.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => convert_body(&b.statements)?,
                other => match other.as_expression() {
                    Some(e) => vec![Stmt::Return(Some(convert_expr(e)?))],
                    None => return Err("アロー関数の本体は未対応".into()),
                },
            };
            prologue.extend(body);
            let body = prologue;
            Ok(Expr::Arrow { params, body })
        }
        Expression::AssignmentExpression(a) => Ok(Expr::Assign {
            target: convert_assign_target(&a.left)?,
            op: convert_assign_op(a.operator)?,
            value: Box::new(convert_expr(&a.right)?),
        }),
        Expression::UnaryExpression(u) => {
            let op = match u.operator {
                oxc_ast::ast::UnaryOperator::LogicalNot => UnaryOp::Not,
                oxc_ast::ast::UnaryOperator::UnaryNegation => UnaryOp::Neg,
                oxc_ast::ast::UnaryOperator::Typeof => UnaryOp::Typeof,
                other => return Err(format!("未対応の単項演算子: {other:?}")),
            };
            Ok(Expr::Unary {
                op,
                expr: Box::new(convert_expr(&u.argument)?),
            })
        }
        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el.as_expression() {
                    Some(e) => items.push(convert_expr(e)?),
                    None => return Err("配列の穴(spread/elision)は未対応".into()),
                }
            }
            Ok(Expr::Array(items))
        }
        Expression::SequenceExpression(seq) => {
            let mut items = Vec::new();
            for e in seq.expressions.iter() {
                items.push(convert_expr(e)?);
            }
            Ok(Expr::Sequence(items))
        }
        Expression::ObjectExpression(o) => {
            let mut props = Vec::new();
            for p in &o.properties {
                match p {
                    oxc_ast::ast::ObjectPropertyKind::ObjectProperty(op) => {
                        let key = match &op.key {
                            oxc_ast::ast::PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                            oxc_ast::ast::PropertyKey::StringLiteral(s) => s.value.to_string(),
                            oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                                crate::gc::number_to_index_key(n.value)
                            }
                            _ => return Err("計算プロパティキーは未対応".into()),
                        };
                        props.push(ObjectProp::KeyValue(key, convert_expr(&op.value)?));
                    }
                    _ => return Err("getter/setter/spread は未対応".into()),
                }
            }
            Ok(Expr::Object(props))
        }
        Expression::TemplateLiteral(t) => {
            // quasis[i] が 式[i] の前、quasis[i+1] が式[i] の後に来る。
            let mut parts = Vec::new();
            for (i, e) in t.expressions.iter().enumerate() {
                if let Some(q) = t.quasis.get(i) {
                    parts.push(TemplatePart::Str(q.value.raw.to_string()));
                }
                parts.push(TemplatePart::Expr(convert_expr(e)?));
            }
            if let Some(q) = t.quasis.last() {
                parts.push(TemplatePart::Str(q.value.raw.to_string()));
            }
            Ok(Expr::Template(parts))
        }
        other => Err(format!("未対応の式: {other:?}")),
    }
}

//! oxc_parser で構文解析し、Bang内部ASTへ変換する。

use oxc_allocator::Allocator;
use oxc_parser::{ParseOptions, Parser};
use oxc_span::SourceType;
use std::cell::Cell;

use crate::jsstring::{from_oxc_string, JsString};

thread_local! {
    static IN_FUNCTION: Cell<bool> = const { Cell::new(false) };
    static STRICT: Cell<bool> = const { Cell::new(false) };
}

use crate::ast::{
    ArrayElem, AssignTarget, BinOp, BindPattern, ClassMethod, ClassMethodKind, Expr, InstanceField,
    LogicOp, ObjectBindMember, ObjectProp, StaticElement, Stmt, SwitchCase, TemplatePart, UnaryOp,
    VarKind,
};

/// oxc の `StringLiteral` を Bang の `Expr::String` へ変換する。
/// 孤立サロゲートは oxc の `U+FFFD` + 4桁hex 印を復号して UTF-16 コードユニットへ戻す。
fn string_literal_expr(s: &oxc_ast::ast::StringLiteral<'_>) -> Expr {
    Expr::String(from_oxc_string(s.value.as_str(), s.lone_surrogates))
}

/// TypeScript ソースをパースし、型を剥がして Bang内部AST へ変換する。
/// JS と同じ構文解析 (oxc) を使い、TS固有構文の消去は自前で行う。
/// 文・式の変換器は JS と共通 (`convert_stmt` / `convert_expr` が TS 構文も扱う)。
pub fn parse_ts(source: &str) -> Result<Vec<Stmt>, String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).with_options(ParseOptions { parse_regular_expression: true, ..Default::default() }).parse();
    if !parsed.diagnostics.is_empty() {
        let msgs: Vec<String> = parsed.diagnostics.iter().map(|e| e.to_string()).collect();
        return Err(msgs.join("\n"));
    }
    let mut out = Vec::new();
    for stmt in &parsed.program.body {
        if let Some(s) = convert_stmt_maybe_ts(stmt)? {
            out.push(s);
        }
    }
    Ok(out)
}

/// TS 専用の文 (型定義・enum) を処理し、それ以外は共通の `convert_stmt` に委ねる。
fn convert_stmt_maybe_ts(s: &oxc_ast::ast::Statement) -> Result<Option<Stmt>, String> {
    use oxc_ast::ast::Statement;
    match s {
        Statement::TSInterfaceDeclaration(_) | Statement::TSTypeAliasDeclaration(_) => Ok(None),
        Statement::TSEnumDeclaration(e) => convert_ts_enum(e).map(Some),
        other => convert_stmt(other).map(Some),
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
                    string_literal_expr(s),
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
        props.push(ObjectProp::KeyValue(value, Expr::String(JsString::from_str(&name))));
    }
    Ok(Stmt::Enum {
        name: decl.id.name.to_string(),
        props,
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
                let (property, computed) = convert_member_key(&prop.key)?;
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

/// オブジェクトパターンのキー (静的キー or 計算キー) を (property, computed) へ。
/// 宣言パターン・代入パターン・for ヘッドで共通に使う。
fn convert_member_key(
    k: &oxc_ast::ast::PropertyKey,
) -> Result<(Option<String>, Option<Box<Expr>>), String> {
    match k {
        oxc_ast::ast::PropertyKey::StaticIdentifier(id) => Ok((Some(id.name.to_string()), None)),
        oxc_ast::ast::PropertyKey::StringLiteral(s) => Ok((Some(s.value.to_string()), None)),
        oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
            Ok((Some(crate::gc::number_to_index_key(n.value)), None))
        }
        other => {
            let e = match other.as_expression() {
                Some(e) => convert_expr(e)?,
                None => return Err(format!("未対応のパターンキー: {other:?}")),
            };
            Ok((None, Some(Box::new(e))))
        }
    }
}

/// 代入文の配列パターン (`[a, b] = arr`) を BindPattern へ。
/// 要素は識別子に限らず、メンバ代入 (`[o.p] = x`) や入れ子パターンも来る。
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
        // rest は残り全部を切り出す (SliceFrom) ので、識別子以外は
        // ArrayRestPat として「切り出し後に分配するパターン」を持たせる。
        let inner = match &r.target {
            oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) => {
                BindPattern::Ident(id.name.to_string())
            }
            other => convert_assign_target_pattern(other)?,
        };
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
                let name = p.binding.name.to_string();
                let inner = match &p.init {
                    Some(e) => BindPattern::Default(
                        Box::new(BindPattern::Ident(name.clone())),
                        Box::new(convert_expr(e)?),
                    ),
                    None => BindPattern::Ident(name.clone()),
                };
                members.push(ObjectBindMember {
                    property: Some(name),
                    computed: None,
                    target: inner,
                    rest: false,
                });
            }
            // `{k: v}` / `{k: v = 1}` / `{[expr]: o.p}`
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                let (property, computed) = convert_member_key(&p.name)?;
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
                let name = id.name.to_string();
                members.push(ObjectBindMember {
                    property: Some(name.clone()),
                    computed: None,
                    target: BindPattern::Ident(name),
                    rest: true,
                });
            }
            other => {
                // member/index target: treat as Assign
                let at = convert_assign_target(other)?;
                members.push(ObjectBindMember {
                    property: None,
                    computed: None,
                    target: BindPattern::Assign(Box::new(at)),
                    rest: true,
                });
            }
        }
    }
    Ok(BindPattern::Object(members))
}

/// 代入ターゲット (宣言なしの `[a] = x` / `{a} = x` の左辺) を
/// 束縛パターンへ変換する。メンバ代入 (`o.p` / `a[i]`) は
/// `BindPattern::Assign` として「代入先」のまま持つ。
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
        AssignmentTarget::StaticMemberExpression(m) => {
            Ok(BindPattern::Assign(Box::new(AssignTarget::Member {
                object: Box::new(convert_expr(&m.object)?),
                property: m.property.name.to_string(),
            })))
        }
        AssignmentTarget::ComputedMemberExpression(m) => {
            Ok(BindPattern::Assign(Box::new(AssignTarget::Index {
                object: Box::new(convert_expr(&m.object)?),
                index: Box::new(convert_expr(&m.expression)?),
            })))
        }
        AssignmentTarget::PrivateFieldExpression(m) => {
            Ok(BindPattern::Assign(Box::new(AssignTarget::PrivateMember {
                object: Box::new(convert_expr(&m.object)?),
                name: m.field.name.to_string(),
            })))
        }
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
        AssignmentTargetMaybeDefault::StaticMemberExpression(m) => {
            Ok(BindPattern::Assign(Box::new(AssignTarget::Member {
                object: Box::new(convert_expr(&m.object)?),
                property: m.property.name.to_string(),
            })))
        }
        AssignmentTargetMaybeDefault::ComputedMemberExpression(m) => {
            Ok(BindPattern::Assign(Box::new(AssignTarget::Index {
                object: Box::new(convert_expr(&m.object)?),
                index: Box::new(convert_expr(&m.expression)?),
            })))
        }
        AssignmentTargetMaybeDefault::PrivateFieldExpression(m) => {
            Ok(BindPattern::Assign(Box::new(AssignTarget::PrivateMember {
                object: Box::new(convert_expr(&m.object)?),
                name: m.field.name.to_string(),
            })))
        }
        other => Err(format!("代入ターゲット未対応: {other:?}")),
    }
}

/// 代入演算子 (`+=` 等) を二項演算子へ。`=` は None。
fn convert_assign_op(op: oxc_ast::ast::AssignmentOperator) -> Result<Option<BinOp>, String> {
    use oxc_ast::ast::AssignmentOperator;
    match op {
        AssignmentOperator::Assign => Ok(None),
        AssignmentOperator::Addition => Ok(Some(BinOp::Add)),
        AssignmentOperator::Subtraction => Ok(Some(BinOp::Sub)),
        AssignmentOperator::Multiplication => Ok(Some(BinOp::Mul)),
        AssignmentOperator::Division => Ok(Some(BinOp::Div)),
        AssignmentOperator::Remainder => Ok(Some(BinOp::Remainder)),
        AssignmentOperator::Exponential => Ok(Some(BinOp::Pow)),
        AssignmentOperator::BitwiseAnd => Ok(Some(BinOp::BitAnd)),
        AssignmentOperator::BitwiseOR => Ok(Some(BinOp::BitOr)),
        AssignmentOperator::BitwiseXOR => Ok(Some(BinOp::BitXor)),
        AssignmentOperator::ShiftLeft => Ok(Some(BinOp::Shl)),
        AssignmentOperator::ShiftRight => Ok(Some(BinOp::Shr)),
        AssignmentOperator::ShiftRightZeroFill => Ok(Some(BinOp::UShr)),
        other => Err(format!("未対応の代入演算子: {other:?}")),
    }
}

/// 二項演算子を内部表現へ。
fn convert_bin_op(op: oxc_ast::ast::BinaryOperator) -> Result<BinOp, String> {
    use oxc_ast::ast::BinaryOperator as B;
    Ok(match op {
        B::Addition => BinOp::Add,
        B::Subtraction => BinOp::Sub,
        B::Multiplication => BinOp::Mul,
        B::Division => BinOp::Div,
        B::Equality => BinOp::Eq,
        B::Inequality => BinOp::Ne,
        B::StrictEquality => BinOp::StrictEq,
        B::StrictInequality => BinOp::StrictNe,
        B::LessThan => BinOp::Lt,
        B::LessEqualThan => BinOp::Le,
        B::GreaterThan => BinOp::Gt,
        B::GreaterEqualThan => BinOp::Ge,
        B::Remainder => BinOp::Remainder,
        B::Exponential => BinOp::Pow,
        B::BitwiseAnd => BinOp::BitAnd,
        B::BitwiseOR => BinOp::BitOr,
        B::BitwiseXOR => BinOp::BitXor,
        B::ShiftLeft => BinOp::Shl,
        B::ShiftRight => BinOp::Shr,
        B::ShiftRightZeroFill => BinOp::UShr,
        B::Instanceof => BinOp::Instanceof,
        B::In => BinOp::In,
        other => return Err(format!("未対応の二項演算子: {other:?}")),
    })
}

/// 任意チェーン (`a?.b`) の内側要素。JS/TS どちらの入口からでも同じ規則を使う。
fn convert_chain(c: &oxc_ast::ast::ChainElement) -> Result<Expr, String> {
    match c {
        oxc_ast::ast::ChainElement::CallExpression(call) => {
            let mut args = Vec::new();
            for a in &call.arguments {
                match a.as_expression() {
                    Some(e) => args.push(convert_expr(e)?),
                    None => return Err("スプレッド等の引数は未対応".into()),
                }
            }
            Ok(Expr::OptionalCall {
                callee: Box::new(convert_expr(&call.callee)?),
                args,
            })
        }
        oxc_ast::ast::ChainElement::TSNonNullExpression(n) => convert_expr(&n.expression),
        oxc_ast::ast::ChainElement::StaticMemberExpression(m) => Ok(Expr::OptionalMember {
            object: Box::new(convert_expr(&m.object)?),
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

/// Module early errors that are easy to miss in the oxc diagnostic stream:
/// duplicate exported names, duplicate import-local bindings, and imports
/// bound to `eval` / `arguments` (all are SyntaxError at parse time).
fn check_module_early_errors(stmts: &[Stmt]) -> Result<(), String> {
    use crate::ast::ImportBinding;
    use std::collections::HashSet;
    fn collect(
        stmts: &[Stmt],
        exported: &mut HashSet<String>,
        locals: &mut HashSet<String>,
        errors: &mut Vec<String>,
    ) {
        for stmt in stmts {
            match stmt {
                // `export const x` is lowered to Block { decl, ExportNamed }.
                Stmt::Block { body, .. } => collect(body, exported, locals, errors),
                Stmt::ExportNamed { names, .. } => {
                    for (_, public) in names {
                        if !exported.insert(public.clone()) {
                            errors.push(format!("Duplicate export name: {public}"));
                        }
                    }
                }
                Stmt::ExportDefault { .. } => {
                    if !exported.insert("default".to_string()) {
                        errors.push("Duplicate export name: default".to_string());
                    }
                }
                Stmt::ExportAll { namespace, .. } => {
                    if let Some(ns) = namespace {
                        if !exported.insert(ns.clone()) {
                            errors.push(format!("Duplicate export name: {ns}"));
                        }
                    }
                }
                Stmt::Import { bindings, .. } => {
                    for binding in bindings {
                        let local = match binding {
                            ImportBinding::Named { local, .. }
                            | ImportBinding::Default { local }
                            | ImportBinding::Namespace { local } => local,
                        };
                        if local == "eval" || local == "arguments" {
                            errors.push(format!("Invalid import binding: {local}"));
                        }
                        if !locals.insert(local.clone()) {
                            errors.push(format!("Duplicate import binding: {local}"));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut exported = HashSet::new();
    let mut locals = HashSet::new();
    let mut errors = Vec::new();
    collect(stmts, &mut exported, &mut locals, &mut errors);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

pub fn parse(source: &str) -> Result<Vec<Stmt>, String> {
    parse_inner(source, false)
}

/// eval 用: 呼出元が strict なら、eval コード自身に directive が無くても
/// strict として解析する。strict 早期エラーは parse 段階で検出する。
pub fn parse_with_strict(source: &str, inherited_strict: bool) -> Result<Vec<Stmt>, String> {
    parse_inner(source, inherited_strict)
}

fn parse_inner(source: &str, inherited_strict: bool) -> Result<Vec<Stmt>, String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).with_options(ParseOptions { parse_regular_expression: true, ..Default::default() }).parse();
    if !parsed.diagnostics.is_empty() {
        let msgs: Vec<String> = parsed.diagnostics.iter().map(|e| e.to_string()).collect();
        return Err(msgs.join("\n"));
    }
    let directive_strict = parsed.program.directives.iter().any(|d| d.expression.value == "use strict");
    let strict = inherited_strict || directive_strict;
    let prev = STRICT.with(|c| { let p = c.get(); c.set(strict); p });
    let mut out = Vec::new();
    for d in &parsed.program.directives {
        out.push(Stmt::Expression(string_literal_expr(&d.expression)));
    }
    for stmt in &parsed.program.body {
        out.push(convert_stmt(stmt)?);
    }
    STRICT.with(|c| c.set(prev));
    check_module_early_errors(&out)?;
    // strict がソースから決まる場合はここで refuse し、negative 観測では
    // `phase: parse` になる (compile 時の同じ検査は継承 strict の安全網)。
    crate::compiler::validate_strict_syntax(&out, strict || detect_strict_program(&out))?;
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
        Statement::BlockStatement(b) => Ok(Stmt::Block { body: convert_body(&b.body)?, scoped: true }),
        Statement::WithStatement(w) => {
            let object = convert_expr(&w.object)?;
            // `with (o) <stmt>` の本体は常にブロックで包み、レキシカル
            // スコープを with 環境の内側に置く (var は関数スコープへ巻き上げられる)。
            let inner = match &w.body {
                Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::With { object, body: vec![Stmt::Block { body: inner, scoped: true }] })
        }
        // 空文 `;` は何もしない (ブロックで表現)。
        Statement::EmptyStatement(_) => Ok(Stmt::Block { body: Vec::new(), scoped: true }),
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
            IN_FUNCTION.with(|c| c.set(true));
            let body = match &f.body {
                Some(b) => {
                    let mut v = Vec::new();
                    for d in &b.directives {
                        v.push(Stmt::Expression(string_literal_expr(&d.expression)));
                    }
                    v.extend(convert_body(&b.statements)?);
                    v
                }
                None => return Err("関数ボディ無しは未対応".into()),
            };
            let __strict = detect_strict(&body);
            IN_FUNCTION.with(|c| c.set(false));
            prologue.extend(body);
            let body = prologue;
            Ok(Stmt::Function {
                name,
                params,
                body,
                is_generator: f.generator,
                is_async: f.r#async,
                is_arrow: false,
                is_strict: __strict,
            })
        }
        Statement::ClassDeclaration(c) => {
            let name = match &c.id {
                Some(id) => id.name.to_string(),
                None => return Err("無名 class 宣言は未対応".into()),
            };
            let class = convert_class(c)?;
            Ok(Stmt::ClassDecl {
                name,
                class: Box::new(class),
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
                is_async: f.r#await,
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
                    if h.param.is_none() {
                        (None, convert_body(&h.body.body)?)
                    } else {
                        let (name, mut prologue) = convert_catch_param(&h.param)?;
                        prologue.extend(convert_body(&h.body.body)?);
                        (Some(name), prologue)
                    }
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
        // TS: 型定義は実行時に何も残さない。
        Statement::TSInterfaceDeclaration(_)
        | Statement::TSTypeAliasDeclaration(_) => Ok(Stmt::Block { body: Vec::new(), scoped: false }),
        Statement::TSEnumDeclaration(e) => convert_ts_enum(e),
        // ---- ES modules ----
        Statement::ImportDeclaration(i) => {
            let mut bindings = Vec::new();
            if let Some(specs) = &i.specifiers {
                use oxc_ast::ast::ImportDeclarationSpecifier;
                for s in specs {
                    match s {
                        ImportDeclarationSpecifier::ImportSpecifier(sp) => {
                            bindings.push(crate::ast::ImportBinding::Named {
                                imported: module_export_name(&sp.imported),
                                local: sp.local.name.to_string(),
                            });
                        }
                        ImportDeclarationSpecifier::ImportDefaultSpecifier(sp) => {
                            bindings.push(crate::ast::ImportBinding::Default {
                                local: sp.local.name.to_string(),
                            });
                        }
                        ImportDeclarationSpecifier::ImportNamespaceSpecifier(sp) => {
                            bindings.push(crate::ast::ImportBinding::Namespace {
                                local: sp.local.name.to_string(),
                            });
                        }
                    }
                }
            }
            Ok(Stmt::Import {
                source: i.source.value.to_string(),
                bindings,
            })
        }
        Statement::ExportDeclaration(e) => {
            // `export const/let/var/function/class ...` は宣言本体 + 公開名の2文に落とす。
            let decl = convert_declaration(&e.declaration)?;
            let names = declaration_names(&e.declaration);
            if names.is_empty() {
                return Ok(decl);
            }
            Ok(Stmt::Block {
                body: vec![decl, Stmt::ExportNamed { names, source: None }],
                scoped: false,
            })
        }
        Statement::ExportNamedDeclaration(e) => {
            let names = e
                .specifiers
                .iter()
                .map(|s| (module_export_name(&s.local), module_export_name(&s.exported)))
                .collect();
            Ok(Stmt::ExportNamed { names, source: None })
        }
        Statement::ExportFromDeclaration(e) => {
            let names = e
                .specifiers
                .iter()
                .map(|s| (module_export_name(&s.local), module_export_name(&s.exported)))
                .collect();
            Ok(Stmt::ExportNamed {
                names,
                source: Some(e.source.value.to_string()),
            })
        }
        Statement::ExportDefaultDeclaration(e) => {
            use oxc_ast::ast::ExportDefaultDeclarationKind;
            match &e.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                    if let Some(id) = &f.id {
                        let name = id.name.to_string();
                        Ok(Stmt::Block {
                            body: vec![
                                convert_function_decl(f)?,
                                Stmt::ExportNamed { names: vec![(name, "default".to_string())], source: None },
                            ],
                            scoped: false,
                        })
                    } else {
                        Ok(Stmt::ExportDefault { value: convert_function_expr(f)? })
                    }
                }
                ExportDefaultDeclarationKind::ClassDeclaration(c) => {
                    if let Some(id) = &c.id {
                        let name = id.name.to_string();
                        Ok(Stmt::Block {
                            body: vec![
                                convert_class_decl(c)?,
                                Stmt::ExportNamed { names: vec![(name, "default".to_string())], source: None },
                            ],
                            scoped: false,
                        })
                    } else {
                        Ok(Stmt::ExportDefault { value: convert_class(c)? })
                    }
                }
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {
                    Ok(Stmt::Block { body: Vec::new(), scoped: false })
                }
                other => match other.as_expression() {
                    Some(expr) => Ok(Stmt::ExportDefault { value: convert_expr(expr)? }),
                    None => Err(format!("未対応の default export: {other:?}")),
                },
            }
        }
        Statement::ExportAllDeclaration(e) => Ok(Stmt::ExportAll {
            source: e.source.value.to_string(),
            namespace: e.exported.as_ref().map(module_export_name),
        }),
        other => Err(format!("未対応の文: {other:?}")),
    }
}

/// oxc の ModuleExportName (Identifier / IdentifierReference / StringLiteral) を文字列へ。
fn module_export_name(n: &oxc_ast::ast::ModuleExportName) -> String {
    use oxc_ast::ast::ModuleExportName;
    match n {
        ModuleExportName::IdentifierName(id) => id.name.to_string(),
        ModuleExportName::IdentifierReference(id) => id.name.to_string(),
        ModuleExportName::StringLiteral(s) => s.value.to_string(),
    }
}

/// oxc の Declaration を内部 AST へ (export 付き宣言から再利用)。
fn convert_declaration(d: &oxc_ast::ast::Declaration) -> Result<Stmt, String> {
    use oxc_ast::ast::Declaration;
    match d {
        Declaration::VariableDeclaration(vd) => convert_var_decl(vd),
        Declaration::FunctionDeclaration(f) => convert_function_decl(f),
        Declaration::ClassDeclaration(c) => convert_class_decl(c),
        Declaration::TSEnumDeclaration(e) => convert_ts_enum(e),
        Declaration::TSInterfaceDeclaration(_) | Declaration::TSTypeAliasDeclaration(_) => {
            Ok(Stmt::Block { body: Vec::new(), scoped: false })
        }
        other => Err(format!("未対応の宣言: {other:?}")),
    }
}

/// 宣言が束縛する名前を集める (export の公開名に使う)。
fn declaration_names(d: &oxc_ast::ast::Declaration) -> Vec<(String, String)> {
    use oxc_ast::ast::Declaration;
    let mut out = Vec::new();
    match d {
        Declaration::VariableDeclaration(vd) => {
            for decl in &vd.declarations {
                bind_pattern_names(&convert_bind_pattern(&decl.id).unwrap_or(BindPattern::Ident(String::new())), &mut out);
            }
        }
        Declaration::FunctionDeclaration(f) => {
            if let Some(id) = &f.id {
                out.push((id.name.to_string(), id.name.to_string()));
            }
        }
        Declaration::ClassDeclaration(c) => {
            if let Some(id) = &c.id {
                out.push((id.name.to_string(), id.name.to_string()));
            }
        }
        _ => {}
    }
    out
}

fn bind_pattern_names(p: &BindPattern, out: &mut Vec<(String, String)>) {
    match p {
        BindPattern::Ident(n) => out.push((n.clone(), n.clone())),
        BindPattern::Array(items) => {
            for it in items.iter().flatten() {
                bind_pattern_names(it, out);
            }
        }
        BindPattern::ArrayRest(n) => out.push((n.clone(), n.clone())),
        BindPattern::ArrayRestPat(p) => bind_pattern_names(p, out),
        BindPattern::Object(members) => {
            for m in members {
                bind_pattern_names(&m.target, out);
            }
        }
        BindPattern::Default(inner, _) => bind_pattern_names(inner, out),
        BindPattern::Assign(_) => {}
    }
}

fn convert_function_decl(f: &oxc_ast::ast::Function) -> Result<Stmt, String> {
    let name = match &f.id {
        Some(id) => id.name.to_string(),
        None => return Err("無名関数宣言は未対応".into()),
    };
    let expr = convert_function_expr(f)?;
    match expr {
        Expr::Function { params, body, is_generator, is_async, is_strict, .. } => Ok(Stmt::Function {
            name,
            params,
            body,
            is_generator,
            is_async,
            is_arrow: false,
            is_strict,
        }),
        other => Err(format!("関数宣言の変換失敗: {other:?}")),
    }
}

/// 関数式 (名前付き / 無名) を Expr::Function へ。default export の無名関数にも使う。
fn convert_function_expr(f: &oxc_ast::ast::Function) -> Result<Expr, String> {
    let name = match &f.id {
        Some(id) => id.name.to_string(),
        None => "<anonymous>".to_string(),
    };
    let (params, mut prologue) = convert_params(&f.params)?;
    IN_FUNCTION.with(|c| c.set(true));
    let body = match &f.body {
        Some(b) => {
            let mut v = Vec::new();
            for d in &b.directives {
                v.push(Stmt::Expression(string_literal_expr(&d.expression)));
            }
            v.extend(convert_body(&b.statements)?);
            v
        }
        None => return Err("関数ボディ無しは未対応".into()),
    };
    let is_strict = detect_strict(&body);
    IN_FUNCTION.with(|c| c.set(false));
    prologue.extend(body);
    Ok(Expr::Function {
        name,
        params,
        body: prologue,
        is_generator: f.generator,
        is_async: f.r#async,
        is_arrow: false,
        is_strict,
    })
}

fn convert_class_decl(c: &oxc_ast::ast::Class) -> Result<Stmt, String> {
    let name = match &c.id {
        Some(id) => id.name.to_string(),
        None => return Err("無名 class 宣言は未対応".into()),
    };
    Ok(Stmt::ClassDecl {
        name,
        class: Box::new(convert_class(c)?),
    })
}

/// クラス定義 (`class ... {}`) を `Expr::Class` へ変換する。
/// ClassExpression / ClassDeclaration の両方から使う共通処理。
fn convert_class(c: &oxc_ast::ast::Class<'_>) -> Result<Expr, String> {
    let name = match &c.id {
        Some(id) => id.name.to_string(),
        None => "<anonymous>".to_string(),
    };
    let heritage = match &c.heritage {
        Some(h) => Some(Box::new(convert_expr(&h.expression)?)),
        None => None,
    };
    // Walk class body.
    let mut constructor_params = Vec::new();
    let mut constructor_body = Vec::new();
    let mut constructor_explicit = false;
    let mut methods = Vec::new();
    let mut instance_fields = Vec::new();
    let mut static_elements = Vec::new();
    for elem in &c.body.body {
        match elem {
            oxc_ast::ast::ClassElement::MethodDefinition(md) => {
                let (params, mut prologue) = convert_params(&md.value.params)?;
                let body_stmts = match &md.value.body {
                    Some(b) => {
                        IN_FUNCTION.with(|c| c.set(true));
                        let mut v = Vec::new();
                        for d in &b.directives {
                            v.push(Stmt::Expression(string_literal_expr(&d.expression)));
                        }
                        v.extend(convert_body(&b.statements)?);
                        IN_FUNCTION.with(|c| c.set(false));
                        v
                    }
                    None => Vec::new(),
                };
                prologue.extend(body_stmts);
                let body = prologue;
                if md.kind == oxc_ast::ast::MethodDefinitionKind::Constructor {
                    constructor_params = params;
                    constructor_body = body;
                    constructor_explicit = true;
                } else {
                    let func = Expr::Function {
                        name: match &md.value.id {
                            Some(id) => id.name.to_string(),
                            None => "<anonymous>".to_string(),
                        },
                        params,
                        body,
                        is_generator: md.value.generator,
                        is_async: md.value.r#async,
                        is_arrow: false,
                        is_strict: true,
                    };
                    let (key, computed, key_expr, private) = match &md.key {
                        oxc_ast::ast::PropertyKey::PrivateIdentifier(id) => {
                            (id.name.to_string(), false, None, true)
                        }
                        oxc_ast::ast::PropertyKey::StaticIdentifier(id) => {
                            (id.name.to_string(), false, None, false)
                        }
                        oxc_ast::ast::PropertyKey::StringLiteral(s) => {
                            (s.value.to_string(), false, None, false)
                        }
                        oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                            (crate::gc::number_to_index_key(n.value), false, None, false)
                        }
                        other => match other.as_expression() {
                            Some(e) => (
                                String::new(),
                                true,
                                Some(Box::new(convert_expr(e)?)),
                                false,
                            ),
                            None => return Err("未対応のメソッドキー".into()),
                        },
                    };
                    let kind = match md.kind {
                        oxc_ast::ast::MethodDefinitionKind::Method => ClassMethodKind::Method,
                        oxc_ast::ast::MethodDefinitionKind::Get => ClassMethodKind::Get,
                        oxc_ast::ast::MethodDefinitionKind::Set => ClassMethodKind::Set,
                        _ => ClassMethodKind::Method,
                    };
                    methods.push(ClassMethod {
                        key,
                        computed,
                        key_expr,
                        static_: md.r#static,
                        kind,
                        function: Box::new(func),
                        private,
                    });
                }
            }
            oxc_ast::ast::ClassElement::PropertyDefinition(pd) => {
                let (key, computed, key_expr, private) = match &pd.key {
                    oxc_ast::ast::PropertyKey::PrivateIdentifier(id) => {
                        (id.name.to_string(), false, None, true)
                    }
                    oxc_ast::ast::PropertyKey::StaticIdentifier(id) => {
                        (id.name.to_string(), false, None, false)
                    }
                    oxc_ast::ast::PropertyKey::StringLiteral(s) => {
                        (s.value.to_string(), false, None, false)
                    }
                    oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                        (crate::gc::number_to_index_key(n.value), false, None, false)
                    }
                    other => match other.as_expression() {
                        Some(e) => (
                            String::new(),
                            true,
                            Some(Box::new(convert_expr(e)?)),
                            false,
                        ),
                        None => return Err("未対応のフィールドキー".into()),
                    },
                };
                let initializer = match &pd.value {
                    Some(v) => Some(Box::new(convert_expr(v)?)),
                    None => None,
                };
                let field = InstanceField {
                    key,
                    computed,
                    key_expr,
                    initializer,
                    private,
                };
                if pd.r#static {
                    static_elements.push(StaticElement::Field(field));
                } else {
                    instance_fields.push(field);
                }
            }
            oxc_ast::ast::ClassElement::StaticBlock(sb) => {
                let mut body = Vec::new();
                for st in &sb.body {
                    body.push(convert_stmt(st)?);
                }
                static_elements.push(StaticElement::Block(body));
            }
            oxc_ast::ast::ClassElement::AccessorProperty(_) => {
                // accessor properties deferred
            }
            _ => {}
        }
    }
    // If no explicit constructor, leave empty (derived は default ctor を lowering 側で補う)。
    Ok(Expr::Class {
        name,
        heritage,
        constructor_params,
        constructor_body,
        constructor_explicit,
        methods,
        instance_fields,
        static_elements,
    })
}

fn convert_assign_target(
    t: &oxc_ast::ast::AssignmentTarget,
) -> Result<AssignTarget, String> {
    match t {
        oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(a) => {
            Ok(AssignTarget::Destructure(convert_array_assign_target(a)?))
        }
        oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(o) => {
            Ok(AssignTarget::Destructure(convert_object_assign_target(o)?))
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
        oxc_ast::ast::AssignmentTarget::PrivateFieldExpression(m) => {
            Ok(AssignTarget::PrivateMember {
                object: Box::new(convert_expr(&m.object)?),
                name: m.field.name.to_string(),
            })
        }
        other => Err(format!("未対応の代入先: {other:?}")),
    }
}

/// 関数パラメータを変換する。分割代入パターンは一時名を割り当て、
/// 本体先頭で分配する文 (prologue) を返す。
///
/// 一時名の接頭辞は関数の `length` を VM が復元できるように使い分ける:
/// - `__bang_paramN`: 単純な分割代入パターン (引数1個として数える)
/// - `__bang_argN`  : 既定値 / rest を持つ引数 (ここで length は打ち切られる)
fn convert_params(
    params: &oxc_ast::ast::FormalParameters,
) -> Result<(Vec<String>, Vec<Stmt>), String> {
    let (mut out, mut prologue) = convert_param_items(&params.items)?;
    if let Some(rest) = &params.rest {
        let start = out.len();
        let pat = convert_bind_pattern(&rest.rest.argument)?;
        // length は rest の位置で打ち切られるため `__bang_argN` を使う。
        let tmp = format!("__bang_arg{start}");
        out.push(tmp);
        prologue.push(Stmt::CollectRest { pattern: pat, start });
    }
    Ok((out, prologue))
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
        let has_default = p.initializer.is_some();
        let pat = match &p.initializer {
            Some(def) => BindPattern::Default(Box::new(pat), Box::new(convert_expr(def)?)),
            None => pat,
        };
        match pat {
            // 識別子で既定値も無ければ、そのまま引数名に使う。
            BindPattern::Ident(name) if !has_default => out.push(name),
            // パターン (または既定値付き) は一時名で受け取り、
            // 本体先頭の prologue で分配する。
            pat => {
                let tmp = if has_default {
                    format!("__bang_arg{i}")
                } else {
                    format!("__bang_param{i}")
                };
                out.push(tmp.clone());
                prologue.push(Stmt::BindParam {
                    pattern: pat,
                    source: Expr::Identifier(tmp),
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
    convert_params(&a.params)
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
            object: Box::new(convert_expr(&m.object)?),
            property: m.property.name.to_string(),
        }),
        oxc_ast::ast::SimpleAssignmentTarget::ComputedMemberExpression(m) => {
            Ok(AssignTarget::Index {
                object: Box::new(convert_expr(&m.object)?),
                index: Box::new(convert_expr(&m.expression)?),
            })
        }
        oxc_ast::ast::SimpleAssignmentTarget::PrivateFieldExpression(m) => {
            Ok(AssignTarget::PrivateMember {
                object: Box::new(convert_expr(&m.object)?),
                name: m.field.name.to_string(),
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
        return Ok(Stmt::Block { body, scoped: false });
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
        // `for (o.p of x)` / `for (a[i] in x)` のようなメンバ代入先。
        oxc_ast::ast::ForStatementLeft::StaticMemberExpression(m) => {
            Ok((VarKind::Assign, BindPattern::Assign(Box::new(AssignTarget::Member {
                object: Box::new(convert_expr(&m.object)?),
                property: m.property.name.to_string(),
            }))))
        }
        oxc_ast::ast::ForStatementLeft::ComputedMemberExpression(m) => {
            Ok((VarKind::Assign, BindPattern::Assign(Box::new(AssignTarget::Index {
                object: Box::new(convert_expr(&m.object)?),
                index: Box::new(convert_expr(&m.expression)?),
            }))))
        }
        other => Err(format!("for Headsの未対応形式: {other:?}")),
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
        Expression::BigIntLiteral(n) => Ok(Expr::BigInt(n.value.to_string())),
        // oxc の cooked 値は孤立サロゲートを U+FFFD+4桁hex で保持している。
        // その印を復号して UTF-16 コードユニット列へ戻す (U+FFFD に潰さない)。
        Expression::StringLiteral(s) => Ok(string_literal_expr(s)),
        Expression::BooleanLiteral(b) => Ok(Expr::Bool(b.value)),
        Expression::NullLiteral(_) => Ok(Expr::Null),
        Expression::Identifier(id) => Ok(Expr::Identifier(id.name.to_string())),
        Expression::ParenthesizedExpression(p) => convert_expr(&p.expression),
        // TS の型注釈・非null断言は実行時に消える (内側だけを残す)。
        Expression::TSAsExpression(a) => convert_expr(&a.expression),
        Expression::TSSatisfiesExpression(a) => convert_expr(&a.expression),
        Expression::TSNonNullExpression(a) => convert_expr(&a.expression),
        Expression::TSTypeAssertion(a) => convert_expr(&a.expression),
        Expression::TSInstantiationExpression(a) => convert_expr(&a.expression),
        Expression::ChainExpression(c) => convert_chain(&c.expression),
        Expression::YieldExpression(y) => Ok(Expr::Yield {
            delegate: y.delegate,
            value: match &y.argument {
                Some(e) => Some(Box::new(convert_expr(e)?)),
                None => None,
            },
        }),
        Expression::AwaitExpression(a) => {
            Ok(Expr::Await(Box::new(convert_expr(&a.argument)?)))
        }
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
            let op = convert_bin_op(b.operator)?;
            Ok(Expr::Binary {
                op,
                left: Box::new(convert_expr(&b.left)?),
                right: Box::new(convert_expr(&b.right)?),
            })
        }
        Expression::PrivateInExpression(e) => Ok(Expr::PrivateIn {
            object: Box::new(convert_expr(&e.right)?),
            name: e.left.name.to_string(),
        }),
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
                match a {
                    oxc_ast::ast::Argument::SpreadElement(s) => {
                        args.push(Expr::Spread(Box::new(convert_expr(&s.argument)?)));
                    }
                    _ => match a.as_expression() {
                        Some(e2) => args.push(convert_expr(e2)?),
                        None => return Err("スプレッド等の引数は未対応".into()),
                    },
                }
            }
            // super(...) は derived constructor の特別扱い。
            if matches!(c.callee, oxc_ast::ast::Expression::Super(_)) {
                return Ok(Expr::SuperCall { args });
            }
            let callee = Box::new(convert_expr(&c.callee)?);
            if c.optional {
                Ok(Expr::OptionalCall { callee, args })
            } else {
                Ok(Expr::Call { callee, args })
            }
        }
        Expression::Super(_) => Ok(Expr::Super),
        Expression::NewTarget(_) => {
            if !IN_FUNCTION.with(|c| c.get()) {
                return Err("new.target は関数内でのみ使用可能".into());
            }
            Ok(Expr::NewTarget)
        }
        // `import(spec)` は CallExpression ではなく ImportExpression として解析される。
        // options (第二引数) は現状無視する (evaluation は同期的に行うため)。
        Expression::ImportExpression(i) => {
            Ok(Expr::ImportDynamic(Box::new(convert_expr(&i.source)?)))
        }
        Expression::ImportMeta(_) => Ok(Expr::ImportMeta),
        Expression::NewExpression(n) => {
            let mut args = Vec::new();
            for a in &n.arguments {
                match a {
                    oxc_ast::ast::Argument::SpreadElement(s) => {
                        args.push(Expr::Spread(Box::new(convert_expr(&s.argument)?)));
                    }
                    _ => match a.as_expression() {
                        Some(e2) => args.push(convert_expr(e2)?),
                        None => return Err("スプレッド等の引数は未対応".into()),
                    },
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
        Expression::PrivateFieldExpression(m) => Ok(Expr::PrivateMember {
            object: Box::new(convert_expr(&m.object)?),
            name: m.field.name.to_string(),
        }),
        Expression::FunctionExpression(f) => {
            let name = match &f.id {
                Some(id) => id.name.to_string(),
                None => "<anonymous>".to_string(),
            };
            let (params, mut prologue) = convert_params(&f.params)?;
            IN_FUNCTION.with(|c| c.set(true));
            let body = match &f.body {
                Some(b) => {
                    let mut v = Vec::new();
                    for d in &b.directives {
                        v.push(Stmt::Expression(string_literal_expr(&d.expression)));
                    }
                    v.extend(convert_body(&b.statements)?);
                    v
                }
                None => return Err("関数ボディ無しは未対応".into()),
            };
            let __strict = detect_strict(&body);
            IN_FUNCTION.with(|c| c.set(false));
            prologue.extend(body);
            let body = prologue;
            Ok(Expr::Function {
                name,
                params,
                body,
                is_generator: f.generator,
                is_async: f.r#async,
                is_arrow: false,
                is_strict: __strict,
            })
        }
        Expression::ArrowFunctionExpression(a) => {
            let (params, mut prologue) = arrow_params(a)?;
            IN_FUNCTION.with(|c| c.set(true));
            let body = match &a.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => {
                    let mut v = Vec::new();
                    for d in &b.directives {
                        v.push(Stmt::Expression(string_literal_expr(&d.expression)));
                    }
                    v.extend(convert_body(&b.statements)?);
                    v
                }
                other => match other.as_expression() {
                    Some(e) => vec![Stmt::Return(Some(convert_expr(e)?))],
                    None => return Err("アロー関数の本体は未対応".into()),
                },
            };
            IN_FUNCTION.with(|c| c.set(false));
            prologue.extend(body);
            let body = prologue;
            Ok(Expr::Arrow { params, body, is_async: a.r#async })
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
                oxc_ast::ast::UnaryOperator::UnaryPlus => UnaryOp::Plus,
                oxc_ast::ast::UnaryOperator::Typeof => UnaryOp::Typeof,
                oxc_ast::ast::UnaryOperator::Void => UnaryOp::Void,
                oxc_ast::ast::UnaryOperator::BitwiseNot => UnaryOp::BitNot,
                oxc_ast::ast::UnaryOperator::Delete => UnaryOp::Delete,
            };
            Ok(Expr::Unary {
                op,
                expr: Box::new(convert_expr(&u.argument)?),
            })
        }
        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el {
                    oxc_ast::ast::ArrayExpressionElement::Elision(_) => {
                        items.push(ArrayElem::Hole)
                    }
                    oxc_ast::ast::ArrayExpressionElement::SpreadElement(s) => {
                        items.push(ArrayElem::Spread(convert_expr(&s.argument)?))
                    }
                    other => match other.as_expression() {
                        Some(e) => items.push(ArrayElem::Elem(convert_expr(e)?)),
                        None => return Err("配列要素の未対応形式".into()),
                    },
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
                    oxc_ast::ast::ObjectPropertyKind::SpreadProperty(sp) => {
                        props.push(ObjectProp::Spread(convert_expr(&sp.argument)?));
                    }
                    oxc_ast::ast::ObjectPropertyKind::ObjectProperty(op) => {
                        let is_get = match op.kind {
                            oxc_ast::ast::PropertyKind::Get => Some(true),
                            oxc_ast::ast::PropertyKind::Set => Some(false),
                            oxc_ast::ast::PropertyKind::Init => None,
                        };
                        if let Some(is_get) = is_get {
                            let (key, computed, key_expr) = match &op.key {
                                oxc_ast::ast::PropertyKey::StaticIdentifier(id) => (id.name.to_string(), false, None),
                                oxc_ast::ast::PropertyKey::StringLiteral(s) => (s.value.to_string(), false, None),
                                oxc_ast::ast::PropertyKey::NumericLiteral(n) => (crate::gc::number_to_index_key(n.value), false, None),
                                other => match other.as_expression() {
                                    Some(e) => (String::new(), true, Some(convert_expr(e)?)),
                                    None => return Err("未対応のプロパティキー".into()),
                                },
                            };
                            props.push(ObjectProp::Accessor {
                                is_get,
                                key,
                                computed,
                                key_expr,
                                value: convert_expr(&op.value)?,
                            });
                            continue;
                        }
                        let key = match &op.key {
                            oxc_ast::ast::PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                            oxc_ast::ast::PropertyKey::StringLiteral(s) => s.value.to_string(),
                            oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                                crate::gc::number_to_index_key(n.value)
                            }
                            other => match other.as_expression() {
                                Some(e) => {
                                    // 計算キー `{[expr]: v}`。
                                    props.push(ObjectProp::Computed(
                                        convert_expr(e)?,
                                        convert_expr(&op.value)?,
                                    ));
                                    continue;
                                }
                                None => return Err("未対応のプロパティキー".into()),
                            },
                        };
                        props.push(ObjectProp::KeyValue(key, convert_expr(&op.value)?));
                    }
                }
            }
            Ok(Expr::Object(props))
        }
        Expression::ClassExpression(c) => convert_class(c),
        Expression::TemplateLiteral(t) => {
            // quasis[i] が 式[i] の前、quasis[i+1] が式[i] の後に来る。
            // タグなしテンプレートは cooked 値を使う (raw はエスケープ文字列のままなので
            // 孤立サロゲートが VM へ届かない)。oxc の孤立サロゲート印もここで復号する。
            let cooked = |q: &oxc_ast::ast::TemplateElement| -> JsString {
                match q.value.cooked.as_ref() {
                    Some(s) => from_oxc_string(s.as_str(), q.lone_surrogates),
                    // 不正エスケープは oxc の diagnostics で既に弾かれているはず。
                    // 念のため raw へフォールバックする。
                    None => JsString::from_str(&q.value.raw),
                }
            };
            let mut parts = Vec::new();
            for (i, e) in t.expressions.iter().enumerate() {
                if let Some(q) = t.quasis.get(i) {
                    parts.push(TemplatePart::Str(cooked(q)));
                }
                parts.push(TemplatePart::Expr(convert_expr(e)?));
            }
            if let Some(q) = t.quasis.last() {
                parts.push(TemplatePart::Str(cooked(q)));
            }
            Ok(Expr::Template(parts))
        }
        Expression::TaggedTemplateExpression(t) => {
            // タグ付きテンプレートは cooked/raw の両方を保持する。
            let cooked = t
                .quasi
                .quasis
                .iter()
                .map(|q| {
                    q.value
                        .cooked
                        .as_ref()
                        .map(|s| from_oxc_string(s.as_str(), q.lone_surrogates))
                })
                .collect();
            let raw = t
                .quasi
                .quasis
                .iter()
                .map(|q| q.value.raw.to_string())
                .collect();
            let substs = t
                .quasi
                .expressions
                .iter()
                .map(convert_expr)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Expr::TaggedTemplate {
                tag: Box::new(convert_expr(&t.tag)?),
                cooked,
                raw,
                substs,
            })
        }
        oxc_ast::ast::Expression::RegExpLiteral(rl) => {
            let pattern = rl.regex.pattern.text.to_string();
            let flags = rl.regex.flags.to_string();
            Ok(Expr::RegExp { pattern, flags })
        }
        other => Err(format!("未対応の式: {other:?}")),
    }
}

pub fn detect_strict_program(stmts: &[Stmt]) -> bool {
    // import/export を含むプログラムは module なので常に strict。
    if stmts.iter().any(|s| {
        matches!(
            s,
            Stmt::Import { .. }
                | Stmt::ExportNamed { .. }
                | Stmt::ExportDefault { .. }
                | Stmt::ExportAll { .. }
        )
    }) {
        return true;
    }
    let mut found = false;
    for s in stmts {
        match s {
            Stmt::Expression(Expr::String(v)) if v.eq_str("use strict") => { found = true; }
            _ => break,
        }
    }
    found
}
fn detect_strict(body: &[Stmt]) -> bool {
    let mut found = false;
    for s in body {
        match s {
            Stmt::Expression(Expr::String(v)) if v.eq_str("use strict") => { found = true; }
            _ => break,
        }
    }
    found
}
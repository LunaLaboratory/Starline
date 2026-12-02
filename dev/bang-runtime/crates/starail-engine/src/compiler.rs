//! Bang内部AST → バイトコードへのコンパイラ。

use crate::ast::{ArrayElem, AssignTarget, BinOp, BindPattern, Expr, LogicOp, Stmt, SwitchCase, UnaryOp, VarKind};
use crate::vm::Op;
use std::collections::{HashMap, HashSet};

// 分割代入の `BindPattern::Assign` (メンバ代入) 用のスクラッチスロット番号。
// コンパイル順に単調増加で割り当てるため、入れ子でも衝突しない。
thread_local! {
    static SCRATCH_COUNTER: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn next_scratch() -> usize {
    SCRATCH_COUNTER.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    })
}

// private name 環境 (Phase 6G1/6G2/6G3)。
// class body ごとに lexical scope を積み、`#x` を「その class 評価で生成した
// private name を保持する変数」へ解決する。変数名はユーザーが書けない `%` 始まり。
// instance / static は別 namespace (同名 `#x` でも別 private name)。
#[derive(Default)]
struct PrivScope {
    instance: HashMap<String, String>,
    static_: HashMap<String, String>,
}

thread_local! {
    static PRIVATE_SCOPES: std::cell::RefCell<Vec<PrivScope>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// 現在コンパイル中のメソッド/フィールドが static か (private name 解決用)。
    static PRIVATE_STATIC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 現在コンパイル中のクラス名 (static private name の `C.#x` 解決用)。
    static CURRENT_CLASS_NAME: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

static PRIVATE_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn private_is_static() -> bool {
    PRIVATE_STATIC.with(|c| c.get())
}

fn current_class_name() -> Option<String> {
    CURRENT_CLASS_NAME.with(|c| c.borrow().clone())
}

/// `obj.#x` の解決が static private name を指すべきかどうか。
fn private_prefer_static(obj: &Expr) -> bool {
    match obj {
        Expr::This => private_is_static(),
        Expr::Identifier(n) => current_class_name().as_deref() == Some(n.as_str()),
        _ => false,
    }
}

/// class body の private name scope を push する。drop で必ず pop される。
struct PrivateScopeGuard;

impl PrivateScopeGuard {
    fn new() -> Self {
        PRIVATE_SCOPES.with(|s| s.borrow_mut().push(PrivScope::default()));
        PrivateScopeGuard
    }
}

impl Drop for PrivateScopeGuard {
    fn drop(&mut self) {
        PRIVATE_SCOPES.with(|s| {
            s.borrow_mut().pop();
        });
    }
}

/// class コンパイル中、CURRENT_CLASS_NAME を設定する guard。
/// 入れ子の class でも外側のクラス名を復元する (None で潰さない)。
struct ClassNameGuard {
    prev: Option<String>,
}
impl ClassNameGuard {
    fn new(name: String) -> Self {
        let prev = CURRENT_CLASS_NAME.with(|c| c.replace(Some(name)));
        ClassNameGuard { prev }
    }
}
impl Drop for ClassNameGuard {
    fn drop(&mut self) {
        CURRENT_CLASS_NAME.with(|c| *c.borrow_mut() = self.prev.take());
    }
}

/// `#x` を現在の class scope に宣言し、private name を保持する変数名を返す。
fn private_declare(text: &str, is_static: bool) -> Result<String, String> {
    let seq = PRIVATE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let var = format!("%pn{seq}$#{text}");
    PRIVATE_SCOPES.with(|s| {
        let mut stack = s.borrow_mut();
        let scope = stack
            .last_mut()
            .ok_or("private name は class body 内でのみ宣言できる")?;
        let map = if is_static { &mut scope.static_ } else { &mut scope.instance };
        if map.contains_key(text) {
            return Err(format!("重複した private name: #{text}"));
        }
        map.insert(text.to_string(), var.clone());
        Ok(var)
    })
}

/// `#x` を lexical class scope から解決する (内側優先)。
/// `prefer_static` は、アクセス対象が static 文脈 (this が class、または class 名) のとき true。
fn private_resolve(text: &str, prefer_static: bool) -> Option<String> {
    PRIVATE_SCOPES.with(|s| {
        let stack = s.borrow();
        for scope in stack.iter().rev() {
            let first = if prefer_static {
                &scope.static_
            } else {
                &scope.instance
            };
            let second = if prefer_static {
                &scope.instance
            } else {
                &scope.static_
            };
            if let Some(v) = first.get(text) {
                return Some(v.clone());
            }
            if let Some(v) = second.get(text) {
                return Some(v.clone());
            }
            // fall back: nothing
        }
        None
    })
}

/// class メソッド/accessor の関数値をスタックに積む。
fn compile_method_function(
    m: &crate::ast::ClassMethod,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    PRIVATE_STATIC.with(|c| c.set(m.static_));
    match m.function.as_ref() {
        Expr::Function {
            name,
            params,
            body,
            is_generator,
            is_async,
            is_arrow,
            is_strict,
        } => {
            let code = compile_function_body(body, *is_strict)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: *is_generator,
                is_async: *is_async,
                is_arrow: *is_arrow,
                is_strict: *is_strict || ENCLOSING_STRICT.get(),
            });
        }
        other => compile_expr(other, ops, loop_ctx)?,
    }
    PRIVATE_STATIC.with(|c| c.set(false));
    Ok(())
}

/// class 内 private element の種別 (getter/setter は 1 つに統合する)。
#[derive(Clone, Copy, PartialEq)]
enum PrivKind {
    Field,
    Method,
    Accessor { get: bool, set: bool },
}

/// private element を登録する。重複や field/method と accessor の混在は早期エラー。
/// instance と static は別 namespace なので、同名でも static-ness が異なれば共存できる。
fn private_kind_add(
    kinds: &mut Vec<(String, bool, PrivKind)>,
    name: &str,
    is_static: bool,
    kind: PrivKind,
) -> Result<(), String> {
    match kinds
        .iter_mut()
        .find(|(n, _, _)| *n == name)
    {
        None => {
            kinds.push((name.to_string(), is_static, kind));
            Ok(())
        }
        Some((_, existing_static, existing)) => {
            // 同名 private name で instance/static が異なる場合は SyntaxError 相当。
            if *existing_static != is_static {
                return Err(format!("重複した private name: #{name}"));
            }
            match (*existing, kind) {
                (
                    PrivKind::Accessor { get: g, set: s },
                    PrivKind::Accessor {
                        get: ng,
                        set: ns,
                    },
                ) => {
                    if (ng && g) || (ns && s) {
                        return Err(format!("重複した private name: #{name}"));
                    }
                    *existing = PrivKind::Accessor {
                        get: g || ng,
                        set: s || ns,
                    };
                    Ok(())
                }
                _ => Err(format!("重複した private name: #{name}")),
            }
        }
    }
}


/// 式だけをコンパイルする (値が1つスタックに残る)。
/// `eval("式")` で、その式の値を呼出結果にしたいとき使う。
/// 呼出引数をコンパイルする。
/// spread が含まれる場合は args 配列をスタックに積んで true を返す。
/// そうでなければ個別に式を評価して false を返す (nargs は args.len())。
fn compile_call_args(args: &[Expr], ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<bool, String> {
    if !args.iter().any(|a| matches!(a, Expr::Spread(_))) {
        for a in args {
            compile_expr(a, ops, loop_ctx)?;
        }
        return Ok(false);
    }
    ops.push(Op::NewArray(0));
    for a in args {
        match a {
            Expr::Spread(e) => {
                compile_expr(e, ops, loop_ctx)?;
                ops.push(Op::ArraySpread);
            }
            _ => {
                compile_expr(a, ops, loop_ctx)?;
                ops.push(Op::ArrayAppend);
            }
        }
    }
    Ok(true)
}

pub fn compile_expression(e: &Expr) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    compile_expr(e, &mut ops, &mut LoopCtx::none())?;
    Ok(ops)
}

/// Static gating: returns true if the statements may create functions or use eval,
/// requiring per-iteration environments for correctness.
fn contains_closure_or_eval_stmts(stmts: &[Stmt]) -> bool {
    for s in stmts {
        if contains_closure_or_eval_stmt(s) {
            return true;
        }
    }
    false
}

fn contains_closure_or_eval_stmt(s: &Stmt) -> bool {
    match s {
        Stmt::Expression(e) | Stmt::VarDecl { init: Some(e), .. } => contains_closure_or_eval_expr(e),
        Stmt::VarDecl { .. } => false,
        Stmt::Block { body, .. } => contains_closure_or_eval_stmts(body),
        Stmt::With { object, body } => {
            contains_closure_or_eval_expr(object) || contains_closure_or_eval_stmts(body)
        }
        Stmt::If { test, cons, alt } => {
            contains_closure_or_eval_expr(test)
                || contains_closure_or_eval_stmts(cons)
                || contains_closure_or_eval_stmts(alt)
        }
        Stmt::While { test, body } => {
            contains_closure_or_eval_expr(test) || contains_closure_or_eval_stmts(body)
        }
        Stmt::DoWhile { body, test } => {
            contains_closure_or_eval_stmts(body) || contains_closure_or_eval_expr(test)
        }
        Stmt::For { init, test, update, body } => {
            init.as_ref().map_or(false, |s| contains_closure_or_eval_stmt(s))
                || test.as_ref().map_or(false, |e| contains_closure_or_eval_expr(e))
                || update.as_ref().map_or(false, |e| contains_closure_or_eval_expr(e))
                || contains_closure_or_eval_stmts(body)
        }
        Stmt::ForIn { body, .. } | Stmt::ForOf { body, .. } => {
            contains_closure_or_eval_stmts(body)
        }
        Stmt::Switch { discriminant, cases } => {
            contains_closure_or_eval_expr(discriminant)
                || cases.iter().any(|c| {
                    let body = match c {
                        crate::ast::SwitchCase::Case(_, b) | crate::ast::SwitchCase::Default(b) => b,
                    };
                    contains_closure_or_eval_stmts(body)
                })
        }
        Stmt::Try { body, handler, finally, .. } => {
            contains_closure_or_eval_stmts(body)
                || contains_closure_or_eval_stmts(handler)
                || contains_closure_or_eval_stmts(finally)
        }
        Stmt::Function { .. } => true,
        Stmt::Return(Some(e)) => contains_closure_or_eval_expr(e),
        Stmt::Throw(e) => contains_closure_or_eval_expr(e),
        Stmt::Assign { value, .. } => contains_closure_or_eval_expr(value),
        Stmt::Labeled { body, .. } => contains_closure_or_eval_stmt(body),
        _ => false,
    }
}

fn contains_closure_or_eval_expr(e: &Expr) -> bool {
    match e {
        Expr::Function { .. } | Expr::Arrow { .. } => true,
        Expr::Call { callee, args } => {
            // eval or new Function
            if let Expr::Identifier(name) = callee.as_ref() {
                if name == "eval" {
                    return true;
                }
            }
            if let Expr::Member { object, property } = callee.as_ref() {
                if property == "eval" {
                    return true;
                }
            }
            // new Function
            if let Expr::Identifier(name) = callee.as_ref() {
                if name == "Function" {
                    return true;
                }
            }
            contains_closure_or_eval_expr(callee)
                || args.iter().any(|a| contains_closure_or_eval_expr(a))
        }
        Expr::New { callee, args } => {
            if let Expr::Identifier(name) = callee.as_ref() {
                if name == "Function" {
                    return true;
                }
            }
            contains_closure_or_eval_expr(callee)
                || args.iter().any(|a| contains_closure_or_eval_expr(a))
        }
        Expr::Binary { left, right, .. } => {
            contains_closure_or_eval_expr(left) || contains_closure_or_eval_expr(right)
        }
        Expr::Unary { expr, .. } => contains_closure_or_eval_expr(expr),
        Expr::Conditional { test, cons, alt } => {
            contains_closure_or_eval_expr(test)
                || contains_closure_or_eval_expr(cons)
                || contains_closure_or_eval_expr(alt)
        }
        Expr::Logical { left, right, .. } => {
            contains_closure_or_eval_expr(left) || contains_closure_or_eval_expr(right)
        }
        Expr::Member { object, .. } => contains_closure_or_eval_expr(object),
        Expr::Index { object, index } => {
            contains_closure_or_eval_expr(object) || contains_closure_or_eval_expr(index)
        }
        Expr::Array(elements) => elements.iter().any(|e| match e {
            crate::ast::ArrayElem::Elem(e) | crate::ast::ArrayElem::Spread(e) => contains_closure_or_eval_expr(e),
            _ => false,
        }),
        Expr::Object(props) => props.iter().any(|p| match p {
            crate::ast::ObjectProp::KeyValue(_, v) => contains_closure_or_eval_expr(v),
            crate::ast::ObjectProp::Computed(k, v) => contains_closure_or_eval_expr(k) || contains_closure_or_eval_expr(v),
            crate::ast::ObjectProp::Spread(e) => contains_closure_or_eval_expr(e),
            _ => false,
        }),
        Expr::Template(parts) => parts.iter().any(|p| match p {
            crate::ast::TemplatePart::Expr(e) => contains_closure_or_eval_expr(e),
            _ => false,
        }),
        Expr::TaggedTemplate { tag, substs, .. } => {
            contains_closure_or_eval_expr(tag)
                || substs.iter().any(|e| contains_closure_or_eval_expr(e))
        }
        Expr::Yield { value, .. } => value.as_ref().map_or(true, |e| contains_closure_or_eval_expr(e)),
        _ => false,
    }
}

thread_local! {
    static ENCLOSING_STRICT: std::cell::Cell<bool> = std::cell::Cell::new(false);
    /// タグ付きテンプレートのサイト ID (template object の同一性確保用)。
    static NEXT_TEMPLATE_SITE: std::cell::Cell<usize> = std::cell::Cell::new(0);
}

/// ES module の早期エラー (spec の link 時検査に相当する compile 時検査)。
/// - 同じ公開名の重複 export (`export default` と `export {x as default}` を含む)
/// - 同じローカル名の重複 import
/// - import ローカル束縛とモジュールトップレベル宣言の衝突
fn validate_module_early_errors(stmts: &[Stmt]) -> Result<(), String> {
    let mut exports: HashSet<String> = HashSet::new();
    let mut imports: HashSet<String> = HashSet::new();
    for s in stmts {
        collect_module_binding_names(s, &mut exports, &mut imports)?;
    }
    let mut declared: HashSet<String> = HashSet::new();
    module_top_level_declarations(stmts, &mut declared);
    for n in &imports {
        if declared.contains(n) {
            return Err(format!("SyntaxError: Identifier '{n}' has already been declared"));
        }
    }
    Ok(())
}

/// import/export 名を (export 宣言のラッパ Block も含めて) 再帰的に集める。
fn collect_module_binding_names(
    s: &Stmt,
    exports: &mut HashSet<String>,
    imports: &mut HashSet<String>,
) -> Result<(), String> {
    match s {
        Stmt::Import { bindings, .. } => {
            for b in bindings {
                let local = match b {
                    crate::ast::ImportBinding::Named { local, .. }
                    | crate::ast::ImportBinding::Default { local }
                    | crate::ast::ImportBinding::Namespace { local } => local,
                };
                if !imports.insert(local.clone()) {
                    return Err(format!("SyntaxError: Identifier '{local}' has already been declared"));
                }
            }
        }
        Stmt::ExportNamed { names, .. } => {
            for (_, exported) in names {
                if !exports.insert(exported.clone()) {
                    return Err(format!("SyntaxError: Duplicate export name '{exported}'"));
                }
            }
        }
        Stmt::ExportDefault { .. } => {
            if !exports.insert("default".to_string()) {
                return Err("SyntaxError: Duplicate export name 'default'".to_string());
            }
        }
        Stmt::ExportAll { namespace, .. } => {
            if let Some(ns) = namespace {
                if !exports.insert(ns.clone()) {
                    return Err(format!("SyntaxError: Duplicate export name '{ns}'"));
                }
            }
        }
        Stmt::Block { body, .. } => {
            for s2 in body { collect_module_binding_names(s2, exports, imports)?; }
        }
        Stmt::With { body, .. } => {
            for s2 in body { collect_module_binding_names(s2, exports, imports)?; }
        }
        Stmt::If { cons, alt, .. } => {
            for s2 in cons { collect_module_binding_names(s2, exports, imports)?; }
            for s2 in alt { collect_module_binding_names(s2, exports, imports)?; }
        }
        Stmt::While { body, .. } | Stmt::DoWhile { body, .. }
        | Stmt::ForIn { body, .. } | Stmt::ForOf { body, .. } => {
            for s2 in body { collect_module_binding_names(s2, exports, imports)?; }
        }
        Stmt::For { init, body, .. } => {
            if let Some(i) = init { collect_module_binding_names(i, exports, imports)?; }
            for s2 in body { collect_module_binding_names(s2, exports, imports)?; }
        }
        Stmt::Switch { cases, .. } => {
            for c in cases {
                let body = match c {
                    crate::ast::SwitchCase::Case(_, b) | crate::ast::SwitchCase::Default(b) => b,
                };
                for s2 in body { collect_module_binding_names(s2, exports, imports)?; }
            }
        }
        Stmt::Try { body, handler, finally, .. } => {
            for s2 in body { collect_module_binding_names(s2, exports, imports)?; }
            for s2 in handler { collect_module_binding_names(s2, exports, imports)?; }
            for s2 in finally { collect_module_binding_names(s2, exports, imports)?; }
        }
        Stmt::Labeled { body, .. } => collect_module_binding_names(body, exports, imports)?,
        _ => {}
    }
    Ok(())
}

/// モジュールトップレベルの束縛名 (let/const/class/var/function) を集める。
/// `export const x` は `Block { scoped: false }` で包まれるのでその中も見る。
fn module_top_level_declarations(stmts: &[Stmt], out: &mut HashSet<String>) {
    for s in stmts {
        match s {
            Stmt::Block { body, scoped: false } => {
                for s2 in body { module_top_level_declarations(std::slice::from_ref(s2), out); }
            }
            Stmt::Function { name, .. } => { out.insert(name.clone()); }
            _ => {
                for n in lexical_decl_names(s) { out.insert(n); }
                let mut vars = HashSet::new();
                collect_var_decl_names(s, &mut vars);
                out.extend(vars);
            }
        }
    }
}

// ES2022 strict-mode early errors that oxc does not surface through the
// simplified Bang AST.  The parser keeps only binding/assignment names, so the
// source-text-only rules (octal literals/escapes) cannot be checked here.
const STRICT_RESERVED_NAMES: &[&str] = &[
    "eval", "arguments", "implements", "interface", "let", "package", "private",
    "protected", "public", "static", "yield",
];

fn strict_name_error(name: &str) -> Result<(), String> {
    if STRICT_RESERVED_NAMES.contains(&name) {
        Err(format!(
            "SyntaxError: Unexpected identifier '{}' in strict mode code",
            name
        ))
    } else {
        Ok(())
    }
}

fn validate_strict_pattern(p: &crate::ast::BindPattern, strict: bool) -> Result<(), String> {
    use crate::ast::BindPattern::*;
    match p {
        Ident(n) | ArrayRest(n) => {
            if strict {
                strict_name_error(n)?;
            }
        }
        ArrayRestPat(p) => validate_strict_pattern(p, strict)?,
        Array(items) => {
            for item in items.iter().flatten() {
                validate_strict_pattern(item, strict)?;
            }
        }
        Object(members) => {
            for m in members {
                if let Some(e) = &m.computed {
                    validate_strict_expr(e, strict)?;
                }
                validate_strict_pattern(&m.target, strict)?;
            }
        }
        Default(p, e) => {
            validate_strict_pattern(p, strict)?;
            validate_strict_expr(e, strict)?;
        }
        Assign(target) => validate_strict_target(target, strict)?,
    }
    Ok(())
}

fn validate_strict_target(t: &crate::ast::AssignTarget, strict: bool) -> Result<(), String> {
    match t {
        crate::ast::AssignTarget::Var(n) => {
            if strict {
                strict_name_error(n)?;
            }
        }
        crate::ast::AssignTarget::Destructure(p) => validate_strict_pattern(p, strict)?,
        crate::ast::AssignTarget::Member { object, .. }
        | crate::ast::AssignTarget::PrivateMember { object, .. } => {
            validate_strict_expr(object, strict)?
        }
        crate::ast::AssignTarget::Index { object, index } => {
            validate_strict_expr(object, strict)?;
            validate_strict_expr(index, strict)?;
        }
    }
    Ok(())
}

fn validate_strict_params(params: &[String], strict: bool) -> Result<(), String> {
    if !strict {
        return Ok(());
    }
    let mut seen = std::collections::HashSet::new();
    for p in params {
        strict_name_error(p)?;
        if !seen.insert(p.as_str()) {
            return Err(format!(
                "SyntaxError: Duplicate parameter name '{}' in strict mode code",
                p
            ));
        }
    }
    Ok(())
}

/// Recursively validate strict-mode early errors. `strict` is the strictness of
/// the enclosing code (strict program, strict eval or strict function).
fn validate_strict_stmts(stmts: &[Stmt], strict: bool) -> Result<(), String> {
    for s in stmts {
        validate_strict_stmt(s, strict)?;
    }
    Ok(())
}

/// パーサ側から呼ぶ strict 早期エラー検査。
///
/// strict がソース文本身 (directive / module) から分かる場合は parse 段階で
/// 検出し、Test262 の `negative: phase: parse` と一致させる。eval のように
/// 呼出元から strict を継承する場合も、同じ検査を compile 前に通す。
pub fn validate_strict_syntax(stmts: &[Stmt], strict: bool) -> Result<(), String> {
    validate_strict_stmts(stmts, strict)
}

/// eval コードのトップレベル `var` 宣言名 (EvalDeclarationInstantiation 用)。
pub fn eval_var_declared_names(stmts: &[Stmt]) -> HashSet<String> {
    let mut names = HashSet::new();
    for s in stmts {
        collect_var_decl_names(s, &mut names);
    }
    names
}

fn validate_strict_stmt(s: &Stmt, strict: bool) -> Result<(), String> {
    use crate::ast::Stmt::*;
    match s {
        Expression(e) | Throw(e) => validate_strict_expr(e, strict)?,
        VarDecl { target, init, .. } => {
            if let Some(e) = init {
                validate_strict_expr(e, strict)?;
            }
            validate_strict_pattern(target, strict)?;
        }
        ClassDecl { name, class } => {
            if strict {
                strict_name_error(name)?;
            }
            validate_strict_expr(class, strict)?;
        }
        Assign { target, value, .. } => {
            validate_strict_target(target, strict)?;
            validate_strict_expr(value, strict)?;
        }
        CollectRest { pattern, .. } | BindParam { pattern, source: _ } => {
            validate_strict_pattern(pattern, strict)?;
            if let BindParam { source, .. } = s {
                validate_strict_expr(source, strict)?;
            }
        }
        Block { body, .. } => validate_strict_stmts(body, strict)?,
        With { object, body } => {
            // `with` は strict code で構文エラー (parse 相当の早期エラー)。
            if strict {
                return Err("SyntaxError: 'with' is not allowed in strict mode code".into());
            }
            validate_strict_expr(object, strict)?;
            validate_strict_stmts(body, strict)?;
        }
        If { test, cons, alt } => {
            validate_strict_expr(test, strict)?;
            validate_strict_stmts(cons, strict)?;
            validate_strict_stmts(alt, strict)?;
        }
        While { test, body } => {
            validate_strict_expr(test, strict)?;
            validate_strict_stmts(body, strict)?;
        }
        DoWhile { body, test } => {
            validate_strict_stmts(body, strict)?;
            validate_strict_expr(test, strict)?;
        }
        Labeled { body, .. } => validate_strict_stmt(body, strict)?,
        For { init, test, update, body } => {
            if let Some(i) = init {
                validate_strict_stmt(i, strict)?;
            }
            if let Some(t) = test {
                validate_strict_expr(t, strict)?;
            }
            if let Some(u) = update {
                validate_strict_expr(u, strict)?;
            }
            validate_strict_stmts(body, strict)?;
        }
        ForIn { target, object, body, .. } | ForOf { target, iterable: object, body, .. } => {
            validate_strict_expr(object, strict)?;
            validate_strict_pattern(target, strict)?;
            validate_strict_stmts(body, strict)?;
        }
        Switch { discriminant, cases } => {
            validate_strict_expr(discriminant, strict)?;
            for c in cases {
                let body = match c {
                    crate::ast::SwitchCase::Case(_, b) | crate::ast::SwitchCase::Default(b) => b,
                };
                validate_strict_stmts(body, strict)?;
            }
        }
        Function { name, params, body, is_strict, .. } => {
            if strict {
                strict_name_error(name)?;
            }
            let inner = strict || *is_strict;
            validate_strict_params(params, inner)?;
            validate_strict_stmts(body, inner)?;
        }
        Return(Some(e)) => validate_strict_expr(e, strict)?,
        Try { body, param, handler, finally, .. } => {
            validate_strict_stmts(body, strict)?;
            if let Some(p) = param {
                if strict {
                    strict_name_error(p)?;
                }
            }
            validate_strict_stmts(handler, strict)?;
            validate_strict_stmts(finally, strict)?;
        }
        _ => {}
    }
    Ok(())
}

fn validate_strict_expr(e: &Expr, strict: bool) -> Result<(), String> {
    use crate::ast::Expr::*;
    match e {
        Identifier(n) => {
            // A bare reference is legal in strict code; only bindings and
            // assignment targets are checked.
            let _ = n;
        }
        Assign { target, value, .. } => {
            validate_strict_target(target, strict)?;
            validate_strict_expr(value, strict)?;
        }
        Update { target, .. } => validate_strict_target(target, strict)?,
        Unary { op, expr } => {
            // `delete IdentifierReference` は strict code の早期エラー
            // (括弧で包んでも AST は同じ Identifier なのでここで検出できる)。
            if strict && *op == crate::ast::UnaryOp::Delete {
                if matches!(expr.as_ref(), Identifier(_)) {
                    return Err(
                        "SyntaxError: Delete of unqualified identifier in strict mode".into(),
                    );
                }
            }
            validate_strict_expr(expr, strict)?;
        }
        Await(expr) | Spread(expr) => validate_strict_expr(expr, strict)?,
        Binary { left, right, .. }
        | Logical { left, right, .. } => {
            validate_strict_expr(left, strict)?;
            validate_strict_expr(right, strict)?;
        }
        Member { object, .. } | OptionalMember { object, .. } | PrivateMember { object, .. }
        | PrivateIn { object, .. } => validate_strict_expr(object, strict)?,
        Index { object, index } => {
            validate_strict_expr(object, strict)?;
            validate_strict_expr(index, strict)?;
        }
        Conditional { test, cons, alt } => {
            validate_strict_expr(test, strict)?;
            validate_strict_expr(cons, strict)?;
            validate_strict_expr(alt, strict)?;
        }
        Sequence(items) => {
            for item in items {
                validate_strict_expr(item, strict)?;
            }
        }
        Call { callee, args } | New { callee, args } => {
            validate_strict_expr(callee, strict)?;
            for a in args {
                validate_strict_expr(a, strict)?;
            }
        }
        Array(elems) => {
            for el in elems {
                match el {
                    crate::ast::ArrayElem::Elem(e) | crate::ast::ArrayElem::Spread(e) => {
                        validate_strict_expr(e, strict)?
                    }
                    crate::ast::ArrayElem::Hole => {}
                }
            }
        }
        Object(props) => {
            for p in props {
                match p {
                    crate::ast::ObjectProp::KeyValue(_, v)
                    | crate::ast::ObjectProp::Spread(v) => validate_strict_expr(v, strict)?,
                    crate::ast::ObjectProp::Computed(k, v) => {
                        validate_strict_expr(k, strict)?;
                        validate_strict_expr(v, strict)?;
                    }
                    crate::ast::ObjectProp::Accessor { key_expr, value, .. } => {
                        if let Some(e) = key_expr {
                            validate_strict_expr(e, strict)?;
                        }
                        validate_strict_expr(value, strict)?;
                    }
                }
            }
        }
        Template(parts) => {
            for p in parts {
                if let crate::ast::TemplatePart::Expr(e) = p {
                    validate_strict_expr(e, strict)?;
                }
            }
        }
        TaggedTemplate { tag, substs, .. } => {
            validate_strict_expr(tag, strict)?;
            for e in substs {
                validate_strict_expr(e, strict)?;
            }
        }
        Yield { value, .. } => {
            if let Some(e) = value {
                validate_strict_expr(e, strict)?;
            }
        }
        Function { name, params, body, is_strict, .. } => {
            if strict {
                strict_name_error(name)?;
            }
            let inner = strict || *is_strict;
            validate_strict_params(params, inner)?;
            validate_strict_stmts(body, inner)?;
        }
        Arrow { params, body, .. } => {
            validate_strict_params(params, strict)?;
            validate_strict_stmts(body, strict)?;
        }
        Class {
            name,
            heritage,
            constructor_params,
            constructor_body,
            methods,
            instance_fields,
            static_elements,
            ..
        } => {
            if strict {
                strict_name_error(name)?;
            }
            if let Some(h) = heritage {
                validate_strict_expr(h, strict)?;
            }
            // Class bodies are always strict code.
            validate_strict_params(constructor_params, true)?;
            validate_strict_stmts(constructor_body, true)?;
            for m in methods {
                if let Some(e) = &m.key_expr {
                    validate_strict_expr(e, true)?;
                }
                validate_strict_expr(&m.function, true)?;
            }
            for f in instance_fields {
                if let Some(e) = &f.key_expr {
                    validate_strict_expr(e, true)?;
                }
                if let Some(e) = &f.initializer {
                    validate_strict_expr(e, true)?;
                }
            }
            for el in static_elements {
                match el {
                    crate::ast::StaticElement::Field(f) => {
                        if let Some(e) = &f.key_expr {
                            validate_strict_expr(e, true)?;
                        }
                        if let Some(e) = &f.initializer {
                            validate_strict_expr(e, true)?;
                        }
                    }
                    crate::ast::StaticElement::Block(b) => validate_strict_stmts(b, true)?,
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub fn compile(stmts: &[Stmt]) -> Result<Vec<Op>, String> {
    compile_with_strict(stmts, crate::parser::detect_strict_program(stmts))
}

/// 呼出元が strict かどうかを明示してコンパイルする (直接 eval 用)。
/// strict プログラム自身のディレクティブも strict として扱う。
pub fn compile_with_strict(stmts: &[Stmt], strict: bool) -> Result<Vec<Op>, String> {
    validate_strict_stmts(stmts, strict)?;
    let prev = ENCLOSING_STRICT.get();
    // strict プログラム (directive / module) や strict 呼出元の eval は
    // with / delete 識別子 などの early error 判定に効かせる。
    ENCLOSING_STRICT.set(strict);
    let result = compile_inner(stmts);
    ENCLOSING_STRICT.set(prev);
    result
}

fn compile_inner(stmts: &[Stmt]) -> Result<Vec<Op>, String> {
    validate_module_early_errors(stmts)?;
    let mut ops = Vec::new();
    // トップレベルスコープの重複宣言検出。
    {
        let mut seen: HashSet<String> = HashSet::new();
        for s in stmts {
            for n in lexical_decl_names(s) {
                if !seen.insert(n.clone()) {
                    return Err(format!("SyntaxError: Identifier '{}' has already been declared", n));
                }
            }
        }
    }
    // FunctionDeclaration hoisting
    for s in stmts {
        if let Stmt::Function { name, params, body, is_generator, is_async, is_arrow, is_strict } = s {
            let code = compile_function_body(body, *is_strict)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: *is_generator,
                is_async: *is_async,
                is_arrow: *is_arrow,
                is_strict: *is_strict || ENCLOSING_STRICT.get(),
            });
            ops.push(Op::DeclareVar { name: name.clone() });
            ops.push(Op::StoreVar(name.clone()));
        }
    }
    let mut var_names: HashSet<String> = HashSet::new();
    for s in stmts { collect_var_decl_names(s, &mut var_names); }
    {
        let mut all_lex: HashSet<String> = HashSet::new();
        for s in stmts { collect_all_lexical_names(s, &mut all_lex); }
        for n in &all_lex {
            if var_names.contains(n) {
                return Err(format!("SyntaxError: Identifier '{}' has already been declared", n));
            }
        }
    }
    for name in &var_names { ops.push(Op::DeclareVar { name: name.clone() }); }
    for s in stmts {
        collect_lexical_decls(s, &mut ops);
    }
    // ES module の依存評価は本文より前 (ModuleEvaluation: 再帰的に prerequisite を
    // 先に評価する)。import / export-from はソース中の位置に関わらず先頭へ寄せる。
    // 宣言 (Function/Var/Lexical) の前段はそのまま残すことで循環参照から
    // 関数束縛が参照できるようにする。
    let decl_prefix_len = ops.len();
    for s in stmts {
        if matches!(s, Stmt::Function { .. }) { continue; }
        compile_stmt(s, &mut ops, &mut LoopCtx::none())?;
    }
    {
        let body = ops.split_off(decl_prefix_len);
        let mut hoisted = Vec::new();
        let mut rest = Vec::new();
        for op in body {
            match &op {
                Op::Import { .. }
                | Op::ExportNamed { source: Some(_), .. }
                | Op::ExportAll { .. } => hoisted.push(op),
                _ => rest.push(op),
            }
        }
        hoisted.extend(rest);
        ops.extend(hoisted);
    }
    ops.push(Op::Halt);
    Ok(ops)
}

fn collect_lexical_decls(s: &Stmt, ops: &mut Vec<Op>) {
    match s {
        Stmt::VarDecl { kind, target, .. } if matches!(kind, VarKind::Let | VarKind::Const) => {
            if let BindPattern::Ident(name) = target {
                ops.push(Op::DeclareLexical { name: name.clone(), is_const: matches!(kind, VarKind::Const) });
            }
        }
        Stmt::ClassDecl { name, .. } => {
            ops.push(Op::DeclareLexical { name: name.clone(), is_const: true });
        }
        _ => {}
    }
}

fn collect_var_decl_names(s: &Stmt, names: &mut HashSet<String>) {
    match s {
        Stmt::VarDecl { kind, target, .. } if matches!(kind, VarKind::Var) => {
            if let BindPattern::Ident(name) = target {
                names.insert(name.clone());
            }
        }
        Stmt::Block { body, .. } => { for s2 in body { collect_var_decl_names(s2, names); } }
        Stmt::With { body, .. } => { for s2 in body { collect_var_decl_names(s2, names); } }
        Stmt::If { cons, alt, .. } => { for s2 in cons { collect_var_decl_names(s2, names); } for s2 in alt { collect_var_decl_names(s2, names); } }
        Stmt::While { body, .. } => { for s2 in body { collect_var_decl_names(s2, names); } }
        Stmt::DoWhile { body, .. } => { for s2 in body { collect_var_decl_names(s2, names); } }
        Stmt::For { init, body, .. } => { if let Some(i) = init { collect_var_decl_names(i, names); } for s2 in body { collect_var_decl_names(s2, names); } }
        Stmt::ForIn { body, .. } => { for s2 in body { collect_var_decl_names(s2, names); } }
        Stmt::ForOf { body, .. } => { for s2 in body { collect_var_decl_names(s2, names); } }
        Stmt::Switch { cases, .. } => { for c in cases { match c { crate::ast::SwitchCase::Case(_, b) | crate::ast::SwitchCase::Default(b) => { for s2 in b { collect_var_decl_names(s2, names); } } } } }
        Stmt::Try { body, handler, finally, .. } => { for s2 in body { collect_var_decl_names(s2, names); } for s2 in handler { collect_var_decl_names(s2, names); } for s2 in finally { collect_var_decl_names(s2, names); } }
        Stmt::Labeled { body, .. } => { collect_var_decl_names(body, names); }
        _ => {}
    }
}

/// collect all lexical names recursively
fn collect_all_lexical_names(s: &Stmt, out: &mut HashSet<String>) {
    for n in lexical_decl_names(s) { out.insert(n); }
    match s {
        Stmt::Block { body, .. } => { for s2 in body { collect_all_lexical_names(s2, out); } }
        Stmt::With { body, .. } => { for s2 in body { collect_all_lexical_names(s2, out); } }
        Stmt::If { cons, alt, .. } => { for s2 in cons { collect_all_lexical_names(s2, out); } for s2 in alt { collect_all_lexical_names(s2, out); } }
        Stmt::While { body, .. } => { for s2 in body { collect_all_lexical_names(s2, out); } }
        Stmt::DoWhile { body, .. } => { for s2 in body { collect_all_lexical_names(s2, out); } }
        Stmt::For { init, body, .. } => { if let Some(i) = init { collect_all_lexical_names(i, out); } for s2 in body { collect_all_lexical_names(s2, out); } }
        Stmt::ForIn { body, .. } => { for s2 in body { collect_all_lexical_names(s2, out); } }
        Stmt::ForOf { body, .. } => { for s2 in body { collect_all_lexical_names(s2, out); } }
        Stmt::Switch { cases, .. } => { for c in cases { let body = match c { crate::ast::SwitchCase::Case(_, b) | crate::ast::SwitchCase::Default(b) => b }; for s2 in body { collect_all_lexical_names(s2, out); } } }
        Stmt::Try { body, handler, finally, .. } => { for s2 in body { collect_all_lexical_names(s2, out); } for s2 in handler { collect_all_lexical_names(s2, out); } for s2 in finally { collect_all_lexical_names(s2, out); } }
        Stmt::Labeled { body, .. } => { collect_all_lexical_names(body, out); }
        _ => {}
    }
}
/// Extract lexical declaration identifier names directly introduced by a statement.
fn lexical_decl_names(s: &Stmt) -> Vec<String> {
    match s {
        Stmt::VarDecl { kind, target, .. } if matches!(kind, VarKind::Let | VarKind::Const) => {
            if let BindPattern::Ident(name) = target {
                vec![name.clone()]
            } else {
                Vec::new()
            }
        }
        Stmt::ClassDecl { name, .. } => vec![name.clone()],
        _ => Vec::new(),
    }
}

/// 未パッチのジャンプ位置。ループの入れ子ごとに持つ。
struct LoopCtx {
    breaks: Vec<usize>,
    continues: Vec<usize>,
    /// 現位置から外へ出る前に実行すべき finally 本文。
    finally_stack: Vec<Vec<Stmt>>,
    /// このループに付いたラベル (`LABEL: for (...)`)。無いループは None。
    label: Option<String>,
    /// 次のループが拾うラベル (Stmt::Labeled が設定し、直下のループが take する)。
    /// (入れ子のループが横取りしないように、使い切りにする)
    pending_label: Option<String>,
    /// finally 本文をコンパイル中か。この中の break/continue は
    /// 「finally が空値で途中終了した」扱いになり、完了値は undefined になる
    /// (仕様の UpdateEmpty(F, undefined))。
    in_finally: bool,
    blocks: usize,
    for_of_depth: usize,
    is_for_of: bool,
    parent: Option<Box<LoopCtx>>,
}

impl LoopCtx {
    fn none() -> Self {
        Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            pending_label: None,
            in_finally: false,
            blocks: 0,
            for_of_depth: 0,
            is_for_of: false,
            parent: None,
        }
    }

    fn nested() -> Box<Self> {
        Box::new(Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            pending_label: None,
            in_finally: false,
            blocks: 0,
            for_of_depth: 0,
            is_for_of: false,
            parent: Some(Box::new(Self::none())),
        })
    }
}

/// ラベルを頼りに親方向へ探し、見つかったループの ctx を返す。
fn find_label_mut<'a>(ctx: &'a mut LoopCtx, label: &str) -> Option<&'a mut LoopCtx> {
    let mut cur: &mut LoopCtx = ctx;
    loop {
        if cur.label.as_deref() == Some(label) {
            return Some(cur);
        }
        cur = cur.parent.as_mut()?.as_mut();
    }
}

/// 現在位置から label のループまでに抜けるとき実行すべき finally 本文を集める
/// (対象ループ自身の finally は含めない。ラベルが無ければ None)。
fn collect_finally_until(ctx: &LoopCtx, label: &str) -> Option<Vec<Vec<Stmt>>> {
    let mut out: Vec<Vec<Stmt>> = Vec::new();
    let mut cur = Some(ctx);
    while let Some(c) = cur {
        if c.label.as_deref() == Some(label) {
            return Some(out);
        }
        out.extend(c.finally_stack.iter().cloned());
        cur = c.parent.as_deref();
    }
    None
}

/// ラベル付き break/continue を出す。
/// 対象ループまでに開いている finally を展開してからジャンプし、
/// ジャンプ位置は対象ループの breaks/continues に登録する。
fn compile_labeled_jump(
    label: &str,
    to_breaks: bool,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    let fns = collect_finally_until(loop_ctx, label)
        .ok_or_else(|| format!("未定義のラベル: {label}"))?;
    // 閉じる for-of 反復子の数を数える.
    // break: 対象ループを含めて抜けるすべての for-of を閉じる.
    // continue: 対象ループを除き、内側の for-of のみ閉じる.
    let mut close_count = 0usize;
    {
        let mut cur: Option<&LoopCtx> = Some(loop_ctx);
        let mut found = false;
        while let Some(c) = cur {
            if c.label.as_deref() == Some(label) {
                if to_breaks && c.is_for_of {
                    close_count += 1;
                }
                found = true;
                break;
            }
            if c.is_for_of {
                close_count += 1;
            }
            cur = c.parent.as_deref();
        }
        if !found {
            return Err(format!("未定義のラベル: {label}"));
        }
    }
    // finally 本文は内側から順に実行する (finally 内の break は対象へ抜ける)。
    let mut sub = LoopCtx::none();
    sub.in_finally = true;
    emit_finally_bodies(&fns, ops, &mut sub)?;
    if !fns.is_empty() || loop_ctx.in_finally {
        // finally を経由した途中終了は値が空 → 完了値は undefined。
        ops.push(Op::ClearCompletion);
        ops.push(Op::RequireCompletion);
    }
    for _ in 0..close_count {
        ops.push(Op::ForOfClose);
    }
    if to_breaks {
        loop_ctx.breaks.append(&mut sub.breaks);
    } else {
        loop_ctx.continues.append(&mut sub.continues);
    }
    let target = find_label_mut(loop_ctx, label).ok_or_else(|| format!("未定義のラベル: {label}"))?;
    let idx = ops.len();
    ops.push(Op::Jump(0));
    if to_breaks {
        target.breaks.push(idx);
    } else {
        target.continues.push(idx);
    }
    Ok(())
}

/// ジャンプ命令の飛跳先を設定する。ジャンプ以外の位置が渡されたら panic する。
fn patch(ops: &mut [Op], targets: &[usize], target: usize) {
    for &t in targets {
        match &mut ops[t] {
            Op::Jump(t2)
            | Op::JumpIfFalse(t2)
            | Op::JumpIfTrue(t2)
            | Op::JumpIfFalseKeep(t2)
            | Op::JumpIfTrueKeep(t2)
            | Op::JumpIfNullish(t2)
            | Op::JumpIfUndefined(t2) => *t2 = target,
            Op::PushHandler { catch, .. } => *catch = target,
            other => panic!("ジャンプ命令のみパッチ対象: {other:?}"),
        }
    }
}

/// PushHandler の catch 先を設定する。
fn set_handler_catch(ops: &mut [Op], at: usize, target: usize) {
    match &mut ops[at] {
        Op::PushHandler { catch, .. } => *catch = target,
        other => panic!("PushHandler の位置が不正: {other:?}"),
    }
}

/// PushHandler の finally 開始位置を設定する (abrupt resume 用)。
fn set_handler_finally(ops: &mut [Op], at: usize, target: usize) {
    match &mut ops[at] {
        Op::PushHandler { finally_start, .. } => *finally_start = Some(target),
        other => panic!("PushHandler の位置が不正: {other:?}"),
    }
}

/// break/continue のとき、外へ出る前に実行する finally 本文を展開する。
/// finally 本文内に break/continue があった場合、再び同じ finally を
/// 展開すると無限再転になるので、展開中は finally_stack を空にする。
/// (JS では finally 内の break は元の break を上書きするので、素直に外へ抜ける)
fn emit_finally_bodies(
    fns: &[Vec<Stmt>],
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    // 外側 → 内側の順で積まれているので、内側から実行する。
    for f in fns.iter().rev() {
        let mut sub = LoopCtx::none();
        sub.finally_stack = Vec::new();
        // この中で出た break/continue は「finally が空値で終わった」扱いになる。
        sub.in_finally = true;
        for s in f {
            compile_stmt(s, ops, &mut sub)?;
        }
        // finally 内で出た break/continue は同じ抜け先なので呼出元へ戻す。
        loop_ctx.breaks.append(&mut sub.breaks);
        loop_ctx.continues.append(&mut sub.continues);
    }
    Ok(())
}

fn compile_stmt(s: &Stmt, ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<(), String> {
    match s {
        Stmt::Expression(e) => {
            compile_expr(e, ops, loop_ctx)?;
            // 式文の値は「完了値」として記録する (eval の戻り値・ブロック値)。
            ops.push(Op::SetCompletion);
        }
        Stmt::VarDecl { kind, target, init, .. } => {
            let initialize = matches!(kind, crate::ast::VarKind::Let | crate::ast::VarKind::Const);
            compile_pattern_binding(target, init.as_ref(), ops, loop_ctx, initialize)?;
            ops.push(Op::Pop);
        }
        Stmt::ClassDecl { name, class } => {
            // class 宣言は `let C = class C { ... }` 相当 (評価は宣言位置)。
            compile_pattern_binding(
                &crate::ast::BindPattern::Ident(name.clone()),
                Some(class),
                ops,
                loop_ctx,
                true,
            )?;
            ops.push(Op::Pop);
        }
        Stmt::Assign { target, op, value } => {
            // 代入文の値も完了値にする (JS: `eval("x = 3")` は 3)。
            // 値は一度スタックに残し、SetCompletion が消費する。
            compile_assign(target, value, ops, loop_ctx, op, true)?;
            ops.push(Op::SetCompletion);
        }
        Stmt::CollectRest { pattern, start } => {
            ops.push(Op::CollectRest(*start));
            compile_destructure(pattern, ops, loop_ctx, true)?;
            ops.push(Op::Pop);
        }
        Stmt::BindParam { pattern, source } => {
            compile_expr(source, ops, loop_ctx)?;
            compile_destructure(pattern, ops, loop_ctx, true)?;
            ops.push(Op::Pop);
        }
        Stmt::With { object, body } => {
            if ENCLOSING_STRICT.get() {
                return Err("SyntaxError: 'with' in strict mode code".into());
            }
            // `with` 本体が空なら完了値は undefined (直前の文の値を引き継がない)。
            // abrupt な break/continue は RequireCompletion を飛び越えるため、
            // 既存の完了値はそのまま保たれる。
            ops.push(Op::ClearCompletion);
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::WithEnter);
            for s2 in body {
                compile_stmt(s2, ops, loop_ctx)?;
            }
            ops.push(Op::WithLeave);
            ops.push(Op::RequireCompletion);
        }
        Stmt::Block { body, scoped } => {
            // 同一スコープ内での let/const/class の重複宣言を検出 (SyntaxError 相当)。
            {
                let mut seen: HashSet<String> = HashSet::new();
                for s2 in body {
                    for n in lexical_decl_names(s2) {
                        if !seen.insert(n.clone()) {
                            return Err(format!("SyntaxError: Identifier '{}' has already been declared", n));
                        }
                    }
                }
            }
            if *scoped {
                ops.push(Op::EnterBlock);
                // Block-level FunctionDeclaration hoisting
                for s2 in body {
                    if let Stmt::Function { name, params, body: fbody, is_generator, is_async, is_arrow, is_strict } = s2 {
                        let code = compile_function_body(fbody, *is_strict)?;
                        ops.push(Op::MakeFunction {
                            name: name.clone(),
                            params: params.clone(),
                            code: std::rc::Rc::new(code),
                            is_generator: *is_generator,
                            is_async: *is_async,
                            is_arrow: *is_arrow,
                            is_strict: *is_strict || ENCLOSING_STRICT.get(),
                        });
                        if ENCLOSING_STRICT.get() {
                            // strict mode: block-scoped only
                            ops.push(Op::DeclareLexical { name: name.clone(), is_const: false });
                            ops.push(Op::InitializeBinding(name.clone()));
                        } else {
                            // sloppy (Annex B): hoisted binding in enclosing env + block binding
                            ops.push(Op::DeclareVar { name: name.clone() });
                            ops.push(Op::StoreVar(name.clone()));
                            ops.push(Op::LoadVar(name.clone()));
                            ops.push(Op::DeclareLexical { name: name.clone(), is_const: false });
                            ops.push(Op::InitializeBinding(name.clone()));
                        }
                    }
                }
            }
            for s2 in body {
                collect_lexical_decls(s2, ops);
            }
            let saved_blocks = loop_ctx.blocks;
            if *scoped {
                loop_ctx.blocks += 1;
            }
            for s2 in body {
                if *scoped && matches!(s2, Stmt::Function { .. }) { continue; }
                compile_stmt(s2, ops, loop_ctx)?;
            }
            loop_ctx.blocks = saved_blocks;
            if *scoped {
                ops.push(Op::ExitBlock);
            }
        }
        Stmt::If { test, cons, alt } => {
            // if 文の完了値は選ばれた枝の値。枝が空なら undefined
            // (仕様の UpdateEmpty(stmtCompletion, undefined))。
            ops.push(Op::ClearCompletion);
            compile_expr(test, ops, loop_ctx)?;
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            for s2 in cons {
                compile_stmt(s2, ops, loop_ctx)?;
            }
            let j = if alt.is_empty() {
                None
            } else {
                let j = ops.len();
                ops.push(Op::Jump(0));
                Some(j)
            };
            let alt_at = ops.len();
            patch(ops, &[jf], alt_at);
            for s2 in alt {
                compile_stmt(s2, ops, loop_ctx)?;
            }
            let end = ops.len();
            if let Some(j) = j {
                patch(ops, &[j], end);
            }
            ops.push(Op::RequireCompletion);
        }
        Stmt::While { test, body } => {
            // ループの完了値は最後の本体値 (無ければ undefined)。
            ops.push(Op::ClearCompletion);
            let top = ops.len();
            compile_expr(test, ops, loop_ctx)?;
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            inner.for_of_depth = outer.for_of_depth;
            inner.is_for_of = false;
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            patch(ops, &cont, top);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &[jf], end);
            patch(ops, &brk, end);
            ops.push(Op::RequireCompletion);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::DoWhile { body, test } => {
            // do body while (test) は本文を先に実行してからテストへ。
            ops.push(Op::ClearCompletion);
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            inner.for_of_depth = outer.for_of_depth;
            inner.is_for_of = false;
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            let top = ops.len();
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            // continue は while と同じくテストの位置へ戻る (JS の do-while)。
            let cont_at = ops.len();
            compile_expr(test, ops, loop_ctx)?;
            patch(ops, &cont, cont_at);
            ops.push(Op::JumpIfTrue(top));
            let end = ops.len();
            patch(ops, &brk, end);
            ops.push(Op::RequireCompletion);
            *loop_ctx = *inner.parent.unwrap();
        }
                Stmt::For {
            init,
            test,
            update,
            body,
        } => {
            ops.push(Op::ClearCompletion);
            // Save loop outer env
            ops.push(Op::PushLoopEnv);
            // Determine if lexical (let/const) loop
            let is_lexical = match init {
                Some(i) => matches!(i.as_ref(), Stmt::VarDecl { kind, .. } if matches!(kind, crate::ast::VarKind::Let | crate::ast::VarKind::Const)),
                None => false,
            };
            let per_iter_names: Vec<(String, crate::vm::BindingKind, bool)> = if is_lexical {
                match init {
                    Some(i) => match i.as_ref() {
                        Stmt::VarDecl { kind, target, .. } if matches!(kind, crate::ast::VarKind::Let | crate::ast::VarKind::Const) => {
                            if let crate::ast::BindPattern::Ident(n) = target {
                                vec![(n.clone(), if matches!(kind, crate::ast::VarKind::Const) { crate::vm::BindingKind::Const } else { crate::vm::BindingKind::Let }, matches!(kind, crate::ast::VarKind::Const))]
                            } else { vec![] }
                        }
                        _ => vec![],
                    },
                    None => vec![],
                }
            } else {
                vec![]
            };
            let has_per_iter = !per_iter_names.is_empty() && contains_closure_or_eval_stmts(body);
            // init runs in current env (outer)
            if let Some(i) = init {
                compile_stmt(i, ops, loop_ctx)?;
            }
            // `for` の完了値は本体のみから取る。init の式文が値を残すと
            // 空本体のループ (`for(false;false;false);`) で誤ってその値が
            // eval の戻り値になるため、ここで明示的にクリアする。
            ops.push(Op::ClearCompletion);
            // First per-iteration env for lexical loops
            if has_per_iter {
                ops.push(Op::CreateIterationEnv { names: per_iter_names.clone() });
            }
            let top = ops.len();
            let mut exits = Vec::new();
            if let Some(t) = test {
                compile_expr(t, ops, loop_ctx)?;
                exits.push(ops.len());
                ops.push(Op::JumpIfFalse(0));
            }
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            inner.for_of_depth = outer.for_of_depth;
            inner.is_for_of = false;
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            // Per-iteration env for next iteration (before update)
            if has_per_iter {
                ops.push(Op::CreateIterationEnv { names: per_iter_names.clone() });
            }
            let cont_target = ops.len();
            if let Some(u) = update {
                compile_expr(u, ops, loop_ctx)?;
                ops.push(Op::Pop);
            }
            patch(ops, &cont, cont_target);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &exits, end);
            patch(ops, &brk, end);
            // Restore to loop outer env
            ops.push(Op::PopLoopEnv);
            ops.push(Op::RequireCompletion);
            *loop_ctx = *inner.parent.unwrap();
        }
Stmt::ForIn {
            decl,
            target,
            object,
            body,
            ..
        } => {
            // for-in: オブジェクトの列挙可能キーを順に walked する。
            ops.push(Op::ClearCompletion);
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::ForInInit);
            let top = ops.len();
            ops.push(Op::ForInNext);
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            // 分割代入 (`for (const [k,v] in o)`) にも対応。
            let is_lexical = matches!(decl, crate::ast::VarKind::Let | crate::ast::VarKind::Const);
            let is_const = matches!(decl, crate::ast::VarKind::Const);
            if is_lexical {
                ops.push(Op::EnterBlock);
                if let crate::ast::BindPattern::Ident(n) = target {
                    ops.push(Op::DeclareLexical { name: n.clone(), is_const });
                }
            }
            compile_destructure(target, ops, loop_ctx, is_lexical)?;
            ops.push(Op::Pop);
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            inner.for_of_depth = outer.for_of_depth;
            inner.is_for_of = false;
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            // 各反復で作った lexical 環境は、継続/通常終了のどちらでも
            // 次の反復の前に戻す (これを欠くとループ後の名前解決が壊れる)。
            let cont_cleanup = ops.len();
            if is_lexical {
                ops.push(Op::ExitBlock);
            }
            patch(ops, &cont, cont_cleanup);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &[jf], end);
            patch(ops, &brk, end);
            ops.push(Op::Pop); // 終端時のキー (Undefined) を捨てる
            if is_lexical {
                ops.push(Op::ExitBlock);
            }
            ops.push(Op::ForInEnd);
            ops.push(Op::RequireCompletion);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::ForOf {
            decl,
            target,
            iterable,
            body,
            is_async,
        } => {
            // for-of: 配列/文字列/オブジェクトの値を順に walked する。
            ops.push(Op::ClearCompletion);
            compile_expr(iterable, ops, loop_ctx)?;
            ops.push(if *is_async {
                Op::AsyncForOfInit
            } else {
                Op::ForOfInit
            });
            let top = ops.len();
            if *is_async {
                // for await...of: Symbol.asyncIterator から得た iterator の
                // next() 結果 (Promise の場合もある) を丸ごと await し、
                // 解決後に {value, done} へ分解してから本体へ渡す。
                // Await はスタックの値を消費して中断するので、再開後に
                // LoadSent で解決値を積み直す。
                ops.push(Op::AsyncForOfNext);
                ops.push(Op::Await);
                ops.push(Op::LoadSent);
                ops.push(Op::AsyncForOfResult);
                // for await は iterator の結果だけでなく要素値も await する
                // (同期イテラブルの Promise 値も包みを外す)。継続フラグは
                // フレームの scratch に退避してから値を await し、再開後に戻す。
                let flag_slot = 1_000_000 + loop_ctx.for_of_depth;
                ops.push(Op::Stash(flag_slot));
                ops.push(Op::Await);
                ops.push(Op::LoadSent);
                ops.push(Op::Unstash(flag_slot));
            } else {
                ops.push(Op::ForOfNext);
            }
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            // 分割代入 (`for (const [k,v] of arr)`) にも対応。
            let is_lexical = matches!(decl, crate::ast::VarKind::Let | crate::ast::VarKind::Const);
            let is_const = matches!(decl, crate::ast::VarKind::Const);
            if is_lexical {
                ops.push(Op::EnterBlock);
                if let crate::ast::BindPattern::Ident(n) = target {
                    ops.push(Op::DeclareLexical { name: n.clone(), is_const });
                }
            }
            compile_destructure(target, ops, loop_ctx, is_lexical)?;
            ops.push(Op::Pop);
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            inner.for_of_depth = outer.for_of_depth + 1;
            inner.is_for_of = true;
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            // for-in と同じく、lexical 束縛の環境を各反復で片付ける。
            let cont_cleanup = ops.len();
            if is_lexical {
                ops.push(Op::ExitBlock);
            }
            patch(ops, &cont, cont_cleanup);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &[jf], end);
            patch(ops, &brk, end);
            ops.push(Op::Pop);
            if is_lexical {
                ops.push(Op::ExitBlock);
            }
            ops.push(if *is_async {
                Op::AsyncForOfEnd
            } else {
                Op::ForOfEnd
            });
            ops.push(Op::RequireCompletion);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::Switch { discriminant, cases } => {
            {
                let mut seen: HashSet<String> = HashSet::new();
                for c in cases {
                    let body = match c { crate::ast::SwitchCase::Case(_, b) | crate::ast::SwitchCase::Default(b) => b };
                    for s in body {
                        for n in lexical_decl_names(s) {
                            if !seen.insert(n.clone()) { return Err(format!("SyntaxError: Identifier '{}' has already been declared", n)); }
                        }
                    }
                }
            }
            // 1) 判定式を積み、各 case 値と === 比較する。一致したら判定式を捨てて
            //    本文へ飛ぶ (本文の入口で Pop しないので fallthrough しても
            //    スタックの深さが変わらない)。
            // switch 文の完了値は一致した節の値。空の節なら undefined
            // (直前の文の値を引き継がない)。
            {
                let mut seen: HashSet<String> = HashSet::new();
                for c in cases {
                    let body = match c {
                        crate::ast::SwitchCase::Case(_, b) | crate::ast::SwitchCase::Default(b) => b,
                    };
                    for s in body {
                        for n in lexical_decl_names(s) {
                            if !seen.insert(n.clone()) {
                                return Err(format!("SyntaxError: Identifier '{}' has already been declared", n));
                            }
                        }
                    }
                }
            }
            ops.push(Op::ClearCompletion);
            compile_expr(discriminant, ops, loop_ctx)?;            // (本文への Jump 位置, case インデックス)
            let mut body_jumps: Vec<(usize, usize)> = Vec::new();
            for (i, c) in cases.iter().enumerate() {
                if let SwitchCase::Case(test, _) = c {
                    ops.push(Op::Peek);
                    compile_expr(test, ops, loop_ctx)?;
                    ops.push(Op::StrictEq);
                    let jne = ops.len();
                    ops.push(Op::JumpIfFalse(0));
                    // 一致: 判定式を捨てて本文へ。
                    ops.push(Op::Pop);
                    let j = ops.len();
                    ops.push(Op::Jump(0));
                    let next_test = ops.len();
                    patch(ops, &[jne], next_test);
                    body_jumps.push((j, i));
                }
            }
            // どの case にも一致しなかった: 判定式を捨てて default 本文へ
            // (無ければ switch を抜ける)。
            ops.push(Op::Pop);
            let no_match = ops.len();
            ops.push(Op::Jump(0));
            // 2) 節の本文をソース順に並べる (fallthrough は次の節の本文へ続く)。
            let mut default_at = None;
            let mut starts = vec![0usize; cases.len()];
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for (i, c) in cases.iter().enumerate() {
                if matches!(c, SwitchCase::Default(_)) {
                    default_at = Some(i);
                }
                starts[i] = ops.len();
                compile_case_body(c, ops, &mut inner)?;
            }
            ops.push(Op::ExitBlock);
            let end = ops.len();
            for (j, i) in &body_jumps {
                patch(ops, &[*j], starts[*i]);
            }
            patch(ops, &[no_match], default_at.map(|d| starts[d]).unwrap_or(end));
            patch(ops, &inner.breaks, end);
            ops.push(Op::RequireCompletion);
            // switch は反復ではないので、本体の continue は外側のループへ委ねる
            // (ここで捨てると飛び先が 0 のままで無限ループになる)。
            let cont = std::mem::take(&mut inner.continues);
            *loop_ctx = *inner.parent.unwrap();
            loop_ctx.continues.extend(cont);
        }
        Stmt::Enum { name, props } => {
            for p in props {
                match p {
                    crate::ast::ObjectProp::KeyValue(k, v) => {
                        ops.push(Op::PushKey(k.clone()));
                        compile_expr(v, ops, loop_ctx)?;
                    }
                    crate::ast::ObjectProp::Computed(k, v) => {
                        compile_expr(k, ops, loop_ctx)?;
                        ops.push(Op::ToPropertyKey);
                        compile_expr(v, ops, loop_ctx)?;
                    }
                    crate::ast::ObjectProp::Spread(_) => {
                        return Err("enum の spread は未対応".into());
                    }
                    crate::ast::ObjectProp::Accessor { .. } => {
                        return Err("enum の accessor は未対応".into());
                    }
                }
            }
            ops.push(Op::NewObject(props.len()));
            ops.push(Op::StoreVar(name.clone()));
        }
        Stmt::Function {
            name,
            params,
            body,
            is_generator,
            is_async,
            is_arrow,
            is_strict,
        } => {
            let code = compile_function_body(body, *is_strict)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: *is_generator,
                is_async: *is_async,
                is_arrow: *is_arrow,
                is_strict: *is_strict || ENCLOSING_STRICT.get(),
            });
            // トップレベル/ブロックの function 宣言は呼び出し側で hoist 済み。
            // ここは export ラッパ (scoped:false) 等で hoist を通らない場合の保険。
            ops.push(Op::DeclareVar { name: name.clone() });
            ops.push(Op::StoreVar(name.clone()));
        }
        Stmt::Throw(e) => {
            compile_expr(e, ops, loop_ctx)?;
            for _ in 0..loop_ctx.for_of_depth {
                ops.push(Op::ForOfClose);
            }
            ops.push(Op::Throw);
        }
        Stmt::Try {
            body,
            param,
            handler,
            finally,
        } => {
            let has_finally = !finally.is_empty();
            let has_handler = !handler.is_empty() || param.is_some();
            let mut catch_exits: Vec<usize> = Vec::new();

            // try 文の完了値も UpdateEmpty(..., undefined) の対象。
            ops.push(Op::ClearCompletion);

            // try-finally 内の break/continue は finally を経由させる。
            let saved_finally = std::mem::take(&mut loop_ctx.finally_stack);
            if has_finally {
                loop_ctx.finally_stack.push((*finally).clone());
            }

            if has_handler {
                // 正常系: PushHandler → body → PopHandler → Jump(end)
                // 例外系: unwind が catch 部へジャンプし、例外値を積む
                let catch_ip = ops.len();
                ops.push(Op::PushHandler {
                    catch: 0,
                    finally_start: None,
                });
                for s2 in body {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                ops.push(Op::PopHandler);
                let j = ops.len();
                ops.push(Op::Jump(0));
                let catch_at = ops.len();
                set_handler_catch(ops, catch_ip, catch_at);
                // --- catch 部 ---
                ops.push(Op::PopHandler);
                if let Some(p) = param {
                    let mut seen: HashSet<String> = HashSet::new();
                    for s in handler {
                        for n in lexical_decl_names(s) {
                            if n == *p { return Err(format!("SyntaxError: Identifier '{}' has already been declared", n)); }
                            if !seen.insert(n.clone()) { return Err(format!("SyntaxError: Identifier '{}' has already been declared", n)); }
                        }
                    }
                }
                ops.push(Op::EnterBlock);
                if let Some(name) = param {
                    ops.push(Op::DeclareLexical { name: name.clone(), is_const: false });
                }
                for s2 in handler {
                    collect_lexical_decls(s2, ops);
                }
                let saved_blocks = loop_ctx.blocks;
                loop_ctx.blocks += 1;
                match param {
                    Some(name) => ops.push(Op::InitializeBinding(name.clone())),
                    None => ops.push(Op::Pop),
                }
                for s2 in handler {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                loop_ctx.blocks = saved_blocks;
                ops.push(Op::ExitBlock);
                if has_finally {
                    // catch 経由: finally を実行して終わる (正常系 finally へは流れ込ませない)。
                    ops.push(Op::PopCaught);
                    // finally 本体の完了値は捨て、catch 部の値を残す。
                    ops.push(Op::SaveCompletion);
                    compile_finally_body(finally, ops, loop_ctx)?;
                    ops.push(Op::RestoreCompletion);
                    catch_exits.push(ops.len());
                    ops.push(Op::Jump(0));
                } else {
                    ops.push(Op::PopCaught);
                }
                // --- 正常系 finally ---
                let normal_finally_at = ops.len();
                patch(ops, &[j], normal_finally_at);
                if has_finally {
                    // abrupt resume (.return()) はここから finally を実行する。
                    set_handler_finally(ops, catch_ip, normal_finally_at);
                    ops.push(Op::SaveCompletion);
                    compile_finally_body(finally, ops, loop_ctx)?;
                    ops.push(Op::RestoreCompletion);
                    // 通常実行時は no-op。abrupt resume 中は cascade/完了へ。
                    ops.push(Op::CheckAbruptEnd);
                }
            } else if has_finally {
                // catch が無い try-finally: 例外を一時捕捉して finally を実行し、
                // その後で再 throw する。これにより入れ子の外側 try へ正しく伝播する。
                let catch_ip = ops.len();
                ops.push(Op::PushHandler {
                    catch: 0,
                    finally_start: None,
                });
                for s2 in body {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                ops.push(Op::PopHandler);
                let j = ops.len();
                ops.push(Op::Jump(0));
                let catch_at = ops.len();
                set_handler_catch(ops, catch_ip, catch_at);
                // abrupt resume も同じ finally 領域から開始する。
                set_handler_finally(ops, catch_ip, catch_at);
                // --- finally 部 (例外を捕捉した状態で来る) ---
                // 注意: ここでは PopHandler しない (unwind が既に pop 済み。
                // 二重 pop すると外側のハンドラまで消費してしまう)。
                // この経路は直後に再 throw するので完了値は捨ててよい。
                compile_finally_body(finally, ops, loop_ctx)?;
                // 再 throw: caught_stack の末尾を投げ直す。
                ops.push(Op::RethrowCaught);
                let end = ops.len();
                patch(ops, &[j], end);
                // --- 正常系 finally ---
                ops.push(Op::SaveCompletion);
                compile_finally_body(finally, ops, loop_ctx)?;
                ops.push(Op::RestoreCompletion);
            } else {
                // try も catch も finally も無い (実質 no-op)。
                for s2 in body {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
            }

            loop_ctx.finally_stack = saved_finally;

            let real_end = ops.len();
            for k in catch_exits.drain(..) {
                patch(ops, &[k], real_end);
            }
            ops.push(Op::RequireCompletion);
        }
        Stmt::Return(arg) => {
            match arg {
                Some(e) => compile_expr(e, ops, loop_ctx)?,
                None => ops.push(Op::ConstUndefined),
            }
            // 明示 return (abrupt resume 中の finally 内 return は pending を上書きする)。
            for _ in 0..loop_ctx.blocks {
                ops.push(Op::ExitBlock);
            }
            for _ in 0..loop_ctx.for_of_depth {
                ops.push(Op::ForOfClose);
            }
            ops.push(Op::Return(true));
        }
        Stmt::Break(Some(label)) => {
            compile_labeled_jump(label, true, ops, loop_ctx)?;
        }
        Stmt::Continue(Some(label)) => {
            compile_labeled_jump(label, false, ops, loop_ctx)?;
        }
        Stmt::Break(None) => {
            let fns = std::mem::take(&mut loop_ctx.finally_stack);
            let through_finally = !fns.is_empty() || loop_ctx.in_finally;
            emit_finally_bodies(&fns, ops, loop_ctx)?;
            if through_finally {
                // finally を経由した途中終了は値が空 → 完了値は undefined
                // (仕様の UpdateEmpty(F, undefined))。
                ops.push(Op::ClearCompletion);
                ops.push(Op::RequireCompletion);
            }
            for _ in 0..loop_ctx.blocks {
                ops.push(Op::ExitBlock);
            }
            if loop_ctx.is_for_of {
                ops.push(Op::ForOfClose);
            }
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.breaks.push(idx);
        }
        Stmt::Continue(None) => {
            let fns = std::mem::take(&mut loop_ctx.finally_stack);
            let through_finally = !fns.is_empty() || loop_ctx.in_finally;
            emit_finally_bodies(&fns, ops, loop_ctx)?;
            if through_finally {
                ops.push(Op::ClearCompletion);
                ops.push(Op::RequireCompletion);
            }
            for _ in 0..loop_ctx.blocks {
                ops.push(Op::ExitBlock);
            }
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.continues.push(idx);
        }
        Stmt::Labeled { label, body } => {
            // ラベルは直下のループが拾う。ループ以外の文なら中身をそのまま評価。
            let saved = loop_ctx.pending_label.replace(label.clone());
            compile_stmt(body, ops, loop_ctx)?;
            loop_ctx.pending_label = saved;
        }
        // ---- ES modules: 解決・束縛・公開は VM のモジュールレジストリが担う ----
        Stmt::Import { source, bindings } => {
            ops.push(Op::Import {
                source: source.clone(),
                bindings: bindings.clone(),
            });
        }
        Stmt::ExportNamed { names, source } => {
            ops.push(Op::ExportNamed {
                names: names.clone(),
                source: source.clone(),
            });
        }
        Stmt::ExportDefault { value } => {
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::ExportDefault);
        }
        Stmt::ExportAll { source, namespace } => {
            ops.push(Op::ExportAll {
                source: source.clone(),
                namespace: namespace.clone(),
            });
        }
    }
    Ok(())
}

/// `case`/`default` の本文を並べる。fallthrough は次の本文位置へ飛ぶ。
fn compile_case_body(
    c: &SwitchCase,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    let body = match c {
        SwitchCase::Case(_, b) | SwitchCase::Default(b) => b,
    };
    for s in body {
        compile_stmt(s, ops, loop_ctx)?;
    }
    Ok(())
}

/// i 番目の `case` (default を除く) の cases 内インデックス。

/// 関数本体を独立した命令列にコンパイルする (末尾に Return を置く)。
fn compile_function_body(body: &[Stmt], is_strict: bool) -> Result<Vec<Op>, String> {
    let prev = ENCLOSING_STRICT.get();
    // strict は継承する: strict プログラム / strict eval / strict 外側関数
    // の中で宣言された関数は、自前の directive が無くても strict。
    let effective_strict = is_strict || prev;
    validate_strict_stmts(body, effective_strict)?;
    ENCLOSING_STRICT.set(effective_strict);
    let result = compile_function_body_inner(body);
    ENCLOSING_STRICT.set(prev);
    result
}

fn compile_function_body_inner(body: &[Stmt]) -> Result<Vec<Op>, String> {
    let mut fops = Vec::new();
    // FunctionDeclaration hoisting
    for s in body {
        if let Stmt::Function { name, params, body, is_generator, is_async, is_arrow, is_strict } = s {
            let code = compile_function_body(body, *is_strict)?;
            fops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: *is_generator,
                is_async: *is_async,
                is_arrow: *is_arrow,
                is_strict: *is_strict || ENCLOSING_STRICT.get(),
            });
            fops.push(Op::DeclareVar { name: name.clone() });
            fops.push(Op::StoreVar(name.clone()));
        }
    }
    let mut var_names: HashSet<String> = HashSet::new();
    for s in body { collect_var_decl_names(s, &mut var_names); }
    for name in &var_names { fops.push(Op::DeclareVar { name: name.clone() }); }
    {
        let mut seen: HashSet<String> = HashSet::new();
        for s in body {
            for n in lexical_decl_names(s) {
                if !seen.insert(n.clone()) { return Err(format!("SyntaxError: Identifier '{}' has already been declared", n)); }
            }
        }
    }
    {
        let mut all_lex: HashSet<String> = HashSet::new();
        for s in body { collect_all_lexical_names(s, &mut all_lex); }
        for n in &all_lex {
            if var_names.contains(n) { return Err(format!("SyntaxError: Identifier '{}' has already been declared", n)); }
        }
    }
    for s in body {
        collect_lexical_decls(s, &mut fops);
    }
    for s in body {
        if matches!(s, Stmt::Function { .. }) { continue; }
        compile_stmt(s, &mut fops, &mut LoopCtx::none())?;
    }
    // 本体を抜けた関数は undefined を返す。スタックはフレーム間で共有されるので、
    // 値を積まずに Return すると呼出元の値を1つ余計に消費してしまう。
    fops.push(Op::ConstUndefined);
    // fall-through 終了 (明示 return ではない。abrupt resume 中は pending を維持する)。
    fops.push(Op::Return(false));
    Ok(fops)
}

/// 代入をコンパイルする。`op` が Some の場合は複合代入 (`x += v` 等)。
/// 二重評価を避けるため、Var は LoadVar/StoreVar、Member/Index は
/// `Compound(op)` (obj と key を VM 側で保持して読み→書く) を使う。
/// 分割代入 (`let [a,b] = x` / `let {x} = o`) のコンパイル。
/// 分割代入の右辺を評価し、パターンへ分配する。
/// 終了時のスタック: [右辺値] (呼出側が Pop または保持する)。
/// 無名関数式に名前を推論する。
/// `var fn = function () {}` / `fn = function () {}` では
/// ES 仕様どおり `fn.name === "fn"` になる。
fn infer_function_name(value: &Expr, name: &str) -> Expr {
    match value {
        Expr::Function { name: fname, .. } if fname == "<anonymous>" => {
            let mut v = value.clone();
            if let Expr::Function { name: slot, .. } = &mut v {
                slot.clone_from(&name.to_string());
            }
            v
        }
        // アロー関数は無名だったので、Function に変換して名前を付ける。
        Expr::Arrow { params, body, is_async } => Expr::Function {
            name: name.to_string(),
            params: params.clone(),
            body: body.clone(),
            is_generator: false,
            is_async: *is_async,
            is_arrow: true,
            is_strict: false,
        },
        Expr::Class {
            name: cname,
            heritage,
            constructor_params,
            constructor_body,
            constructor_explicit,
            methods,
            instance_fields,
            static_elements,
        } if cname == "<anonymous>" => {
            let has_static_name = methods.iter().any(|m| m.static_ && m.key == "name");
            if has_static_name {
                value.clone()
            } else {
                Expr::Class {
                    name: name.to_string(),
                    heritage: heritage.clone(),
                    constructor_params: constructor_params.clone(),
                    constructor_body: constructor_body.clone(),
                    constructor_explicit: *constructor_explicit,
                    methods: methods.clone(),
                    instance_fields: instance_fields.clone(),
                    static_elements: static_elements.clone(),
                }
            }
        }
        _ => value.clone(),
    }
}

/// finally 本文を `in_finally` 付きでコンパイルする。
/// `in_finally` は入れ子の try で壊れないよう退避・復元する
/// (この中の break/continue は「finally が空値で終わった」扱いになる)。
fn compile_finally_body(
    body: &[Stmt],
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    let saved = loop_ctx.in_finally;
    loop_ctx.in_finally = true;
    for s in body {
        compile_stmt(s, ops, loop_ctx)?;
    }
    loop_ctx.in_finally = saved;
    Ok(())
}

fn compile_pattern_binding(
    pattern: &crate::ast::BindPattern,
    init: Option<&Expr>,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    initialize: bool,
) -> Result<(), String> {
    // `[fn = function () {}]` のような識別子への無名関数は名前を推論する。
    let hinted = match (pattern, init) {
        (crate::ast::BindPattern::Ident(n), Some(e)) => Some(infer_function_name(e, n)),
        _ => None,
    };
    match hinted.as_ref().or(init) {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    compile_destructure(pattern, ops, loop_ctx, initialize)?;
    Ok(())
}

/// スタック上の値に対してパターンを分配する。
/// 前提: スタック先頭が分配対象の値。終了時も同じ値が先頭に残る。
/// (各要素の分配後に Pop するため、全体の深さは変わらない)
fn compile_destructure(
    pattern: &crate::ast::BindPattern,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    initialize: bool,
) -> Result<(), String> {
    use crate::ast::BindPattern;
    match pattern {
        BindPattern::Ident(name) => {
            ops.push(Op::Peek);
            if initialize {
                ops.push(Op::InitializeBinding(name.clone()));
            } else {
                ops.push(Op::StoreVar(name.clone()));
            }
        }
        BindPattern::Default(inner, default) => {
            // 識別子への無名関数/アローの既定値には名前を推論する
            // (`[fn = function () {}]` / `a = () => {}`)。
            let hinted = match inner.as_ref() {
                crate::ast::BindPattern::Ident(n) => infer_function_name(default, n),
                _ => (**default).clone(),
            };
            // [v] -> Peek [v, v] -> nullish なら既定値へ分岐
            ops.push(Op::Peek);
            let ldef = ops.len();
            ops.push(Op::JumpIfUndefined(0));
            // 定義済み: テスト用コピーを捨てる -> [v]
            ops.push(Op::Pop);
            let lend = ops.len();
            ops.push(Op::Jump(0));
            // nullish: 元の undefined を捨てて既定値を積む -> [d]
            let at_def = ops.len();
            patch(ops, &[ldef], at_def);
            ops.push(Op::Pop);
            compile_expr(&hinted, ops, loop_ctx)?;
            let at_end = ops.len();
            patch(ops, &[lend], at_end);
            compile_destructure(inner, ops, loop_ctx, initialize)?;
        }
        BindPattern::Array(items) => {
            // 空の配列パターン `[ ]` は要素を進めないが、GetIterator と
            // IteratorClose は実行する (ES2022: ArrayAssignmentPattern : [ ] は
            // IteratorClose(iterator, NormalCompletion(empty)) を返す)。
            if items.is_empty() {
                ops.push(Op::DestrArrayInit);
                ops.push(Op::DestrArrayEnd);
                return Ok(());
            }
            // 遅延反復子を初期化する (値はスタックに残す)。
            ops.push(Op::DestrArrayInit);
            for item in items.iter() {
                let Some(p) = item else {
                    // elision: 要素を1つ消費して捨てる。
                    ops.push(Op::DestrNext);
                    ops.push(Op::Pop);
                    continue;
                };
                match p {
                    // rest: 残りを配列として集めてから束縛する。
                    BindPattern::ArrayRest(_) => {
                        ops.push(Op::DestrRest);
                        compile_destructure(p, ops, loop_ctx, initialize)?;
                        ops.push(Op::Pop);
                    }
                    // rest に Assign ターゲットが来る場合: 収集前に参照評価を行う。
                    BindPattern::ArrayRestPat(boxed) if matches!(boxed.as_ref(), BindPattern::Assign(_)) => {
                        if let BindPattern::Assign(target) = boxed.as_ref() {
                            use crate::ast::AssignTarget;
                            match target.as_ref() {
                                AssignTarget::Member { object, property } => {
                                    let slot_obj = next_scratch();
                                    let slot_key = next_scratch();
                                    let slot_val = next_scratch();
                                    compile_expr(object, ops, loop_ctx)?;
                                    ops.push(Op::PushKey(property.clone()));
                                    ops.push(Op::Stash(slot_key));
                                    ops.push(Op::Stash(slot_obj));
                                    ops.push(Op::DestrRest);
                                    ops.push(Op::Stash(slot_val));
                                    ops.push(Op::Unstash(slot_obj));
                                    ops.push(Op::Unstash(slot_key));
                                    ops.push(Op::Unstash(slot_val));
                                    ops.push(Op::SetIndex);
                                    ops.push(Op::Pop);
                                }
                                AssignTarget::Index { object, index } => {
                                    let slot_obj = next_scratch();
                                    let slot_key = next_scratch();
                                    let slot_val = next_scratch();
                                    compile_expr(object, ops, loop_ctx)?;
                                    compile_expr(index, ops, loop_ctx)?;
                                    ops.push(Op::Stash(slot_key));
                                    ops.push(Op::Stash(slot_obj));
                                    ops.push(Op::DestrRest);
                                    ops.push(Op::Stash(slot_val));
                                    ops.push(Op::Unstash(slot_obj));
                                    ops.push(Op::Unstash(slot_key));
                                    ops.push(Op::Unstash(slot_val));
                                    ops.push(Op::SetIndex);
                                    ops.push(Op::Pop);
                                }
                                AssignTarget::Var(name) => {
                                    ops.push(Op::DestrRest);
                                    ops.push(Op::Peek);
                                    ops.push(Op::StoreVar(name.clone()));
                                    ops.push(Op::Pop);
                                }
                                AssignTarget::PrivateMember { .. } => {
                                    return Err("分割代入の rest に private field は使えない".into());
                                }
                                AssignTarget::Destructure(_) => {
                                    return Err("分割代入の入れ子への代入先は未対応".into());
                                }
                            }
                        }
                    }
                    BindPattern::ArrayRestPat(_) => {
                        ops.push(Op::DestrRest);
                        compile_destructure(p, ops, loop_ctx, initialize)?;
                        ops.push(Op::Pop);
                    }
                    _ => {
                        ops.push(Op::DestrNext);
                        compile_destructure(p, ops, loop_ctx, initialize)?;
                        ops.push(Op::Pop);
                    }
                }
            }
            ops.push(Op::DestrArrayEnd);
        }
        BindPattern::ArrayRest(name) => {
            // 単独の rest (SliceFrom で切り出し済みの値を束縛)。
            ops.push(Op::Peek);
            if initialize {
                ops.push(Op::InitializeBinding(name.clone()));
            } else {
                ops.push(Op::StoreVar(name.clone()));
            }
        }
        BindPattern::ArrayRestPat(inner) => {
            // rest にパターン: 先頭には SliceFrom で切った配列が来ている。
            // (識別子のときと同じく、このパターンを分配して値を残す)
            compile_destructure(inner, ops, loop_ctx, initialize)?;
        }
        BindPattern::Assign(target) => {
            // `[o.p] = v` / `{k: a[i]} = v`: 束縛ではなく代入。
            // 先頭の値をスクラッチへ退避し、代入先の式を評価してから書き戻す
            // (JS の評価順: 値 → 参照の object/index → 代入)。
            let slot = next_scratch();
            ops.push(Op::Stash(slot));
            match &**target {
                AssignTarget::Member { object, property } => {
                    compile_expr(object, ops, loop_ctx)?;
                    ops.push(Op::PushKey(property.clone()));
                }
                AssignTarget::Index { object, index } => {
                    compile_expr(object, ops, loop_ctx)?;
                    compile_expr(index, ops, loop_ctx)?;
                }
                AssignTarget::Var(name) => {
                    // `[x] = v` は Ident として来るはずだが、念のため対応する。
                    ops.push(Op::Peek);
                    ops.push(Op::StoreVar(name.clone()));
                    return Ok(());
                }
                AssignTarget::PrivateMember { object, name } => {
                    // `[obj.#x] = v`: 値 → 参照の順で評価する。
                    compile_expr(object, ops, loop_ctx)?;
                    let var = private_resolve(name, private_prefer_static(object.as_ref())).ok_or_else(|| {
                        format!("private name #{name} はこの class で宣言されていない")
                    })?;
                    ops.push(Op::LoadVar(var));
                    ops.push(Op::Unstash(slot));
                    ops.push(Op::PrivateSet);
                    ops.push(Op::Pop);
                    return Ok(());
                }
                AssignTarget::Destructure(_) => {
                    return Err("分割代入の入れ子への代入先は未対応".into());
                }
            }
            ops.push(Op::Unstash(slot));
            ops.push(Op::SetIndex);
        }
        BindPattern::Object(members) => {
            for m in members {
                if m.rest {
                    // rest: 除外キー以外を集めて束縛する。
                    ops.push(Op::Peek);
                    let exclude: Vec<String> = members
                        .iter()
                        .filter(|o| !o.rest)
                        .filter_map(|o| o.property.clone())
                        .collect();
                    ops.push(Op::ObjectRest(exclude));
                    compile_destructure(&m.target, ops, loop_ctx, initialize)?;
                    ops.push(Op::Pop);
                    continue;
                }
                // [src] -> [src, src] -> [src, src, key] -> [src, src[key]]
                ops.push(Op::Peek);
                if let Some(e) = &m.computed {
                    compile_expr(e, ops, loop_ctx)?;
                    ops.push(Op::ToPropertyKey);
                } else if let Some(k) = &m.property {
                    ops.push(Op::PushKey(k.clone()));
                } else {
                    return Err("オブジェクトパターンのキー不明".into());
                }
                ops.push(Op::GetIndexDirect);
                compile_destructure(&m.target, ops, loop_ctx, initialize)?;
                ops.push(Op::Pop);
            }
        }
    }
    Ok(())
}

/// `o.p++` / `a[i]--` 等のメンバ更新。Compound 命令で読み→書く。
fn compile_update_member(
    target: &AssignTarget,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    inc: bool,
) -> Result<(), String> {
    let op = if inc { BinOp::Add } else { BinOp::Sub };
    match target {
        AssignTarget::Member { object, property } => {
            if matches!(object.as_ref(), Expr::Super) {
                ops.push(Op::SuperGetProp(property.clone()));
                ops.push(Op::ConstNumber(1.0));
                ops.push(Op::SuperCompoundProp(property.clone(), op));
            } else {
                compile_expr(object, ops, loop_ctx)?;
                ops.push(Op::PushKey(property.clone()));
                ops.push(Op::ConstNumber(1.0));
                ops.push(Op::Compound(op));
            }
        }
        AssignTarget::Index { object, index } => {
            if matches!(object.as_ref(), Expr::Super) {
                compile_expr(index, ops, loop_ctx)?;
                ops.push(Op::Peek);
                ops.push(Op::SuperGetIndex);
                ops.push(Op::ConstNumber(1.0));
                ops.push(Op::SuperCompoundIndex(op));
            } else {
                compile_expr(object, ops, loop_ctx)?;
                compile_expr(index, ops, loop_ctx)?;
                ops.push(Op::ConstNumber(1.0));
                ops.push(Op::Compound(op));
            }
        }
        AssignTarget::PrivateMember { object, name } => {
            compile_expr(object, ops, loop_ctx)?;
            let var = private_resolve(name, private_prefer_static(object.as_ref()))
                .ok_or_else(|| format!("private name #{name} はこの class で宣言されていない"))?;
            ops.push(Op::LoadVar(var));
            ops.push(Op::PrivateGetKeep);
            ops.push(Op::ConstNumber(1.0));
            ops.push(Op::Bin(op));
            ops.push(Op::PrivateSet);
        }
        AssignTarget::Var(_) | AssignTarget::Destructure(_) => {
            return Err("変数の更新は Var 系で処理".into());
        }
    }
    Ok(())
}

/// `delete o.p` / `delete a[i]` / `delete x`。
/// プロパティ削除は実際に消し、真偽値を返す (JS と同じく識別子は消せない)。
fn compile_delete(
    expr: &Expr,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    match expr {
        Expr::Member { object, property } => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            ops.push(Op::DeleteProp);
        }
        Expr::Index { object, index } => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            ops.push(Op::DeleteProp);
        }
        Expr::Identifier(name) => {
            if ENCLOSING_STRICT.get() {
                return Err("SyntaxError: Delete of unqualified identifier in strict mode".into());
            }
            ops.push(Op::DeleteVar(name.clone()));
        }
        Expr::PrivateMember { .. } => {
            // `delete obj.#x` は構文エラー (private field は削除できない)。
            return Err("private field は delete できません".into());
        }
        // それ以外は評価するだけで true (仕様どおり)。
        _ => {
            compile_expr(expr, ops, loop_ctx)?;
            ops.push(Op::Pop);
            ops.push(Op::ConstBool(true));
        }
    }
    Ok(())
}

fn compile_assign(
    target: &AssignTarget,
    value: &Expr,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    op: &Option<BinOp>,
    keep_value: bool,
) -> Result<(), String> {
    match (target, op) {
        (AssignTarget::Destructure(pat), None) => {
            compile_pattern_binding(pat, Some(value), ops, loop_ctx, false)?;
            // 式として使う場合は右辺値を残す (JS: 代入式は右辺に評価される)。
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Destructure(_), Some(_)) => {
            return Err("分割代入への複合代入は未対応".into());
        }
        (AssignTarget::Var(name), None) => {
            let hinted = infer_function_name(value, name);
            compile_expr(&hinted, ops, loop_ctx)?;
            // StoreVar はスタックの値を消費する。式として値を残す場合は
            // Peek で複製してからしまう (Member/Index と同じ規約)。
            if keep_value {
                ops.push(Op::Peek);
            }
            ops.push(Op::StoreVar(name.clone()));
        }
        (AssignTarget::Var(name), Some(bin)) => {
            ops.push(Op::LoadVar(name.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Bin(*bin));
            if keep_value {
                ops.push(Op::Peek);
            }
            ops.push(Op::StoreVar(name.clone()));
        }
        (AssignTarget::Member { object, property }, None) => {
            if matches!(object.as_ref(), Expr::Super) {
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::SuperSetProp(property.clone()));
                if !keep_value {
                    ops.push(Op::Pop);
                }
            } else {
                compile_expr(object, ops, loop_ctx)?;
                ops.push(Op::PushKey(property.clone()));
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::SetProp);
                if !keep_value {
                    ops.push(Op::Pop);
                }
            }
        }
        (AssignTarget::Member { object, property }, Some(bin)) => {
            if matches!(object.as_ref(), Expr::Super) {
                // 評価順: super 参照を取得 → 右辺 → 演算して代入。
                ops.push(Op::SuperGetProp(property.clone()));
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::SuperCompoundProp(property.clone(), *bin));
                if !keep_value {
                    ops.push(Op::Pop);
                }
            } else {
                compile_expr(object, ops, loop_ctx)?;
                ops.push(Op::PushKey(property.clone()));
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::Compound(*bin));
                if !keep_value {
                    ops.push(Op::Pop);
                }
            }
        }
        (AssignTarget::Index { object, index }, None) => {
            if matches!(object.as_ref(), Expr::Super) {
                compile_expr(index, ops, loop_ctx)?;
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::SuperSetIndex);
                if !keep_value {
                    ops.push(Op::Pop);
                }
            } else {
                compile_expr(object, ops, loop_ctx)?;
                compile_expr(index, ops, loop_ctx)?;
                ops.push(Op::ToPropertyKey);
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::SetIndex);
                if !keep_value {
                    ops.push(Op::Pop);
                }
            }
        }
        (AssignTarget::Index { object, index }, Some(bin)) => {
            if matches!(object.as_ref(), Expr::Super) {
                // [key, old, rhs] -> SuperCompoundIndex。
                compile_expr(index, ops, loop_ctx)?;
                ops.push(Op::Peek);
                ops.push(Op::SuperGetIndex);
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::SuperCompoundIndex(*bin));
                if !keep_value {
                    ops.push(Op::Pop);
                }
            } else {
                compile_expr(object, ops, loop_ctx)?;
                compile_expr(index, ops, loop_ctx)?;
                ops.push(Op::ToPropertyKey);
                compile_expr(value, ops, loop_ctx)?;
                ops.push(Op::Compound(*bin));
                if !keep_value {
                    ops.push(Op::Pop);
                }
            }
        }
        (AssignTarget::PrivateMember { object, name }, op) => {
            // `obj.#x = v` / `obj.#x op= v`
            // [obj, pname] を積み、compound では古い値を読んでから右辺を評価する。
            compile_expr(object, ops, loop_ctx)?;
            let var = private_resolve(name, private_prefer_static(object.as_ref()))
                .ok_or_else(|| format!("private name #{name} はこの class で宣言されていない"))?;
            ops.push(Op::LoadVar(var));
            match op {
                Some(bin) => {
                    ops.push(Op::PrivateGetKeep);
                    compile_expr(value, ops, loop_ctx)?;
                    ops.push(Op::Bin(*bin));
                }
                None => {
                    compile_expr(value, ops, loop_ctx)?;
                }
            }
            ops.push(Op::PrivateSet);
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
    }
    Ok(())
}

/// `yield*` の委譲で使う一時変数名の連番。
/// (単調増加させるので eval の再入でも衝突しない)
static YIELD_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// `yield* it` を while ループに展開する。
/// ```text
/// %it = it;
/// while (true) {
///   %res = %it.next();
///   if (%res.done) break;
///   yield %res.value;      // 渡された値は捨てる (一方向委譲)
/// }
/// -> %res.value            // yield* 式の値は反復子の戻り値
/// ```
/// `%` で始まる名前は利用者が書けないため衝突しない。
fn compile_yield_star(
    iter: Option<&Expr>,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    let seq = YIELD_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let it = format!("%yd{seq}$it");
    let res = format!("%yd{seq}$res");
    match iter {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    // 配列・文字列は内部反復子に包む (generator はそのまま通す)。
    ops.push(Op::MakeIter);
    ops.push(Op::StoreVar(it.clone()));
    let top = ops.len();
    // %res = %it.next(sent);
    // 完全委譲: 外側の `.next(v)` で渡された値を内側の反復子へそのまま渡す。
    ops.push(Op::LoadVar(it.clone()));
    ops.push(Op::GetProp("next".to_string()));
    ops.push(Op::LoadSent);
    ops.push(Op::Call(1));
    // async generator では async iterator の next() 結果 (Promise) を await する。
    // 同期 generator では no-op。
    ops.push(Op::AwaitAsyncGen);
    ops.push(Op::StoreVar(res.clone()));
    // if (%res.done) break;
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::GetProp("done".to_string()));
    let jf = ops.len();
    ops.push(Op::JumpIfTrue(0));
    // yield %res.value;
    // async generator では委譲先が返した値も自動 await する。
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::GetProp("value".to_string()));
    ops.push(Op::AwaitAsyncGen);
    ops.push(Op::Yield);
    ops.push(Op::LoadSent);
    ops.push(Op::Pop);
    ops.push(Op::Jump(top));
    let end = ops.len();
    patch(ops, &[jf], end);
    // yield* 式の値は %res.value。委譲状態をここで解除する。
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::GetProp("value".to_string()));
    ops.push(Op::AwaitAsyncGen);
    ops.push(Op::YieldStarEnd);
    Ok(())
}

fn compile_expr(e: &Expr, ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<(), String> {
    match e {
        Expr::Number(n) => ops.push(Op::ConstNumber(*n)),
        Expr::BigInt(s) => ops.push(Op::ConstBigInt(s.clone())),
        Expr::String(s) => ops.push(Op::ConstString(s.clone())),
        Expr::Bool(b) => ops.push(Op::ConstBool(*b)),
        Expr::Null => ops.push(Op::ConstNull),
        Expr::Identifier(name) => ops.push(Op::LoadVar(name.clone())),
        Expr::NewTarget => ops.push(Op::LoadNewTarget),
        Expr::ImportDynamic(spec) => {
            // 指定子を評価してから Promise を積む (解決はマイクロタスク)。
            compile_expr(spec, ops, loop_ctx)?;
            ops.push(Op::DynamicImport);
        }
        Expr::ImportMeta => ops.push(Op::ImportMetaValue),
        Expr::Binary { op, left, right } => {
            compile_expr(left, ops, loop_ctx)?;
            compile_expr(right, ops, loop_ctx)?;
            ops.push(match op {
                BinOp::Add => Op::Add,
                BinOp::Sub => Op::Sub,
                BinOp::Mul => Op::Mul,
                BinOp::Div => Op::Div,
                BinOp::Eq => Op::Eq,
                BinOp::Ne => Op::Ne,
                BinOp::Lt => Op::Lt,
                BinOp::Gt => Op::Gt,
                BinOp::Le => Op::Le,
                BinOp::Ge => Op::Ge,
                BinOp::StrictEq => Op::StrictEq,
                BinOp::StrictNe => Op::StrictNe,
                BinOp::Remainder => Op::Rem,
                // べき乗は専用 Op を増やさず Op::Bin 経由で apply_bin に渡す。
                BinOp::Pow => Op::Bin(BinOp::Pow),
                BinOp::BitAnd => Op::BitAnd,
                BinOp::BitOr => Op::BitOr,
                BinOp::BitXor => Op::BitXor,
                BinOp::Shl => Op::Shl,
                BinOp::Shr => Op::Shr,
                BinOp::UShr => Op::UShr,
                BinOp::Instanceof => Op::Instanceof,
                BinOp::In => Op::In,
            });
        }
        Expr::Logical { op, left, right } => {
            compile_expr(left, ops, loop_ctx)?;
            match op {
                LogicOp::And => {
                    let jf = ops.len();
                    ops.push(Op::JumpIfFalseKeep(0));
                    ops.push(Op::Pop);
                    compile_expr(right, ops, loop_ctx)?;
                    let end = ops.len();
                    patch(ops, &[jf], end);
                }
                LogicOp::Or => {
                    let jt = ops.len();
                    ops.push(Op::JumpIfTrueKeep(0));
                    ops.push(Op::Pop);
                    compile_expr(right, ops, loop_ctx)?;
                    let end = ops.len();
                    patch(ops, &[jt], end);
                }
                LogicOp::Nullish => {
                    // null/undefined のときだけ右辺へ (falsy をMiss扱いしない)。
                    let jnull = ops.len();
                    ops.push(Op::JumpIfNullish(0));
                    let jend = ops.len();
                    ops.push(Op::Jump(0));
                    let right_at = ops.len();
                    patch(ops, &[jnull], right_at);
                    compile_expr(right, ops, loop_ctx)?;
                    let end = ops.len();
                    patch(ops, &[jend], end);
                }
            }
        }
        Expr::Unary { op, expr } => {
            if matches!(op, UnaryOp::Delete) {
                return compile_delete(expr, ops, loop_ctx);
            }
            if matches!(op, UnaryOp::Typeof) {
                if let Expr::Identifier(name) = expr.as_ref() {
                    ops.push(Op::TypeofVar(name.clone()));
                    return Ok(());
                }
            }
            compile_expr(expr, ops, loop_ctx)?;
            ops.push(match op {
                UnaryOp::Not => Op::Not,
                UnaryOp::Neg => Op::Neg,
                UnaryOp::Typeof => Op::Typeof,
                UnaryOp::Void => Op::Void,
                UnaryOp::Plus => Op::UnaryPlus,
                UnaryOp::BitNot => Op::BitNot,
                UnaryOp::Delete => unreachable!("delete は上で分岐済み"),
            });
        }
        Expr::Spread(_) => {
            return Err("spread は呼出引数・配列・オブジェクト内でのみ使用可能".into());
        }
        Expr::Super => {
            // super 単体は member access の object 位置でのみ扱う。
            return Err("super はプロパティアクセスのみ対応".into());
        }
        Expr::SuperCall { args } => {
            let spread = compile_call_args(args, ops, loop_ctx)?;
            if spread {
                ops.push(Op::SuperCallArray);
            } else {
                ops.push(Op::SuperCall(args.len()));
            }
            ops.push(Op::SuperCallEnd);
        }
        Expr::Member { object, property } => {
            if matches!(object.as_ref(), Expr::Super) {
                ops.push(Op::SuperGetProp(property.clone()));
            } else {
                compile_expr(object, ops, loop_ctx)?;
                ops.push(Op::GetProp(property.clone()));
            }
        }
        Expr::Index { object, index } => {
            if matches!(object.as_ref(), Expr::Super) {
                compile_expr(index, ops, loop_ctx)?;
                ops.push(Op::SuperGetIndex);
            } else {
                compile_expr(object, ops, loop_ctx)?;
                compile_expr(index, ops, loop_ctx)?;
                ops.push(Op::ToPropertyKey);
                ops.push(Op::GetIndex);
            }
        }
        Expr::PrivateMember { object, name } => {
            compile_expr(object, ops, loop_ctx)?;
            let var = private_resolve(name, private_prefer_static(object.as_ref()))
                .ok_or_else(|| format!("private name #{name} はこの class で宣言されていない"))?;
            ops.push(Op::LoadVar(var));
            ops.push(Op::PrivateGet);
        }
        Expr::PrivateIn { object, name } => {
            compile_expr(object, ops, loop_ctx)?;
            let var = private_resolve(name, private_prefer_static(object.as_ref()))
                .ok_or_else(|| format!("private name #{name} はこの class で宣言されていない"))?;
            ops.push(Op::LoadVar(var));
            ops.push(Op::PrivateIn);
        }
        Expr::Call { callee, args } => {
            // メソッド呼出 (`o.m(...)` / `o[k](...)`) は receiver を this に束縛する。
            match callee.as_ref() {
                Expr::Member { object, property } if matches!(object.as_ref(), Expr::Super) => {
                    ops.push(Op::LoadThis);
                    ops.push(Op::SuperGetProp(property.clone()));
                    let spread = compile_call_args(args, ops, loop_ctx)?;
                    if spread {
                        ops.push(Op::CallMethodArray);
                    } else {
                        ops.push(Op::CallMethod(args.len()));
                    }
                }
                Expr::Index { object, index } if matches!(object.as_ref(), Expr::Super) => {
                    ops.push(Op::LoadThis);
                    compile_expr(index, ops, loop_ctx)?;
                    ops.push(Op::SuperGetIndex);
                    let spread = compile_call_args(args, ops, loop_ctx)?;
                    if spread {
                        ops.push(Op::CallMethodArray);
                    } else {
                        ops.push(Op::CallMethod(args.len()));
                    }
                }
                Expr::Member { object, property } => {
                    compile_expr(object, ops, loop_ctx)?;
                    ops.push(Op::GetMethod(property.clone()));
                    let spread = compile_call_args(args, ops, loop_ctx)?;
                    if spread {
                        ops.push(Op::CallMethodArray);
                    } else {
                        ops.push(Op::CallMethod(args.len()));
                    }
                }
                Expr::Index { object, index } => {
                    compile_expr(object, ops, loop_ctx)?;
                    compile_expr(index, ops, loop_ctx)?;
                    ops.push(Op::ToPropertyKey);
                    ops.push(Op::GetMethodIndex);
                    let spread = compile_call_args(args, ops, loop_ctx)?;
                    if spread {
                        ops.push(Op::CallMethodArray);
                    } else {
                        ops.push(Op::CallMethod(args.len()));
                    }
                }
                Expr::PrivateMember { object, name } => {
                    // `obj.#f(...)` は receiver が obj。
                    compile_expr(object, ops, loop_ctx)?;
                    ops.push(Op::Peek);
                    let var = private_resolve(name, private_prefer_static(object.as_ref())).ok_or_else(|| {
                        format!("private name #{name} はこの class で宣言されていない")
                    })?;
                    ops.push(Op::LoadVar(var));
                    ops.push(Op::PrivateGet);
                    let spread = compile_call_args(args, ops, loop_ctx)?;
                    if spread {
                        ops.push(Op::CallMethodArray);
                    } else {
                        ops.push(Op::CallMethod(args.len()));
                    }
                }
                other => {
                    let is_direct_eval = matches!(other, Expr::Identifier(n) if n == "eval");
                    compile_expr(other, ops, loop_ctx)?;
                    let spread = compile_call_args(args, ops, loop_ctx)?;
                    if is_direct_eval {
                        ops.push(Op::EvalDirectHint);
                    }
                    if spread {
                        ops.push(Op::CallArray);
                    } else {
                        ops.push(Op::Call(args.len()));
                    }
                }
            }
        }
        Expr::New { callee, args } => {
            compile_expr(callee, ops, loop_ctx)?;
            let spread = compile_call_args(args, ops, loop_ctx)?;
            if spread {
                ops.push(Op::NewWithArgsArray);
            } else {
                ops.push(Op::New(args.len()));
            }
        }
        Expr::Array(items) => {
            // 要素ごとに組立てることで spread / elision を同じ経路で扱う。
            // スタック上に配列を置いたまま要素式を評価する (配列は GC の根)。
            ops.push(Op::NewArray(0));
            for it in items {
                match it {
                    ArrayElem::Elem(e) => {
                        compile_expr(e, ops, loop_ctx)?;
                        ops.push(Op::ArrayAppend);
                    }
                    ArrayElem::Hole => {
                        ops.push(Op::ConstHole);
                        ops.push(Op::ArrayAppend);
                    }
                    ArrayElem::Spread(e) => {
                        compile_expr(e, ops, loop_ctx)?;
                        ops.push(Op::ArraySpread);
                    }
                }
            }
        }
        Expr::Object(props) => {
            let has_spread = props
                .iter()
                .any(|p| matches!(p, crate::ast::ObjectProp::Spread(_)));
            if !has_spread {
                let data_count = props
                    .iter()
                    .filter(|p| !matches!(p, crate::ast::ObjectProp::Accessor { .. }))
                    .count();
                for p in props {
                    match p {
                        crate::ast::ObjectProp::KeyValue(k, v) => {
                            ops.push(Op::PushKey(k.clone()));
                            compile_expr(&infer_function_name(v, k), ops, loop_ctx)?;
                        }
                        crate::ast::ObjectProp::Computed(k, v) => {
                            compile_expr(k, ops, loop_ctx)?;
                            ops.push(Op::ToPropertyKey);
                            compile_expr(v, ops, loop_ctx)?;
                        }
                        crate::ast::ObjectProp::Spread(_) => unreachable!("spread 無しの分岐"),
                        crate::ast::ObjectProp::Accessor { .. } => {
                            // アクセサは後で定義する (ここでは何も積まない)。
                        }
                    }
                }
                ops.push(Op::NewObject(data_count));
                // アクセサプロパティを定義する。
                for p in props {
                    if let crate::ast::ObjectProp::Accessor { is_get, key, computed, key_expr, value } = p {
                        ops.push(Op::Peek);
                        if *computed {
                            if let Some(ke) = key_expr {
                                compile_expr(ke, ops, loop_ctx)?;
                            }
                        } else {
                            ops.push(Op::PushKey(key.clone()));
                        }
                        compile_expr(value, ops, loop_ctx)?;
                        ops.push(Op::DefineAccessor { is_get: *is_get, enumerable: true });
                        ops.push(Op::Pop);
                    }
                }
            } else {
                // `{...a, b: 1}` は空オブジェクトへ順に足し込む。
                ops.push(Op::NewObject(0));
                for p in props {
                    match p {
                        crate::ast::ObjectProp::KeyValue(k, v) => {
                            ops.push(Op::PushKey(k.clone()));
                            compile_expr(&infer_function_name(v, k), ops, loop_ctx)?;
                            ops.push(Op::ObjSet);
                        }
                        crate::ast::ObjectProp::Computed(k, v) => {
                            compile_expr(k, ops, loop_ctx)?;
                            ops.push(Op::ToPropertyKey);
                            compile_expr(v, ops, loop_ctx)?;
                            ops.push(Op::ObjSet);
                        }
                        crate::ast::ObjectProp::Spread(e) => {
                            compile_expr(e, ops, loop_ctx)?;
                            ops.push(Op::ObjSpread);
                        }
                        crate::ast::ObjectProp::Accessor { is_get, key, computed, key_expr, value } => {
                            ops.push(Op::Peek);
                            if *computed {
                                if let Some(ke) = key_expr {
                                    compile_expr(ke, ops, loop_ctx)?;
                                }
                            } else {
                                ops.push(Op::PushKey(key.clone()));
                            }
                            compile_expr(value, ops, loop_ctx)?;
                            ops.push(Op::DefineAccessor { is_get: *is_get, enumerable: true });
                            ops.push(Op::Pop);
                        }
                    }
                }
            }
        }
        Expr::OptionalMember { object, property } => {
            // `obj?.p`: obj が null/undefined なら undefined を返す。
            // JumpIfNullish は「nullishなら捨てて飛ぶ、非nullishなら戻す」ので Peek は不要。
            compile_expr(object, ops, loop_ctx)?;
            let jnull = ops.len();
            ops.push(Op::JumpIfNullish(0));
            ops.push(Op::GetProp(property.clone()));
            let jend = ops.len();
            ops.push(Op::Jump(0));
            let null_at = ops.len();
            patch(ops, &[jnull], null_at);
            ops.push(Op::ConstUndefined);
            let end = ops.len();
            patch(ops, &[jend], end);
        }
        Expr::OptionalCall { callee, args } => {
            compile_expr(callee, ops, loop_ctx)?;
            let jnull = ops.len();
            ops.push(Op::JumpIfNullish(0));
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::Call(args.len()));
            let jend = ops.len();
            ops.push(Op::Jump(0));
            let null_at = ops.len();
            patch(ops, &[jnull], null_at);
            ops.push(Op::ConstUndefined);
            let end = ops.len();
            patch(ops, &[jend], end);
        }
        Expr::Conditional { test, cons, alt } => {
            compile_expr(test, ops, loop_ctx)?;
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            compile_expr(cons, ops, loop_ctx)?;
            let j = ops.len();
            ops.push(Op::Jump(0));
            let else_at = ops.len();
            patch(ops, &[jf], else_at);
            compile_expr(alt, ops, loop_ctx)?;
            let end = ops.len();
            patch(ops, &[j], end);
        }
        Expr::Yield { value, delegate } => {
            if *delegate {
                return compile_yield_star(value.as_deref(), ops, loop_ctx);
            }
            // yield 式は値をスタックに積んで中断する。再開時は LoadSent で
            // `.next(v)` の引数が yield 式の評価値になる。
            // async generator では yield 値を先に await する (同期では no-op)。
            match value {
                Some(e) => compile_expr(e, ops, loop_ctx)?,
                None => ops.push(Op::ConstUndefined),
            }
            ops.push(Op::AwaitAsyncGen);
                    ops.push(Op::Yield);
            ops.push(Op::LoadSent);
        }
        Expr::Await(e) => {
            // await は Promise の解決をマイクロタスクで待ち、再開時に
            // LoadSent が解決値をスタックへ積む (yield と同じ枠組み)。
            compile_expr(e, ops, loop_ctx)?;
            ops.push(Op::Await);
            ops.push(Op::LoadSent);
        }
        Expr::Function {
            name,
            params,
            body,
            is_generator,
            is_async,
            is_arrow,
            is_strict,
        } => {
            let code = compile_function_body(body, *is_strict)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: *is_generator,
                is_async: *is_async,
                is_arrow: *is_arrow,
                is_strict: *is_strict || ENCLOSING_STRICT.get(),
            });
        }
        Expr::Arrow { params, body, is_async } => {
            let code = compile_function_body(body, false)?;
            ops.push(Op::MakeFunction {
                // 無名の内部センチネル。<anonymous> に統一すると
                // 代入による名前推論と name === "" が正しく動く。
                name: "<anonymous>".to_string(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: false,
                is_async: *is_async,
                is_arrow: true,
                is_strict: false,
            });
        }
        Expr::Class {
            name,
            heritage,
            constructor_params,
            constructor_body,
            constructor_explicit,
            methods,
            instance_fields,
            static_elements,
            ..
        } => {
            // ctor を退避する一時変数は class ごとに一意にする。
            // 固定名だと static block 内の入れ子 class が同じスロットを上書きし、
            // 外側の class 束縛が内側の ctor になってしまう。
            let tmp = format!("%ctor{}", next_scratch());
            // strict なメソッドフレームでも StoreVar できるよう宣言しておく。
            ops.push(Op::DeclareVar { name: tmp.clone() });
            // heritage がある場合は Base コンストラクタを評価して stash する。
            let _class_name_guard = ClassNameGuard::new(name.clone());
            let has_heritage = heritage.is_some();
            let is_null_heritage = matches!(heritage, Some(h) if matches!(**h, Expr::Null));
            let mut slot_base_proto = 0usize;
            let mut slot_base_ctor = 0usize;
            if let Some(h) = heritage {
                if matches!(**h, Expr::Null) {
                    // extends null: prototype chain ends at null.
                } else {
                    compile_expr(h, ops, loop_ctx)?; // Base ctor
                    // stash Base ctor
                    slot_base_ctor = next_scratch();
                    ops.push(Op::Stash(slot_base_ctor));
                    // Base.prototype を取得して stash。
                    ops.push(Op::Unstash(slot_base_ctor)); // Base ctor (consume stash)
                    ops.push(Op::Peek); // keep base ctor
                    ops.push(Op::GetProp("prototype".to_string())); // Base.prototype
                    slot_base_proto = next_scratch();
                    ops.push(Op::Stash(slot_base_proto));
                    // re-stash Base ctor
                    ops.push(Op::Stash(slot_base_ctor));
                }
            }
            // private name は class 評価ごとに一意。constructor / method / field の
            // コードをコンパイルする前に lexical scope へ登録し、実行時にも
            // この時点で新しい private name を生成して変数へ保持する。
            // getter/setter は同じ private name を共有するので、種別を統合してから
            // 1 回だけ宣言する。
            let _priv_scope = PrivateScopeGuard::new();
            let mut priv_kinds: Vec<(String, bool, PrivKind)> = Vec::new();
            for f in instance_fields.iter().filter(|f| f.private) {
                private_kind_add(&mut priv_kinds, &f.key, false, PrivKind::Field)?;
            }
            // static private field の private name も登録する。
            for se in static_elements.iter() {
                if let crate::ast::StaticElement::Field(f) = se {
                    if f.private {
                        private_kind_add(&mut priv_kinds, &f.key, true, PrivKind::Field)?;
                    }
                }
            }
            for m in methods.iter().filter(|m| m.private) {
                let kind = match m.kind {
                    crate::ast::ClassMethodKind::Method => PrivKind::Method,
                    crate::ast::ClassMethodKind::Get => PrivKind::Accessor {
                        get: true,
                        set: false,
                    },
                    crate::ast::ClassMethodKind::Set => PrivKind::Accessor {
                        get: false,
                        set: true,
                    },
                    crate::ast::ClassMethodKind::Constructor => {
                        return Err("constructor は private にできない".into());
                    }
                };
                private_kind_add(&mut priv_kinds, &m.key, m.static_, kind)?;
            }
            for (name, is_static, _) in &priv_kinds {
                let var = private_declare(name, *is_static)?;
                // strict なメソッド/static block 内の入れ子 class でも
                // StoreVar できるよう、先用意する (トップレベルと同じ扱い)。
                ops.push(Op::DeclareVar { name: var.clone() });
                ops.push(Op::PrivateNameNew(name.clone()));
                ops.push(Op::StoreVar(var));
            }
            let code = compile_function_body(constructor_body, true)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: constructor_params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: false,
                is_async: false,
                is_arrow: false,
                 is_strict: true,
            });
            // derived class の constructor をマークする。`super()` の解決と
            // 既定 constructor (constructor 未定義) の扱いに使う。
            if has_heritage {
                ops.push(Op::MarkDerivedCtor(!constructor_explicit));
            }
            // constructor の [[HomeObject]] は自身の prototype (constructor 内の super 用)。
            ops.push(Op::SetCtorHome);
            // heritage がある場合: Derived.prototype.__proto__ = Base.prototype
            if has_heritage {
                if is_null_heritage {
                    // extends null: Derived.prototype.__proto__ = null
                    ops.push(Op::Peek);
                    ops.push(Op::GetProp("prototype".to_string()));
                    ops.push(Op::PushKey("__proto__".to_string()));
                    ops.push(Op::ConstNull);
                    ops.push(Op::SetIndex);
                    ops.push(Op::Pop);
                } else {
                    // instance inheritance: Derived.prototype.__proto__ = Base.prototype
                    ops.push(Op::Peek);
                    ops.push(Op::GetProp("prototype".to_string()));
                    ops.push(Op::PushKey("__proto__".to_string()));
                    ops.push(Op::Unstash(slot_base_proto)); // Base.prototype
                    ops.push(Op::SetIndex);
                    ops.push(Op::Pop); // discard SetIndex result
                    // static inheritance: Derived.__proto__ = Base
                    ops.push(Op::Peek);
                    ops.push(Op::Unstash(slot_base_ctor)); // Base ctor
                    ops.push(Op::SetFuncSuper);
                    ops.push(Op::Pop); // discard SetFuncSuper result (Derived remains)
                }
            }
            // (Derived ctor はスタックに残る)
            // クラス名を class スコープへ束縛する。static elements からクラス名を
            // 参照でき、外側の宣言束縛は評価完了時に初期化する (失敗時は TDZ 維持)。
            if name != "<anonymous>" {
                ops.push(Op::ClassScopeEnter {
                    name: name.clone(),
                });
            }
            // インスタンスフィールドを登録する (computed key は class 定義時に評価済み)。
            if !instance_fields.is_empty() {
                ops.push(Op::StoreVar(tmp.clone()));
                for f in instance_fields {
                    ops.push(Op::LoadVar(tmp.clone()));
                    // key (private は class 評価時に生成した private name を読む)
                    if f.private {
                        let var = private_resolve(&f.key, false).ok_or_else(|| {
                            format!("private name #{} が見つからない", f.key)
                        })?;
                        ops.push(Op::LoadVar(var));
                    } else if f.computed {
                        if let Some(ke) = &f.key_expr {
                            compile_expr(ke, ops, loop_ctx)?;
                            ops.push(Op::ToPropertyKey);
                        } else {
                            ops.push(Op::PushKey(f.key.clone()));
                        }
                    } else {
                        ops.push(Op::PushKey(f.key.clone()));
                    }
                    // initializer (as function or undefined)
                    match &f.initializer {
                        Some(init) => {
                            // wrap in function body
                            let code = compile_function_body(&[Stmt::Return(Some((**init).clone()))], true)?;
                            ops.push(Op::MakeFunction {
                                name: "<field>".to_string(),
                                params: Vec::new(),
                                code: std::rc::Rc::new(code),
                                is_generator: false,
                                is_async: false,
                                is_arrow: false,
                                 is_strict: true,
                            });
                        }
                        None => {
                            // function returning undefined
                            let code = compile_function_body(&[], true)?;
                            ops.push(Op::MakeFunction {
                                name: "<field>".to_string(),
                                params: Vec::new(),
                                code: std::rc::Rc::new(code),
                                is_generator: false,
                                is_async: false,
                                is_arrow: false,
                                 is_strict: true,
                            });
                        }
                    }
                    // HomeObject = class prototype (instance field initializer の super 用)。
                    ops.push(Op::LoadVar(tmp.clone()));
                    ops.push(Op::GetProp("prototype".to_string()));
                    ops.push(Op::SetHomeObject);
                    if f.private {
                        ops.push(Op::RegisterPrivateField);
                    } else {
                        ops.push(Op::RegisterInstanceField);
                    }
                    ops.push(Op::Pop); // discard returned ctor
                }
                ops.push(Op::LoadVar(tmp.clone()));
            }
            // Lower instance methods/accessors onto the constructor's prototype.
            // private メソッド/accessor は prototype ではなく ctor に private element
            // として登録する (通常の property machinery には載せない)。
            let has_instance = methods.iter().any(|m| !m.static_);
            if has_instance {
                ops.push(Op::StoreVar(tmp.clone()));
                for m in methods {
                    if m.static_ {
                        continue;
                    }
                    if m.private {
                        ops.push(Op::LoadVar(tmp.clone()));
                        let var = private_resolve(&m.key, m.static_).ok_or_else(|| {
                            format!("private name #{} が見つからない", m.key)
                        })?;
                        ops.push(Op::LoadVar(var));
                        compile_method_function(m, ops, loop_ctx)?;
                        match m.kind {
                            crate::ast::ClassMethodKind::Get
                            | crate::ast::ClassMethodKind::Set => {
                                ops.push(Op::RegisterPrivateAccessor {
                                    is_get: matches!(
                                        m.kind,
                                        crate::ast::ClassMethodKind::Get
                                    ),
                                });
                            }
                            _ => ops.push(Op::RegisterPrivateMethod),
                        }
                        ops.push(Op::Pop);
                        continue;
                    }
                    ops.push(Op::LoadVar(tmp.clone()));
                    ops.push(Op::GetProp("prototype".to_string()));
                    match m.kind {
                        crate::ast::ClassMethodKind::Get | crate::ast::ClassMethodKind::Set => {
                            // accessor: DefineAccessor
                            if m.computed {
                                if let Some(ke) = &m.key_expr {
                                    compile_expr(ke, ops, loop_ctx)?;
                                    ops.push(Op::ToPropertyKey);
                                } else {
                                    ops.push(Op::PushKey(m.key.clone()));
                                }
                            } else {
                                ops.push(Op::PushKey(m.key.clone()));
                            }
                            compile_method_function(m, ops, loop_ctx)?;
                            ops.push(Op::DefineAccessor {
                                is_get: matches!(m.kind, crate::ast::ClassMethodKind::Get),
                                enumerable: false,
                            });
                            ops.push(Op::Pop);
                        }
                        _ => {
                            if m.computed {
                                if let Some(ke) = &m.key_expr {
                                    compile_expr(ke, ops, loop_ctx)?;
                                    ops.push(Op::ToPropertyKey);
                                } else {
                                    ops.push(Op::PushKey(m.key.clone()));
                                }
                            } else {
                                ops.push(Op::PushKey(m.key.clone()));
                            }
                            compile_method_function(m, ops, loop_ctx)?;
                            ops.push(Op::DefineMethod);
                            ops.push(Op::Pop);
                        }
                    }
                }
                ops.push(Op::LoadVar(tmp.clone()));
            }
            // Lower static methods/accessors onto the constructor itself.
            let has_static = methods.iter().any(|m| m.static_);
            if has_static {
                // ctor should already be in a var from instance pass; if not, store now.
                if !has_instance {
                    ops.push(Op::StoreVar(tmp.clone()));
                }
                for m in methods {
                    if !m.static_ {
                        continue;
                    }
                    if m.private {
                        // static private method/accessor -> private element on the ctor.
                        ops.push(Op::LoadVar(tmp.clone()));
                        let var = private_resolve(&m.key, m.static_).ok_or_else(|| {
                            format!("private name #{} が見つからない", m.key)
                        })?;
                        ops.push(Op::LoadVar(var));
                        compile_method_function(m, ops, loop_ctx)?;
                        match m.kind {
                            crate::ast::ClassMethodKind::Get
                            | crate::ast::ClassMethodKind::Set => {
                                ops.push(Op::RegisterPrivateStaticAccessor {
                                    is_get: matches!(
                                        m.kind,
                                        crate::ast::ClassMethodKind::Get
                                    ),
                                });
                            }
                            _ => ops.push(Op::RegisterPrivateStaticMethod),
                        }
                        ops.push(Op::Pop);
                        continue;
                    }
                    ops.push(Op::LoadVar(tmp.clone()));
                    match m.kind {
                        crate::ast::ClassMethodKind::Get | crate::ast::ClassMethodKind::Set => {
                            if m.computed {
                                if let Some(ke) = &m.key_expr {
                                    compile_expr(ke, ops, loop_ctx)?;
                                    ops.push(Op::ToPropertyKey);
                                } else {
                                    ops.push(Op::PushKey(m.key.clone()));
                                }
                            } else {
                                ops.push(Op::PushKey(m.key.clone()));
                            }
                            compile_method_function(m, ops, loop_ctx)?;
                            ops.push(Op::DefineAccessor {
                                is_get: matches!(m.kind, crate::ast::ClassMethodKind::Get),
                                enumerable: false,
                            });
                            ops.push(Op::Pop);
                        }
                        _ => {
                            if m.computed {
                                if let Some(ke) = &m.key_expr {
                                    compile_expr(ke, ops, loop_ctx)?;
                                    ops.push(Op::ToPropertyKey);
                                } else {
                                    ops.push(Op::PushKey(m.key.clone()));
                                }
                            } else {
                                ops.push(Op::PushKey(m.key.clone()));
                            }
                            compile_method_function(m, ops, loop_ctx)?;
                            ops.push(Op::DefineMethod);
                            ops.push(Op::Pop);
                        }
                    }
                }
                ops.push(Op::LoadVar(tmp.clone()));
            }
            // static elements: source order で class 定義時に一度だけ実行 (this = C)。
            if !static_elements.is_empty() {
                ops.push(Op::StoreVar(tmp.clone()));
                for elem in static_elements {
                    match elem {
                        crate::ast::StaticElement::Field(f) => {
                            if f.private {
                                // static private field: ctor に private element として登録。
                                // tmp は ctor を指す。
                                let var = private_resolve(&f.key, true).ok_or_else(|| {
                                    format!("private name #{} が見つからない", f.key)
                                })?;
                                ops.push(Op::LoadVar(tmp.clone()));
                                ops.push(Op::LoadVar(var));
                                match &f.initializer {
                                    Some(init) => {
                                        PRIVATE_STATIC.with(|c| c.set(true));
                                        let code = compile_function_body(&[
                                            Stmt::Return(Some((**init).clone())),
                                         ], true)?;
                                        ops.push(Op::MakeFunction {
                                            name: "<static-field>".to_string(),
                                            params: Vec::new(),
                                            code: std::rc::Rc::new(code),
                                            is_generator: false,
                                            is_async: false,
                                            is_arrow: false,
                                            is_strict: true,
                                        });
                                    }
                                    None => {
                                        PRIVATE_STATIC.with(|c| c.set(true));
                                        let code = compile_function_body(&[], true)?;
                                        PRIVATE_STATIC.with(|c| c.set(false));
                                        ops.push(Op::MakeFunction {
                                            name: "<static-field>".to_string(),
                                            params: Vec::new(),
                                            code: std::rc::Rc::new(code),
                                            is_generator: false,
                                            is_async: false,
                                            is_arrow: false,
                                            is_strict: true,
                                        });
                                    }
                                }
                                ops.push(Op::LoadVar(tmp.clone()));
                                ops.push(Op::SetHomeObject);
                                ops.push(Op::RegisterPrivateStaticField);
                                ops.push(Op::Pop); // discard returned ctor
                                continue;
                            }
                            ops.push(Op::LoadVar(tmp.clone()));
                            if f.computed {
                                if let Some(ke) = &f.key_expr {
                                    compile_expr(ke, ops, loop_ctx)?;
                                    ops.push(Op::ToPropertyKey);
                                } else {
                                    ops.push(Op::PushKey(f.key.clone()));
                                }
                            } else {
                                ops.push(Op::PushKey(f.key.clone()));
                            }
                            match &f.initializer {
                                Some(init) => {
                                        PRIVATE_STATIC.with(|c| c.set(true));
                                    let code = compile_function_body(&[Stmt::Return(Some((**init).clone()))], true)?;
                                        PRIVATE_STATIC.with(|c| c.set(false));
                                    ops.push(Op::MakeFunction {
                                        name: "<static-field>".to_string(),
                                        params: Vec::new(),
                                        code: std::rc::Rc::new(code),
                                        is_generator: false,
                                        is_async: false,
                                        is_arrow: false,
                                            is_strict: true,
                                    });
                                }
                                None => {
                                        PRIVATE_STATIC.with(|c| c.set(true));
                                    let code = compile_function_body(&[], true)?;
                                        PRIVATE_STATIC.with(|c| c.set(false));
                                    ops.push(Op::MakeFunction {
                                        name: "<static-field>".to_string(),
                                        params: Vec::new(),
                                        code: std::rc::Rc::new(code),
                                        is_generator: false,
                                        is_async: false,
                                        is_arrow: false,
                                            is_strict: true,
                                    });
                                }
                            }
                            ops.push(Op::LoadVar(tmp.clone()));
                            ops.push(Op::SetHomeObject);
                            ops.push(Op::DefineStaticField);
                            ops.push(Op::Pop);
                        }
                        crate::ast::StaticElement::Block(body) => {
                            // static block: this=C で inline 実行する。
                            // (関数呼出を介さないため、例外は class evaluation から自然に伝播する)
                            // EnterThisEnv で frame env を入れ替えるため、終了後の復元漏れが
                            // arrow の lexical this に影響しない (共有 env の書き換えを避ける)。
                            ops.push(Op::LoadVar(tmp.clone()));
                            ops.push(Op::EnterThisEnv);
                            PRIVATE_STATIC.with(|c| c.set(true));
                            // HomeObject = class (super resolution).
                            ops.push(Op::LoadVar(tmp.clone()));
                            ops.push(Op::PushHome);
                            for stmt in body {
                                compile_stmt(stmt, ops, loop_ctx)?;
                            }
                            ops.push(Op::PopHome);
                            PRIVATE_STATIC.with(|c| c.set(false));
                            ops.push(Op::ExitThisEnv);
                        }
                    }
                }
                ops.push(Op::LoadVar(tmp.clone()));
            }
            if name != "<anonymous>" {
                ops.push(Op::ClassScopeExit);
            }
        }
        Expr::Assign { target, op, value } => {
            compile_assign(target, value, ops, loop_ctx, op, true)?;
        }
        Expr::Update {
            target,
            inc,
            prefix,
        } => {
            let op = if *inc { BinOp::Add } else { BinOp::Sub };
            match target {
                AssignTarget::Var(name) => {
                    if *prefix {
                        // prefix: 新しい値を返す。
                        // [old] -> 加算して [new] -> Peek で [new, new] ->
                        // StoreVar が new を消費 -> new が残る。
                        ops.push(Op::LoadVar(name.clone()));
                        ops.push(Op::NumericOne);
                        ops.push(Op::Bin(op));
                        ops.push(Op::Peek);
                        ops.push(Op::StoreVar(name.clone()));
                    } else {
                        // postfix: 加算前の値を返す。
                        // [old] -> Peek で [old, old] -> 加算して [old, new] ->
                        // StoreVar が new を消費 -> old が残る。
                        ops.push(Op::LoadVar(name.clone()));
                        ops.push(Op::Peek);
                        ops.push(Op::NumericOne);
                        ops.push(Op::Bin(op));
                        ops.push(Op::StoreVar(name.clone()));
                    }
                }
                _ => {
                    compile_update_member(target, ops, loop_ctx, *inc)?;
                }
            }
        }
        // `this` はレキシカルenvの束縛を見る (無ければ globalThis)。
        // コンストラクタ呼出では do_new が env に束縛する。
        Expr::This => ops.push(Op::LoadThis),
        // カンマ演算子: 最後以外は値を捨てて、最後の値を残す。
        Expr::Sequence(items) => {
            for e in &items[..items.len().saturating_sub(1)] {
                compile_expr(e, ops, loop_ctx)?;
                ops.push(Op::Pop);
            }
            if let Some(last) = items.last() {
                compile_expr(last, ops, loop_ctx)?;
            } else {
                ops.push(Op::ConstUndefined);
            }
        }
        Expr::RegExp { pattern, flags } => {
            // RE-2: create RegExp object at runtime
            ops.push(Op::NewRegExp { pattern: pattern.clone(), flags: flags.clone() });
        }
        Expr::Template(parts) => {
            for p in parts {
                match p {
                    crate::ast::TemplatePart::Str(s) => ops.push(Op::ConstString(s.clone())),
                    crate::ast::TemplatePart::Expr(e) => compile_expr(e, ops, loop_ctx)?,
                }
            }
            ops.push(Op::Concat(parts.len()));
        }
        Expr::TaggedTemplate { tag, cooked, raw, substs } => {
            // 評価順: tag → template object → ${...} → 呼出。
            // template object はサイトごとに 1 つに統一される (仕様の同一性要件)。
            // メソッド形式のタグ (`o.tag` 等) は receiver を this に束縛する。
            let is_method = match tag.as_ref() {
                Expr::Member { object, property } => {
                    compile_expr(object, ops, loop_ctx)?;
                    ops.push(Op::GetMethod(property.clone()));
                    true
                }
                Expr::Index { object, index } => {
                    compile_expr(object, ops, loop_ctx)?;
                    compile_expr(index, ops, loop_ctx)?;
                    ops.push(Op::ToPropertyKey);
                    ops.push(Op::GetMethodIndex);
                    true
                }
                other => {
                    compile_expr(other, ops, loop_ctx)?;
                    false
                }
            };
            let site_id = NEXT_TEMPLATE_SITE.with(|c| {
                let id = c.get();
                c.set(id + 1);
                id
            });
            ops.push(Op::TaggedTemplate {
                site_id,
                cooked: cooked.clone(),
                raw: raw.clone(),
            });
            for e in substs {
                compile_expr(e, ops, loop_ctx)?;
            }
            // 第 1 引数 = strings 配列、続けて ${...} の値。
            let nargs = substs.len() + 1;
            if is_method {
                ops.push(Op::CallMethod(nargs));
            } else {
                ops.push(Op::Call(nargs));
            }
        }
    }
    Ok(())
}

//! Type erasure.
//!
//! This is the transform stage of the pipeline. It consumes the AST the parser
//! produced (which faithfully records TypeScript constructs) and produces a
//! JavaScript-level AST:
//!
//! * `interface`, `type` alias and `declare` declarations are dropped,
//! * type annotations, optional markers, definite-assignment `!` and generic
//!   parameter lists are removed,
//! * `expr as T` and postfix `expr!` are unwrapped,
//! * body-less function declarations (overload signatures) are dropped,
//! * type-only imports/exports are removed,
//! * `enum` declarations are **lowered** to the classic emitted form.
//!
//! The enum shape produced here is the long-standing TypeScript emit
//! (documented in the TypeScript handbook); it is implemented independently:
//!
//! ```js
//! var Color;
//! (function (Color) {
//!   Color[Color["Red"] = 0] = "Red";
//! })(Color || (Color = {}));
//! ```
//!
//! Expression rewriting uses an explicit worklist rather than recursion
//! because the parser accepts arbitrarily long *flat* chains
//! (`a + b + c + ...`, `a.b.c...`, `x!!!`, `a = b = c = ...`); a recursive
//! walk would overflow the stack on them. Statement recursion is bounded by
//! the parser's own nesting limit.

use crate::ast::*;
use crate::span::{Pos, Span};

/// Erase all TypeScript-only constructs from `program`.
pub fn erase(program: Program) -> Program {
    Program {
        body: erase_stmts(program.body),
    }
}

fn erase_stmts(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let mut out = Vec::new();
    for s in stmts {
        out.extend(erase_stmt(s));
    }
    out
}

fn erase_stmt(s: Stmt) -> Vec<Stmt> {
    let Stmt { kind, span } = s;
    let kind = match kind {
        StmtKind::Interface { .. } | StmtKind::TypeAlias { .. } => return Vec::new(),
        StmtKind::Enum(e) => {
            if e.declare {
                return Vec::new();
            }
            return lower_enum(&e);
        }
        StmtKind::Func(f) => match erase_fn(f) {
            Some(f) => StmtKind::Func(f),
            None => return Vec::new(),
        },
        StmtKind::Var(v) => {
            if v.declare {
                return Vec::new();
            }
            StmtKind::Var(erase_var(v))
        }
        StmtKind::Expr(e) => StmtKind::Expr(erase_expr(e)),
        StmtKind::Block(b) => StmtKind::Block(erase_stmts(b)),
        StmtKind::If { test, cons, alt } => StmtKind::If {
            test: erase_expr(test),
            cons: Box::new(only(erase_stmt(*cons))),
            alt: alt.map(|s| Box::new(only(erase_stmt(*s)))),
        },
        StmtKind::For {
            init,
            test,
            update,
            body,
        } => StmtKind::For {
            init: init.map(|i| match i {
                ForInit::Var(v) => ForInit::Var(erase_var(v)),
                ForInit::Expr(e) => ForInit::Expr(erase_expr(e)),
            }),
            test: test.map(erase_expr),
            update: update.map(erase_expr),
            body: Box::new(only(erase_stmt(*body))),
        },
        StmtKind::ForIn { left, right, body } => StmtKind::ForIn {
            left: match left {
                ForInit::Var(v) => ForInit::Var(erase_var(v)),
                ForInit::Expr(e) => ForInit::Expr(erase_expr(e)),
            },
            right: erase_expr(right),
            body: Box::new(only(erase_stmt(*body))),
        },
        StmtKind::ForOf { left, right, body } => StmtKind::ForOf {
            left: match left {
                ForInit::Var(v) => ForInit::Var(erase_var(v)),
                ForInit::Expr(e) => ForInit::Expr(erase_expr(e)),
            },
            right: erase_expr(right),
            body: Box::new(only(erase_stmt(*body))),
        },
        StmtKind::While { test, body } => StmtKind::While {
            test: erase_expr(test),
            body: Box::new(only(erase_stmt(*body))),
        },
        StmtKind::DoWhile { body, test } => StmtKind::DoWhile {
            body: Box::new(only(erase_stmt(*body))),
            test: erase_expr(test),
        },
        StmtKind::Return(e) => StmtKind::Return(e.map(erase_expr)),
        StmtKind::Throw(e) => StmtKind::Throw(erase_expr(e)),
        StmtKind::Break(l) => StmtKind::Break(l),
        StmtKind::Continue(l) => StmtKind::Continue(l),
        StmtKind::Empty => StmtKind::Empty,
        StmtKind::Import(imp) => return erase_import(imp, span),
        StmtKind::Export(exp) => return erase_export(exp, span),
    };
    vec![Stmt { kind, span }]
}

/// Keep the first statement of an erased list (single-statement positions).
fn only(mut v: Vec<Stmt>) -> Stmt {
    if v.len() == 1 {
        v.pop().expect("one statement")
    } else {
        Stmt {
            kind: StmtKind::Block(v),
            span: dummy_span(),
        }
    }
}

fn dummy_span() -> Span {
    Span::new(Pos::new(0, 1, 1), Pos::new(0, 1, 1))
}

fn erase_var(v: VarDecl) -> VarDecl {
    VarDecl {
        kind: v.kind,
        declare: false,
        decls: v
            .decls
            .into_iter()
            .map(|d| VarDeclarator {
                name: d.name,
                ty: None,
                definite: false,
                init: d.init.map(erase_expr),
            })
            .collect(),
    }
}

// -------------------------------------------------- iterative expression walk

/// A task in the expression rewriter's worklist.
enum Task {
    /// Erase this expression.
    Eval(Expr),
    /// A leaf expression: its value is already final.
    EvalLeaf(Expr),
    /// An array hole (`[1, , 2]`).
    Hole,
    // Rebuild markers: each pops its operands off `vals`.
    Bin(BinOp),
    Log(LogOp),
    Asg(AssignOp),
    Cond,
    Un(UnOp),
    Upd(UpdateOp, bool),
    Spread,
    Call(bool, usize),
    Member(bool, PropName),
    MemberComputed(bool),
    New(Option<usize>),
    Arr(usize),
    Obj(usize),
    PropKV(PropName),
    PropSh,
    PropSpread,
    PropMethod(PropName),
    PropGet(PropName),
    PropSet(PropName),
    /// Rebuild a function from its erased defaults / expression body.
    Fn(bool, FnSkel),
    /// Wrap a rebuilt function as `Expr::Fn` / `Expr::Arrow`.
    WrapFn(bool),
}

/// The type-free skeleton of a function, used while its expressions are
/// erased on the worklist.
struct FnSkel {
    name: Option<String>,
    /// `(name, rest, has_default)` per parameter, in order.
    params: Vec<(String, bool, bool)>,
    is_async: bool,
    body: FnBodySkel,
}

enum FnBodySkel {
    Block(Vec<Stmt>),
    Expr,
    None,
}

/// A value on the rewriter's stack.
enum V {
    E(Expr),
    Hole,
    P(Prop),
    F(Function),
}

impl V {
    fn e(self) -> Expr {
        match self {
            V::E(e) => e,
            _ => panic!("expected an expression value"),
        }
    }
    fn p(self) -> Prop {
        match self {
            V::P(p) => p,
            _ => panic!("expected a property value"),
        }
    }
    fn f(self) -> Function {
        match self {
            V::F(f) => f,
            _ => panic!("expected a function value"),
        }
    }
}

/// Erase every TypeScript construct from `root`.
fn erase_expr(root: Expr) -> Expr {
    let mut work: Vec<Task> = vec![Task::Eval(root)];
    let mut vals: Vec<V> = Vec::new();
    while let Some(task) = work.pop() {
        match task {
            Task::Eval(e) => eval(e, &mut work),
            Task::EvalLeaf(e) => vals.push(V::E(e)),
            Task::Hole => vals.push(V::Hole),
            Task::Bin(op) => {
                let r = vals.pop().expect("binary rhs").e();
                let l = vals.pop().expect("binary lhs").e();
                vals.push(V::E(Expr::Binary {
                    op,
                    l: Box::new(l),
                    r: Box::new(r),
                }));
            }
            Task::Log(op) => {
                let r = vals.pop().expect("logical rhs").e();
                let l = vals.pop().expect("logical lhs").e();
                vals.push(V::E(Expr::Logical {
                    op,
                    l: Box::new(l),
                    r: Box::new(r),
                }));
            }
            Task::Asg(op) => {
                let r = vals.pop().expect("assign rhs").e();
                let l = vals.pop().expect("assign lhs").e();
                vals.push(V::E(Expr::Assign {
                    op,
                    l: Box::new(l),
                    r: Box::new(r),
                }));
            }
            Task::Cond => {
                let alt = vals.pop().expect("cond alt").e();
                let cons = vals.pop().expect("cond cons").e();
                let test = vals.pop().expect("cond test").e();
                vals.push(V::E(Expr::Cond {
                    test: Box::new(test),
                    cons: Box::new(cons),
                    alt: Box::new(alt),
                }));
            }
            Task::Un(op) => {
                let expr = vals.pop().expect("unary operand").e();
                vals.push(V::E(Expr::Unary {
                    op,
                    expr: Box::new(expr),
                }));
            }
            Task::Upd(op, prefix) => {
                let expr = vals.pop().expect("update operand").e();
                vals.push(V::E(Expr::Update {
                    op,
                    prefix,
                    expr: Box::new(expr),
                }));
            }
            Task::Spread => {
                let inner = vals.pop().expect("spread operand").e();
                vals.push(V::E(Expr::Spread(Box::new(inner))));
            }
            Task::Call(optional, n) => {
                let mut args = Vec::with_capacity(n);
                for _ in 0..n {
                    args.push(vals.pop().expect("call arg").e());
                }
                args.reverse();
                let callee = vals.pop().expect("call callee").e();
                vals.push(V::E(Expr::Call {
                    callee: Box::new(callee),
                    args,
                    optional,
                }));
            }
            Task::Member(optional, prop) => {
                let obj = vals.pop().expect("member object").e();
                vals.push(V::E(Expr::Member {
                    obj: Box::new(obj),
                    prop,
                    computed: false,
                    optional,
                }));
            }
            Task::MemberComputed(optional) => {
                let idx = vals.pop().expect("member index").e();
                let obj = vals.pop().expect("member object").e();
                vals.push(V::E(Expr::Member {
                    obj: Box::new(obj),
                    prop: PropName::Computed(Box::new(idx)),
                    computed: true,
                    optional,
                }));
            }
            Task::New(n) => {
                let args = match n {
                    Some(0) => Some(Vec::new()),
                    None => None,
                    Some(n) => {
                        let mut args = Vec::with_capacity(n);
                        for _ in 0..n {
                            args.push(vals.pop().expect("new arg").e());
                        }
                        args.reverse();
                        Some(args)
                    }
                };
                let callee = vals.pop().expect("new callee").e();
                vals.push(V::E(Expr::New {
                    callee: Box::new(callee),
                    args,
                }));
            }
            Task::Arr(n) => {
                let mut items: Vec<Option<Expr>> = Vec::with_capacity(n);
                for _ in 0..n {
                    match vals.pop().expect("array item") {
                        V::Hole => items.push(None),
                        v => items.push(Some(v.e())),
                    }
                }
                items.reverse();
                vals.push(V::E(Expr::Array(items)));
            }
            Task::Obj(n) => {
                let mut props = Vec::with_capacity(n);
                for _ in 0..n {
                    props.push(vals.pop().expect("object prop").p());
                }
                props.reverse();
                vals.push(V::E(Expr::Object(props)));
            }
            Task::PropKV(key) => {
                let value = vals.pop().expect("prop value").e();
                vals.push(V::P(Prop::KeyValue { key, value }));
            }
            Task::PropSh => {
                let e = vals.pop().expect("shorthand value").e();
                vals.push(V::P(Prop::Shorthand(e)));
            }
            Task::PropSpread => {
                let e = vals.pop().expect("spread operand").e();
                vals.push(V::P(Prop::Spread(e)));
            }
            Task::PropMethod(key) => {
                let func = vals.pop().expect("method func").f();
                vals.push(V::P(Prop::Method { key, func }));
            }
            Task::PropGet(key) => {
                let func = vals.pop().expect("getter func").f();
                vals.push(V::P(Prop::Get { key, func }));
            }
            Task::PropSet(key) => {
                let func = vals.pop().expect("setter func").f();
                vals.push(V::P(Prop::Set { key, func }));
            }
            Task::Fn(_is_arrow, skel) => {
                let body = match skel.body {
                    FnBodySkel::Expr => FunctionBody::Expr(Box::new(
                        vals.pop().expect("arrow body expr").e(),
                    )),
                    FnBodySkel::Block(b) => FunctionBody::Block(erase_stmts(b)),
                    FnBodySkel::None => FunctionBody::None,
                };
                let mut params = Vec::with_capacity(skel.params.len());
                for (name, rest, has_default) in skel.params {
                    let default = if has_default {
                        Some(vals.pop().expect("param default").e())
                    } else {
                        None
                    };
                    params.push(Param {
                        name,
                        ty: None,
                        optional: false,
                        rest,
                        default,
                    });
                }
                vals.push(V::F(Function {
                    name: skel.name,
                    params,
                    type_params: Vec::new(),
                    ret: None,
                    body,
                    is_async: skel.is_async,
                    span: dummy_span(),
                }));
            }
            Task::WrapFn(is_arrow) => {
                let f = vals.pop().expect("function").f();
                vals.push(V::E(if is_arrow {
                    Expr::Arrow(f)
                } else {
                    Expr::Fn(f)
                }));
            }
        }
    }
    vals.pop().expect("one expression").e()
}

/// Push the tasks that erase `e`'s children (leaves push their value).
fn eval(e: Expr, work: &mut Vec<Task>) {
    match e {
        Expr::Ident(_)
        | Expr::Num(_)
        | Expr::Str(_)
        | Expr::Bool(_)
        | Expr::Null
        | Expr::This => {
            // Leaves keep their value: push it back as a completed value by
            // wrapping in a marker-free path — use a Hole-free direct push via
            // a dedicated task below.
            work.push(Task::EvalLeaf(e));
        }
        Expr::As(inner, _) | Expr::NonNull(inner) => work.push(Task::Eval(*inner)),
        Expr::Spread(inner) => {
            work.push(Task::Spread);
            work.push(Task::Eval(*inner));
        }
        Expr::Unary { op, expr } => {
            work.push(Task::Un(op));
            work.push(Task::Eval(*expr));
        }
        Expr::Update { op, prefix, expr } => {
            work.push(Task::Upd(op, prefix));
            work.push(Task::Eval(*expr));
        }
        Expr::Binary { op, l, r } => {
            work.push(Task::Bin(op));
            work.push(Task::Eval(*r));
            work.push(Task::Eval(*l));
        }
        Expr::Logical { op, l, r } => {
            work.push(Task::Log(op));
            work.push(Task::Eval(*r));
            work.push(Task::Eval(*l));
        }
        Expr::Assign { op, l, r } => {
            work.push(Task::Asg(op));
            work.push(Task::Eval(*r));
            work.push(Task::Eval(*l));
        }
        Expr::Cond { test, cons, alt } => {
            work.push(Task::Cond);
            work.push(Task::Eval(*alt));
            work.push(Task::Eval(*cons));
            work.push(Task::Eval(*test));
        }
        Expr::Call {
            callee,
            args,
            optional,
        } => {
            work.push(Task::Call(optional, args.len()));
            for a in args.into_iter().rev() {
                work.push(Task::Eval(a));
            }
            work.push(Task::Eval(*callee));
        }
        Expr::Member {
            obj,
            prop: PropName::Computed(idx),
            optional,
            ..
        } => {
            work.push(Task::MemberComputed(optional));
            work.push(Task::Eval(*idx));
            work.push(Task::Eval(*obj));
        }
        Expr::Member {
            obj,
            prop,
            optional,
            ..
        } => {
            work.push(Task::Member(optional, prop));
            work.push(Task::Eval(*obj));
        }
        Expr::New { callee, args } => {
            let n = args.as_ref().map(|a| a.len());
            work.push(Task::New(n));
            if let Some(args) = args {
                for a in args.into_iter().rev() {
                    work.push(Task::Eval(a));
                }
            }
            work.push(Task::Eval(*callee));
        }
        Expr::Array(items) => {
            work.push(Task::Arr(items.len()));
            for item in items.into_iter().rev() {
                match item {
                    Some(e) => work.push(Task::Eval(e)),
                    None => work.push(Task::Hole),
                }
            }
        }
        Expr::Object(props) => {
            work.push(Task::Obj(props.len()));
            for p in props.into_iter().rev() {
                eval_prop(p, work);
            }
        }
        Expr::Fn(f) => eval_fn(f, false, true, work),
        Expr::Arrow(f) => eval_fn(f, true, true, work),
    }
}

/// Push the tasks for one object-literal property.
fn eval_prop(p: Prop, work: &mut Vec<Task>) {
    match p {
        Prop::KeyValue { key, value } => {
            work.push(Task::PropKV(key));
            work.push(Task::Eval(value));
        }
        Prop::Shorthand(e) => {
            work.push(Task::PropSh);
            work.push(Task::Eval(e));
        }
        Prop::Spread(e) => {
            work.push(Task::PropSpread);
            work.push(Task::Eval(e));
        }
        Prop::Method { key, func } => {
            work.push(Task::PropMethod(key));
            eval_fn(func, false, false, work);
        }
        Prop::Get { key, func } => {
            work.push(Task::PropGet(key));
            eval_fn(func, false, false, work);
        }
        Prop::Set { key, func } => {
            work.push(Task::PropSet(key));
            eval_fn(func, false, false, work);
        }
    }
}

/// Push the tasks for a function: erased defaults (and expression body) are
/// evaluated on the worklist; `wrap` emits the `Expr::Fn`/`Expr::Arrow`
/// wrapper (false for methods/accessors, whose rebuild expects a `V::F`).
fn eval_fn(f: Function, is_arrow: bool, wrap: bool, work: &mut Vec<Task>) {
    let Function {
        name,
        params,
        body,
        is_async,
        ..
    } = f;
    let (body_skel, body_expr) = match body {
        FunctionBody::Expr(e) => (FnBodySkel::Expr, Some(*e)),
        FunctionBody::Block(b) => (FnBodySkel::Block(b), None),
        FunctionBody::None => (FnBodySkel::None, None),
    };
    let param_skel: Vec<(String, bool, bool)> = params
        .iter()
        .map(|p| (p.name.clone(), p.rest, p.default.is_some()))
        .collect();
    let defaults: Vec<Expr> = params
        .into_iter()
        .filter_map(|p| p.default)
        .collect();
    if wrap {
        work.push(Task::WrapFn(is_arrow));
    }
    work.push(Task::Fn(
        is_arrow,
        FnSkel {
            name,
            params: param_skel,
            is_async,
            body: body_skel,
        },
    ));
    if let Some(e) = body_expr {
        work.push(Task::Eval(e));
    }
    for d in defaults.into_iter().rev() {
        work.push(Task::Eval(d));
    }
}

fn erase_fn(f: Function) -> Option<Function> {
    if matches!(f.body, FunctionBody::None) {
        // Overload signature / declaration without a body: nothing to emit.
        return None;
    }
    let params = f
        .params
        .into_iter()
        .map(|p| Param {
            name: p.name,
            ty: None,
            optional: false,
            rest: p.rest,
            default: p.default.map(erase_expr),
        })
        .collect();
    let body = match f.body {
        FunctionBody::Expr(e) => FunctionBody::Expr(Box::new(erase_expr(*e))),
        FunctionBody::Block(b) => FunctionBody::Block(erase_stmts(b)),
        FunctionBody::None => FunctionBody::None,
    };
    Some(Function {
        name: f.name,
        params,
        type_params: Vec::new(),
        ret: None,
        body,
        is_async: f.is_async,
        span: f.span,
    })
}

// -------------------------------------------------------- import / export

fn erase_import(imp: ImportDecl, span: Span) -> Vec<Stmt> {
    let kind = match imp {
        ImportDecl::SideEffect { src } => ImportDecl::SideEffect { src },
        ImportDecl::Default {
            local,
            mut named,
            namespace,
            src,
            type_only,
        } => {
            if type_only {
                return Vec::new();
            }
            named.retain(|s| !s.type_only);
            ImportDecl::Default {
                local,
                named,
                namespace,
                src,
                type_only,
            }
        }
        ImportDecl::Named {
            specifiers,
            src,
            type_only,
        } => {
            if type_only {
                return Vec::new();
            }
            let specifiers: Vec<ImportSpec> =
                specifiers.into_iter().filter(|s| !s.type_only).collect();
            if specifiers.is_empty() {
                return Vec::new();
            }
            ImportDecl::Named {
                specifiers,
                src,
                type_only,
            }
        }
        ImportDecl::Namespace { local, src } => ImportDecl::Namespace { local, src },
    };
    vec![Stmt {
        kind: StmtKind::Import(kind),
        span,
    }]
}

fn erase_export(exp: ExportDecl, span: Span) -> Vec<Stmt> {
    let kind = match exp.kind {
        ExportKind::Named { specifiers, src } => {
            let specifiers: Vec<ExportSpec> =
                specifiers.into_iter().filter(|s| !s.type_only).collect();
            if specifiers.is_empty() {
                return Vec::new();
            }
            ExportKind::Named { specifiers, src }
        }
        ExportKind::All { exported, src } => ExportKind::All { exported, src },
        ExportKind::Default(e) => ExportKind::Default(erase_expr(e)),
        ExportKind::Decl(inner) => {
            let erased = erase_stmts(inner);
            if erased.is_empty() {
                return Vec::new();
            }
            ExportKind::Decl(erased)
        }
    };
    vec![Stmt {
        kind: StmtKind::Export(ExportDecl { kind }),
        span,
    }]
}

// ------------------------------------------------------------ enum lowering

/// `enum E { A, B = 2, C = "c" }` →
///
/// ```js
/// var E;
/// (function (E) {
///   E[E["A"] = 0] = "A";
///   E[E["B"] = 2] = "B";
///   E["C"] = "c";
/// })(E || (E = {}));
/// ```
pub fn lower_enum(e: &EnumDecl) -> Vec<Stmt> {
    let name = e.name.clone();
    let mut body: Vec<Stmt> = Vec::new();

    for (idx, m) in e.members.iter().enumerate() {
        let member_name = match &m.name {
            PropName::Ident(s) | PropName::Str(s) => s.clone(),
            PropName::Num(n) => n.clone(),
            PropName::Computed(_) => continue,
        };
        match &m.init {
            // String-valued member: no reverse mapping is emitted.
            Some(Expr::Str(s)) => body.push(member_stmt(&name, &member_name, Expr::Str(s.clone()))),
            Some(init) => body.push(reverse_mapped_member(&name, &member_name, init.clone())),
            // Auto-numbered: positional numbering (see SPEC.md "Limitations").
            None => body.push(reverse_mapped_member(
                &name,
                &member_name,
                Expr::Num(idx.to_string()),
            )),
        }
    }

    let var_stmt = Stmt {
        kind: StmtKind::Var(VarDecl {
            kind: VarKind::Var,
            declare: false,
            decls: vec![VarDeclarator {
                name: name.clone(),
                ty: None,
                definite: false,
                init: None,
            }],
        }),
        span: e.span,
    };

    let iife = Expr::Call {
        callee: Box::new(Expr::Fn(Function {
            name: None,
            params: vec![Param {
                name: name.clone(),
                ty: None,
                optional: false,
                rest: false,
                default: None,
            }],
            type_params: Vec::new(),
            ret: None,
            body: FunctionBody::Block(body),
            is_async: false,
            span: e.span,
        })),
        args: vec![Expr::Logical {
            op: LogOp::Or,
            l: Box::new(Expr::Ident(name.clone())),
            r: Box::new(Expr::Assign {
                op: AssignOp::Assign,
                l: Box::new(Expr::Ident(name.clone())),
                r: Box::new(Expr::Object(Vec::new())),
            }),
        }],
        optional: false,
    };

    vec![
        var_stmt,
        Stmt {
            kind: StmtKind::Expr(iife),
            span: e.span,
        },
    ]
}

/// `E["A"] = "a";` (string-valued member).
fn member_stmt(name: &str, member: &str, value: Expr) -> Stmt {
    Stmt {
        kind: StmtKind::Expr(Expr::Assign {
            op: AssignOp::Assign,
            l: Box::new(Expr::Member {
                obj: Box::new(Expr::Ident(name.to_string())),
                prop: PropName::Str(member.to_string()),
                computed: false,
                optional: false,
            }),
            r: Box::new(value),
        }),
        span: dummy_span(),
    }
}

/// `E[E["A"] = 0] = "A";` (numeric-valued member, with reverse mapping).
fn reverse_mapped_member(name: &str, member: &str, value: Expr) -> Stmt {
    let inner = Expr::Assign {
        op: AssignOp::Assign,
        l: Box::new(Expr::Member {
            obj: Box::new(Expr::Ident(name.to_string())),
            prop: PropName::Str(member.to_string()),
            computed: false,
            optional: false,
        }),
        r: Box::new(value),
    };
    Stmt {
        kind: StmtKind::Expr(Expr::Assign {
            op: AssignOp::Assign,
            l: Box::new(Expr::Member {
                obj: Box::new(Expr::Ident(name.to_string())),
                prop: PropName::Computed(Box::new(inner)),
                computed: true,
                optional: false,
            }),
            r: Box::new(Expr::Str(member.to_string())),
        }),
        span: dummy_span(),
    }
}

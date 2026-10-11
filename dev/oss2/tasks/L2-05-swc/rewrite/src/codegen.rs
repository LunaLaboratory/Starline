//! Naive JavaScript code generator.
//!
//! The printer is intentionally simple (see SPEC.md for the exact policy):
//!
//! * two-space indentation, one statement per line, bodies always multiline,
//! * every statement that needs one ends with `;`; block-bodied statements do
//!   not get a trailing `;` after the closing brace,
//! * no comment or blank-line preservation,
//! * no source maps,
//! * parentheses are emitted **only** where precedence requires them, so the
//!   output re-parses to the same AST (this is what the round-trip tests
//!   check).
//!
//! Type information is ignored by the printer: type erasure is the
//! transform's job, and the printer never looks at `ty` fields, so calling it
//! on an untransformed AST silently drops annotations instead of emitting
//! invalid JavaScript.

use crate::ast::*;

/// Expression precedences used for parenthesisation (higher binds tighter).
mod prec {
    pub const ASSIGN: u8 = 1;
    pub const COND: u8 = 2;
    pub const NULLISH: u8 = 3;
    pub const OR: u8 = 4;
    pub const AND: u8 = 5;
    pub const BOR: u8 = 6;
    pub const BXOR: u8 = 7;
    pub const BAND: u8 = 8;
    pub const EQ: u8 = 9;
    pub const REL: u8 = 10;
    pub const SHIFT: u8 = 11;
    pub const ADD: u8 = 12;
    pub const MUL: u8 = 13;
    pub const EXP: u8 = 14;
    pub const UNARY: u8 = 15;
    pub const POSTFIX: u8 = 16;
    pub const PRIMARY: u8 = 20;
}

/// Printer options.
#[derive(Clone, Debug)]
pub struct CodegenOptions {
    /// Spaces per indentation level (SPEC default: 2).
    pub indent_width: usize,
}

impl Default for CodegenOptions {
    fn default() -> Self {
        CodegenOptions { indent_width: 2 }
    }
}

/// Print `program` as JavaScript source (always ending in `\n` when non-empty).
pub fn emit(program: &Program) -> String {
    emit_with(program, &CodegenOptions::default())
}

/// Like [`emit`] with explicit options.
pub fn emit_with(program: &Program, opts: &CodegenOptions) -> String {
    let mut cg = Codegen {
        out: String::new(),
        level: 0,
        opts: opts.clone(),
    };
    for stmt in &program.body {
        cg.stmt(stmt);
    }
    if !cg.out.is_empty() && !cg.out.ends_with('\n') {
        cg.out.push('\n');
    }
    cg.out
}

struct Codegen {
    out: String,
    level: usize,
    opts: CodegenOptions,
}

impl Codegen {
    fn indent(&mut self) {
        for _ in 0..self.level * self.opts.indent_width {
            self.out.push(' ');
        }
    }

    fn newline(&mut self) {
        self.out.push('\n');
    }

    // ------------------------------------------------------------ statements

    fn stmt(&mut self, s: &Stmt) {
        self.indent();
        self.stmt_body(s);
        if !self.out.ends_with('\n') {
            self.newline();
        }
    }

    /// The statement without leading indent / trailing newline.
    fn stmt_body(&mut self, s: &Stmt) {
        match &s.kind {
            StmtKind::Expr(e) => {
                if matches!(e, Expr::Object(_)) {
                    // `{a: 1}` as a statement is a block; parenthesise it.
                    self.out.push('(');
                    self.expr(e, prec::ASSIGN);
                    self.out.push(')');
                } else {
                    self.expr(e, prec::ASSIGN);
                }
                self.out.push(';');
            }
            StmtKind::Var(v) => {
                self.out.push_str(v.kind.keyword());
                self.out.push(' ');
                for (i, d) in v.decls.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push_str(&d.name);
                    if let Some(init) = &d.init {
                        self.out.push_str(" = ");
                        self.expr(init, prec::ASSIGN);
                    }
                }
                self.out.push(';');
            }
            StmtKind::Func(f) => {
                if matches!(f.body, FunctionBody::None) {
                    // Overload signature: nothing to emit (mirrors transform).
                    return;
                }
                self.function(f, "function");
            }
            StmtKind::If { test, cons, alt } => {
                self.if_stmt(test, cons, alt.as_deref());
            }
            StmtKind::For {
                init,
                test,
                update,
                body,
            } => {
                self.out.push_str("for (");
                match init {
                    Some(ForInit::Var(v)) => {
                        self.out.push_str(v.kind.keyword());
                        self.out.push(' ');
                        for (i, d) in v.decls.iter().enumerate() {
                            if i > 0 {
                                self.out.push_str(", ");
                            }
                            self.out.push_str(&d.name);
                            if let Some(init) = &d.init {
                                self.out.push_str(" = ");
                                self.expr(init, prec::ASSIGN);
                            }
                        }
                    }
                    Some(ForInit::Expr(e)) => self.expr(e, prec::ASSIGN),
                    None => {}
                }
                self.out.push_str("; ");
                if let Some(t) = test {
                    self.expr(t, prec::ASSIGN);
                }
                self.out.push_str("; ");
                if let Some(u) = update {
                    self.expr(u, prec::ASSIGN);
                }
                self.out.push_str(") ");
                self.branch(body);
            }
            StmtKind::ForIn { left, right, body } => {
                self.out.push_str("for (");
                self.for_head(left);
                self.out.push_str(" in ");
                self.expr(right, prec::ASSIGN);
                self.out.push_str(") ");
                self.branch(body);
            }
            StmtKind::ForOf { left, right, body } => {
                self.out.push_str("for (");
                self.for_head(left);
                self.out.push_str(" of ");
                self.expr(right, prec::ASSIGN);
                self.out.push_str(") ");
                self.branch(body);
            }
            StmtKind::While { test, body } => {
                self.out.push_str("while (");
                self.expr(test, prec::ASSIGN);
                self.out.push_str(") ");
                self.branch(body);
            }
            StmtKind::DoWhile { body, test } => {
                self.out.push_str("do ");
                self.branch(body);
                self.out.push_str(" while (");
                self.expr(test, prec::ASSIGN);
                self.out.push_str(");");
            }
            StmtKind::Block(b) => self.block(b),
            StmtKind::Return(e) => {
                self.out.push_str("return");
                if let Some(e) = e {
                    self.out.push(' ');
                    self.expr(e, prec::ASSIGN);
                }
                self.out.push(';');
            }
            StmtKind::Throw(e) => {
                self.out.push_str("throw ");
                self.expr(e, prec::ASSIGN);
                self.out.push(';');
            }
            StmtKind::Break(l) => {
                self.out.push_str("break");
                if let Some(l) = l {
                    self.out.push(' ');
                    self.out.push_str(l);
                }
                self.out.push(';');
            }
            StmtKind::Continue(l) => {
                self.out.push_str("continue");
                if let Some(l) = l {
                    self.out.push(' ');
                    self.out.push_str(l);
                }
                self.out.push(';');
            }
            StmtKind::Empty => self.out.push(';'),
            // Type-only declarations: no JavaScript form, emit nothing.
            StmtKind::Interface { .. } | StmtKind::TypeAlias { .. } => {}
            StmtKind::Enum(e) => {
                let lowered = crate::transform::lower_enum(e);
                for s in &lowered {
                    self.stmt(s);
                }
                // `stmt` above already ended with a newline.
                self.out.pop();
            }
            StmtKind::Import(imp) => self.import(imp),
            StmtKind::Export(exp) => self.export(exp),
        }
    }

    fn for_head(&mut self, head: &ForInit) {
        match head {
            ForInit::Var(v) => {
                self.out.push_str(v.kind.keyword());
                self.out.push(' ');
                for (i, d) in v.decls.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push_str(&d.name);
                    if let Some(init) = &d.init {
                        self.out.push_str(" = ");
                        self.expr(init, prec::ASSIGN);
                    }
                }
            }
            ForInit::Expr(e) => self.expr(e, prec::ASSIGN),
        }
    }

    /// Print the body of `if`/`for`/`while` in-line (after the `)`).
    fn branch(&mut self, s: &Stmt) {
        match &s.kind {
            StmtKind::Block(b) => self.block(b),
            StmtKind::If { test, cons, alt } => self.if_stmt(test, cons, alt.as_deref()),
            _ => {
                // Drop the separator space emitted before the body; the body
                // goes on its own line instead.
                if self.out.ends_with(' ') {
                    self.out.pop();
                }
                self.newline();
                self.level += 1;
                self.stmt(s);
                self.level -= 1;
            }
        }
    }

    fn if_stmt(&mut self, test: &Expr, cons: &Stmt, alt: Option<&Stmt>) {
        self.out.push_str("if (");
        self.expr(test, prec::ASSIGN);
        self.out.push_str(") ");
        self.branch(cons);
        if let Some(alt) = alt {
            // After a non-block body the output already ends with a newline,
            // so `else` starts its own line without an extra space.
            if self.out.ends_with('\n') {
                self.out.push_str("else ");
            } else {
                self.out.push_str(" else ");
            }
            self.branch(alt);
        }
    }

    fn block(&mut self, stmts: &[Stmt]) {
        if stmts.is_empty() {
            self.out.push_str("{}");
            return;
        }
        self.out.push_str("{\n");
        self.level += 1;
        for s in stmts {
            self.stmt(s);
        }
        self.level -= 1;
        self.indent();
        self.out.push('}');
    }

    fn function(&mut self, f: &Function, keyword: &str) {
        if matches!(f.body, FunctionBody::None) {
            return;
        }
        if f.is_async {
            self.out.push_str("async ");
        }
        self.out.push_str(keyword);
        if let Some(name) = &f.name {
            self.out.push(' ');
            self.out.push_str(name);
        } else {
            self.out.push(' ');
        }
        self.out.push('(');
        self.params(&f.params);
        self.out.push(')');
        self.out.push(' ');
        match &f.body {
            FunctionBody::Block(b) => self.block(b),
            FunctionBody::Expr(e) => {
                self.out.push_str("=> ");
                if matches!(**e, Expr::Object(_)) {
                    self.out.push('(');
                    self.expr(e, prec::ASSIGN);
                    self.out.push(')');
                } else {
                    self.expr(e, prec::ASSIGN);
                }
            }
            FunctionBody::None => self.out.push_str("{}"),
        }
    }

    fn params(&mut self, params: &[Param]) {
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            if p.rest {
                self.out.push_str("...");
            }
            self.out.push_str(&p.name);
            if let Some(d) = &p.default {
                self.out.push_str(" = ");
                self.expr(d, prec::ASSIGN);
            }
        }
    }

    fn arrow(&mut self, f: &Function) {
        if matches!(f.body, FunctionBody::None) {
            return;
        }
        if f.is_async {
            self.out.push_str("async ");
        }
        self.out.push('(');
        self.params(&f.params);
        self.out.push_str(") =>");
        match &f.body {
            FunctionBody::Block(b) => {
                self.out.push(' ');
                self.block(b);
            }
            FunctionBody::Expr(e) => {
                self.out.push(' ');
                if matches!(**e, Expr::Object(_)) {
                    self.out.push('(');
                    self.expr(e, prec::ASSIGN);
                    self.out.push(')');
                } else {
                    self.expr(e, prec::ASSIGN);
                }
            }
            FunctionBody::None => self.out.push_str(" {}"),
        }
    }

    fn import(&mut self, decl: &ImportDecl) {
        match decl {
            ImportDecl::SideEffect { src } => {
                self.out.push_str("import ");
                self.string(src);
                self.out.push(';');
            }
            ImportDecl::Default {
                local,
                named,
                namespace,
                src,
                ..
            } => {
                self.out.push_str("import ");
                self.out.push_str(local);
                if let Some(ns) = namespace {
                    self.out.push_str(", * as ");
                    self.out.push_str(ns);
                } else if !named.is_empty() {
                    self.out.push_str(", ");
                    self.import_specifiers(named);
                }
                self.out.push_str(" from ");
                self.string(src);
                self.out.push(';');
            }
            ImportDecl::Namespace { local, src } => {
                self.out.push_str("import * as ");
                self.out.push_str(local);
                self.out.push_str(" from ");
                self.string(src);
                self.out.push(';');
            }
            ImportDecl::Named { specifiers, src, .. } => {
                self.out.push_str("import ");
                self.import_specifiers(specifiers);
                self.out.push_str(" from ");
                self.string(src);
                self.out.push(';');
            }
        }
    }

    fn import_specifiers(&mut self, specs: &[ImportSpec]) {
        self.out.push_str("{ ");
        for (i, s) in specs.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(&s.imported);
            if s.imported != s.local {
                self.out.push_str(" as ");
                self.out.push_str(&s.local);
            }
        }
        self.out.push_str(" }");
    }

    fn export(&mut self, decl: &ExportDecl) {
        match &decl.kind {
            ExportKind::Named { specifiers, src } => {
                self.out.push_str("export { ");
                for (i, s) in specifiers.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.out.push_str(&s.local);
                    if let Some(exported) = &s.exported {
                        self.out.push_str(" as ");
                        self.out.push_str(exported);
                    }
                }
                self.out.push_str(" }");
                if let Some(src) = src {
                    self.out.push_str(" from ");
                    self.string(src);
                }
                self.out.push(';');
            }
            ExportKind::All { exported, src } => {
                self.out.push_str("export *");
                if let Some(name) = exported {
                    self.out.push_str(" as ");
                    self.out.push_str(name);
                }
                self.out.push_str(" from ");
                self.string(src);
                self.out.push(';');
            }
            ExportKind::Default(e) => {
                self.out.push_str("export default ");
                if matches!(e, Expr::Fn(_)) {
                    // A default-exported function declaration takes no `;`.
                    self.expr(e, prec::ASSIGN);
                } else {
                    self.expr(e, prec::ASSIGN);
                    self.out.push(';');
                }
            }
            ExportKind::Decl(stmts) => {
                self.out.push_str("export ");
                for (i, s) in stmts.iter().enumerate() {
                    if i > 0 {
                        self.newline();
                        self.indent();
                    }
                    self.stmt_body(s);
                }
            }
        }
    }

    // ----------------------------------------------------------- expressions

    /// Iterative expression printer.
    ///
    /// Expressions are printed with an explicit task stack instead of
    /// recursion: the parser accepts arbitrarily long *flat* chains
    /// (`a + b + c + ...`, `a.b.c...`, `x!!!`), and a recursive printer would
    /// overflow the stack on them. Parentheses are decided per node from the
    /// precedence table, so the output always re-parses to the same AST.
    fn expr(&mut self, e: &Expr, min_prec: u8) {
        let mut stack: Vec<PTask> = vec![PTask::E(e, min_prec)];
        while let Some(task) = stack.pop() {
            match task {
                PTask::Txt(s) => self.out.push_str(s),
                PTask::Owned(s) => self.out.push_str(&s),
                PTask::Ch(c) => self.out.push(c),
                PTask::PrintFn(f, kw) => {
                    if kw == "arrow" {
                        self.arrow(f);
                    } else {
                        self.function(f, kw);
                    }
                }
                PTask::PrintObject(props) => self.object(props),
                PTask::E(e, min) => {
                    let p = self.prec_of(e);
                    let paren = p < min;
                    if paren {
                        stack.push(PTask::Ch(')'));
                    }
                    self.push_body(e, &mut stack, p);
                    if paren {
                        stack.push(PTask::Ch('('));
                    }
                }
            }
        }
    }

    /// Push the tasks that print `e`'s body, in reverse emission order.
    fn push_body<'a>(&self, e: &'a Expr, stack: &mut Vec<PTask<'a>>, p: u8) {
        use prec::*;
        match e {
            Expr::Ident(s) => stack.push(PTask::Owned(s.clone())),
            Expr::Num(s) => stack.push(PTask::Owned(s.clone())),
            Expr::Str(s) => stack.push(PTask::Owned(quote(s))),
            Expr::Bool(b) => stack.push(PTask::Txt(if *b { "true" } else { "false" })),
            Expr::Null => stack.push(PTask::Txt("null")),
            Expr::This => stack.push(PTask::Txt("this")),
            Expr::Array(items) => {
                stack.push(PTask::Ch(']'));
                for i in (0..items.len()).rev() {
                    if let Some(item) = &items[i] {
                        stack.push(PTask::E(item, ASSIGN));
                    }
                    if i > 0 {
                        stack.push(PTask::Txt(", "));
                    }
                }
                stack.push(PTask::Ch('['));
            }
            Expr::Object(props) => {
                // Multiline objects (methods/accessors) print directly; the
                // recursion inside `object` is bounded by AST nesting.
                if props.iter().any(|p| {
                    matches!(
                        p,
                        Prop::Method { .. } | Prop::Get { .. } | Prop::Set { .. }
                    )
                }) && !props.is_empty()
                {
                    // Printed by the caller loop below via a marker task.
                    stack.push(PTask::PrintObject(props));
                } else if props.is_empty() {
                    stack.push(PTask::Txt("{}"));
                } else {
                    stack.push(PTask::Txt(" }"));
                    for (i, p) in props.iter().enumerate().rev() {
                        self.push_prop_task(p, stack);
                        if i > 0 {
                            stack.push(PTask::Txt(", "));
                        }
                    }
                    stack.push(PTask::Txt("{ "));
                }
            }
            Expr::Fn(f) => stack.push(PTask::PrintFn(f, "function")),
            Expr::Arrow(f) => stack.push(PTask::PrintFn(f, "arrow")),
            Expr::Spread(inner) => {
                stack.push(PTask::E(inner, ASSIGN));
                stack.push(PTask::Txt("..."));
            }
            Expr::Unary { op, expr } => {
                stack.push(PTask::E(expr, UNARY + 1));
                if self.unop_is_word(op) {
                    stack.push(PTask::Txt(" "));
                }
                stack.push(PTask::Txt(self.unop(op)));
            }
            Expr::Update { op, prefix, expr } => {
                if *prefix {
                    stack.push(PTask::E(expr, UNARY));
                    stack.push(PTask::Txt(self.updateop(op)));
                } else {
                    stack.push(PTask::Txt(self.updateop(op)));
                    stack.push(PTask::E(expr, POSTFIX));
                }
            }
            Expr::Binary { op, l, r } => {
                let bp = self.binprec(op);
                let (lp, rp) = if matches!(op, BinOp::Pow) {
                    (bp + 1, bp)
                } else {
                    (bp, bp + 1)
                };
                stack.push(PTask::E(r, rp));
                stack.push(PTask::Owned(format!(" {} ", self.binop(op))));
                stack.push(PTask::E(l, lp));
            }
            Expr::Logical { op, l, r } => {
                let lp_ = self.logprec(op);
                stack.push(PTask::E(r, lp_ + 1));
                stack.push(PTask::Owned(format!(" {} ", self.logop(op))));
                stack.push(PTask::E(l, lp_));
            }
            Expr::Assign { op, l, r } => {
                stack.push(PTask::E(r, ASSIGN));
                stack.push(PTask::Owned(format!(" {} ", self.assignop(op))));
                stack.push(PTask::E(l, ASSIGN + 1));
            }
            Expr::Cond { test, cons, alt } => {
                stack.push(PTask::E(alt, COND));
                stack.push(PTask::Txt(" : "));
                stack.push(PTask::E(cons, COND));
                stack.push(PTask::Txt(" ? "));
                stack.push(PTask::E(test, COND + 1));
            }
            Expr::Call {
                callee,
                args,
                optional,
            } => {
                stack.push(PTask::Ch(')'));
                for (i, a) in args.iter().enumerate().rev() {
                    stack.push(PTask::E(a, ASSIGN));
                    if i > 0 {
                        stack.push(PTask::Txt(", "));
                    }
                }
                stack.push(PTask::Ch('('));
                if *optional {
                    stack.push(PTask::Txt("?."));
                }
                stack.push(PTask::E(callee, POSTFIX));
            }
            Expr::Member {
                obj,
                prop,
                computed,
                optional,
            } => {
                if *computed {
                    stack.push(PTask::Ch(']'));
                    if let PropName::Computed(idx) = prop {
                        stack.push(PTask::E(idx, ASSIGN));
                    }
                    stack.push(PTask::Ch('['));
                    if *optional {
                        stack.push(PTask::Txt("?."));
                    }
                } else {
                    match prop {
                        PropName::Ident(s) => {
                            stack.push(PTask::Owned(format!(".{}", s)));
                            if *optional {
                                stack.push(PTask::Txt("?"));
                            }
                        }
                        PropName::Str(s) => {
                            stack.push(PTask::Ch(']'));
                            stack.push(PTask::Owned(quote(s)));
                            stack.push(PTask::Ch('['));
                            if *optional {
                                stack.push(PTask::Txt("?."));
                            }
                        }
                        PropName::Num(n) => {
                            stack.push(PTask::Ch(']'));
                            stack.push(PTask::Owned(n.clone()));
                            stack.push(PTask::Ch('['));
                            if *optional {
                                stack.push(PTask::Txt("?."));
                            }
                        }
                        PropName::Computed(_) => unreachable!(),
                    }
                }
                stack.push(PTask::E(obj, POSTFIX));
            }
            Expr::New { callee, args } => {
                if let Some(args) = args {
                    stack.push(PTask::Ch(')'));
                    for (i, a) in args.iter().enumerate().rev() {
                        stack.push(PTask::E(a, ASSIGN));
                        if i > 0 {
                            stack.push(PTask::Txt(", "));
                        }
                    }
                    stack.push(PTask::Ch('('));
                }
                stack.push(PTask::E(callee, UNARY));
                stack.push(PTask::Txt("new "));
            }
            // Should have been erased; print the operand (best effort).
            Expr::NonNull(inner) => stack.push(PTask::E(inner, UNARY)),
            Expr::As(inner, _) => stack.push(PTask::E(inner, ASSIGN)),
        }
        let _ = p;
    }

    /// Push tasks for one object-literal property.
    fn push_prop_task<'a>(&self, p: &'a Prop, stack: &mut Vec<PTask<'a>>) {
        match p {
            Prop::KeyValue { key, value } => {
                stack.push(PTask::E(value, prec::ASSIGN));
                match key {
                    PropName::Ident(s) => stack.push(PTask::Owned(format!("{}: ", s))),
                    PropName::Str(s) => {
                        stack.push(PTask::Owned(format!("[{}]: ", quote(s))))
                    }
                    PropName::Num(n) => stack.push(PTask::Owned(format!("[{}]: ", n))),
                    PropName::Computed(e) => {
                        stack.push(PTask::Owned("]: ".to_string()));
                        stack.push(PTask::E(e, prec::ASSIGN));
                        stack.push(PTask::Ch('['));
                    }
                }
            }
            Prop::Shorthand(e) => stack.push(PTask::E(e, prec::ASSIGN)),
            Prop::Spread(e) => {
                stack.push(PTask::E(e, prec::ASSIGN));
                stack.push(PTask::Txt("..."));
            }
            // Methods/accessors only appear in multiline objects, which are
            // printed directly by `object`.
            Prop::Method { .. } | Prop::Get { .. } | Prop::Set { .. } => {
                stack.push(PTask::Txt("/* unsupported */"))
            }
        }
    }
}

/// A task in the iterative expression printer.
enum PTask<'a> {
    /// Print this expression at this minimum precedence.
    E(&'a Expr, u8),
    Txt(&'static str),
    Owned(String),
    Ch(char),
    /// Print a function/arrow (block bodies are recursive but bounded).
    PrintFn(&'a Function, &'static str),
    /// Print a multiline object literal.
    PrintObject(&'a [Prop]),
}

/// Quote and escape a raw string literal body.
fn quote(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}


impl Codegen {
    fn object(&mut self, props: &[Prop]) {
        let multiline = props.iter().any(|p| {
            matches!(
                p,
                Prop::Method { .. } | Prop::Get { .. } | Prop::Set { .. }
            )
        });
        if props.is_empty() {
            self.out.push_str("{}");
            return;
        }
        if !multiline {
            self.out.push_str("{ ");
            for (i, p) in props.iter().enumerate() {
                if i > 0 {
                    self.out.push_str(", ");
                }
                self.prop(p);
            }
            self.out.push_str(" }");
            return;
        }
        self.out.push_str("{\n");
        self.level += 1;
        for p in props {
            self.indent();
            self.prop(p);
            self.out.push_str(",\n");
        }
        self.level -= 1;
        self.indent();
        self.out.push('}');
    }

    fn prop(&mut self, p: &Prop) {
        match p {
            Prop::KeyValue { key, value } => {
                self.prop_key(key);
                self.out.push_str(": ");
                self.expr(value, prec::ASSIGN);
            }
            Prop::Shorthand(e) => self.expr(e, prec::ASSIGN),
            Prop::Spread(e) => {
                self.out.push_str("...");
                self.expr(e, prec::ASSIGN);
            }
            Prop::Method { key, func } => {
                self.prop_key(key);
                self.out.push('(');
                self.params(&func.params);
                self.out.push_str(") ");
                match &func.body {
                    FunctionBody::Block(b) => self.block(b),
                    _ => self.out.push_str("{}"),
                }
            }
            Prop::Get { key, func } => {
                self.out.push_str("get ");
                self.prop_key(key);
                self.out.push_str("() ");
                match &func.body {
                    FunctionBody::Block(b) => self.block(b),
                    _ => self.out.push_str("{}"),
                }
            }
            Prop::Set { key, func } => {
                self.out.push_str("set ");
                self.prop_key(key);
                self.out.push('(');
                self.params(&func.params);
                self.out.push_str(") ");
                match &func.body {
                    FunctionBody::Block(b) => self.block(b),
                    _ => self.out.push_str("{}"),
                }
            }
        }
    }

    fn prop_key(&mut self, key: &PropName) {
        match key {
            PropName::Ident(s) => self.out.push_str(s),
            PropName::Str(s) => {
                self.out.push('[');
                self.string(s);
                self.out.push(']');
            }
            PropName::Num(n) => {
                self.out.push('[');
                self.out.push_str(n);
                self.out.push(']');
            }
            PropName::Computed(e) => {
                self.out.push('[');
                self.expr(e, prec::ASSIGN);
                self.out.push(']');
            }
        }
    }

    fn string(&mut self, raw: &str) {
        self.out.push('"');
        for ch in raw.chars() {
            match ch {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                '\n' => self.out.push_str("\\n"),
                '\r' => self.out.push_str("\\r"),
                '\t' => self.out.push_str("\\t"),
                '\0' => self.out.push_str("\\0"),
                c => self.out.push(c),
            }
        }
        self.out.push('"');
    }

    // ----------------------------------------------------------- precedence

    fn prec_of(&self, e: &Expr) -> u8 {
        use prec::*;
        match e {
            Expr::Ident(_)
            | Expr::Num(_)
            | Expr::Str(_)
            | Expr::Bool(_)
            | Expr::Null
            | Expr::This
            | Expr::Array(_)
            | Expr::Object(_) => PRIMARY,
            Expr::Fn(_) | Expr::Arrow(_) => ASSIGN,
            Expr::Unary { .. } => UNARY,
            Expr::Update { prefix: true, .. } => UNARY,
            Expr::Update { prefix: false, .. } => POSTFIX,
            Expr::Binary { op, .. } => self.binprec(op),
            Expr::Logical { op, .. } => self.logprec(op),
            Expr::Assign { .. } => ASSIGN,
            Expr::Cond { .. } => COND,
            Expr::Call { .. } => POSTFIX,
            Expr::Member { .. } => POSTFIX,
            Expr::New { args: None, .. } => UNARY,
            Expr::New { args: Some(_), .. } => POSTFIX,
            Expr::NonNull(_) => UNARY,
            Expr::As(_, _) => ASSIGN,
            Expr::Spread(_) => ASSIGN,
        }
    }

    fn binprec(&self, op: &BinOp) -> u8 {
        use prec::*;
        match op {
            BinOp::EqEq | BinOp::NotEq | BinOp::StrictEq | BinOp::StrictNotEq => EQ,
            BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq | BinOp::Instanceof | BinOp::In => REL,
            BinOp::Shl | BinOp::Shr | BinOp::UShr => SHIFT,
            BinOp::Add | BinOp::Sub => ADD,
            BinOp::Mul | BinOp::Div | BinOp::Mod => MUL,
            BinOp::Pow => EXP,
            BinOp::BitAnd => BAND,
            BinOp::BitOr => BOR,
            BinOp::BitXor => BXOR,
        }
    }

    fn logprec(&self, op: &LogOp) -> u8 {
        use prec::*;
        match op {
            LogOp::Nullish => NULLISH,
            LogOp::Or => OR,
            LogOp::And => AND,
        }
    }

    /// Word-form unary operators need a space after them (`typeof x`);
    /// symbolic ones do not (`-x`, `!a`, `~b`).
    fn unop_is_word(&self, op: &UnOp) -> bool {
        matches!(op, UnOp::Typeof | UnOp::Void | UnOp::Delete | UnOp::Await)
    }

    fn unop(&self, op: &UnOp) -> &'static str {
        match op {
            UnOp::Neg => "-",
            UnOp::Pos => "+",
            UnOp::Not => "!",
            UnOp::BitNot => "~",
            UnOp::Typeof => "typeof",
            UnOp::Void => "void",
            UnOp::Delete => "delete",
            UnOp::Await => "await",
        }
    }

    fn updateop(&self, op: &UpdateOp) -> &'static str {
        match op {
            UpdateOp::Inc => "++",
            UpdateOp::Dec => "--",
        }
    }

    fn binop(&self, op: &BinOp) -> &'static str {
        match op {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
            BinOp::Pow => "**",
            BinOp::EqEq => "==",
            BinOp::NotEq => "!=",
            BinOp::StrictEq => "===",
            BinOp::StrictNotEq => "!==",
            BinOp::Lt => "<",
            BinOp::LtEq => "<=",
            BinOp::Gt => ">",
            BinOp::GtEq => ">=",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
            BinOp::UShr => ">>>",
            BinOp::BitAnd => "&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::Instanceof => "instanceof",
            BinOp::In => "in",
        }
    }

    fn logop(&self, op: &LogOp) -> &'static str {
        match op {
            LogOp::And => "&&",
            LogOp::Or => "||",
            LogOp::Nullish => "??",
        }
    }

    fn assignop(&self, op: &AssignOp) -> &'static str {
        match op {
            AssignOp::Assign => "=",
            AssignOp::Add => "+=",
            AssignOp::Sub => "-=",
            AssignOp::Mul => "*=",
            AssignOp::Div => "/=",
            AssignOp::Mod => "%=",
            AssignOp::Pow => "**=",
            AssignOp::Shl => "<<=",
            AssignOp::Shr => ">>=",
            AssignOp::UShr => ">>>=",
            AssignOp::BitAnd => "&=",
            AssignOp::BitOr => "|=",
            AssignOp::BitXor => "^=",
            AssignOp::LogAnd => "&&=",
            AssignOp::LogOr => "||=",
            AssignOp::Nullish => "??=",
        }
    }
}

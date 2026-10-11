//! Minimal semantic pass: scope tree, declaration collection and reference
//! resolution.
//!
//! The pass answers one question for the linter and for callers of the crate:
//! *which identifiers are declared, and which ones resolve to nothing?* It is
//! deliberately small — no TDZ tracking, no control-flow analysis, no type
//! inference. See `SPEC.md` for the exact rules it implements.

use std::collections::HashMap;

use crate::ast::*;

/// What kind of binding a [`Symbol`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    /// `var x`
    Var,
    /// `let x`
    Let,
    /// `const x`
    Const,
    /// `function f() {}` / function parameters.
    Function,
    /// `class C {}` — the declaration in the enclosing scope.
    Class,
    /// The inner self-reference binding of a class *expression*
    /// (`const C = class Inner { ... }`); never reported as unused.
    ClassName,
}

impl BindingKind {
    /// Spelling of the binding kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            BindingKind::Var => "var",
            BindingKind::Let => "let",
            BindingKind::Const => "const",
            BindingKind::Function => "function",
            BindingKind::Class => "class",
            BindingKind::ClassName => "class-name",
        }
    }
}

/// What a scope is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    /// The implicit scope of the whole program.
    Global,
    /// A function body (parameters and `var` declarations land here).
    Function,
    /// A block, `for` head or class body.
    Block,
}

impl ScopeKind {
    /// Spelling of the scope kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            ScopeKind::Global => "global",
            ScopeKind::Function => "function",
            ScopeKind::Block => "block",
        }
    }
}

/// A declared name.
#[derive(Debug, Clone)]
pub struct Symbol<'a> {
    /// Declared name.
    pub name: &'a str,
    /// Where the name is declared.
    pub span: Span,
    /// Declaration flavour.
    pub kind: BindingKind,
    /// Index of the scope that owns the symbol.
    pub scope: usize,
    /// How many references *read* the binding.
    pub reads: usize,
    /// How many references *write* the binding (assignment / update).
    pub writes: usize,
}

/// An identifier use that resolved to a declaration.
#[derive(Debug, Clone)]
pub struct Reference<'a> {
    /// Referenced name.
    pub name: &'a str,
    /// Where the reference appears.
    pub span: Span,
    /// Symbol it resolved to.
    pub symbol: usize,
    /// Scope the reference appears in.
    pub scope: usize,
    /// Whether the reference writes the binding.
    pub is_write: bool,
}

/// An identifier use that could not be resolved to any declaration and is not
/// a known global.
#[derive(Debug, Clone)]
pub struct Unresolved<'a> {
    /// Unresolved name.
    pub name: &'a str,
    /// Where the unresolved reference appears.
    pub span: Span,
    /// Whether the reference is on the left of an assignment (writing an
    /// undeclared variable is still an error in this pass).
    pub is_write: bool,
}

/// A lexical scope.
#[derive(Debug, Clone)]
pub struct Scope<'a> {
    /// Kind of scope.
    pub kind: ScopeKind,
    /// Parent scope, `None` for the global scope.
    pub parent: Option<usize>,
    /// Declarations owned by this scope, keyed by name.
    pub symbols: HashMap<&'a str, usize>,
}

/// Result of [`analyze`].
#[derive(Debug, Clone)]
pub struct Semantic<'a> {
    /// All scopes; index 0 is the global scope.
    pub scopes: Vec<Scope<'a>>,
    /// All symbols, in declaration order.
    pub symbols: Vec<Symbol<'a>>,
    /// Resolved references.
    pub references: Vec<Reference<'a>>,
    /// Unresolved references (in source order).
    pub unresolved: Vec<Unresolved<'a>>,
}

impl<'a> Semantic<'a> {
    /// Unresolved references, in source order.
    pub fn unresolved(&self) -> &[Unresolved<'a>] {
        &self.unresolved
    }

    /// Whether the program references anything it never declares.
    pub fn has_undeclared(&self) -> bool {
        !self.unresolved.is_empty()
    }

    /// Symbols that are never read (names starting with `_` are excluded: that
    /// is the conventional marker for "intentionally unused").
    ///
    /// This is a raw query — it includes global-scope bindings. Policy such as
    /// "the global scope is the public surface of the file" belongs to the
    /// consumer (see `no-unused-vars-lite`).
    pub fn unused_symbols(&self) -> Vec<&Symbol<'a>> {
        self.symbols
            .iter()
            .filter(|symbol| symbol.reads == 0 && !symbol.name.starts_with('_'))
            .collect()
    }

    /// Symbols owned by `scope`.
    pub fn symbols_in(&self, scope: usize) -> impl Iterator<Item = &Symbol<'a>> {
        self.symbols.iter().filter(move |symbol| symbol.scope == scope)
    }

    /// Looks a name up in `scope` and its ancestors.
    pub fn resolve(&self, scope: usize, name: &str) -> Option<usize> {
        let mut current = Some(scope);
        while let Some(index) = current {
            if let Some(symbol) = self.scopes[index].symbols.get(name) {
                return Some(*symbol);
            }
            current = self.scopes[index].parent;
        }
        None
    }
}

/// Globals that are considered declared without an explicit declaration.
///
/// `oxcmini` targets browser/Node-ish sources, so the usual built-ins are
/// pre-declared. This mirrors what a real linter does with its `env` settings
/// and keeps `console.log("hi")` from being reported as an error.
pub const DEFAULT_GLOBALS: &[&str] = &[
    "Array",
    "Boolean",
    "Date",
    "Error",
    "Infinity",
    "JSON",
    "Map",
    "Math",
    "NaN",
    "Number",
    "Object",
    "Promise",
    "Proxy",
    "Reflect",
    "RegExp",
    "Set",
    "String",
    "Symbol",
    "WeakMap",
    "WeakSet",
    "console",
    "globalThis",
    "isFinite",
    "isNaN",
    "parseFloat",
    "parseInt",
    "undefined",
];

/// Analyzes `program` with the default global set.
pub fn analyze<'a>(program: &Program<'a>) -> Semantic<'a> {
    analyze_with_globals(program, DEFAULT_GLOBALS)
}

/// Analyzes `program` treating `globals` as pre-declared names.
pub fn analyze_with_globals<'a>(program: &Program<'a>, globals: &[&str]) -> Semantic<'a> {
    let mut builder = Builder {
        scopes: Vec::new(),
        symbols: Vec::new(),
        references: Vec::new(),
        unresolved: Vec::new(),
        globals: globals.iter().map(|name| name.to_string()).collect(),
    };
    let global = builder.push_scope(ScopeKind::Global, None);
    builder.hoist(program.body, global);
    for stmt in program.body {
        builder.walk_stmt(stmt, global);
    }
    Semantic {
        scopes: builder.scopes,
        symbols: builder.symbols,
        references: builder.references,
        unresolved: builder.unresolved,
    }
}

/// Mutable analysis state.
struct Builder<'a> {
    scopes: Vec<Scope<'a>>,
    symbols: Vec<Symbol<'a>>,
    references: Vec<Reference<'a>>,
    unresolved: Vec<Unresolved<'a>>,
    globals: std::collections::HashSet<String>,
}

impl<'a> Builder<'a> {
    fn push_scope(&mut self, kind: ScopeKind, parent: Option<usize>) -> usize {
        self.scopes.push(Scope { kind, parent, symbols: HashMap::new() });
        self.scopes.len() - 1
    }

    /// Declares `name` in `scope`, returning the symbol index. Re-declaring a
    /// `let`/`const`/`class` name in the same scope is an error, matching the
    /// specification for the supported subset.
    fn declare(
        &mut self,
        name: &'a str,
        span: Span,
        kind: BindingKind,
        scope: usize,
    ) -> Result<usize, String> {
        let symbol = self.symbols.len();
        self.symbols.push(Symbol { name, span, kind, scope, reads: 0, writes: 0 });
        if let Some(previous) = self.scopes[scope].symbols.get(name) {
            let previous_kind = self.symbols[*previous].kind;
            if previous_kind != BindingKind::Var
                && kind != BindingKind::Var
                && previous_kind != BindingKind::Function
            {
                return Err(format!("redeclaration of `{name}`"));
            }
            // Keep the first declaration but let the new one shadow for `var`.
            if kind == BindingKind::Var {
                return Ok(*previous);
            }
        }
        self.scopes[scope].symbols.insert(name, symbol);
        Ok(symbol)
    }

    /// Nearest enclosing function (or global) scope, where `var` declarations
    /// and function declarations are hoisted to.
    fn function_scope(&self, mut scope: usize) -> usize {
        loop {
            if self.scopes[scope].kind != ScopeKind::Block {
                return scope;
            }
            match self.scopes[scope].parent {
                Some(parent) => scope = parent,
                None => return scope,
            }
        }
    }

    /// Looks `name` up in `scope` and its ancestors (analysis-time version of
    /// [`Semantic::resolve`], which cannot borrow `self` while symbols are
    /// still being counted).
    fn lookup(&self, scope: usize, name: &str) -> Option<usize> {
        let mut current = Some(scope);
        while let Some(index) = current {
            if let Some(symbol) = self.scopes[index].symbols.get(name) {
                return Some(*symbol);
            }
            current = self.scopes[index].parent;
        }
        None
    }

    /// Collects the declarations of a statement list into `scope` (hoisting
    /// pass).
    fn hoist(&mut self, stmts: &[Stmt<'a>], scope: usize) {
        for stmt in stmts {
            self.hoist_stmt(stmt, scope);
        }
    }

    fn hoist_stmt(&mut self, stmt: &Stmt<'a>, scope: usize) {
        match stmt {
            Stmt::Var(decl) => {
                let target = if decl.kind == DeclKind::Var {
                    self.function_scope(scope)
                } else {
                    scope
                };
                for declarator in decl.decls {
                    let kind = match decl.kind {
                        DeclKind::Var => BindingKind::Var,
                        DeclKind::Let => BindingKind::Let,
                        DeclKind::Const => BindingKind::Const,
                    };
                    let _ = self.declare(declarator.name.name, declarator.name.span, kind, target);
                }
            }
            Stmt::Function(function) => {
                if let Some(id) = function.id {
                    let _ = self.declare(id.name, id.span, BindingKind::Function, scope);
                }
            }
            Stmt::Class(class) => {
                let _ = self.declare(class.id.name, class.id.span, BindingKind::Class, scope);
            }
            Stmt::Block(block) => {
                let target = self.function_scope(scope);
                self.hoist_vars_only(block.body, target);
            }
            Stmt::If(if_stmt) => {
                let target = self.function_scope(scope);
                self.hoist_vars_only_in_stmt(if_stmt.consequent, target);
                if let Some(alternate) = if_stmt.alternate {
                    self.hoist_vars_only_in_stmt(alternate, target);
                }
            }
            Stmt::For(for_stmt) => {
                let target = self.function_scope(scope);
                // Only `var` is hoisted out of the head; `let`/`const` bindings
                // belong to the head scope itself (created while walking).
                if let Some(ForInit::Var(decl)) = &for_stmt.init {
                    if decl.kind == DeclKind::Var {
                        for declarator in decl.decls {
                            let _ = self.declare(
                                declarator.name.name,
                                declarator.name.span,
                                BindingKind::Var,
                                target,
                            );
                        }
                    }
                }
                self.hoist_vars_only_in_stmt(for_stmt.body, target);
            }
            Stmt::ForIn(for_in) => {
                let target = self.function_scope(scope);
                if let ForInTarget::Var(decl) = &for_in.left {
                    if decl.kind == DeclKind::Var {
                        for declarator in decl.decls {
                            let _ = self.declare(
                                declarator.name.name,
                                declarator.name.span,
                                BindingKind::Var,
                                target,
                            );
                        }
                    }
                }
                self.hoist_vars_only_in_stmt(for_in.body, target);
            }
            Stmt::While(while_stmt) => {
                let target = self.function_scope(scope);
                self.hoist_vars_only_in_stmt(while_stmt.body, target);
            }
            _ => {}
        }
    }

    /// `var` hoisting through nested blocks: only `var` declarations are
    /// lifted, function/class declarations keep their block scope.
    fn hoist_vars_only(&mut self, stmts: &[Stmt<'a>], target: usize) {
        for stmt in stmts {
            self.hoist_vars_only_in_stmt(stmt, target);
        }
    }

    fn hoist_vars_only_in_stmt(&mut self, stmt: &Stmt<'a>, target: usize) {
        match stmt {
            Stmt::Var(decl) if decl.kind == DeclKind::Var => {
                for declarator in decl.decls {
                    let _ = self.declare(declarator.name.name, declarator.name.span, BindingKind::Var, target);
                }
            }
            Stmt::Var(_) => {}
            Stmt::Block(block) => self.hoist_vars_only(block.body, target),
            Stmt::If(if_stmt) => {
                self.hoist_vars_only_in_stmt(if_stmt.consequent, target);
                if let Some(alternate) = if_stmt.alternate {
                    self.hoist_vars_only_in_stmt(alternate, target);
                }
            }
            Stmt::For(for_stmt) => {
                self.hoist_vars_only_in_stmt(for_stmt.body, target);
            }
            Stmt::ForIn(for_in) => {
                self.hoist_vars_only_in_stmt(for_in.body, target);
            }
            Stmt::While(while_stmt) => {
                self.hoist_vars_only_in_stmt(while_stmt.body, target);
            }
            _ => {}
        }
    }

    /// Reference-resolution pass over one statement.
    fn walk_stmt(&mut self, stmt: &Stmt<'a>, scope: usize) {
        match stmt {
            Stmt::Expr { expr, .. } => self.walk_expr(expr, scope),
            Stmt::Var(decl) => {
                for declarator in decl.decls {
                    if let Some(init) = declarator.init {
                        self.walk_expr(init, scope);
                    }
                }
            }
            Stmt::Function(function) => {
                let body_scope = self.push_scope(ScopeKind::Function, Some(scope));
                for param in function.params {
                    let _ = self.declare(param.name, param.span, BindingKind::Function, body_scope);
                }
                self.hoist(function.body.body, body_scope);
                for stmt in function.body.body {
                    self.walk_stmt(stmt, body_scope);
                }
            }
            Stmt::Class(class) => {
                let class_scope = self.push_scope(ScopeKind::Block, Some(scope));
                let _ = self.declare(class.id.name, class.id.span, BindingKind::ClassName, class_scope);
                if let Some(super_class) = class.super_class {
                    self.walk_expr(super_class, scope);
                }
                for member in class.body {
                    self.walk_class_member(member, class_scope);
                }
            }
            Stmt::If(if_stmt) => {
                self.walk_expr(if_stmt.test, scope);
                self.walk_stmt(if_stmt.consequent, scope);
                if let Some(alternate) = if_stmt.alternate {
                    self.walk_stmt(alternate, scope);
                }
            }
            Stmt::For(for_stmt) => {
                let head = self.push_scope(ScopeKind::Block, Some(scope));
                match &for_stmt.init {
                    Some(ForInit::Var(decl)) => {
                        for declarator in decl.decls {
                            let kind = match decl.kind {
                                DeclKind::Var => BindingKind::Var,
                                DeclKind::Let => BindingKind::Let,
                                DeclKind::Const => BindingKind::Const,
                            };
                            let _ =
                                self.declare(declarator.name.name, declarator.name.span, kind, head);
                            if let Some(init) = declarator.init {
                                self.walk_expr(init, head);
                            }
                        }
                    }
                    Some(ForInit::Expr(expr)) => self.walk_expr(expr, head),
                    None => {}
                }
                if let Some(test) = for_stmt.test {
                    self.walk_expr(test, head);
                }
                if let Some(update) = for_stmt.update {
                    self.walk_expr(update, head);
                }
                self.walk_stmt(for_stmt.body, head);
            }
            Stmt::ForIn(for_in) => {
                let head = self.push_scope(ScopeKind::Block, Some(scope));
                match &for_in.left {
                    ForInTarget::Var(decl) => {
                        for declarator in decl.decls {
                            let kind = match decl.kind {
                                DeclKind::Var => BindingKind::Var,
                                DeclKind::Let => BindingKind::Let,
                                DeclKind::Const => BindingKind::Const,
                            };
                            let _ = self.declare(declarator.name.name, declarator.name.span, kind, head);
                        }
                    }
                    ForInTarget::Expr(expr) => self.walk_expr(expr, head),
                }
                self.walk_expr(for_in.right, head);
                self.walk_stmt(for_in.body, head);
            }
            Stmt::While(while_stmt) => {
                self.walk_expr(while_stmt.test, scope);
                self.walk_stmt(while_stmt.body, scope);
            }
            Stmt::Return { value, .. } => {
                if let Some(value) = value {
                    self.walk_expr(value, scope);
                }
            }
            Stmt::Block(block) => {
                let inner = self.push_scope(ScopeKind::Block, Some(scope));
                self.hoist(block.body, inner);
                for stmt in block.body {
                    self.walk_stmt(stmt, inner);
                }
            }
            Stmt::Debugger(_) | Stmt::Break(_) | Stmt::Continue(_) | Stmt::Empty(_) => {}
        }
    }

    fn walk_class_member(&mut self, member: &ClassMember<'a>, class_scope: usize) {
        match &member.kind {
            ClassMemberKind::Method { params, body, .. } => {
                let method_scope = self.push_scope(ScopeKind::Function, Some(class_scope));
                for param in *params {
                    let _ = self.declare(param.name, param.span, BindingKind::Function, method_scope);
                }
                self.hoist(body.body, method_scope);
                for stmt in body.body {
                    self.walk_stmt(stmt, method_scope);
                }
            }
            ClassMemberKind::Property { value, .. } => {
                if let Some(value) = value {
                    self.walk_expr(value, class_scope);
                }
            }
        }
    }

    fn walk_expr(&mut self, expr: &Expr<'a>, scope: usize) {
        match expr {
            Expr::Ident(ident) => self.reference(ident.name, ident.span, scope, false),
            Expr::Number(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Null(_) | Expr::This(_) => {}
            Expr::Array(array) => {
                for element in array.elements.iter().flatten() {
                    self.walk_expr(element, scope);
                }
            }
            Expr::Object(object) => {
                for property in object.properties {
                    if let Some(value) = property.value {
                        self.walk_expr(value, scope);
                    }
                }
            }
            Expr::Function(function) => {
                let body_scope = self.push_scope(ScopeKind::Function, Some(scope));
                for param in function.params {
                    let _ = self.declare(param.name, param.span, BindingKind::Function, body_scope);
                }
                self.hoist(function.body.body, body_scope);
                for stmt in function.body.body {
                    self.walk_stmt(stmt, body_scope);
                }
            }
            Expr::Arrow(arrow) => {
                let body_scope = self.push_scope(ScopeKind::Function, Some(scope));
                for param in arrow.params {
                    let _ = self.declare(param.name, param.span, BindingKind::Function, body_scope);
                }
                match arrow.body {
                    ArrowBody::Block(block) => {
                        self.hoist(block.body, body_scope);
                        for stmt in block.body {
                            self.walk_stmt(stmt, body_scope);
                        }
                    }
                    ArrowBody::Expr(expr) => self.walk_expr(expr, body_scope),
                }
            }
            Expr::Class(class) => {
                let class_scope = self.push_scope(ScopeKind::Block, Some(scope));
                if let Some(id) = class.id {
                    let _ = self.declare(id.name, id.span, BindingKind::ClassName, class_scope);
                }
                if let Some(super_class) = class.super_class {
                    self.walk_expr(super_class, scope);
                }
                for member in class.body {
                    self.walk_class_member(member, class_scope);
                }
            }
            Expr::Unary(unary) => {
                // `typeof undeclared` is legal JavaScript and must not be
                // reported, matching engine behaviour.
                if let (UnaryOp::Typeof, Expr::Ident(ident)) = (unary.op, unary.argument) {
                    self.reference_lenient(ident.name, ident.span, scope);
                } else {
                    self.walk_expr(unary.argument, scope);
                }
            }
            Expr::Update(update) => {
                let target = update.argument;
                if let Expr::Ident(ident) = target {
                    self.reference_update(ident.name, ident.span, scope);
                } else {
                    self.walk_expr(target, scope);
                }
            }
            Expr::Binary(binary) => {
                self.walk_expr(binary.left, scope);
                self.walk_expr(binary.right, scope);
            }
            Expr::Logical(logical) => {
                self.walk_expr(logical.left, scope);
                self.walk_expr(logical.right, scope);
            }
            Expr::Assign(assign) => {
                if let Expr::Ident(ident) = assign.target {
                    self.reference(ident.name, ident.span, scope, true);
                } else {
                    self.walk_expr(assign.target, scope);
                }
                self.walk_expr(assign.value, scope);
            }
            Expr::Cond(cond) => {
                self.walk_expr(cond.test, scope);
                self.walk_expr(cond.consequent, scope);
                self.walk_expr(cond.alternate, scope);
            }
            Expr::Call(call) => {
                self.walk_expr(call.callee, scope);
                for argument in call.arguments {
                    self.walk_expr(argument, scope);
                }
            }
            Expr::New(new) => {
                self.walk_expr(new.callee, scope);
                for argument in new.arguments {
                    self.walk_expr(argument, scope);
                }
            }
            Expr::Member(member) => self.walk_expr(member.object, scope),
            Expr::Spread(spread) => self.walk_expr(spread.argument, scope),
            Expr::Sequence { items, .. } => {
                for item in *items {
                    self.walk_expr(item, scope);
                }
            }
        }
    }

    /// Records an update reference (`n++` / `--n`), which both reads and writes.
    fn reference_update(&mut self, name: &'a str, span: Span, scope: usize) {
        if let Some(symbol) = self.lookup(scope, name) {
            self.symbols[symbol].reads += 1;
            self.symbols[symbol].writes += 1;
            self.references.push(Reference { name, span, symbol, scope, is_write: true });
            return;
        }
        if self.globals.contains(name) {
            return;
        }
        self.unresolved.push(Unresolved { name, span, is_write: true });
    }

    /// Records a reference and resolves it, reporting unresolved names.
    fn reference(&mut self, name: &'a str, span: Span, scope: usize, is_write: bool) {
        if let Some(symbol) = self.lookup(scope, name) {
            if is_write {
                self.symbols[symbol].writes += 1;
            } else {
                self.symbols[symbol].reads += 1;
            }
            self.references.push(Reference { name, span, symbol, scope, is_write });
            return;
        }
        if self.globals.contains(name) {
            return;
        }
        self.unresolved.push(Unresolved { name, span, is_write });
    }

    /// Like [`Self::reference`] but never reports unresolved names (used for
    /// `typeof x` on an undeclared `x`).
    fn reference_lenient(&mut self, name: &'a str, span: Span, scope: usize) {
        if let Some(symbol) = self.lookup(scope, name) {
            self.symbols[symbol].reads += 1;
            self.references
                .push(Reference { name, span, symbol, scope, is_write: false });
        }
    }
}

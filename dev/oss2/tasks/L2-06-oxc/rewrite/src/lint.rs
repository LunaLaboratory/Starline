//! Minimal linter: a [`Rule`] trait, three rules and positioned diagnostics.
//!
//! The rules are intentionally small but structurally equivalent to a real
//! linter: a rule is a named unit of work that receives the parsed program, the
//! semantic information and the source, and returns diagnostics. Adding a rule
//! is therefore "implement [`Rule`] and register it with
//! [`Linter::with_rule`]", with no changes to the engine.

use crate::arena::Arena;
use crate::ast::*;
use crate::error::Result;
use crate::semantic::Semantic;
use crate::walk;

/// Severity of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Suggestion-level finding (nothing is broken).
    Info,
    /// Default level for the bundled rules.
    Warning,
    /// Something that is (almost certainly) wrong.
    Error,
}

impl Severity {
    /// Spelling used in rendered diagnostics.
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }
}

/// A finding produced by a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Name of the rule that produced the diagnostic.
    pub rule: &'static str,
    /// Severity.
    pub severity: Severity,
    /// Where the problem is.
    pub span: Span,
    /// Human readable message.
    pub message: String,
}

impl Diagnostic {
    /// Creates a diagnostic.
    pub fn new(
        rule: &'static str,
        severity: Severity,
        span: Span,
        message: impl Into<String>,
    ) -> Diagnostic {
        Diagnostic { rule, severity, span, message: message.into() }
    }

    /// Renders the diagnostic as `<line>:<col> <severity> <message> (<rule>)`.
    pub fn render(&self) -> String {
        format!("{} {} {} ({})", self.span, self.severity.as_str(), self.message, self.rule)
    }
}

/// Everything a rule can look at.
pub struct LintContext<'a> {
    /// Source text the program was parsed from.
    pub source: &'a str,
    /// Parsed program.
    pub program: &'a Program<'a>,
    /// Semantic information (scopes, symbols, references).
    pub semantic: &'a Semantic<'a>,
}

/// A lint rule.
pub trait Rule {
    /// Stable name of the rule, used in diagnostics.
    fn name(&self) -> &'static str;

    /// Runs the rule over `context`.
    fn run(&self, context: &LintContext<'_>) -> Vec<Diagnostic>;
}

/// Collected output of a lint run.
pub struct LintOutput<'a> {
    /// Parsed program.
    pub program: Program<'a>,
    /// Semantic information.
    pub semantic: Semantic<'a>,
    /// Diagnostics from all rules, sorted by position then rule name.
    pub diagnostics: Vec<Diagnostic>,
}

/// Runs rules over a source buffer.
pub struct Linter {
    rules: Vec<Box<dyn Rule>>,
}

impl Default for Linter {
    fn default() -> Self {
        Linter::new()
    }
}

impl Linter {
    /// A linter without any rule.
    pub fn new() -> Linter {
        Linter { rules: Vec::new() }
    }

    /// A linter with the three bundled rules registered.
    pub fn with_default_rules() -> Linter {
        Linter::new()
            .with_rule(Box::new(NoDebugger))
            .with_rule(Box::new(EqEqEq::default()))
            .with_rule(Box::new(NoUnusedVarsLite::default()))
    }

    /// Registers a rule (builder style).
    pub fn with_rule(mut self, rule: Box<dyn Rule>) -> Linter {
        self.rules.push(rule);
        self
    }

    /// Registers several rules at once (builder style).
    pub fn with_rule_many(mut self, rules: Vec<Box<dyn Rule>>) -> Linter {
        self.rules.extend(rules);
        self
    }

    /// Rule names, in registration order.
    pub fn rule_names(&self) -> Vec<&'static str> {
        self.rules.iter().map(|rule| rule.name()).collect()
    }

    /// Parses, analyzes and lints `source`, allocating the AST in `arena`.
    pub fn run<'a>(&self, arena: &'a Arena, source: &'a str) -> Result<LintOutput<'a>> {
        let program = crate::parser::parse(arena, source)?;
        let semantic = crate::semantic::analyze(&program);
        let context = LintContext { source, program: &program, semantic: &semantic };
        let mut diagnostics = Vec::new();
        for rule in &self.rules {
            diagnostics.extend(rule.run(&context));
        }
        diagnostics.sort_by(|a, b| a.span.start.cmp(&b.span.start).then_with(|| a.rule.cmp(b.rule)));
        Ok(LintOutput { program, semantic, diagnostics })
    }

    /// Convenience wrapper that lints a source string and only returns the
    /// diagnostics (the arena is local to the call).
    pub fn diagnostics(&self, source: &str) -> Result<Vec<Diagnostic>> {
        let arena = Arena::new();
        let output = self.run(&arena, source)?;
        Ok(output.diagnostics)
    }
}

/// Free function: lints `source` with the default rules.
pub fn lint_source(source: &str) -> Result<Vec<Diagnostic>> {
    Linter::with_default_rules().diagnostics(source)
}

// ---------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------

/// `no-debugger`: reports every `debugger;` statement.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoDebugger;

impl Rule for NoDebugger {
    fn name(&self) -> &'static str {
        "no-debugger"
    }

    fn run(&self, context: &LintContext<'_>) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        walk::walk(
            context.program,
            |stmt| {
                if let Stmt::Debugger(span) = stmt {
                    diagnostics.push(Diagnostic::new(
                        self.name(),
                        Severity::Warning,
                        *span,
                        "`debugger` statement should not be left in code",
                    ));
                }
            },
            |_| {},
        );
        diagnostics
    }
}

/// `eqeqeq`: reports `==` and `!=`, suggesting `===`/`!==`.
///
/// `allow_null` keeps the common `x == null` idiom (which tests for both `null`
/// and `undefined`) unreported, like ESLint's `{ "null": "always" }` option.
#[derive(Debug, Clone, Copy)]
pub struct EqEqEq {
    /// Whether `== null` / `!= null` comparisons are allowed.
    pub allow_null: bool,
}

impl Default for EqEqEq {
    fn default() -> Self {
        EqEqEq { allow_null: false }
    }
}

impl EqEqEq {
    /// Sets the `== null` exception.
    pub fn allow_null(mut self, allow: bool) -> EqEqEq {
        self.allow_null = allow;
        self
    }
}

impl Rule for EqEqEq {
    fn name(&self) -> &'static str {
        "eqeqeq"
    }

    fn run(&self, context: &LintContext<'_>) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        walk::walk(
            context.program,
            |_| {},
            |expr| {
                let Expr::Binary(binary) = expr else { return };
                let replacement = match binary.op {
                    BinaryOp::Eq => "===",
                    BinaryOp::Ne => "!==",
                    _ => return,
                };
                if self.allow_null && (is_null(binary.left) || is_null(binary.right)) {
                    return;
                }
                diagnostics.push(Diagnostic::new(
                    self.name(),
                    Severity::Warning,
                    binary.op_span,
                    format!("expected `{replacement}` and instead saw `{}`", binary.op.as_str()),
                ));
            },
        );
        diagnostics
    }
}

/// `no-unused-vars-lite`: reports declared names that are never read.
///
/// "Lite" means: every binding in the program except the global scope's
/// bindings and names starting with `_` is checked; function parameters are
/// checked as well. There is no `args`/`varsIgnorePattern` option, and there is
/// no export/module analysis (there is no module system in `oxcmini`).
#[derive(Debug, Default, Clone, Copy)]
pub struct NoUnusedVarsLite;

impl Rule for NoUnusedVarsLite {
    fn name(&self) -> &'static str {
        "no-unused-vars-lite"
    }

    fn run(&self, context: &LintContext<'_>) -> Vec<Diagnostic> {
        let semantic = context.semantic;
        let mut diagnostics = Vec::new();
        for symbol in &semantic.symbols {
            // Names that start with `_` are the conventional "intentionally
            // unused" marker.
            if symbol.name.starts_with('_') {
                continue;
            }
            // The global scope of a script is effectively the public surface of
            // the file; reporting it would fire on every entry point.
            if semantic.scopes[symbol.scope].kind == crate::semantic::ScopeKind::Global {
                continue;
            }
            if symbol.reads > 0 {
                continue;
            }
            // The inner self-reference binding of a class is not a "declared
            // but unused variable".
            if symbol.kind == crate::semantic::BindingKind::ClassName {
                continue;
            }
            diagnostics.push(Diagnostic::new(
                self.name(),
                Severity::Warning,
                symbol.span,
                format!("`{}` is declared but never read", symbol.name),
            ));
        }
        diagnostics
    }
}

/// Whether `expr` is the `null` literal.
fn is_null(expr: &Expr<'_>) -> bool {
    matches!(expr, Expr::Null(_))
}

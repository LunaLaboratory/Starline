//! Lint tests: one section per rule, plus engine behaviour (ordering,
//! rendering, rule registration and parse-error propagation).

use oxcmini::ast::{Expr, Stmt};
use oxcmini::lint::*;

/// Diagnostics of `source` with the given rule set.
fn run(rules: Vec<Box<dyn Rule>>, source: &str) -> Vec<Diagnostic> {
    Linter::new().with_rule_many(rules).diagnostics(source).expect("source should lint")
}

/// Diagnostics of `source` with the default rule set.
fn defaults(source: &str) -> Vec<Diagnostic> {
    Linter::with_default_rules().diagnostics(source).expect("source should lint")
}

/// Rule names of the diagnostics, in order.
fn rules(diagnostics: &[Diagnostic]) -> Vec<&'static str> {
    diagnostics.iter().map(|d| d.rule).collect()
}

// ---------------------------------------------------------------------------
// no-debugger
// ---------------------------------------------------------------------------

#[test]
fn no_debugger_reports_debugger_statements() {
    let diagnostics = defaults("debugger;");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].rule, "no-debugger");
    assert_eq!(diagnostics[0].severity, Severity::Warning);
    assert_eq!((diagnostics[0].span.line, diagnostics[0].span.col), (1, 1));
}

#[test]
fn no_debugger_finds_statements_nested_in_functions_and_blocks() {
    let source = "function f() { if (x) { debugger; } } while (y) { debugger; }";
    let diagnostics = run(vec![Box::new(NoDebugger)], source);
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0].span.text(source), "debugger");
}

#[test]
fn no_debugger_is_quiet_on_clean_sources() {
    let diagnostics = run(vec![Box::new(NoDebugger)], "console.log('no debugger here');");
    assert!(diagnostics.is_empty());
}

// ---------------------------------------------------------------------------
// eqeqeq
// ---------------------------------------------------------------------------

#[test]
fn eqeqeq_reports_loose_equality() {
    let source = "if (a == b) { x(); } if (c != d) { y(); }";
    let diagnostics = run(vec![Box::new(EqEqEq::default())], source);
    assert_eq!(diagnostics.len(), 2);
    assert!(diagnostics.iter().all(|d| d.rule == "eqeqeq"));
    assert!(diagnostics[0].message.contains("==="));
    assert!(diagnostics[1].message.contains("!=="));
}

#[test]
fn eqeqeq_accepts_strict_equality() {
    let diagnostics = run(vec![Box::new(EqEqEq::default())], "if (a === b) x(); if (c !== d) y();");
    assert!(diagnostics.is_empty());
}

#[test]
fn eqeqeq_points_at_the_operator() {
    let source = "a == b";
    let diagnostics = run(vec![Box::new(EqEqEq::default())], source);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].span.text(source), "==");
}

#[test]
fn eqeqeq_searches_nested_expressions() {
    let source = "const value = f(g(a == b), c == d);";
    let diagnostics = run(vec![Box::new(EqEqEq::default())], source);
    assert_eq!(diagnostics.len(), 2);
}

#[test]
fn eqeqeq_can_allow_null_comparisons() {
    let strict = run(vec![Box::new(EqEqEq::default())], "if (x == null) f();");
    assert_eq!(strict.len(), 1);

    let lax = run(vec![Box::new(EqEqEq::default().allow_null(true))], "if (x == null) f();");
    assert!(lax.is_empty(), "`== null` is allowed with the option enabled");
}

#[test]
fn eqeqeq_still_reports_non_null_comparisons_when_allowed() {
    let diagnostics =
        run(vec![Box::new(EqEqEq::default().allow_null(true))], "if (x == 0) f(); if (y != null) g();");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].span.text("if (x == 0) f(); if (y != null) g();"), "==");
}

// ---------------------------------------------------------------------------
// no-unused-vars-lite
// ---------------------------------------------------------------------------

#[test]
fn no_unused_vars_reports_unused_bindings() {
    let source = "function f() { let unused = 1; return 2; }";
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], source);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].rule, "no-unused-vars-lite");
    assert!(diagnostics[0].message.contains("unused"));
    assert_eq!(diagnostics[0].span.text(source), "unused");
}

#[test]
fn no_unused_vars_ignores_used_bindings() {
    let source = "function f() { let used = 1; return used; }";
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], source);
    assert!(diagnostics.is_empty());
}

#[test]
fn no_unused_vars_ignores_underscore_prefixed_names() {
    let source = "function f(_ignored, kept) { return kept; }";
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], source);
    assert!(diagnostics.is_empty());
}

#[test]
fn no_unused_vars_ignores_the_global_scope() {
    // Top level bindings are the file's public surface.
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], "let entry = 1; const api = 2;");
    assert!(diagnostics.is_empty());
}

#[test]
fn no_unused_vars_reports_parameters() {
    let source = "function f(usedKept, unusedParam) { return usedKept; }";
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], source);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].span.text(source), "unusedParam");
}

#[test]
fn no_unused_vars_treats_a_write_only_binding_as_unused() {
    let source = "function f() { let x = 1; x = 2; return 3; }";
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], source);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].span.text(source), "x");
}

#[test]
fn no_unused_vars_does_not_report_recursive_functions() {
    // A function that only calls itself is used.
    let source = "function outer() { function loop(n) { return loop(n); } return loop(1); }";
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], source);
    assert!(diagnostics.is_empty());
}

#[test]
fn no_unused_vars_checks_class_member_bodies() {
    // Method and field names are not bindings, so only the constructor
    // parameter is a candidate here.
    let source = "class C { constructor(seed, unusedSeed) { this.v = seed; } get() { return this.v; } }";
    let diagnostics = run(vec![Box::new(NoUnusedVarsLite)], source);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].span.text(source), "unusedSeed");
}

// ---------------------------------------------------------------------------
// Engine
// ---------------------------------------------------------------------------

#[test]
fn diagnostics_are_sorted_by_position() {
    let source = "debugger; let unused = 1; if (a == b) { let alsoUnused = 2; }";
    let diagnostics = defaults(source);
    let positions: Vec<u32> = diagnostics.iter().map(|d| d.span.start).collect();
    let mut sorted = positions.clone();
    sorted.sort_unstable();
    assert_eq!(positions, sorted, "diagnostics must be ordered by source position");
}

#[test]
fn all_default_rules_run_together() {
    let source = "debugger; if (a == b) { let unused = 1; }";
    let diagnostics = defaults(source);
    assert_eq!(rules(&diagnostics), vec!["no-debugger", "eqeqeq", "no-unused-vars-lite"]);
}

#[test]
fn lint_source_helper_uses_the_default_rules() {
    let diagnostics = oxcmini::lint::lint_source("debugger;").expect("should lint");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].rule, "no-debugger");
}

#[test]
fn parse_errors_propagate_as_errors() {
    let error = Linter::with_default_rules()
        .diagnostics("let a = ;")
        .expect_err("the source must not parse");
    assert_eq!(error.message, "unexpected token");
}

#[test]
fn custom_rules_are_supported() {
    struct NoThis;
    impl Rule for NoThis {
        fn name(&self) -> &'static str {
            "no-this"
        }
        fn run(&self, context: &LintContext<'_>) -> Vec<Diagnostic> {
            let mut diagnostics = Vec::new();
            oxcmini::walk::walk(
                context.program,
                |_| {},
                |expr| {
                    if matches!(expr, Expr::This(_)) {
                        diagnostics.push(Diagnostic::new(
                            self.name(),
                            Severity::Error,
                            expr.span(),
                            "`this` is not allowed",
                        ));
                    }
                },
            );
            diagnostics
        }
    }

    let diagnostics = run(vec![Box::new(NoThis)], "function f() { return this; }");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].rule, "no-this");
    assert_eq!(diagnostics[0].severity, Severity::Error);
}

#[test]
fn lint_output_exposes_program_and_semantics() {
    let arena = oxcmini::Arena::new();
    let output = Linter::with_default_rules()
        .run(&arena, "function f(a) { return a; } debugger;")
        .expect("should lint");
    assert_eq!(output.program.body.len(), 2);
    assert!(matches!(output.program.body[0], Stmt::Function(_)));
    assert_eq!(output.semantic.symbols.len(), 2, "the function and its parameter");
    assert_eq!(output.diagnostics.len(), 1);
}

#[test]
fn diagnostics_render_with_position_severity_and_rule() {
    let diagnostics = defaults("debugger;");
    let rendered = diagnostics[0].render();
    assert!(rendered.contains("1:1"), "rendered: {rendered}");
    assert!(rendered.contains("warning"), "rendered: {rendered}");
    assert!(rendered.contains("no-debugger"), "rendered: {rendered}");
}

#[test]
fn empty_rule_set_produces_no_diagnostics() {
    let diagnostics = run(Vec::new(), "debugger; if (a == b) { let unused = 1; }");
    assert!(diagnostics.is_empty());
}

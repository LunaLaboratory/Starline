//! Semantic tests: declaration binding, reference resolution and the
//! undeclared-variable detection the linter's rules build on.

mod common;

use common::{program, semantic, stmt};
use oxcmini::ast::*;
use oxcmini::semantic::{analyze_with_globals, BindingKind, ScopeKind};

// ---------------------------------------------------------------------------
// Declaration collection
// ---------------------------------------------------------------------------

#[test]
fn collects_declarations() {
    let result = semantic("let a = 1; const b = 2; var c = 3;");
    assert_eq!(result.symbols.len(), 3);
    assert_eq!(result.unresolved.len(), 0);
    assert_eq!(result.scopes[0].kind, ScopeKind::Global);
    let kinds: Vec<BindingKind> = result.symbols.iter().map(|s| s.kind).collect();
    assert_eq!(kinds, vec![BindingKind::Let, BindingKind::Const, BindingKind::Var]);
}

#[test]
fn collects_function_and_parameter_declarations() {
    let result = semantic("function outer(a) { let b = a; return b; }");
    assert_eq!(result.symbols.len(), 3);
    assert_eq!(result.symbols[0].name, "outer");
    assert_eq!(result.symbols[0].kind, BindingKind::Function);
    assert_eq!(result.symbols[1].name, "a");
    assert_eq!(result.symbols[2].name, "b");
    assert_eq!(result.scopes.len(), 2, "global scope plus the function scope");
    assert_eq!(result.scopes[1].kind, ScopeKind::Function);
}

#[test]
fn hoists_var_to_the_function_scope() {
    let result = semantic("function f() { if (true) { var fromBlock = 1; } return fromBlock; }");
    assert_eq!(result.unresolved.len(), 0, "vars are hoisted out of blocks");
    let symbol = result
        .symbols
        .iter()
        .find(|s| s.name == "fromBlock")
        .expect("declaration found");
    assert_eq!(result.scopes[symbol.scope].kind, ScopeKind::Function);
}

#[test]
fn hoists_function_declarations_so_calls_before_declaration_resolve() {
    let result = semantic("function main() { return helper(); } function helper() { return 1; }");
    assert_eq!(result.unresolved.len(), 0);
}

#[test]
fn binds_class_names() {
    // The class name is bound twice, like in the specification: once in the
    // enclosing scope and once inside the class body (so a method can refer to
    // the class it belongs to).
    let result = semantic("class Point { getX() { return 1; } }");
    assert_eq!(result.symbols.len(), 2);
    assert_eq!(result.symbols[0].name, "Point");
    assert_eq!(result.symbols[0].kind, BindingKind::Class);
    assert_eq!(result.symbols[1].name, "Point");
    assert_eq!(result.symbols[1].kind, BindingKind::ClassName);
}

// ---------------------------------------------------------------------------
// Reference resolution
// ---------------------------------------------------------------------------

#[test]
fn resolves_references_to_declarations() {
    let result = semantic("let value = 1; print(value);");
    assert_eq!(result.unresolved.len(), 1, "`print` is not declared");
    assert_eq!(result.references.len(), 1);
    assert_eq!(result.references[0].name, "value");
    assert!(!result.references[0].is_write);
    assert_eq!(result.symbols[0].reads, 1);
    assert_eq!(result.symbols[0].writes, 0);
}

#[test]
fn resolves_through_the_scope_chain_with_shadowing() {
    let source = "let x = 1; function outer() { let x = 2; return x; } return x;";
    let result = semantic(source);
    assert_eq!(result.unresolved.len(), 0);

    let inner = result
        .symbols
        .iter()
        .find(|s| s.name == "x" && s.kind == BindingKind::Let && s.scope != 0)
        .expect("inner declaration found");
    // Both `x` bindings are read exactly once.
    assert_eq!(inner.reads, 1);
    let outer = result.symbols.iter().find(|s| s.name == "x" && s.scope == 0).expect("outer");
    assert_eq!(outer.reads, 1);
}

#[test]
fn treats_globals_as_declared() {
    let result = semantic("console.log(Math.max(1, 2));");
    assert_eq!(result.unresolved.len(), 0);
    assert_eq!(result.references.len(), 0, "globals are not tracked as references");
}

#[test]
fn custom_global_sets_are_supported() {
    let program = program("widget.render(data);");
    let result = analyze_with_globals(&program, &["widget", "data"]);
    assert_eq!(result.unresolved.len(), 0);

    let strict = analyze_with_globals(&program, &[]);
    assert_eq!(strict.unresolved.len(), 2);
}

// ---------------------------------------------------------------------------
// Undeclared variable detection
// ---------------------------------------------------------------------------

#[test]
fn detects_undeclared_variables() {
    let result = semantic("missing();");
    assert!(result.has_undeclared());
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].name, "missing");
    assert!(!result.unresolved[0].is_write);
}

#[test]
fn detects_assignment_to_an_undeclared_variable() {
    let result = semantic("undeclaredAssign = 1;");
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].name, "undeclaredAssign");
    assert!(result.unresolved[0].is_write);
}

#[test]
fn undeclared_uses_inside_functions_are_reported() {
    let result = semantic("function f() { return notDeclared; }");
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].name, "notDeclared");
}

#[test]
fn typeof_of_an_undeclared_variable_is_not_an_error() {
    // `typeof maybeMissing` is legal JavaScript and does not throw.
    let result = semantic("typeof maybeMissing;");
    assert_eq!(result.unresolved.len(), 0);
}

#[test]
fn reports_undeclared_names_in_nested_expressions() {
    let result = semantic("let a = 1; a = b + c;");
    assert_eq!(result.unresolved.len(), 2);
    let names: Vec<&str> = result.unresolved.iter().map(|u| u.name).collect();
    assert_eq!(names, vec!["b", "c"]);
}

#[test]
fn declared_later_in_the_same_scope_resolves() {
    let result = semantic("function f() { return later; } let later = 1;");
    assert_eq!(result.unresolved.len(), 0, "hoisting makes the binding visible");
}

// ---------------------------------------------------------------------------
// Unused symbols
// ---------------------------------------------------------------------------

#[test]
fn counts_reads_and_writes_separately() {
    let result = semantic("function f() { let x = 1; x = 2; }");
    let x = result.symbols.iter().find(|s| s.name == "x").expect("x declared");
    assert_eq!(x.writes, 1);
    assert_eq!(x.reads, 0);
    assert!(result.unused_symbols().iter().any(|s| s.name == "x"));

    let result = semantic("function f() { let y = 1; y + 1; }");
    let y = result.symbols.iter().find(|s| s.name == "y").expect("y declared");
    assert_eq!(y.reads, 1);
    assert!(result.unused_symbols().iter().all(|s| s.name != "y"));
}

#[test]
fn update_expressions_count_as_a_read_and_a_write() {
    let result = semantic("function f() { let n = 0; n++; return n; }");
    let n = result.symbols.iter().find(|s| s.name == "n").expect("n declared");
    assert_eq!(n.reads, 2, "the update reads the old value and the return reads it again");
    assert_eq!(n.writes, 1);
}

#[test]
fn underscore_prefixed_names_are_never_unused() {
    let result = semantic("function f() { let _ignored = 1; return 2; }");
    let names: Vec<&str> = result.unused_symbols().iter().map(|s| s.name).collect();
    assert_eq!(names, vec!["f"], "only the never-read global function is unused");
}

#[test]
fn unused_symbols_is_a_raw_query_that_includes_globals() {
    // The linter rule filters the global scope; the query itself does not.
    let result = semantic("let entry = 1;");
    let names: Vec<&str> = result.unused_symbols().iter().map(|s| s.name).collect();
    assert_eq!(names, vec!["entry"]);
}

// ---------------------------------------------------------------------------
// Scopes
// ---------------------------------------------------------------------------

#[test]
fn blocks_and_functions_create_their_own_scopes() {
    let result = semantic("{ let inBlock = 1; } function f() { let inFunction = 2; }");
    // global + block + function scope
    assert_eq!(result.scopes.len(), 3);
    assert_eq!(result.scopes[1].kind, ScopeKind::Block);
    assert_eq!(result.scopes[2].kind, ScopeKind::Function);
    assert_eq!(result.scopes[2].parent, Some(0));
}

#[test]
fn for_head_declarations_live_in_their_own_scope() {
    let result = semantic("for (let i = 0; i < 3; i = i + 1) use(i);");
    assert!(result.unresolved.len() >= 1, "`use` is not declared");
    let loop_var = result.symbols.iter().find(|s| s.name == "i").expect("i declared");
    assert_eq!(result.scopes[loop_var.scope].kind, ScopeKind::Block);
}

#[test]
fn class_bodies_have_their_own_scope() {
    let result = semantic("class C { method() { return 1; } }");
    // global + class body + the method's function scope
    assert_eq!(result.scopes.len(), 3);
    assert_eq!(result.scopes[1].kind, ScopeKind::Block);
    assert_eq!(result.scopes[2].kind, ScopeKind::Function);
}

#[test]
fn method_parameters_are_bound_in_a_function_scope() {
    let result = semantic("class C { method(v) { return v; } }");
    let param = result.symbols.iter().find(|s| s.name == "v").expect("parameter bound");
    assert_eq!(result.scopes[param.scope].kind, ScopeKind::Function);
}

#[test]
fn resolve_looks_up_parent_scopes() {
    let result = semantic("let outer = 1; function f() { return outer; }");
    let symbol = result.symbols.iter().find(|s| s.name == "outer").expect("outer declared");
    assert_eq!(result.symbols[symbol.scope].kind, BindingKind::Let);
    assert_eq!(result.resolve(1, "outer"), Some(0));
    assert_eq!(result.resolve(1, "nope"), None);
}

#[test]
fn arrow_parameters_and_bodies_resolve() {
    let result = semantic("const double = (n) => n * 2; double(2);");
    assert_eq!(result.unresolved.len(), 0);
    let param = result.symbols.iter().find(|s| s.name == "n").expect("parameter bound");
    assert_eq!(result.scopes[param.scope].kind, ScopeKind::Function);
}

#[test]
fn analyses_programs_of_every_statement_kind() {
    let source = concat!(
        "let total = 0;\n",
        "for (let i = 0; i < 3; i = i + 1) { total = total + i; }\n",
        "while (total < 10) { total = total + 1; }\n",
        "for (const key in obj) { total = total + obj[key]; }\n",
        "function f(a) { return a; }\n",
        "class C { m() { return f(1); } }\n",
        "if (total > 0) { total = 0; } else { total = 1; }\n",
        "debugger;\n",
        "total = total + 1;\n",
    );
    let result = semantic(source);
    let names: Vec<&str> = result.unresolved.iter().map(|u| u.name).collect();
    assert_eq!(names, vec!["obj", "obj"], "`obj` is read in the head and in the body");
}

#[test]
fn statement_span_helpers_report_the_right_positions() {
    let source = "let a = 1;\n  a;\n";
    let program = program(source);
    let second = program.body[1].span();
    assert_eq!((second.line, second.col), (2, 3));
    assert_eq!(second.text(source), "a;");

    assert!(matches!(stmt("debugger;"), Stmt::Debugger(_)));
    assert!(matches!(stmt("break;"), Stmt::Break(_)));
    assert!(matches!(stmt("continue;"), Stmt::Continue(_)));
    assert!(matches!(stmt(";"), Stmt::Empty(_)));
}

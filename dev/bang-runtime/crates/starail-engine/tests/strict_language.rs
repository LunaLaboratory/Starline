// crash31-04: ES2022 strict-language regressions.
// Strict early errors, strict inheritance, with/eval completion values and
// per-iteration lexical environments.
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host};
use starail_engine::Vm;

struct CaptureHost {
    lines: Rc<RefCell<Vec<String>>>,
}

impl Host for CaptureHost {
    fn call(&mut self, _module: &str, _op: &str, args: &[Value]) -> Value {
        self.lines.borrow_mut().push(
            args.iter()
                .map(display_host_value)
                .collect::<Vec<_>>()
                .join(" "),
        );
        Value::Undefined
    }
}

fn run(src: &str) -> Vec<String> {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

/// Indirect eval of `code`; returns whether a SyntaxError was thrown.
fn is_syntax_error(code: &str) -> bool {
    let src = format!(
        "var g = eval; var ok = false; \
         try {{ g({:?}); }} catch (e) {{ ok = e instanceof SyntaxError; }} \
         console.log(ok);",
        code
    );
    run(&src) == vec!["true"]
}

// ---- strict early errors ----------------------------------------------------

#[test]
fn strict_reserved_word_binding_is_syntax_error() {
    assert!(is_syntax_error("'use strict'; var public = 1;"));
    assert!(is_syntax_error("'use strict'; var implements = 1;"));
    assert!(is_syntax_error("'use strict'; var let = 1;"));
}

#[test]
fn strict_eval_and_arguments_cannot_be_bindings() {
    assert!(is_syntax_error("'use strict'; var eval = 1;"));
    assert!(is_syntax_error("'use strict'; function arguments() {}"));
    assert!(is_syntax_error("'use strict'; function f(eval) {}"));
}

#[test]
fn strict_assignment_to_eval_and_arguments_is_syntax_error() {
    assert!(is_syntax_error("'use strict'; eval = 1;"));
    assert!(is_syntax_error("'use strict'; arguments = 1;"));
    assert!(is_syntax_error("'use strict'; function f() { eval++; }"));
}

#[test]
fn strict_duplicate_parameters_are_syntax_error() {
    assert!(is_syntax_error("'use strict'; function f(a, a) {}"));
    assert!(is_syntax_error("'use strict'; (function (a, a) {});"));
    assert!(is_syntax_error("'use strict'; var f = (a, a) => a;"));
}

#[test]
fn sloppy_counterparts_stay_legal() {
    let out = run(
        "var public = 1; function f(a, a) { return a; } \
         console.log(public, f(1, 2));",
    );
    assert_eq!(out, vec!["1 2"]);
}

// ---- strict inheritance -----------------------------------------------------

#[test]
fn strict_inherited_into_nested_functions() {
    assert!(is_syntax_error("'use strict'; function f() { function g(a, a) {} }"));
    assert!(is_syntax_error("'use strict'; function f() { var g = () => { with({}) {} }; }"));
}

#[test]
fn direct_eval_inherits_caller_strict_for_early_errors() {
    let out = run(
        "function f() { 'use strict'; \
         try { eval('var arguments = 1;'); console.log('no error'); } \
         catch (e) { console.log(e instanceof SyntaxError); } } f();",
    );
    assert_eq!(out, vec!["true"]);
}

// ---- with / eval completion values ------------------------------------------

#[test]
fn empty_with_clears_previous_completion() {
    let out = run("console.log(String(eval('1; with({}) {}')));");
    assert_eq!(out, vec!["undefined"]);
}

#[test]
fn with_body_value_is_completion() {
    let out = run("console.log(eval('2; with({}) { 3; }'));");
    assert_eq!(out, vec!["3"]);
}

#[test]
fn for_init_does_not_become_eval_completion() {
    let out = run("console.log(String(eval('for(false;false;false);')));");
    assert_eq!(out, vec!["undefined"]);
}

#[test]
fn abrupt_empty_with_completion() {
    let out = run(
        "console.log(String(eval('5; do { 6; with({}) { break; } 7; } while (false);'))); \
         console.log(eval('8; do { 9; with({}) { 10; break; } 11; } while (false);'));",
    );
    assert_eq!(out, vec!["undefined", "10"]);
}

// ---- per-iteration environment ----------------------------------------------

#[test]
fn for_in_lexical_binding_does_not_leak_after_loop() {
    let out = run(
        "var seen = 'before'; for (let k in {a: 1, b: 2}) { } \
         console.log(typeof k, seen);",
    );
    assert_eq!(out, vec!["undefined before"]);
}

#[test]
fn for_of_lexical_binding_does_not_leak_after_loop() {
    let out = run(
        "var seen = 'before'; for (let v of [1, 2, 3]) { } \
         console.log(typeof v, seen);",
    );
    assert_eq!(out, vec!["undefined before"]);
}

#[test]
fn per_iteration_bindings_are_still_distinct() {
    let out = run(
        "var f = []; for (let v of [1, 2, 3]) { f.push(function () { return v; }); } \
         console.log(f.map(function (g) { return g(); }).join(',')); \
         var h = []; for (let k in {a: 1, b: 2}) { h.push(function () { return k; }); } \
         console.log(h.map(function (g) { return g(); }).join(','));",
    );
    assert_eq!(out, vec!["1,2,3", "a,b"]);
}

// strict / eval / with の ES 準拠テスト。
// 直接 eval と間接 eval のスコープ・strict 継承、eval の完了値、
// strict の arguments.callee poison-pill、delete 識別子と with の early error、
// with のオブジェクト環境レコード (読み取り・代入・削除・影・入れ子) を検証する。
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

// ---- 直接 eval / 間接 eval --------------------------------------------------

#[test]
fn direct_eval_sees_caller_scope() {
    let out = run("var local = 42; console.log(eval('local'));");
    assert_eq!(out, vec!["42"]);
}

#[test]
fn indirect_eval_uses_global_scope() {
    let out = run(
        "function f() { var local = 42; var g = eval; \
         console.log(g('typeof local'), eval('typeof local')); } f();",
    );
    assert_eq!(out, vec!["undefined number"]);
}

#[test]
fn eval_with_non_string_argument_returns_it_unchanged() {
    let out = run(
        "var a = [1, 2]; var o = {}; \
         console.log(eval(a) === a, eval(3) === 3, eval() === undefined, eval(o) === o);",
    );
    assert_eq!(out, vec!["true true true true"]);
}

#[test]
fn eval_completion_values() {
    let out = run(
        "console.log(String(eval('')), eval('1 + 2'), eval('var x = 4; x * 2;'));",
    );
    assert_eq!(out, vec!["undefined 3 8"]);
}

#[test]
fn eval_completion_of_branching_statements() {
    let out = run("console.log(eval('if (true) { 7; } else { 8; }'));");
    assert_eq!(out, vec!["7"]);
}

#[test]
fn direct_eval_inherits_strict_mode() {
    // strict 呼出元の直接 eval は、コード自身に directive が無くても strict。
    let out = run(
        "function f() { 'use strict'; \
           try { eval('delete zzz'); } catch (e) { console.log(e.name); } \
           try { eval('with ({}) {}'); } catch (e) { console.log(e.name); } \
         } f();",
    );
    assert_eq!(out, vec!["SyntaxError", "SyntaxError"]);
}

#[test]
fn sloppy_direct_eval_allows_delete_identifier() {
    let out = run("console.log(eval('delete zzz'));");
    assert_eq!(out, vec!["true"]);
}

#[test]
fn indirect_eval_honours_its_own_use_strict() {
    let out = run(
        "var g = eval; \
         try { g(\"'use strict'; delete zzz;\"); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["SyntaxError"]);
}

// ---- strict arguments.callee ------------------------------------------------

#[test]
fn sloppy_arguments_callee_is_the_function() {
    let out = run(
        "function f() { return typeof arguments.callee; } \
         console.log(f());",
    );
    assert_eq!(out, vec!["function"]);
}

#[test]
fn strict_arguments_callee_is_a_poison_pill() {
    let out = run(
        "function f() { 'use strict'; \
           try { arguments.callee; } catch (e) { console.log(e.name); } \
         } f();",
    );
    assert_eq!(out, vec!["TypeError"]);
}

#[test]
fn strict_function_arguments_callee_through_nested_call() {
    let out = run(
        "function outer() { 'use strict'; \
           function inner() { try { return arguments.callee; } catch (e) { return e.name; } } \
           return inner(); \
         } console.log(outer());",
    );
    assert_eq!(out, vec!["TypeError"]);
}

// ---- delete 識別子 ----------------------------------------------------------

#[test]
fn delete_identifier_in_sloppy_mode() {
    let out = run("var x = 1; console.log(delete x, delete undeclared);");
    assert_eq!(out, vec!["false true"]);
}

#[test]
fn delete_identifier_in_strict_program_is_an_early_error() {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines });
    let err = vm.run_source("'use strict'; delete x;").unwrap_err();
    assert!(
        err.contains("SyntaxError"),
        "expected an early SyntaxError, got: {err}"
    );
}

#[test]
fn delete_identifier_in_strict_function_is_an_early_error() {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines });
    let err = vm
        .run_source("function f() { 'use strict'; delete x; }")
        .unwrap_err();
    assert!(
        err.contains("SyntaxError"),
        "expected an early SyntaxError, got: {err}"
    );
}

// ---- with ------------------------------------------------------------------

#[test]
fn with_reads_and_writes_object_properties() {
    let out = run(
        "var o = { a: 1 }; with (o) { a = 7; console.log(a); } console.log(o.a);",
    );
    assert_eq!(out, vec!["7", "7"]);
}

#[test]
fn with_object_shadows_outer_bindings() {
    let out = run("var a = 9; var o = { a: 1 }; with (o) { console.log(a); } console.log(a);");
    assert_eq!(out, vec!["1", "9"]);
}

#[test]
fn with_falls_through_for_missing_properties() {
    let out = run("var x = 5; var o = {}; with (o) { console.log(x); }");
    assert_eq!(out, vec!["5"]);
}

#[test]
fn nested_with_innermost_object_wins() {
    let out = run(
        "var o = { a: 1 }; var p = { a: 2, b: 3 }; \
         with (o) { with (p) { console.log(a, b); } console.log(a); }",
    );
    assert_eq!(out, vec!["2 3", "1"]);
}

#[test]
fn with_delete_removes_property() {
    let out = run(
        "var o = { a: 1 }; with (o) { console.log(delete a); } console.log(o.a);",
    );
    assert_eq!(out, vec!["true", "undefined"]);
}

#[test]
fn with_object_expression_is_evaluated_once() {
    let out = run(
        "var n = 0; function make() { n++; return { v: 10 }; } \
         with (make()) { console.log(v, v); } console.log(n);",
    );
    assert_eq!(out, vec!["10 10", "1"]);
}

#[test]
fn with_null_or_undefined_throws_type_error() {
    let out = run(
        "try { with (null) { } } catch (e) { console.log(e.name); } \
         try { with (undefined) { } } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError"]);
}

#[test]
fn with_in_strict_program_is_an_early_error() {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines });
    let err = vm.run_source("'use strict'; with ({}) {}").unwrap_err();
    assert!(
        err.contains("SyntaxError"),
        "expected an early SyntaxError, got: {err}"
    );
}

#[test]
fn with_in_strict_function_is_an_early_error() {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines });
    let err = vm
        .run_source("function f() { 'use strict'; with ({}) {} }")
        .unwrap_err();
    assert!(
        err.contains("SyntaxError"),
        "expected an early SyntaxError, got: {err}"
    );
}

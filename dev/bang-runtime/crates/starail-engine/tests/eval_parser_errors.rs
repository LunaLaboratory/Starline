// haku30-15: strict eval parser early errors / negative-phase regressions.
//
// strict がソース文本身から分かる早期エラーは parse 段階で検出し、
// Test262 の `negative: phase: parse` と一致させる。eval は呼出元 strict を
// 継承し、sloppy 直接 eval の `var arguments` は EvalDeclarationInstantiation
// の束縛規則で拒否する。
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::test262_manifest::{observe_negative, NegativeExpectation};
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
    let mut vm = Vm::new(CaptureHost {
        lines: lines.clone(),
    });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

fn source_error(src: &str) -> String {
    let mut vm = Vm::new(CaptureHost {
        lines: Rc::new(RefCell::new(Vec::new())),
    });
    vm.run_source(src).unwrap_err()
}

fn is_syntax_error(code: &str) -> bool {
    let src = format!(
        "var g = eval; var ok = false; \
         try {{ g({:?}); }} catch (e) {{ ok = e instanceof SyntaxError; }} \
         console.log(ok);",
        code
    );
    run(&src) == vec!["true"]
}

fn parse_error(src: &str) -> starail_engine::test262_manifest::NegativeObservation {
    let obs = observe_negative(src);
    assert_eq!(obs.phase, "parse", "expected parse phase, got {obs:?}");
    assert_eq!(
        obs.error_class, "SyntaxError",
        "expected SyntaxError, got {obs:?}"
    );
    obs
}

// ---- parse-phase strict early errors ----------------------------------------

#[test]
fn strict_delete_identifier_is_a_parse_phase_syntax_error() {
    let obs = parse_error("'use strict'; delete x;");
    let expected = NegativeExpectation {
        phase: "parse".to_string(),
        error_class: "SyntaxError".to_string(),
    };
    assert!(obs.matches(&expected));
    assert!(source_error("'use strict'; delete x;").contains("SyntaxError"));
}

#[test]
fn parenthesized_delete_identifier_is_also_a_parse_phase_error() {
    parse_error("'use strict'; delete ((x));");
    parse_error("function f() { 'use strict'; delete (x); }");
}

#[test]
fn strict_eval_and_arguments_bindings_are_parse_phase_errors() {
    parse_error("'use strict'; var eval = 1;");
    parse_error("'use strict'; var arguments = 1;");
    parse_error("'use strict'; function arguments() {}");
    parse_error("'use strict'; function f(eval) {}");
    parse_error("'use strict'; try {} catch (eval) {}");
}

#[test]
fn strict_assignment_to_eval_and_arguments_are_parse_phase_errors() {
    parse_error("'use strict'; eval = 1;");
    parse_error("'use strict'; arguments = 1;");
    parse_error("'use strict'; function f() { eval++; }");
}

#[test]
fn strict_with_and_duplicate_parameters_are_parse_phase_errors() {
    parse_error("'use strict'; with ({}) {}");
    parse_error("'use strict'; function f(a, a) {}");
}

#[test]
fn sloppy_counterparts_are_not_parse_errors() {
    for src in [
        "delete x;",
        "var eval = 1;",
        "function f(a, a) { return a; }",
    ] {
        let obs = observe_negative(src);
        assert_ne!(obs.phase, "parse", "sloppy source rejected at parse: {src}");
    }
    assert_eq!(run("var x = 1; console.log(delete x);"), vec!["false"]);
}

// ---- eval の strict 継承 ------------------------------------------------------

#[test]
fn direct_eval_with_own_strict_directive_rejects_delete_identifier() {
    assert!(is_syntax_error("'use strict'; delete zzz;"));
    assert!(is_syntax_error("'use strict'; delete (zzz);"));
    assert!(is_syntax_error("'use strict'; var eval = 1;"));
}

#[test]
fn direct_eval_inherits_caller_strict_for_parser_early_errors() {
    let out = run("function f() { 'use strict'; \
         try { eval('delete zzz'); console.log('bad'); } \
         catch (e) { console.log(e instanceof SyntaxError); } \
         try { eval('var arguments = 1;'); console.log('bad'); } \
         catch (e) { console.log(e instanceof SyntaxError); } } f();");
    assert_eq!(out, vec!["true", "true"]);
}

#[test]
fn sloppy_direct_eval_still_allows_delete_identifier() {
    assert_eq!(run("console.log(eval('delete zzz'));"), vec!["true"]);
}

// ---- EvalDeclarationInstantiation: arguments -------------------------------

#[test]
fn eval_var_arguments_rejected_with_arguments_parameter() {
    let out = run("function f(arguments, p = eval('var arguments')) {} \
         try { f(); console.log('bad'); } catch (e) { console.log(e.name); }");
    assert_eq!(out, vec!["SyntaxError"]);
}

#[test]
fn eval_var_arguments_rejected_with_lexical_arguments_in_body() {
    let out = run("function f(p = eval('var arguments')) { let arguments; } \
         try { f(); console.log('bad'); } catch (e) { console.log(e.name); }");
    assert_eq!(out, vec!["SyntaxError"]);
}

#[test]
fn eval_var_arguments_rejected_in_generator_with_arguments_parameter() {
    let out = run("function* g(arguments, p = eval('var arguments')) {} \
         try { g().next(); console.log('bad'); } catch (e) { console.log(e.name); }");
    assert_eq!(out, vec!["SyntaxError"]);
}

#[test]
fn eval_var_arguments_rejected_from_arrow_caller() {
    let out = run("var f = (p = eval('var arguments')) => p; \
         try { f(); console.log('bad'); } catch (e) { console.log(e.name); }");
    assert_eq!(out, vec!["SyntaxError"]);
}

#[test]
fn eval_var_arguments_allowed_in_plain_sloppy_function() {
    let out =
        run("function f() { return eval('var arguments = 1; arguments'); } console.log(f());");
    assert_eq!(out, vec!["1"]);
}

#[test]
fn eval_var_other_name_is_unaffected() {
    let out =
        run("function f(arguments) { return eval('var other = 3; other'); } console.log(f());");
    assert_eq!(out, vec!["3"]);
}

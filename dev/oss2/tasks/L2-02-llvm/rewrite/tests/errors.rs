//! Error tests: every failure mode the crate has, reported as a value rather
//! than a panic or a silent wrong answer.

mod common;

use llvmmini::codegen::CodegenError;
use llvmmini::driver::{compile, CompileError};
use llvmmini::interp::{Interp, Limits, RunError};
use llvmmini::lexer::LexError;
use llvmmini::parser::ParseError;

fn lex_err(src: &str) -> LexError {
    llvmmini::lexer::lex(src).unwrap_err()
}

fn parse_err(src: &str) -> ParseError {
    llvmmini::parser::parse(src).unwrap_err()
}

fn codegen_err(src: &str) -> CodegenError {
    let tops = llvmmini::parser::parse(src).unwrap();
    llvmmini::codegen::codegen("t", &tops).unwrap_err()
}

// ---- lexer ---------------------------------------------------------------

#[test]
fn an_unexpected_character_is_reported() {
    let e = lex_err("1 + @");
    assert_eq!(e.message, "unexpected character `@`");
    assert_eq!(e.line, 1);
    assert!(e.to_string().contains("line 1"));
}

#[test]
fn the_line_number_of_a_late_error_is_correct() {
    let e = lex_err("1 + 1;\n2 + 3;\n4 + $");
    assert_eq!(e.line, 3);
}

#[test]
fn an_undersized_literal_is_accepted() {
    assert!(llvmmini::lexer::lex("0").is_ok());
}

// ---- parser --------------------------------------------------------------

#[test]
fn a_trailing_operator_is_reported() {
    let e = parse_err("1 + ;");
    assert!(e.message.contains("expected expression"), "{}", e.message);
}

#[test]
fn an_if_without_else_is_reported() {
    let e = parse_err("if 1 then 2");
    assert!(e.message.contains("else"), "{}", e.message);
}

#[test]
fn a_for_without_in_is_reported() {
    let e = parse_err("for i = 0, 3");
    assert!(e.message.contains("in"), "{}", e.message);
}

#[test]
fn a_var_without_in_is_reported() {
    let e = parse_err("var a = 1");
    assert!(e.message.contains("in"), "{}", e.message);
}

#[test]
fn a_call_without_a_closing_paren_is_reported() {
    let e = parse_err("f(1, 2");
    assert!(e.message.contains(')'), "{}", e.message);
}

#[test]
fn a_def_missing_its_body_is_rejected() {
    // `def f(x)` has a valid prototype, so the error comes from the expression.
    let e = parse_err("def f(x)");
    assert!(e.message.contains("expected expression"), "{}", e.message);
}

#[test]
fn a_bad_prototype_is_rejected() {
    let e = parse_err("def (x)");
    assert!(!e.message.is_empty());
}

#[test]
fn empty_source_parses_to_nothing() {
    let tops = llvmmini::parser::parse("").unwrap();
    assert!(tops.is_empty());
}

#[test]
fn comments_only_is_empty() {
    let tops = llvmmini::parser::parse("# nothing here\n# nor here").unwrap();
    assert!(tops.is_empty());
}

// ---- codegen -------------------------------------------------------------

#[test]
fn an_unknown_variable_is_rejected() {
    assert_eq!(
        codegen_err("y + 1;"),
        CodegenError::UnknownVariable("y".into())
    );
}

#[test]
fn an_unknown_function_is_rejected() {
    assert_eq!(
        codegen_err("def f(x) ghost(x);"),
        CodegenError::UnknownFunction("ghost".into())
    );
}

#[test]
fn the_wrong_argument_count_is_rejected() {
    let src = "def a(x) x; def b(y) a(y, y);";
    assert_eq!(
        codegen_err(src),
        CodegenError::ArityMismatch {
            name: "a".into(),
            expected: 1,
            got: 2
        }
    );
}

#[test]
fn duplicate_definitions_are_rejected() {
    assert_eq!(
        codegen_err("def f(x) x; def f(y) y;"),
        CodegenError::DuplicateFunction("f".into())
    );
}

#[test]
fn a_definition_and_an_extern_with_the_same_name_are_rejected() {
    assert_eq!(
        codegen_err("def f(x) x; extern f(y);"),
        CodegenError::DuplicateFunction("f".into())
    );
}

#[test]
fn error_messages_are_readable() {
    let cases = [
        "y + 1;",
        "def f(x) ghost(x);",
        "def a(x) x; def b(y) a(y, y);",
        "def f(x) x; def f(y) y;",
    ];
    for src in cases {
        let e = codegen_err(src);
        assert!(!e.to_string().is_empty());
    }
}

// ---- driver-level error wrapping ----------------------------------------

#[test]
fn compile_reports_which_stage_failed() {
    let e = compile("1 + ;").unwrap_err();
    assert!(matches!(e, CompileError::Parse(_)), "{e}");
    assert_eq!(
        compile("y;").unwrap_err().to_string(),
        "unknown variable `y`"
    );

    // `1 / 0` is *valid* IR: constant folding deliberately refuses to fold a
    // division by zero, leaving it to trap at run time. So it compiles fine,
    // and the failure is produced by the interpreter rather than the compiler.
    compile("def f() 1 / 0;").unwrap();
    let m = compile("def f(x) x / 0;").unwrap();
    assert!(llvmmini::emit::emit_module(&m).contains("sdiv"));
}

#[test]
fn the_verify_error_lists_every_problem() {
    // The code generator must never emit this, so build the bad IR by hand:
    // a block that falls off the end without a terminator.
    let mut f = llvmmini::ir::Function::new("f", vec![]);
    f.blocks.push(llvmmini::ir::Block::new("entry"));
    let m = llvmmini::ir::Module {
        source: "hand".into(),
        functions: vec![f],
    };
    let errs = llvmmini::verifier::verify_module(&m).unwrap_err();
    assert!(!errs.is_empty());
    for e in &errs {
        assert!(!e.is_empty(), "empty problem string");
    }
}

// ---- runtime ------------------------------------------------------------

#[test]
fn division_by_zero_traps_on_both_levels() {
    for call in ["ast", "ir"] {
        let tops = llvmmini::parser::parse("def d(x) x / 0; d(1);").unwrap();
        let m = llvmmini::codegen::codegen("t", &tops).unwrap();
        let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
        let mut i = Interp::from_parts(&tops, m, Limits::default());
        let e = if call == "ast" {
            i.call_ast(&name, &[]).unwrap_err()
        } else {
            i.call_ir(&name, &[]).unwrap_err()
        };
        assert_eq!(e, RunError::DivByZero, "{call} level");
    }
}

#[test]
fn remainder_by_zero_traps() {
    // `SRem` has no source syntax (the language has no `%`), so build the IR
    // by hand: `define i64 @r(x) { entry: %v1 = srem i64 %v0, 0 ; ret i64 %v1 }`
    let mut f = llvmmini::ir::Function::new("r", vec!["x".to_string()]);
    let mut entry = llvmmini::ir::Block::new("entry");
    entry.insts.push(llvmmini::ir::Inst {
        result: Some(1),
        kind: llvmmini::ir::Kind::SRem(
            llvmmini::ir::Value::Argument(0),
            llvmmini::ir::Value::Constant(0),
        ),
    });
    entry.insts.push(llvmmini::ir::Inst {
        result: None,
        kind: llvmmini::ir::Kind::Ret(llvmmini::ir::Value::InstResult(1)),
    });
    f.blocks.push(entry);
    f.next_value = 2;
    let m = llvmmini::ir::Module {
        source: "hand".into(),
        functions: vec![f],
    };
    let mut i = Interp::from_parts(&[], m, Limits::default());
    assert_eq!(i.call_ir_ref(&0, &[1]).unwrap_err(), RunError::DivByZero);
}

#[test]
fn run_error_display_covers_every_variant() {
    let variants = [
        RunError::UnknownFunction("f".into()),
        RunError::ArityMismatch { name: "f".into(), expected: 1, got: 2 },
        RunError::UnknownVariable("v".into()),
        RunError::DivByZero,
        RunError::CallDepthExceeded,
        RunError::StepBudgetExceeded,
        RunError::NoBody("n".into()),
        RunError::MissingTerminator("b".into()),
    ];
    for v in variants {
        assert!(!v.to_string().is_empty(), "{v:?} printed nothing");
    }
}

#[test]
fn interp_error_display_covers_every_variant() {
    let variants = [
        llvmmini::interp::InterpError::Run(RunError::DivByZero),
        llvmmini::interp::InterpError::Disagreed { ast: 1, ir: 2 },
    ];
    for v in variants {
        assert!(!v.to_string().is_empty(), "{v:?}");
    }
}

#[test]
fn a_wrong_arity_call_at_runtime_is_a_clean_error() {
    let tops = llvmmini::parser::parse("def f(a, b) a + b; 1;").unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let mut i = Interp::from_parts(&tops, m, Limits::default());
    let e = i.call_ir("f", &[1]).unwrap_err();
    assert!(matches!(e, RunError::ArityMismatch { .. }));
}

#[test]
fn calling_an_unrunnable_function_is_a_clean_error() {
    let tops = llvmmini::parser::parse("extern h(a); 1;").unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let mut i = Interp::from_parts(&tops, m, Limits::default());
    let e = i.call_ir("h", &[1]).unwrap_err();
    assert_eq!(e, RunError::NoBody("h".into()));
}

#[test]
fn the_interp_error_type_implements_std_error() {
    let e: Box<dyn std::error::Error> =
        Box::new(llvmmini::interp::InterpError::Run(RunError::DivByZero));
    assert!(!e.to_string().is_empty());
}

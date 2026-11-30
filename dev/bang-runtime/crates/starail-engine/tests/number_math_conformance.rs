// ES2022 Number / Math builtins, coercion and descriptor conformance.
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
        .unwrap_or_else(|e| panic!("execution error: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn math_functions_basic() {
    let out = run(
        "console.log(Math.abs(-5)); \
         console.log(Math.floor(1.9)); \
         console.log(Math.ceil(-1.2)); \
         console.log(Math.round(2.5)); \
         console.log(Math.trunc(-1.9)); \
         console.log(Math.sign(-7));",
    );
    assert_eq!(out, vec!["5", "1", "-1", "3", "-1", "-1"]);
}

#[test]
fn math_coerces_arguments() {
    let out = run(
        "console.log(Math.abs('-5') === 5); \
         console.log(Math.floor(true) === 1); \
         console.log(Math.max('2', null, '3') === 3); \
         console.log(Number.isNaN(Math.min(1, NaN))); \
         console.log(Number('0x10') === 16); \
         console.log(Number('Infinity') === Infinity); \
         console.log(Number('') === 0);",
    );
    assert_eq!(
        out,
        vec!["true", "true", "true", "true", "true", "true", "true"]
    );
}

#[test]
fn math_constants_present_and_descriptors() {
    let out = run(
        "console.log(Math.PI > 3.14 && Math.PI < 3.15); \
         console.log(Math.E > 2.7 && Math.E < 2.8); \
         console.log(Math.SQRT2 > 1.41); \
         console.log(Object.getOwnPropertyDescriptor(Math, 'PI').writable); \
         console.log(Object.keys(Math).length === 0); \
         console.log(typeof Math.hypot);",
    );
    assert_eq!(
        out,
        vec!["true", "true", "true", "false", "true", "function"]
    );
}

#[test]
fn number_static_methods() {
    let out = run(
        "console.log(Number.isFinite(1)); \
         console.log(Number.isFinite('1')); \
         console.log(Number.isNaN(NaN)); \
         console.log(Number.isNaN('x')); \
         console.log(Number.isInteger(2.0)); \
         console.log(Number.isInteger(2.5)); \
         console.log(Number.isSafeInteger(9007199254740991)); \
         console.log(Number.isSafeInteger(9007199254740992));",
    );
    assert_eq!(
        out,
        vec!["true", "false", "true", "false", "true", "false", "true", "false"]
    );
}

#[test]
fn number_parse_methods() {
    let out = run(
        "console.log(Number.parseInt('0x10')); \
         console.log(Number.parseInt('10', 2)); \
         console.log(Number.parseInt('12px')); \
         console.log(Number.parseInt('x12')); \
         console.log(Number.parseFloat('3.14xyz')); \
         console.log(Number.parseFloat('  -0.5e2')); \
         console.log(Number.parseInt('11', 37));",
    );
    assert_eq!(out, vec!["16", "2", "12", "NaN", "3.14", "-50", "NaN"]);
}

#[test]
fn number_constants() {
    let out = run(
        "console.log(Number.MAX_SAFE_INTEGER === 9007199254740991); \
         console.log(Number.MIN_SAFE_INTEGER === -9007199254740991); \
         console.log(Number.EPSILON > 0); \
         console.log(Number.MAX_VALUE > 1e308); \
         console.log(Number.MIN_VALUE > 0); \
         console.log(Object.is(Number.NaN, NaN)); \
         console.log(Number.POSITIVE_INFINITY === Infinity); \
         console.log(Object.getOwnPropertyDescriptor(Number, 'MAX_VALUE').writable);",
    );
    assert_eq!(
        out,
        vec!["true", "true", "true", "true", "true", "true", "true", "false"]
    );
}

#[test]
fn number_prototype_methods() {
    let out = run(
        "console.log((255).toString(16)); \
         console.log((5).toString()); \
         console.log((0.5).toString(2)); \
         console.log((7).valueOf()); \
         console.log((-0).toString()); \
         console.log((1.5).toFixed(2)); \
         console.log((0.615).toFixed(2)); \
         console.log((1.2345).toExponential(2)); \
         console.log((123.45).toPrecision(4));",
    );
    assert_eq!(
        out,
        vec!["ff", "5", "0.1", "7", "0", "1.50", "0.61", "1.23e+0", "123.5"]
    );
}

#[test]
fn prototype_method_can_be_called_with_this() {
    let out = run("console.log(Number.prototype.toFixed.call(1.5, 2));");
    assert_eq!(out, vec!["1.50"]);
}

#[test]
fn descriptors_and_enumeration() {
    let out = run(
        "console.log(Object.getOwnPropertyDescriptor(Math, 'abs').enumerable); \
         console.log(Object.getOwnPropertyDescriptor(Number, 'parseInt').enumerable); \
         console.log(Object.getOwnPropertyDescriptor(Number.prototype, 'toFixed').enumerable); \
         console.log(Object.keys(Number.prototype).indexOf('toFixed') === -1); \
         console.log(typeof Number.prototype.toFixed); \
         console.log(Object.prototype.toString.call(Math) === '[object Math]');",
    );
    assert_eq!(
        out,
        vec!["false", "false", "false", "true", "function", "true"]
    );
}

#[test]
fn negative_zero_nan_infinity() {
    let out = run(
        "console.log(Object.is(Math.round(-0.5), -0)); \
         console.log(Object.is(Math.min(0, -0), -0)); \
         console.log(Object.is(Math.max(0, -0), 0)); \
         console.log(Object.is(Math.sign(-0), -0)); \
         console.log(Math.pow(-0, -1) === -Infinity); \
         console.log(Number.isNaN(Math.pow(-1, 0.5))); \
         console.log(Math.abs(-0) > 0); \
         console.log(Object.is(1 / Math.pow(0, -1), 0));",
    );
    assert_eq!(
        out,
        vec!["true", "true", "true", "true", "true", "true", "false", "true"]
    );
}

#[test]
fn math_bit_and_rounding_helpers() {
    let out = run(
        "console.log(Math.clz32(1) === 31); \
         console.log(Math.clz32(0) === 32); \
         console.log(Math.imul(0xffffffff, 2) === -2); \
         console.log(Math.fround(1.1) !== 1.1); \
         console.log(Math.hypot(3, 4) === 5); \
         console.log(Math.hypot() === 0); \
         console.log(Math.abs(Math.log2(8) - 3) < 1e-12); \
         console.log(Math.abs(Math.log10(1000) - 3) < 1e-12); \
         console.log(Math.cbrt(27) > 2.99 && Math.cbrt(27) < 3.01);",
    );
    assert_eq!(out, vec!["true"; 9]);
}

#[test]
fn number_wrapper_object() {
    let out = run(
        "const n = new Number(42); \
         console.log(typeof n); \
         console.log(n.valueOf()); \
         console.log(n.toString()); \
         console.log(n.toFixed(1)); \
         console.log(n instanceof Number);",
    );
    assert_eq!(out, vec!["object", "42", "42", "42.0", "true"]);
}

#[test]
fn math_random_is_unit_interval() {
    let out = run(
        "let ok = true; \
         for (let i = 0; i < 50; i++) { const r = Math.random(); if (!(r >= 0 && r < 1)) ok = false; } \
         console.log(ok);",
    );
    assert_eq!(out, vec!["true"]);
}

// ---- Test262 Number/Math regressions (crash31-12) ----

#[test]
fn to_precision_uses_significant_digits_and_thresholds() {
    let out = run(
        "console.log((123.45).toPrecision(3)); \
         console.log((7).toPrecision(1)); \
         console.log((7).toPrecision(2)); \
         console.log((1e-7).toPrecision(2)); \
         console.log((9.999).toPrecision(2)); \
         console.log((0.0012345).toPrecision(2)); \
         console.log((100).toPrecision(7)); \
         console.log((1).toPrecision(undefined)); \
         console.log(NaN.toPrecision(undefined));",
    );
    assert_eq!(
        out,
        vec!["123", "7", "7.0", "1.0e-7", "10", "0.0012", "100.0000", "1", "NaN"]
    );
}

#[test]
fn to_exponential_rounding_and_argument_validation() {
    let out = run(
        "console.log((25).toExponential(0)); \
         console.log((123.456).toExponential(3)); \
         console.log((0.9999).toExponential(2)); \
         console.log((1.2345).toExponential()); \
         console.log((123.456).toExponential(undefined)); \
         console.log((1).toExponential(undefined)); \
         console.log((function(){ try { (3).toExponential(-1); return 'no'; } catch (e) { return e.name; } })());",
    );
    assert_eq!(
        out,
        vec![
            "3e+1", "1.235e+2", "1.00e+0", "1.2345e+0", "1.23456e+2", "1e+0", "RangeError"
        ]
    );
}

#[test]
fn math_round_edge_cases() {
    let out = run(
        "console.log(Object.is(Math.round(-0.5), -0)); \
         console.log(Object.is(Math.round(-0.25), -0)); \
         console.log(1 / Math.round(0.5 - Number.EPSILON / 4) === Infinity); \
         console.log(Math.round(-1.5)); \
         console.log(Math.round(2.5)); \
         console.log(Math.round(9007199254740991) === 9007199254740991);",
    );
    assert_eq!(out, vec!["true", "true", "true", "-1", "3", "true"]);
}

#[test]
fn string_to_number_rejects_signed_radix_prefixes() {
    let out = run(
        "console.log(Number.isNaN(Number('+0x10'))); \
         console.log(Number.isNaN(Number('-0b10'))); \
         console.log(Number('0x10') === 16); \
         console.log(parseInt('+0x10') === 16);",
    );
    assert_eq!(out, vec!["true", "true", "true", "true"]);
}

#[test]
fn min_value_subnormal_and_pow_unit_bases() {
    let out = run(
        "console.log(Number.MIN_VALUE === 5e-324); \
         console.log(Number.MIN_VALUE / 2 === 0); \
         console.log(Number.isNaN(Math.pow(-1, Infinity))); \
         console.log(Number.isNaN(Math.pow(-1, -Infinity)));",
    );
    assert_eq!(out, vec!["true", "true", "true", "true"]);
}

#[test]
fn number_prototype_is_number_object_and_builtin_descriptors() {
    let out = run(
        "console.log(Number.prototype.toFixed(2)); \
         console.log((123).toString(16)); \
         console.log(Math.abs.length === 1); \
         console.log(Math.max.length === 2); \
         console.log(Math.random.length === 0); \
         console.log(Number.parseInt.length === 2); \
         console.log(Object.getOwnPropertyDescriptor(Math.abs, 'name').value); \
         console.log(Object.getOwnPropertyDescriptor(Math.PI, 'configurable'));",
    );
    assert_eq!(
        out,
        vec!["0.00", "7b", "true", "true", "true", "true", "abs", "undefined"]
    );
}

#[test]
fn global_numeric_helpers_are_available() {
    let out = run(
        "console.log(parseInt('42') === 42); \
         console.log(parseFloat('3.5') === 3.5); \
         console.log(isFinite('1') === true); \
         console.log(isFinite('x') === false); \
         console.log(isNaN('x') === true); \
         console.log(isNaN(1) === false);",
    );
    assert_eq!(out, vec!["true"; 6]);
}

#[test]
fn non_finite_formatting_ignores_out_of_range_digits() {
    let out = run(
        "console.log(Infinity.toExponential(1000)); \
         console.log((-Infinity).toPrecision(1000)); \
         console.log(NaN.toExponential(1000)); \
         console.log(NaN.toPrecision(1000));",
    );
    assert_eq!(out, vec!["Infinity", "-Infinity", "NaN", "NaN"]);
}

#[test]
fn builtin_own_properties_are_configurable() {
    let out = run(
        "console.log(Math.abs.hasOwnProperty('length')); \
         console.log(delete Math.abs.length); \
         console.log(Object.getOwnPropertyDescriptor(Math.abs, 'length') === undefined); \
         console.log(Number.hasOwnProperty('MAX_VALUE'));",
    );
    assert_eq!(out, vec!["true", "true", "true", "true"]);
}

#[test]
fn math_min_max_coerce_all_arguments() {
    let out = run(
        "let calls = 0; \
         const obj = { valueOf: function() { calls++; return 5; } }; \
         console.log(Math.min(NaN, obj)); \
         console.log(calls); \
         calls = 0; \
         console.log(Math.max(NaN, obj)); \
         console.log(calls);",
    );
    assert_eq!(out, vec!["NaN", "1", "NaN", "1"]);
}


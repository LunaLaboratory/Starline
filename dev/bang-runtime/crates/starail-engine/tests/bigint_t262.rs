// Test262 `test/built-ins/BigInt` 由来の ES2022 回帰。
// ToBigInt  coercion / ToIndex / Number(bigint) / wrapper / prototype / radix。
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

#[test]
fn as_int_n_applies_to_bigint_to_value() {
    let out = run(
        "console.log(BigInt.asIntN(2, false), BigInt.asIntN(2, true), \
                     BigInt.asIntN(2, '1'), BigInt.asIntN(2, ''), \
                     BigInt.asIntN(2, [1]), BigInt.asIntN(3, '0xa'));",
    );
    assert_eq!(out, vec!["0 1 1 0 1 2"]);
}

#[test]
fn as_int_n_value_errors_follow_to_bigint() {
    let out = run(
        "for (const e of ['BigInt.asIntN(0, 0)', 'BigInt.asIntN(0, 1.5)', \
                          'BigInt.asIntN(0, undefined)', 'BigInt.asIntN(0, \\'a\\')']) { \
           try { eval(e); console.log('bad'); } catch (err) { console.log(err.name); } \
         }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError", "SyntaxError"]);
}

#[test]
fn as_int_n_bits_unwraps_primitive_wrappers() {
    let out = run(
        "console.log(BigInt.asIntN(Object(0), 1n), BigInt.asIntN(Object(true), 1n), \
                     BigInt.asIntN(Object('1'), 1n));",
    );
    assert_eq!(out, vec!["0 -1 -1"]);
}

#[test]
fn as_int_n_bits_rejects_bigint_after_to_primitive() {
    let out = run(
        "for (const e of ['BigInt.asIntN(Object(0n), 0n)', \
                          'BigInt.asIntN({[Symbol.toPrimitive](){return 0n}}, 0n)', \
                          'BigInt.asIntN({valueOf(){return 0n}}, 0n)']) { \
           try { eval(e); console.log('bad'); } catch (err) { console.log(err.name); } \
         }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

#[test]
fn as_int_n_coerces_bits_before_value() {
    let out = run(
        "var i = 0; \
         var bits = { valueOf(){ console.log('bits' + i); i++; return 0; } }; \
         var val = { valueOf(){ console.log('val' + i); i++; return 0n; } }; \
         BigInt.asIntN(bits, val); console.log(i);",
    );
    assert_eq!(out, vec!["bits0", "val1", "2"]);
}

#[test]
fn number_constructor_rounds_bigint() {
    let out = run("console.log(Number(1n), Number(-2n), Number(9007199254740993n));");
    assert_eq!(out, vec!["1 -2 9007199254740992"]);
}

#[test]
fn bigint_wrapper_supports_value_of_and_methods() {
    let out = run(
        "var w = Object(0n); \
         console.log(BigInt.prototype.valueOf.call(w), w.valueOf(), w.toString(), \
                     BigInt.asIntN(2, w));",
    );
    assert_eq!(out, vec!["0 0 0 0"]);
}

#[test]
fn bigint_constructor_prototype_and_static_members() {
    let out = run(
        "console.log(Object.getPrototypeOf(BigInt) === Function.prototype, \
                     typeof Function, BigInt.hasOwnProperty('parseInt'));",
    );
    assert_eq!(out, vec!["true function false"]);
}

#[test]
fn symbol_wrapper_and_non_callable_to_primitive_are_type_errors() {
    let out = run(
        "for (const e of ['BigInt.asIntN(0, Object(Symbol()))', \
                          'BigInt.asIntN(0, {[Symbol.toPrimitive]: 1})', \
                          'BigInt.asIntN(Object(Symbol()), 0n)']) { \
           try { eval(e); console.log('bad'); } catch (err) { console.log(err.name); } \
         }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

#[test]
fn bigint_update_operators() {
    let out = run(
        "let i = 10n; i++; console.log(i); \
         let j = 10n; j--; console.log(j); \
         let k = 1n; console.log(++k, k);",
    );
    assert_eq!(out, vec!["11", "9", "2 2"]);
}

#[test]
fn to_index_plain_object_uses_object_prototype_tostring() {
    let out = run("console.log(BigInt.asIntN({}, 1n));");
    assert_eq!(out, vec!["0"]);
}

#[test]
fn bigint_to_string_radix_to_primitive_error() {
    let out = run(
        "try { (0n).toString(0n); console.log('bad'); } catch (e) { console.log(e.name); } \
         try { (0n).toString({valueOf: undefined, toString: undefined}); console.log('bad'); } \
         catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError"]);
}

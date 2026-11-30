// ES2022 BigInt 意味論の網羅的検証。
// リテラル・型変換・算術 (符号/ゼロ)・べき乗・比較・asIntN/asUintN・
// TypedArray 連携・prototype/descriptor 公開。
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
fn literal_separators_and_radix_prefixes() {
    let out = run("console.log(1_000n, 0xffn, 0b1010n, 0o17n, 123n);");
    assert_eq!(out, vec!["1000 255 10 15 123"]);
}

#[test]
fn string_to_bigint_grammar() {
    // A leading sign is only valid for decimal literals; non-decimal literals
    // (0x/0b/0o) cannot carry one (ES2022 StringToBigInt).
    let out = run(
        "console.log(BigInt('  -42  '), BigInt('0x10'), BigInt('0b11'), BigInt('0o7'), BigInt('01')); \
         for (const s of ['+0x10', '-0x1']) { \
           try { BigInt(s); console.log('bad'); } catch (e) { console.log(e.name); } \
         }",
    );
    assert_eq!(out, vec!["-42 16 3 7 1", "SyntaxError", "SyntaxError"]);
}

#[test]
fn string_to_bigint_rejects_separators_and_fragments() {
    let out = run(
        "for (const s of ['1_0', '1.5', '0x', '12abc', 'Infinity', 'NaN', '++1', '+', '-0XFFab', '00o']) { \
           try { BigInt(s); console.log('bad'); } catch (e) { console.log(e.name); } \
         }",
    );
    assert_eq!(out, vec!["SyntaxError"; 10]);
}

#[test]
fn string_to_bigint_empty_and_whitespace() {
    let out = run("console.log(BigInt(''), BigInt('   '), BigInt('\\t\\n'));");
    assert_eq!(out, vec!["0 0 0"]);
}

#[test]
fn number_to_bigint_edges() {
    let out = run(
        "console.log(BigInt(-0), BigInt(2 ** 53), BigInt(1e21)); \
         for (const n of [1.5, Infinity, -Infinity, NaN]) { \
           try { BigInt(n); console.log('bad'); } catch (e) { console.log(e.name); } \
         }",
    );
    assert_eq!(
        out,
        vec![
            "0 9007199254740992 1000000000000000000000",
            "RangeError",
            "RangeError",
            "RangeError",
            "RangeError",
        ]
    );
}

#[test]
fn object_to_bigint_uses_to_primitive_number_hint() {
    let out = run(
        "console.log(BigInt({ valueOf() { return 7n; } })); \
         console.log(BigInt([1])); \
         console.log(BigInt({ toString() { return '9'; } })); \
         try { BigInt(Symbol()); console.log('bad'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["7", "1", "9", "TypeError"]);
}

#[test]
fn division_and_remainder_sign_rules() {
    // 除算は 0 方向へ切捨て、剰余の符号は被除数に従う (ES2022 7.1 の BigInt 規則)。
    let out = run(
        "console.log(-7n / 3n, 7n / -3n, -7n / -3n, \
                     -7n % 3n, 7n % -3n, -7n % -3n, 7n % 3n);",
    );
    assert_eq!(out, vec!["-2 -2 2 -1 1 -1 1"]);
}

#[test]
fn division_by_zero_is_range_error() {
    let out = run(
        "for (const e of ['1n/0n', '1n%0n', '0n/0n', '0n%0n']) { \
           try { eval(e); console.log('bad'); } catch (err) { console.log(err.name); } \
         }",
    );
    assert_eq!(out, vec!["RangeError"; 4]);
}

#[test]
fn bigint_exponentiation() {
    let out = run(
        "console.log(2n ** 10n, 5n ** 0n, 0n ** 0n, (-2n) ** 3n, (-2n) ** 4n, 2n ** 64n); \
         console.log(2 ** 10);",
    );
    assert_eq!(
        out,
        vec![
            "1024 1 1 -8 16 18446744073709551616",
            "1024",
        ]
    );
}

#[test]
fn bigint_exponentiation_errors() {
    let out = run(
        "try { 2n ** -1n; console.log('bad'); } catch (e) { console.log(e.name); } \
         try { 2n ** 1; console.log('bad'); } catch (e) { console.log(e.name); } \
         try { 2 ** 3n; console.log('bad'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["RangeError", "TypeError", "TypeError"]);
}

#[test]
fn relational_comparisons_with_number() {
    let out = run(
        "console.log(1n < 2, 2n > 1.5, 1.5 < 2n, \
                     9007199254740993n > 9007199254740992, \
                     1n < NaN, 1n < Infinity, 1n > -Infinity, \
                     1n >= 1, 2n <= 2);",
    );
    assert_eq!(
        out,
        vec!["true true true true false true true true true"]
    );
}

#[test]
fn loose_and_strict_equality() {
    let out = run(
        "console.log(1n == 1, 1n != 2, 1n === 1, 1n !== 1, \
                     Object.is(1n, 1n), Object.is(1n, 1));",
    );
    assert_eq!(out, vec!["true true false true true false"]);
}

#[test]
fn as_int_n_and_as_uint_n_wrap_to_width() {
    let out = run(
        "console.log(BigInt.asIntN(0, 1n), BigInt.asIntN(1, 1n), \
                     BigInt.asIntN(8, 255n), BigInt.asUintN(8, -1n), \
                     BigInt.asUintN(64, -1n), BigInt.asIntN(4, -3n));",
    );
    assert_eq!(out, vec!["0 -1 -1 255 18446744073709551615 -3"]);
}

#[test]
fn as_int_n_to_index_edge_cases() {
    let out = run(
        "console.log(BigInt.asIntN(NaN, 1n), BigInt.asIntN(-0.9, 1n), \
                     BigInt.asIntN(0.9, 1n), BigInt.asIntN(undefined, 1n), \
                     BigInt.asIntN(null, 1n), BigInt.asIntN(false, 1n), \
                     BigInt.asIntN(true, 1n), BigInt.asIntN([0], 1n), \
                     BigInt.asIntN(['1'], 1n), BigInt.asIntN(2 ** 53 - 1, 5n));",
    );
    assert_eq!(out, vec!["0 0 0 0 0 0 -1 0 -1 5"]);
}

#[test]
fn as_int_n_invalid_bits_or_value() {
    let out = run(
        "for (const e of ['BigInt.asIntN(-1, 0n)', 'BigInt.asUintN(-1, 0n)', \
                          'BigInt.asIntN(1n, 0n)', 'BigInt.asIntN(Infinity, 0n)', \
                          'BigInt.asIntN(2 ** 53, 0n)', 'BigInt.asIntN(8, 1)']) { \
           try { eval(e); console.log('bad'); } catch (err) { console.log(err.name); } \
         }",
    );
    assert_eq!(
        out,
        vec![
            "RangeError",
            "RangeError",
            "TypeError",
            "RangeError",
            "RangeError",
            "TypeError",
        ]
    );
}

#[test]
fn bigint_prototype_methods_on_primitives() {
    let out = run(
        "console.log((255n).toString(16), (-255n).toString(2), (10n).toString(), \
                     (10n).valueOf(), (10n).toLocaleString(), \
                     BigInt.prototype.toString.call(7n), \
                     BigInt.prototype.valueOf.call(7n));",
    );
    assert_eq!(
        out,
        vec!["ff -11111111 10 10 10 7 7"]
    );
}

#[test]
fn bigint_prototype_radix_validation() {
    let out = run(
        "console.log((10n).toString(2.9)); \
         for (const e of ['(10n).toString(1)', '(10n).toString(37)', \
                          '(10n).toString(NaN)', '(10n).toString(1n)', \
                          '(10n).toString(0)']) { \
           try { eval(e); console.log('bad'); } catch (err) { console.log(err.name); } \
         }",
    );
    assert_eq!(
        out,
        vec![
            "1010",
            "RangeError",
            "RangeError",
            "RangeError",
            "TypeError",
            "RangeError",
        ]
    );
}

#[test]
fn bigint_prototype_descriptors() {
    let out = run(
        "const d = Object.getOwnPropertyDescriptor(BigInt.prototype, 'toString'); \
         console.log(d.writable, d.enumerable, d.configurable); \
         console.log(typeof BigInt.prototype.toString, typeof BigInt.asIntN, typeof BigInt.asUintN);",
    );
    assert_eq!(out, vec!["true false true", "function function function"]);
}

#[test]
fn bigint_typed_array_interop() {
    let out = run(
        "const a = new BigInt64Array([1n, -2n, 3n]); \
         console.log(a.length, a[0], a[1]); \
         a[1] = 9n; console.log(a[1]); \
         const u = new BigUint64Array(2); u[0] = -1n; \
         console.log(u[0]); \
         const b = new BigInt64Array(2); b.fill(5n); \
         console.log(b[0], b[1]); \
         console.log(a.map(x => x + 1n).join(','), a.includes(3n));",
    );
    assert_eq!(
        out,
        vec!["3 1 -2", "9", "18446744073709551615", "5 5", "2,10,4 true"]
    );
}

#[test]
fn bigint_dataview_interop() {
    let out = run(
        "const dv = new DataView(new ArrayBuffer(16)); \
         dv.setBigInt64(0, -1n); \
         console.log(dv.getBigInt64(0)); \
         dv.setBigUint64(8, 18446744073709551615n); \
         console.log(dv.getBigUint64(8));",
    );
    assert_eq!(out, vec!["-1", "18446744073709551615"]);
}

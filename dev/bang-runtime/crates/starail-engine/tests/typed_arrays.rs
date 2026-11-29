// ArrayBuffer / DataView / TypedArray foundation の回帰テスト。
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
fn array_buffer_length_slice_and_is_view() {
    let out = run(
        r#"
        const b = new ArrayBuffer(8);
        console.log(b.byteLength, b instanceof ArrayBuffer);
        const c = b.slice(2, 6);
        console.log(c.byteLength);
        console.log(ArrayBuffer.isView(b), ArrayBuffer.isView(null));
        "#,
    );
    assert_eq!(out, vec!["8 true", "4", "false false"]);
}

#[test]
fn uint8_index_and_get_set() {
    let out = run(
        r#"
        const a = new Uint8Array(4);
        console.log(a.length, a.byteLength, a.BYTES_PER_ELEMENT, a.buffer.byteLength);
        a[0] = 255; a[1] = 256; a[2] = -1;
        console.log(a[0], a[1], a[2], a[3]);
        console.log(a.get(1), a.at(-1));
        a.set(2, 7);
        console.log(a[2]);
        "#,
    );
    assert_eq!(out, vec!["4 4 1 4", "255 0 255 0", "0 0", "7"]);
}

#[test]
fn int32_wraps_and_float64_keeps_fraction() {
    let out = run(
        r#"
        const i = new Int32Array(3);
        i[0] = -1; i[1] = 4294967295; i[2] = 2147483648;
        console.log(i[0], i[1], i[2]);
        console.log(i.length, i.byteLength, i.BYTES_PER_ELEMENT, i instanceof Int32Array);
        const f = new Float64Array(2);
        f[0] = 0.1; f[1] = 1.5;
        console.log(f[0], f[1]);
        console.log(f.length, f.byteLength, f.BYTES_PER_ELEMENT);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "-1 -1 -2147483648",
            "3 12 4 true",
            "0.1 1.5",
            "2 16 8",
        ]
    );
}

#[test]
fn data_view_endianness_and_accessors() {
    let out = run(
        r#"
        const buf = new ArrayBuffer(20);
        const dv = new DataView(buf);
        dv.setUint8(0, 255);
        dv.setInt32(1, -2, false);
        dv.setInt32(5, -2, true);
        dv.setFloat64(12, 1.25, true);
        console.log(dv.getUint8(0), dv.getInt32(1), dv.getInt32(5, true), dv.getFloat64(12, true));
        console.log(dv.buffer === buf, dv.byteOffset, dv.byteLength);
        console.log(ArrayBuffer.isView(dv), dv instanceof DataView);
        "#,
    );
    assert_eq!(out, vec!["255 -2 -2 1.25", "true 0 20", "true true"]);
}

#[test]
fn typed_array_over_buffer_and_subarray_share_storage() {
    let out = run(
        r#"
        const buf = new ArrayBuffer(8);
        const a = new Uint8Array(buf, 2, 4);
        a[0] = 10; a[3] = 40;
        console.log(a.length, a.byteOffset, a.byteLength);
        console.log(a[0], a[3]);
        const b = a.subarray(1, 3);
        console.log(b.length, b[0], b[1]);
        b[0] = 99;
        console.log(a[1]);
        "#,
    );
    assert_eq!(out, vec!["4 2 4", "10 40", "2 0 0", "99"]);
}

#[test]
fn fill_set_and_spread() {
    let out = run(
        r#"
        const a = new Int32Array(4);
        a.fill(5);
        console.log(a[0], a[3]);
        a.set([1, 2], 1);
        console.log(a[0], a[1], a[2], a[3]);
        const copy = [...a];
        console.log(copy.length, copy[3]);
        "#,
    );
    assert_eq!(out, vec!["5 5", "5 1 2 5", "4 5"]);
}

#[test]
fn typed_array_from_array_like() {
    let out = run(
        r#"
        const a = new Float64Array([1.5, 2, 3]);
        console.log(a.length, a[0], a[2]);
        const b = new Uint8Array(a);
        console.log(b.length, b[0], b[2]);
        "#,
    );
    assert_eq!(out, vec!["3 1.5 3", "3 1 3"]);
}

#[test]
fn uint8_clamped_rounds_ties_to_even_and_clamps() {
    let out = run(
        r#"
        const a = new Uint8ClampedArray(9);
        a[0] = -1;    // 0
        a[1] = 0.5;   // 0 (lower 0 is even)
        a[2] = 1.5;   // 2 (lower 1 is odd)
        a[3] = 2.5;   // 2 (lower 2 is even)
        a[4] = 254.5; // 254 (lower is even)
        a[5] = 255;
        a[6] = 255.5; // 255
        a[7] = 256;   // 255
        a[8] = 0/0;   // NaN -> 0
        console.log(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]);
        console.log(a.length, a.byteLength, a.BYTES_PER_ELEMENT, a instanceof Uint8ClampedArray, ArrayBuffer.isView(a));
        a.fill(3.7); // 4
        console.log(a[0], a[3]);
        const s = a.subarray(2, 4);
        console.log(s.length, s[0]);
        s[0] = 1000; // clamps to 255
        console.log(a[2]);
        const b = new Uint8ClampedArray([-2, 0.5, 1.5, 300]);
        console.log(b.length, b[0], b[1], b[2], b[3]);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "0 0 2 2 254 255 255 255 0",
            "9 9 1 true true",
            "4 4",
            "2 4",
            "255",
            "4 0 0 2 255",
        ]
    );
}

#[test]
fn bigint64_wraps_modulo_2_pow_64_and_reads_as_bigint() {
    let out = run(
        r#"
        const a = new BigInt64Array(4);
        console.log(a.length, a.byteLength, a.BYTES_PER_ELEMENT, a instanceof BigInt64Array, ArrayBuffer.isView(a));
        a[0] = 9223372036854775807n;
        a[1] = -1n;
        a[2] = 9223372036854775808n;  // -> min i64
        a[3] = 18446744073709551616n; // 2^64 -> 0
        console.log(a[0], a[1], a[2], a[3]);
        console.log(typeof a[0], a[0] === 9223372036854775807n);
        console.log(a.at(-1), a.get(1));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "4 32 8 true true",
            "9223372036854775807 -1 -9223372036854775808 0",
            "bigint true",
            "0 -1",
        ]
    );
}

#[test]
fn bigint64_conversions_fill_set_and_subarray() {
    let out = run(
        r#"
        const a = new BigInt64Array([1, -2, 3n]);
        console.log(a.length, a[0], a[1], a[2]);
        a.fill(7n);
        console.log(a[0], a[2]);
        a.set([9n, 10n], 1);
        console.log(a[1], a[2]);
        const s = a.subarray(1, 3);
        console.log(s.length, s[0], s[1]);
        s[0] = 42n;
        console.log(a[1]);
        "#,
    );
    assert_eq!(out, vec!["3 1 -2 3", "7 7", "9 10", "2 9 10", "42"]);
}

#[test]
fn biguint64_wraps_and_copies_from_bigint64() {
    let out = run(
        r#"
        const u = new BigUint64Array(3);
        u[0] = 18446744073709551615n;
        u[1] = -1n;                   // -> max u64
        u[2] = 18446744073709551616n; // 2^64 -> 0
        console.log(u.length, u.byteLength, u.BYTES_PER_ELEMENT, u instanceof BigUint64Array);
        console.log(u[0], u[1], u[2]);
        const s = new BigInt64Array(u);
        console.log(s.length, s[0], s[1], s[2]);
        console.log(s instanceof BigInt64Array, s instanceof BigUint64Array);
        const spread = [...u];
        console.log(spread.length, spread[1]);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "3 24 8 true",
            "18446744073709551615 18446744073709551615 0",
            "3 -1 -1 0",
            "true false",
            "3 18446744073709551615",
        ]
    );
}

#[test]
fn bigint_typed_array_alignment_and_conversion_errors() {
    let out = run(
        r#"
        const buf = new ArrayBuffer(16);
        let msg = "none";
        try { new BigInt64Array(buf, 1, 1); } catch (e) { msg = e.name; }
        console.log(msg);
        const b = new BigUint64Array(buf, 8, 1);
        b[0] = 5n;
        console.log(b.byteOffset, b.byteLength, b.length, b[0]);
        let msg2 = "none";
        try { const c = new BigInt64Array(1); c[0] = 1.5; } catch (e) { msg2 = e.name; }
        console.log(msg2);
        "#,
    );
    assert_eq!(out, vec!["RangeError", "8 8 1 5", "RangeError"]);
}

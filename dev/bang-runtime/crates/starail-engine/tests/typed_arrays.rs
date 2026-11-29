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

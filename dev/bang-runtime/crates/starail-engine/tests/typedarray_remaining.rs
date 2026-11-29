// ES2022 TypedArray / DataView 残り準拠の回帰テスト (yukina)。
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
fn integer_index_exotic_descriptors_and_delete() {
    let out = run(
        r#"
        const a = new Uint8Array([1, 2, 3]);
        const d = Object.getOwnPropertyDescriptor(a, 0);
        console.log(d.value, d.writable, d.enumerable, d.configurable);
        delete a[1];
        console.log(a.join(','), 1 in a, a.hasOwnProperty('1'));
        a['01'] = 9;
        console.log(a['01'], a.length, Object.keys(a).indexOf('01') >= 0);
        a[5] = 99;
        console.log(a.length, 5 in a, a[5]);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "1 true true true",
            "1,2,3 true true",
            "9 3 true",
            "3 false undefined",
        ]
    );
}

#[test]
fn prototype_accessor_descriptors_and_bytes_per_element() {
    let out = run(
        r#"
        const lp = Object.getOwnPropertyDescriptor(Uint8Array.prototype, 'length');
        const bp = Object.getOwnPropertyDescriptor(Uint8Array.prototype, 'byteLength');
        const dp = Object.getOwnPropertyDescriptor(DataView.prototype, 'byteLength');
        const ab = Object.getOwnPropertyDescriptor(ArrayBuffer.prototype, 'resizable');
        console.log(typeof lp.get, lp.set, lp.enumerable, lp.configurable);
        console.log(typeof bp.get, typeof dp.get, typeof ab.get);
        const bpe = Object.getOwnPropertyDescriptor(Uint8Array.prototype, 'BYTES_PER_ELEMENT');
        console.log(bpe.value, bpe.writable, bpe.enumerable, bpe.configurable);
        const a = new Uint8Array([1, 2]);
        console.log(lp.get.call(a), bp.get.call(a));
        const dv = new DataView(a.buffer);
        console.log(Object.getOwnPropertyDescriptor(DataView.prototype, 'byteOffset').get.call(dv),
                    Object.getOwnPropertyDescriptor(DataView.prototype, 'buffer').get.call(dv) === a.buffer);
        console.log(Object.getOwnPropertyDescriptor(ArrayBuffer.prototype, 'byteLength').get.call(a.buffer));
        console.log(a.constructor === Uint8Array);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "function undefined false true",
            "function function function",
            "1 false false false",
            "2 2",
            "0 true",
            "2",
            "true",
        ]
    );
}

#[test]
fn detached_buffers_reject_views_and_slice() {
    let out = run(
        r#"
        const b = new ArrayBuffer(4);
        const dv = new DataView(b);
        const t = new Uint8Array(b);
        const t2 = b.transfer();
        console.log(b.byteLength, b.detached, t2.byteLength);
        let e1 = 'none', e2 = 'none', e3 = 'none', e4 = 'none', e5 = 'none';
        try { b.slice(0); } catch (e) { e1 = e.name; }
        try { new DataView(b); } catch (e) { e2 = e.name; }
        try { new Uint8Array(b); } catch (e) { e3 = e.name; }
        try { dv.getUint8(0); } catch (e) { e4 = e.name; }
        try { t[0] = 1; } catch (e) { e5 = e.name; }
        console.log(e1, e2, e3, e4, e5);
        console.log(t2.detached, new Uint8Array(t2)[0]);
        "#,
    );
    assert_eq!(
        out,
        vec!["0 true 4", "TypeError TypeError TypeError TypeError TypeError", "false 0"]
    );
}

#[test]
fn resizable_buffer_view_length_tracking() {
    let out = run(
        r#"
        const b = new ArrayBuffer(4, { maxByteLength: 16 });
        const t = new Uint8Array(b);
        const fixed = new Uint16Array(b, 0, 2);
        console.log(t.length, t.byteLength, fixed.length, fixed.byteLength);
        b.resize(10);
        console.log(t.length, t.byteLength, fixed.length, fixed.byteLength);
        t[8] = 42;
        console.log(t[8]);
        b.resize(1);
        console.log(t.length, t.byteLength, fixed.length, fixed.byteLength);
        console.log(t[8]);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "4 4 2 4",
            "10 10 2 4",
            "42",
            "1 1 0 0",
            "undefined",
        ]
    );
}

#[test]
fn slice_subarray_and_map_use_species() {
    let out = run(
        r#"
        class MyArr extends Uint8Array {}
        // エンジンは class prototype に constructor を自動定義しないため明示する。
        Object.defineProperty(MyArr.prototype, 'constructor', { value: MyArr });
        const a = new Uint8Array([1, 2, 3, 4]);
        const s = a.slice(1, 3);
        console.log(s.join(','), s instanceof Uint8Array, s.length);
        const sub = a.subarray(2);
        console.log(sub.join(','), sub.buffer === a.buffer, sub.byteOffset, sub.length);
        const m = new MyArr([5, 6, 7]);
        const ms = m.slice(1);
        console.log(ms instanceof MyArr, ms.join(','));
        const mf = m.filter(x => x > 5);
        console.log(mf instanceof MyArr, mf.join(','));
        const mm = m.map(x => x + 1);
        console.log(mm instanceof MyArr, mm.join(','));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "2,3 true 2",
            "3,4 true 2 2",
            "true 6,7",
            "true 6,7",
            "true 6,7,8",
        ]
    );
}

#[test]
fn element_conversion_and_clamping() {
    let out = run(
        r#"
        const i8 = new Int8Array(4);
        i8[0] = 200; i8[1] = -200; i8[2] = 1.9; i8[3] = -0.9;
        console.log(i8.join(','));
        const c = new Uint8ClampedArray(6);
        const vals = [-1, 0.5, 1.5, 2.5, 300, NaN];
        for (let i = 0; i < vals.length; i++) c[i] = vals[i];
        console.log(c.join(','));
        const u32 = new Uint32Array([-1, 4294967296, 1.9]);
        console.log(u32.join(','));
        console.log(new Float32Array([1.5])[0], new Uint8Array([-0])[0]);
        "#,
    );
    assert_eq!(
        out,
        vec!["-56,56,1,0", "0,0,2,2,255,0", "4294967295,0,1", "1.5 0"]
    );
}

#[test]
fn array_buffer_slice_uses_species() {
    let out = run(
        r#"
        const b = new ArrayBuffer(4);
        const v = new Uint8Array(b);
        v[0] = 1; v[1] = 2; v[2] = 3; v[3] = 4;
        const s = b.slice(1, 3);
        console.log(s.byteLength, new Uint8Array(s).join(','), s instanceof ArrayBuffer);
        class Big extends ArrayBuffer {
          constructor(len) { super(len + 2); }
        }
        Object.defineProperty(b, 'constructor', { value: Big });
        const sb = b.slice(0, 2);
        console.log(sb.byteLength, sb instanceof Big, new Uint8Array(sb).join(','));
        "#,
    );
    assert_eq!(out, vec!["2 2,3 true", "4 true 1,2,0,0"]);
}

#[test]
fn data_view_offsets_and_endianness() {
    let out = run(
        r#"
        const dv = new DataView(new ArrayBuffer(16), 4, 8);
        dv.setUint16(0, 0x1234, false);
        dv.setUint16(2, 0x1234, true);
        console.log(dv.getUint8(0), dv.getUint8(1), dv.getUint8(2), dv.getUint8(3));
        dv.setInt32(4, -1, true);
        console.log(dv.getInt32(4, true), dv.getUint8(4));
        let e1 = 'none', e2 = 'none', e3 = 'none';
        try { dv.getInt32(5); } catch (e) { e1 = e.name; }
        try { dv.setFloat64(2, 1); } catch (e) { e2 = e.name; }
        try { new DataView(new ArrayBuffer(4), 3, 3); } catch (e) { e3 = e.name; }
        console.log(e1, e2, e3);
        "#,
    );
    assert_eq!(out, vec!["18 52 52 18", "-1 255", "RangeError RangeError RangeError"]);
}

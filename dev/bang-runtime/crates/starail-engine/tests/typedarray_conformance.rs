// TypedArray / ArrayBuffer / DataView 準拠回帰テスト (katsura)。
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
fn data_view_bigint_methods_roundtrip_and_endianness() {
    let out = run(
        r#"
        const dv = new DataView(new ArrayBuffer(16));
        dv.setBigInt64(0, -1n);
        dv.setBigUint64(8, 18446744073709551615n, true);
        console.log(dv.getBigInt64(0), dv.getBigUint64(8, true));
        dv.setBigInt64(0, 9223372036854775808n, true);
        dv.setBigUint64(8, -1n, false);
        console.log(dv.getBigInt64(0, true), dv.getBigUint64(8));
        console.log(typeof dv.getBigInt64(0), typeof dv.getBigUint64(8));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "-1 18446744073709551615",
            "-9223372036854775808 18446744073709551615",
            "bigint bigint",
        ]
    );
}

#[test]
fn data_view_bigint_bounds_and_type_errors() {
    let out = run(
        r#"
        const dv = new DataView(new ArrayBuffer(16));
        let e1 = "none", e2 = "none";
        try { dv.getBigInt64(9); } catch (e) { e1 = e.name; }
        try { dv.setBigUint64(12, 1n); } catch (e) { e2 = e.name; }
        console.log(e1, e2);
        "#,
    );
    assert_eq!(out, vec!["RangeError RangeError"]);
}

#[test]
fn typed_array_find_family_and_predicates() {
    let out = run(
        r#"
        const a = new Int32Array([1, 2, 3, 2]);
        console.log(a.findIndex(x => x === 2), a.findLast(x => x === 2), a.findLastIndex(x => x === 2));
        console.log(a.findIndex(x => x === 9), a.findLast(x => x === 9), a.findLastIndex(x => x === 9));
        console.log(a.some(x => x === 3), a.some(x => x === 9));
        console.log(a.every(x => x > 0), a.every(x => x > 1));
        console.log(a.lastIndexOf(2), a.lastIndexOf(2, 1), a.lastIndexOf(9));
        const empty = new Uint8Array(0);
        console.log(empty.some(x => true), empty.every(x => false));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "1 2 3",
            "-1 undefined -1",
            "true false",
            "true false",
            "3 1 -1",
            "false true",
        ]
    );
}

#[test]
fn typed_array_reduce_right_and_bigint_reductions() {
    let out = run(
        r#"
        const a = new Int32Array([1, 2, 3, 4]);
        console.log(a.reduceRight((acc, v) => acc * 10 + v));
        console.log(a.reduceRight((acc, v) => acc + v, 10));
        const b = new BigInt64Array([1n, 2n, 3n]);
        const m = b.map(x => x * 2n);
        console.log(m.length, m[0], m[2], m instanceof BigInt64Array, typeof m[0]);
        const f = b.filter(x => x > 1n);
        console.log(f.length, f[0], f[1], f instanceof BigInt64Array);
        console.log(b.reduce((acc, x) => acc + x, 10n), b.reduceRight((acc, x) => acc + x, 0n));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "4321",
            "20",
            "3 2 6 true bigint",
            "2 2 3 true",
            "16 6",
        ]
    );
}

#[test]
fn typed_array_constructor_iterables() {
    let out = run(
        r#"
        const m = new Map([[0, 'a'], [1, 'b']]);
        const a = new Uint8Array(m.keys());
        console.log(a.length, a[0], a[1]);
        const s = new Set([3, 4]);
        const b = new Int32Array(s);
        console.log(b.length, b[0], b[1]);
        function* g() { yield 5; yield 6; }
        const c = new Uint8Array(g());
        console.log(c.length, c[0], c[1]);
        const d = new Uint8Array([7, 8, 9]);
        const e = new Int16Array(d);
        console.log(e.length, e[0], e[2], e instanceof Int16Array);
        "#,
    );
    assert_eq!(
        out,
        vec!["2 0 1", "2 3 4", "2 5 6", "3 7 9 true"]
    );
}

#[test]
fn typed_array_iterators_are_distinct_and_indexed() {
    let out = run(
        r#"
        const a = new Uint8Array([10, 20, 30]);
        const ki = a.keys();
        console.log(ki.next().value, ki.next().value, ki.next().done);
        const vi = a.values();
        console.log(vi.next().value, vi.next().value, vi.next().done);
        const ei = a.entries();
        const p0 = ei.next().value;
        const p1 = ei.next().value;
        const last = ei.next();
        console.log(p0[0], p0[1], p1[0], p1[1], last.done);
        const it = a[Symbol.iterator]();
        console.log(it.next().value, it.next().done === false);
        "#,
    );
    assert_eq!(
        out,
        vec!["0 1 false", "10 20 false", "0 10 1 20 false", "10 true"]
    );
}

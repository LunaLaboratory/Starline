// crash31-18: TypedArray.from/of subclass receiver + growable SAB view tracking.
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
    lines.borrow().clone()
}

#[test]
fn typed_array_of_subclass_receiver() {
    let out = run(
        r#"
        class My extends Uint8Array {}
        var a = My.of(1, 2, 3);
        console.log(a.length, a[0], a[1], a[2]);
        console.log(Object.getPrototypeOf(a) === My.prototype, a instanceof My, a instanceof Uint8Array);
        var b = My.of();
        console.log(b.length, b instanceof My);
        "#,
    );
    assert_eq!(out, vec!["3 1 2 3", "true true true", "0 true"]);
}

#[test]
fn typed_array_from_subclass_receiver_with_mapfn() {
    let out = run(
        r#"
        class My extends Uint8Array {}
        var a = My.from([1, 2, 3], function (x, i) { return x * 2 + i; });
        console.log(a.length, a.join(','), Object.getPrototypeOf(a) === My.prototype, a instanceof My);
        var b = My.from(new Uint8Array([7, 8]));
        console.log(b.join(','), b instanceof My);
        "#,
    );
    assert_eq!(out, vec!["3 2,5,8 true true", "7,8 true"]);
}

#[test]
fn typed_array_from_of_invoke_subclass_constructor() {
    let out = run(
        r#"
        class My extends Uint8Array {
          constructor(n) { super(n); this.tag = "mine"; }
        }
        var a = My.of(1, 2);
        console.log(a.tag, a.length, a.join(','), a instanceof My);
        var b = My.from([3, 4, 5]);
        console.log(b.tag, b.length, b.join(','), b instanceof My);
        "#,
    );
    assert_eq!(out, vec!["mine 2 1,2 true", "mine 3 3,4,5 true"]);
}

#[test]
fn typed_array_from_of_builtin_receiver_unchanged() {
    let out = run(
        r#"
        console.log(Uint8Array.of(1, 2, 3).join(','));
        console.log(Uint8Array.from([1, 2, 3], function (x) { return x * 2; }).join(','));
        console.log(BigInt64Array.from([1n, 2n]).join(','));
        let e1 = "none", e2 = "none";
        try { Uint8Array.of.call({}, 1); } catch (e) { e1 = e.name; }
        try { Uint8Array.from.call({}, [1]); } catch (e) { e2 = e.name; }
        console.log(e1, e2);
        "#,
    );
    assert_eq!(out, vec!["1,2,3", "2,4,6", "1,2", "TypeError TypeError"]);
}

#[test]
fn growable_sab_length_tracking_view() {
    let out = run(
        r#"
        var sab = new SharedArrayBuffer(4, { maxByteLength: 16 });
        var v = new Uint8Array(sab);
        console.log(sab.growable, sab.maxByteLength, v.length, v.byteLength, v.buffer === sab);
        var ret = sab.grow(8);
        console.log(typeof ret, sab.byteLength, v.length, v.byteLength);
        v[6] = 42;
        console.log(v[6]);
        sab.grow(12);
        console.log(v.length, v.byteLength);
        "#,
    );
    assert_eq!(
        out,
        vec!["true 16 4 4 true", "undefined 8 8 8", "42", "12 12"]
    );
}

#[test]
fn growable_sab_fixed_length_view_not_tracking() {
    let out = run(
        r#"
        var sab = new SharedArrayBuffer(4, { maxByteLength: 16 });
        var fixed = new Uint8Array(sab, 0, 2);
        sab.grow(8);
        console.log(fixed.length, fixed.byteLength, sab.byteLength);
        "#,
    );
    assert_eq!(out, vec!["2 2 8"]);
}

#[test]
fn growable_sab_tracking_view_respects_byte_offset_and_element_size() {
    let out = run(
        r#"
        var sab = new SharedArrayBuffer(4, { maxByteLength: 16 });
        var v = new Uint16Array(sab, 2);
        console.log(v.length, v.byteLength, v.byteOffset);
        sab.grow(10);
        console.log(v.length, v.byteLength, v.byteOffset);
        "#,
    );
    assert_eq!(out, vec!["1 2 2", "4 8 2"]);
}

#[test]
fn non_growable_sab_view_is_not_tracking() {
    let out = run(
        r#"
        var sab = new SharedArrayBuffer(4);
        var v = new Uint8Array(sab);
        console.log(sab.growable, sab.maxByteLength, v.length);
        "#,
    );
    assert_eq!(out, vec!["false 4 4"]);
}

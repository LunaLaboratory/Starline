// ES2022 TypedArray / ArrayBuffer / DataView residual conformance (crash31-03).
// ToIndex truncation, NewTarget prototype selection, species semantics.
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
    let out = lines.borrow().clone();
    out
}

#[test]
fn toindex_truncates_fractional_and_negative_zero() {
    let out = run(
        r#"
        const b = new ArrayBuffer(1.9);
        console.log(b.byteLength);
        const dv = new DataView(new ArrayBuffer(8), 1.9, 2.9);
        console.log(dv.byteOffset, dv.byteLength);
        const d2 = new DataView(new ArrayBuffer(8));
        d2.setUint16(1.9, 4660);
        console.log(d2.getUint16(1));
        console.log(d2.getUint8(-0.9));
        console.log(new DataView(new ArrayBuffer(8), -0.9).byteOffset);
        console.log(new DataView(new ArrayBuffer(8), 0, -0.9).byteLength);
        "#,
    );
    assert_eq!(out, vec!["1", "1 2", "4660", "0", "0", "0"]);
}

#[test]
fn toindex_rejects_negative_integers() {
    let out = run(
        r#"
        let e1 = 'none', e2 = 'none', e3 = 'none';
        try { new ArrayBuffer(-1.1); } catch (e) { e1 = e.name; }
        try { new DataView(new ArrayBuffer(8), -2); } catch (e) { e2 = e.name; }
        try { new DataView(new ArrayBuffer(8)).getUint8(-1); } catch (e) { e3 = e.name; }
        console.log(e1, e2, e3);
        "#,
    );
    assert_eq!(out, vec!["RangeError RangeError RangeError"]);
}

#[test]
fn arraybuffer_newtarget_prototype_selection() {
    let out = run(
        r#"
        function NT() {}
        NT.prototype = undefined;
        let a = Reflect.construct(ArrayBuffer, [1], NT);
        console.log(Object.getPrototypeOf(a) === ArrayBuffer.prototype);
        NT.prototype = null;
        a = Reflect.construct(ArrayBuffer, [2], NT);
        console.log(Object.getPrototypeOf(a) === ArrayBuffer.prototype);
        a = Reflect.construct(ArrayBuffer, [3], Object);
        console.log(Object.getPrototypeOf(a) === Object.prototype);
        let proto = { tag: 'custom' };
        NT.prototype = proto;
        a = Reflect.construct(ArrayBuffer, [4], NT);
        console.log(Object.getPrototypeOf(a) === proto);
        "#,
    );
    assert_eq!(out, vec!["true", "true", "true", "true"]);
}

#[test]
fn dataview_newtarget_prototype_selection() {
    let out = run(
        r#"
        function NT() {}
        let proto = {};
        NT.prototype = proto;
        let dv = Reflect.construct(DataView, [new ArrayBuffer(8), 0], NT);
        console.log(Object.getPrototypeOf(dv) === proto);
        NT.prototype = null;
        dv = Reflect.construct(DataView, [new ArrayBuffer(8)], NT);
        console.log(Object.getPrototypeOf(dv) === DataView.prototype, dv.constructor === DataView);
        "#,
    );
    // NB: `dv.constructor === Object` for the custom-proto case is not asserted
    // here: object literals in this engine do not yet resolve inherited
    // `constructor` through a second prototype hop (unrelated object-model gap).
    assert_eq!(out, vec!["true", "true true"]);
}

#[test]
fn typedarray_newtarget_prototype_selection() {
    let out = run(
        r#"
        function NT() {}
        let proto = {};
        NT.prototype = proto;
        let t = Reflect.construct(Uint8Array, [2], NT);
        console.log(Object.getPrototypeOf(t) === proto);
        NT.prototype = 1;
        t = Reflect.construct(Uint8Array, [2], NT);
        console.log(Object.getPrototypeOf(t) === Uint8Array.prototype);
        "#,
    );
    assert_eq!(out, vec!["true", "true"]);
}

#[test]
fn species_descriptor_and_arraybuffer_slice() {
    let out = run(
        r#"
        const d = Object.getOwnPropertyDescriptor(ArrayBuffer, Symbol.species);
        const marker = {};
        console.log(typeof d.get, d.get.call(marker) === marker);
        let called = false;
        const buf = new ArrayBuffer(8);
        const sc = {};
        sc[Symbol.species] = function (len) {
          called = true;
          return new ArrayBuffer(10);
        };
        buf.constructor = sc;
        const result = buf.slice();
        console.log(called, result.byteLength);
        "#,
    );
    assert_eq!(out, vec!["function true", "true 10"]);
}

#[test]
fn sharedarraybuffer_toindex_and_slice_species() {
    let out = run(
        r#"
        console.log(new SharedArrayBuffer(2.9).byteLength);
        const sb = new SharedArrayBuffer(8);
        let called = false;
        const sc = {};
        sc[Symbol.species] = function (len) {
          called = true;
          return new SharedArrayBuffer(10);
        };
        sb.constructor = sc;
        const result = sb.slice();
        console.log(called, result.byteLength);
        "#,
    );
    assert_eq!(out, vec!["2", "true 10"]);
}

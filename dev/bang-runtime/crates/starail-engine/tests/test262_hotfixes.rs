// Test262 re-eval 2026/11/30 `other` カテゴリの高頻度小規模修正の回帰テスト。
// 欠落組み込み (Object.create/is/defineProperties, String.fromCharCode/fromCodePoint,
// String.prototype.concat, BigInt.asIntN/asUintN) と Object.assign の文字列ソースを検証する。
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
fn object_create_null_and_prototype_chain() {
    let out = run(
        "var o = Object.create(null);\
         console.log(Object.getPrototypeOf(o) === null);\
         var p = {x: 7}; var c = Object.create(p);\
         console.log(Object.getPrototypeOf(c) === p, c.x);",
    );
    assert_eq!(out, vec!["true", "true 7"]);
}

#[test]
fn object_create_with_descriptors() {
    let out = run(
        "var o = Object.create(null, {a: {value: 1, enumerable: true}, b: {value: 2}});\
         console.log(o.a, o.b, Object.keys(o).length);",
    );
    assert_eq!(out, vec!["1 2 1"]);
}

#[test]
fn object_is_uses_same_value() {
    let out = run(
        "console.log(Object.is(NaN, NaN), Object.is(0, -0), Object.is(1, 1));\
         var o = {}; console.log(Object.is(o, o), Object.is(o, {}));",
    );
    assert_eq!(out, vec!["true false true", "true false"]);
}

#[test]
fn object_define_properties() {
    let out = run(
        "var o = Object.defineProperties({}, {x: {value: 3, enumerable: true}, y: {value: 4}});\
         console.log(o.x, o.y, Object.keys(o).length);",
    );
    assert_eq!(out, vec!["3 4 1"]);
}

#[test]
fn string_from_char_code_and_code_point() {
    let out = run(
        "console.log(String.fromCharCode(65, 66, 67));\
         console.log(String.fromCodePoint(0x1F600).length);\
         console.log(String.fromCharCode(0x1F600) === String.fromCharCode(0xF600));",
    );
    assert_eq!(out, vec!["ABC", "2", "true"]);
}

#[test]
fn string_prototype_concat() {
    let out = run(
        "console.log('ab'.concat('c', 1, true));\
         console.log(typeof String.prototype.concat);",
    );
    assert_eq!(out, vec!["abc1true", "function"]);
}

#[test]
fn bigint_as_intn_and_uintn() {
    let out = run(
        "console.log(BigInt.asUintN(8, 255n), BigInt.asUintN(8, 256n));\
         console.log(BigInt.asIntN(8, 127n), BigInt.asIntN(8, 128n));\
         console.log(BigInt.asUintN(0, 123n));",
    );
    assert_eq!(out, vec!["255 0", "127 -128", "0"]);
}

#[test]
fn object_assign_string_source() {
    let out = run(
        "var r = Object.assign({}, '123');\
         console.log(r[0], r[1], r[2], Object.keys(r).length);",
    );
    assert_eq!(out, vec!["1 2 3 3"]);
}

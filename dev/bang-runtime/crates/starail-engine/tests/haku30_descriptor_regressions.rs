// haku30: ValidateAndApplyPropertyDescriptor / ToPropertyDescriptor の残課題回帰。
// 継承フィールドと getter を読む ToPropertyDescriptor、Array.length の RangeError、
// Object.defineProperty の非 Object 対象の TypeError を検証する。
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
    let mut vm = Vm::new(CaptureHost {
        lines: lines.clone(),
    });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn to_property_descriptor_reads_inherited_fields() {
    // ES2022 ToPropertyDescriptor は HasProperty/Get を使うため、
    // ディスクリプタのプロトタイプ鎖にあるフィールドも参照する。
    let out = run(
        "const proto = {value: 1, writable: true, enumerable: true, configurable: true}; \
         const desc = Object.create(proto); \
         const o = {}; \
         Object.defineProperty(o, 'x', desc); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable, o.x);",
    );
    assert_eq!(out, vec!["1 true true true 1"]);
}

#[test]
fn to_property_descriptor_invokes_getters() {
    // ToPropertyDescriptor はフィールドを Get で読むので getter が 1 回走る。
    let out = run(
        "let n = 0; \
         const desc = { get value() { n++; return 42; }, writable: true, enumerable: true, configurable: true }; \
         const o = {}; \
         Object.defineProperty(o, 'x', desc); \
         console.log(n, o.x);",
    );
    assert_eq!(out, vec!["1 42"]);
}

#[test]
fn to_property_descriptor_reads_inherited_accessor_fields() {
    let out = run("function g() { return 9; } \
         const desc = Object.create({get: g, configurable: true, enumerable: true}); \
         const o = {}; \
         Object.defineProperty(o, 'x', desc); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(o.x, typeof d.get, d.enumerable, d.configurable);");
    assert_eq!(out, vec!["9 function true true"]);
}

#[test]
fn array_length_define_property_rejects_invalid_value_with_range_error() {
    // ArraySetLength は Debug @@ ではなく RangeError を投げる。
    // Object.defineProperty / Reflect.defineProperty の両方で同じ例外クラス。
    let out = run("const a = [1, 2]; \
         try { Object.defineProperty(a, 'length', {value: -1}); console.log('no'); } \
         catch (e) { console.log(e.name); } \
         try { Reflect.defineProperty(a, 'length', {value: 1.5}); console.log('no'); } \
         catch (e) { console.log(e.name); } \
         console.log(a.length);");
    assert_eq!(out, vec!["RangeError", "RangeError", "2"]);
}

#[test]
fn object_define_property_non_object_target_throws_type_error() {
    // 引数不足 (undefined) と primitive 対象は ToObject で TypeError。
    let out = run(
        "try { Object.defineProperty(); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.defineProperty(42, 'x', {value: 1}); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.defineProperty(null, 'x', {value: 1}); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

#[test]
fn to_property_descriptor_with_inherited_fields_supports_partial_redefine() {
    // 継承フィールドを読んだ上で ValidateAndApplyPropertyDescriptor の
    // 部分ディスクリプタ規則 (未指定フィールドは現状維持) が動くことを確認。
    let out = run(
        "const proto = {value: 1, writable: true, configurable: true, enumerable: true}; \
         const o = {}; Object.defineProperty(o, 'x', {value: 1, writable: true, configurable: true}); \
         Object.defineProperty(o, 'x', Object.create(proto)); \
         const d = Object.getOwnPropertyDescriptor(o, 'x'); \
         console.log(d.value, d.writable, d.enumerable, d.configurable);",
    );
    assert_eq!(out, vec!["1 true true true"]);
}

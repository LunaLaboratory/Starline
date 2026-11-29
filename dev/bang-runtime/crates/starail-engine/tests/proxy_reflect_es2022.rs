// ES2022 Proxy / Reflect 適合性回帰テスト (crash31-10)。
// - Reflect.set の receiver 引数 (OrdinarySet with Receiver)
// - Reflect.setPrototypeOf の SameValue(V, current) -> true
// - Proxy trap の呼出可能性 (非 callable trap は TypeError)
// - Proxy / Reflect の revoke 済み TypeError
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
    let out = lines.borrow().clone();
    out
}

/// Reflect.set は第4引数 receiver へ値を定義し、target は変更しない。
#[test]
fn reflect_set_honours_receiver() {
    let out = run(
        "var o = { p: 43 }; var r = { p: 44 }; \
         console.log(Reflect.set(o, 'p', 42, r), o.p, r.p); \
         var t = { q: 1 }; var r2 = {}; \
         console.log(Reflect.set(t, 'q', 9, r2), t.q, r2.q); \
         var nonw = {}; Object.defineProperty(nonw, 'p', { writable: false, value: 1 }); \
         console.log(Reflect.set(nonw, 'p', 2));",
    );
    assert_eq!(out, vec!["true 43 42", "true 1 9", "false"]);
}

/// Reflect.set はプロトタイプチェーンの accessor setter を receiver を this で呼ぶ。
#[test]
fn reflect_set_calls_proto_setter_with_receiver() {
    let out = run(
        "var proto = {}; var got; \
         Object.defineProperty(proto, 'p', { set: function(v) { got = this.tag + ':' + v; } }); \
         var target = Object.create(proto); target.tag = 'child'; \
         var receiver = { tag: 'recv' }; \
         console.log(Reflect.set(target, 'p', 7, receiver), got);",
    );
    assert_eq!(out, vec!["true recv:7"]);
}

/// 現在の [[Prototype]] と同じ値を設定すると (拡張不可でも) true を返す。
#[test]
fn reflect_set_prototype_of_current_returns_true() {
    let out = run(
        "var o = {}; Object.preventExtensions(o); \
         console.log(Reflect.setPrototypeOf(o, Object.prototype)); \
         var n = Object.create(null); Object.preventExtensions(n); \
         console.log(Reflect.setPrototypeOf(n, null)); \
         var proto = {}; var c = Object.create(proto); Object.preventExtensions(c); \
         console.log(Reflect.setPrototypeOf(c, proto)); \
         var x = {}; console.log(Reflect.setPrototypeOf(x, x));",
    );
    assert_eq!(out, vec!["true", "true", "true", "false"]);
}

/// callable でない trap は TypeError になる (undefined / null は既定動作へ委譲)。
#[test]
fn proxy_non_callable_trap_throws_type_error() {
    let out = run(
        "var p = new Proxy({}, { get: 1 }); \
         try { p.x; console.log('no'); } catch (e) { console.log(e.name); } \
         var q = new Proxy({}, { has: 'x' }); \
         try { 'a' in q; console.log('no'); } catch (e) { console.log(e.name); } \
         var r = new Proxy({}, { get: undefined }); \
         console.log(r.x);",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "undefined"]);
}

/// revoke 済み Proxy に対する操作は catch 可能な TypeError になる。
#[test]
fn revoked_proxy_operations_throw_type_error() {
    let out = run(
        "var t = {}; var rv = Proxy.revocable(t, {}); var p = rv.proxy; rv.revoke(); \
         try { Reflect.get(p, 'x'); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Reflect.set(p, 'x', 1); console.log('no'); } catch (e) { console.log(e.name); } \
         try { Object.getPrototypeOf(p); console.log('no'); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

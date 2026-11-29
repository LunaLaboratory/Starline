// Map / Set ビルトインの動作確認 (コンストラクタ / 基本操作 / 反復 / forEach)。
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
fn map_set_get_has_delete_clear_size() {
    let out = run(
        r#"
        const m = new Map();
        console.log(m.size);
        console.log(m.get("missing"));
        m.set("a", 1);
        console.log(m.get("a"), m.has("a"), m.size);
        m.set("a", 2);
        console.log(m.get("a"), m.size);
        console.log(m.delete("a"), m.size, m.has("a"));
        console.log(m.delete("a"));
        m.set("x", 1); m.set("y", 2);
        m.clear();
        console.log(m.size);
        "#,
    );
    assert_eq!(
        out,
        vec!["0", "undefined", "1 true 1", "2 1", "true 0 false", "false", "0"]
    );
}

#[test]
fn map_call_form_and_instanceof() {
    let out = run(
        r#"
        const m = Map();
        m.set(1, "one");
        const s = new Set();
        console.log(m instanceof Map, s instanceof Set, s instanceof Map);
        console.log(m.get(1), s.size);
        "#,
    );
    assert_eq!(out, vec!["true true false", "one 0"]);
}

#[test]
fn map_same_value_zero_and_insertion_order() {
    let out = run(
        r#"
        const m = new Map();
        m.set(NaN, "n1");
        m.set(NaN, "n2");
        m.set(-0, "z1");
        m.set(0, "z2");
        const a = {}, b = {};
        m.set(a, "a");
        m.set(b, "b");
        console.log(m.size, m.get(NaN), m.get(0));
        for (const e of m) console.log(JSON.stringify(e));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "4 n2 z2",
            "[null,\"n2\"]",
            "[0,\"z2\"]",
            "[{},\"a\"]",
            "[{},\"b\"]",
        ]
    );
}

#[test]
fn map_constructor_from_pairs_and_map() {
    let out = run(
        r#"
        const m = new Map([["a", 1], ["b", 2], ["a", 3]]);
        console.log(m.size, m.get("a"), m.get("b"));
        const m2 = new Map(m);
        console.log(m2.size, m2.get("a"));
        for (const [k, v] of m2) console.log(k, v);
        "#,
    );
    assert_eq!(
        out,
        vec!["2 3 2", "2 3", "a 3", "b 2"]
    );
}

#[test]
fn set_add_has_delete_clear_size() {
    let out = run(
        r#"
        const s = new Set();
        console.log(s.size);
        console.log(s.add(1) === s, s.add(2) === s, s.size);
        console.log(s.has(1), s.has(3));
        console.log(s.delete(1), s.has(1), s.size);
        console.log(s.delete(1));
        s.clear();
        console.log(s.size);
        "#,
    );
    assert_eq!(
        out,
        vec!["0", "true true 2", "true false", "true false 1", "false", "0"]
    );
}

#[test]
fn set_dedup_and_iteration() {
    let out = run(
        r#"
        const s = new Set([1, 2, 1, NaN, NaN, -0, 0]);
        console.log(s.size);
        for (const v of s) console.log(v);
        for (const e of s.entries()) console.log(JSON.stringify(e));
        for (const k of s.keys()) console.log(k);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "4",
            "1",
            "2",
            "NaN",
            "-0",
            "[1,1]",
            "[2,2]",
            "[null,null]",
            "[0,0]",
            "1",
            "2",
            "NaN",
            "-0",
        ]
    );
}

#[test]
fn map_set_iterator_spread() {
    let out = run(
        r#"
        const m = new Map([["a", 1], ["b", 2]]);
        const s = new Set([3, 4]);
        console.log(JSON.stringify([...m]));
        console.log(JSON.stringify([...m.keys()]));
        console.log(JSON.stringify([...m.values()]));
        console.log(JSON.stringify([...s]));
        console.log(JSON.stringify([...s.values()]));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "[[\"a\",1],[\"b\",2]]",
            "[\"a\",\"b\"]",
            "[1,2]",
            "[3,4]",
            "[3,4]",
        ]
    );
}

#[test]
fn map_set_foreach() {
    let out = run(
        r#"
        const m = new Map([["a", 1], ["b", 2]]);
        const acc = [];
        m.forEach(function (v, k, owner) { acc.push(k + v + ":" + (owner === m)); }, null);
        console.log(acc.join(","));
        const s = new Set([1, 2]);
        s.forEach(function (v, v2, owner) { acc.push(v * 10 + ":" + (v === v2) + ":" + (owner === s)); });
        console.log(acc.join(","));
        "#,
    );
    assert_eq!(out, vec!["a1:true,b2:true", "a1:true,b2:true,10:true:true,20:true:true"]);
}

#[test]
fn set_from_string_and_map_from_generator() {
    let out = run(
        r#"
        const s = new Set("aba");
        console.log(JSON.stringify([...s]));
        function* gen() { yield ["x", 1]; yield ["y", 2]; }
        const m = new Map(gen());
        console.log(JSON.stringify([...m]));
        "#,
    );
    assert_eq!(out, vec!["[\"a\",\"b\"]", "[[\"x\",1],[\"y\",2]]"]);
}

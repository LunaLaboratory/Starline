// structuredClone の Map / Set / Weak コレクション対応。
// エントリ/値の複製、型 (instanceof) の維持、循環参照・共有参照の保持を確認する。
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
fn structured_clone_map_entries_type_and_independence() {
    let out = run(
        r#"
        const key = { n: 1 };
        const m = new Map();
        m.set('a', key);
        m.set(42, [1, 2]);
        const c = structuredClone(m);
        console.log(c instanceof Map, c !== m, c.size);
        console.log(c.get('a') !== key, c.get('a').n, c.get(42)[1]);
        c.get('a').n = 9;
        c.set('b', 3);
        console.log(key.n, m.size, c.size, m.has('b'));
        "#,
    );
    assert_eq!(
        out,
        vec!["true true 2", "true 1 2", "1 2 3 false"]
    );
}

#[test]
fn structured_clone_set_values_type_and_independence() {
    let out = run(
        r#"
        const o = { n: 1 };
        const s = new Set([o, 'x', NaN]);
        const c = structuredClone(s);
        console.log(c instanceof Set, c !== s, c.size, c.has('x'), c.has(NaN));
        let count = 0; for (var v of c) { count++; }
        console.log(count, c.has(o));
        c.add('y'); c.delete('x');
        console.log(s.size, c.size, s.has('y'), c.has('y'));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "true true 3 true true",
            "3 false",
            "3 3 false true",
        ]
    );
}

#[test]
fn structured_clone_collections_keep_cycles_and_shared_refs() {
    let out = run(
        r#"
        const shared = { v: 1 };
        const m = new Map();
        m.set('k', shared);
        m.set('k2', shared);
        m.set('self', m);
        const s = new Set();
        s.add(shared);
        s.add(s);
        const o = { m: m, m2: m, s: s };
        const c = structuredClone(o);
        console.log(c.m === c.m2, c.m !== m, c.m.get('k') === c.m.get('k2'));
        console.log(c.m.get('self') === c.m, c.s.has(c.s), c.s.has(c.m.get('k')));
        c.m.get('k').v = 7;
        console.log(shared.v, c.m.get('k2').v, c.s.has(shared));
        "#,
    );
    assert_eq!(
        out,
        vec!["true true true", "true true true", "1 7 false"]
    );
}

#[test]
fn structured_clone_rejects_weak_collections() {
    let out = run(
        r#"
        try { structuredClone(new WeakMap()); } catch (e) { console.log(e.name); }
        try { structuredClone(new WeakSet()); } catch (e) { console.log(e.name); }
        const wm = new WeakMap(); wm.set({}, {});
        try { structuredClone({ w: wm }); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["DataCloneError", "DataCloneError", "DataCloneError"]);
}

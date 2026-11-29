// TypedArray のコールバック・集約・コピー・反復子メソッドの回帰テスト。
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
fn map_and_filter_return_new_typed_arrays() {
    let out = run(
        r#"
        const a = new Int32Array([1, 2, 3, 4]);
        const m = a.map(x => x * 2);
        console.log(m.length, m[0], m[3], m instanceof Int32Array);
        console.log(a[0]);
        const f = a.filter(x => x % 2 === 0);
        console.log(f.length, f[0], f[1], f instanceof Int32Array);
        "#,
    );
    assert_eq!(out, vec!["4 2 8 true", "1", "2 2 4 true"]);
}

#[test]
fn reduce_for_each_and_find() {
    let out = run(
        r#"
        const a = new Uint8Array([1, 2, 3, 4]);
        console.log(a.reduce((acc, v) => acc + v));
        console.log(a.reduce((acc, v) => acc + v, 10));
        let sum = 0;
        a.forEach((v, i) => { sum += v * i; });
        console.log(sum);
        console.log(a.find(v => v > 2), a.find(v => v > 9));
        "#,
    );
    assert_eq!(out, vec!["10", "20", "20", "3 undefined"]);
}

#[test]
fn sort_reverse_and_copy_within() {
    let out = run(
        r#"
        const a = new Int32Array([3, 1, 2]);
        a.sort();
        console.log(a[0], a[1], a[2]);
        a.reverse();
        console.log(a[0], a[1], a[2]);
        a.copyWithin(1, 0, 2);
        console.log(a[0], a[1], a[2]);
        const b = new Int32Array([5, 2, 9]);
        b.sort((x, y) => y - x);
        console.log(b[0], b[1], b[2]);
        "#,
    );
    assert_eq!(out, vec!["1 2 3", "3 2 1", "3 3 2", "9 5 2"]);
}

#[test]
fn includes_index_of_slice_and_join() {
    let out = run(
        r#"
        const a = new Uint8Array([1, 2, 3, 2]);
        console.log(a.includes(2), a.includes(9), a.includes(2, 2));
        console.log(a.indexOf(2), a.indexOf(2, 2), a.indexOf(9));
        const s = a.slice(1, 3);
        console.log(s.length, s[0], s[1], s instanceof Uint8Array);
        console.log(a.join("-"), s.join());
        "#,
    );
    assert_eq!(
        out,
        vec!["true false true", "1 3 -1", "2 2 3 true", "1-2-3-2 2,3"]
    );
}

#[test]
fn typed_array_iterators() {
    let out = run(
        r#"
        const a = new Uint8Array([10, 20]);
        const it = a.values();
        console.log(it.next().value, it.next().value, it.next().done);
        const e = a.entries();
        const pair = e.next();
        console.log(pair.value[0], pair.value[1], pair.done);
        const si = a[Symbol.iterator]();
        console.log(si.next().value, si.next().value, si.next().done);
        const vals = [...a.values()];
        console.log(vals.length, vals[0], vals[1]);
        for (const x of a) { console.log(x); }
        "#,
    );
    assert_eq!(
        out,
        vec!["10 20 true", "0 10 false", "10 20 true", "2 10 20", "10", "20"]
    );
}

// String.prototype 残メソッド (trimEnd / lastIndexOf / normalize / localeCompare)
// と matchAll のエッジケースの回帰テスト。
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
fn trim_end_and_trim_right() {
    let out = run(
        r#"
        console.log("  hi \t\n".trimEnd());
        console.log("  hi \t\n".trimRight());
        console.log("  hi  ".trim());
        console.log("no space".trimEnd());
        "#,
    );
    assert_eq!(out, vec!["  hi", "  hi", "hi", "no space"]);
}

#[test]
fn last_index_of_utf16_and_from_index() {
    let out = run(
        r#"
        const s = "hello world hello";
        console.log(s.lastIndexOf("hello"));
        console.log(s.lastIndexOf("hello", 10));
        console.log(s.lastIndexOf("hello", -1));
        console.log(s.lastIndexOf("hello", 100));
        console.log(s.lastIndexOf(""));
        console.log(s.lastIndexOf("xyz"));
        console.log(s.lastIndexOf());
        console.log("😀a😀".lastIndexOf("😀"));
        "#,
    );
    assert_eq!(
        out,
        vec!["12", "0", "0", "12", "17", "-1", "-1", "3"]
    );
}

#[test]
fn normalize_canonical_forms() {
    let out = run(
        r#"
        const composed = "é";
        const decomposed = "é";
        console.log(composed.normalize("NFD") === decomposed);
        console.log(decomposed.normalize("NFC") === composed);
        console.log("Å".normalize("NFC") === "Å");
        console.log(composed.normalize() === composed);
        console.log(composed.normalize(undefined) === composed);
        "#,
    );
    assert_eq!(out, vec!["true", "true", "true", "true", "true"]);
}

#[test]
fn normalize_compatibility_forms() {
    let out = run(
        r#"
        console.log("ＡＢ".normalize("NFKC") === "AB");
        console.log("ﬁ".normalize("NFKD") === "fi");
        console.log("²".normalize("NFKC") === "2");
        console.log("é".normalize("NFKC") === "é");
        "#,
    );
    assert_eq!(out, vec!["true", "true", "true", "true"]);
}

#[test]
fn normalize_invalid_form_throws() {
    let out = run(
        r#"
        let a = false;
        let b = false;
        try { "x".normalize("NFKX"); } catch (e) { a = true; }
        try { "x".normalize("nfc"); } catch (e) { b = true; }
        console.log(a, b);
        "#,
    );
    assert_eq!(out, vec!["true true"]);
}

#[test]
fn locale_compare_returns_sign() {
    let out = run(
        r#"
        console.log("a".localeCompare("b") < 0);
        console.log("b".localeCompare("a") > 0);
        console.log("a".localeCompare("a") === 0);
        console.log("a".localeCompare() < 0);
        "#,
    );
    assert_eq!(out, vec!["true", "true", "true", "true"]);
}

#[test]
fn match_all_captures_and_index() {
    let out = run(
        r#"
        const re = /([a-z])(\d+)/g;
        const found = [];
        for (const m of "a1 b22".matchAll(re)) { found.push(m); }
        console.log(found.length);
        console.log(found[0][0], found[0][1], found[0][2]);
        console.log(found[1][0], found[1][1], found[1][2]);
        console.log(found[0].index, found[1].index);
        console.log(found[0].groups === undefined);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "2",
            "a1 a 1",
            "b22 b 22",
            "0 3",
            "true",
        ]
    );
}

#[test]
fn match_all_includes_final_empty_match() {
    let out = run(
        r#"
        const found = [];
        for (const m of "aaa".matchAll(/a*/g)) { found.push(m[0]); }
        console.log(found.length);
        console.log(found[0], "[" + found[1] + "]");
        "#,
    );
    assert_eq!(out, vec!["2", "aaa []"]);
}

#[test]
fn match_all_reads_but_does_not_mutate_last_index() {
    let out = run(
        r#"
        const re = /a/g;
        re.lastIndex = 2;
        const found = [];
        for (const m of "a a a".matchAll(re)) { found.push(m.index); }
        console.log(found.length);
        console.log(found.join(","));
        console.log(re.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["2", "2,4", "2"]);
}

#[test]
fn match_all_rejects_non_global_and_non_regexp() {
    let out = run(
        r#"
        let a = false;
        let b = false;
        try { "x".matchAll(/x/); } catch (e) { a = true; }
        try { "x".matchAll("x"); } catch (e) { b = true; }
        console.log(a, b);
        "#,
    );
    assert_eq!(out, vec!["true true"]);
}

#[test]
fn match_all_named_groups() {
    let out = run(
        r#"
        const found = [];
        for (const m of "a1".matchAll(/(?<word>[a-z])(?<num>\d+)/g)) { found.push(m); }
        console.log(found.length);
        console.log(found[0].groups.word, found[0].groups.num);
        console.log(found[0][0], found[0][1], found[0][2]);
        "#,
    );
    assert_eq!(out, vec!["1", "a 1", "a1 a 1"]);
}

#[test]
fn match_all_sticky_starts_at_last_index() {
    let out = run(
        r#"
        const re = /a/gy;
        re.lastIndex = 2;
        const found = [];
        for (const m of "a a a".matchAll(re)) { found.push(m.index); }
        console.log(found.length);
        console.log(found.join(","));
        console.log(re.lastIndex);
        "#,
    );
    assert_eq!(out, vec!["1", "2", "2"]);
}

#[test]
fn normalize_hangul_composition() {
    let out = run(
        r#"
        console.log("가".normalize("NFC").length);
        console.log("가".normalize("NFD").length);
        console.log("가".normalize("NFD").charCodeAt(0) === 4352);
        "#,
    );
    assert_eq!(out, vec!["1", "2", "true"]);
}

// RegExp.prototype.compile: pattern/flags 検証、lastIndex リセット、
// source / flags 更新、再コンパイル後のマッチ動作を検証する。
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
fn compile_updates_source_flags_and_resets_last_index() {
    let out = run(
        "const re = new RegExp('a', 'g'); \
         re.lastIndex = 5; \
         const r = re.compile('b', 'i'); \
         console.log(r, re.source, re.flags, re.lastIndex); \
         console.log(re.test('B'), re.lastIndex);",
    );
    assert_eq!(out, vec!["undefined b i 0", "true 0"]);
}

#[test]
fn compile_on_regexp_literal_updates_meta_and_matches() {
    let out = run(
        "const re = /a/g; \
         re.lastIndex = 3; \
         re.compile('b', 'g'); \
         console.log(re.source, re.flags, re.lastIndex); \
         console.log(re.test('xxb'), re.lastIndex);",
    );
    assert_eq!(out, vec!["b g 0", "true 3"]);
}

#[test]
fn compile_without_arguments_keeps_source_and_flags() {
    let out = run(
        "const re = /abc/gi; \
         re.lastIndex = 7; \
         re.compile(); \
         console.log(re.source, re.flags, re.lastIndex); \
         console.log(re.test('ABC'));",
    );
    assert_eq!(out, vec!["abc gi 0", "true"]);
}

#[test]
fn compile_rejects_duplicate_invalid_and_conflicting_flags() {
    let out = run(
        "const re = /a/g; \
         re.lastIndex = 2; \
         try { re.compile('b', 'ii'); } catch (e) { console.log(e.name); } \
         try { re.compile('b', 'z'); } catch (e) { console.log(e.name); } \
         try { re.compile('b', 'uv'); } catch (e) { console.log(e.name); } \
         console.log(re.source, re.flags, re.lastIndex);",
    );
    assert_eq!(
        out,
        vec!["SyntaxError", "SyntaxError", "SyntaxError", "a g 2"]
    );
}

#[test]
fn compile_rejects_invalid_pattern_without_mutating_state() {
    let out = run(
        "const re = /a/g; \
         re.lastIndex = 4; \
         try { re.compile('(', 'g'); } catch (e) { console.log(e.name); } \
         console.log(re.source, re.flags, re.lastIndex); \
         console.log(re.test('a'), re.lastIndex);",
    );
    assert_eq!(out, vec!["SyntaxError", "a g 4", "false 0"]);
}

#[test]
fn compile_is_exposed_on_regexp_prototype() {
    let out = run(
        "console.log(typeof RegExp.prototype.compile); \
         const re = /x/; \
         console.log(typeof re.compile); \
         console.log(re.compile('y')); \
         console.log(re.source, re.flags);",
    );
    assert_eq!(out, vec!["function", "function", "undefined", "y "]);
}

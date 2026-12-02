// haku30-07: RegExp Symbol.match/replace/search/split/matchAll must propagate
// abrupt completions from ToString / exec hooks, and must ToString the
// components used to build replacement results (ES2022 @@replace / @@split).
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
    drop(vm);
    let result = lines.borrow().clone();
    result
}

#[test]
fn symbol_methods_propagate_tostring_throw_from_argument() {
    let out = run(
        r#"
        function throwing(tag) {
          return { toString: function () { throw tag; }, valueOf: function () { throw tag; } };
        }
        function probe(name, f) {
          try { console.log(name, "OK", f()); }
          catch (e) { console.log(name, e); }
        }
        probe("match", function () { return /a/[Symbol.match](throwing("m")); });
        probe("search", function () { return /a/[Symbol.search](throwing("s")); });
        probe("replace", function () { return /a/[Symbol.replace](throwing("r"), "x"); });
        probe("split", function () { return /a/[Symbol.split](throwing("p")); });
        probe("matchAll", function () { return [.../a/g[Symbol.matchAll](throwing("ma"))]; });
        "#,
    );
    assert_eq!(
        out,
        vec![
            "match m",
            "search s",
            "replace r",
            "split p",
            "matchAll ma",
        ]
    );
}

#[test]
fn symbol_replace_tostring_of_replacement_value_and_its_abrupt_completion() {
    let out = run(
        r#"
        function throwing(tag) {
          return { toString: function () { throw tag; }, valueOf: function () { throw tag; } };
        }
        // @@replace: non-callable replaceValue is ToString-coerced.
        console.log(/a/[Symbol.replace]("a", { toString: function () { return "VAL"; } }));
        try { /a/[Symbol.replace]("a", throwing("rv")); console.log("bad"); }
        catch (e) { console.log(e); }
        console.log(/b/[Symbol.replace]("abc", 42));
        "#,
    );
    assert_eq!(out, vec!["VAL", "rv", "a42c"]);
}

#[test]
fn symbol_replace_tostring_of_callable_result_and_its_abrupt_completion() {
    let out = run(
        r#"
        function throwing(tag) {
          return { toString: function () { throw tag; }, valueOf: function () { throw tag; } };
        }
        // The replacer's return value is ToString-coerced before concatenation.
        console.log(/a/[Symbol.replace]("a", function () {
          return { toString: function () { return "FN"; } };
        }));
        try {
          /a/[Symbol.replace]("a", function () { return throwing("fr"); });
          console.log("bad");
        } catch (e) { console.log(e); }
        // The replacer itself may throw abruptly.
        try {
          /a/[Symbol.replace]("a", function () { throw "ft"; });
          console.log("bad");
        } catch (e) { console.log(e); }
        "#,
    );
    assert_eq!(out, vec!["FN", "fr", "ft"]);
}

#[test]
fn symbol_split_limit_is_touint32_and_propagates_abrupt_completion() {
    let out = run(
        r#"
        function throwing(tag) {
          return { valueOf: function () { throw tag; }, toString: function () { throw tag; } };
        }
        console.log(JSON.stringify(/a/[Symbol.split]("aaa")));
        console.log(JSON.stringify(/a/[Symbol.split]("aaa", 2)));
        console.log(JSON.stringify(/a/[Symbol.split]("aaa", 0)));
        console.log(JSON.stringify(/a/[Symbol.split]("aaa", { valueOf: function () { return 3; } })));
        try { /a/[Symbol.split]("aaa", throwing("sl")); console.log("bad"); }
        catch (e) { console.log(e); }
        "#,
    );
    assert_eq!(
        out,
        vec![
            "[\"\",\"\",\"\",\"\"]",
            "[\"\",\"\"]",
            "[]",
            "[\"\",\"\",\"\"]",
            "sl",
        ]
    );
}

#[test]
fn symbol_methods_propagate_throw_from_overridden_exec() {
    let out = run(
        r#"
        function probe(name, f) {
          try { console.log(name, "OK", f()); }
          catch (e) { console.log(name, e); }
        }
        function build() {
          var r = /a/;
          r.exec = function () { throw "execerr"; };
          return r;
        }
        probe("match", function () { return build()[Symbol.match]("a"); });
        probe("search", function () { return build()[Symbol.search]("a"); });
        probe("replace", function () { return build()[Symbol.replace]("a", "b"); });
        probe("split", function () { return build()[Symbol.split]("a"); });
        try { [...build()[Symbol.matchAll]("a")]; console.log("matchAll", "no-throw"); }
        catch (e) { console.log("matchAll", e.name); }
        "#,
    );
    // matchAll checks the g flag before calling exec, so it throws a TypeError
    // before reaching the overridden exec (ES2022 behavior).
    assert_eq!(
        out,
        vec![
            "match execerr",
            "search execerr",
            "replace execerr",
            "split execerr",
            "matchAll TypeError",
        ]
    );
}

#[test]
fn symbol_match_and_search_use_overridden_exec_result() {
    let out = run(
        r#"
        var r = /a/;
        r.exec = function () { return { 0: "custom", index: 3, input: "ignored" }; };
        var m = r[Symbol.match]("abc");
        console.log(m[0], m.index);
        console.log(r[Symbol.search]("abc"));
        var g = /a/g;
        g.exec = function () { throw "g-exec"; };
        try { g[Symbol.match]("a"); console.log("bad"); }
        catch (e) { console.log(e); }
        "#,
    );
    assert_eq!(out, vec!["custom 3", "3", "g-exec"]);
}

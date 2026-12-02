// Abrupt-completion propagation regressions: user hooks, accessors, iterator
// next/value/default-initializer throws must reach the caller and must run
// IteratorClose (return()) on every abnormal destructuring path.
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
fn destr_next_throw_propagates_and_closes() {
    let out = run(
        r#"
        var closed = 0;
        var it = {
          next: function(){ throw new Error("next"); },
          return: function(){ closed++; return {}; }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [x] = it; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["next 1"]);
}

#[test]
fn destr_value_accessor_throw_propagates_and_closes() {
    let out = run(
        r#"
        var closed = 0;
        var it = {
          next: function(){
            return { get value(){ throw new Error("value"); }, done: false };
          },
          return: function(){ closed++; return {}; }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [x] = it; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["value 1"]);
}

#[test]
fn destr_done_accessor_throw_propagates_and_closes() {
    let out = run(
        r#"
        var closed = 0;
        var it = {
          next: function(){
            return { value: 1, get done(){ throw new Error("done"); } };
          },
          return: function(){ closed++; return {}; }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [x] = it; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["done 1"]);
}

#[test]
fn destr_default_initializer_throw_propagates_and_closes() {
    let out = run(
        r#"
        var closed = 0;
        var it = {
          next: function(){ return { value: undefined, done: false }; },
          return: function(){ closed++; return {}; }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [x = (function(){ throw new Error("init"); })()] = it; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["init 1"]);
}

#[test]
fn destr_rest_next_throw_propagates_and_closes() {
    let out = run(
        r#"
        var closed = 0;
        var n = 0;
        var it = {
          next: function(){ n++; if (n === 2) throw new Error("rest-next"); return { value: n, done: false }; },
          return: function(){ closed++; return {}; }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [a, ...b] = it; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["rest-next 1"]);
}

#[test]
fn for_of_next_throw_propagates_and_closes() {
    let out = run(
        r#"
        var closed = 0;
        var it = {
          next: function(){ throw new Error("of-next"); },
          return: function(){ closed++; return {}; }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { for (var x of it) {} } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["of-next 1"]);
}

#[test]
fn destr_get_iterator_throw_propagates() {
    let out = run(
        r#"
        var closed = 0;
        var src = {
          get [Symbol.iterator](){ throw new Error("getiter"); },
          return: function(){ closed++; return {}; }
        };
        var caught = "none";
        try { var [x] = src; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["getiter 0"]);
}

#[test]
fn destr_next_getter_throw_propagates_and_closes() {
    let out = run(
        r#"
        var closed = 0;
        var it = {
          get next(){ throw new Error("getnext"); },
          return: function(){ closed++; return {}; }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [x] = it; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["getnext 1"]);
}

#[test]
fn destr_return_throw_replaces_original_exception() {
    let out = run(
        r#"
        var it = {
          next: function(){ throw new Error("original"); },
          return: function(){ throw new Error("from-return"); }
        };
        it[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [x] = it; } catch (e) { caught = e.message; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["from-return"]);
}

#[test]
fn destr_nested_closes_both_iterators() {
    let out = run(
        r#"
        var closed = "";
        function inner(tag){
          var it = {
            next: function(){ throw new Error(tag); },
            return: function(){ closed += tag; return {}; }
          };
          it[Symbol.iterator] = function(){ return this; };
          return it;
        }
        var outer = {
          next: function(){ return { value: inner("i"), done: false }; },
          return: function(){ closed += "o"; return {}; }
        };
        outer[Symbol.iterator] = function(){ return this; };
        var caught = "none";
        try { var [[a]] = outer; } catch (e) { caught = e.message; }
        console.log(caught, closed);
        "#,
    );
    assert_eq!(out, vec!["i oi"]);
}

#[test]
fn builtin_user_hooks_throw_propagates() {
    let out = run(
        r#"
        var caught = "none";
        try { [3,1,2].sort(function(){ throw new Error("cmp"); }); } catch (e) { caught = e.message; }
        console.log(caught);
        caught = "none";
        try { [1,2].map(function(){ throw new Error("cb"); }); } catch (e) { caught = e.message; }
        console.log(caught);
        caught = "none";
        try { JSON.stringify({x:1}, function(){ throw new Error("replacer"); }); } catch (e) { caught = e.message; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["cmp", "cb", "replacer"]);
}

#[test]
fn builtin_accessor_throw_propagates() {
    let out = run(
        r#"
        var src = {};
        Object.defineProperty(src, "x", {
          get: function(){ throw new Error("get-x"); },
          enumerable: true, configurable: true
        });
        var caught = "none";
        try { Object.assign({}, src); } catch (e) { caught = e.message; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["get-x"]);
}

#[test]
fn builtin_iterator_hooks_throw_propagates() {
    let out = run(
        r#"
        function iterable(hook){
          return {
            [Symbol.iterator]: function(){ return {
              next: hook,
              return: function(){ return {}; }
            }; }
          };
        }
        var caught = "none";
        try { Array.from(iterable(function(){ throw new Error("from-next"); })); }
        catch (e) { caught = e.message; }
        console.log(caught);
        caught = "none";
        try { new Map(iterable(function(){ throw new Error("map-next"); })); }
        catch (e) { caught = e.message; }
        console.log(caught);
        caught = "none";
        try { Array.from(iterable(function(){ return { get value(){ throw new Error("from-val"); }, done: false }; })); }
        catch (e) { caught = e.message; }
        console.log(caught);
        "#,
    );
    assert_eq!(out, vec!["from-next", "map-next", "from-val"]);
}

// Iterator conformance: the global `Iterator` object and its helpers, iterator
// closing (for-of / destructuring), async iterator protocol edge cases,
// generator return/throw, and destructuring iterator behavior.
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

// ---------------------------------------------------------------------------
// Iterator global / helpers
// ---------------------------------------------------------------------------

#[test]
fn iterator_global_is_installed_and_from_normalizes() {
    let out = run(
        r#"
        console.log(typeof Iterator, typeof Iterator.from, typeof Iterator.concat);
        var wrapped = Iterator.from([1,2]);
        console.log(wrapped[Symbol.iterator]() === wrapped,
                    wrapped.next().value, wrapped.next().value, wrapped.next().done);
        var direct = { next: function(){ return { value: 42, done: true }; } };
        direct[Symbol.iterator] = function(){ return this; };
        var w2 = Iterator.from(direct);
        console.log(w2 !== direct, w2.next().value);
        try { Iterator.from(1); } catch (e) { console.log(e.name); }
        try { new Iterator(); } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(
        out,
        vec![
            "function function function",
            "true 1 2 true",
            "true 42",
            "TypeError",
            "TypeError",
        ]
    );
}

#[test]
fn iterator_helpers_map_filter_take_drop() {
    let out = run(
        r#"
        var src = [1,2,3,4];
        console.log(Iterator.from(src).map(function(x){ return x*2; }).toArray().join(","));
        console.log(Iterator.from(src).filter(function(x){ return x % 2 === 0; }).toArray().join(","));
        console.log(Iterator.from(src).take(2).toArray().join(","));
        console.log(Iterator.from(src).drop(2).toArray().join(","));
        console.log(Iterator.from(src).map(function(x){return x+1;})
                        .filter(function(x){return x>2;}).toArray().join(","));
        "#,
    );
    assert_eq!(out, vec!["2,4,6,8", "2,4", "1,2", "3,4", "3,4,5"]);
}

#[test]
fn iterator_helpers_reductions_flatmap_and_concat() {
    let out = run(
        r#"
        console.log(Iterator.from([1,2,3,4]).reduce(function(a,b){ return a+b; }, 0));
        console.log(Iterator.from([1,2,3]).reduce(function(a,b){ return a+b; }));
        console.log(Iterator.from([1,2,3]).some(function(x){ return x === 2; }));
        console.log(Iterator.from([1,2,3]).every(function(x){ return x > 0; }));
        console.log(Iterator.from([1,2,3]).find(function(x){ return x > 1; }));
        console.log(Iterator.from([1,2,3]).join("-"));
        var seen = [];
        Iterator.from([1,2]).forEach(function(x,i){ seen.push(i + ":" + x); });
        console.log(seen.join(","));
        console.log(Iterator.from([[1,2],[3],[4,5]]).flatMap(function(x){ return x; }).toArray().join(","));
        console.log(Iterator.concat([1,2], [3], [4,5]).toArray().join(","));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "10",
            "6",
            "true",
            "true",
            "2",
            "1-2-3",
            "0:1,1:2",
            "1,2,3,4,5",
            "1,2,3,4,5",
        ]
    );
}

#[test]
fn iterator_helpers_close_underlying_iterator() {
    let out = run(
        r#"
        var log = [];
        var it = {
          n: 0,
          next: function(){ this.n++; return { value: this.n, done: this.n > 4 }; },
          return: function(v){ log.push("return"); return { value: v, done: true }; }
        };
        it[Symbol.iterator] = function(){ return this; };
        console.log(Iterator.from(it).take(1).toArray().join(","));
        console.log(log.join(","));
        "#,
    );
    assert_eq!(out, vec!["1", "return"]);
}

// ---------------------------------------------------------------------------
// Iterator closing (for-of)
// ---------------------------------------------------------------------------

fn make_close_iter() -> &'static str {
    r#"
    var log = [];
    var it = {
      n: 0,
      next: function(){ this.n++; return { value: this.n, done: this.n > 4 }; },
      return: function(v){ log.push("return" + v); return { value: v, done: true }; }
    };
    it[Symbol.iterator] = function(){ return this; };
    "#
}

#[test]
fn for_of_break_closes_iterator() {
    let src = format!(
        "{}\nfor (var x of it) {{ log.push(x); if (x === 2) break; }}\nconsole.log(log.join(\",\"));",
        make_close_iter()
    );
    assert_eq!(run(&src), vec!["1,2,returnundefined"]);
}

#[test]
fn for_of_throw_closes_iterator() {
    let src = format!(
        "{}\ntry {{ for (var x of it) {{ log.push(x); throw new Error(\"boom\"); }} }} catch(e) {{ log.push(\"caught\"); }}\nconsole.log(log.join(\",\"));",
        make_close_iter()
    );
    assert_eq!(run(&src), vec!["1,returnundefined,caught"]);
}

// ---------------------------------------------------------------------------
// Destructuring iterator behavior
// ---------------------------------------------------------------------------

#[test]
fn array_destructuring_partial_closes_iterator() {
    let src = format!(
        "{}\nvar a;\n[a] = it;\nconsole.log(a, log.join(\",\"));",
        make_close_iter()
    );
    assert_eq!(run(&src), vec!["1 returnundefined"]);
}

#[test]
fn array_destructuring_rest_drains_to_completion() {
    let out = run(
        r#"
        var it = [1,2,3][Symbol.iterator]();
        var a, rest;
        [a, ...rest] = it;
        console.log(a, rest.join(","));
        var [x, , z] = [10,20,30];
        console.log(x, z);
        var [[p, q]] = [[1,[2,3]]];
        console.log(p, q.join(","));
        "#,
    );
    assert_eq!(out, vec!["1 2,3", "10 30", "1 2,3"]);
}

// ---------------------------------------------------------------------------
// Generator return / throw
// ---------------------------------------------------------------------------

#[test]
fn generator_return_and_throw_run_finally() {
    let out = run(
        r#"
        var log = [];
        function* g(){ try { yield 1; yield 2; } finally { log.push("finally"); } }
        var x = g();
        console.log(x.next().value);
        console.log(x.return(9).value, x.next().done);
        console.log(log.join(","));
        var y = g(); y.next();
        try { y.throw(new Error("e")); } catch(e) { console.log("thrown", e.message); }
        console.log(log.join(","));
        "#,
    );
    assert_eq!(
        out,
        vec!["1", "9 true", "finally", "thrown e", "finally,finally"]
    );
}

// ---------------------------------------------------------------------------
// Async iterator protocol edge cases
// ---------------------------------------------------------------------------

#[test]
fn for_await_awaits_result_and_value() {
    let out = run(
        r#"
        var log = [];
        (async function(){
          for await (var x of [Promise.resolve(7), 8]) log.push(x);
          console.log(log.join(","));
        })();
        "#,
    );
    assert_eq!(out, vec!["7,8"]);
}

#[test]
fn for_await_prefers_async_iterator_and_closes_on_break() {
    let out = run(
        r#"
        var log = [];
        var ai = {
          i: 0,
          next: function(){
            var i = this.i++;
            log.push("next" + i);
            return Promise.resolve({ value: i, done: i > 2 });
          },
          return: function(){ log.push("return"); return { value: undefined, done: true }; }
        };
        ai[Symbol.asyncIterator] = function(){ log.push("factory"); return this; };
        (async function(){
          for await (var x of ai) { log.push("v" + x); if (x === 2) break; }
          console.log(log.join(","));
        })();
        "#,
    );
    assert_eq!(out, vec!["factory,next1,v1,next2,v2,return"]);
}

// ---------------------------------------------------------------------------
// Generic ES2022 iterator protocol residuals
// ---------------------------------------------------------------------------

#[test]
fn iterator_result_must_be_object() {
    let out = run(
        r#"
        // next() が Object を返さない場合 (for-of)。
        var bad = { next: function(){ return 1; } };
        bad[Symbol.iterator] = function(){ return this; };
        try { for (var x of bad) {} } catch (e) { console.log(e.name); }

        // @@iterator が Object を返さない場合。
        var factory = {}; factory[Symbol.iterator] = function(){ return 42; };
        try { for (var x of factory) {} } catch (e) { console.log(e.name); }

        // 分割代入の next() も同じく検証する。
        var a;
        try { [a] = bad; } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["TypeError", "TypeError", "TypeError"]);
}

#[test]
fn iterator_done_uses_to_boolean() {
    let out = run(
        r#"
        function make(done) {
          var it = {
            n: 0,
            next: function(){
              this.n++;
              var d = (this.n === 1) ? done : true;
              return { value: this.n, done: d };
            }
          };
          it[Symbol.iterator] = function(){ return this; };
          return it;
        }
        var log = [];
        for (var x of make(1)) log.push(x);          // truthy -> 0 回
        for (var x of make('0')) log.push(x);        // truthy -> 0 回
        for (var x of make({})) log.push(x);         // truthy -> 0 回
        for (var x of make(0)) log.push(x);          // falsy -> 1 回
        for (var x of make(undefined)) log.push(x);  // falsy -> 1 回
        console.log(log.join(","));
        "#,
    );
    assert_eq!(out, vec!["1,1"]);
}

#[test]
fn non_callable_iterator_methods_throw() {
    let out = run(
        r#"
        var o = {}; o[Symbol.iterator] = 1;
        try { for (var x of o) {} } catch (e) { console.log(e.name); }
        var a;
        try { [a] = o; } catch (e) { console.log(e.name); }

        var it = { next: 1 };
        it[Symbol.iterator] = function(){ return this; };
        try { for (var x of it) {} } catch (e) { console.log(e.name); }

        var it2 = {
          next: function(){ return { value: 1, done: false }; },
          return: 1
        };
        it2[Symbol.iterator] = function(){ return this; };
        try { for (var x of it2) { break; } } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(
        out,
        vec!["TypeError", "TypeError", "TypeError", "TypeError"]
    );
}

#[test]
fn iterator_close_result_must_be_object() {
    let out = run(
        r#"
        var closed = 0;
        var it = {
          next: function(){ return { value: 1, done: false }; },
          return: function(){ closed++; return 1; }
        };
        it[Symbol.iterator] = function(){ return this; };
        try { for (var x of it) { break; } } catch (e) { console.log(e.name); }
        console.log(closed);

        var a;
        try { [a] = it; } catch (e) { console.log(e.name); }
        "#,
    );
    assert_eq!(out, vec!["TypeError", "1", "TypeError"]);
}

#[test]
fn empty_array_destructuring_closes_iterator() {
    let out = run(
        r#"
        var log = [];
        var it = {
          next: function(){ log.push('next'); return { done: true }; },
          return: function(){ log.push('return'); return {}; }
        };
        it[Symbol.iterator] = function(){ log.push('factory'); return this; };
        var [] = it;
        for ([] of [it]) { log.push('body'); }
        console.log(log.join(','));
        "#,
    );
    assert_eq!(out, vec!["factory,return,factory,return,body"]);
}

#[test]
fn custom_symbol_iterator_with_prototype_methods() {
    let out = run(
        r#"
        function Iter(){ this.i = 0; }
        Iter.prototype.next = function(){ return { value: ++this.i, done: this.i > 2 }; };
        Iter.prototype.return = function(){ return { value: 0, done: true }; };
        var iterable = {};
        iterable[Symbol.iterator] = function(){ return new Iter(); };
        var log = [];
        for (var x of iterable) log.push(x);
        console.log(log.join(','));
        var [a, b, ...rest] = iterable;
        console.log(a, b, rest.length);
        "#,
    );
    assert_eq!(out, vec!["1,2", "1 2 0"]);
}

#[test]
fn for_of_close_resolves_return_added_after_iterator_creation() {
    // IteratorClose must GetMethod("return") at close time, not rely solely on
    // the method cached by for-of initialization.
    let out = run(
        r#"
        var log = [];
        var it = { n: 0, next: function(){ this.n++; return { value: this.n, done: false }; } };
        it[Symbol.iterator] = function(){ return this; };
        for (var x of it) {
          log.push(x);
          it.return = function(){ log.push('return'); return {}; };
          if (x === 2) break;
        }
        console.log(log.join(','));
        "#,
    );
    assert_eq!(out, vec!["1,2,return"]);
}

#[test]
fn for_of_close_return_throw_keeps_its_own_error() {
    // A throwing return() completes abruptly with its own exception; the
    // IteratorClose result validation must not replace it with a TypeError.
    let out = run(
        r#"
        var it = {
          next: function(){ return { value: 1, done: false }; },
          return: function(){ throw new RangeError('close boom'); }
        };
        it[Symbol.iterator] = function(){ return this; };
        try { for (var x of it) { break; } } catch (e) { console.log(e.name, e.message); }
        "#,
    );
    assert_eq!(out, vec!["RangeError close boom"]);
}

#[test]
fn destructuring_closes_iterator_on_throw() {
    let out = run(
        r#"
        var closeCalls = 0;
        function makeIter() {
          var i = 0; var vals = [1,2,3,4];
          return {
            next() { if (i < vals.length) { var v = vals[i++]; return {value:v, done:false}; } return {value:undefined, done:true}; },
            return() { closeCalls++; return {value:undefined, done:true}; }
          };
        }
        var iterable = {};
        iterable[Symbol.iterator] = function() { return makeIter(); };
        try { var [a, b] = iterable; throw new Error('boom'); } catch (e) { console.log('caught', e.message); }
        console.log('closeCalls', closeCalls);
        "#,
    );
    assert_eq!(out, vec!["caught boom", "closeCalls 1"]);
}

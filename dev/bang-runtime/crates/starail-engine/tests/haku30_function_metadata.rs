// haku30-03: function-metadata residual regressions.
// Every callable global / constructor is registered through the shared
// name/length/prototype initializer (ES2022 descriptor semantics):
//   name     { writable: false, enumerable: false, configurable: true }
//   length   { writable: false, enumerable: false, configurable: true }
//   prototype (ctors only) { writable: false, enumerable: false, configurable: false }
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

/// Descriptor flag suffix: W/E/C where the attribute is true, "-" otherwise.
const FLAGS: &str = r#"
function flags(d) {
  if (d === undefined) return "-";
  return (d.writable ? "W" : "-") + (d.enumerable ? "E" : "-") + (d.configurable ? "C" : "-");
}
"#;

#[test]
fn global_constructors_share_name_length_prototype_metadata() {
    let out = run(&format!(
        r#"
        {FLAGS}
        var cases = [
          ["Object",1],["Function",1],["Array",1],["String",1],["Number",1],
          ["Boolean",1],["Symbol",0],["BigInt",1],["Date",7],["RegExp",2],
          ["Error",1],["TypeError",1],["AggregateError",2],["Map",0],["Set",0],
          ["WeakMap",0],["WeakSet",0],["WeakRef",1],["FinalizationRegistry",1],
          ["Promise",1],["ArrayBuffer",1],["SharedArrayBuffer",1],["DataView",1],
          ["Uint8Array",3],["Int8Array",3],["Uint16Array",3],["Int16Array",3],
          ["Uint32Array",3],["Int32Array",3],["Float32Array",3],["Float64Array",3],
          ["Uint8ClampedArray",3],["BigInt64Array",3],["BigUint64Array",3]
        ];
        for (var i = 0; i < cases.length; i++) {{
          var n = cases[i][0], len = cases[i][1], c = globalThis[n];
          console.log(c.name === n, c.length === len,
            flags(Object.getOwnPropertyDescriptor(c, "name")),
            flags(Object.getOwnPropertyDescriptor(c, "length")),
            flags(Object.getOwnPropertyDescriptor(c, "prototype")));
        }}
        "#
    ));
    assert_eq!(out.len(), 34);
    for line in &out {
        assert_eq!(line, "true true --C --C ---", "global ctor metadata: {line}");
    }
}

#[test]
fn nested_intl_constructors_share_the_same_initializer() {
    // Intl.* are constructors but not global bindings, so a global-only sweep
    // misses them. They must still get the shared name/length/prototype boundary.
    let out = run(&format!(
        r#"
        {FLAGS}
        for (var n of ["NumberFormat", "DateTimeFormat", "Collator"]) {{
          var c = Intl[n];
          console.log(c.name === n, c.length === 0,
            flags(Object.getOwnPropertyDescriptor(c, "name")),
            flags(Object.getOwnPropertyDescriptor(c, "length")),
            flags(Object.getOwnPropertyDescriptor(c, "prototype")));
        }}
        "#
    ));
    assert_eq!(
        out,
        vec!["true true --C --C ---"; 3]
    );
}

#[test]
fn builtin_functions_have_spec_name_and_length() {
    let out = run(&format!(
        r#"
        {FLAGS}
        console.log(JSON.parse.name, JSON.parse.length,
          flags(Object.getOwnPropertyDescriptor(JSON.parse, "name")),
          flags(Object.getOwnPropertyDescriptor(JSON.parse, "length")));
        for (var n of ["resolve", "reject", "all", "race", "allSettled", "any"]) {{
          var f = Promise[n];
          console.log(f.name === n, f.length === 1,
            flags(Object.getOwnPropertyDescriptor(f, "name")),
            flags(Object.getOwnPropertyDescriptor(f, "length")),
            Object.getOwnPropertyDescriptor(f, "prototype") === undefined);
        }}
        console.log(Function.prototype.name === "", Function.prototype.length === 0,
          Object.getOwnPropertyDescriptor(Function.prototype, "prototype") === undefined);
        "#
    ));
    let expected: Vec<String> = vec![
        "parse 2 --C --C".to_string(),
        "true true --C --C true".to_string(),
        "true true --C --C true".to_string(),
        "true true --C --C true".to_string(),
        "true true --C --C true".to_string(),
        "true true --C --C true".to_string(),
        "true true --C --C true".to_string(),
        "true true true".to_string(),
    ];
    assert_eq!(out, expected);
}

#[test]
fn user_and_bound_functions_keep_shared_metadata() {
    let out = run(&format!(
        r#"
        {FLAGS}
        function f(a, b, c) {{ "use strict"; }}
        var b1 = f.bind(null, 1);
        console.log(f.name, f.length,
          flags(Object.getOwnPropertyDescriptor(f, "name")),
          flags(Object.getOwnPropertyDescriptor(f, "length")));
        console.log(b1.name, b1.length,
          flags(Object.getOwnPropertyDescriptor(b1, "name")),
          flags(Object.getOwnPropertyDescriptor(b1, "length")));
        "#
    ));
    assert_eq!(out, vec!["f 3 --C --C", "bound f 2 --C --C"]);
}

// Regression tests for Error cause / descriptors / stack / name / message.
use starail_engine::vm::RecordHost;
use starail_engine::Vm;

fn run(src: &str) -> Vec<String> {
    let mut vm = Vm::new(RecordHost::new());
    vm.run_source(src).unwrap();
    vm.host().lines.clone()
}

#[test]
fn cause_is_non_enumerable_and_descriptor_correct() {
    let lines = run(
        "var cause = {code: 42}; \
         var e = new Error('boom', {cause: cause}); \
         console.log(Object.keys(e).length, e.cause.code, e.cause === cause); \
         var d = Object.getOwnPropertyDescriptor(e, 'cause'); \
         console.log(d.value === cause, d.writable, d.enumerable, d.configurable); \
         var f = TypeError('t', {cause: 'why'}); \
         console.log(f.cause, f.name, Object.keys(f).length);",
    );
    assert_eq!(lines, vec!["0 42 true", "true true false true", "why TypeError 0"]);
}

#[test]
fn name_message_and_stack_are_non_enumerable() {
    let lines = run(
        "var e = new TypeError('bad'); \
         var dn = Object.getOwnPropertyDescriptor(e, 'name'); \
         var dm = Object.getOwnPropertyDescriptor(e, 'message'); \
         var ds = Object.getOwnPropertyDescriptor(e, 'stack'); \
         console.log(dn.value, dn.writable, dn.enumerable, dn.configurable); \
         console.log(dm.value, dm.writable, dm.enumerable, dm.configurable); \
         console.log(typeof ds.value === 'string', ds.writable, ds.enumerable, ds.configurable); \
         console.log(e.stack.indexOf('TypeError: bad') === 0); \
         console.log(Object.keys(e).length, Object.getOwnPropertyNames(e).length);",
    );
    assert_eq!(
        lines,
        vec![
            "TypeError true false true",
            "bad true false true",
            "true true false true",
            "true",
            "0 3",
        ]
    );
}

#[test]
fn error_prototype_properties_are_non_enumerable() {
    let lines = run(
        "var dn = Object.getOwnPropertyDescriptor(Error.prototype, 'name'); \
         var dm = Object.getOwnPropertyDescriptor(Error.prototype, 'message'); \
         console.log(dn.value, dn.writable, dn.enumerable, dn.configurable); \
         console.log(JSON.stringify(dm.value), dm.writable, dm.enumerable, dm.configurable); \
         console.log(Object.keys(Error.prototype).length); \
         console.log(typeof Error.prototype.toString); \
         console.log(Object.getOwnPropertyDescriptor(TypeError.prototype, 'name').value); \
         console.log(Object.getOwnPropertyDescriptor(Error.prototype, 'toString').enumerable);",
    );
    assert_eq!(
        lines,
        vec![
            "Error true false true",
            "\"\" true false true",
            "0",
            "function",
            "TypeError",
            "false",
        ]
    );
}

#[test]
fn error_to_string_follows_spec_cases() {
    let lines = run(
        "console.log(new Error().toString(), String(new Error()), '' + new Error()); \
         console.log(new Error('x').toString()); \
         var e = new Error('m'); e.name = ''; console.log(e.toString()); \
         var f = new Error(); f.name = ''; f.message = ''; console.log(f.toString()); \
         var o = {name: 'Foo', message: 'bar', __proto__: Error.prototype}; \
         console.log(o.toString()); \
         var p = {__proto__: Error.prototype}; \
         console.log(p.toString());",
    );
    assert_eq!(
        lines,
        vec!["Error Error Error", "Error: x", "m", "Error", "Foo: bar", "Error"]
    );
}

#[test]
fn aggregate_error_errors_is_non_enumerable() {
    let lines = run(
        "var ae = new AggregateError([1, 2], 'agg', {cause: 9}); \
         var d = Object.getOwnPropertyDescriptor(ae, 'errors'); \
         console.log(Array.isArray(d.value), d.writable, d.enumerable, d.configurable); \
         console.log(Object.keys(ae).length, ae.errors.length, ae.cause, ae.message); \
         console.log(ae.toString());",
    );
    assert_eq!(
        lines,
        vec!["true true false true", "0 2 9 agg", "AggregateError: agg"]
    );
}

#[test]
fn for_in_skips_non_enumerable_error_properties() {
    let lines = run(
        "var e = new Error('boom', {cause: 1}); \
         var n = 0; for (var k in e) { n++; } console.log(n); \
         var o = {a: 1}; Object.defineProperty(o, 'hidden', {value: 2, enumerable: false}); \
         var keys = ''; for (var k in o) { keys += k + ','; } console.log(keys);",
    );
    assert_eq!(lines, vec!["0", "a,"]);
}

#[test]
fn error_properties_remain_writable_and_configurable() {
    let lines = run(
        "var e = new Error('x', {cause: 1}); \
         e.name = 'Custom'; e.message = 'y'; e.stack = 'trace'; \
         console.log(e.toString(), e.stack); \
         console.log(delete e.cause, e.cause); \
         console.log(delete e.name, e.name);",
    );
    // name を消すと Error.prototype.name が継承される (仕様どおり)。
    assert_eq!(lines, vec!["Custom: y trace", "true undefined", "true Error"]);
}

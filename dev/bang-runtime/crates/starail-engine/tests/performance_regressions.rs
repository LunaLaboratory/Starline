// Focused regressions for allocation-cell reuse and borrowed array hot paths.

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

fn run(source: &str, gc_threshold: usize) -> Vec<String> {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost {
        lines: lines.clone(),
    });
    vm.set_low_memory_gc(gc_threshold);
    vm.run_source(source)
        .unwrap_or_else(|error| panic!("execution error: {error}\n--- source ---\n{source}"));
    let captured = lines.borrow().clone();
    captured
}

#[test]
fn array_length_and_index_reads_observe_mutation() {
    let output = run(
        r#"
        var values = [1, 2, 3];
        console.log(values.length, values[1]);
        values[1] = 20;
        values.push(4);
        console.log(values.length, values[1], values[3]);
        values.length = 2;
        console.log(values.length, values[2], 2 in values);
        "#,
        128,
    );
    assert_eq!(output, vec!["3 2", "4 20 4", "2 undefined false"]);
}

#[test]
fn array_holes_still_resolve_through_array_prototype() {
    let output = run(
        r#"
        Array.prototype[1] = 99;
        var values = [1, , 3];
        console.log(values[1], 1 in values);
        delete values[0];
        console.log(values[0], 0 in values);
        "#,
        128,
    );
    assert_eq!(output, vec!["99 true", "undefined false"]);
}

#[test]
fn frequent_collection_keeps_array_and_closure_roots_live() {
    let output = run(
        r#"
        function make(value) { return { value: value }; }
        var kept = make(42);
        var roots = [kept];
        for (var i = 0; i < 1000; i++) {
            var temporary = [i, i + 1, { value: i }];
            kept.value = i;
        }
        console.log(roots[0].value, roots.length, kept.value);
        "#,
        1,
    );
    assert_eq!(output, vec!["999 1 999"]);
}

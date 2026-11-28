use starail_engine::vm::RecordHost;
use starail_engine::Vm;

#[test]
fn gc_cycle_closure_env() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function createCycle() {
            let a = {};
            let b = {};
            a.ref = b;
            b.ref = a;
            function closure() { return a; }
            return closure;
        }
        let fn = createCycle();
        fn = null;
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_nested_closure() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function outer() {
            let x = 10;
            function inner() { return x; }
            return inner;
        }
        let f = outer();
        if (f() !== 10) throw "wrong";
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
        if (f() !== 10) throw "wrong after gc";
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_generator_lifecycle() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function* gen() {
            let x = 42;
            yield x;
            return x;
        }
        let g = gen();
        if (g.next().value !== 42) throw "wrong";
        if (g.next().value !== 42) throw "wrong";
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_closure_escape() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        function makeCounter() {
            let count = 0;
            return {
                inc: () => ++count,
                get: () => count
            };
        }
        let c = makeCounter();
        c.inc();
        c.inc();
        if (c.get() !== 2) throw "wrong";
        c = null;
        let arr = [];
        for (let i = 0; i < 200; i++) { arr.push({}); }
    "#;
    vm.run_source(src).unwrap();
}

#[test]
fn gc_long_running() {
    let mut vm = Vm::new(RecordHost::new());
    let src = r#"
        for (let i = 0; i < 1000; i++) {
            let obj = { value: i };
            let f = () => obj.value;
        }
    "#;
    vm.run_source(src).unwrap();
}

import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

anchor = """    #[test]
    fn arithmetic_and_console() {"""
tests = '''    #[test]
    fn eval_single_expression_returns_value() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(eval('1 + 2')); console.log(eval('true')); console.log(eval('switch (\\"a\\") { default: case \\"a\\": 7; }'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "true", "7"]);
    }

    #[test]
    fn eval_in_if_test_keeps_stack_aligned() {
        // eval を if の条件に使い、else 側へ分岐しても壊れないこと
        // (eval が命令列を途中挿入するので飛び先の補正が必要)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "if (eval('true')) { console.log('then'); } else { console.log('else'); } if (eval('false')) { console.log('no'); } else { console.log('else2'); } try { if (eval('true')) { } else { throw new Error('x'); } } catch (e) { console.log('caught'); } console.log('end');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["then", "else2", "caught", "end"]);
    }

    #[test]
    fn eval_statements_return_undefined() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(eval('var q = 1; q + 1;')); console.log(eval('var w = 2;'));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["undefined", "undefined"]);
    }

    #[test]
    fn array_and_object_static_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(Array.isArray([1])); console.log(Array.isArray('x')); console.log(Object.keys({a: 1, b: 2}).join(',')); console.log(Object.values({a: 1, b: 2}).join(',')); const t = {}; Object.assign(t, {x: 1}); console.log(t.x); const d = Object.getOwnPropertyDescriptor({a: 5}, 'a'); console.log(d.value);",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true", "false", "a,b", "1,2", "1", "5"]
        );
    }

    #[test]
    fn array_rest_with_pattern() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const [a, ...[b, c]] = [1, 2, 3]; console.log(a + b + c); function f([p, ...q]) { return p + q.length; } console.log(f([7, 8, 9]));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "9"]);
    }

''' + anchor
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, tests, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("tests added")

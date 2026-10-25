import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

anchor = """    #[test]
    fn arithmetic_and_console() {"""
tests = '''    #[test]
    fn for_of_destructuring_without_declaration() {
        // `for ([a, b] of x)` / `for ({a} of x)` は宣言を使わない代入形。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let a = 0; let b = 0; for ([a, b] of [[1, 2], [3, 4]]) { console.log(a + b); } let x = 0; let y = 0; for ({x, y} of [{x: 1, y: 2}]) { console.log(x + y); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "7", "3"]);
    }

    #[test]
    fn for_of_assign_pattern_with_default() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let p = 0; let q = 0; for ([p, q = 9] of [[1]]) { console.log(p + q); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn break_inside_finally_inside_loop() {
        // finally 本文中の break が finally 自身を再展開して
        // コンパイラが無限再帰していた事故の回帰テスト。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let n = 0; for (const x of [1, 2, 3]) { try { } finally { n = n + 1; break; } } console.log(n);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
        vm.host.lines.clear();
        vm.run_source(
            "let m = 0; while (m < 5) { try { } finally { m = m + 1; if (m > 1) { break; } } } console.log(m);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

''' + anchor
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, tests, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("tests added")

import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

old = """    assert!(vm.run_source("function* gen() { yield* [1]; }").is_err());"""
new = """    // yield_star_delegates_to_array 等に置き換えなので何もしない。"""
# 該当テスト全体を置き換える
old_block = """    #[test]
    fn yield_star_is_unsupported() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("function* gen() { yield* [1]; }").is_err());
    }"""
new_block = """    #[test]
    fn yield_star_delegates_to_array() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield* [1, 2]; yield 3; } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "3", "true"]);
    }

    #[test]
    fn yield_star_delegates_to_generator() {
        let mut vm = Vm::new(RecordHost::new());
        // yield* は反復子の戻り値を式の値にする。
        vm.run_source(
            "function* inner() { yield 1; return 9; } function* outer() { const r = yield* inner(); console.log(r); yield* inner(); } const g = outer(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "9", "1", "true"]);
    }

    #[test]
    fn yield_star_nested_in_loop() {
        // 同じ yield* を繰り返しても内部状態が混ざらないこと。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* inner() { yield 1; yield 2; } function* outer() { for (let i = 0; i < 2; i = i + 1) { yield* inner(); } } const g = outer(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "1", "2", "true"]);
    }

    #[test]
    fn next_passes_value_to_yield() {
        // .next(v) の v が yield 式の評価値になる。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* g() { const a = yield 1; const b = yield 2; return a + b; } const it = g(); console.log(it.next().value); console.log(it.next(10).value); console.log(it.next(20).value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "30"]);
    }"""
assert s.count(old_block) == 1, ("block", s.count(old_block))
s = s.replace(old_block, new_block, 1)

# 既存の generator テストも増やす: yield* の式値 + for-of
old2 = """    #[test]
    fn generator_explicit_return() {"""
new2 = """    #[test]
    fn generator_for_of_inside_body() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* g() { for (const x of [1, 2]) { yield x; } } const it = g(); console.log(it.next().value); console.log(it.next().value); console.log(it.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "true"]);
    }

    #[test]
    fn generator_explicit_return() {"""
assert s.count(old2) == 1, ("old2", s.count(old2))
s = s.replace(old2, new2, 1)

# `+` の文字列連結テストを追加
old3 = """    #[test]
    fn arithmetic_and_console() {"""
new3 = """    #[test]
    fn plus_concatenates_strings() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log('a=' + 1); console.log(1 + 'b'); console.log('x' + 'y'); console.log(1 + 2);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["a=1", "1b", "xy", "3"]);
    }

    #[test]
    fn arithmetic_and_console() {"""
assert s.count(old3) == 1, ("old3", s.count(old3))
s = s.replace(old3, new3, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("tests updated")

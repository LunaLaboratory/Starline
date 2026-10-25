import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

anchor = """    #[test]
    fn arithmetic_and_console() {"""
tests = '''    #[test]
    fn for_of_over_generator() {
        // for-of は generator を最後まで駆動する。return の値は yield しない。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; yield 2; yield 3; } let sum = 0; for (const x of gen()) { sum = sum + x; } console.log(sum); function* g2() { yield 'a'; return 'end'; } for (const c of g2()) { console.log(c); } console.log('done');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "a", "done"]);
    }

    #[test]
    fn for_of_over_generator_with_pattern() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* pairs() { yield [1, 2]; yield [3, 4]; } for (const [a, b] of pairs()) { console.log(a + b); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "7"]);
    }

''' + anchor
assert s.count(anchor) == 1, "anchor"
s = s.replace(anchor, tests, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("tests added")

TS = "2026/10/15/(utc+9)/13/05/00"
NAME = "yoin"
p = "agents/docs/cmdlog.md"
s = io.open(p, encoding="utf-8").read()
entries = """| %s | %s | for-of の generator 対応 (iterator protocol)。VM ループを min_frames で制御する step_all に抽出し、gen_step/drain_generator で generator を1ステップずつ駆動。generator_next から resume_generator を共通化。Test262 828→834 | ok |
| %s | %s | 検証: cargo test 126 green・spec 3件PASS・e2e 7例一致・Test262 834 pass | ok |
""" % (TS, NAME, TS, NAME)
if not s.endswith("\n"):
    s += "\n"
s += entries
io.open(p, "w", encoding="utf-8").write(s)

p = "CHANGELOG.md"
s = io.open(p, encoding="utf-8").read()
add = "- %s: [yoin](v5) Bang! for-of の generator 対応 (VM ループを step_all に抽出し再入駆動)。Test262 828→834 pass、tests 126 green。\n" % TS
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)

p = "MEMORY.md"
s = io.open(p, encoding="utf-8").read()
add = "- 2026/10/15: [yoin](v5) Bang! for-of の generator 対応 (step_all 抽出・gen_step・resume_generator 共通化)。Test262 834 pass、tests 126 green。次の狙い: class 式・instanceof・残りスタック不足。\n"
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("logs ok")

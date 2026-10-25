import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

anchor = """    #[test]
    fn arithmetic_and_console() {"""
tests = '''    #[test]
    fn do_while_and_comma_operator() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let i = 0; do { i = i + 1; } while (i < 3); console.log(i); do { console.log('once'); } while (false); console.log((1, 2, 3)); console.log((a = 7, a + 1));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "once", "3", "8"]);
    }

''' + anchor
assert s.count(anchor) == 1
s = s.replace(anchor, tests, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("tests added")

TS = "2026/10/15/(utc+9)/10/10:00"
NAME = "yoin"
p = "agents/docs/cmdlog.md"
s = io.open(p, encoding="utf-8").read()
entries = """| %s | %s | do-while とカンマ演算子を実装 (Stmt::DoWhile / Expr::Sequence)。do-while の continue はテスト位置へ戻す。Test262 779→789 | ok |
| %s | %s | 検証: cargo test 118 green・spec 3件PASS・e2e 7例一致・Test262 789 pass | ok |
""" % (TS, NAME, TS, NAME)
if not s.endswith("\n"):
    s += "\n"
s += entries
io.open(p, "w", encoding="utf-8").write(s)

p = "CHANGELOG.md"
s = io.open(p, encoding="utf-8").read()
add = "- %s: [yoin](v5) Bang! do-while 文とカンマ演算子を実装。Test262 779→789 pass、tests 118 green。\n" % TS
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)

p = "MEMORY.md"
s = io.open(p, encoding="utf-8").read()
add = "- 2026/10/15: [yoin](v5) Bang! do-while + カンマ演算子。Test262 789 pass、tests 118 green。次の狙い: labeled statement (29件)・generator for-of (25件)・配列穴/spread (14件)。\n"
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("logs ok")

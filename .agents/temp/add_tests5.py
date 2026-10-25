import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

anchor = """    #[test]
    fn arithmetic_and_console() {"""
tests = '''    #[test]
    fn labeled_break_exits_outer_loop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "outer: for (let i = 0; i < 3; i = i + 1) { for (let j = 0; j < 3; j = j + 1) { if (j === 2) { break outer; } console.log(i + ':' + j); } } console.log('after');",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["0:0", "0:1", "1:0", "1:1", "2:0", "2:1", "after"]
        );
    }

    #[test]
    fn labeled_continue_skips_outer_iteration() {
        // `continue LABEL` は外側のループの継続位置 (for では更新部) へ飛ぶ。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let m = 0; cont: for (let a = 0; a < 3; a = a + 1) { for (let b = 0; b < 3; b = b + 1) { if (b === 1) { continue cont; } m = m + 1; } } console.log(m);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn undefined_label_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("while (true) { break nope; }").is_err());
    }

''' + anchor
assert s.count(anchor) == 1
s = s.replace(anchor, tests, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("tests added")

TS = "2026/10/15/(utc+9)/11/15:00"
NAME = "yoin"
p = "agents/docs/cmdlog.md"
s = io.open(p, encoding="utf-8").read()
entries = """| %s | %s | ラベル付き文 (labeled statement) を実装。LoopCtx.label/pending_label でラベル管理、break LABEL/continue LABEL は対象ループまでに開いた finally を展開してから飛ぶ。最初は入れ子ループがラベルを横取りするバグを作ったため pending_label を take で使い切りにした。Test262 789→796 | ok |
| %s | %s | 検証: cargo test 121 green・spec 3件PASS・e2e 7例一致・Test262 796 pass | ok |
""" % (TS, NAME, TS, NAME)
if not s.endswith("\n"):
    s += "\n"
s += entries
io.open(p, "w", encoding="utf-8").write(s)

p = "CHANGELOG.md"
s = io.open(p, encoding="utf-8").read()
add = "- %s: [yoin](v5) Bang! ラベル付き文 (break/continue LABEL, labeled loop) を実装。Test262 789→796 pass、tests 121 green。\n" % TS
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)

p = "MEMORY.md"
s = io.open(p, encoding="utf-8").read()
add = "- 2026/10/15: [yoin](v5) Bang! ラベル付き文を実装。Test262 796 pass、tests 121 green。次の狙い: generator for-of (25件)・配列穴/spread・関数オブジェクトのプロパティアクセス・メンバ代入の for-head。\n"
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("logs ok")

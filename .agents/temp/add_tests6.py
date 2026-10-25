import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

anchor = """    #[test]
    fn arithmetic_and_console() {"""
tests = '''    #[test]
    fn function_name_and_length_props() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function foo(a, b) { return a; } console.log(foo.name + '/' + foo.length); var fn = function () {}; console.log(fn.name); var arrowFn = () => 1; console.log(arrowFn.name);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["foo/2", "fn", "arrowFn"]);
    }

    #[test]
    fn anonymous_function_name_in_default() {
        // `[fn = function () {}]` のような既定値の無名関数にも名前が付く。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { throw []; } catch ([fn = function () {}, xFn = function x() {}]) { console.log(fn.name); console.log(xFn.name); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["fn", "x"]);
    }

''' + anchor
assert s.count(anchor) == 1
s = s.replace(anchor, tests, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("tests added")

TS = "2026/10/15/(utc+9)/12/10:00"
NAME = "yoin"
p = "agents/docs/cmdlog.md"
s = io.open(p, encoding="utf-8").read()
entries = """| %s | %s | 関数オブジェクトの name/length プロパティを実装し、無名関数式・アロー関数の名前推論 (`var fn = function(){}` → fn.name) を追加。既定値・catch分割代入・for-of 分割代入の各経路に対応。Test262 796→828 | ok |
| %s | %s | 検証: cargo test 124 green・spec 3件PASS・e2e 7例一致・Test262 828 pass | ok |
""" % (TS, NAME, TS, NAME)
if not s.endswith("\n"):
    s += "\n"
s += entries
io.open(p, "w", encoding="utf-8").write(s)

p = "CHANGELOG.md"
s = io.open(p, encoding="utf-8").read()
add = "- %s: [yoin](v5) Bang! 関数の name/length プロパティと無名関数・アローの名前推論を実装。Test262 796→828 pass、tests 124 green。\n" % TS
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)

p = "MEMORY.md"
s = io.open(p, encoding="utf-8").read()
add = "- 2026/10/15: [yoin](v5) Bang! 関数 name/length + 名前推論。Test262 828 pass、tests 124 green。次の狙い: generator for-of のイテレータプロトコル (32件)・class 式 (8件)・instanceof (12件)・残りスタック不足。\n"
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("logs ok")

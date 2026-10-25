import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
old = '"console.log(eval(\'1 + 2\')); console.log(eval(\'true\')); console.log(eval(\'switch (\\"a\\") { default: case \\"a\\": 7; }\'));",'
new = '"console.log(eval(\'1 + 2\')); console.log(eval(\'true\')); console.log(eval(\'[1, 2].join("-")\'));",'
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
old = 'assert_eq!(vm.host.lines, vec!["3", "true", "7"]);'
new = 'assert_eq!(vm.host.lines, vec!["3", "true", "1-2"]);'
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)

# switch 文が判定式を残さないことの回帰テストも追加
anchor = """    #[test]
    fn switch_selects_case() {"""
add = '''    #[test]
    fn switch_as_statement_leaves_nothing_on_stack() {
        // switch は文として使うと判定式を捨てる (残すと呼出元のスタックがずれる)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "switch ('a') { case 'a': console.log('hit'); break; default: console.log('def'); } console.log(eval('switch (\\"a\\") { case \\"a\\": 1; }'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["hit", "undefined"]);
    }

''' + anchor
assert s.count(anchor) == 1
s = s.replace(anchor, add, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("ok")

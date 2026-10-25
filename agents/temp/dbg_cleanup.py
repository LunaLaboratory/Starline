import io

p = 'projects/software/bang-runtime/crates/bang-engine/src/vm.rs'
s = io.open(p, encoding='utf-8').read()

# 1) remove the debug test
old_start = u'    #[test]\n    fn dbg_completion_values() {'
i = s.index(old_start)
j = s.index(u'\n    }\n', i) + len(u'\n    }\n\n')
s = s[:i] + s[j:]

# 2) eval_statements_return_undefined -> completion value semantics
old_t = u'''    #[test]
    fn eval_statements_return_undefined() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(eval('var q = 1; q + 1;')); console.log(eval('var w = 2;'));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["undefined", "undefined"]);
    }'''
new_t = u'''    #[test]
    fn eval_statements_return_completion_value() {
        // JS 仕様: eval は StatementList の完了値 (最後の式文/代入文の値) を返す。
        // 宣言文しか無ければ完了値は空 = undefined。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(eval('var q = 1; q + 1;')); console.log(eval('var w = 2;'));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2", "undefined"]);
    }'''
assert old_t in s
s = s.replace(old_t, new_t, 1)

# 3) switch statement: eval of a switch yields the matched clause value
old_s = u'''    #[test]
    fn switch_as_statement_leaves_nothing_on_stack() {
        // switch は文として使うと判定式を捨てる (残すと呼出元のスタックがずれる)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "switch ('a') { case 'a': console.log('hit'); break; default: console.log('def'); } console.log(eval('switch (\\"a\\") { case \\"a\\": 1; }'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["hit", "undefined"]);
    }'''
new_s = u'''    #[test]
    fn switch_as_statement_leaves_nothing_on_stack() {
        // switch は文として使うと判定式を捨てる (残すと呼出元のスタックがずれる)。
        // eval した switch の値は一致した節の完了値になる。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "switch ('a') { case 'a': console.log('hit'); break; default: console.log('def'); } console.log(eval('switch (\\"a\\") { case \\"a\\": 1; }'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["hit", "1"]);
    }'''
assert old_s in s
s = s.replace(old_s, new_s, 1)

io.open(p, 'w', encoding='utf-8').write(s)
print('done')

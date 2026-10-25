import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

old = '''    #[test]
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
    }'''
new = '''    #[test]
    fn labeled_break_exits_outer_loop() {
        let mut vm = Vm::new(RecordHost::new());
        // j === 2 で outer ごと抜けるので外側は最初の1周で終わる。
        vm.run_source(
            "outer: for (let i = 0; i < 3; i = i + 1) { for (let j = 0; j < 3; j = j + 1) { if (j === 2) { break outer; } console.log(i + ':' + j); } } console.log('after');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0:0", "0:1", "after"]);
    }

    #[test]
    fn nested_labeled_break_from_third_level() {
        // 3 重入れ子の最内から 2 つ外へ抜ける。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "a: for (let i = 0; i < 2; i = i + 1) { b: for (let j = 0; j < 2; j = j + 1) { for (let k = 0; k < 2; k = k + 1) { if (k === 1) { break a; } console.log(i + ',' + j + ',' + k); } } } console.log('end');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0,0,0", "end"]);
        vm.host.lines.clear();
        // 内側の b だけを抜ける場合は a は最後まで回る。
        vm.run_source(
            "a: for (let i = 0; i < 2; i = i + 1) { b: for (let j = 0; j < 3; j = j + 1) { if (j === 1) { break b; } console.log(i + '-' + j); } } console.log('end2');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0-0", "1-0", "end2"]);
    }'''
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("fixed")

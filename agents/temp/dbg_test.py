import io

p = 'projects/software/bang-runtime/crates/bang-engine/src/vm.rs'
s = io.open(p, encoding='utf-8').read()
old_start = u'    #[test]\n    fn dbg_completion_values() {'
i = s.index(old_start)
j = s.index(u'\n    }\n', i) + len(u'\n    }\n\n')
dbg = u'''    #[test]
    fn dbg_completion_values() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "console.log('1:' + eval('1'));",
            "console.log('2:' + eval('1; 2'));",
            "console.log('3:' + eval('switch (1) { case 1: 3; }'));",
            "console.log('3b:' + eval('switch (1) { case 1: 3; break; }'));",
            "console.log('3c:' + eval('{ 3; }'));",
            "console.log('3d:' + eval('switch (1) { case 1: 3; default: 5; }'));",
            "console.log('3e:' + eval('switch (2) { case 1: 3; }'));",
            "console.log('4:' + eval('if (true) { 4; }'));",
            "console.log('5:' + eval('var z = 1; z + 1;'));",
            "console.log('6:' + eval('switch (\\\\'a\\\\') { case \\\\'a\\\\': 1; }'));",
            "console.log('7:' + eval('try { 7; } finally { }'));",
            "console.log('8:' + eval('let i = 0; while (i < 2) { i = i + 1; i; }'));"
        );
        vm.run_source(src).unwrap();
        panic!("LINES={:?}", vm.host.lines);
    }

'''
s = s[:i] + dbg + s[j:]
io.open(p, 'w', encoding='utf-8').write(s)
print('test-patched')

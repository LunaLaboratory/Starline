import io

p = 'projects/software/bang-runtime/crates/bang-engine/src/vm.rs'
s = io.open(p, encoding='utf-8').read()
anchor = u'''        ops.push(Op::PushCompletion);
        if let Some(f) = self.frames.last_mut() {'''
assert anchor in s
ins = u'''        ops.push(Op::PushCompletion);
        {
            let d: Vec<String> = ops
                .iter()
                .enumerate()
                .map(|(i, o)| format!("{i}:{o:?}"))
                .collect();
            eprintln!("EVALOPS code={code:?} {}", d.join(" | "));
        }
        if let Some(f) = self.frames.last_mut() {
            eprintln!("EVAL at={} n={}", f.ip, ops.len());'''
s = s.replace(anchor, ins, 1)
io.open(p, 'w', encoding='utf-8').write(s)
print('instrumented')

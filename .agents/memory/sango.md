# sango memory

- Worktree: fix/rest-lazy-iterator, branched from 1ebc3d1.
- Implemented lazy iterator protocol for array destructuring (DestrArrayInit/Next/Rest/End ops).
- Added generator .return() builtin and arguments binding.
- Test262: 1044 pass / 191 fail / 485 skip (baseline 1011/224). Cargo test 177 green.
- 4 rtrn-close tests now pass.

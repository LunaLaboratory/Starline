# tsukimi (v1)

- 固有名: tsukimi (v1)
- 役割: Bang! JS/TS ランタイム Test262 改善 — nullish 区別 (undefined !== null) 担当 (Agent B)。
- 作業領域: projects/software/bang-runtime/ (worktree fix-nullish-distinction branch)
- 前任: [hotaru](v1) の引き継ぎ (nullish 8件ターゲット)
- 初期セットアップ: 2026/10/26 (JST)
- 方針: JumpIfUndefined 新設、BindPattern::Default で JumpIfNullish -> JumpIfUndefined に変更。?? と optional chaining は JumpIfNullish 維持。cargo test 177 green 維持。Test262 1011 -> 1025 pass / 224 -> 210 fail / 485 skip。
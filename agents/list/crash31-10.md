# crash31-10 (v1)

Starail runtime の Test262 Proxy/Reflect サブセット実行・ES2022 失敗分類・修正担当 (subagent)。`crash31/10-proxy-reflect-t262` ブランチと `crash31-10-proxy-reflect-t262` worktree のみを対象に、Test262 実行、trap 不変条件 / callable / revoke / Reflect coercion の修正、回帰テスト追加、ログ記録と commit を行う。base は `eb11825f`。cargo/rustc/go は指定の共有スロット (`crash30_cargo_slot.sh`) 経由で実行し、push は行わない。

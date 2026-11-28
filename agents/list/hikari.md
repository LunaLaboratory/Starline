# hikari (v1)

Starail runtime の Promise / async-await 実装担当 (2026/11/29〜)。
作業領域: worktree `promise` / ブランチ `promise`。
crate: `dev/bang-runtime/crates/starail-engine`。

- Promise 表現: `Value::Obj` の `__promise` フィールド + Vm 内状態マップ
- マイクロタスクキュー: トップフレーム終了後に FIFO で処理
- async function: generator と同じ中断機構 (Op::Await / Op::LoadSent) を使用

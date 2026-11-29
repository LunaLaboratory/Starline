# suzume memory

- 2026-11-29: atomics-wait ブランチ開始。起点 fix/function-hoisting @ ec51ca4e (SharedArrayBuffer/Atomics 基盤込み)。
- 作業领域: dev/bang-runtime/crates/starail-engine (Rust)。テストは WSL ではなく Windows の cargo で実行可能か要確認 (他エージェントは WSL 利用例あり)。
- 実装方針: シングルスレッド VM なので待機は決定的に「not-equal / timed-out」、notify は常に 0、waitAsync は同期結果オブジェクトのみ。無限 timeout は TypeError。Wake 経路は文書で制約として明記。

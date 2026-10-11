# W2-BENCH PROTOCOL — Lang backend 比較実測 (P1)

Supervisor: [akatsuki](v1) / 目的: catalog §2 の LLVM/Cranelift/clean-room 実装の **実測比較** で採否データを作る。
対象: LunaLabs の独自言語 (Lang) のバックエンド候補。

## ワークロード (全ベンチ同一仕様)

| ID | ワークロード | 仕様 |
|---|---|---|
| W1 | `fib` | 純再帰 fib。**fib(32) を1回** (フィボナチ数 2178309)。メモ化禁止。 |
| W2 | `loop_sum` | 0 から **100,000,000 まで** の単純加算 (i64、条件は `<`)。結果を返す。 |
| W3 | `fib20x100` | fib(20) を **100回** 呼ぶ (JIT/コンパイル固定費の償却測定)。 |

## 比較対象 (3系統)

| 系統 | 実体 | 実行方式 |
|---|---|---|
| A | **Cranelift 本家 JIT** | cranelift-filet/frontend/jit/module 0.136.2 (crates.io)。ワークロードを CLIF に lowering し JIT 実行 |
| B-1 | **cranemin (clean-room AOT)** | `dev/oss2/tasks/L2-04-cranelift/rewrite` の cranemin で .cm を .s にし、WSL の `as`/`ld` で実行 |
| B-2 | **llvmmini (clean-room IR+interpreter)** | `dev/oss2/tasks/L2-02-llvm/rewrite` の llvmmini で .kal を解釈実行 (JIT なし) |

## 測定ルール

1. **環境記録**: CPU モデル、コア数、メモリ、OS、カーネル、rustc/cargo バージョン、日時を `env.json` に保存。
2. **方式**: 各系統・各ワークロードについて **ウォームアップ1回 + 本測定5回**。中央値と全値を JSON に記録 (単位: ミリ秒、小数点以下3桁)。
3. **タイマー**: プログラム内部で計測 (開始/終了を std::time::Instant、またはシェル `date +%s%N`)。外部ツール (hyperfine 等) は使わない (再現性のため)。
4. **公平性**: 同じ機械・同時刻に測定。最適化レベルの違いは記録するが隠さない。コンパイル/JIT 時間は本測定値と**別に**記録 (W3 で固定費を観測)。
5. **失敗の扱い**: 動かない系統は `status: unsupported` + 理由を明記。推測値を書かない。
6. **再現**: 各系统の `run.sh` (測定手順) と生データ (`raw/*.json`) を成果物に含める。

## 成果物 (エージェントごと)

- `dev/oss2/tasks/W2-BENCH/bench-cranelift/` (系統A): Cargo プロジェクト + `run.sh` + `results.json` + `README.md` (使い方・制限)
- `dev/oss2/tasks/W2-BENCH/bench-cleanroom/` (系統B-1/B-2): ハーネス + `results.json` + `run.sh` + `README.md`
- Supervisor が `dev/oss2/tasks/W2-BENCH/COMPARISON.md` に統合表・考察を書く。

## 受け入れ条件

- [ ] 原データ JSON (5回の全値・中央値・env情報) が存在する
- [ ] 再現手順 (run.sh) が README どおり動く
- [ ] 動かなかった系統は理由が明記されている (推測なし)
- [ ] Supervisor が COMPARISON.md で統合し、採否提言を行う

## 禁止事項

- 実機 (RPi) への負荷試験はしない (開発機 WSL のみ)
- /net 外部負荷なし、sudo なし (WSL  apt インストール禁止)
- git 操作禁止 (clone 禁止。cargo の crates.io 取得と as/ld の使用は可)

# projects/software/oss4 — Supervisor [kagerou](v1) の司令塔

ユーザー割当領域。**他 3 体の Supervisor は `projects/software/oss` / `projects/software/oss1`〜`projects/software/oss3` 系を使用。
この配下以外 (特に `agents/oss/` = tsukikage(v1) の領域) には書き込まない。**

親方針: `agents/docs/LunaLabs-Agent-Supervisor-Operations.md` (正本)。
参考: `agents/oss/DISPATCH.md` (tsukikage の派遣規約。趣旨は共通)。

## 1. 領域規約

```
projects/software/oss4/
├── SUPERVISOR.md     # このファイル (規約・台帳)
├── reports/          # サブエージェント成果レポート (1ファイル=1エージェント)
└── <project>/        # 1プロジェクト1ディレクトリ (LunaLabs §6 構成規準)
```

- OSS の clone は `C:\Users\neko-\AppData\Local\Temp\opencode\` 配下のみ。repo 内に置かない
- repo は Obsidian 保管庫 Alice と一体。独立 git repo は作らない (nested は `projects/software/comet/` のみ)
- サブエージェントは git 禁止・sudo 禁止・実機接続禁止・担当ファイル書込のみ
  - コンソール出力は ASCII のみ (cp932 化け防止)
  - 秘密情報 (パスワード・鍵・トークン) は出力・収集しない
  - 絶対上限: 違法侵入・認証突破・個人情報/認証情報収集・マルウェア・脆弱性悪用・過負荷は行わない
- 状態: `BACKLOG → READY → IN_PROGRESS → REVIEW → ACCEPTED` (補助: BLOCKED/REJECTED/ADOPTED/ARCHIVED)
- 依存: `INDEPENDENT` / `CONTRACT_REQUIRED` / `UPSTREAM_REQUIRED` / `REVIEW_ONLY`
- 優先度: P0 (安全・データ損失・ライセンス違反) / P1 (基盤) / P2 (独立ライブラリ・ツール) / P3 (実験) / P4 (着手しない)

## 2. タスク台帳 (TASK-BOARD)

| ID | カテゴリ | タスク | 状態 | 優先度 | 依存 | 備考 |
|---|---|---|---|---|---|---|
| W1-01 | A | Playwright 解析 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/01-playwright-analysis.md (226行・1.64.0/1.65.0-next) |
| W1-02 | A | Vitest 解析 | IN_PROGRESS(batch1) | P2 | INDEPENDENT | reports/02-vitest-analysis.md |
| W1-03 | A | Vite 解析 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/03-vite-analysis.md (384行・vite 8.3.4) |
| W1-04 | A | React 解析 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/04-react-analysis.md (348行・react 19.3.0) |
| W1-05 | A | Next.js 解析 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/05-nextjs-analysis.md (279行・yoinagi v1) |
| W1-06 | A | Tokio 解析 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/06-tokio-analysis.md (910行・1.53.2) |
| W1-07 | A | Criterion.rs 解析 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/07-criterion-analysis.md (457行・r²バグ発見) |
| W1-08 | A | Renovate 解析 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/08-renovate-analysis.md (1008行・AGPL-3.0-only) |
| W1-09 | Sec | Playwright セキュリティ評価 | **ACCEPTED** (検証済) | P1 | INDEPENDENT | reports/09-playwright-security.md (420L・実測あり) |
| W1-10 | Sec | Next.js セキュリティ評価 | **ACCEPTED** (検証済) | P1 | INDEPENDENT | reports/10-nextjs-security.md (244L・24 advisory 該当) |
| W1-11 | Sec | Vite セキュリティ評価 | **ACCEPTED** (検証済) | P1 | INDEPENDENT | reports/11-vite-security.md (164L・46パス実測) |
| W1-12 | Sec | Renovate セキュリティ評価 | **ACCEPTED** (検証済) | P1 | INDEPENDENT | reports/12-renovate-security.md (281L・21 CVE 検証) |
| W1-13 | C | TS テスト基盤比較 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/13-test-runner-compare.md (116L・Vitest推奨) |
| W1-14 | C | Rust bench 比較 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/14-rust-bench-compare.md (198L・criterion-rs 0.8.2 推奨) |
| W1-15 | C | frontend build 比較 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/15-frontend-build-compare.md (210L・Astro=Vite上) |
| W1-16 | C | 依存更新自動化比較 | **ACCEPTED** (検証済) | P2 | INDEPENDENT | reports/16-dependency-update-compare.md (182L・Dependabot推奨) |
| W2-01 | B | Criterion 統計部 (`luna-bench-stats`) | **ACCEPTED** (Supervisor 独立検証済) | P1 | UPSTREAM_REQUIRED (W1-07) | projects/software/oss4/luna-bench-stats/ + reports/17 (cargo test 85/85) |
| W2-02 | B | Tokio ミニ runtime (`luna-rt-mini`) | **ACCEPTED** (Supervisor 独立検証済) | P1 | UPSTREAM_REQUIRED (W1-06) | projects/software/oss4/luna-rt-mini/ + reports/19 (cargo test 59/59) |
| W2-03 | B | Playwright selector エンジン (`luna-selector`) | **ACCEPTED** (Supervisor 独立検証済) | P1 | UPSTREAM_REQUIRED (W1-01) | projects/software/oss4/luna-selector/ + reports/20 (cargo test 53/53) |
| W2-04 | B | Vitest 最小ランナー (`luna-test-mini`) | **ACCEPTED** (Supervisor 独立検証済) | P1 | UPSTREAM_REQUIRED (W1-02) | projects/software/oss4/luna-test-mini/ + reports/18 (44 tests・exit code 検証) |
| W2-05 | B | React mini-hooks (`luna-mini-react`) | **ACCEPTED** (Supervisor 独立検証済) | P2 | UPSTREAM_REQUIRED (W1-04) | projects/software/oss4/luna-mini-react/ + reports/21 (node --test 9/9) |

**運用メモ (2026-10-10 23:28 JST):** 同時16体投入は provider レート制限で全滅。
以後は **1バッチ5体まで** (LunaLabs 既定 同時5〜8 を厳守)。
**運用メモ (2026-10-10 23:34 JST):** repo 全体の working-tree 消失異常を検出。projects/software/oss4 は git restore で復旧済み。

## 3. 履歴

- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor として起動。領域 `projects/software/oss4/` を割当確認。自己紹介・agentslist 登録・専用記憶を作成。対象選定はユーザー確認待ち (待機中)
- 2026/10/10/(utc+9)/06/41/27: ユーザー指示で LunaLabs catalog §4 (開発・テスト基盤 8 OSS) の Wave 1 を投入。解析8体+セキュリティ評価4体を並列派遣 (全権委任)

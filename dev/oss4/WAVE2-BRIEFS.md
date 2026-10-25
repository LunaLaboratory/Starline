# WAVE2-BRIEFS — クリーンルームリライト投入前ドラフト

**Wave 1 レポート到着後に採否を確定してから投入する。** ここではブリーフの骨格を事前起草し、
目標モジュール・受け入れ条件・スコープを固定して投入時の判断を速くする。

全ブリーフ共通 (DISPATCH.md §3/§4):
- 出力先は `projects/software/oss4/<project>/` 配下。report は `projects/software/oss4/reports/<連番>-<slug>.md`
- サブエージェントは git/sudo/実機禁止・clone は Temp 配下・コンソール ASCII のみ
- **クリーンルーム**: 対象コードは読んでよいがコピーしない。仕様・数式・観測仕様からの独立実装
- 1プロジェクト1ディレクトリ。README/LICENSE(NOTICE相当の来歴記載)/CHANGELOG を必ず置く
- 受け入れ: 新規環境でビルド・テストが通る・既知ベクトルで数値一致・正常系/異常系/境界のテスト
- 再現手順・コミット SHA は Supervisor (私) が記録する (サブは git 禁止のため)

---

## B-01 Criterion.rs 統計計算のクリーンルーム再実装 (最有力)

- ねらい: ベンチマーク統計 (平均/中央値/MAD/標準偏差/異常値検出/ブートストラップ信頼区間) を独立実装
- 参照: reports/07-criterion-analysis.md の数式解明結果
- 受け入れ条件案:
  - [ ] 既知ベクトル (criterion 単体テストや手計算値) との一致 (許容誤差を明記)
  - [ ] 乱数 seed 固定でブートストラップが再現可能
  - [ ] 正常系/異常系 (空サンプル・単一値・極端な外れ値) のテスト
  - [ ] 依存は標準ライブラリのみ (乱数は自前 or 最小実装)
- 言語: Rust (LunaLabs 技術スタック準拠)
- 想定工数: 2〜4日

## B-02 Tokio ミニシングルスレッド runtime のクリーンルーム再実装

- ねらい: Waker/Future 実行ループ + task spawn + mpsc + timer の最小構成 (async 教育・StellaShip/Bang 連携の足がかり)
- 参照: reports/06-tokio-analysis.md
- 受け入れ条件案:
  - [ ] `no_std` 非依存・std のみ。手書き Future の実行・wake 伝播・channel 送受信・timer 発火
  - [ ] join/cancel の意味論テスト
  - [ ] work-steeping は非目標 (single-thread のみ)
- 言語: Rust

## B-03 Playwright selector エンジンのクリーンルーム再実装

- ねらい: CSS/text/role selector の解析と DOM マッチ (E2E 試験道具の内製・軽量化)
- 参照: reports/01-playwright-analysis.md
- 受け入れ条件案:
  - [ ] テスト DOM (html5ever 等パーサ or 自前最小 DOM) に対するマッチ結果
  - [ ] 正常系/異常系 (不正 selector・深い階層) のテスト
- 言語: Rust
- 非目標: ブラウザ自動操作部分

## B-04 Vitest 最小テストランナーのクリーンルーム再実装

- ねらい: expect/assert 相当 + ファイル収集 + 実行 + レポート の最小ランナー (LunaLabs ツール群の自己完結)
- 参照: reports/02-vitest-analysis.md
- 受け入れ条件案:
  - [ ] describe/test/hook 相当・非同期テスト・expect 主要マッチャー
  - [ ] 失敗時の診断出力・終了コード規約
- 言語: TypeScript (Node)

## B-05 React hooks/reconciler サブセットのクリーンルーム再実装 (低優先)

- ねらい: useState/useEffect + 最小差分レンダリング (StellaShip 内部 UI との統合実験)
- 参照: reports/04-react-analysis.md
- 受け入れ条件案:
  - [ ] counter/todo 相当が再レンダリングで正しく振る舞う
  - [ ] effect cleanup の順序テスト
- 言語: TypeScript
- 非目標: 完全な React 互換

---

## B-xx セキュリティ試験 (ユーザー指示: セキュリティテスト)

- Vite dev server のパス検証試験 (localhost のみ・過負荷なし): reports/11 の計画に基づく自動試験群
- Playwright trace ファイルのパーサ頑健性 (不正 trace でクラッシュしないか)
- どちらも「攻撃」ではなく自分の環境での入力検証試験として実施

※ 投入順: B-01 → B-02/B-04 → B-03 → B-05 (独立性と検証のしやすさ順)

# 09-security-test (W-SEC)

- カテゴリ: セキュリティテスト (静的解析)
- 対象: catalog §1 の 6 件
- 確認日: 2026/10/11
- 実行者: tsukikage
- 方法: 各 repo の shallow clone に対し、依存構造・秘密情報検出の有無・
  リスクコードパターンの出現数・CI のセキュリティ検査を静的解析した。
  **外部サービスへの負荷・侵害の試行は行っていない** (DISPATCH §6.3 の絶対上限)

## 要約 (3行以内)

セキュリティ体制は **Codex CLI と Goose が最高** (cargo-deny/cargo-audit を CI に持つ)、
**OpenCode と Cline が中** (gitleaks・SECURITY.md あり)、
**OpenHands と Aider が最低** (SECURITY.md なし・secret scanning 設定を検出できず)。
リスクコードは**テスト内の fixture が多く、prod 経路かどうかの切り分けが今後の課題**。
重大な既知脆弱性の有無は**未確認** (脆弱性 DB への照会は未実施)。

## 1. 検査結果

| OSS | 依存概数 | secret scanning | SECURITY.md | 顕著なパターン |
|---|---|---|---|---|
| OpenCode | 18 (package.json 直接) | **gitleaks** | あり | exec 5・eval 2・sk- 系 4 (すべて test fixture) |
| OpenHands | 100 | **検出できず** | **なし** | exec 26・`dangerouslySetInnerHTML` 3・sk- 系 1・credential 系 65 (大半 test) |
| Cline | 8 (+ workspace) | **gitleaks** | あり | exec 55・`dangerouslySetInnerHTML` 22・**`--no-sandbox` 3**・secret 系 206 (大半 test) |
| Codex CLI | 1 (workspace) | **cargo-deny/audit を CI** | あり | `Command::new` 786・`unsafe` 1447・`--no-sandbox` 11 (test) |
| Goose | **1319** (Cargo.lock package 数) | **cargo-deny + audit** | あり | `unsafe` 78・`Command::new` 61・secret 系 13 |
| Aider | 130 | pre-commit (秘密検査とは別用途) | **なし** | `shell=True` 4・`subprocess` 30・secret 系 1 |

注: 「secret 系」は `(secret|token|password)[:=]"..."` の正規表現ヒットで、
多くはテストフィクスチャ。`sk-` も同様。**prod 経路の既定値ではない可能性が高い**。
`unsafe` は Rust のサンドボックス実装 (syscall) では当然出現する。
`Command::new` は Rust でコマンドを組む通常の API。

## 2. 所見 (リスク順)

### high: OpenHands — セキュリティ体制の欠如

- SECURITY.md が無く、secret scanning の設定も検出できなかった
- `dangerouslySetInnerHTML` (XSS 面) が `src/root.tsx` に存在
- Electron アプリと同じ repo であり、`window-url-policy.mjs` は持つが
  全体像の把握には `src/` の精読が必要
- **LunaLabs が統制センターとして使う場合、ここが最大の弱点になる**

### medium: Cline — webview の XSS 面

- `dangerouslySetInnerHTML` が 22 箇所 (webview の chart コンポーネント等)。
  VS Code webview は XHR/CSP があるが、LLM 出力を流し込む経路は要注意
- `--no-sandbox` は Playwright スクリプト内 (テスト用) と推定されるが、
  配布物に混ざらないかは要確認
- `apps/cli/src/e2e.test.ts` 等に exec が多いのはテスト

### medium: Goose — 依存面の大きさ

- `Cargo.lock` の package 数が 1319 と最大。攻撃面は拡大する
- ただし **cargo-deny + cargo-audit を CI に持ち、`cargo-machete` で未使用依存も落とす**ため
  管理体制は最も厚い。低リスクと判断
- `providers/private_file.rs` に unsafe 17 は資格情報ファイルの保護実装と推定

### medium: Aider — 隔離も権限も無い + 体制も薄い

- W1 の所見 (権限層 0 件) と一致。`shell=True` 4・`subprocess` 30
- SECURITY.md なし。保守も停滞 (2026-05-22)
- → **LunaLabs で実行させる前提で使うべきではない** (W1 の不採用判断を再確認)

### low: OpenCode

- 直接依存が 18 と少なく、exec も 5。gitleaks と SECURITY.md がある
- ただし workspace 内の間接依存の全体像は未確認

### low: Codex CLI

- `unsafe` / `Command::new` の絶対数は最大だが、**サンドボックス実装そのもの**なので当然
- cargo-deny を CI に持ち、NOTICE で帰属も管理している
- `--no-sandbox` はテストfixture

## 3. 未確認 (次の W-SEC で潰す)

1. **既知 CVE/advisory の照合** — 今回は脆弱性 DB への問い合わせをしていない。
   次ターンで OSV.dev / GitHub Advisory の公開データを参照して各 repo の依存を照合する
   (取得は HTTP GET のみ。負荷をかけない)
2. テスト fixture と prod コードの切り分け (上記のヒットの所在パスで可能)
3. Cline の `--no-sandbox` が配布物に含まれないか
4. OpenHands の `src/` 全体の精読 (秘密情報の取り扱い・MCP 資格情報の redaction)
5. 各 repo の LICENSE・NOTICE 義務の充足確認 (配布する場合)

## 4. LunaLabs への反映 (セキュリティ要件)

1. 全 `dev/oss/` プロジェクトに **SECURITY.md と gitleaks (または cargo-deny) を必須**にする
2. 依存は**ロックファイルを commit し、CI で audit/deny を回す**
3. WebView/HTML を触るプロジェクトは CSP と `dangerouslySetInnerHTML` 禁止を既定とする
4. 作業エージェントの実行基盤には W-RE (report 08) の隔離仕様を適用する

## 出典

- clone: `C:\Users\neko-\AppData\Local\Temp\opencode\{opencode,openhands,cline,codex,goose,aider}`
- 検査スクリプト: `agents/temp/tsukikage-sectest.py` (再現可能)
- 対象ファイル例: `apps/cli/src/cli.interactive.e2e.test.ts`,
  `codex-rs/linux-sandbox/src/linux_run_main.rs`,
  `crates/goose/src/providers/private_file.rs`,
  `src/root.tsx` (openhands), `aider/commands.py`

## 確信度

- high: 依存概数・tooling の有無・パターンの出現数 (機械的に計測)
- medium: ヒットがテストか prod かの切り分け (パス名からの推定)
- low: 実効リスク (未精読のファイルが多い)

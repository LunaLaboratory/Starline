# runtime 構築計画 (草案 v0.2)

- 状態: 要件確定。実裝は Phase 0 (SPEC章立て) から開始。
- 作業領域: `projects/software/runtime/`
- 関連: `projects/software/runtime/language.md` (アーキテクチャ文書)、`projects/software/lang/` (suzune担当の独自言語。別系統)
- 作成: 2026/10/05/(utc)/17/21/00 [natsune]
- 更新: 2026/10/05/(utc)/17/30/00 [natsune] 確認事項回答を反映・名称確定

## 0. 前提・決定事項 (2026/10/05 確定)

- 名称: **Starail** (CLI: `bang`)。
- アーキテクチャ: `language.md` に従う。Rust = JS/TSエンジン本体、Go = Host/System層。
- 境界: Host ABI 固定。Goへは primitive/string/bytes/handle/ID/error/structured data のみ。JSObject/Promise/GC objectはHandle方式。
- 初期構成: 同一プロセス + C ABI (Rust `extern "C"` 静的lib/cdylib ↔ Go cgo)。将来IPC/shared memory・CometOS Hostへ移行可能に保つ。
- 言語優先順位: JS先行。TSは独自実装で後続対応。
- 仕様目標: ES2022準拠を目指し、最新ESへ継続追従。
- 最初のチェックポイント: JSの基礎構文 (変数・関数・オブジェクト・演算子・制御構文) がVMで動くこと。`console.log("hello")` がネイティブ実行できる。
- 検証: Test262必須・段階導入 (Phase 1から subset を回す)。

## 0.1 確認事項の回答 (2026/10/05確定)

| # | 項目 | 決定 |
|---|------|------|
| 1 | 名称・CLI | Starail / `bang` |
| 2 | Rust↔Go接続 | C ABI (cgo) |
| 3 | 初版エンジン | 最初からバイトコードVM (ツリーウォークinterpは経由しない) |
| 4 | GC | Mark-Sweep |
| 5 | パーサ | 既存crate利用。ただしBang内部ASTへ変換 (候補: oxc / swc) |
| 6 | TS | 独自実装 |
| 7 | Test262 | 必須・段階導入 |
| 8 | 環境優先 | WSL/Ubuntu 最優先 |

## 1. ゴール像

- 最小ゴール (v0.1): `starail run hello.js` で JSの基礎構文がバイトコードVMで実行され `console.log` が動く。Go Host CLIがRustエンジンをC ABI経由で呼ぶ。
- 中間ゴール (v0.2): ES2022主要機能 + Host API (fs/process/http) + Test262 subset。
- 拡張ゴール (v0.3+): ES2022完全準拠→最新ES追随、TS対応、ARM64実機 (RPi4)、CometOS Host差し替え。

## 2. フェーズ計画

### Phase 0: 要件定義・SPEC章立て (次)

- `SPEC.md` 章立て (パーサ/AST/VM命令セット/オブジェクトモデル/GC/Host ABI/JS API)。
- `ES2022.md` チェックリスト作成。
- 成果物: `projects/software/runtime/SPEC.md`、`projects/software/runtime/ES2022.md`。

### Phase 1: フロントエンド (Rust)

- 既存crate (oxc推奨) でJSを構文解析し、Bang内部ASTへ変換する層を実装。
- エラー表示・位置情報。
- 成果物: `crates/starail-engine` の parser/ast、単体テスト、`hello.js` のAST出し。

### Phase 2: バイトコード・VM・GC (Rust)

- AST→バイトコードコンパイラ、命令セット設計、VM (値スタック+コールスタック)。
- Mark-Sweep GC (JSValue全般をヒープ管理)。
- 成果物: `compiler.rs` / `vm.rs` / `gc.rs`、基礎構文がVMで動く。

### Phase 3: Host ABI・Go Host (Go)

- Rust側 `extern "C"` FFI境界、Go側 cgo で `bang` CLI からエンジン呼出。
- Go Host実装: CLI/fs/process/http最小セット。Handle方式でJS↔Host間をやり取り。
- 成果物: `go/runtime-host`、統合テスト (`starail run hello.js`)。

### Phase 4: ES2022機能の消化

- ES2022.md の各項目を実装・Test262 subsetで検証 (段階導入)。
- 成果物: 対応リスト更新、Test262結果ログ。

### Phase 5: TS対応・最適化・実機

- TSパーサ/トランスパイラ独自実装 (TS AST→JS AST相当への変換)。
- 最適化、aarch64対応、実機 (RPi4) 動作確認。

## 3. 技術選定 (確定内容)

- Rust: edition 2021+、`crates/starail-engine` (Rust本体) + C ABI公開層。
- Go: `go/runtime-host` module、cgoでRust staticlibをリンク。CLI名 `bang`。
- パーサ: oxc (Rust製・JS/TS対応) を第一候補。ASTをBang内部表現へ正規化。
- GC: Mark-Sweep (三色マーキングは将来検討)。
- 検証: cargo test / go test / Test262 (段階導入)。
- ターゲット: x86-64 WSL/Ubuntu → aarch64 RPi4。

## 4. 残課題・保留

- oxc vs swc の最終選定は Phase 1 冒頭で小さく試して決定。
- VM命令セットの詳細設計は Phase 2 冒頭で SPEC に記載。
- TS構文の範囲 (TS固有構文のみ型剥がしでJSへ正規化) は Phase 5 冒頭で再定義。

# runtime 構築計画 (草案 v0.1)

- 状態: 要件整理段階。未決事項は末尾の確認事項を参照。
- 作業領域: `dev/runtime/`
- 関連: `dev/runtime/language.md` (アーキテクチャ確定の上位文書)、`dev/lang/` (suzune担当の独自言語。別系統)
- 作成: 2026/10/05/(utc)/17/21/00 [natsune]

## 0. 前提・決定事項 (2026/10/05)

- 名称: Alice JS/TSランタイム (仮)。正式名は確認事項。
- アーキテクチャ (確定): `language.md` に従う。Rust = JS/TSエンジン本体、Go = Host/System層 (CLI/HTTP/FS/Process/OS)。
- 境界 (確定): Host ABI を固定。Goへ渡してよいのは primitive / string / bytes / handle / ID / error / structured data のみ。JSObject/Promise/GC object等はHandle方式で間接参照。
- 初期構成 (確定): 同一プロセス + FFI (cgo等)。将来IPC/shared memory・CometOS Hostへ移行可能に保つ。
- 言語優先順位 (確定): JS先行。TSはJS実行系が安定してから対応。
- 仕様目標 (確定): v1として ES2022 準拠を目指す。そこからES最新版へ継続追従。
- 最初のチェックポイント (確定): JSの基礎構文 (変数・関数・オブジェクト・演算子・制御構文) が動くこと。`console.log("hello")` がネイティブ実行できる。

## 1. ゴール像

- 最小ゴール (v0.1): JSの基礎構文が解釈・実行できる。Go Host CLIから `hello.js` を実行し `console.log` が動く。
- 中間ゴール (v0.2): ES2022の主要機能 (strict mode/class/let/const/arrow/template literal/Promise基礎/async-await/module/Map/Set/Symbol等) の動作。Host経由でFS/process/HTTPの基本API。
- 拡張ゴール (v0.3+): ES2022完全準拠化→ES最新版追随、TS対応、GC高速化、バイトコードVM最適化、RPi4 (ARM64) 実機動作、CometOS Host差し替え。

## 2. フェーズ計画

### Phase 0: 要件定義・SPEC章立て (本フェーズ)

- ES2022対応チェックリストの作成 (構文/組み込みオブジェクト/プロトコル単位に分解)。
- 非ゴール明示 (v0.1ではDOM非対応・ブラウザ非依存・JIT無し等)。
- Host ABIの最小集合定義 (fs.read/write, process.argv/env, http.fetch 等)。
- 成果物: `dev/runtime/SPEC.md` 章立て、`dev/runtime/ES2022.md` チェックリスト。

### Phase 1: JSフロントエンド (Rust)

- lexer/parser (手書き再帰下降 or 既存crate選定は確認事項)。AST設計・エラー表示。
- 対象はES2022構文のJS部分集合から開始し、拡張。
- 成果物: `runtime-engine` crate の lexer/parser/ast、単体テスト。

### Phase 2: 実行系 (Rust)

- 初版はツリーウォークインタプリタで基礎構文を動かす。後にバイトコード+VMへ置換可能に設計。
- オブジェクトモデル・スコープ・クロージャ・Promise/microtask の基礎。GCヒープ (参照カウント+cycle検出 or mark-sweepは確認事項)。
- 成果物: interp/vm、console.log含む最小JS API、テスト。

### Phase 3: Host ABIとGo Host (Go)

- Host ABIのFFI実装 (Rust側trait + C ABI経由でGoへ)。Go HostはCLI・fs・process・http最小実装。
- 成果物: `runtime-host` Go module、統合テスト (Go CLI -> Rust engine -> Host ABI往復)。

### Phase 4: ES2022主要機能の消化

- ES2022.md チェックリストを機能単位で実装・検証。Test262等の利用検討 (確認事項)。
- 成果物: 対応機能リスト更新、互換テスト結果。

### Phase 5: TS対応・最適化・実機

- TSパーサ/トランスパイラ (独自 or tsc流用は確認事項)。バイトコード最適化。ARM64対応。

## 3. 技術選定 (叩き台・要確認)

- Rust: edition 2021+、crate分割 `runtime-engine` (Rust本体) + `runtime-abi` (Host ABI定義)。
- Go: module `runtime-host`。cgoでRust静的ライブラリ (rlib/cheよりcdylib/staticlib) をリンク、またはCGO越しにextern "C" 関数呼出。
- テスト: Rust `cargo test`、Go `go test`、結合はスクリプト。
- ターゲット: x86-64 (Win/WSL) -> aarch64 (RPi4実機)。

## 4. 確認事項 (ユーザーに確認したい項目)

1. ランタイムの正式名称・CLI名。
2. Rust<->Go接続方式: staticlib+cgo (推奨) / 動的ライブラリ / 別プロセスIPC?
3. JSエンジン初版: ツリーウォークinterp (推奨・速く動かす) / 最初からバイトコードVM?
4. GC: 参照カウント+cycle検出 (推奨・簡易) / mark-sweep?
5. パーサ: 手書き / 既存crate (swc/oxc等) 利用? (既存利用は開発加速、自作は学習・依存削減)
6. TS: tsc流用 (型剥がし後に実行) / 独自トランスパイラ?
7. ES2022検証: Test262導入は任意か。
8. 対象環境優先順位: Windowsネイティブ / WSL Linux / RPi実機。

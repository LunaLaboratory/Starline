# Bang! SPEC (草案 v0.1)

- 状態: 章立てのみ。Phase 1以降で各章を実裝準拠に埋める。
- 作成: 2026/10/05/(utc)/17/30/00 [natsune]

## 1. 概要・実行モデル

- Bang! = JS/TSランタイム。Rustエンジン + Go Host。C ABIで同一プロセス接続。
- パイプライン: JS/TSソース → 既存crateによるparse → Bang内部AST → バイトコード → VM実行 → 組み込みJS API → (必要に応じHost ABI経由でGo Host)。

## 2. 字句・構文 (lexer/parser)

- 既存crate (oxc優先) で構文解析。Bang内部ASTへ変換する変換層を定義。
- エラーは位置情報つきで報告。

## 3. AST (Bang内部表現)

- ノード設計方針: oxc/swc ASTから構文情報を抽出し、VMが扱いやすい形に正規化 (位置情報・スコープ情報付与)。
- 方言差分 (JSX等) は対象外とする。

## 4. バイトコード・命令セット

- 形式: 関数ごとに命令列 + 定数プール + ローカル数。
- 命令群 (叩き台): ロード/ストア (ローカル/グローバル/プロパティ)、算術/比較/論理、分岐/ループ、呼出/戻り、オブジェクト/配列生成、例外、async/await、モジュール。
- 値表現: タグ付きJSValue (undefined/null/boolean/number/bigint/string/symbol/object)。

## 5. VM

- 値スタック + コールフレーム。関数呼出/クロージャ/this/apply/arguments の規則を定める。
- Promise/microtaskはVMのジョブキューで駆動。

## 6. オブジェクトモデル

- プロトタイプチェーン、プロパティ記述子、Map/Set等を含む内部表現。

## 7. GC

- Mark-Sweep。JSValue全てをヒープ管理し、ルート (VMスタック/フレーム/グローバル/Handleテーブル) から到達性で回収。

## 8. Host ABI

- Rust→Host要求: `host.call(module, op, args)`。GoがOS機能へ変換。
- 渡却許可: primitive/string/bytes/handle/ID/error/structured data。JSオブジェクトはHandle。
- 初期ABI最小セット: fs.readFile/writeFile、process.argv/env、process.exit、http.fetch (後続)、console.log。

## 9. 組み込みJS API (Rust側実装)

- console・JSON・基本的Object/Array/String/Number等。Host呼出が必要なものはHost ABIへ。

## 10. モジュール・TS対応

- モジュール: CommonJS/ESMの方針を Phase 4で確定。
- TS: 独自実装。型剥がし+TS固有構文の正規化をBang内部AST相当へ。Phase 5。

## 11. エラー・例外

- 構文エラー/実行時エラー/Hostエラーの分類。JS例外への変換規則。

## 12. Test262

- 段階導入。Phase 1から構文系 subset、Phase 2で言語機能、Phase 4でES2022全体。
- 結果は agents/temp ではなく `dev/runtime/test262-log.md` に記録。

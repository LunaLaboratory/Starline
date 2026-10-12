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

- 形式: 関数ごとに命令列 (`Rc<Vec<Op>>`)。定数プール・ローカル数配列は未導入 (値をスタックに積む方式)。
- 実装済み命令 (2026/10/06, `src/vm.rs` の `Op`):
  - 値 push: `ConstNumber` / `ConstString` / `ConstBool` / `ConstNull` / `ConstUndefined`
  - 変数: `LoadVar` / `StoreVar` (探索順 = フレーム env → レキシカル親スコープ → グローバル)
  - 算術・比較: `Add` / `Sub` / `Mul` / `Div` / `Rem` / `Eq` / `Ne` / `Lt` / `Gt` / `Le` / `Ge` / `StrictEq` / `StrictNe`
  - 複合代入: `Bin(op)` (文字列連結対応の `+` 等) / `Compound(op)` (obj と key を読んで書く・添字の二重評価を避ける)
  - 制御: `Jump` / `JumpIfFalse` / `JumpIfTrue` / `JumpIfFalseKeep` / `JumpIfTrueKeep` / `Return` / `Pop` / `Halt`
  - 例外: `PushHandler(ip)` / `PopHandler` / `Throw` (フレームごとにハンドラ列を持ち、例外時はスタック位置を巻き戻してcatch本文へ)
  - for-in: `ForInInit` / `ForInNext` / `ForInEnd` (反復子はVM側のスタックで保持)
  - オブジェクト・配列: `Peek` / `PushKey` / `SetProp` / `SetIndex` / `GetIndex` / `NewArray` / `NewObject` / `Concat`
  - 分割代入: `DupIfUndefined` / `GetIndexDirect` / `ToStringTop`
  - 単項・比較: `Not` / `Neg` / `Typeof` / `Le` / `Ge` / `StrictEq` / `StrictNe`
  - 呼出: `GetProp` / `Call` / `MakeFunction` (組み込みメソッドは `Value::Method` でレシーバ保持)
  - コンストラクタ: `New(nargs)` / `LoadThis` (`this` は env 束縛、無ければ globalThis)
- 未実装命令 (将来): ローカル直接アクセス、定数プール、switch/ジャンプ表、try/catch、async/await、モジュール解決、for 系。
- 値表現: `Value` = Undefined/Null/Bool/Number/Str(ヒープidx)/Obj(ヒープidx)/Arr(ヒープidx)/Func(ヒープidx)/Builtin/Method/StrHost。`StrHost` は Host ABI 境界とリテラルキー生成専用 (GC管理外)。

## 5. VM

- 値スタック + フレームスタック。フレームは 命令列・IP・ローカル環境・レキシカル親スコープ連鎖 を持つ。
- クロージャは生成時点のスコープ連鎖 (innermost → globals) を `Rc<RefCell<HashMap>>` で捕捉する。
- 関数呼出は引数数を検証し不一致はエラー。`return` はスタック値を呼出元へ返す。
- 未実装: this/apply/arguments、Promise/microtask ジョブキュー。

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
- TS (実装済): `parser::parse_ts` が TS構文を解析し、型を自前で消去してBang内部ASTへ変換する。
  - 消去対象: 型注釈 (変数/引数/戻り値)、`interface`、`type` alias、`as`、`satisfies`、非NULL `!`、`<T>expr` 型アサーション、`f<T>()` の型引数。
  - `enum`: 数値 member は自動採番 + 逆引き (value → name) を生成する。文字列 member は順引きのみ。
  - 未対応 (明示エラー): `namespace`/`module` 宣言、private フィールド、satisfies 以外の型演算。
  - 入口: C ABI `bang_run_ts` / Go CLI は拡張子 `.ts/.mts/.cts` で振り分け。

## 11. エラー・例外

- 構文エラー/実行時エラー/Hostエラーの分類。JS例外への変換規則。
- 実装済: `throw` と `try/catch` (catch パラメータ任意、finally は未実装 → パース時エラー)。捕捉されない例外は `Err` として返す。
- 未実装: Error オブジェクト階層 (Error/TypeError 等)、プロパティ `message`。

## 12. Test262

- 段階導入。Phase 1から構文系 subset、Phase 2で言語機能、Phase 4でES2022全体。
- 結果は `.agents/temp` ではなく `dev/bang-runtime/test262-log.md` に記録。
- harness 方針: assert.js / sta.js のみ対応。harness ソースは前置せず、
  Rust側の組込み (`assert` オブジェクト + `Test262Error` 関数) で代替する
  (`Vm::install_test262`、`run_file --test262`)。
  - `assert(x)` / `sameValue` (SameValue: NaN同値・+0/-0区別) / `strictEqual` /
    `notSameValue` / `compareArray` を実装。
  - `new Test262Error(msg)` は呼出に desugar する (一般の `new` は未実装)。
  - `assert.throws` は関数実行が必要なため skip (将来対応)。
  - それ以外の harness / module・async フラグのテストは skip。
- frontmatter (/*--- ... ---*/) は正規に解析する。negative は phase にかかわらず
  エラー期待 (近似)。各テストは `timeout 10` で打切る。

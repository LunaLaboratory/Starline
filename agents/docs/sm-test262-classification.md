# Test262 Strict Mode 分類レポート (Agent C)

作成日: 2026/11/02  
対象ランタイム: `dev/bang-runtime` (Bang!)  
参照: `agents/docs/strict-sloppy-audit.md`, `agents/docs/sm3-early-errors.md`

## 1. 目的

`"use strict"` ディレクティブを含む Test262 テストケースを棚卸しし、
Bang! エンジンの現状 (SM-1/SM-2 で検出・伝播のみ実装済み、意味論未実装) における
失敗を以下の 3 類型に分類する。

1. parse-time early errors (構文解析段階で検出すべきもの)
2. runtime strict semantics (実行時に strict でだけ発生する意味論)
3. sloppy-only behavior (sloppy でのみ有効な挙動を strict で期待するもの)

## 2. 調査方法

- Test262 チェックアウト: `~/test262` (WSL)
- `"use strict"` を含むテストファイル: **786 件**
- harness (`assert.js`/`sta.js` 以外)・`assert.throws`・`module`/`async` フラグを
  除外した実行可能サブセット: **510 件**
- 実行: `run_file --test262` (timeout 10s)
- 結果: pass **103**, fail **407**

注: 786 件中 276 件は harness/throws/flags により skip された。
fail 407 件のうち多数は strict とは無関係な一般未実装
(`$DONOTEVALUATE`, `$262`, `Proxy`, `Map`, RegExp リテラル等) によるものであり、
strict 分類の対象外とした。

## 3. 分類結果 (strict 関連)

### 3.1 Parse-time early errors (未実装)

strict モードでソース解析段階に `SyntaxError` を投げるべき構文。
Bang! では parser が受理してしまう (または未対応文として実行時エラー)。

| 構文 | 失敗例 (Test262) | 現状 |
|------|-------------------|------|
| `with` 文 | `test/staging/sm/global/eval-in-strict-eval-in-normal-function.js`, `test/staging/sm/Function/10.2.1.1.6.js`, `test/staging/sm/lexical-environment/implicit-this-in-with.js` | `未対応の文: WithStatement` (実行時エラー) |
| オクタルリテラル / オクタルエスケープ | (サンプルでは未検出、sm3 リスト参照) | lexer が strict フラグ未参照 |
| `delete` 識別子 | (sm3 リスト) | parser 未検出 |
| 文位置の関数宣言 (Annex B) | (sm3 リスト) | Annex B ホイスティングが strict でも適用 |
| strict 予約語を識別子に使用 | (sm3 リスト) | parser 未検出 |

件数: WithStatement 関連 **6 件** (実行可能サブセット内)。

### 3.2 Runtime strict semantics (未実装)

実行時に strict でのみ発生する意味論。sloppy では黙って成功/グローバル生成等。

| 意味論 | 失敗例 | 現状 |
|--------|--------|------|
| 非メソッド呼び出しでの `this` が `undefined` (strict) vs グローバル (sloppy) | `test/language/function-code/10.4.3-1-*gs.js` (29 件: `'this' had incorrect value!`) | `this` が常にグローバル相当で渡される |
| `arguments`/`caller` アクセス制限 (strict 関数で TypeError) | `test/built-ins/ThrowTypeError/forbidden-arguments.js`, `forbidden-caller.js` (2 件) | プロパティアクセスが成功してしまう |
| strict 関数の `caller`/`arguments` 制限 | `test/staging/sm/Function/function-caller-restrictions.js`, `censor-strict-caller.js` | TypeError 未発生 |
| 未宣言代入で ReferenceError | `test/staging/sm/...` (一部 `$DONOTEVALUATE` 経由) | グローバル生成のまま |
| 読取専用/非拡張/非書き込み可能プロパティへの代入で TypeError | (一般プロパティ経路) | sloppy の silent no-op のまま |
| 非設定可能プロパティの `delete` で TypeError | (一般プロパティ経路) | sloppy の `false` 返却のまま |

件数: `'this' had incorrect value!` **29 件**、ThrowTypeError **2 件**、
caller/arguments 制限 **複数**。

### 3.3 Sloppy-only behavior (strict では無効)

sloppy モードでのみ有効な挙動を、strict コードで期待/禁止するケース。
Annex B ホイスティングや `with`/オクタル等が sloppy 限定であるため、
strict テストでは「エラーになるべき/別挙動になるべき」が期待される。

| 挙動 | 関連テスト | 分類 |
|------|-----------|------|
| Annex B 関数宣言の文位置ホイスティング | `test/annexB/...` 系 (strict ディレクティブ付きの一部) | strict では SyntaxError / ブロックスコープ |
| `with` によるスコープ拡張 | `test/staging/sm/lexical-environment/implicit-this-in-with.js` | strict では SyntaxError |
| `arguments` のパラメータエイリアシング | `test/staging/sm/Function/arguments-property-attributes.js` 等 | strict では非エイリアス |

## 4. strict と無関係な失敗 (参考)

fail 407 件の大部分は以下の一般未実装に起因し、strict 分類の対象外。

- `$DONOTEVALUATE` 未定義: 154 件 (Test262 harness 由来)
- `undefined is not a function` (組込み未実装): 53 件
- `Function is not defined`: 29 件
- `Proxy` / `Map` 等の組込み未実装: 複数
- RegExp リテラル未対応: 1 件 (サンプル)
- `WithStatement` 未対応: 6 件 (上記 3.1 に含む)

## 5. 実装優先度 (提案)

1. **parse-time early errors** (SM-3): `with`, オクタル, `delete` 識別子,
   Annex B 文位置関数宣言, strict 予約語。parser で `is_strict` を参照して拒否。
2. **runtime strict semantics**: `this` バインディング (非メソッド呼び出しで undefined)、
   未宣言代入 ReferenceError、readonly/non-configurable の TypeError。
3. **caller/arguments 制限**: ThrowTypeError の配線。
4. sloppy-only の Annex B ホイスティング抑止。

## 6. 参考ファイル

- `agents/docs/strict-sloppy-audit.md`
- `agents/docs/sm3-early-errors.md`
- `dev/bang-runtime/crates/bang-engine/src/{parser,compiler,vm,ast,gc}.rs` (変更禁止: 本タスクでは未変更)
- 実行結果: `agents/temp/strict_all_results.txt` (510 件, pass 103 / fail 407)

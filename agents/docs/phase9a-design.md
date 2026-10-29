# Phase 9A Design: Lexical Environment / Block Scope / TDZ

## 現状 (2026/10/29)

- 変数は flat な StoreVar / LoadVar で管理。ブロックスコープなし。
- `let` / `const` / `class` は `var` と同様に関数スコープ (実質 hoisting) で扱われる。
- TDZ 未実装: 未初期化束縛へのアクセスは undefined を返す (JS では ReferenceError)。
- `typeof` 未宣言識別子 → ReferenceError (JS では "undefined")。未実装。
- ClassDeclaration のブロックスコープ漏出あり (agents-log 既知制約)。
- 既存 pass: Test262 1118 / 117 / 485, cargo 276, clippy 14.

## 目標 (9A 範囲)

1. Block Scope: `{ let x; }` の外から x を参照すると ReferenceError。
2. TDZ: `let x; x` before initialization → ReferenceError。`Uninitialized` と `Undefined` を区別。
3. typeof 例外: 未宣言 → "undefined"; TDZ 中 → ReferenceError。
4. ClassDeclaration のブロックスコープ (既知制約の解消)。

## 設計方針

現行の VM は frame ごとに flat な変数ストア (BTreeMap<String, Value>) を持つ。
完全な Declarative Environment Record を導入すると影響範囲が大きすぎるため、
9A では「ブロック境界での save/restore + TDZ フラグ」の最小実装を採用する:

- 各 Frame に `scopes: Vec<Scope>` を追加。Scope = { bindings: BTreeMap<String, BindingState> }。
- BindingState = Uninitialized | Initialized(Value)。
- ブロック開始時: 新 Scope を push。`let`/`const`/`class` 宣言はコンパイラが EnterBlock で宣言名を登録 (Uninitialized)。
- 宣言評価時: StoreVar → binding を Initialized に。
- LoadVar: スコープチェーンを内側から探索。Uninitialized なら ReferenceError。未発見なら ReferenceError (or global)。
- ブロック脱出 (break/continue/return/throw/normal): ExitBlock で scope を pop。env 復元。
- Generator suspend/resume: scopes を frame に保存 (既存 frame 保存機構を利用)。

## 実装ステップ (複数セッション)

1. VM: Frame に scopes 追加、BindingState enum、EnterBlock/ExitBlock/DeclareVar ops。
2. Compiler: Stmt::Block を EnterBlock/ExitBlock で囲む。let/const/class 宣言を DeclareVar に。
3. LoadVar/StoreVar をスコープ対応に。
4. typeof の専用経路 (LoadVar typeof フラグ or 別 op).
5. ClassDeclaration ブロックスコープ。
6. テスト: 9A 必須意味論テスト + Test262 回帰。

## リスク

- 影響範囲が VM 全体 (frame, closure, generator, try/finally)。既存 pass の回帰リスク大。
- 9B (closure capture) で environment lifetime を扱う必要あり。9A では closure は既存 flat env を維持 (互換)。
- 9C (var hoisting, loop scope) でさらに拡張。

## 判断

9A の完全実装は 1 セッションでは完了困難。まず TDZ + typeof の最小実装 (flat env に Uninitialized フラグ追加) から着手し、
ブロックスコープは 9A 後半で対応する方針を推奨する。
ユーザ確認を得てから段階実装を開始する。

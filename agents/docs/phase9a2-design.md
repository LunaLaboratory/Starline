# Phase 9A-2 Design: Block Scope / Environment Chain

## 現状 (9A-1 完了後)

- Binding State 導入済み (lexical_uninitialized / lexical_const on Frame)。
- DeclareLexical / TypeofVar ops 実装済み。
- Test262: 1117 pass / 118 fail / 485 skip (9A-1 から -1)。
- 回帰候補: shadowing-loop-variable-in-same-scope-as-continue.js。

## 9A-2 目標

Environment を flat HashSet から階層的な Environment Chain へ移行し、Block Scope / Shadowing / Per-block TDZ を実装する。

## 設計

### Environment 構造

```
type EnvRef = Rc<RefCell<Environment>>;

struct Environment {
    parent: Option<EnvRef>,
    bindings: HashMap<String, Binding>,
}

struct Binding {
    kind: BindingKind,
    state: BindingState,
    mutable: bool,
}
```

### Frame の変更

- `env: Env` → `env: EnvRef` (既存を維持しつつ Binding を格納)。
- `parents: Vec<Env>` → `EnvRef` chain で代替 (parent フィールド)。

### 新 ops

- `EnterBlock` — 新しい Environment を生成し、現在の env を parent に設定。
- `ExitBlock` — 親 Environment に復元。
- `ResolveBinding(name)` — Environment chain を内側から探索し、Binding を返す (未発見 → ReferenceError)。
- `CreateBinding(name, kind, mutable)` — 現在の Environment に Binding を作成 (Uninitialized)。
- `InitializeBinding(name, value)` — Binding を Initialized に。
- `GetBindingValue(name)` — Binding の値を取得 (Uninitialized → ReferenceError)。
- `SetMutableBinding(name, value)` — Binding の値を設定 (const → TypeError, uninitialized → ReferenceError)。

### コンパイラ変更

- `Stmt::Block` → EnterBlock + (decls → CreateBinding) + body + ExitBlock。
- VarDecl Let/Const → CreateBinding (Uninitialized) at block entry + InitializeBinding at declaration.
- Typeof → GetBindingValue + typeof, with undeclared → "undefined" (dedicated path).

### 制御フロー / 環境復元

- break/continue/return/throw: ExitBlock を経由 (compiler が finally と同様に EnterBlock/ExitBlock を inline)。
- Generator yield: Environment を保持 (既存 frame 保存機構)。
- Closure capture: Environment を Rc で共有 (9B で GC 対応)。

### 実装ステップ (複数セッション)

1. 9A-2.1: Environment 構造導入、Frame env を EnvRef に変更。既存 LoadVar/StoreVar は互換維持。
2. 9A-2.2: Binding Resolution 統一 (ResolveBinding 等の ops 追加、lookup/store_var を移行)。
3. 9A-2.3: EnterBlock/ExitBlock、Stmt::Block 対応。
4. 9A-2.4: TDZ/Shadowing/Per-block TDZ。
5. 9A-2.5: Generator/Closure/GC 回帰検証。

### リスク

- Frame/Env の型変更が VM 全体に波及 (lookup, store_var, EnterThisEnv, generator resume, try/finally)。
- 既存 pass 1117 件の回帰リスク。
- GC が Environment 内の Value を追跡する必要 (9B)。

### 9A-1 回帰調査結果

候補: shadowing-loop-variable-in-same-scope-as-continue.js。
9A-2 で Environment Chain を導入する際に、この回帰を解消する設計を採用する。

# Bang! 実装 引継ぎ資料 (handoff-yoin-2026-10-16)

この資料は **yoin セッション (2026/10/16) 終了時点** の Bang! JS/TS ランタイム実装を、
別セッション / 別エージェントへ引き継ぐための作業メモ。手数は全て `git log` と
 agents/docs/agents-log.md / CHANGELOG.md から復元可能。**再開時は必ずここから始める。**

---

## 1. 現在位置

- ブランチ: `runtime` (worktree `Alice-worktrees/runtime`、WSL では `/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime`)
- 目下最新 commit: **`fba194e`** "Bang!: completion value + switch fallthrough + comparison/store-var semantics (Test262 900->997 pass, tests 180 green)"
- Test262: **997 pass / 238 fail / 485 skip** (skip は harness/flag による仕様的除外)
- `cargo test`: **180 green** (lib 145 / capi 3 / fib 1 / parse 18 / ts 10)
- `scripts/spec.sh`: 3 件 PASS, `scripts/e2e.sh`: OK (両経路一致)
- aarch64 cross-check: `scripts/arm64-check.sh` (PR #1 not yet)

## 2. 概要

Bang! は **JS/TS ランタイム**: Rust = parser/AST/compiler/bytecode VM/GC、Go = CLI/fs/network/process。
CLI 名は `bang`。Phase 3 の Phase 引数 (argv/env) 設計は **ユーザー保留**。Test262 は段階導入で、
現在は `test/language/statements/*` + `expressions/assignment` を対象。
log ファイル: `projects/software/bang-runtime/test262-log.md` (commit 前は git 保存)。

## 3. 環境 & 起動

```bash
cd /mnt/c/.../Alice-worktrees/runtime
source ~/.cargo/env
# Rust
cd projects/software/bang-runtime/crates/bang-engine && cargo test          # 全テスト
# Test262
cd /mnt/c/.../Alice-worktrees/runtime && TEST262_DIR=~/test262 bash projects/software/bang-runtime/scripts/test262.sh
# 個別の Test262 ファイル (読み取り専用)
bash agents/temp/one.sh test/language/statements/try/S12.14_A12_T1.js
# encode check
py -3 agents/temp/enc_check.py
```

WSL 注意: `head` は PATH に無い。日本語は mojibake、PowerShell は head 不在。
WSL `/tmp` は永続化しない、python は `py -3` が本命。

## 4. 主要ファイル

| ファイル | 役割 |
|---|---|
| `crates/bang-engine/src/ast.rs` | Bang 内部 AST (oxc から変換) |
| `crates/bang-engine/src/parser.rs` | oxc → Bang AST + TS 消去 |
| `crates/bang-engine/src/compiler.rs` | bytecode compiler (198+ lines 完了値スコーピング) |
| `crates/bang-engine/src/vm.rs` (~3000 LOC) | bytecode VM (`run_source`, `eval`, Host trait) |
| `crates/bang-engine/src/gc.rs` | Mark-Sweep GC + `Builtin` 列挙 |
| `files ... SPEC.md / ES2022.md` | 設計仕様 / 機能チェック |
| `test262-log.md` (tracked, generated) | 失敗ログの source-of-truth |
| `test262-log.md.buckets.txt` (UNTRACKED generated) | バケット |

GC root: `stack` / `frames` / `globals` / generator (`frame.env`/`parents`/`stack_seg`/`args`/`sent`) / `fn_protos` / `builtin_protos` / `completion_stack`.

## 5. 直近（本セッション）でやったこと

commit `fba194e` までの内容:
1. **文の完了値 (completion value)**: `Vm.completion` + `completion_stack`。`Op::SetCompletion/ClearCompletion/RequireCompletion/SaveCompletion/RestoreCompletion/ PushCompletion`。`if`/`switch`/`while`/`do-while`/`for`/`for-in`/`for-of`/`try` に入口 Clear / 出口 Require。 finally は値を Save/Restore で破棄。finally 内 break/continue は空値。
2. **配列パターンの反復可能値対応**: `Op::Materialize` (Peek+Materialize、末尾 Pop で代入式の値を保つ)。空 `[ ]` は Materialize を呼ばない (反復しない)。
3. **switch fallthrough**: discriminant は一致時に Pop; 到達はソース順。`continue` inside switch を外側ループへ委譲 (以前は無限ループ)。
4. **Op::StoreVar の outer-scope バグ修正**: `store_var` が最も内側から束縛を探し見つかった env を更新。**大規模な dstr/for-of/try 失敗を解消**。
5. **Array range out-of-bounds assignment** — undefined で埋めて伸長。
6. **ArrayCtor / ObjectCtor** (new Array / new Object / Array(...) / Object(...))、
   Error 呼び出し形 (Result を discard していたバグ修正)、Error.prototype.toString (needs_receiver dispatch)、Array.prototype.concat (1 レベル平坦化)、join の null/undefined → empty、値無し関数の undefined 返却 (末尾 ConstUndefined + Return)。
7. **Comparison semantics**: 文字列は Str/StrHost 差を吸収して内容比較。`==`/`!=` は null/undefined 規則 + 数値化 + object identity。`<`/etc は両方文字列 ⇒ 辞書順、その他数値化 (以前は非数値でエラー)。

## 6. 既知の制限 / 注意

- `new Number(x)`/`new String(x)`/`new Boolean(x)` は**ラッパーオブジェクトではなく primitive を返す** (近似。`2 === new Number(2)` が真になる)。S12.11_A1_T2 がこれで fail。
- `Symbol.iterator` 一般 iterator protocol は未実装 (for-of は Array/String/Obj/Generator に対応)。
- getter/setter descriptors 未実装 (27 件 bucket)。
- generator.prototype.throw/return, Symbol 一般、Map/Set, arguments (6 件 bucket), WithStatement (5), ClassExpression (8)。
- Proxy/Reflect、async/module は skip。
- `agents/docs/agents-log.md:1371` は pre-existing U+FFFD (`akatsuki` 時代のログ)、append-only 扱いなので touch しない (enc_check だけ BAD を返す)。
- Phase 3 (argv/env) 設計は**ユーザー保留**で deferred — 合流しない。
- エージェント名競合 (natsune v4) は未解決 (保留)。

## 7. 次回再開 手順

```bash
# 1. 状態復元
cd /mnt/.../Alice-worktrees/runtime
git log --oneline -5
git status --short
# 2. 無音なら次に進む
# 3. テスト green であることを再確認
wsl -e bash "/mnt/.../agents/temp/run.sh" test
# 4. Test262 latest
TEST262_DIR=~/test262 bash projects/software/bang-runtime/scripts/test262.sh
```

## 8. 優先する次のターゲット (Test262 bucket, 238 fail)

After regeneration of 246 → 238:
```
   52  N !== N ()
   21  getter/setter は未対応
   11  TestNError: unreachable following yield
   10  rest の対象は配列が必要 (iterable rest)
    8  inside !== outside ()
    8  ClassExpression(...)
    8  undefined !== null ()
```

推奨着手順:
1. 読 investigative sampling の `rest の対象は配列が必要` 10 件 (rest pattern RHS が非配列 → materialize しないパス or slices で arr_set に restricted)。
2. `undefined !== null` 8 件 (デフォルト値 / nullish の取り扱い)。
3. `undefined !== N ()` 8 件 (generator エラーパス)。
4. getter/setter 27 件 (storage + accessor descriptor + synchronous call helper) — 既に 7 件残。
5. ClassExpression 8 件 (oxc→Bang で class が未対応)。
6. arguments 6 (Ark) — Function に args 配列を bind。

`Symbol.iterator` / iterator protocol が本命（配列・独自 iterable・generator の段階的 next）。これは multi-session feature。

## 9. ファイル変更の虎の巻 ( commit fba194e までの主 changed files)

- `vm.rs` (+ ~487) : ErrorToString, store_var, comparisons (loose_eq/relop), Materialize, alloc_arr, str_content, join null handling, array push grows
- `compiler.rs` (+~198) : completions scoping, Materialize in compile_destructure & binding-pattern, empty pattern skip, compile_finally_body helper, switch emit restructure
- `gc.rs`: ArrayCtor/ObjectCtor/ErrorToString, Expr::ErrorToString name, needs_receiver helper
- `tests/parse.rs`: minor (previous)
- `SPEC.md`, `ES2022.md`: above semantics
- `agents/memory/yoin.md`, `CHANGELOG.md`, `MEMORY.md`, `agents/docs/agents-log.md`, `cmdlog.md`, `test262-log.md`

## 10. 報告ログ convention

- commit per turn (`1ターン1commit以上`)、commit 後 CHANGELOG.md に追記。
- 不可逆変更禁止、cmdlog.md に command 単位で時刻 (UTC+9) を記録。
- セッション終了時は agents-log.md に追記し再開可能にする。

## 11. Agent ID / registry

- この worktree は `yoin` (v5) が登録済 (natsune v4 → yoin v5 の遷移)。`agents/list/yoin.md` + `.agents/memory/yoin.md` は所有者専用（ユーザー含む他人は読まない建前）。
- 新セッションは `agentslist.md` を確認し **未使用の固有名を自分で割り当てる** (重複禁止)。重複 `natsune` 問題は未解決の保留。

---

### 参考: 最後の measured 数値 (2026/10/16 ~00:30)

- Test262: **997 pass / 238 fail / 485 skip**
- 次セッションではこの baseline を超えることを目標とする。
- tests: **180 green** (lib 145 / capi 3 / fib 1 / parse 18 / ts 10)。

以上を引き継ぐ。<|end|><|start|>tool_use_begin <|constrain|>xml<|message|><rfl:parameter name="path">
C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice-worktrees\runtime\agents\docs\handoff-yoin-2026-10-16.md
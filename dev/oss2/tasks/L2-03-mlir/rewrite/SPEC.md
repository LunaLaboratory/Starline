# mlirmini SPEC

mlirmini のテキスト形式・IR 意味論・検証規則・rewrite driver の仕様。
実装は MLIR の**公開コンセプト**に倣うが、上流コードとは無関係な独自実装である
(DESIGN-NOTES.md 参照)。行番号付きの規約で記述する。

## 1. IR モデル

```
Ir
  ops:      Vec<Operation>      // Arena (idx = OpId, 不変)
  blocks:   Vec<Block>          // Arena (idx = BlockId)
  regions:  Vec<Region>         // Arena (idx = RegionId)
  values:   Vec<ValueInfo>      // Arena (idx = ValueId)
  root:     OpId                // 必ず builtin.module

Operation { name: String, operands: Vec<Value>, results: Vec<Value>,
            attributes: Vec<(String, Attribute)>, regions: Vec<RegionId>,
            line: Option<u32> }
Block     { args: Vec<Value>, ops: Vec<OpId> }          // args が先、ops が後
Region    { kind: Graph | SsaCfg, blocks: Vec<BlockId> }
Value     { id: ValueId, ty: Type }                     // Copy でない軽量ハンドル
ValueInfo { ty: Type, def: OpResult(OpId, u32) | BlockArg(BlockId, u32) }
```

- **Arena + 安定 id**: 削除は所有ブロックからの除去のみ (tombstone)。id は不変。
- **Region kind**:
  - `Graph` — terminator 不要、ブロックはちょうど 1 つ (module 相当)。
  - `SsaCfg` — 全ブロックの最終 op が terminator (toycalc.func の body)。
- **値の採番**: テスト・round-trip 安定性のため、printer は pre-order walk で
  「region 内を先に採番し、op 自身の results はその後」に番号を振る
  (generic op `%2 = "x"() ({ %1 = "y"() ... }) : () -> i64` の形)。
  parser は text の encounter 順に id を採番するため一致する。

## 2. テキスト形式

### 2.1 module

```
module := "builtin" "." "module" "{" op* "}"
```

行コメント `// ...`・ブロックコメント `/* ... */` を許容。改行は有意でなく
op は文法で区切られる。

### 2.2 op (2 形式)

```
op := results? name (( "(" operands ")" )? attrdict? regionlist? ftype?)?   // generic
op := results? name <dialect-specific tail>                                  // custom
results := value-ref ("," value-ref)* "="
name := dotted-ident | quoted-string        // quoted => 常に generic 形式
operands := value-ref ("," value-ref)*
ftype := ":" "(" type,* ")" "->" (type | "(" type,* ")" | "()")
```

- 未登録 dialect の op は **quoted** 形でのみ受理。printer も quoted で出力。
- attribute dict と region list は `{` で曖昧になるため、region list は
  常に `({ ... }, { ... })` 表記。`{}` は空 dict として解釈。
- custom 形式 (toycalc):

| op | 入力文法 | 出力 |
|----|---------|------|
| `toycalc.const` | `N : type` | `%r = toycalc.const 42 : i64` |
| `toycalc.add` | `%a, %b : i64` | `%r = toycalc.add %0, %1 : i64` |
| `toycalc.mul` | `%a, %b : i64` | `%r = toycalc.mul %0, %1 : i64` |
| `toycalc.cmp` | `pred, %a, %b : i64 -> i1` | `%r = toycalc.cmp slt, %0, %1 : i64 -> i1` |
| `toycalc.return` | `%v? : type?` | `toycalc.return %0 : i64` |
| `toycalc.func` | `@name(%a: t, ...) -> t { body }` | `toycalc.func @f(%0: i64) -> i64 { ... }` |

- 述語: `eq ne slt sle sgt sge`。
- signature args (`%arg0: i64`) の登場順に block-arg の value id を採番。
- func の attrs: `sym_name` (Str), `function_type` (Type 属性)。
  値の型は signature と block args で二重に持つため不整合は verifier が検出。

### 2.3 型・属性

```
type := i1|i8|i16|i32|i64|index|f32|f64|none | "(" type,* ")" "->" (type|"(" type,* ")"|"()")
attr := int | float | string | ident-unit | "[" attr,* "]" | "{" dict "}" | type
dict := (ident ("=" attr)?) ("," ...)*
```

display: Float は小数点を保持 (`1.0`)。Str は `\"` `\\` 等を escape。
Dict は name 辞書順 (決定性のため)。

## 3. 検証規則 (verifier)

全パスを巡回し、違反ごとに `error: line L: [op]: message` を返す (空なら valid)。

1. **root**: `builtin.module` で region をちょうど 1 つ。
2. **region 構造**: Graph は 1 ブロック。SsaCfg は全ブロックが terminator で終端
   (未知 dialect の op は寛容に skip)。空ブロックはエラー。
3. **深さ上限**: region 深さ > `MAX_REGION_DEPTH` (64, root が深さ 1) でエラー。
   **再に入る前に打ち切る**ため、スタック使用は 64 フレーム程度で頭打ち。
4. **op 意味論** (dialect `verify_op`):
   - `const`: operand 0・region 0・value 属性は数値・result 型は整数型
   - `add`/`mul`: operand 2・result 1・全て i64・region 0
   - `cmp`: operand 2 (i64)・result i1・predicate 属性が既知集合
   - `return`: result 0・operand 0-1 個 (型は func signature 側で検証)
   - `func`: 1 region・SsaCfg・1 ブロック・block args の数と型が signature と一致・
     最終 op が return・return operand 数と型が signature outputs と一致
5. **SSA 可視性 (lexical dominance)**: operand は (a) 直前までに定義された op 結果、
   (b) 囲んでいるブロックの args、のいずれかが可視。op 自身の region 内では
   その op の結果は不可視 (定義前)。
6. **isolated-from-above** (`toycalc.func`): region は**外側の値を捕捉できない**。
   可視集合は新規 (空 + block args)。

## 4. rewrite driver

```
driver.run(ir):
  patterns を benefit 降順に stable sort
  loop (iterations < max_iterations):
    applied = false
    for op in ops_in_preorder():          # snapshot
      if op が tombstone: skip
      for pat in patterns:                # benefit 降順
        if pat.apply(ir, op) == Applied: applied = true; break
    if !applied: converged = true; break
  cleanup_dead_ops(ir)
```

- `PatternResult`: `NoMatch` / `Applied` / `MatchFailure` (前条件不成立で他の pattern を試す)
- `RewriteReport`: iterations, rewrites_applied, dead_ops_removed, converged
- 既定 max_iterations = 100 (`with_max_iterations(n)` で変更可)
- **既定 toycalc パターン**:
  - `toycalc.fold-add/mul/cmp` (benefit 10): 両 operands が定数なら即値に畳込
    (add/mul は wrapping、cmp は述語評価)
  - `toycalc.mul-zero` (6): `x * 0 -> 0` (ゼロ定数自身に置換)
  - `toycalc.add-zero` (5): `x + 0 / 0 + x -> x`
  - `toycalc.mul-one` (5): `x * 1 / 1 * x -> x`
- **dead cleanup**: `const/add/mul/cmp` の pure op で result 全未使用なら除去 (fixpoint)
- テスト用 pattern (`NoOpPattern`, `AddZeroKeepLeft/Right`) は benefit 順・反復上限の
  検証用に公开

## 5. CLI

| コマンド | 動作 | exit |
|---------|------|------|
| `mlirmini demo` | 組み込み IR で print/verify/rewrite | 0 |
| `mlirmini verify f.mlir` | parse + verify、`OK` または errors | 0/1 |
| `mlirmini print f.mlir` | parse + verify + round-trip print | 0/1/2 |
| `mlirmini rewrite f.mlir` | rewrite 後に print、report は stderr | 0/1/2 |

出力は ASCII のみ。exit 2 は usage / IO エラー。

## 6. 既知の非対応・偏离

- generic op の空 region (`{}`) は dict と解釈される (曖昧性回避の設計)
- `Type` に dict/shape/memref/dialect 定義型はなし (enum + function 型のみ)
- `Float` 属性の round-trip は `{:.1}`/`{}` の表示規則に依存
- verifier の dominance は字面的。真の CFG dominance 解析は未実装
- rewrite の legality は pure-op whitelist のみ (MLIR の trait/legality の単純化)

## 7. 安全上限 (Security bounds)

| 対象 | 上限 | 適用箇所 |
|------|------|---------|
| region 入れ子 | 64 (root=1) | parser (`parse_region`/func body)・verifier・SPEC 明記 |
| attribute 入れ子 | 64 | parser (`parse_attr` depth) |

- 上限超過時は**深い再帰に入る前にエラー**を返す (スタック枯渇ゼロ)
- Arena 構造のため深い IR でも再帰的 `Drop` は起こらない
- tests/deep_nest.rs に API 生成 5000 段・parse 64 段・attribute 200 段の検証あり

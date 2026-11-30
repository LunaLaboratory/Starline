# Object literal の既定 prototype / null-prototype 境界

- 担当: [crash30-12](../../../../agents/list/crash30-12.md) (v1)
- worktree / branch: `E:/starail/worktrees/crash30-12-object-prototype-fallback` /
  `crash30/12-object-prototype-fallback` (base `f986fe23`)
- ビルド: cargo flock slot (`crash30_cargo_slot.sh`) 経由、
  target `/mnt/e/starail-target-crash30-12-object-prototype-fallback`、`cargo -j 1`。

## 問題

`Vm::get_member_recv` の `Value::Obj` 分岐は `declared_proto()` (per-instance 表 + legacy
`__proto__` フィールド) のみを辿っていた。オブジェクトリテラルは `__proto__` を明示保持しない
ため、`declared_proto()` が None になり Object.prototype のメソッドへ到達できなかった。

- `({}).hasOwnProperty` / `({}).toString` → undefined
- `'toString' in {}` → false

一方 `raw_proto()` は未設定時に Object.prototype を返しており、`getPrototypeOf` と member
lookup で不一致があった。さらに `Value::Builtin` / `Value::Method` は call/apply/bind/name/
length しか提供せず、Object.prototype 由来の継承メンバへ到達できず、`Value::Method` に
対するプロパティアクセスは Err になっていた。

## 修正

1. `Vm::effective_proto()` を追加。
   - `declared_proto()` が Some (明示設定) ならそれを返す。**明示された Null は None に変換し、
     Object.prototype へフォールバックしない** (これが null-prototype 境界)。
   - 未設定の場合のみ `builtin_protos["Object"]` を返す。
   - Object.prototype 自身は同一性ガードで None ([[Prototype]] = null、無限再帰を防止)。
2. `raw_proto()` / `get_member_recv` の Obj 分岐 (2箇所) / `has_property()` の Obj 分岐を
   `effective_proto()` に統一。`Object.create(null)` と `setPrototypeOf(o, null)` は
   instance_protos に Null を保持するため、継承は発生しない。
3. `Vm::builtin_function_member()` を追加し、`Value::Builtin` と `Value::Method` の
   プロパティアクセスを統一。
   - call / apply / bind は Function.prototype 由来として提供 (従来どおり)。
   - name / length / constructor も従来どおり。
   - その他の名前は Object.prototype へ委譲 (toString / hasOwnProperty / valueOf 等)。
   - `has_property()` も Builtin / Method を Object.prototype へ委譲し、整合させる。

## 境界・未対応

- `Function.prototype` という実体オブジェクト自体は未実装 (タスク 11 / function-prototype の
  担当)。組み込み関数値から到達する Object.prototype メンバと call/apply/bind は本修正で提供。
- `m.call(thisArg, ...)` を `Value::Method` (receiver 束縛済み) に対して呼ぶ場合、これは
  既存の `Value::Method` 呼出規約に従い束縛済み receiver が優先される (明示 this は上書き
  されない)。組み込み関数値そのもの (`Value::Builtin`) の `.call` は従来どおり this を
  上書きできる。
- `__proto__` アクセッサ自体の有無 (`'__proto__' in {}`) は本修正の対象外。

## テスト

`crates/starail-engine/tests/object_prototype_fallback.rs` (9 focused tests):
- object literal: 継承メンバ到達 / getPrototypeOf との一致 / Object.prototype 追加プロパティの反映
- null 境界: Object.create(null) / setPrototypeOf(null) / プロパティ付き create(null)
- 組み込み関数値: Function.prototype 由来 member / Object.prototype 到達 / Method 値の到達

検証: `cargo test -j 1 --test object_prototype_fallback` = 9 passed / 0 failed
(共有 cargo slot 経由、CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-12-object-prototype-fallback)。
デバッグ: 初回は新規テストの `run()` 末尾で `lines.borrow()` の一時参照が生き残り E0597 となったため、
既存テストと同じ `let out = ...; out` の形に修正して解消。新方法のコンパイルエラーはなし。

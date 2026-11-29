# ES2022 class private elements (class-private-elements)

起点: `integration-round2` @ `a3720572`。作業領域: worktree `E:/starail/worktrees/class-private-elements`。

## 既存の実装 (起点から)

- `Value::PrivateName(u32)` と class 評価ごとの一意 id (`Op::PrivateNameNew`)。
- parser: PrivateIdentifier を field / method / accessor / `obj.#x` / `#x in obj` へ変換。
- compiler: class body ごとの private name scope (`%pnN$#x`)、instance/static の namespace、
  重複・accessor 混在の前方エラー、`delete obj.#x` と宣言外参照の拒否。
- VM: `RegisterPrivateField/Method/Accessor` と static 版、`PrivateGet/PrivateSet/PrivateIn`、
  brand 不一致・accessor 片側欠落・非 object receiver の TypeError。
- 継承: base constructor の `super()` で base の private element を instance に登録、
  derived の private field は `SuperCallEnd` で初期化。static private は継承しない。

## 本次の修正

1. **instance field の初期化順序** (`vm.rs`)
   以前は public field を全て評価してから private field を評価していたため、
   `class C { #v = 7; f = this.#v; }` は `#v` がまだ brand を持たず TypeError だった。
   `InstanceFieldInit::{Public, Private}` を導入し、ctor ごとに宣言順の単一リスト
   `func_instance_fields` へ格納して順に評価する。private method/accessor の brand は
   従来どおり field 初期化より先に登録する (initializer から `this.#m()` を呼べるため)。
   GC root / stale idx  cleanup も新しい列に合わせて更新。

2. **入れ子 class の private name 変数** (`compiler.rs`)
   strict なメソッドや static block 内の `class B { #x = 2; }` は、
   private name 保持変数 `%pnN$#x` を `DeclareVar` せず `StoreVar` していたため
   `ReferenceError: '%pnN$#x' is not defined` になっていた。class 評価時に `DeclareVar`
   を発行し、トップレベルと同じく代入可能にした。

## テスト

`tests/class_private_elements.rs` (20 tests):
- instance private field の個別性・リフレクション非可視・宣言順初期化・複合代入
- private method / accessor (get+set, 片側のみの TypeError)・super を含む home object
- brand 検査 (`#x in obj`、非 object は TypeError)・method/accessor の brand
- static private field/method/accessor・static field initializer・static 非継承・alias 経由
- 継承 (base brand の引き継ぎ、同名 private の別 identity、super 後の初期化)
- 入れ子 class の独立 scope・computed string key との非衝突
- 前方エラー (重複 5 形態 / delete / 宣言外 / `#constructor` / `[#x]`)

## 検証と残件

- 低メモリ設定: `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`,
  `cargo -j 1`, `CARGO_TARGET_DIR=E:/starail/worktrees/class-private-elements/target-cpe`。
- `cargo test -j 1 --test class_private_elements` -> 20/20 green。
- full `cargo test -j 1 --no-fail-fast` の失敗 (date 8 / gc_stress 1 / object_reflect 1 /
  test262_harness 2 / typedarray 1) は起点 a3720572 でも同一で、本次の回帰ではない。
- 残件 (本次スコープ外):
  - field initializer 内で投げられた例外が catch 側で Error オブジェクトではなく instance になる
    (private に限らない一般問題。`sync_call_value` が ctor frame を積む前に unwind する)。
  - `['a'] in obj` のような配列リテラルを左辺にした `in` は `プロパティキーが不正: Arr` になる。
  - `strict-eval-with` は本次では未変更。

## crash30-07 追加検証 (現在の strict / generator コード上)

起点 f986fe23 へ `class-private-elements` (e993ff0c) を 3-way merge し、以下の焦点 tests を
`tests/class_private_elements.rs` へ追加した (すべて green):

- `field_init_order_inside_generator_function`: generator 本体で `#v = 7; f = this.#v;` の宣言順初期化。
- `nested_class_private_scope_inside_generator_method`: generator メソッド内の入れ子 class private scope。
- `nested_class_private_scope_inside_static_block`: strict static block 内の入れ子 class private scope。
- `nested_class_private_scope_inside_strict_function`: `'use strict'` 関数内の入れ子 class private scope。
- `derived_field_init_order_after_super_inside_generator`: generator 内 derived class の super 後初期化。

`cargo test -j 1 --test class_private_elements` -> 25 passed / 0 failed (既存 20 + 追加 5)。

# ES2022 Array 残余適合 (array-conformance-remaining / kozue v1)

branch `array-conformance-remaining`、起点 `integration-round2` @ `a3720572`。
worktree: `E:/starail/worktrees/array-conformance-remaining`。
Iterator helpers は他ブランチ所有のため未変更。

## 実装したもの

- `Array.from(items, mapfn?, thisArg?)`: `@@iterator` があれば iterator protocol、
  なければ array-like を ToLength して走査。`mapfn` は `thisArg` 付きで呼ぶ。
  配列の穴は array-like では `undefined` として `mapfn` へ渡す (仕様どおり)。
- `Array.fromAsync(items, mapfn?, thisArg?)`: Promise を返す。`@@asyncIterator` → `@@iterator`
  → array-like の順に解決。`next()` と `mapfn` の返した Promise を内部ステートマシン
  (`ArrayFromAsyncStep` / `ArrayFromAsyncReject`) で逐次待ち合わせる。
- species: `array_species_create` が真正な `Symbol.species` (id 9) を先に読み、
  旧ハーネスが使う文字列表現へフォールバック。結果へは CreateDataProperty 相当で書き込む。
- 汎用 length 強制: `array_length` (ToLength) と `array_index_has/get/set/delete` を追加し、
  `Array.prototype.*.call(arrayLike, ...)` が map/filter/forEach/find/reduce/slice/
  fill/copyWithin/reverse/sort/splice/at で動く。
- 穴と反復中の変更: コールバック系は各ステップで HasProperty/Get をやり直すため、
  反復中の要素変更が次のステップへ反映される (length は仕様どおり開始時に固定)。
  Array iterator は生成時に length をキャプチャし、穴は `undefined` を返す。
- sort: 安定 (`sort_by`)、比較子は ToNumber、穴/undefined は末尾、
  例外時は書き戻さない (元配列を保全)。
- copyWithin/fill/reverse: 負添字・穴の移動・プロトタイプの setter を考慮。

## 正確な限界 (未対応 / 簡略化)

1. 関数の `@@species`: このエンジンは関数オブジェクトの Symbol プロパティを保持できないため、
   `Sub[Symbol.species] = Sub` は効かない。旧表現 `Sub['Symbol(Symbol.species)']` を使う。
   (既存ハーネスと同じ制約。engine 側の Func symbol fields 拡張が必要)
2. 非同期反復子: async generator 自体の `@@asyncIterator` / `@@iterator` が露出しないため、
   `Array.fromAsync` には `Symbol.asyncIterator` を明示したプレーンオブジェクトを使う。
   Promise の settle を待つ Reaction 連鎖は動作する。
3. Rust から呼び出した JS コールバックが投げた例外を JS 側 `try/catch` へ戻す経路は
   エンジン既存の制約で、比較子が throw したケースは回帰テストから除外した
   (書き戻し抑制そのものは実装側で保証)。
4. `Array.from` の `this` コンストラクタは参照できない (静的 builtin が receiver を持たないため
   常にグローバル `Array` を使用)。

## 検証

- `cargo test --test array_conformance` 9/9 pass (既存回帰なし)
- `cargo test --test array_conformance_remaining` 8/8 pass (新規)
- 全 suite: 変更前と同じ 5 -target (date / gc-stress / object-reflect / test262-harness /
  typedarray-conformance) が fail。いずれも起点 `a3720572` で再現済みの既存失敗。
- 低メモリ設定: `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `CARGO_INCREMENTAL=0`, `cargo -j 1`、専用 target `E:/starail/worktrees/array-conformance-remaining/target`。

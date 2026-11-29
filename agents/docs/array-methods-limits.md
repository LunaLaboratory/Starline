# Array methods 実装範囲と正確な限界 (homura v1)

branch `array-methods` (起点 `fix/function-hoisting` @ `18ce317d`)

## 実装したもの

- `reduce` / `reduceRight`: 初期値ありとなし、`callback(acc, value, index, array)`。初期値なしの空配列は `TypeError`。
- `fill(value, start?, end?)` / `copyWithin(target, start, end?)` / `reverse()`: this を更新して this を返す。
- `sort(compareFn?)`: 安定ソート (Rust `sort_by`)。比較子なしは JS 文字列化 + UTF-16 コード単位辞書順、`undefined` は末尾。
- `splice(start, deleteCount?, ...items)`: 削除要素の配列を返し、this を更新する。
- `findLastIndex(callback, thisArg?)`: 後ろから走査、見つからなければ `-1`。
- Array iterator: `values()` / `keys()` / `entries()` / `array[Symbol.iterator]()`。反復子は `next()` / `return()` を持ち、`for...of` と配列リテラル spread で動作する。
- `Builtin` に 14 バリアント追加 (`gc.rs`)、配列プロパティ解決・実装・テスト 4 件を `vm.rs` に追加。
- `Op::ArraySpread` は `Symbol(Symbol.iterator)` を持つ `Value::Obj` に対して iterator protocol を使うよう変更 (通常オブジェクトの spread は従来動作を維持)。

## 正確な限界 (未対応 / 簡略化)

1. **密配列のみ**: `Value::Arr` は `Vec<Value>` であり、sparse hole を表現できない。「存在しない添字」と明示的な `undefined` は区別されないため、各メソッドも hole を保持しない。
2. **要素プロパティの動的 Get/Set なし**: コールバック系・破壊的メソッドは `as_array` で値をスナップショットし、添字ごとの `Get`/`HasProperty`/`Set` を行わない。要素にユーザー定義 getter/setter があっても呼ばれない。`thisArg` は `findLastIndex` のみが尊重し、`reduce`/`reduceRight` は常に `undefined` を this に渡す (仕様どおり)。
3. **ソート comparator 例外時の中途半端な状態**: comparator が投げた場合、JS 例外を伝播して書き戻しは行わないが、Rust `sort_by` が既に一部並べ替えた可能性がある (元配列が部分的にソートされた状態で残る)。
4. **比較子の返値**: `Number` 以外 / NaN は `0` (同順) として扱う。文字列や BigInt を返す comparator の ToNumber は行わない。
5. **反復子のプロトタイプ**: 各反復子は `next`/`return`/`Symbol.iterator` を自身のフィールドとして持ち、共有 `Array Iterator.prototype` は存在しない。`Symbol.toStringTag` (`"Array Iterator"`) も未実装。
6. **反復中の長さ変更**: 反復子は配列セルへの参照を保持し、`next()` ごとに現在の要素を読むため、反復中の `push`/`splice` は反映される (仕様の動的動作に近いが、位置の固定は行わない)。
7. **`Array.prototype` は空オブジェクト**: `Array.prototype.reduce` 等は `undefined` (既存のエンジン制約で、全 array メソッドが配列値への直接プロパティ解決で実装されている)。`Function.prototype.call/apply` 経由の非配列レシーバは未対応。
8. **spread のオブジェクト別動作**: `Symbol(Symbol.iterator)` を持つ `Value::Obj` のみ iterator protocol に切り替え。プレーンオブジェクトは従来どおりフィールド値を列挙する (既存挙動を維持)。
9. **index 引数**: `arg_index` は ToIntegerOrInfinity + 負は末尾基準 + `[0, len]` クランプ + NaN→0。巨大整数 (>= 2^53) の厳密な丸め等は未対応。

## 検証

- ベースライン: `cargo test` 408 passed / 0 failed
- 実装後: `cargo test` **412 passed / 0 failed** (新規 4 tests)
- D ドライブ容量枯渇 (79 MB 空き) のため、ビルド先は
  `CARGO_TARGET_DIR=C:/Users/neko-/AppData/Local/Temp/opencode/starail-array-methods-target` を使用。
  Worktree 内の成果物は削除していない。

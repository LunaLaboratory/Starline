# JSON.parse / JSON.stringify 完全準拠 (json-full-conformance / sakuya)

起点: `7cc1de63` (`fix/function-hoisting`)。worktree `E:/starail/worktrees/json-full-conformance`、
branch `json-full-conformance`。期待値は Node.js v24.19.0 で確認した。

## 実装した内容

1. **JSON.parse の reviver (第2引数)**
   - `InternalizeJSONProperty` に従い bottom-up で適用する。配列は添字のみ
     (`length` は reviver に渡さない)、オブジェクトは own 文字列キーを
     `[[OwnPropertyKeys]]` 順に処理する。
   - 各呼出しは `replacer.call(holder, key, value)` 形式。`this === holder` かつ
     `this[key] === value` になる合成 holder を使う。
   - 戻り値が `undefined` ならプロパティを削除、それ以外なら書き戻す。
     ルートの復帰値を `JSON.parse` の値として返す。
   - 呼出し可能でない第2引数 (数値 / null / オブジェクト等) は無視する。
   - reviver が投げた例外は `JSON.parse` の外へ伝播する。
2. **JSON.stringify の replacer 配列**
   - `CreateJSONPropertyList` に従い、string / number 以外 (BigInt / object /
     function / symbol) は黙って無視する。従来の BigInt での TypeError を廃止。
   - 重複キーは除去し、配列順で出力する。配列要素自体はproperty list で絞らない。
3. **Proxy 対応**
   - `Value::Proxy` を直接シリアライズできるようにした。target が配列なら配列として、
     それ以外はオブジェクトとして扱い、`ownKeys` / `get` / `getOwnPropertyDescriptor`
     の各 trap を通してプロパティを読む。
   - Proxy の `toJSON` も trap 経由で検索・呼出しする。revoked Proxy は TypeError。
   - 循環検出キーに種別 (object / array / proxy) を含め、cell id の衝突を回避した。
4. **BigInt の扱い**
   - BigInt 値は例外 (「Do not know how to serialize a BigInt」)。関数 replacer で
     文字列等へ置換すればシリアライズできる。BigInt プリミティブへの `toJSON`
     検索は本ランタイムではプロパティアクセス不可のためスキップする。
5. **プロパティ順序**
   - `JSON.parse` が生成するオブジェクトにソース順の `order` を設定した。
     整数キーは昇順、その他は挿入順で出力する (重複キーは最後の値が勝ち、
     位置は初出を保持)。
6. **Number の文字列化**
   - `number_to_js_string` を ES の `Number::toString` しきい値に修正した。
     `1e21` → `1e+21`、`1e-7` → `1e-7`、`-0` → `0`。JSON だけでなく
     `String(n)` 全体に効く。
7. **既存機能は維持**: well-formed JSON.stringify (孤立サロゲートのエスケープ)、
   `\\uXXXX` サロゲートペアの結合と巻き戻し、space の 10 UTF-16 code unit 制限、
   NaN / Infinity → null、配列要素 undefined → null、循環参照 TypeError。

## テスト

- `src/vm.rs` の unit テスト: JSON 関連 19 件 (新規 8 件 + 既存 11 件)。
- `tests/json_full_conformance.rs`: 公開 API 経由の integration 6 件。
- 全テスト green: unit 389 + integration 全件 (bigint 9, capi 3, descriptor 11+13,
  dynamic_import 13, error 7, fib 1, gc_stress 5, map_set 9, modules 60, parse 18,
  promise 30+16, proxy 7, regexp 6+12, string 13+17, clone 4, symbol 9, ts 10,
  typed_array 5+12)。
- 低メモリ設定: `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
  cargo test -j 1`。`CARGO_TARGET_DIR` は固有の
  `E:/starail/worktrees/json-full-conformance/target` を使用。

## 残る制限

- オブジェクトリテラルの非整数キー挿入順は compiler が `order` を記録しないため
  辞書順になる (JSON.parse 由来のオブジェクトは修正済み)。
- コールバック (reviver / replacer / toJSON) が投げた例外はエンジン共通の制限により
  JS の `try/catch` で捕捉できず、`run_source` のエラーとして伝播する。
- 日付 / RegExp / Map / Set の特殊 `toJSON` はランタイム側に型が無いため未実装。
- `new Number(1)` / `new String('a')` のような boxed primitive は未実装のため、
  replacer 配列の boxed 要素は無視される。
- Proxy 配列の長さは 1,000,000 要素で打ち切る (巨大 length での暴走防止)。
- `__` 始まりの内部キーは引き続きシリアライズから除外する。

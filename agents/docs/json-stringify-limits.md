# JSON.stringify 実装範囲と正確な制限 (json-replacer / kumori, json-edge-cases / narumi)

基準: Node.js v24.19.0 の挙動を `agents/temp/nagi_json_ref.js` / `nagi_json_ref2.js` と
`agents/temp/narumi_json_ref.js` で確認して対照した。

## 実装済み

1. 第2引数 replacer
   - 関数: 全プロパティ (ルートを含む) で `replacer.call(holder, key, value)` を呼ぶ。ルートの holder は合成 `{"": value}`、key は `""`。
   - 配列: Object のプロパティリストとして働く。順序は配列順、重複は除去。配列値自体はフィルタしない (Node と同じ)。
   - 配列要素に BigInt が含まれる場合は TypeError (`json_stringify_ctx` を `Result` 化して伝播)。object / function / symbol は無視。
   - それ以外 (null/undefined/真偽値/文字列/オブジェクト): 無視。
2. 第3引数 space
   - 数値: floor して 0..=10 に clamp。負 / NaN / Infinity は 0 (非整形)。
   - 文字列: 先頭 10 **UTF-16 code unit** をインデント単位に使用。空文字は非整形。
     BMP 外文字 (😀 等) は 2 code unit として数えるため、`chars().take(10)` ではなく
     `encode_utf16().take(10)` を使用する。
   - 配列 / オブジェクト: 無視。
   - 整形時は `,\n` + depth 回インデント、`"key": value` (コロン後 1 空格)。空の `{}` / `[]` は改行しない。
3. toJSON
   - Obj / Arr / BigInt について、replacer より前に `value.toJSON(key)` を呼ぶ (prototype 連鎖も検索)。
   - toJSON が関数でなければ呼ばない。関数が投げた例外はそのまま伝播する。
4. 既存仕様は維持: 循環参照 TypeError、BigInt TypeError、NaN/Infinity → null、配列の undefined → null、undefined/function/symbol プロパティの除外、整数キー昇順 + その他挿入順。
5. well-formed JSON.stringify (ES2019)
   - `json_quote` を UTF-16 code unit 単位で走査し、孤立サロゲートを `\uXXXX` にエスケープする。
     Rust の `String` は UTF-8 なので通常は孤立サロゲートが現れないが、仕様どおりの経路を保持する。
6. JSON.parse のサロゲート処理
   - `\uXXXX` の高位サロゲートの直後に `\uXXXX` が続く場合、下位サロゲートかどうかを
     先に確認し、妥当な場合だけ消費して 1 コードポイントへ結合する。
   - 下位サロゲートでない場合は 2 つ目のエスケープを巻き戻して次へ渡す
     (例: `"\uD83D\u0041"` は U+FFFD + `A` となり、`A` を取りこぼさない)。
   - Rust 側の表現上都合、孤立サロゲートは U+FFFD に置き換わる。

## 正確な制限 (未対応 / 近似)

- 配列 replacer の BigInt は TypeError としたが、Node v24.19.0 と Test262
  (`replacer-array-wrong-type.js`) は string / number 以外を黙って無視する。
  **本リポジトリの従来の仕様解釈に従った挙動**であり、Node との差が残る (要確認)。
- enumerable / own property の厳密な区別なし。キー一覧は既存の `ordered_string_keys` (heap キー + 挿入順) を使い、prototype のプロパティは列挙しない。`__` 始まりのキーは除外。
- Date / RegExp / Map / Set 等の特殊 toJSON や独自シリアライズは未実装 (ランタイム側に型が無い)。ユーザー定義の toJSON は動作する。
- BigInt の toJSON は、ランタイムに BigInt prototype が無いため実質 no-op。置換されなければ既存の TypeError になる。
- Proxy は従来どおり直接シリアライズ不可 (replacer / toJSON で実体へ置換すれば可能)。
- replacer / toJSON が毎回新しいオブジェクトを返す無限ループは、object identity による循環検出では止められない (仕様も同様)。
- replacer の `this` と呼出順は再現しているが、strict モード関数や getter の receiver 等、VM 側の既存の意味論に依存する。

## 検証

- `cargo test --manifest-path dev/bang-runtime/crates/starail-engine/Cargo.toml` : 483 passed / 0 failed / EXIT=0
  (unit 334 + integration 9+3+11+13+1+5+9+33+18+30+10+7)。
  D: ドライブの容量不足のため `CARGO_TARGET_DIR` は C: の一時領域を使用。
- 期待値は Node.js v24.19.0 で確認 (上記 BigInt replacer を除く)。

## 追記 (json-full-conformance / sakuya)

- 上記「正確な制限」のうち、配列 replacer の BigInt (TypeError → 無視) と Proxy 直接シリアライズ不可は解消済み。JSON.parse の reviver も追加済み。
- 現状は `agents/docs/json-full-conformance.md` を参照。

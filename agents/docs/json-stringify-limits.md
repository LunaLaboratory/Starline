# JSON.stringify 実装範囲と正確な制限 (json-replacer / kumori)

基準: Node.js v24.19.0 の挙動を `agents/temp/nagi_json_ref.js` / `nagi_json_ref2.js` で確認して対照した。

## 実装済み

1. 第2引数 replacer
   - 関数: 全プロパティ (ルートを含む) で `replacer.call(holder, key, value)` を呼ぶ。ルートの holder は合成 `{"": value}`、key は `""`。
   - 配列: Object のプロパティリストとして働く。順序は配列順、重複は除去。配列値自体はフィルタしない (Node と同じ)。
   - それ以外 (null/undefined/真偽値/文字列/オブジェクト): 無視。
2. 第3引数 space
   - 数値: floor して 0..=10 に clamp。負 / NaN / Infinity は 0 (非整形)。
   - 文字列: 先頭 10 文字をインデント単位に使用。空文字は非整形。
   - 配列 / オブジェクト: 無視。
   - 整形時は `,\n` + depth 回インデント、`"key": value` (コロン後 1 空格)。空の `{}` / `[]` は改行しない。
3. toJSON
   - Obj / Arr / BigInt について、replacer より前に `value.toJSON(key)` を呼ぶ (prototype 連鎖も検索)。
   - toJSON が関数でなければ呼ばない。関数が投げた例外はそのまま伝播する。
4. 既存仕様は維持: 循環参照 TypeError、BigInt TypeError、NaN/Infinity → null、配列の undefined → null、undefined/function/symbol プロパティの除外、整数キー昇順 + その他挿入順。

## 正確な制限 (未対応 / 近似)

- 配列 replacer の要素のうち string / number 以外 (BigInt, object, function, symbol) は黙って無視する。仕様では BigInt は TypeError、object/function は無視。
- space 文字列の截断は Unicode scalar value (Rust `char`) 10 個。仕様は UTF-16 code unit 10 個のため、BMP 外文字 1 個で差が出る。
- enumerable / own property の厳密な区別なし。キー一覧は既存の `ordered_string_keys` (heap キー + 挿入順) を使い、prototype のプロパティは列挙しない。`__` 始まりのキーは除外。
- Date / RegExp / Map / Set 等の特殊 toJSON や独自シリアライズは未実装 (ランタイム側に型が無い)。ユーザー定義の toJSON は動作する。
- BigInt の toJSON は、ランタイムに BigInt prototype が無いため実質 no-op。置換されなければ既存の TypeError になる。
- Proxy は従来どおり直接シリアライズ不可 (replacer / toJSON で実体へ置換すれば可能)。
- replacer / toJSON が毎回新しいオブジェクトを返す無限ループは、object identity による循環検出では止められない (仕様も同様)。
- replacer の `this` と呼出順は再現しているが、strict モード関数や getter の receiver 等、VM 側の既存の意味論に依存する。

## 検証

- `cargo test --manifest-path dev/bang-runtime/crates/starail-engine/Cargo.toml --quiet` : 412 passed / 0 failed / EXIT=0 (unit 303 + integration 9+3+1+5+33+18+30+10)。
- 期待値は Node.js v24.19.0 で確認。

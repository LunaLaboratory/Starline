# String.prototype 追加メソッドの実装範囲 (tsubame)

ブランチ `string-methods` (起点 `fix/function-hoisting` @ `0ff2a43c`)。

## 追加したメソッド

| メソッド | 動作 | 備考 |
| --- | --- | --- |
| `trimEnd` / `trimRight` | 末尾の Unicode White_Space を除去 | `trim` と同じく StrHost/Heap 両方のレシーバを処理 |
| `lastIndexOf` | UTF-16 コードユニット列の後方検索 | 引数なしは `"undefined"` を検索、空文字は `fromIndex` を返す |
| `normalize` | NFC / NFD / NFKC / NFKD | 不正形式は `RangeError` (catch 可) |
| `localeCompare` | 符号のみ (-1 / 0 / 1) | ロケール・オプションは未対応 |
| `matchAll` | 一致オブジェクトの配列 (for-of 可) | 下記エッジケースを処理 |

## matchAll のエッジケース

- キャプチャ (番号付き) と名前付きグループ (`groups`) を保持。`/d` なら `indices` も保持。
- 元の RegExp の `lastIndex` は**読むだけで変更しない** (仕様どおり新しい RegExp を作る挙動を模擬)。
- `g` フラグが無い / RegExp でない引数は `TypeError` (JS の `try/catch` で捕捉可)。
- 空一致は 1 文字進めて再検索し、末尾の空一致も結果に含める (無限ループ防止ガード 10000 回)。
- `y` (sticky) は `lastIndex` 位置で一致しなければ直ちに終了。
- `Symbol.matchAll` のオーバーライド (ネイティブシンボル / 文字列表現) は最優先で呼び出す。
- 戻り値は RegExp String Iterator ではなく配列。反復自体は for-of で動作するが、
  `next()` を直接呼ぶコードとの互換性は無い。

## normalize の制限

- 全 Unicode ではなく、一般的なラテン 1 文字 (アクセント付き文字)、Angstrom 記号、
  全角 ASCII、ラテン合字 (ﬁ 等)、上付き数字、NBSP、ハングル音節を扱う。
- ハングルは L/V/T の規則的分解・合成に対応。
- 結合クラスは代表的なもののみ (202/220/230 と 1) を近似実装。
  複数マークの複雑な正規順序・阻止規則は一部のみ。
- 上記に含まれない文字はそのまま返す (構成組み合わせの等価性は未保証)。

## テスト

`dev/bang-runtime/crates/starail-engine/tests/string_methods.rs` に 13 テスト。

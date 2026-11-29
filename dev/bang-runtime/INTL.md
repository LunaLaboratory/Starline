# Intl 最小サブセット (Starail / starail-engine)

`Intl` は Rust 側で完結する最小実装を提供する (ICU / ロケールデータ / Host ABI は使用しない)。
実装は `src/intl.rs` (純粋関数と設定) と `src/vm.rs` (組込み登録・ディスパッチ) に分かれる。

## 共通

- `Intl.NumberFormat` / `Intl.DateTimeFormat` / `Intl.Collator` は `new` / 呼出の両方で構築できる。
- 各コンストラクタは `prototype` (メソッドを持つオブジェクト) と `supportedLocalesOf()` を持つ。
- 第 1 引数 `locales` は文字列または配列 (先頭要素を使用)。省略時は `en-US`。
  - BCP-47 形式 (言語 2〜3 文字 + 最大 3 サブタグ、各最大 8 文字の英数字) のみ受け付け、
    言語は小文字、2 文字の地域は大文字に正規化する。不正な文字列は `RangeError`。
  - ロケールデータは持たないため、正規化されたタグをそのまま `resolvedOptions().locale` に返す。
- 未知のオプションは無視する。

## Intl.NumberFormat

対応オプション: `style` (`decimal` / `percent` / `currency`)、`currency`、
`minimumFractionDigits`、`maximumFractionDigits`、`useGrouping`。

- `format(value)`: 数値化して文字列を返す。
  - `NaN` → `"NaN"`、`±Infinity` → `"∞"` / `"-∞"`。
  - 小数桁は `maximumFractionDigits` で四捨五入 (half-up) し、
    末尾の 0 を `minimumFractionDigits` まで削る。
  - `useGrouping: true` なら整数部を 3 桁ごとに `,` 区切り。
  - `percent` は 100 倍して `%` を付与 (既定小数桁 0)。
  - `currency` は `"<通貨コード> <数値>"` という接頭辞形式 (既定小数桁 2、ロケール由来の記号は使用しない)。
- `resolvedOptions()`: `locale`、`style`、`minimumFractionDigits`、
  `maximumFractionDigits`、`useGrouping`、`numberingSystem: "latn"`
  (`style: "currency"` のときは `currency` も)。

既定の `maximumFractionDigits` は `decimal` で 3、`percent` で 0、`currency` で 2。
`minimumFractionDigits > maximumFractionDigits` の場合は `max` を `min` まで引き上げる。

## Intl.DateTimeFormat

対応オプション: `year`、`month`、`day`、`hour`、`minute`、`second`
(いずれも `"numeric"` / `"2-digit"`)、`hour12`。

- `format(date?)`: 日時を文字列化する。受け付ける入力は以下のみ。
  - 数値: Unix epoch ミリ秒。
  - 文字列: `YYYY-MM-DD` または `YYYY-MM-DDTHH:mm:ss[.sss][Z|±HH:MM]` (ISO-8601 の最小サブセット)。
    タイムゾーン接尾辞は受け付けるが UTC として扱う。
  - 省略時は現在時刻 (UTC)。
- すべての日時オプションを省略した場合は `"YYYY-M-D"` (数値、時刻なし)。
- 日付オプションがある場合は年・月・日を `-`、時刻オプションがある場合は時・分・秒を `:`
  で連結し、`", "` で結合する (例: `"2024-02-29, 12:34:56"`)。
- 指定されたコンポーネントのみを出力する。`hour12: true` のときは時刻全体の末尾に ` AM` / ` PM`。
- `resolvedOptions()`: `locale`、指定された日時コンポーネント、`hour12`。

## Intl.Collator

対応オプション: `sensitivity` (`base` / `accent` / `case` / `variant`)、`numeric`、`caseFirst`。

- `compare(a, b)`: `-1` / `0` / `1` を返す。
  - `base`: 結合記号 (U+0300–036F, U+1AB0–1AFF) を無視し、大文字小文字も無視。
  - `accent`: 結合文字を無視し、大文字小文字は区別。
  - `case`: 大文字小文字を無視し、結合文字は区別。
  - `variant` (既定): 両方を区別 (UTF-16 コードユニット順に近い Rust `char` 順)。
  - `numeric: true`: 数字の連続を数値として比較 (`item2 < item10`)。
  - `caseFirst` (`upper` / `lower`): 大文字小文字を無視する設定のときの同値時の優先順。
- `resolvedOptions()`: `locale`、`sensitivity`、`numeric`、`caseFirst`、
  `ignorePunctuation: false`。

## 未対応 (意図的な除外)

- 実際のロケールデータ、翻訳、通貨記号、地域固有の並び順 / 日付書式。
- `dateStyle` / `timeStyle`、タイムゾーン変換、`Intl.DisplayNames`、`Intl.ListFormat`、
  `Intl.PluralRules`、`Intl.RelativeTimeFormat`、`Intl.Segmenter`。
- `Collator.compare` を関数として取得する挙動 (`bind` 相当のプロパティは持つが、
  サブクラス化や `compare` の独自実装には未対応)。

## テスト

- `src/intl.rs` の純粋関数テスト 4 件。
- `src/vm.rs` の `vm::tests` に JS 経由の END-TO-END テスト 4 件
  (`intl_number_format_subset` / `intl_date_time_format_subset` /
  `intl_collator_subset` / `intl_supported_locales_and_bad_locale`)。
- `cargo test`: 338 lib tests ほか全スイート green (2026-11-29 確認)。

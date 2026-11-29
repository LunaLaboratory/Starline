# Intl 拡張サブセット (Starail / starail-engine)

`Intl` は Rust 側で完結する拡張実装を提供する (ICU / 完全なロケールデータ / Host ABI は使用しない)。
実装は `src/intl.rs` (純粋関数と設定) と `src/vm.rs` (組込み登録・オプション解析・ディスパッチ) に分かれる。

## 共通

- `Intl.NumberFormat` / `Intl.DateTimeFormat` / `Intl.Collator` は `new` / 呼出の両方で構築できる。
- 各コンストラクタは `prototype` (メソッドを持つオブジェクト) と `supportedLocalesOf()` を持つ。
- 第 1 引数 `locales` は文字列または配列 (先頭要素を使用)。省略時は `en-US`。
  - BCP-47 形式 (言語 2〜3 文字 + 最大 3 サブタグ、各最大 8 文字の英数字) のみ受け付け、
    言語は小文字、2 文字の地域は大文字に正規化する。不正な文字列は `RangeError`。
- `supportedLocalesOf` は不正タグを除外し、重複を除去した正規化済み配列を返す。
- 未知のオプションは無視する。列挙型の不正値は `RangeError`、数値範囲逸脱も `RangeError`。

## prototype / descriptor

- 各 `Ctor.prototype.constructor === Ctor`。prototype の `[[Prototype]]` は `Object.prototype`。
- インスタンスはプロトタイプを継承し、`instanceof Ctor` が成立する。
- `format` / `compare` は prototype 上の getter (非列挙・設定可能) で、呼び出しごとに
  レシーバへ束縛した関数を返す。`Intl.*.prototype.format` 自体も関数として参照できる。
- メソッド / `constructor` は `{W:true, E:false, C:true}`、`Ctor.prototype` は
  `{W:false, E:false, C:false}`、`Intl` の各プロパティは `{W:true, E:false, C:true}`。

## Intl.NumberFormat

対応オプション: `style` (`decimal` / `percent` / `currency`)、`currency` (3 文字 ISO コード)、
`currencyDisplay` (`code` / `symbol` / `narrowSymbol` / `name`)、
`currencySign` (`standard` / `accounting`)、`notation` (`standard` / `scientific` /
`engineering` / `compact`)、`compactDisplay`、`signDisplay`、
`minimumIntegerDigits` (1〜21)、`minimumFractionDigits` / `maximumFractionDigits` (0〜20)、
`useGrouping` (真偽値または `always` / `auto` / `min2`)、`numberingSystem`。

- `format(value)`: 数値化して文字列を返す。
  - `NaN` → `"NaN"`、`±Infinity` → `"∞"` / `"-∞"`。
  - 小数桁は `maximumFractionDigits` で四捨五入 (half-up) し、末尾の 0 を
    `minimumFractionDigits` まで削る (currency の既定は 2 桁)。
  - 桁区切りは 3 桁ごとに `,`。`min2` は 2 桁以下では区切らない。
  - `percent` は 100 倍して `%` を付与 (既定小数桁 0)。
  - `currency` は既定で `"<通貨コード> <数値>"`。`symbol` はよく使う通貨のみ記号に変換。
  - `signDisplay: always` は正の数に `+`、`exceptZero` は 0 に符号を付けない。
  - `notation: scientific` は `E+3` 形式、`compact` は `K` / `M` / `B` / `T` 接尾辞。
- `formatToParts(value)`: `{type, value}` の配列を返す
  (`integer` / `group` / `decimal` / `fraction` / `currency` / `minusSign` /
  `plusSign` / `percentSign` / `exponentInteger` / `compact` / `literal`)。
- `resolvedOptions()`: 上記の解決済みオプション + `numberingSystem: "latn"`。

## Intl.DateTimeFormat

対応オプション: `year` / `month` / `day` / `hour` / `minute` / `second` (`numeric` / `2-digit`、
`month` は `narrow` / `short` / `long` も可)、`weekday` / `era`、
`quarter` (`numeric` / `2-digit`)、`fractionalSecondDigits` (1〜3)、
`hour12` / `hourCycle` (`h11` / `h12` / `h23` / `h24`)、`timeZoneName`、
`timeZone`、`calendar`、`numberingSystem`、`dateStyle` / `timeStyle`。

- `timeZone`: `UTC` / 固定オフセット (`+09:00` など) / 小規模 IANA テーブル
  (`Asia/Tokyo`、`America/New_York` など)。米国・欧州の夏時間は規則で計算する。
  不正なタイムゾーンは `RangeError`。
- `calendar`: 整形式 (3〜8 英数字) を受け付け、`gregorian` は `gregory` に正規化。
  カレンダー変換自体は未実装 (解決値のみを返す)。
- `dateStyle` / `timeStyle` は個別コンポーネントと併用不可 (`TypeError`)。
  書式は en-US のみ (`short` = `2/29/24` など)。
- `format(date?)`: 数値 (epoch ms) / ISO-8601 文字列 / 省略時は現在時刻 (UTC)。
  指定されたコンポーネントのみを出力し、日付は `-`、時刻は `:` で連結する。
- `formatToParts(date?)`: `year` / `month` / `day` / `hour` / `minute` / `second` /
  `weekday` / `era` / `quarter` / `fractionalSecond` / `dayPeriod` /
  `timeZoneName` / `literal` の配列を返す。
- `resolvedOptions()`: 解決済みコンポーネント + `calendar` / `timeZone` / `numberingSystem`。

## Intl.Collator

対応オプション: `sensitivity` (`base` / `accent` / `case` / `variant`)、`numeric`、
`caseFirst` (`upper` / `lower` / `default`)、`ignorePunctuation`、`usage`
(`sort` / `search`)、`collation`、`localeMatcher`。

- `compare(a, b)`: `-1` / `0` / `1`。
  - `base`: 結合記号・大文字小文字を無視。`accent`: 結合記号を無視。
    `case`: 大文字小文字を無視。`variant` (既定): 両方を区別。
  - `ignorePunctuation: true` は ASCII / Unicode の句読点を無視。
  - `numeric: true` は数字列を数値比較 (`item2 < item10`)。
  - `caseFirst` は大文字小文字を無視する設定のときの同値時優先順。
- `resolvedOptions()`: 解決済みオプション + `ignorePunctuation` / `usage` /
  `collation` / `localeMatcher`。

## 未対応 (意図的な除外)

- 完全なロケールデータ、特に地域固有の並び順 / 通貨記号 / カレンダー変換。
- `Intl.DisplayNames` / `ListFormat` / `PluralRules` / `RelativeTimeFormat` / `Segmenter`。

## テスト

- `src/intl.rs` の純粋関数テスト 11 件。
- `src/vm.rs` の `vm::tests` に JS 経由の END-TO-END テスト 4 件。
- `tests/intl_conformance.rs` に JS 経由の拡張テスト 7 件
  (NumberFormat / formatToParts / DateTimeFormat + DST / Collator /
  supportedLocalesOf + バリデーション / prototype + descriptor)。
- `cargo test`: lib 389 件ほか全スイート green (2026-11-30 確認)。

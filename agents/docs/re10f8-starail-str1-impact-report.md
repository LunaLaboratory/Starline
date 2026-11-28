# 影響範囲・依存関係レポート

## 1. STR-1: UTF-16 String Runtime

### 現状の文字列モデル

- **`Cell::Str(String)`**: Rust `String` (UTF-8) を保持
- **`Value::StrHost(String)` / `Value::Str(u32)`**: UTF-8 文字列または heap 参照
- **String.length**: `chars().count()` (Unicode scalar 数、UTF-16 code unit 数ではない)
- **既存の UTF-16 対応**: `regress` を `utf16` feature 付きで使用し、RegExp 内で `encode_utf16()` 変換を 17箇所で実施
- **問題**: JS 仕様の UTF-16 code unit インデックスと一致しない。サロゲートペア (U+10000+) の文字が1文字と数えられる

### 影響範囲

| 領域 | 影響 | ファイル |
|---|---|---|
| 文字列保持 | `Cell::Str(String)` → UTF-16 (`Vec<u16>` 等) への変更 | `gc.rs` |
| `String.length` | `chars().count()` → UTF-16 code unit 数 | `vm.rs` |
| 文字列インデックス | `str.chars().nth()` / `[index]` → UTF-16 index | `vm.rs` |
| `charAt` / `codePointAt` / `charCodeAt` | UTF-16 unit ベース | `vm.rs` |
| `slice` / `substring` / `substr` | UTF-16 index → 文字列変換 | `vm.rs` |
| `indexOf` / `lastIndexOf` / `includes` | UTF-16 位置 | `vm.rs` |
| **RegExp** | `lastIndex` / match start/end / Match indices → UTF-16 code unit offset | `vm.rs` (既存の `encode_utf16` を前提化) |
| `RegExp.prototype.exec` 結果の `index` | UTF-16 offset | `vm.rs` |
| `for-of` 文字列イテレータ | Unicode scalar ではなく UTF-16 code unit? | 仕様: code point 単位 |
| `JSON.stringify` / parse | UTF-16 エスケープ `\uXXXX` / surrogate pair | `vm.rs` |
| `encodeURIComponent` 等 | UTF-16 ベース | `vm.rs` |
| `PropertyKey` (文字列キー) | オブジェクトキーも UTF-16 | `gc.rs`, `vm.rs` |

### 依存関係

```
STR-1 (UTF-16 string storage)
  ↓ requires
gc.rs: Cell::Str repr change + alloc_str + get_str
  ↓ requires
vm.rs: all string ops (length/index/slice/charAt/...) reimplementation
  ↓ affects
RegExp (lastIndex / match indices re-verification against regress utf16)
  ↓ affects
Test262 (STR-1 後に再評価; UTF-16 未対応失敗と他失敗を区別)
```

### 規模見積もり

- **大規模** (独立プロジェクト)。UTF-8 `String` の全使用箇所 (`.len()`, `.chars()`, `.as_bytes()`, `.chars().nth()`, `.split()` 等) を UTF-16 aware に置換
- RegExp の UTF-16 対応は既に `regress utf16` + `encode_utf16` で一部進行
- **Cargo test 275 pass を壊さないこと**が最優先

### 推奨実装順序

1. `Cell::Str` の内部表現を UTF-16 化 (`Vec<u16>` または wrapper `JsString`)
2. `get_str` / `alloc_str` を UTF-16 round-trip
3. `String.length` → UTF-16 code unit 数
4. インデックス系 API → UTF-16 index
5. RegExp の `lastIndex` / match indices を UTF-16 と整合
6. Test262 再評価 (STR-1 由来失敗を分類)

---

## 2. Runtime rename: Bang! → Starail

### 現状

- プロダクト名 **Bang!** → **Starail** へ変更 (今回 README タイトル変更 commit `4ccce3e7`)
- **Crate 名**: `bang-engine` (package) / `bang_engine` (lib) は **互換性のため未変更**

### 名前の出現範囲

| 名前 | 出現数 (概算) | 備考 |
|---|---|---|
| `bang-engine` / `bang_engine` | **209** 箇所 | Cargo.toml, `use bang_engine`, パス参照, スクリプト |
| `bang-runtime` | ディレクトリ名 `dev/bang-runtime/` | パス参照多数 (AGENTS.md, scripts) |
| `bang` (CLI) | Go host `go/bang-host`, `bang run` | バイナリ名 `bang` |
| `Bang!` (プロダクト表記) | docs | README 等 |

### 影響範囲 (フルリネームの場合)

```
Starail product name
  ↓ optional
crate rename bang-engine → starail-engine
  ↓ requires
Cargo.toml package.name + lib.name
  ↓ requires
all `use bang_engine::...` → `use starail_engine::...` (~209 sites)
  ↓ requires
capi symbol names (bang_* → starail_*)
  ↓ requires
Go cgo linking: libname, header symbols
  ↓ requires
scripts/, e2e.sh, test262.sh, arm64-check.sh paths
  ↓ requires
AGENTS.md, README, PLAN, SPEC references
```

### 2段階アプローチ (推奨)

1. **プロダクト名のみ**: ドキュメント表記 `Bang!` → `Starail` (完了)。Crate/CLI 名は維持
2. **フルリネーム (別ターン)**: crate `starail-engine`, CLI `starail`, dir `starail-runtime`, capi `starail_*`, Go `starail-host`

### 依存関係

```
プロダクト名変更 (完了)
  ↓ independent
crate rename (任意、破壊的、capi + Go cgo + scripts を含む)
```

プロダクト名と crate 名は**独立**。現状はプロダクト名のみ変更で安定維持。

---

## 3. 推奨ロードマップ

| 優先度 | 作業 | 規模 |
|---|---|---|
| 1 | **プロダクト名 Starail 確定** (フルリネーム要否を判断) | 小〜大 |
| 2 | **STR-1 UTF-16 String Runtime** | 独立・大規模 |
| 3 | STR-1 後に RE-13B (Test262 再評価、UTF-16 由来失敗を分類) | 中 |
| 4 | RE-11 RegExp.prototype.compile | 小 |

## 4. リスク

- **STR-1**: 文字列意味論変更が広範囲。UTF-16 未対応時の Test262 失敗と実装不具合を区別する必要
- **フルリネーム**: capi シンボル + Go cgo + 209参照。破壊的。Cargo test + e2e 必須
- **現状**: Cargo test 275 pass / 0 fail を維持

## 5. 出典 (読取)

- `dev/bang-runtime/crates/bang-engine/src/gc.rs`: `Cell::Str(String)`, `Value::StrHost`
- `dev/bang-runtime/crates/bang-engine/src/vm.rs`: `chars().count()`, `encode_utf16` (17箇所), RegExp `lastIndex`
- `dev/bang-runtime/crates/bang-engine/Cargo.toml`: `name = "bang-engine"`, `name = "bang_engine"`, `regress utf16`
- `dev/bang-runtime/README.md`: title `Starail`, crate paths
- `dev/bang-runtime/go/bang-host/`, `scripts/*.sh`

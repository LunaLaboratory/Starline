# internet/DomainNetworkService/PLAN.md — 自作 DNS サーバの実装計画

v0.1 / 2026/10/10 / tsukuyomi(v1)

親計画: internet/PLAN.md Phase 5・Phase 6 の成果物。
実装: `internet/DomainNetworkService/dnsd/` (Rust、stdlib のみ、外部依存なし)。

## 1. 方針

- 言語は Rust (spec-dns で確定)。外部クレートなしで手書きする (全自作方針)。
- ビルドは RPi 実機 (`~/alice-dnsd` に同期、rustc 1.99.0)。リポジトリが正本。
- テストは `cargo test` + 実機 UDP クエリの E2E。

## 2. マイルストーン

- [x] m1 (2026/10/10): UDP パース + static stub 応答 + 単体テスト5件。
  実機で build・test 5/5・live query (id echo・QR+RA・AN=1・RDATA 10.10.10.1) を確認。
  注意: テストポートに 5353 は使えない (avahi/mDNS が占有)。15353 を使用。
- [x] m2 (2026/10/10): 内部権威 (`internal.nekomakura.space`、admin → 10.10.10.50、
  AA フラグ、大文字小文字不問、ゾーン外未知名は NXDOMAIN)。test 9/9 +
  live query (flags=8480・AN=1・RDATA .50) を確認。教訓: `cargo test` は
  release バイナリを更新しない。live 検証前に `cargo build --release` が必須。
- [x] m3 (2026/10/10): 転送 (1.1.1.1 → 1.0.0.1 の優先度順、5秒タイムアウト、
  全滅時は SERVFAIL)。ゾーン外は中継に一本化 (stub 廃止)。test 7/7 +
  live query (example.com → flags=8180・AN=2・RCODE 0 の実応答中継) を確認。
- [ ] m2: 内部権威 (nekomakura.space → 内部 IP)。ゾーンデータはユーザー確認が必要。
- [ ] m3: 転送 (未登録 → 1.1.1.1、優先度順フォールバック)。
- [ ] m4: cache (L0 メモリ 8MB / L1 ストレージ 512MB)。
- [ ] m5: TCP 53 対応。
- [ ] m6: SVCB/HTTPS 除去・PTR 内部拒否・IPv6 問い合わせのブロック。
- [ ] m7: 本番配置 (10.10.10.10:53、53番 DNAT、DoT/DoH 対策と連携)。

## 3. 未決事項

1. ~~内部ゾーンの対応表~~ — **確定済み (2026/10/10)**: AP I/F=10.10.10.1、DNS=10.10.10.10、
   ユーザー網=10.10.100.0/24 (RPi が 10.10.100.1 で GW 兼務)、
   nekomakura.space 系=.100-.255、internal 系=.50-.99、admin.internal=.50。
   m2 で admin の権威応答を実装済み。残りの静的ホストは出現時に追加する。

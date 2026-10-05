# DomainNetworkService

自作 DNS サーバと DoH/DoT 対策の担当領域。

## 責務

- 内部権威 DNS (登録ドメイン nekomakura.space → 内部 IP)
- 転送 (未登録ドメインは 1.1.1.1 へ。優先度順フォールバック)
- 内部 IP は 10.10.10.10。AP 網からの到達は本 IP のみ例外許可
- SVCB/HTTPS レコード除去 (ECH ブートストラップ不能化)
- PTR 内部拒否
- IPv6 一律ブロック
- cache 階層 (L0=8MB メモリ / L1=512MB ストレージ。L2 は計画のみ)
- DoH/DoT 対策 (nft ルール発行も担う)
  - AP 内全端末の 53 番 (TCP/UDP) を内部 DNS へ DNAT
  - 外向き TCP 853 (DoT) を DROP
  - 既知 DoH IP 宛 443 を DROP、既知 DoH ホスト名へ SNI 検査で DROP
  - canary NXDOMAIN による検出

## 実装方針

- 言語: Rust (spec-dns.md で確定)
- 責務境界: DNS と DoH 対策を単一コンポーネントに統合 (ユーザー確定)
- ファイヤウォール連携: nft (nftables)
- ログ: DNS 問合せはユーザー情報を可能な限り最大化 (spec-observability.md)

## 状態

Phase 0 (計画) 完了。実装は未着手。詳細は internet/PLAN.md を参照。

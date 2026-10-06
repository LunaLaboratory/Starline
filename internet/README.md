# internet

LAN (STA+AP/DHCP/NAT) と DNS、そして秘匿 proxy の実装領域。

## 構成

| ディレクトリ | 役割 | 技術 | 優先度 |
|---|---|---|---|
| `AccessPoint/` | AP 制御・AP 分離・自作 DHCP サーバ | Rust | 中 |
| `Station/` | STA 制御・NAT masquerade・フェイルオーバー | Rust | 中 |
| `DomainNetworkService/` | 自作 DNS サーバ + DoH/DoT 対策 | Rust | 高 |
| `Proxy/` | 秘匿 proxy (L4 TCP 再確立 + L7 TLS 終端) | Rust | **最高** |

## 文書

- `PLAN.md` — 実装計画 (目標・ネットワーク設計・秘匿設計・技術選定・実機調査・Phase 分割・未決事項)

## 参照仕様

- agents/docs/handoff-wifi.md (引き継ぎ資料)
- agents/docs/spec-network.md / spec-dns.md / spec-observability.md
- agents/docs/allowed-binaries.md

## 状態

Phase 0 (計画) 完了。実機の NW 設定変更はまだ行っていない。
次は Phase 1 (hostapd/iw 導入と上流 STA 接続の実測)。

# internet

LAN (STA+AP/DHCP/NAT) と DNS の実装領域。

## 構成

| ディレクトリ | 役割 | 技術 |
|---|---|---|
| `AccessPoint/` | AP 制御・AP 分離・自作 DHCP サーバ | Rust |
| `Station/` | STA 制御・NAT masquerade・フェイルオーバー | Rust |
| `DomainNetworkService/` | 自作 DNS サーバ + DoH/DoT 対策 | Rust |
| `Proxy/` | 秘匿用独自暗号 channel (RPI→開発PC) | 保留 |

## 文書

- `PLAN.md` — 実装計画 (目標・設計・技術選定・実機調査・Phase 分割・未決事項)

## 参照仕様

- agents/docs/handoff-wifi.md (引き継ぎ資料)
- agents/docs/spec-network.md / spec-dns.md / spec-observability.md
- agents/docs/allowed-binaries.md

## 状態

Phase 0 (計画) 完了。実機の NW 設定変更はまだ行っていない。

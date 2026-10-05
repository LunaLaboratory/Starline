# Station

STA (上流WiFi) 制御の担当領域。

## 責務

- 上流WiFi への STA 接続 (wpa_supplicant)
- AP モードとの同一チャネル制約の解決・追従
- NAT masquerade ルール (AP 内 → 上流互联网へ)
- eth0 切断検知と wlan0 への機能移管 (フェイルオーバー)
- 管理 UI からの手動切替 API 実装

## 実装方針

- 言語: Rust
- STA 制御: wpa_supplicant / iw / rfkill (allowed-binaries.md に許可済み)
- NAT: nft (nftables)
- NW 管理: NetworkManager を主系とする (実測で active/enabled)
- ログ: JSON Lines でローカル出力

## 状態

Phase 0 (計画) 完了。実装は未着手。詳細は internet/PLAN.md を参照。

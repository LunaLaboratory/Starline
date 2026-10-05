# AccessPoint

AP (内部WiFi) 制御の担当領域。

## 責務

- AP モードの起動/停止 (hostapd 設定の生成と適用)
- AP 分離 (AP 内端末間の通信遮断)
- DHCP サーバ (自作。dnsmasq は使わない)
- AP 網アドレス的设计と割り当て

## 実装方針

- 言語: Rust
- AP 制御: hostapd (allowed-binaries.md に許可済み)
- 隔離/NAT ルール: nft (nftables) テーブルを Station/ と連携して生成
- ログ: JSON Lines でローカル出力 (spec-observability.md)

## 状態

Phase 0 (計画) 完了。実装は未着手。詳細は internet/PLAN.md を参照。

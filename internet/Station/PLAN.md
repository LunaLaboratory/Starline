# internet/Station/PLAN.md — STA (上流WiFi) 制御の実装計画

v0.1 / 2026/10/07/(utc)/04/10/00 / tsukuyomi(v1)

親計画: internet/PLAN.md (Phase 1 の成果物)。

## 1. 役割

- 上流 WiFi への STA 接続と維持
- AP モードとの同一チャネル制約の解決・追従 (Phase 2 で実装)
- NAT masquerade の出口としての経路提供 (Phase 3)
- eth0 切断検知と wlan0 への機能移管 (フェイルオーバー、Phase 9)

## 2. 接続方式 (確定)

- NetworkManager を主系とする (実機で active/enabled)。
- STA プロファイルは keyfile (`/etc/NetworkManager/system-connections/`) で管理。
  passphrase は平文でリポジトリに保存しない。設定は実機上の root 600 ファイルのみ。
- プロファイル名: `alice-upstream-sta` (wlan0 専用、`interface-name=wlan0`)。
- IPv6 は `method=disabled` (spec の IPv6 一律ブロックに準拠)。
- IPv4 `route-metric=600` (eth0 の DHCP route metric 100 より高くし、
  eth0 を主系・wlan0 を待機系にする)。

## 3. 実測値 (2026/10/07 STA 接続確立時)

| 項目 | 値 |
|---|---|
| 上流 SSID | ユーザー指定 (管理外で保持) |
| BSSID | 3a:d5:7a:22:13:bb |
| 周波数 | 2462.0 MHz (ch11) |
| 信号 | -46 dBm |
| セキュリティ | WPA2 |
| wlan0 アドレス | 192.168.137.124/24 (DHCP) |
| wlan0 GW | 192.168.137.1 |
| 上流サブネット (実測) | **192.168.137.0/24** (申告の 192.168.0.0/24 と異なる。DHCP のため変動しうる) |
| 経路 | default via 192.168.0.1 dev eth0 metric 100 (維持) + default via 192.168.137.1 dev wlan0 metric 20600 (待機) |
| 疎通 | wlan0 -I ping で GW へ 2/2 到達 (15-38ms) |

**注意**: 上流サブネットは DHCP のため変動しうる。AP 網 `10.10.10.0/24` は
上流・eth0 のいずれとも重ならない独立設計のため、変動の影響を受けない。

**補足 (2026/10/07 ユーザー申告)**: 今回の上流はテスト用に隔離された AP のため、
サブネットが申告と異なっていた。本番上流では別サブネットになる可能性がある。
AP 網の独立設計により、どちらの場合も影響を受けない。

## 4. 既存プロファイルの整理 (済み)

- `netplan-wlan0-Nyan` (STA/SSID=Nyan/autoconnect=yes) は不要とのユーザー承認を得て削除済み。
  開く AP と同名のため、残すと自己接続ループの恐れがあった。

## 5. 残作業

- [ ] STA 切断検知と再接続ロジック (NM の autoconnect に委譲 + 自前監視)
- [ ] AP との同一チャネル追従 (Phase 2)
- [ ] NAT 出口としての経路切替 (Phase 3)
- [ ] フェイルオーバー (eth0 切断時に wlan0 を主系へ。Phase 9)

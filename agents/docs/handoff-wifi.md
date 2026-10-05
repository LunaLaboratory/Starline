# handoff-wifi: WiFi(STA+AP)実装の引き継ぎ

前提: 本セッションは意思決定・仕様策定に専念する。WiFi実装は別セッションが担当する。

## 参照仕様

- agents/docs/spec-network.md (STA+AP・DHCP範囲・Ethernet・Tunnel)
- agents/docs/spec-dns.md (内部DNS 10.10.10.10・DoH対策・cache階層)
- agents/docs/spec-observability.md (ログ・監視)
- agents/docs/allowed-binaries.md (外部バイナリ許可台帳)
- agents/docs/spec-overview.md (系分担・全体構成)
- AGENTS.md (運用制約)、skills/rpi-ssh/SKILL.md (ssh実行手順)

## 実機

- RPi4 4GB / Ubuntu 24.04.5 aarch64 / alice-server / 192.168.0.14
- tester (sudo可・パスワード必須)。tools: `agents/tools/rpi-exec.py` (RPI_PASS環境変数)
- 現状: wlan0あり・DOWN。hostapd/dnsmasq/NM/iw 未導入。NWはnetplan+systemd-networkd

## 実装範囲

1. STA(上流WiFi)+AP同時。単一無線のため同一チャネル・速度半減を許容
2. AP分離。AP内→上流へNAT masquerade(上流からは1台に見える)
3. EthernetはAP/STA不使用、管理・SSH専用
4. DHCPは自作。一般 192.168.0.10～192.168.255.255、それ以外は空白/予約
5. DNS強制: 53番DNATで10.10.10.10へ。AP→10.10.10.10のみ例外許可。IPv6一律ブロック。DoT(853)DROP。PTR内部拒否
6. DoH: 既知DoHのIP/SNIブロック、SVCB除去(ECH潰し)、canary NXDOMAIN
7. 観測: JSON Lines、各系ローカル出力、4GB警告、L1→L2移行、アラート10段階(通知先保留・記録のみ)

## 運用ルール

- 1ターン1commit以上、自分の領域のみgit add
- sudo実行前に対象・理由・影響をagents/docs/cmdlog.mdへ記録
- NW切断・再起動・認証基盤的操作は事前確認
- ミスは報告→指示待ち→復旧
- commitはCHANGELOG.mdに逐一記録

## 注意点

- brcmfmacのSTA+AP同時とhostapd/wpa_supplicant併存は不安定要因。ch切替時の追従を要検証
- DHCPは自作。dnsmasqのDHCPは使わない(DNSは自作Rustに一本化)
- ログ出力前にcheck-encoding.pyで文字化け確認
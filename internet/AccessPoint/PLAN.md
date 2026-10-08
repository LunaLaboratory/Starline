# internet/AccessPoint/PLAN.md — AP (内部WiFi) 制御の実装計画

v0.1 / 2026/10/08/(utc)/23/45/00 / tsukuyomi(v1)

親計画: internet/PLAN.md Phase 2 の成果物。

## 1. 方式 (確定)

- ap0 仮想インターフェース方式 (`iw dev wlan0 interface add ap0 type __ap`)。
- ap0 は NetworkManager の管理外 (`nmcli device set ap0 managed no`)。
  wlan0 (STA) は NM 管理のまま維持する。
- hostapd は手動 daemon 起動 (`hostapd -B /etc/hostapd/hostapd.conf`)。
  service 化はしない (検証段階のため)。
- 設定ファイルは root 600。SSID/passphrase は平文でリポジトリに保存しない。
  配置は素の `tee` で /tmp staging → `sudo cp` (AGENTS.md 制約13のパターン)。

## 2. 実測値 (2026/10/08 AP 起動時)

| 項目 | 値 |
|---|---|
| I/F | ap0 (ifindex 11、BSSID 9a:fe:54:97:0d:63) |
| SSID | ユーザー指定 (管理外で保持) |
| 状態 | AP-ENABLED、`hostapd_cli status` state=ENABLED |
| チャネル | 11 (2462 MHz、20 MHz 幅) |
| セキュリティ | WPA2-PSK (CCMP) |
| beacon | int 100、dtim 2 |
| 接続端末数 | 0 (検証時点) |

## 5. iPhone 実機テスト結果 (2026/10/09)

- 端末: iPhone 16 / iOS 18。WPA2 認証成功、DHCP で IP 取得。
- iOS の MAC ローテーションにより2リース (.100→stale、.101→使用中)。
- `all_sta` で AUTH+ASSOC+AUTHORIZED、WPA2 CCMP、rx/tx 双方向パケットを確認。
- RPi から 10.10.10.101 へ ping 3/3 応答 (TTL=64)。L2+L3 検証完了。
- iPhone 側の「インターネット未接続」表示は想定内 (NAT/DNS 未実装のため)。
- throwaway DHCP (`ap-dhcp-test` service) は継続稼働中。Phase 4 の Rust 実装時に停止・置換する。

## 6. Phase 3 適用記録 (2026/10/09)

- `net.ipv4.ip_forward=1` (即時 + sysctl.d 永続化)。
- nft `table inet alice` (`/etc/alice-nftables.nft` に保存)。
  forward chain (policy drop): established/related accept、ap0→wlan0 accept。
  postrouting chain: oifname wlan0 に masquerade。
- hostapd `ap_isolate=1` (live set + conf 反映)。`get` は非対応のため2端末実証は残件。
- 再起動後の再現手順 (現状は全て手動): ap0 作成 → IP 割当 → hostapd 起動 → nft 適用。
  永続化は Phase 9 で systemd unit 化する。

**注意**: 初回起動時は phy 残留状態で ch5 になっていた。hostapd 再起動で ch11 に正規化。
起動直後に `iw dev ap0 info` でチャネルを確認すること。

## 3. 同一チャネル制約

- brcmfmac 単一無線のため、STA と AP は同一チャネルでなければならない。
- STA 接続時にそのチャネルへ AP を追従させる仕組みが必要 (ch追従ロジック)。
  現状は ch11 固定。上流が他チャネルで復帰した場合は hostapd.conf を書き換えて再起動する。
- STA 復帰時 (autoconnect 設定済み) に STA+AP 同時稼働を検証する。

## 4. 残作業

- [ ] STA 復帰時の STA+AP 同時稼働検証 (上流テスト AP が現在停止中のため待機)
- [ ] クライアント端末からの手動接続テスト (ユーザー側での確認が必要)
- [ ] ch追従ロジックの実装 (Phase 2 の範囲。STA チャネル監視 + hostapd 再起動)
- [ ] AP への IP 割当 (Phase 3 以降: 10.10.10.1 + DNS 10.10.10.10 副アドレス)

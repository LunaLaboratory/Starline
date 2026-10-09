# internet/PLAN.md — LAN(STA+AP) と DNS 実装計画

v0.3 / 2026/10/07/(utc)/03/13/00 / tsukuyomi(v1)

v0.2 からの変更:
- AP 網サブネットを `10.10.10.0/24` に確定 (上流 `192.168.0.0/24` と分離必須のため)。
- IoT 方針を確定: ESP32 系 (S3/C6) がメインのため、**firmware 変更で全端末を L7 対応**にする。
- §6.2 の平文資格情報を削除 (AGENTS.md 制約2違反の是正。misslog 報告済み)。

## 1. 参照資料

- agents/docs/handoff-wifi.md (引き継ぎ資料)
- agents/docs/spec-network.md / spec-dns.md / spec-observability.md / spec-overview.md / spec-auth.md / spec-web.md
- agents/docs/allowed-binaries.md
- AGENTS.md / skills/rpi-ssh/SKILL.md

## 2. 目標

RPi4 (alice-server) 上に以下を実機導入する。

1. wlan0 で STA(上流WiFi接続) と AP(内部WiFi提供) を同時稼働させる。
2. AP 内から上流インターネットへ出る (NAT masquerade)。上流からはRPI1台に見える。
3. DHCP を自作し、AP 接続端末に IP を配る。
4. DNS を自作 Rust で置き、AP 内端末の 53 番を内部 DNS へ強制 DNAT する。
5. DoH / DoT を多層で阻止し、検知ログを構造化して残す。
6. **能動的な解析調査にも識別されにくい秘匿構成** (L4 + L7) を構築する。
7. 上記を JSON Lines のローカルログへ出力し、観測系へ渡せる状態にする。

## 3. ディレクトリ構成

| ディレクトリ | 役割 | 技術 | 優先度 |
|---|---|---|---|
| `internet/AccessPoint/` | AP 制御・AP 分離・DHCP サーバ | Rust | 中 |
| `internet/Station/` | STA 制御・上流接続・フェイルオーバー | Rust | 中 |
| `internet/DomainNetworkService/` | DNS サーバ + DoH/DoT 対策 | Rust | 高 |
| `internet/Proxy/` | **秘匿 proxy (L4 + L7)** | Rust | **最高** |

v0.1 では Proxy は保留だったが、秘匿要求の格上げにより中核组件になった。

## 4. ネットワーク設計

### 4.1 NIC の役割分担

- **eth0**: デバイス一般用途 + 管理 + SSH 専用。上流 DHCP で IP を割り当て (現状 192.168.0.14/24)。
- **wlan0**: サービス用。STA(上流WiFi) + AP(内部WiFi) + フェイルオーバー時の eth0 代替を担保。
- フェイルオーバー: eth0 切断時、wlan0 が管理/SSH を含む全機能を自動カバー。
  手動切替は管理 UI から。

### 4.2 サブネット設計 (確定: 2026/10/07、拡張: 2026/10/10)

上流はテスト用隔離 AP で実測 `192.168.137.0/24` (DHCP のため変動しうる)。
AP 側は上流・eth0 (`192.168.0.0/24`) のいずれとも重ならない独立設計。

| 網 | サブネット | 用途 |
|---|---|---|
| AP インフラ網 | `10.10.10.0/24` | RPI AP I/F `10.10.10.1` (GW / NAT 出口)、内部 DNS `10.10.10.10` (副アドレス) |
| AP インフラ静的 (internal系) | `10.10.10.50`～`10.10.10.99` | `*.internal.nekomakura.space` 用。`admin.internal.nekomakura.space` = `.50` 固定 |
| AP インフラ静的 (無印系) | `10.10.10.100`～`10.10.10.255` | `nekomakura.space` 系ホスト用 |
| AP クライアント網 | `10.10.100.0/24` | ユーザー端末用 (DHCP 配分)。RPi が `10.10.100.1` で GW 兼務 (ap0 副アドレス) |

`10.10.10.0/24` を選んだ理由: 内部 DNS `10.10.10.10` が自然にサブネット内に含まれ、
NAT / DNAT が非対称にならない。
クライアント網を分離した理由 (2026/10/10): 静的ホスト域 (.50-.255) と DHCP 域の衝突回避。

### 4.3 同一サブネットで分離できない理由

上流 LAN に開発PCが `192.168.0.50` にある場合、AP 網も `192.168.0.0/24` だと:

1. AP クライアントが DHCP で `192.168.0.50` を lease される (仕様範囲 `.10`～`.255` なら必ず衝突)
2. クライアントは `8.8.0.8` へアクセス時、RPI が NAT して転送 → 一応動作
3. AP クライアントが上流の何かへアクセスすると、RPI が `192.168.0.0/24` を eth0 側で route し**上流 LAN に leak** する
4. nftables で AP→上流を DROP すれば塞げる
5. **しかし上流 LAN から `192.168.0.50` への返信は上流ルータが実デバイス (開発PC) に届く** → AP クライアントに返らない

5 は firewall rule では直せない。アドレスの一意性が崩れるため。
`ip rule` / VRF / policy routing を使っても、**1つのアドレスを2つの意味にはできない**。

なお `eth0` と `wlan0-STA` は同じ `192.168.0.0/24` で問題ない。
両方とも**同一の物理 L2** (同じ上流LAN) に属するため、metric で経路を選ぶだけでよい。
問題は AP だけ。AP は独立した broadcast domain を持つため、前提が異なる。

## 5. 秘匿設計 (v0.2 で追加・最高優先度)

### 5.1  要求水準

**能動的な解析調査にも識別されにくい** ことを目標とする (ユーザー確定)。

### 5.2 検知手法と対策の対応

| 層 | 検知手法 | 対策 | 復号要否 |
|---|---|---|---|
| L3/L4 | p0f (TTL / window size / MSS / option 順序) | TCP 接続の再確立 | 不要 |
| L7 TLS | JA3 / JA4 (ClientHello ハッシュ) | TLS 終端 + 再暗号化 | **必要** |

### 5.3 L4 対策 (TCP 再確立)

AP クライアントの TCP 接続を Proxy が終端し、上流へ新たに TCP 接続を張り直す。
ペイロードはそのまま透過する (復号しない)。

正規化対象:
- TTL (全出力で固定値)
- TCP initial window size
- MSS (Maximum Segment Size)
- TCP option の順序と構成
- timestamp 挙動
- packet size 分布

効果: **p0f は完全に無効化**。クライアントの証明書も cert pinning も無関係。
コスト: 実装量中。CA 配布不要。アプリ非対応リスクなし。

### 5.4 L7 対策 (TLS 終端)

Proxy が自有 CA で TLS を終端し、上流へ独自 fingerprint で再接続する。

- ClientHello を書き換えて JA3/JA4 を単一値に固定
- cipher suite 順序・拡張の順序・GREASE・padding を正規化

**代償 (明示的に受け入れる)**:
- **証明書 pinning しているアプリは接続不可** (pinning を潰す)
- CPU 負荷が高い (RPi4 で数十〜数百 Mbps が限界)
- CA 証明書の配布・管理機構が別途必要 (AP クライアントへ自動配布)

**IoT 方針 (確定: 2026/10/07)**: AP に載せる IoT は ESP32 系 (S3/C6) がメイン。
ESP32 (ESP-IDF + mbedTLS) は既定の `esp_crt_bundle` (ROM 内 Readonly の Mozilla CA 群) を
使うと自有 CA を追加できず L7 終端で handshake 失敗するが、
**firmware 側を変更して全端末を L7 対応にする** (ユーザー確定)。
具体的には `mbedtls_x509_crt_parse_file` 等で自有 CA をロードするか、
`CONFIG_MBEDTLS_CUSTOM_CERTIFICATE_BUNDLE` で独自バンドルに差し替える。
AWS IoT / Azure IoT 系の cert pinning を使う構成は pinning 解除が別途必要。

### 5.5 既に成立している防御

- **DNS 全集約**: 全クライアントが `10.10.10.10` を通る → 上流には 1 つのクエリ発信元しか見えない
- **DoH / DoT 阻止**: browser の DoH バイパスも塞ぐ
- **IPv6 ブロック**: prefix delegation 経路を断つ

### 5.6 残る漏えい (正直な評価)

- **TLS 終端の_cpu 特性**: TLS library の実装依存の挙動 (record sizing、handshake timing) は完全には隠せない
- **packet timing**:  要求遅延servicesの inter-arrival パターンは統計的に識別可能
- **帯域・ 접속パターン**: 複数端末の行動 diversity は完全には隠せない
- **完全不可区別化は達成できない**: 「能動的な解析調査に識別されにくい」の水準は達成可能だが、絶対の保証はない

## 6. 技術選定

| 項目 | 選択 | 根拠 |
|---|---|---|
| 実装言語 | Rust (全コンポーネント) | MEMORY 技術スタック + spec-dns「言語はRust」 |
| AP 制御 | hostapd | AP モード提供の事実上の標準 |
| STA 制御 | wpa_supplicant | STA 接続の事実上の標準 |
| 無線ツール | iw / rfkill | チャネル・regdomain・block 制御 |
| NW 管理系 | **NetworkManager を主系** | 実測で active/enabled |
| ファイヤウォール | nft (nftables) | iptables は nf_tables backend |
| DHCP | 自作 (dnsmasq は使わない) | handoff-wifi 確定 |
| DNS | 自作 Rust | spec-dns 確定 |
| DoH/DoT 対策 | DomainNetworkService 内の Rust モジュール + nft ルール | ユーザー確定 |
| 秘匿 proxy | **Proxy/ (Rust) - L4 TCP 再確立 + L7 TLS 終端** | v0.2 追加・ユーザー確定 |

### 6.1 外部バイナリ許可台帳 (追記済)

| 名称 | 用途 | 許可日 |
|---|---|---|
| wpa_supplicant | STA 接続制御 | 2026/10/06 |
| hostapd | AP モード提供 | 2026/10/06 |
| iw | チャネル・regdomain 制御 | 2026/10/06 |
| rfkill | 無線 block 制御 | 2026/10/06 |

### 6.2 接続情報 (ユーザー提供・要管理)

SSID は開く AP・上流 AP ともユーザーから受領済み。passphrase 等の資格情報は
**平文で保存しない** (AGENTS.md 制約2)。設定ファイルからは secret store /
環境変数参照とし、リポジトリにコミットしない。

| 項目 | 値 |
|---|---|
| 開く AP (SSID) | ユーザー指定 (管理外で保持) |
| 上流 AP (SSID) | ユーザー指定 (管理外で保持) |
| 上流サブネット | `192.168.0.0/24` |

上流 AP は scan で確認済 (ch5, WPA2-CCMP/PSK)。

**sudo 許可範囲 (ユーザー指定)**: AP 関連の操作のみ。それ以外の使用は事前に申請すること。

## 7. 実機調査記録 (2026/10/06 read-only)

### 7.1 ハードウェア / OS

- kernel: `6.8.0-1065-raspi` aarch64
- OS: Ubuntu 24.04.5 LTS
- WiFi: `brcmfmac` + `brcmfmac_wcc`, BCM4345/6, FWID 01-996384e2
- Bluetooth: `hci_uart` + `btbcm`/`btrtl`/`btintel`/`btqca` ロード済み。
  `bluetooth.service` active/enabled。hci0 は UART 接続で正常
  (HCI/LMP 5.0、`<LE support>` 有り → Classic BT + BLE ともに使用可)。
  ツールは bluetoothctl / hciconfig / btmgmt が存在
- Ethernet: `bcmgenet` (Broadcom GENET v5、組込みドライバ)。
  1000Mb/s Full duplex、auto-neg on、link yes
- regdom: JP (cmdline で `cfg80211.ieee80211_regdom=JP` 指定済)
- memory: 3784 MB / disk: 18G avail (hostapd 導入後は 17G free)

### 7.2 ネットワーク状態

```
eth0   UP     192.168.0.14/24  (routable, default via 192.168.0.1 metric 100)
       + inet6 2402:6b00:dd46:5600:9afe:54ff:fe37:d61/64  (global!)
wlan0  DOWN   (NO-CARRIER)
```

- `ip_forward = 0` / `disable_ipv6 = 0` (要変更)
- `iptables v1.8.10 (nf_tables)` / `nft` / `ip6tables` 有り
- `systemd-resolved` active
- `NetworkManager` active/enabled (eth0 = `netplan-eth0`)
- `systemd-networkd` inactive/disabled ← AGENTS.md/MEMORY.md の記載と差異

**eth0 に global IPv6 が存在する点に注意** (秘匿上は塞ぐべき大口)。

### 7.3 導入済みパッケージ

- `wpasupplicant` 2:2.10 (active)
- `wireless-tools` 30~pre9
- `dnsmasq-base` 2.91 のみ (daemon なし)
- `hostapd` **無し**
- `iw` **無し**

### 7.4 上流 WiFi scan 結果

ch2 / ch4 (Buffalo-2G-8DD0 ×2) / ch5 (ctc-2g-k6vmvd, **Nyan-host**) / ch11 ×2 / ch36 / ch104 ×3

### 7.5 AGENTS.md/MEMORY.md との差異

| 記述 | 実測 |
|---|---|
| netplan + systemd-networkd | NetworkManager active/enabled、networkd inactive/disabled |
| hostapd/dnsmasq/NM/`iw` 未導入 | NM は active。hostapd / `iw` / dnsmasq-daemon は未導入 |

## 8. Phase 分割

### Phase 0: 計画確定 (完了)

- [x] 引き継ぎ資料精読
- [x] ユーザー確認 (仕様矛盾/バイナリ/ディレクトリ/NW主系/DNS責務/サブネット/フェイルオーバー/秘匿水準/秘匿実装案/APサブネット/IoT方針)
- [x] 実機 read-only 調査
- [x] PLAN.md v0.3 作成
- [x] 許可バイナリ台帳への追記

### Phase 1: 基盤導入と実測

- [x] hostapd を apt で導入 (2026/10/07: 2:2.10-21ubuntu0.4。sudo は AP 関連のみ許可済み。
  `iw` 6.7 / rfkill / nftables 1.0.9 / wpasupplicant は導入済みを確認。
  brcmfmac43455 firmware は RPi4 用が存在しロード済みのためドライバ導入は不要)
- [x] 上流 STA 接続を確立して上流サブネットを実測 (2026/10/07 完了。詳細は `internet/Station/PLAN.md`)。
  実測: 上流 192.168.137.0/24 (申告と異なる。DHCP のため変動しうる)、wlan0 .124、GW .1、
  信号 -46dBm/ch11。eth0 の default route (metric 100) を維持し、wlan0 は待機系 (metric 20600)
- [x] AP 網 `10.10.10.0/24` の到達性確認 → 設計上は確定。実機割当は Phase 2 で実施
- [x] CA 配布機構の設計 (2026/10/07: `internet/Proxy/CA-DESIGN.md` v0.1 を作成。
  単層 CA・手動配布先行・自動配布は承認後。承認フロー自体は未決事項4として残る)
- [x] ESP32 向け CA ロード手順の文書化 (2026/10/07: `internet/Proxy/ESP32-CA.md` v0.1 を作成。
  独自バンドル差し替えを推奨、pinning・OTA の注意つき)
- 成果物: `internet/Station/PLAN.md` に実測値を反映 (2026/10/07 作成済み)

### Phase 2: AP Bringing-up

- [x] hostapd 設定を生成 (2026/10/08: ap0用、ch11、WPA2-PSK。`/etc/hostapd/hostapd.conf` root 600。
  passphrase は平文保存せず stdin staging 経由)
- [x] AP モード起動を検証 (2026/10/08: ap0 AP-ENABLED、`hostapd_cli status` state=ENABLED。
  詳細は `internet/AccessPoint/PLAN.md`)。起動直後のチャネル確認が必要 (初回は phy 残留で ch5 になった)
- [ ] STA 接続状態を維持したままの同時稼働検証 (上流テスト AP が停止中のため待機。autoconnect 設定済み)
- [ ] 同一チャネル追従ロジックの実装 (STA チャネル監視 + hostapd 再起動)
- [x] 同一チャネル追従ロジック (2026/10/09: `/usr/local/sbin/alice-ch-follow.sh` を設置。
  STA チャネルを検出して CSA (`chan_switch`) で AP を追従、再起動なし。STA 不在時の dry-run 確認済み。
  自動化は Phase 9)
- [x] クライアント端末からの手動接続テスト (2026/10/09: iPhone 16/iOS 18 で成功。L2+L3確認済み)
- 成果物: AP 起動可能 (達成)。手動接続テスト成功 (達成)。

### Phase 3: NAT masquerade + AP 分離

- [x] `ip_forward=1` を sysctl で有効化 (2026/10/09。即時 + `/etc/sysctl.d/99-alice-ap.conf` で永続化)
- [x] nftables NAT table を発行 (2026/10/09: `table inet alice`。`/etc/alice-nftables.nft` に保存。
  forward は established + ap0→wlan0 のみ許可・他は drop。postrouting で oifname wlan0 に masquerade)
- [x] AP 分離 (2026/10/09: hostapd `ap_isolate=1` を live set + conf に反映。2端末での実証は残件)
- [x] IPv6 のブロック (2026/10/09: ap0/wlan0 で disable_ipv6=1 + forward で v6 drop。
  eth0 の global IPv6 は管理経路のため残す (2026/10/10 ユーザー確定))
- [ ] E2E 検証: AP 内端末からインターネットへ出られること (上流 STA 復帰後に実施)
- 成果物: 途中。ルール基盤は構築済み、疎通検証は上流待ち。

### Phase 4: 自作 DHCP サーバ (AccessPoint/)

- DHCP DISCOVER/OFFER/REQUEST/ACK の実装 (UDP 67/68)
- IP プール管理、MAC→IP 固定テーブル
- リース管理とログ出力 (JSON Lines)
- 成果物: AP 内端末が DHCP で IP を取得できる。

### Phase 5: 自作 DNS サーバ (DomainNetworkService/)

- [x] DNS パース / 応答の基盤 (2026/10/10 m1: UDP パース + static stub + test 5/5 + live query 確認。
  詳細は `internet/DomainNetworkService/PLAN.md`)
- [x] 内部権威の基盤 (2026/10/10 m2: `internal.nekomakura.space` ゾーン、admin → 10.10.10.50、
  test 9/9 + live query 確認。アドレス計画はユーザー確定済み)
- [ ] 内部権威の残りホスト (出現時に追加)
- [x] 転送 (2026/10/10 m3: 1.1.1.1 → 1.0.0.1 の優先度順、5秒タイムアウト、全滅時は SERVFAIL。
  test 7/7 + live query で実応答中継を確認)
- [ ] SVCB/HTTPS レコード除去 (ECH 潰し)
- [ ] cache (L0 メモリ 8MB / L1 ストレージ 512MB)
- [ ] PTR 内部拒否 / IPv6 一律ブロック
- [ ] TCP 53 対応
- 成果物: 途中。m1 完了。

### Phase 6: DoH/DoT 対策 + 53 番強制 DNAT

- nftables: 53 番 (TCP/UDP) の DNAT → 10.10.10.10
- nftables: 外向き TCP 853 (DoT) DROP
- nftables: 既知 DoH IP 宛 443 DROP、既知 DoH ホスト名へ SNI 検査
- canary NXDOMAIN による検出
- 成果物: AP 内から DoH/DoT が使えない。試行がログに残る。

### Phase 7: 秘匿 proxy L4 (TCP 再確立)

- AP クライアント TCP 接続の終端
- 正規化 (TTL / window / MSS / option 順序 / packet size)
- 上流への再接続
- 成果物: p0f で AP クライアントの OS/端末が識別されない。

### Phase 8: 秘匿 proxy L7 (TLS 終端)

- 自有 CA の発行と配布機構
- TLS 終端 + 上流への再接続
- ClientHello 正規化 (JA3/JA4 を単一値に固定)
- 成果物: JA3/JA4 で端末が識別されない。

### Phase 9: フェイルオーバー + 観測

- eth0 切断検知 → wlan0 が管理/SSH 职能を自動引継ぐ
- 管理 UI からの手動切替 API
- JSON Lines ログの出力先整備
- 成果物: フェイルオーバー動作確認。ログが観測系に渡せる。

## 9. 未決事項 (要ユーザー確認)

1. ~~**AP 網サブネットの最終確定**~~ — **確定済み (2026/10/07)**: `10.10.10.0/24` を採用。
2. ~~**AP に IoT 端末を載せるか**~~ — **確定済み (2026/10/07)**: ESP32 系 (S3/C6) がメイン。
   **firmware 変更で全端末を L7 対応**にする。選択的 L7・MAC 振り分けは不採用。
3. ~~**hostapd / `iw` の apt 導入**~~ — **導入済み (2026/10/07)**: hostapd 2:2.10-21ubuntu0.4 を新規導入。
   `iw` 6.7 は導入済みを確認。
4. ~~**CA 配布の承認フロー**~~ — **確定済み (2026/10/10)**: 自動配布してよい。pinning を潰すことを許容する。
   設計は `internet/Proxy/CA-DESIGN.md` (手動配布先行・自動配布は承認後)。
5. ~~**CPU 許容度**~~ — **確定済み (2026/10/10)**: 速度低下を許容する (RPi4 で数十〜数百 Mbps が限界)。
6. ~~**Proxy ディレクトリ**~~ — v0.2 で中核组件に格上げ済み。README 更新済み。

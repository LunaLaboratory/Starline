# internet/PLAN.md — LAN(STA+AP) と DNS 実装計画

v0.1 / 2026/10/06/(utc)/02/00/00 / tsukuyomi(v1)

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
6. 上記を JSON Lines のローカルログへ出力し、観測系へ渡せる状態にする。

## 3. ディレクトリ構成 (確定)

既存4ディレクトリを尊重する。spec-overview.md の `internet/dns/` 記載は本計画に置き換わる。

| ディレクトリ | 役割 | 技術 |
|---|---|---|
| `internet/AccessPoint/` | AP 制御・AP 分離・DHCP サーバ | Rust |
| `internet/Station/` | STA 制御・上流接続・フェイルオーバー | Rust |
| `internet/DomainNetworkService/` | DNS サーバ + DoH/DoT 対策 | Rust |
| `internet/Proxy/` | 秘匿用独自暗号 channel (RPI→開発PC) | 保留 (未着手) |

NW 制御 (hostapd / wpa_supplicant / nftables ルール生成) は AccessPoint / Station から発行し、
実際に青年 exe を起動するのは NetworkManager 経由 or 直接起動のいずれか (Phase 1 で確定)。

## 4. ネットワーク設計 (確定)

### 4.1 NIC の役割分担

- **eth0**: デバイス一般用途 + 管理 + SSH 専用。上流 DHCP で IP を割り当て (現状 192.168.0.14/24)。
- **wlan0**: サービス用。STA(上流WiFi) + AP(内部WiFi) + フェイルオーバー時の eth0 代替を担保。
- フェイルオーバー: eth0 切断時、wlan0 が管理/SSH を含む全機能を自動カバー。
  手動切替は管理 UI から。優先度制御は networkd の `RequiredForOnline` /
  NM の `connection.autoconnect-priority` 等の优先级、以及 自前監視zos 判断する。

### 4.2 サブネット設計

上流サブネットは動的 (DHCP) なので、AP 網は上流に依存しない独立サブネットとする。

| 網 | サブネット | 備考 |
|---|---|---|
| AP 網 (内部) | `192.168.0.0/24` | RPI が AP I/F に割り当てる |
| DHCP 配分 (一般) | `192.168.0.10` ～ `192.168.0.255` | spec 原本どおり。`.1-.9` は保留/ reserved |
| 内部 DNS | `10.10.10.10` | AP I/F の副アドレスとして RPI に割当。到達は NAT/routing 経由 |
| 上流 (STA) | DHCP による動的 | 実測 192.168.0.0/24 の可能性あり。衝突回避は routing 規則で担保 |

**未解決リスク**: 上流が `192.168.0.0/24` の場合、AP 網と同一サブネット番号になる。
kernel は eth0 と wlan0-AP の両方で同一 prefix を持ち区別できない。Phase 1 で実測し、
必要なら AP 網を別 prefix (例 `192.168.100.0/24`) に変更する (要ユーザー再確認)。

## 5. 技術選定 (確定)

| 項目 | 選択 | 根拠 |
|---|---|---|
| 実装言語 | Rust (全コンポーネント) | MEMORY 技術スタック + spec-dns「言語はRust」 |
| AP 制御 | hostapd | AP モード提供の事実上の標準 |
| STA 制御 | wpa_supplicant | STA 接続の事実上の標準 |
| 無線ツール | iw / rfkill | チャネル・.regdomain・block 制御 |
| NW 管理系 | **NetworkManager を主系** | 実測で active/enabled。eth0 接続 (netplan-eth0) を壊さずに済む |
| ファイヤウォール | nft (nftables) | iptables は nf_tables backend。nft を natives に使う |
| DHCP | 自作 (dnsmasq は使わない) | handoff-wifi 確定。DNS は自作 Rust に一本化 |
| DNS | 自作 Rust | spec-dns 確定 |
| DoH/DoT 対策 | DomainNetworkService 内の Rust モジュール + nft ルール | ユーザー確定 (1コンポーネント) |

### 5.1 外部バイナリ許可台帳への追記 (確定)

allowed-binaries.md に以下を追記してよい。用户确认济。

| 名称 | 用途 | 許可日 |
|---|---|---|
| wpa_supplicant | STA 接続 | 2026/10/06 |
| hostapd | AP モード提供 | 2026/10/06 |
| iw / rfkill | チャネル・regdomain・block 制御 | 2026/10/06 |

## 6. 実機調査記録 (2026/10/06 read-only)

### 6.1 ハードウェア / OS

- kernel: `6.8.0-1065-raspi` aarch64
- OS: Ubuntu 24.04.5 LTS
- WiFi: `brcmfmac` + `brcmfmac_wcc`, BCM4345/6, FWID 01-996384e2
- regdom: JP (cmdline で `cfg80211.ieee80211_regdom=JP` 指定済)
- memory: 3784 MB / disk: 18G avail

### 6.2 ネットワーク状態

```
eth0   UP     192.168.0.14/24  (routable, default via 192.168.0.1 metric 100)
wlan0  DOWN   (NO-CARRIER)
```

- `ip_forward = 0` / `disable_ipv6 = 0` (要変更)
- `iptables v1.8.10 (nf_tables)` / `nft` / `ip6tables` 有り
- `systemd-resolved` active (DNS 192.168.0.1 + IPv6)
- `NetworkManager` active/enabled (eth0 = `netplan-eth0`)
- `systemd-networkd` inactive/disabled ← AGENTS.md/MEMORY.md の記載と差異。NM を主系に確定済み。

### 6.3 導入済みパッケージ

- `wpasupplicant` 2:2.10 (active)
- `wireless-tools` 30~pre9 (iwconfig / iwlist)
- `dnsmasq-base` 2.91 のみ (daemon なし → 自作 DHCP の障害なし)
- `hostapd` **無し**
- `iw` **無し** (wireless-tools は別 pkg)

### 6.4 上流 WiFi scan 結果

wlan0 scan で 6 SSID 検出 (ch2 / ch4 / ch5 / ch11 / ch11 / ch104)。
上流接続先の SSID は未確定 (Phase 1 でユーザーに確認)。

### 6.5 AGENTS.md/MEMORY.md との差異

| 記述 | 実測 |
|---|---|
| netplan + systemd-networkd | NetworkManager active/enabled、networkd inactive/disabled |
| hostapd/dnsmasq/NM/`iw` 未導入 | NM は active。hostapd / `iw` / dnsmasq-daemon は未導入 (dnsmasq-base のみ) |

## 7. Phase 分割

### Phase 0: 計画確定 (本ターン)

- [x] 引き継ぎ資料精読
- [x] ユーザー確認 4 項目 + 追加確認 (NW 主系 / DNS 責務 / サブネット / フェイルオーバー)
- [x] 実機 read-only 調査
- [x] PLAN.md v0.1 作成
- [ ] 許可バイナリ台帳への追記 (hostapd / iw / rfkill)

### Phase 1: 基盤導入と実測 (NW 変更なし)

- hostapd / `iw` / rfkill を apt で導入 (allowed-binaries 台帳に追記済を前提)
- 上流 STA 接続を確立し、上流サブネットを実測
- AP 網サブネットの最終確定 (上流と衝突しないこと)
- regdom / channel 設計 (STA と AP の同一チャネル制約)
- 成果物: `internet/Station/PLAN.md` に実測値を反映

### Phase 2: AP Bringing-up (wlan0 AP モード)

- hostapd 設定 (SSID / channel / WPA2-PSK) を AccessPoint/ に生成
- STA 接続状態を維持したまま AP モード起動を検証
- ch 追従ロジックの実装と検証
- 成果物: AP 起動可能。手動接続テスト成功。

### Phase 3: NAT masquerade + AP 分離

- `ip_forward=1` を sysctl で有効化 (systemd  unidad)
- nftables NAT table (masquerade) を Station/ から発行
- AP 分離 (AP 内端末間の通信遮断) の nft rule
- 成果物: AP 内端末からインターネットへ出られる。上流からは 1 台に見える。

### Phase 4: 自作 DHCP サーバ (AccessPoint/)

- DHCP DISCOVER/OFFER/REQUEST/ACK の実装 (UDP 67/68)
- IP プール管理 (192.168.0.10～.255)、MAC→IP 固定テーブル
- リース管理とログ出力 (JSON Lines)
- 成果物: AP 内端末が DHCP で IP を取得できる。

### Phase 5: 自作 DNS サーバ (DomainNetworkService/)

- DNS パース / 応答の基盤 (UDP + TCP 53)
- 内部権威 (登録ドメイン nekomakura.space → 内部 IP)
- 転送 (未登録 → 1.1.1.1、優先度順フォールバック)
- SVCB/HTTPS レコード除去 (ECH 潰し)
- cache (L0 メモリ 8MB / L1 ストレージ 512MB)
- PTR 内部拒否 / IPv6 一律ブロック
- 成果物: AP 内端末から名前解決できる。

### Phase 6: DoH/DoT 対策 + 53 番強制 DNAT

- nftables: 53 番 (TCP/UDP) の DNAT → 10.10.10.10
- nftables: 外向き TCP 853 (DoT) DROP
- nftables: 既知 DoH IP リスト (443 DROP)、SNI 検査
- canary NXDOMAIN による検出
- 成果物: AP 内から DoH/DoT が使えない。試行がログに残る。

### Phase 7: フェイルオーバー + 観測

- eth0 切断検知 → wlan0 が管理/SSH 职能を自動引継ぐ
- 管理 UI からの手動切替 API (management/ 連携)
- JSON Lines ログの出力先整備と observability 仕様合わせ
- 成果物: フェイルオーバー動作確認。ログが観測系に渡せる。

## 8. 未決事項 (要ユーザー確認)

1. **上流 STA 接続先の SSID / passphrase** — 未提示。
2. **AP 網サブネットの最終確定** — 上流が 192.168.0.0/24 の場合、AP 網と重複。実測後に再確認。
3. **hostapd / `iw` の apt 導入** — sudo + NW 変更を伴うため、実行時に事前確認。
4. **10.10.10.10 の配置** — AP 網 (192.168.0.0/24) と別サブネットのため、DNS IP への routing 設計を Phase 1 で詰める。
5. **Proxy ディレクトリ** — 秘匿 channel は保留。着手せず。

## 9. 運用ルール

- 1 ターン 1 commit 以上。自分の領域 (internet/ + agents/docs/ + MEMORY/CHANGELOG) のみ git add。
- sudo 実行前に対象・理由・影響を agents/docs/cmdlog.md へ記録。
- NW 切断・再起動・認証基盤の操作は事前確認。実機 NW 変更は SSH 断の恐れがあるため特に慎重に。
- ミスは報告 → 指示待ち → 復旧。
- ログ出力前に check-encoding.py で文字化け確認。

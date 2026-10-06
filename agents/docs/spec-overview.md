# spec-overview: システム全体構成

関連: **spec-decisions.md (決定済の集約・最優先)** / spec-open.md (未決定) / research-notes.md (技術調査) / spec-os.md (ユーザーOS・計画中) / spec-network.md / spec-dns.md / spec-web.md / spec-auth.md / spec-observability.md / allowed-binaries.md

## 系分担

| 系 | 役割 | 技術 | 配置 |
|---|---|---|---|
| GPIO | 低レイヤーIO・高速応答 | C++(libgpiod) | ports/gpio/ |
| LAN | AP提供・STA上流・DHCP(自作)・NAT | hostapd/wpa_supplicant/iw(例外許可)+自作 | internet/ |
| DNS | 内部権威+転送・強制仲介・cache | Rust(自作) | internet/ (DomainNetworkService) |
| WEB | 公開系 | React TSX+Next.js+Tailwind+Node.js | web/ |
| news | 静的系 | Astro+React | news/ |
| API | 高性能処理 | Rust | 各系内 |
| プロキシ | 秘匿用独自暗号channel (方向: RPI→開発PC) | 未定 | 保留 |
| 管理 | 統括・UI・storage API・監視UI(/management/webui) | TS(Node.js) | management/ |
| 認証 | 統合アカウント | TS(Node.js) | sign/ (保留) |
| 共有メモリ | プロセス間共有 | Rust(expressway supervisor + napi-rs) | management/expressway/ |
| desktop | Webデスクトップ | 未定 | desktop/ (保留) |

## 通信概要

- AP利用者→LAN→DNS(強制)→各系。管理系が他系の設定・状態を一元操作。
- 内部プロセス間は共有メモリ原則 (expresswayが割当管理)。
- 実機: RPI4 4GB / Ubuntu 24.04.5 aarch64 / alice-server / 192.168.0.14。

## 決定済み/未決定の参照先

- 決定済み要件の集約: agents/docs/spec-decisions.md (最優先)
- 未決定清单: agents/docs/spec-open.md

## 開発順序

1. 土台 2. LAN 3. DNS 4. sign 5. expressway 6. management・storage 7. web・news 8. Tunnel配線

注: LAN技術(hostapd/wpa_supplicant/netplan)は計画。実機未導入。web/・news/は未作成。internet/配下の詳細配置は担当分担と調整中。ログ・監視はspec-observability.md参照。未決定はspec-open.md参照。

# allowed-binaries

外部バイナリ・外部依存の例外許可台帳。追記のみ。利用前にここへ記録すること。

## バイナリ

| 名称 | 用途 | 許可日 | 備考 |
|---|---|---|---|
| cloudflare/cloudflared | Cloudflare Tunnel (内外ページ公開) | 2026/10/05/(utc)/04/05/00 | 公開対象はなし、順次追加 |
| hostapd / wpa_supplicant / iw | WiFi STA+AP (LAN系) | 2026/10/06/(utc)/00/20/00 | 自作とバランスを取る前提での例外。must-useはap0仮想インターフェース方式 |

## ライブラリ・bindings

| 名称 | 用途 | 許可日 | 備考 |
|---|---|---|---|
| napi-rs (N-API addon) | expresswayの共有メモリをNode.js/TSから参照 | 2026/10/06/(utc)/00/20/00 | 主経路。fallbackはUnix socket |
| wpa_supplicant | STA (上流WiFi) 接続制御 | 2026/10/06/(utc)/02/05/00 | 実機に導入済 (2:2.10)。internet/Station が使用 |
| hostapd | AP (内部WiFi) モード提供 | 2026/10/06/(utc)/02/05/00 | 2026/10/07 実機導入済み (2:2.10-21ubuntu0.4)。service は masked/inactive |
| iw | チャネル・regdomain・無線状態制御 | 2026/10/06/(utc)/02/05/00 | 実機導入済み (6.7。haruのバッチで導入)。wireless-tools とは別 pkg |
| rfkill | 無線 soft/hard block 制御 | 2026/10/06/(utc)/02/05/00 | 実機 rfkill コマンドは既に使える |

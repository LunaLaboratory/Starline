# spec-decisions: 決定済み事項の集約

本ファイルは確定した要件の唯一の集約先。各系の詳細specと重複する場合は本ファイルを優先する。

## 全体

- 技術スタック: 低レイヤーIO・高速応答=C++ (ports/gpio)、サーバー内部高性能=Rust、メイン管理系=TS(Node.js)
- Go並列処理は保留。負荷 Characteristics が確定し必要と判断した場合のみ導入 (research-notes.md 参照)
- 方針: ゆっくり進める。外部システムを利用できるものは利用、自作が必要な箇所のみ自作。バランスを取る
- 外部バイナリ・依存は許可制 (agents/docs/allowed-binaries.md)。許可済: cloudflared、hostapd/wpa_supplicant/iw、napi-rs
- 実機: RPi4 4GB / Ubuntu 24.04.5 aarch64 / alice-server / 192.168.0.14 / tester(sudo可・pw必須)

## ネットワーク

- RPi4単一無線でSTA(上流WiFi)+AP同時。同一チャネル制約・速度半減を許容
- AP網は 10.10.10.0/24 (Kernel制約のため変更。旧192.168系は廃止)。RPI AP I/F=10.10.10.1、DNS=10.10.10.10副アドレス、DHCP=10.10.10.100～.254
- AP分離。AP内→上流インターネットは許可。上流からはAP配下がRPI1台に見える(NAT masquerade)
- AP隔離は最強レベル: AP内端末どうしの通信も遮断。AP→10.10.10.10 のみ例外許可
- EthernetはAP/STA不使用。管理・SSH専用の直結分離
- LAN系WiFi制御は hostapd/wpa_supplicant/iw の例外許可 (自作とのバランス)。DHCPとDNSは自作
- DHCPは自作。一般 192.168.0.10～192.168.255.255、それ以外は空白か予約済み
- 内外同名ドメイン nekomakura.space。表示内容は内外で差異(スプリット運用)
- Cloudflare Tunnel組込。公開対象は当面なし、順次追加
- プロキシはnginx系でなく秘匿用独自暗号channel (方向: RPI→開発PC)。保留

## DNS

- 自作・Rust。内部DNS IPは10.10.10.10(AP網から本IPのみ例外到達)
- 内部ローカルDNS+NS。AP端末は必ず本DNS経由(53番リダイレクト)
- 内部登録ドメイン優先。未登録は1.1.1.1へ直接問合せ
- 1.1.1.1不達時は登録済み他DNSへ優先度順。なければ内部専用エラー頁・文言へフォールバック
- IPv6一律ブロック。DNSSEC自前検証。PTRは内部拒否(権限付き許可は保留)
- DoH対策(多層): 53 DNAT / DoT 853 DROP / 既知DoHのIP+SNIブロック(リスト定期更新) / SVCB除去によるECH潰し / canary `use-application-dns.net` にNXDOMAIN / 853・DoH宛試行をログ化
- UX影響: 既定利用者は無警告で内部DNSへ。手動DoH設定者(ブラウザ・AndroidプライベートDNS)は通信不可になるため案内が必要
- cache階層(計画のみ): L0=8MBメモリ / L1=512MBストレージ / L2=4GB。メッシュNWで保管し一時cacheを長期管理・共有
- 永続cacheの自動更新: 週2回。DNSログのアクセス統計(週次更新)から自動推定して永続登録・登録解除

## 認証・共有メモリ

- sign/ は統合アカウント認証(TS)。当面保留
- OAuthは保留。当面は共有メモリでユーザーDBを共有
- expressway (management/expressway/) がsupervisorとして共有メモリ領域を管理。利用アプリが事前申請し、占有領域・共有領域・通知送受信領域を確保。確保後はアプリ同士が直接通信
- Node.jsからはRust製自作コネクタ(napi-rs/N-API addon、例外許可)経由で共有メモリへアクセス。fallbackはUnix socket

## Web

- 公開系: React TSX + Next.js + Tailwind + Node.js → web/
- 静的系(news等): Astro + React → news/
- 管理UI: /management、監視閲覧UI: /management/webui (management/)
- /storage: API提供型クラウドドライブ。直結ストレージ、保存先 /storage/storage/v1/closed/[username]/、quotaは保存容量5GB/ユーザー・月間転送量5GB。将来的に移行の可能性あり

## ログ・監視

- 収集: DNS問合せ(ユーザー情報を可能な限り最大化)、DoH/853試行、DHCPリース、FW/NAT、Web/API/認証、storage転送量、systemd・リソース、Tunnel状態
- 形式: 構造化(JSON Lines)統一。各系がローカル出力→収集系が集約
- 保管: L1領域に3か月。4GB到達で容量警告。3か月以内にL2へ送り出す調整を行いL2はほぼ無限前提
- アラート: 緊急度10段階。全種類の異常発生時に通知。通知内容はログと同じ扱い(別DB)。通知先は保留。実装は記録のみ
- 閲覧UI: /management/webui
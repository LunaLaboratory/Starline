# spec-open: 未決定事項

decision-spec 编写后的待决清单。优先级按影响范围排序。

## A. 阻塞实现(需尽快决定)

1. expresswayの言語binding: Rust製コネクタをNode/Go/C++へどう公開するか。調査済み → research-notes.md 参照。推奨は napi-rs addon (主) + Unix socket (fallback)。要ユーザーの確定
2. GPIO系の要件: 何resco什么をどの速度で駆動するか。未確定のためC++の配置先が未決
3. Go 並列処理系の担当領域: DNSの転送並列か、storage転送か。API系の役割分担が未定義
4. LAN系コンポーネントの線): hostapd + wpa_supplicant + netplan を使うか、自作AwardsAWifi実装か。spec-overviewは hostapd/dnsmasq/netplan を前提にしているが、自作方針との整合が未確認。WiFiは hostapd+ap0 仮想インターフェース方式が標準 (research-notes.md §2)。DHCP自作は確定済

## B. DNS詳細

5. 永続cacheの更新間隔とTTL: 自動更新確認の具体間隔。TTL無視のstale配信は整合性問題
6. 人気ドメイン(永続cache)の選定基準と上限件数・容量
7. DNSSEC検証の trusting anchor 管理と失敗時フォールバック
8. 内部権威のSOA/NS設計と、Cloudflare側(外部)との一貫性の取り方
9. 内部向けCAの運用(TLS終端でmitmする場合の証明書配布方式)
10. 1.1.1.1以外の登録済DNSの優先度リスト

## C. NW詳細

11. AP隔離の強度: ゲスト間通信遮断の要否、APから管理系/API/SSHへの到達可否
12. Ethernetの相手先(開発PC固定か)、IP計画、SSH認証方式(鍵/パスワード)
13. STA接続先の上流AP仕様(SSID・認証方式・チャネル固定の可否)
14. captive portal検出時の挙動

## D. Web・認証

15. signのユーザー属性、認証方式(パスワード/TOTP/メール等)。OAuth保留の代替
16. /managementの認証・認可モデル
17. /storageの転送量計測対象(ingress/egress)と超過時挙動(拒否/通知)
18. 内外スプリットacceptableの判定方式(送信元IPかviewか)とpages差異の具体
19. web/newsのドメイン配分

## E. 非機能(影響大・設計 später)

20. ログ閲覧権限、秘密情報のログマスク方針、起動・更新・バックアップ手順、電源断耐性、監視_DBのOS選定とmigration戦略

## F. 保留(.direction未確定)

21. プロキシ(秘匿channel)のプロトコル選定・鍵交換・同時接続数
22. desktopの内容
23. meshネットワークの具体トポロジ(L2/L3_mesh, 有線/無線, ルーティング方式)
# spec-open: 未決定事項

decision-spec 编写后的待决清单。优先级按影响范围排序。

## A. 阻塞实现(需尽快决定)

1. ~~expresswayの言語binding~~ → **確定: napi-rs/N-API addon (例外許可) + Unix socket fallback**
2. ~~GPIO系のC++配置先~~ → **確定: ports/gpio/**。制御対象GPIOの具体的割当は未確定(要件待ち)
3. Go 並列処理: **保留**。負荷特性が確定して必要性が出た場合のみ導入
4. LAN系コンポーネント: **確定: hostapd/wpa_supplicant/iw を例外許可+自作とのバランス**。DHCP/DNSは自作

## B. DNS詳細

5. 永続cacheの更新頻度: **週2回**で確定。DNSログ統計(週次)から自動登録・登録解除。残る論点は統計の閾値(何回以上アクセスで永続化など)と上限件数・容量
6. 人気ドメインの選定基準は統計自動化で解決。残るは上限件数・容量
7. DNSSEC検証の trusting anchor 管理と失敗時フォールバック
8. 内部権威のSOA/NS設計と、Cloudflare側(外部)との一貫性の取り方
9. 内部向けCAの運用(TLS終端でmitmする場合の証明書配布方式)
10. 1.1.1.1以外の登録済DNSの優先度リスト

## C. NW詳細

11. AP隔離: **最強レベルで確定** (AP内端末どうし遮断、AP→10.10.10.10のみ例外)。残る論点はAPから他サービス(WEB/management/API)への到達を許すか否か
12. Ethernetの相手先(開発PC固定か)、IP計画、SSH認証方式(鍵/パスワード)
13. STA接続先の上流AP仕様(SSID・認証方式・チャネル固定の可否)
14. captive portal検出時の挙動

## D. Web・認証

15. sign: **保留**。ユーザー属性・認証方式は着手時に決定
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
# spec-dns: 自作DNS (Rust)

- 内部DNSのIPは10.10.10.10。AP網からの到達は本IPのみ例外許可。
- IPv6は一律ブロック。DNSSECは自前検証。
- 内部ローカルDNS+NS。AP接続端末は必ず本DNS経由 (53番リダイレクト+DoT/DoH含め全面仲介)。
- 内部登録ドメインは内部DNS優先。未登録は1.1.1.1へ直接問合せ。
- Google等頻繁利用は永続cache、他は一時cache。永続cacheは無アクセスでも一定間隔で自動更新確認。
- 言語はRust。

## DoH対策 (多層)

1. 53番: AP内全端末のTCP/UDP 53を内部DNSへDNAT。
2. DoT: 外向きTCP 853をDROP。
3. 既知DoH: IPブロックリスト(出発点はcurl wiki・NxFilter公開リスト、定期自動更新)宛443をDROP。既知DoHホスト名はSNI検査でDROP。
4. ECH潰し: 内部DNSでSVCB/HTTPSレコードを除去し、ECHブートストラップを不能化。
5. 検出: 853・既知DoH宛試行をログ化し監視へ連携。
6. 残存リスク: 未知DoH+ECH併用は完全阻止不可。許容し検出側で補う。

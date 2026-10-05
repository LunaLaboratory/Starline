# spec-dns: 自作DNS (Rust)

- 内部ローカルDNS+NS。AP接続端末は必ず本DNS経由 (53番リダイレクト+DoT/DoH含め全面仲介)。
- 内部登録ドメインは内部DNS優先。未登録は1.1.1.1へ直接問合せ。
- Google等頻繁利用は永続cache、他は一時cache。永続cacheは無アクセスでも一定間隔で自動更新確認。
- 言語はRust。

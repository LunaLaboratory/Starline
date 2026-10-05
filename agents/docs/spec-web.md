# spec-web: WEB・管理UI・storage

- 公開系: React TSX + Next.js + Tailwind + Node.js → web/
- 静的系(news等): Astro + React → news/
- 管理UI: /management (management/)、監視閲覧UI: /management/webui
- /storage: API提供型クラウドドライブ。直結ストレージ、保存先 /storage/storage/v1/closed/[username]/、quotaは保存容量5GB/ユーザー・月間転送量5GB。将来的に移行の可能性あり。

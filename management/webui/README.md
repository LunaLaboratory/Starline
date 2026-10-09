# alice-webui — 管理コンソール (Next.js)

RPi ルーター/DNS 管理 UI。Milestone 1: 表示のみ (値は `lib/site.ts` の snapshot)。

## 技術

Next.js 14 / React 18 / TypeScript / Tailwind CSS 3 / shadcn-style UI (button/card/badge) / lucide-react。

## コマンド

```powershell
cd management/webui
npm.cmd install
npm.cmd run build   # コンパイル検査
npm.cmd start -- --port 3100
```

## 目視検査手順 (確定フロー)

1. こちら (開発機) で起動し、Playwright でスクリーンショットを撮って目視する。
   ```powershell
   npx.cmd playwright screenshot --viewport-size=1280,900 \
     --wait-for-timeout=2000 http://127.0.0.1:3100/ webui-check.png
   ```
2. 問題なければ RPi に転送する (node_modules/.next 除外、RPi 側で install+build)。
3. RPi で `alice-webui` unit として起動し、`http://192.168.0.14:3100/` で実運用テスト。

## RPi 配置

- 配置先: `/home/tester/alice-webui` (source のみ。node_modules は現地 build)
- 起動: transient unit `alice-webui` (`npm start -- --port 3100`)
- m2 で live 値接続予定 (`/api/status` 経由)。

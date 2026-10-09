import { Card, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { INFRA, SERVICES } from "@/lib/site";
import { Activity, Wifi, Globe, Server, ShieldCheck } from "lucide-react";

const stateLabel = { up: "稼働中", down: "停止中", unknown: "不明" } as const;

export default function Dashboard() {
  return (
    <main className="mx-auto max-w-5xl space-y-6 p-6">
      <header className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold">Alice 管理コンソール</h1>
          <p className="text-sm text-zinc-400">
            RPi ルーター / DNS 管理 UI (Milestone 1: 表示のみ)
          </p>
        </div>
        <Button variant="secondary" size="sm" disabled>
          更新 (m2 で live 化)
        </Button>
      </header>

      <section className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {SERVICES.map((s) => (
          <Card key={s.name}>
            <div className="flex items-center justify-between">
              <CardTitle>{s.name}</CardTitle>
              <Badge variant={s.state}>{stateLabel[s.state]}</Badge>
            </div>
            <p className="mt-2 text-sm text-zinc-300">{s.detail}</p>
          </Card>
        ))}
        <Card>
          <div className="flex items-center justify-between">
            <CardTitle>管理 Web (本UI)</CardTitle>
            <Badge variant="up">稼働中</Badge>
          </div>
          <p className="mt-2 text-sm text-zinc-300">
            Next.js 14 / React 18 / Tailwind
          </p>
        </Card>
      </section>

      <section className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardTitle>ネットワーク構成</CardTitle>
          <dl className="mt-2 space-y-1 text-sm">
            <div className="flex justify-between">
              <dt className="text-zinc-400">AP I/F</dt>
              <dd className="font-mono">{INFRA.apInterface}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-zinc-400">内部 DNS</dt>
              <dd className="font-mono">{INFRA.dns}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-zinc-400">クライアント網</dt>
              <dd className="font-mono">{INFRA.clientSubnet}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-zinc-400">管理名</dt>
              <dd className="font-mono">
                {INFRA.adminName} ({INFRA.adminIp})
              </dd>
            </div>
          </dl>
        </Card>
        <Card>
          <CardTitle>凡例</CardTitle>
          <ul className="mt-2 space-y-2 text-sm text-zinc-300">
            <li className="flex items-center gap-2">
              <Wifi size={16} /> 無線 (AP/STA) の状態
            </li>
            <li className="flex items-center gap-2">
              <Globe size={16} /> DNS・名前解決の状態
            </li>
            <li className="flex items-center gap-2">
              <Server size={16} /> DHCP・サーバ系の状態
            </li>
            <li className="flex items-center gap-2">
              <ShieldCheck size={16} /> NAT・分離の状態
            </li>
            <li className="flex items-center gap-2">
              <Activity size={16} /> m2 で live 値に接続予定
            </li>
          </ul>
        </Card>
      </section>
    </main>
  );
}

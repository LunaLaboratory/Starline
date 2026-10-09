"use client"

import { Badge } from "@/components/ui/badge";
import { Card, CardTitle } from "@/components/ui/card";
import { INFRA, SERVICES } from "@/lib/site";
import { useHash } from "@/components/use-hash";

const stateLabel = { up: "稼働中", down: "停止中", unknown: "不明" } as const;

interface Section {
  title: string;
  body: string;
  extra?: [string, string][];
}

const SECTIONS: Record<string, Section> = {
  "/": {
    title: "概要",
    body: "全サービスの状態 (snapshot。m2 で live 化予定)",
  },
  "/wireless": {
    title: "無線",
    body: "AP + STA の同時運用 (単一無線のため同一チャネル制約あり)",
  },
  "/wireless/ap": {
    title: "AP 状態",
    body: "ap0 / ch11 / WPA2。hostapd AP-ENABLED",
    extra: [["I/F", "10.10.10.1/24"], ["SSID", "beacon 中"]],
  },
  "/wireless/sta": {
    title: "STA 状態",
    body: "wlan0 / 切断中 (テスト AP 停止中)。復帰時は autoconnect",
  },
  "/wireless/channel": {
    title: "チャネル",
    body: "現在 ch11。STA 復帰時は alice-ch-follow.sh で CSA 追従",
  },
  "/dns": {
    title: "DNS",
    body: "alice-dnsd / 10.10.10.10:53。権威 + 転送",
  },
  "/dns/authority": {
    title: "権威ゾーン",
    body: "internal.nekomakura.space。admin → 10.10.10.50",
  },
  "/dns/forward": {
    title: "転送",
    body: "1.1.1.1 → 1.0.0.1 の優先度順。全滅時は SERVFAIL",
  },
  "/dns/cache": {
    title: "キャッシュ",
    body: "m4 で実装予定 (L0 メモリ / L1 ストレージ)",
  },
  "/dhcp": {
    title: "DHCP",
    body: "暫定サーバ (ap-dhcp-test)。Rust 実装は Phase 4",
  },
  "/dhcp/pool": {
    title: "プール",
    body: "10.10.100.100-199 / GW 10.10.100.1 / DNS 10.10.10.10",
  },
  "/dhcp/leases": {
    title: "リース",
    body: "払い出し中: 10.10.100.100 (iPhone 実機テストで確認)",
  },
  "/nat": {
    title: "NAT・Proxy",
    body: "table inet alice。秘匿 proxy は Phase 7/8",
  },
  "/nat/masquerade": {
    title: "masquerade",
    body: "oifname wlan0 に masquerade。forward は ap0→wlan0 のみ許可",
  },
  "/nat/proxy": {
    title: "秘匿 proxy",
    body: "L4 再確立 + L7 終端。CA 設計・ESP32 手順は確定済み",
  },
};

export function HashContent() {
  const hash = useHash();
  if (hash === "/") {
    return (
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {SERVICES.map((s) => (
          <Card key={s.name}>
            <div className="flex items-center justify-between">
              <CardTitle>{s.name}</CardTitle>
              <Badge variant={s.state}>{stateLabel[s.state]}</Badge>
            </div>
            <p className="mt-2 text-sm text-zinc-300">{s.detail}</p>
          </Card>
        ))}
      </div>
    );
  }
  const sec = SECTIONS[hash];
  if (!sec) {
    return (
      <Card>
        <CardTitle>不明なセクション</CardTitle>
        <p className="mt-2 text-sm text-zinc-300">
          ハッシュ `{hash}` に対応する内容がありません。
        </p>
      </Card>
    );
  }
  return (
    <div className="grid gap-4 lg:grid-cols-2">
      <Card>
        <CardTitle>{sec.title}</CardTitle>
        <p className="mt-2 text-sm text-zinc-300">{sec.body}</p>
        {sec.extra ? (
          <dl className="mt-2 space-y-1 text-sm">
            {sec.extra.map(([k, v]) => (
              <div key={k} className="flex justify-between">
                <dt className="text-zinc-400">{k}</dt>
                <dd className="font-mono">{v}</dd>
              </div>
            ))}
          </dl>
        ) : null}
      </Card>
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
        </dl>
      </Card>
    </div>
  );
}

"use client"

import { AppSidebar } from "@/components/app-sidebar"
import { HashContent } from "@/components/hash-content"
import { useHash } from "@/components/use-hash"
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb"
import { Separator } from "@/components/ui/separator"
import {
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
} from "@/components/ui/sidebar"

const TITLES: Record<string, string> = {
  "/": "概要",
  "/wireless": "無線",
  "/wireless/ap": "AP 状態",
  "/wireless/sta": "STA 状態",
  "/wireless/channel": "チャネル",
  "/dns": "DNS",
  "/dns/authority": "権威ゾーン",
  "/dns/forward": "転送",
  "/dns/cache": "キャッシュ",
  "/dhcp": "DHCP",
  "/dhcp/pool": "プール",
  "/dhcp/leases": "リース",
  "/nat": "NAT・Proxy",
  "/nat/masquerade": "masquerade",
  "/nat/proxy": "秘匿 proxy",
}

export default function Page() {
  const hash = useHash()
  const title = TITLES[hash] ?? "不明"
  return (
    <div className="dark">
      <SidebarProvider>
        <AppSidebar />
        <SidebarInset>
          <header className="flex h-16 shrink-0 items-center gap-2">
            <div className="flex items-center gap-2 px-4">
              <SidebarTrigger className="-ml-1" />
              <Separator orientation="vertical" className="mr-2 h-4" />
              <Breadcrumb>
                <BreadcrumbList>
                  <BreadcrumbItem className="hidden md:block">
                    <BreadcrumbLink href="#/">
                      Alice 管理コンソール
                    </BreadcrumbLink>
                  </BreadcrumbItem>
                  <BreadcrumbSeparator className="hidden md:block" />
                  <BreadcrumbItem>
                    <BreadcrumbPage>{title}</BreadcrumbPage>
                  </BreadcrumbItem>
                </BreadcrumbList>
              </Breadcrumb>
            </div>
          </header>
          <div className="flex flex-1 flex-col gap-4 p-4 pt-0">
            <HashContent />
          </div>
        </SidebarInset>
      </SidebarProvider>
    </div>
  )
}

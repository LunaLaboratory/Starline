"use client"

import * as React from "react"
import {
  Command,
  Globe,
  LifeBuoy,
  Radio,
  Send,
  Server,
  Settings2,
  ShieldCheck,
} from "lucide-react"

import { NavMain } from "@/components/nav-main"
import { NavSecondary } from "@/components/nav-secondary"
import { NavUser } from "@/components/nav-user"
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar"

const data = {
  user: {
    name: "admin",
    email: "alice.local",
    avatar: "",
  },
  navMain: [
    {
      title: "無線",
      url: "#/wireless",
      icon: Radio,
      isActive: true,
      items: [
        {
          title: "AP 状態",
          url: "#/wireless/ap",
        },
        {
          title: "STA 状態",
          url: "#/wireless/sta",
        },
        {
          title: "チャネル",
          url: "#/wireless/channel",
        },
      ],
    },
    {
      title: "DNS",
      url: "#/dns",
      icon: Globe,
      items: [
        {
          title: "権威ゾーン",
          url: "#/dns/authority",
        },
        {
          title: "転送",
          url: "#/dns/forward",
        },
        {
          title: "キャッシュ",
          url: "#/dns/cache",
        },
      ],
    },
    {
      title: "DHCP",
      url: "#/dhcp",
      icon: Server,
      items: [
        {
          title: "プール",
          url: "#/dhcp/pool",
        },
        {
          title: "リース",
          url: "#/dhcp/leases",
        },
      ],
    },
    {
      title: "NAT・Proxy",
      url: "#/nat",
      icon: ShieldCheck,
      items: [
        {
          title: "masquerade",
          url: "#/nat/masquerade",
        },
        {
          title: "秘匿 proxy",
          url: "#/nat/proxy",
        },
      ],
    },
  ],
  navSecondary: [
    {
      title: "設定",
      url: "#",
      icon: Settings2,
    },
    {
      title: "サポート",
      url: "#",
      icon: LifeBuoy,
    },
    {
      title: "フィードバック",
      url: "#",
      icon: Send,
    },
  ],
  projects: [],
}
export function AppSidebar({ ...props }: React.ComponentProps<typeof Sidebar>) {
  return (
    <Sidebar variant="inset" {...props}>
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="lg" asChild>
              <a href="#">
                <div className="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground">
                  <Command className="size-4" />
                </div>
                <div className="grid flex-1 text-left text-sm leading-tight">
                  <span className="truncate font-semibold">Alice</span>
                  <span className="truncate text-xs">管理コンソール</span>
                </div>
              </a>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <NavMain items={data.navMain} />
        <NavSecondary items={data.navSecondary} className="mt-auto" />
      </SidebarContent>
      <SidebarFooter>
        <NavUser user={data.user} />
      </SidebarFooter>
    </Sidebar>
  )
}

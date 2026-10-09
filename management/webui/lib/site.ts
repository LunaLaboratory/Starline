/** Infra constants (single source of truth, mirrors internet/PLAN.md §4.2). */
export const INFRA = {
  apInterface: "10.10.10.1/24",
  dns: "10.10.10.10",
  clientSubnet: "10.10.100.0/24",
  clientGateway: "10.10.100.1",
  adminName: "admin.internal.nekomakura.space",
  adminIp: "10.10.10.50",
} as const;

export type ServiceState = "up" | "down" | "unknown";

export interface ServiceStatus {
  name: string;
  detail: string;
  state: ServiceState;
}

/** Milestone 1: snapshot values (live wiring in m2 via /api/status). */
export const SERVICES: ServiceStatus[] = [
  { name: "AP (hostapd)", detail: "ap0 / ch11 / WPA2", state: "up" },
  { name: "STA (上流)", detail: "wlan0 / 切断中 (テストAP停止中)", state: "down" },
  { name: "DHCP (暫定)", detail: "ap-dhcp-test / 10.10.100.100-199", state: "up" },
  { name: "DNS (alice-dnsd)", detail: "10.10.10.10:53 / 権威+転送", state: "up" },
  { name: "NAT", detail: "table inet alice / masquerade", state: "up" },
];

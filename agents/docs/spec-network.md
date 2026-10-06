# spec-network: LAN・STA/AP・Ethernet・Tunnel

- RPI4単一無線でSTA(上流WiFi)+AP同時。同一チャネル制約・速度半減を許容。
- APは分離。AP内→上流インターネット接続は許可。上流からはAP配下がRPI1台に見える(NAT masquerade)。
- EthernetはAP・STA不使用。管理・SSH専用の直結分離。
- AP網は 10.10.10.0/24 (Kernel制約のため変更。旧192.168系は廃止)
- RPI AP I/F=10.10.10.1、DNS=10.10.10.10副アドレス、DHCP=10.10.10.100～.254 (internet/PLANより同期)
- Cloudflare Tunnel組込 (cloudflaredは外部バイナリ許可済み、allowed-binaries.md)。公開対象はなし、順次追加。配線は開発順序8。
- 内外同名ドメイン (nekomakura.space)。表示内容は内外で差異 (スプリット運用)。

# internet/AccessPoint/PERSIST.md — 永続化手順 (再起動後もAP/DNS/UIが生きる)

作成: 2026/10/11 / tsukuyomi(v1)

## 1. 背景

これまでは全サービスを `systemd-run` の **transient unit** で動かしていたため、
再起動で全て消失していた。加えて:

- `/etc/netplan/90-alice-ap0.yaml` (ap0 アドレス) が消失していた
- `net.ipv6.conf.ap0.disable_ipv6` が 0 に戻っていた

再インストール後は backup から復元され稼働中だが、**次回の再起動で再び消える**。
このMDは残りの永続化を1コマンドで完了させる手順。

## 2. 構成ファイル (repo)

| repo パス | インストール先 | 役割 |
|---|---|---|
| `internet/AccessPoint/90-alice-ap0.yaml` | `/etc/netplan/90-alice-ap0.yaml` | ap0 の4アドレス (.1/.10/.50/.100.1) |
| `internet/AccessPoint/99-alice-ap.conf` | `/etc/sysctl.d/99-alice-ap.conf` | `ip_forward=1`・IPv6無効化 |
| `internet/DomainNetworkService/alice-dnsd.service` | `/etc/systemd/system/` | DNS unit |
| `management/webui/alice-webui.service` | `/etc/systemd/system/` | 管理UI unit |
| `internet/AccessPoint/alice-ap-dhcp.service` | `/etc/systemd/system/` | (暫定) DHCP unit |
| `internet/AccessPoint/alice-ap-dhcp.py` | `/usr/local/sbin/` | DHCP 本体 (Phase 4 で Rust に置換) |
| `internet/AccessPoint/alice-ch-follow.sh` | `/usr/local/sbin/` | STA→AP チャネル追従 (CSA) |
| `internet/AccessPoint/hostapd.conf` *(repo要作成)* | `/etc/hostapd/hostapd.conf` | AP 設定 |

上流 STA の接続情報 (`internet/Station/alice-upstream-sta.nmconnection`) は
**平文を保存しない**ため REPLACE_ME のまま。hostapd.conf も同様。

## 3. 実行方法 (RPi で一度だけ)

```sh
# repo を pull したディレクトリを REPO= で渡す
sudo REPO=/home/tester/alice-repo sh \
    /home/tester/alice-repo/internet/AccessPoint/alice-persist.sh
```

冪等なので再実行してよい。

## 4. 実行後の確認

```sh
systemctl is-enabled alice-dnsd alice-webui alice-ap-dhcp   # -> enabled
systemctl is-active  alice-dnsd alice-webui alice-ap-dhcp   # -> active
ip -br addr show dev ap0                                    # 4アドレス
cat /proc/sys/net/ipv4/ip_forward                           # -> 1
cat /proc/sys/net/ipv6/conf/ap0/disable_ipv6                # -> 1
```

## 5. 再起動後に手動で必要な作業

| 作業 | 理由 |
|---|---|
| AP 起動 (`sudo hostapd -B /etc/hostapd/hostapd.conf`) | hostapd.service は masked のまま。起動順を制御してSSH断を防ぐ |
| STA 接続 (`nmcli connection up alice-upstream-sta`) | wlan0 は autoconnect するが、上流APが未稼働なら繋がらない |
| `sudo alice-ch-follow.sh` | STA のチャネルに AP を CSA で追従させる |

## 6. 設計上の選択 (意図的)

- **hostapd は service 化しない**: 再起動直後に AP が自動で上がると思わぬ事故
  (悪いチャネル設定でのリモートアクセス喪失) につながるため。
  netplan は有効化するが AP は手動。
- **DHCP は暫定 Python**: Phase 4 で `internet/AccessPoint/` の Rust 実装に
  置き換える (`alice-ap-dhcp.service` の `ExecStart` 差し替えのみ)。
- **IPv6 は ap0/wlan0 のみ無効化**: eth0 は管理経路のため残す (ユーザー確定)。

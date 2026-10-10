# debugging skill

再現・切り分け・復旧の手順。

## ルール

- 推測で進めない。コマンド・期待値・実際の出力を `agents/docs/cmdlog.md` に残す。
- 破滅的操作禁止。実機NW切断・再起動・電源操作は事前確認。
- 切り分けは最小単位で: 到達性(ping/22) → 認証(ssh) → OS情報 → サービス → ログ。
- RPiでは `iw`/`nmcli` が無い場合あり。代替: `networkctl status`、`ip -brief link`、`ls /etc/netplan/`、`dpkg -l`。
- sudo不可 (`tester is not in the sudoers file`) の場合はそれ以上進めず、sudo付与を相談。

## テンプレ

```md
現象:
期待:
実際 (コマンド+出力):
切り分け:
次:
```

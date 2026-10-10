# rpi-ssh skill

RPi実機 (alice-server, 192.168.0.14) へのssh・コマンド実行・デバッグ手順。

## 前提

- パスワード等の秘密情報はファイルに保存しない。実行時のみ使用。
- 破滅的操作禁止 (AGENTS.md制約2参照)。迷えば先に確認。

## 接続確認 (Windows側, PowerShell)

```powershell
ping -n 4 192.168.0.14
Test-NetConnection -ComputerName 192.168.0.14 -Port 22
```

## コマンド実行 (paramiko経由)

WSLにsshpassが無い・対話入力不可のため、Windows Python + paramikoを使用する。

```powershell
python -m pip install -q paramiko
python C:\Users\neko-\AppData\Local\Temp\opencode\check_rpi.py
```

スクリプト雛形 (`C:\Users\neko-\AppData\Local\Temp\opencode\` 配下、リポジトリ外):

```python
import paramiko
c = paramiko.SSHClient()
c.set_missing_host_key_policy(paramiko.AutoAddPolicy())
c.connect('192.168.0.14', username='tester', timeout=8)  # passwordは実行時のみ
sin, sout, serr = c.exec_command('uname -a')
print(sout.read().decode())
c.close()
```

sudoが必要な場合は現状不可 (`tester is not in the sudoers file`)。
sudo付与後に `echo <pw> | sudo -S <cmd>` は使わず、鍵認証+sudoers見直しを優先する。
<ユーザーからのコメント：現在はsudoに追加されている。正しい使い方をするように。>

## デバッグ

- `iw` / `nmcli` / `rfkill` 不在時は `networkctl status`、`ls /etc/netplan/`、`dpkg -l` で代替確認。
- `/etc/netplan/*.yaml` は権限拒否される場合あり。sudo可否を先に確認。
- 出力は `agents/docs/cmdlog.md` に1エントリずつ記録する。
- 失敗時はコマンド・期待値・実際の出力をそのまま残し、推測で進めない。

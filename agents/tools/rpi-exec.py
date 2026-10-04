"""rpi-exec: RPi実機への定型SSH実行ツール.

使い方 (PowerShell):
  $env:RPI_PASS='testpassword'  # 実行時のみ。ファイルに保存しない
  python agents/tools/rpi-exec.py --host 192.168.0.14 --user tester --cmd "uname -a"
  python agents/tools/rpi-exec.py --cmd "networkctl status"  # host/userは既定値

複数コマンドは `;` 区切りで1回にまとめる。sudoは不可 (testerはsudoers外)。
結果は agents/docs/cmdlog.md に手動転記する。
"""
import argparse
import os
import sys

try:
    import paramiko
except ImportError:
    print("paramikoが必要です: python -m pip install paramiko", file=sys.stderr)
    sys.exit(2)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--host", default="192.168.0.14")
    ap.add_argument("--user", default="tester")
    ap.add_argument("--cmd", required=True, help="実行コマンド")
    ap.add_argument("--timeout", type=int, default=15)
    args = ap.parse_args()

    password = os.environ.get("RPI_PASS")
    if not password:
        print("RPI_PASS環境変数にパスワードを設定してください(ファイル保存禁止)。", file=sys.stderr)
        return 2

    c = paramiko.SSHClient()
    c.set_missing_host_key_policy(paramiko.AutoAddPolicy())
    c.connect(args.host, username=args.user, password=password, timeout=8)
    _, sout, serr = c.exec_command(args.cmd, timeout=args.timeout)
    out = sout.read().decode(errors="replace")
    err = serr.read().decode(errors="replace")
    print(out, end="")
    if err.strip():
        print("STDERR:" + err, file=sys.stderr)
    c.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

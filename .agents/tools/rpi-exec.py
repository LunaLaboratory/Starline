"""rpi-exec: RPi実機への定型SSH実行ツール.

使い方 (PowerShell):
  $env:RPI_PASS='<password>'  # 実行時のみ。ファイルに保存しない
  python .agents/tools/rpi-exec.py --host 192.168.0.14 --user tester --cmd "uname -a"
  または: tools rpi --cmd "uname -a"
  python .agents/tools/rpi-exec.py --cmd "networkctl status"  # host/userは既定値

複数コマンドは `;` 区切りで1回にまとめる。sudoは要パスワード (testerはsudoグループ所属)。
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
    ap.add_argument("--timeout", type=int, default=15, help="コマンド実行タイムアウト(秒)")
    ap.add_argument("--connect-timeout", type=int, default=8, help="接続タイムアウト(秒)")
    ap.add_argument(
        "--stdin",
        action="store_true",
        help="実行前にRPI_PASSを標準入力へ送る (sudo -S 向け。秘密をコマンドラインに出さない)",
    )
    args = ap.parse_args()

    password = os.environ.get("RPI_PASS")
    if not password:
        print("RPI_PASS環境変数にパスワードを設定してください(ファイル保存禁止)。", file=sys.stderr)
        return 2

    c = paramiko.SSHClient()
    c.set_missing_host_key_policy(paramiko.AutoAddPolicy())
    c.connect(args.host, username=args.user, password=password,
              timeout=args.connect_timeout)
    try:
        sin, sout, serr = c.exec_command(args.cmd, timeout=args.timeout)
        if args.stdin:
            sin.write(password + "\n")
            sin.flush()
        sin.channel.shutdown_write()
        out = sout.read().decode(errors="replace")
        err = serr.read().decode(errors="replace")
        # Windows(cp932)コンソールでUnicodeEncodeErrorにならないよう、バイト列で出力する。
        sys.stdout.buffer.write(out.encode("utf-8", errors="replace"))
        sys.stdout.buffer.flush()
        if err.strip():
            sys.stderr.buffer.write(("STDERR:" + err).encode("utf-8", errors="replace"))
            sys.stderr.buffer.flush()
    finally:
        c.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

# MEMORY.md

## ユーザー

- 開発: Windows 11 (OneDrive同期は停止中)
- 実機: Raspberry Pi 4 4GB / Ubuntu Server 24.04 ARM / hostname alice-server / 192.168.0.14
- 実機ユーザー: tester (sudo可。パスワード必須。2026-10-04にsudoグループ追加済み)
- 方針: ゆっくり進める。先走らない。環境構築と確認を優先

## 記憶

- 2026-10-04: 環境再確認。Win11/Python3.14.7/Docker29.8.1、WSL Ubuntu24.04 x86_64、実機RPi4/alice-server/aarch64/eth0のみroutable/wlan0 DOWN/netplan系/tester sudo不可。定型ツール agents/tools/rpi-exec.py 作成
- 技術スタック決定: 低レイヤーIO・高速応答=C++、並列処理=Go、サーバー内部高性能部=Rust、メイン管理系=TS(Node.js)
- 2026-10-05: 独自言語lang構築開始。`dev/lang/` は空であることを確認。`dev/lang/PLAN.md` 草案v0.1作成、用途A/B/C候補を提示しユーザー確認待ち。[suzune]
- 2026-10-05: lang方針確定。用途=C-likeシステム言語(汎用・高速・低レイヤー)、実装=Rustコンパイラ→セルフホスト、型=静的型、最初=print例。PLAN.mdに反映。[suzune]

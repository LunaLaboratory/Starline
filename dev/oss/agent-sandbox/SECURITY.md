# SECURITY

## 報告

脆弱性は Issue または Supervisor まで連絡すること。公開 Issue に詳細を書かない。

## 設計上の前提

- このモジュールは**Linux + bubblewrap** を前提とする。bubblewrap が無い環境では
  隔離されない (argv を組み立てるだけで実行はしない)
- 既定は fail-closed。full disk write + full network のときだけ素通しになる
- mask は bind mount で実現する。`/proc`・`/run` (daemon socket) も既定で mask する
- symlink による脱出は `escapes_via_symlink` で検出するが、**完全ではない**。
  競合 (TOCTOU) と bind mount の順序に依存する

## 既知の制限

- ユーザー名前空間が無効化された環境では bubblewrap が動作しない
- ネットワークは netns 分離のみ。DNS 強制 (LunaLabs の 10.10.10.10 仲介) は未実装
- protect create target の mask はディレクトリを tmpfs にする方式 (ファイルには未対応)

# spec-observability: ログ・監視

- 収集対象: DNS問合せ(ユーザー情報を可能な限り最大化)、DoH/853試行、DHCPリース、FW/NAT、Web/API/認証、storage転送量、systemd・リソース、Tunnel状態。
- 形式: 構造化(JSON Lines)統一。各系がローカル出力→収集系が集約。
- 保管: L1領域に3か月。4GB到達で容量警告。3か月以内にL2へ送り出す調整を行い、L2側はほぼ無限前提。
- アラート: 緊急度10段階。全種類の異常発生時に通知。通知内容はログと同じ扱い(別DBに保管)。通知先は保留。
- 閲覧UI: /management/webui。
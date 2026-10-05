# research-notes: 未決定事項の調査メモ (2026/10/06)

実装前の技術的前提を調査し、選択肢と推奨を整理した。事実ベース、判断はユーザーへ。

## 1. expressway → Node.js(shm) アクセス方式

**結論: napi-rs (N-API) によるnative addonを推奨。**

- Node公式はNode-API (napi) を推奨。`nan` やV8直接利用は非推奨
- napi-rs はRustでN-API bindingを書ける。FFI (koffi等) より高速でABI安定
- prebuild対応でビルド不要配布可。ARM64ターゲットに対応
- Node.js公式ドキュメント: https://nodejs.org/api/addons.html
- 検討した代替:
  - gRPC over Unix socket: 言語中立だが通知経路として低遅延でない。fallback/障害検知用途には可
  - C ABI + koffi: 実装は速いがNode側の型安全性 Losing。napi-rsが優位
- **推奨**: 主経路=napi-rs addon、補助/障害時のfallback=Unix socket

## 2. RPi STA+AP 同時 (brcmfmac)

**結論: 仮想インターフェース方式が標準。RPi4(brcmfmac)でも可能だが不安定要因あり。**

- 標準手法: `iw dev wlan0 interface add ap0 type __ap` で仮想APインターフェースを作り、hostapd+ap0 と wpa_supplicant+wlan0 を并存させる (nrlewis.dev のRPi5事例が有名)
- RPi3/4 (brcmfmac) では既知の問題: wpa_supplicant単독でAP役もAccelerationさせようとするとbrcmfmacがエラー
- hostapd の `driver=nl80211` + instanced版 (インターフェースごとに起動) が必要になる場合あり
- SWSUP ( Simultaneous WiFi update) 起因のWPA2 AP ASSOC-REJECT問題があり、firmwareNONfree issueとして報告済み
- 同一チャネル制約・速度半減はユーザーが許容済み
- **未確定**: RPi4 4GB + kernel 6.8.0-1064-raspi でどの設定が安定するかは実機検証が必要。WiFi実装セッションの実測で詰める事項

## 3. napi-rs 導入可行性

- napi-rs は Node.js 20+ をサポート。開発環境はNode v24.19.0 (問題なし)
- ARM64/aarch64 ターゲットのバイナリビルドCROSSコン рассматри: WSL x86_64 → ARM64 ビルドは cargo の cross プロジェクト等が必要
- 実機ビルド (aarch64ネイティブでcargo build) の方が反而確実
- **推奨**: 実機上でcargo build。クロスビルドは最適化として後回し

## 4. 既知の事実に基づく推奨 (まとめ)

- expressway shm → Node: napi-rs addon (主) / Unix socket (fallback)
- WiFi STA+AP: 仮想インターフェース方式 (hostapd+ap0, wpa_supplicant+wlan0)。実機検証で詰める
- 両者とも「まず動く最小構成」を優先し、最適化は後
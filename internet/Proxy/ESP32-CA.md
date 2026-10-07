# internet/Proxy/ESP32-CA.md — ESP32 系への自有 CA ロード手順

v0.1 / 2026/10/07 / tsukuyomi(v1)

親計画: internet/PLAN.md Phase 1 (ESP32 向け CA ロード手順) の文書。
対象は ESP32 系 (S3/C6、ESP-IDF + mbedTLS)。IoT 方針は「firmware 変更で全端末を L7 対応」。

## 1. 背景

ESP-IDF の既定構成 (`esp_crt_bundle`) は ROM 内 Readonly の Mozilla CA 群であり、
実行時に自有 CA を追加できない。このままでは L7 終端で handshake が失敗する。
よって firmware 側で自有 CA をロードする変更が必要。

## 2. 推奨: 独自バンドルへの差し替え

1. `alice-ca.crt` (公開証明書) をプロジェクトに配置する。
2. Kconfig で `CONFIG_MBEDTLS_CUSTOM_CERTIFICATE_BUNDLE=y` を有効にする。
3. 独自の attach 関数で自有 CA をロードする。格納先は次のいずれか:
   - `COMPONENT_EMBED_TXTFILES` で firmware に組込み (推奨。書換え不要で確実)
   - SPIFFS / LittleFS に配置し、起動時に `mbedtls_x509_crt_parse_file` で読む
     (量産後の CA 更新が必要な場合)

## 3. 代替: 接続ごとの指定

バンドルを使わず、TLS 設定 (`esp_tls_cfg_t`) で自有 CA を直接指定する。
`use_crt_bundle=false` とし、`cacert_buf` に証明書を渡す。
特定ホストのみ Proxy 経由にする場合に使う。

## 4. 注意事項

- cert pinning (公開鍵ハッシュ照合。AWS IoT / Azure IoT 接続等でありがち) を
  使っている場合は pinning を解除しないと接続できない。
  pinning 先が Amazon 等の公開鍵の場合、自有 CA を信頼させても pinning で失敗する。
- OTA 更新ホストも Proxy 経由になる。更新先ホストの証明書検証が通ることを確認する。
- 動作確認は ESP-IDF の TLS ログ (`MBEDTLS_DEBUG_LEVEL` を上げて handshake 成功を確認)
  と、Proxy 側の終端ログの突合せで行う。

## 5. CA 証明書の入手

`http://10.10.10.10/ca.crt` から取得する (AP 内からのみ到達)。
秘密鍵は配布しない。証明書 (公開鍵側) の配布は問題ない。

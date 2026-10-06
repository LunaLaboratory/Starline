# Proxy

秘匿用 proxy の担当領域。**v0.2 で中核组件に格上げ** (internet/PLAN.md 5節)。

## 責務

上流から内部 AP 端末の存在を識別されにくくする。目標水準は
「**能動的な解析調査にも識別されにくい**」こと (ユーザー確定)。

### L4 対策 (TCP 再確立)

AP クライアントの TCP 接続を終端し、上流へ新たに TCP 接続を張り直す。
ペイロードはそのまま透過 (復号しない)。

正規化対象:
- TTL (全出力で固定値)
- TCP initial window size
- MSS (Maximum Segment Size)
- TCP option の順序と構成
- timestamp 挙動
- packet size 分布

効果: p0f を完全に無効化。証明書の pinning とは無関係。
コスト: 実装量中。CA 配布不要。アプリ非対応リスクなし。

### L7 対策 (TLS 終端)

自有 CA で TLS を終端し、上流へ独自 fingerprint で再接続する。

- ClientHello を書き換えて JA3/JA4 を単一値に固定
- cipher suite 順序・拡張の順序・GREASE・padding を正規化

代償 (明示的に受け入れる):
- **証明書 pinning しているアプリは接続不可** (pinning を潰す)
- CPU 負荷が高い (RPi4 で数十〜数百 Mbps が限界)
- CA 証明書の配布・管理機構が別途必要

**IoT 方針 (確定: 2026/10/07)**: AP に載せる IoT は ESP32 系 (S3/C6) がメイン。
**firmware 変更で全端末を L7 対応**にする (ユーザー確定)。選択的 L7・MAC 振り分けは不採用。
ESP32 側の対応: `mbedtls_x509_crt_parse_file` 等で自有 CA をロードするか、
`CONFIG_MBEDTLS_CUSTOM_CERTIFICATE_BUNDLE` で独自バンドルに差し替え。
既定の `esp_crt_bundle` (ROM 内 Readonly) のままでは自有 CA を追加できず、
L7 終端で handshake 失敗する。詳細は PLAN.md 5.4節。

### 既に成立している防御 (他组件が担当)

- DNS 全集約 (DomainNetworkService) — 上流には 1 つのクエリ発信元しか見えない
- DoH / DoT 阻止 (DomainNetworkService)
- IPv6 ブロック (AccessPoint / Station)

## 実装方針

- 言語: Rust
- 通信: tokio 等の非同期ランタイム。L4 は自前 TCP 終端、L7 は TLS 終端 + 再接続
- CA 管理: 自有 CA の発行・保管・AP クライアントへの自動配布
- ログ: JSON Lines でローカル出力 (接続先・字节数・所要時間を記録。fingerprint は記録しない)

## 状態

Phase 0 (計画) 完了。実装は未着手。
internet/PLAN.md の Phase 7 (L4) と Phase 8 (L7) で着手する。

## 注意事項

- 完全な不可区別化は達成できない。TLS library の実装依存挙動・packet timing・
  帯域パターンは統計的に識別可能な余地が残る (PLAN.md 5.6節)。
- 接続情報 (SSID/PW) は secret store / 環境変数参照とし、平文でコミットしない。

# OSS-REGISTER

OSS 候補の台帳。**採用はここに確認日と一次資料リンクを残してから**決める。
バージョンやライセンスの記憶だけで採用判断しない (親方針 §5)。

| OSS | URL | 用途 | 版 | ライセンス | 採用方式 | 採否 | 確認日 | 担当 |
|---|---|---|---|---|---|---|---|---|
| (候補は親方針 §5.1/§5.2 の表を一次資料で確認してから記載) | | | | | 採用/傘/フォーク/クリーンルーム/独自 | | | |

## 使用方式の定義 (親方針 §5.3)

1. **採用**: 依存として利用。ライセンス・バージョン・脆弱性・更新方針を記録
2. **ラッパー**: 内部 API で包む。上流 API 変更を隔離
3. **フォーク**: 上流 URL・ベース commit・変更点・上流追従方針を明記
4. **クリーンルーム再実装**: 上流コードをコピーしない。参照仕様と独立設計資料を記録
5. **独自実装**: OSS をベースにせず要件から新規設計

## 評価候補 (未確認。確認日を入れてから採否)

### 運用系

GitHub Actions / Renovate / Dependabot / Trivy / Syft+Grype / ScanCode Toolkit /
REUSE tooling / OSSF Scorecard / CodeQL・Semgrep / pre-commit / Nix・devcontainer

### 実装・開発支援系

tree-sitter / LLVM・MLIR / Cranelift / Criterion.rs / cargo-nextest / hyperfine /
just・Task / Ruff・uv / Oxc・SWC / SQLite / RocksDB / libuv / OpenTelemetry

# subaru (v1)

- 担当: CometOS FusionKernel (dual kernel A/B) と HARU (HAL) の実装
- 作業領域: `projects/software/comet/fusion/` (nested git repo のため中で commit)
- 開始: 2026/10/10/(utc+9)/15/00/30
- 指名: ユーザーにより本セッションの主担当に指名。命名は自ら割り当て (昴=Pleiadesの星団。CometOSに因む)

## 基準資料 (projects/software/comet/)

- `comet-fusion-v01draft.md` — FusionKernel 仕様 v0.1 draft
- `comet-fusion-amp-v01draft.md` — AMP v0.1 (採択済み: A=1コアRT/B=残コア)
- `amp-core-isolation.md` — A-Core Isolation (確定)
- `comet-hal-abi-v01.md` — HAL ABI v0.1・RocketStarter v0.1 (採択済み)
- `hal-if.md` — HARU IF切り分け案
- `components.md` — 構成要素命名確定
- `fusion/PLAN.md` — 実装計画 (本セッションで作成)

## セッション確定事項 (ユーザー回答 2026/10/10)

- QEMU検証はWSLへaptインストール (sudoは人間実施・事前確認済み)
- 最初のマイルストーン = M1: 起動・デュアルコアbring-up・UART・HARU骨格
- ツールチェーンはstable優先 (必要な場合nightlyをrustupユーザー空間導入)
- Kernel BのベースにAlpine Linuxを使用してよい

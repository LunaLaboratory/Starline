# agentslist

エージェント固有名の登録場。追記のみ。重複禁止。
新規作成は新エージェントが[name](v1)を追記する。
引継ぎは新エージェントが `[旧名](v旧) → [新名](v新)` を追記する。

## 2026/10/05/(utc)/03/45/00 [main](v1) → [hirune](v2)

- [hirune](v2): 環境構築・記録担当。以降この名で記録する。

## 2026/10/05/(utc)/11/24/00 [hirune](v2) → [suzune](v3)

- [suzune](v3): 独自言語lang構築担当。作業領域は `dev/lang/`。以降この名で記録する。

## 2026/10/05/(utc)/17/21/00 [natsune](v1)

- [natsune](v1): RustとGoを使用したJS・TSランタイム構築担当。作業領域は `dev/runtime/`。以降この名で記録する。

## 2026/10/06/(utc)/01/01/38 [haru](v1) 新規

- [haru](v1): RPIメンテナンス担当。natsune(v4)とは別セッションで作業。以降この名で記録する。

## 2026/10/06/(utc)/01/40/00 [tsukuyomi](v1) 新規

- [tsukuyomi](v1): `internet/` 実装担当 (LAN=STA+AP/DHCP/NAT と DNS=DomainNetworkService)。haru(v1)とは別セッションで作業。以降この名で記録する。
## 2026/10/07/(utc)/03/22/01 [suzune](v3) → [yukine](v4)

- [yukine](v4): 独自言語lang enum+match 実装担当。作業領域は `dev/lang/`。以降この名で記録する。



## 2026/10/09/(utc)/20/55/00 [koyoi](v1) 新規

- [koyoi](v1): CometOS (dev/comet/) の Slash シェル実装担当 (Rust)。hirune(v2) が採択した SLASH_HANDOVER.md を正本として実装を開始。以降この名で記録する。

## 2026/10/10/(utc)/20/54/00 [suisei](v1) 新規

- [suisei](v1): CometOS (dev/comet/) のファイルシステム UFMS / UAFS の実装担当。hirune(v2) 採択の FS草案 (agents/docs/FS.md) を正本として着手。以降この名で記録する。

## 2026/10/10/(utc+9)/05/56/00 [yugure](v1) 新規

- [yugure](v1): CometOS のパッケージ管理 CAPS (CometApplicationPackageSystem) 実装担当。作業領域は dev/comet/caps/。以降この名で記録する。

## 2026/10/10/(utc+9)/15/00/30 [subaru](v1) 新規

- [subaru](v1): CometOS FusionKernel (dual kernel A/B)・HARU (HAL) 実装担当。作業領域は dev/comet/fusion/。以降この名で記録する。


## 2026/10/10/(utc+9)/06/07/30 [tsukikage](v1) 新規

- [tsukikage](v1): Supervisor。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は agents/oss/ (司令塔)。サブエージェントは git 操作禁止・レポート書込のみ。以降この名で記録する。

## 2026/10/10/(utc+9)/06/33/17 [asagiri](v1) 新規

- [asagiri](v1): Supervisor。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は `dev/oss5/` (5体目の Supervisor・他4体とは領域分離で干渉しない)。母方針は agents/docs/LunaLabs-Agent-Supervisor-Operations.md。以降この名で記録する。
<!-- MARKER-AKATSUKI-REG-01 -->

## 2026/10/10/(utc+9)/06:33:41 [akatsuki](v1) 新規

- [akatsuki](v1): Supervisor (2体目)。OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成をサブエージェント大量並列で担当。作業領域は `dev/oss2/` (tsukikage(v1) の agents/oss/ とは非干渉)。以降この名で記録する。
<!-- MARKER-AKATSUKI-REG-01 -->

## 2026/10/10/(utc+9)/06/32/08 [kagerou](v1) 新規

- [kagerou](v1): Supervisor (4体目)。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は dev/oss4/ (ユーザー割当・他 Supervisor と非干渉)。サブエージェントは git 操作禁止・レポート書込のみ。以降この名で記録する。 <!-- MARKER-KAGEROU-AGENTSLIST-01 -->

## 2026/10/10/(utc+9)/06/36/27 [shinonome](v1) 新規

- [shinonome](v1): Supervisor (3体目)。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は dev/oss3/ (司令塔 agents/oss3/)。サブエージェントは git 操作禁止・レポート書込のみ。以降この名で記録する。

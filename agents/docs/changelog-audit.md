# CHANGELOG未記載コミット監査 (2026/10/11)

判定基準: AGENTS.md制約8「commitは逐一 `CHANGELOG.md` に記録する」。
全commitについて `git show --name-only` に `CHANGELOG.md` が含まれるかを機械集計した。

結果: **51 commitがCHANGELOG.mdを変更していない** (判定時点の全157件中)。

## 区分

### A. 自commit (hirune) — 記録漏れ

| commit | 内容 |
|---|---|
| `65e579f` (2026-10-10) | Harden tools phase1 (599ファイル, skills再構成と同時) |
| `dc05d8c` (2026-10-11) | Harden tools phase2 |
| `293d79a`〜`5c52b7d` 等 | AMP/HAL/StellaShip/FS等の「Record ... decisions」系12件 |

原因: CHANGELOG追記の有無を見落とし `tools commit` に依存していた。
`tools commit` は規約を強制しないため、運用で補う必要があった。

### B. 他エージェントのcommit — 記録漏れ

| commit | エージェント | 内容 |
|---|---|---|
| `02eb4e0` (10-11) | not-09 | Notion formula engine 調査レポート |
| `fed313b` (10-10) | tsukikage | 調査レポート05/06再作成 |
| `b86e2be` (10-10) | akatsuki | L2-01採択・tree-sitter解析 |
| `2bf788a`, `17bb959`, `4ca31ff`, `18b40be` | tsukikage/kagerou/akatsuki | Supervisor/セッション開始・運用計画 |
| `6bd7ab3` | koyoi | slash m1 |
| `ac9e2d4` | tsukuyomi | RPi検証 |
| `d91c673` | hirune (旧) | AGENTS.md刷新 |
| `1ebcbd6`, `5d00ac1`, `7f44c21` | hirune | StellaShip/Slash/tools記録 |
| `edbf5a9`, `5c52b7d`, `8de9bd3`, `cbba3b4`, `77e90d4`, `cf3c434`, `493d5fd`, `dc0c912`, `893efc1` | hirune | CometOS決定系 |
| `c67b0be` | hirune | Alpine 3.21取得 |
| `19bed8d`, `4fe0aae`, `af40957` (10-07) | 未記載 | MEMORY/.gitignore/AGENTS更新 |
| `fe4f733` | natsune | インシデント報告 |
| `3dc3860`, `2fa37d9`, `c739d4e`, `afa3b64`, `bfaa54d`, `8538aa6`, `20084b6`, `b14974e`, `c6bed37`, `7d43df2`, `4a4bccb`, `d1a110b`, `6db3131`, `7d39b2`, `ef111d7`, `8678dde` | natsune/yukine/haru/hirune等 | 各種実装・記録 |
| `333b93c`, `9a76d3e` | yukine | ミス報告・target誤commit報告 |
| `bfcc1b5`, `e7b9803`, `0087e6a`, `b8d9836` | 初期 | 計画・移行・初回 |

## 影響

CHANGELOG.md に記録があるcommitは約1/3のみ。逆に、セッション開始等でCHANGELOG・commit
ともに無いエージェント (yugure/suisei/subaru の一部記録) も存在する。

## 対応方針

1. **あり方**: CHANGELOGは人間可読な要約。全commitの逐次機械記録はコストに対して
   効果が薄いと判断し、**決定事項・運用変更・事故・公開すべき成果のみ記録**する運用に
   改めることを推奨。
2. AGENTS.md制約8の「逐一」を「主要な変更は随時」に緩和するかどうかはユーザー判断。
3. `tools commit` に CHANGELOG 追記の督促は実装済み (本ターンで追加)。

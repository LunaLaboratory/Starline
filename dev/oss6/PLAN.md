# PLAN: Figma / Notion / Miro 並列調査

## 目的

Figma、Notion、Miro の3プロダクトを90体のサブエージェントで並列調査し、
特に **独自レンダリングエンジン**、**リアルタイム共同編集**、
**制約ベースのレイアウトとコンポーネント** に重点を置く。

## 構成

### 編成

| プロダクト | エージェント数 | コード |
|---|---|---|
| Figma | 30 | fig-01 ~ fig-30 |
| Notion | 30 | not-01 ~ not-30 |
| Miro | 30 | mir-01 ~ mir-30 |
| **合計** | **90** | |

### 重点調査領域（全プロダクト共通）

1. **独自レンダリングエンジン** — Canvas/WebGL/Skia等の選択と描画パイプライン
2. **リアルタイム共同編集** — CRDT/OT/性等の同期方式、衝突解消
3. **制約ベースのレイアウト** — Auto-layout、Constraint、Flexbox的アプローチ
4. **コンポーネントシステム** — インスタンス、バリアント、プロパティ、テンプレート

### 各プロダクト固有の調査ポイント

#### Figma
- Vector Network（ペンビュー独自アルゴリズム）
- Boolean Operations
- Auto Layout
- Component Properties / Variants
- FigJam 共有キャンバス
- Plugin API
- Dev Mode / Code generation

#### Notion
- Block-based architecture
- Database engine（Table/Board/Calendar/Gallery/Timeline）
- Formula engine
- Template / Synced block
- Real-time collaboration (CRDT)
- Permission model

#### Miro
- Infinite canvas architecture
- Shape / Connector engine
- Sticky notes
- Frame system
- Smart drawing
- Diagramming engine
- Voting / Timer / テンプレート

## 派遣方針

- 各エージェントは1プロダクトの1領域を担当
- 調査結果を `projects/software/oss6/reports/` に Markdown で出力
- 全エージェントは git 操作禁止、レポート書込のみ
- 並列数はレートリミットに注意（バッチ5体ずつ）

## スケジュール

1. Wave 1: 基盤調査（レンダリング・コラボ・レイアウト）— 各プロダクト10体 = 30体
2. Wave 2: 固有機能調査 — 各プロダクト10体 = 30体
3. Wave 3: 補足・比較調査 — 各プロダクト10体 = 30体

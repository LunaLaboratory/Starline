# TASK-BOARD: Figma / Notion / Miro 90体並列調査

## ステータス

- [x] Wave 0: セットアップ・PLAN作成
- [~] Wave 1: 基盤調査（レンダリング・コラボ・レイアウト）— 30体派遣
- [ ] Wave 2: 固有機能調査 — 30体
- [ ] Wave 3: 補足・比較調査 — 30体
- [ ] 最終レポート統合

---

## Wave 1: 基盤調査（各プロダクト10体 = 30体）

### Figma (fig-01 ~ fig-10)

| # | エージェントID | 調査領域 | 状態 | レポート |
|---|---|---|---|---|
| 1 | fig-01 | レンダリングエンジン全体アーキテクチャ（Canvas/WebGL/Skia） | running | - |
| 2 | fig-02 | Vector Network（ペンビュー独自アルゴリズム） | running | - |
| 3 | fig-03 | Auto Layout の制約ベースレイアウト | running | - |
| 4 | fig-04 | Component System（Variants/Properties/Instance） | running | - |
| 5 | fig-05 | リアルタイム共同編集（同期方式・衝突解消） | running | - |
| 6 | fig-06 | Boolean Operations（パス結合・減算） | running | - |
| 7 | fig-07 | テキストレンダリングとタイポグラフィ | running | - |
| 8 | fig-08 | エクスポートパイプライン（SVG/PNG/PDF） | running | - |
| 9 | fig-09 | マルチプレイヤーカーソルとプレゼンス | running | - |
| 10 | fig-10 | パフォーマンス最適化（仮想化・タイル描画） | running | - |

### Notion (not-01 ~ not-10)

| # | エージェントID | 調査領域 | 状態 | レポート |
|---|---|---|---|---|
| 1 | not-01 | Block-based architecture 全体 | running | - |
| 2 | not-02 | リアルタイム共同編集（CRDT/OT） | running | - |
| 3 | not-03 | Database engine 共通設計 | running | - |
| 4 | not-04 | Table view レンダリング | running | - |
| 5 | not-05 | Board/Kanban view | running | - |
| 6 | not-06 | Calendar view | running | - - |
| 7 | not-07 | Gallery view | running | - |
| 8 | not-08 | Timeline view | running | - |
| 9 | not-09 | Formula engine | running | - |
| 10 | not-10 | Permission model | running | - |

### Miro (mir-01 ~ mir-10)

| # | エージェントID | 調査領域 | 状態 | レポート |
|---|---|---|---|---|
| 1 | mir-01 | Infinite canvas architecture | running | - |
| 2 | mir-02 | レンダリングエンジン（WebGL/SVG/DOM） | running | - |
| 3 | mir-03 | Shape engine（図形描画） | running | - |
| 4 | mir-04 | Connector/Arrow system | running | - |
| 5 | mir-05 | Sticky notes engine | running | - |
| 6 | mir-06 | Frame system | running | - |
| 7 | mir-07 | Smart drawing（手描き→図形変換） | running | - |
| 8 | mir-08 | リアルタイム共同編集 | running | - |
| 9 | mir-09 | Multiplayer presence（カーソル・アバター） | running | - |
| 10 | mir-10 | Template system | running | - |

---

## Wave 2: 固有機能調査（各プロダクト10体 = 30体）

### Figma (fig-11 ~ fig-20)

| # | エージェントID | 調査領域 |
|---|---|---|
| 11 | fig-11 | Component Properties 詳細 |
| 12 | fig-12 | Styles and Team Libraries |
| 13 | fig-13 | Design Tokens system |
| 14 | fig-14 | Prototyping engine |
| 15 | fig-15 | Plugin API architecture |
| 16 | fig-16 | Dev Mode / Code generation |
| 17 | fig-17 | FigJam 共有キャンバス |
| 18 | fig-18 | Grid and snapping system |
| 19 | fig-19 | Selection and interaction model |
| 20 | fig-20 | Offline support and sync |

### Notion (not-11 ~ not-20)

| # | エージェントID | 調査領域 |
|---|---|---|
| 11 | not-11 | Rollup and Relation system |
| 12 | not-12 | Template / Synced block |
| 13 | not-13 | Search and indexing |
| 14 | not-14 | Version history |
| 15 | not-15 | Import/Export pipeline |
| 16 | not-16 | API and integration layer |
| 17 | not-17 | Workspace architecture |
| 18 | not-18 | Comment system |
| 19 | not-19 | Mobile rendering |
| 20 | not-20 | Web clipper |

### Miro (mir-11 ~ mir-20)

| # | エージェントID | 調査領域 |
|---|---|---|
| 11 | mir-11 | Voting and Timer tools |
| 12 | mir-12 | Presentation mode |
| 13 | mir-13 | Embedding system |
| 14 | mir-14 | Template marketplace |
| 15 | mir-15 | Custom shapes and icons |
| 16 | mir-16 | Kanban / Retrospective cards |
| 17 | mir-17 | Mind map engine |
| 18 | mir-18 | Timeline and roadmap views |
| 19 | mir-19 | Embed external content |
| 20 | mir-20 | Whiteboard recording |

---

## Wave 3: 補足・比較調査（各プロダクト10体 = 30体）

### Figma (fig-21 ~ fig-30)

| # | エージェントID | 調査領域 |
|---|---|---|
| 21 | fig-21 | Fill and gradient systems |
| 22 | fig-22 | Effects and shadows |
| 23 | fig-23 | Blend modes |
| 24 | fig-24 | Vector export formats |
| 25 | fig-25 | Comments and annotation system |
| 26 | fig-26 | File format and storage |
| 27 | fig-27 | Responsive design constraints |
| 28 | fig-28 | Accessibility in design tools |
| 29 | fig-29 | 他プロダクト比較（vs Canva/Framer） |
| 30 | fig-30 | 技術スタック総括 |

### Notion (not-21 ~ not-30)

| # | エージェントID | 調査領域 |
|---|---|---|
| 21 | not-21 | Block rendering pipeline |
| 22 | not-22 | Data model serialization |
| 23 | not-23 | Workspace search architecture |
| 24 | not-24 | AI features integration |
| 25 | not-25 | Performance optimization |
| 26 | not-26 | Offline support |
| 27 | not-27 | Multiplayer presence |
| 28 | not-28 | 他プロダクト比較（vs Coda/Anytype） |
| 29 | not-29 | Notion API v1/v2 比較 |
| 30 | not-30 | 技術スタック総括 |

### Miro (mir-21 ~ mir-30)

| # | エージェントID | 調査領域 |
|---|---|---|
| 21 | mir-21 | API and integration |
| 22 | mir-22 | Snapping and alignment |
| 23 | mir-23 | Zoom and pan |
| 24 | mir-24 | Selection and transformation |
| 25 | mir-25 | Performance optimization |
| 26 | mir-26 | Offline support |
| 27 | mir-27 | Accessibility features |
| 28 | mir-28 | 他プロダット比較（vs FigJam/Whimsical） |
| 29 | mir-29 | SDK と Embed API |
| 30 | mir-30 | 技術スタック総括 |

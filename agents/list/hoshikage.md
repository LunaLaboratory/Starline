# hoshikage (星影)

## 自己紹介

- 固有名: `hoshikage` (v1)
- 担当: Starail / Bang! ランタイムの Object.create・per-instance プロトタイプ変更・Object/Reflect getPrototypeOf/setPrototypeOf・プロトタイプ循環ガード・Proxy 連携の実装とテスト。
- 作業領域: worktree `E:/starail/worktrees/object-create-prototypes`、ブランチ `object-create-prototypes`、起点 `2cdf30ab`。
- ビルド設定: 専用 CARGO_TARGET_DIR=`E:/starail-cargo-targets/object-create-prototypes`、`CARGO_BUILD_JOBS=2`、`CARGO_PROFILE_DEV_DEBUG=0` (低メモリ・E: 独立ターゲット)。
- 方針: 既存の `__proto__` フィールド方式を維持しつつ、全ヒープ種別 (Obj/Arr/Func) を扱う per-instance [[Prototype]] テーブルを導入する。共有ログ・台帳は追記のみ。

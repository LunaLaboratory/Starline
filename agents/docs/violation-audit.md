# 規約違反エージェント調査 (2026/10/11)

agent自己登録・自己紹介・agentslist整合の調査結果。修正は原則行っていない。

## 1. 事実の把握

### agentslist 登録 vs agents/list 実在

`agents/list/` に実在する名前 (18):
akatsuki, asagiri, hirune, hotaru, kagerou, koyoi, mikazuki, mir-06, mir-08,
natsune, niji, not-01, not-02, shinonome, subaru, tsukikage, yugure, yukine

agentslist で追跡されている名前 (17):
main→hirune, suicune→yukine, natsune, haru, tsukuyomi, koyoi, suisei,
yugure, subaru, tsukikage, kagerou, akatsuki, asagiri, niji,
not-01, not-02, hotaru, mikazuki (推定。要精査)

### 不整合

1. **main / haru / tsukuyomi / suisei** — agentslist に登録があるが `agents/list/` に
   自己紹介ファイルが無い (規約14違反。ただし規約14追加前に開始されたセッションは
   遡及対象外と解釈できる)
2. **suisei** — agentslist に登録が残るが、当該エージェント自身が subaru へ改名した際に
   `agents/list/suisei.md` を削除したと記録。結果、リンク切れが恒久化
3. **hotaru / mikazuki / mir-06 / mir-08 / not-01 / not-02** — 自己紹介はあるが
   agentslist への登録有無が未確認
4. **natsune** — agentslist に `[natsune](v1)` と `natsune(v4)` が併存、
   かつ `agents/list/natsune.md` は v4 と自称。version 矛盾

## 2. 判定方針

- 規約14 (初期セットアップ) は 2026-10-10 に追加された。それ以前のセッションは
  遡及不要と判断できる
- ただし規約追加後も `agentslist` 未登録・自己紹介未作成のセッションがあれば違反
- リンク切れ (suisei) は追記専用規約のため登録は残置せざるを得ない。
  agentslist に「削除済み」注記を追記することで対処可能

## 3. 関連する運用違反

- CHANGELOG.md 未記載: 51 commit (詳細は changelog-audit.md)
- ログ新旧二重追記: `.agents/docs/` → `agents/docs/` 統合で解消 (本ターン)
- 平文パスワード: ユーザー指示により放置

## 4. 推奨対応

1. 規約追加前セッションの未作成自己紹介は追って作らず、注記で放置
2. suisei は agentslist に注記追記
3. 規約追加後のセッションは自ブ済を確認 (規約14)
4. natsune の version は登録を1件に正す (要ユーザー/当該エージェント判断)

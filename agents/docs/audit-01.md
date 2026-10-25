# 監査結果 (2026/10/10 サブエージェント2件・批判的審査)

対象: リポジトリ運用系 (AGENTS.md準拠・tools・ログ・CHANGELOG・エージェント台帳)。修正は未実施。

## A. 重大 (運用の根幹が崩れている)

1. **ログ新旧2系統が併存・分岐**: `.agents/docs/` (新規約) と `agents/docs/` (旧) に cmdlog/agents-log が両方あり追記が分岐。どちらを正本にしても欠落期間が生じる
2. **AGENTS.md指定パスに実体なし**: `.agents/docs/misslog.md`・`agentslist.md`・`spec-*`・`.agents/temp/` が不在 (実体は旧パス側)
3. **規約の消失**: 2026-10-07 commit `af40957` でAGENTS.mdから「実機でsudoと秘密stdinを分離する」制約13が消滅(番号差し替え)。ノウハウ喪失
4. **再編未commit**: `skills/` 541件・`projects/software/lang`・`projects/software/runtime`・`agents/docs` が追跡されたまま未ステージ削除。誤操作で旧ツリー復活・新ツリー喪失リスク
5. **平文パスワード**: `agents/docs/rpi-testpassword-key.md` が `$env:RPI_PASS='testpassword'` を保持 (未追跡)。root `.gitignore` の保護行は全滅で1回の `git add .` で晒る
6. **専用記憶の規約矛盾**: AGENTS.md「git管理外に指定」に対し無視設定がなく `hirune.md` は追跡済み・他5名は未追跡で消失リスク。READMEとAGENTS.mdも食い違う
7. **CHANGELOG未記録**: 全157 commit中41件がCHANGELOG無変更 (規定8違反)。逆にyugure/suisei/subaruのセッション開始はCHANGELOG・commit無し
8. **agentslist↔agents/list不整合**: 自己紹介欠落5名(main/suzune/haru/tsukuyomi/suisei)、suiseiは登録残存でファイル削除済(リンク切れ)、natsune(v1)と(v4)同居、version/担当矛盾

## B. 中 (是正すべき)

9. **timestamp壊滅**: UTC/+9混在・コロン形式残留・同一ファイル内で時系列逆転 (`.agents/docs/cmdlog.md:262-267`)
10. **重複・追記事故**: haru開始ブロック完全重複、agents-log:977 見出しが前行と連結・:981 パス先頭欠落、MEMORY.md:78/87同一内容重複
11. **spec陳腐**: Go方針がspec2件「保留」のまま、DHCP範囲が旧192.168系、実機2サブネット(10.10.100.0/24)未反映、hostapd「未導入」記載が実態と逆
12. **実機環境stale**: AGENTS.md「wlan0 192.168.137.124・AP ch11」だが2サブネット移行済
13. **projects/software/comet内部矛盾**: hal-if.mdがHARU/UwUで矛盾、comet-fusion系がdraft採択状態不一致、LunaLabs記載がMEMORYに無い、Alpine計画と独自kernel OS像が同居
14. **toolsバグ**: commit.py `-m` 欠落IndexError、grep.py `--include/--max` 欠落Exception、read.py 非数値ArgumentException、check-encoding.py docstringに `--fix-crlf` 未実装、lang-llvm/literally-checkが削除済みパスを指し無音rc=0(偽成功)、wsl.py distroハードコード、rpi-exec.py docstring「sudo不可」が実態と逆
15. **bare tools不可**: README/AGENTS.mdは `tools <name>` と記載だがPowerShell・cmdとも解決不可。`.\tools.cmd` のみ動作

## C. 軽微 (改善推奨)

16. root `.gitignore` が実質2行のみ (`target/` `node_modules/` は子gitignore依存)、MEMORY-inside.md(15KB)が第2記憶ファイルとしてundocumented
17. `.gitattributes` が `* text=auto` のみでLF/CRLF統一規約なし (tools checkが混在検出)
18. 空ファイル放置 (README.md/LISENCE.md/v4.md)、`tools lang-test` 未登録、rpi-exec.py `--timeout` とconnect(timeout=8)非連動

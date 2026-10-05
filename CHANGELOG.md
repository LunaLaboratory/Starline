# CHANGELOG

## Unreleased

- 2026-10-04: AGENTS.mdに運用制約を追加 (cmdlog記録、不可逆変更禁止、確認優先、skills/agents-log/MEMORY運用、1ターン1commit、CHANGELOG記録)
- 2026-10-04: ローカルskill追加 agent-chat/commit/memory/debugging、README/LISENCEをadd (空ファイル確認済み)
- 2026-10-04: upstream skill導入 anthropics19件+mattpocock37件をskills/upstreamにvendor、skillsmp5件を選定(参照のみ)
- 2026-10-04: agents領域を割当 (temp/docs/tools)、docsからagents/docsへ移行、AGENTSとlocal skillのパス更新
- 2026-10-04: 環境再確認をAGENTS/MEMORYに記録、定型ツール agents/tools/rpi-exec.py 作成
- 2026-10-04: 旧docs/3件の削除をステージし移行完了
- 2026-10-04: testerにsudo付与確認、AGENTSにsudo厳格制御とミス報告規定を追加
- 2026-10-05: タイムスタンプ形式をyyyy/mm/dd/(utc)/hh/mm/ssに統一、check-encoding.py作成、文字化け3件を復旧
- 2026-10-05: check-encoding.pyのcp932出力落ち・自己検出を修正
- 2026-10-05: エージェント固有名制度を追加、[main](v1)→[hirune](v2)を登録
- 2026-10-05: 技術スタック決定 (C++/Go/Rust/TS) をMEMORYに記録
- 2026-10-05: NW/Web要件(STA+AP同時・NAT隠蔽・DNS強制cache・Next.js/Astro・sign認証・/management・/storage)をMEMORYに記録
- 2026-10-05: 要件追補(STA制約許容・Ethernet管理専用・DNS全面仲介・nekomakura.space+CF Tunnel・全自作・shm共有)をMEMORYに記録
- 2026-10-05: 許可バイナリ台帳新設(cloudflared)、要件追補2(同名内外ドメイン・expressway supervisor・外部利用可・Rust DNS・storage quota)をMEMORYに記録
- 2026-10-05: spec群5件を書き出し、サブエージェント監査2件実施、指摘の自担当分を修正
- 2026-10-05: DoH多層対策・DHCP自作・Rust shmコネクタをspec/MEMORYに記録
- 2026-10-05: 内部DNS=10.10.10.10確定、canary検証・UX影響整理を記録
- 2026-10-05: DNS例外到達・IPv6 block・DNSSEC自前検証を記録
- 2026-10-05: PTR拒否・cache階層・不達時fallbackを記録
- 2026-10-05: [hirune](v2)→[suzune](v3)引継ぎ、lang構築開始。`dev/lang/PLAN.md` 草案v0.1作成
- 2026-10-05: lang方針確定 (C-like/静的型/Rust→セルフホスト/print例) をPLAN.mdに反映
- 2026-10-05: 書きやすさ方針の提案をPLAN v0.2に追記
- 2026-10-05: 構文ベース比較 (C/Rust/TS/Python) をPLANに追加、推奨=C骨格+Rust安全装置
- 2026-10-05: 独自構文の検討をPLANに追記 (C骨格案はフォールバック)
- 2026-10-05: 構文三軸確定・Bend調査、独自機能 (laws・自動並列) をPLAN `9.` に記録
- 2026-10-05: 構文たたき台 `dev/lang/SYNTAX.md` 草案v0.1作成
- 2026-10-05: 参照・ポインタ表記を確定 (`&T`/`&mut T`/`ptr T`/`p^`)
- 2026-10-05: 言語名Citrus・構文5項目確定をSYNTAX草案v0.2に記録
- 2026-10-05: 根幹9項目確定 (所有権・LLVM・par・Result・parser等) をSYNTAX v0.3・PLANに記録
- 2026-10-05: AGENTS制約12追加 (長期実装の継続方式)。citrusc着手: lexer完成・test8件通過
- 2026-10-05: citrusc parser完成 (AST+再帰下降/Pratt)・test15件通過・build警告なし
- 2026-10-05: citrusc checker完成 (型・所有権・借用)・test25件通過・example4件check通過
- 2026-10-05: 言語名Citrus→Langに改名 (langc・.lang・Lang IRに統一)
- 2026-10-05: Lang IR・実行器完成・test34件通過・`--run`で4例実行
- 2026-10-05: codegen完成 (LLVM IRテキスト)・test40件通過・`--emit-llvm`で4例出力
- 2026-10-05: runtime・--build連携完成・test41件通過 (clang導入は確認待ち)

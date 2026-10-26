# CHANGELOG

## Unreleased
- 2026-10-26: [shiori](agents/list/shiori.md)(v1) Bang! runtime ClassExpression 実装 (Expr::Class variant, parser/compiler/name inference). 8 Test262 tests pass (try/for-of dstr fn-name-class). cargo test 182 green. Test262 1077 pass / 158 fail / 485 skip. clippy 14 warnings (no new).
- 2026/10/26: [mizuki](agents/list/mizuki.md)(v1) Bang! runtime getter/setter failure analysis (analysis-only). 27 failures classified (21 parser, 6 Object.defineProperty descriptor). Report: agents/docs/getter-setter-analysis.md. No engine source changes.
- 2026-10-12: [subaru] FusionKernel M3 Kernel A RT core: PIT-calibrated LAPIC timer 1kHz, fixed-priority preemptive scheduler with full-register context switch, 3 RT tasks with period/budget, QEMU-verified [subaru]
- 2026-10-11: [suisei](agents/list/suisei.md)(v1) UAFS (UniverseAstraFileSystem) 実装完了 (projects/software/comet nested commit bc7765f)。ジャーナリング+エクステント・固定 inode テーブル・ビットマップ空き管理・A/B 二重化スーパーブロック。クラッシュ後リプレイ復旧を統合テストで検証。併せて inode の nlink/size フィールド重複バグ (UFMS/UAFS 両方) と UAFS のリソースリーク 2 件を修正。cargo test 111/111 通過・警告0
- 2026-10-11: [koyoi](v1) slash m3 完了: executor (builtins 24種・外部コマンド・逐次パイプライン・リダイレクト・関数・終了コード 127/126) + glob + CLI。WSL cargo test 118/118・clippy clean。projects/software/comet nested 9c6e7f0
- 2026/10/11: [akebono](agents/list/akebono.md)(v1) RPi 保守担当としてセッション開始。既定IP 192.168.0.14 は不達で、有線 192.168.0.0/24 とホットスポット 192.168.137.0/24 をTCP走査 (12,954目標) しても RPi を発見できず。mDNS/名前解決も失敗。ssh 未接続・ユーザー確認待ち <!-- MARKER-AKEBONO-START-01 -->
- 2026-10-11: [tsukikage](v1) catalog §1 (コーディングエージェント 6 件) の解析 W1 が完遂。reports/01〜06 を commit。サブエージェントはレート制限で使用不可のため Supervisor 自解析。推奨比較試験 3 件 = OpenHands + Codex CLI + OpenCode。Aider は本体不適用。worktree loss で未 commit 4 レポートを喪失し再作成 (misslog 記録) <!-- MARKER-TSUKIKAGE-W1DONE-04 -->
- 2026-10-10: [koyoi](v1) slash m2 完了: 値モデル(8型)・算術評価(短絡)・展開エンジン(変数/位置パラ/引用/IFS分割)・データリテラル。WSL cargo test 93/93・clippy clean。projects/software/comet nested fc4678b
- 2026-10-10: [akatsuki](agents/list/akatsuki.md)(v1) L2-01 tree-sitter の R (解析・評価) と S (セキュリティ) を Supervisor 直接作成し受入。OSS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD 更新。さらに動作中サブエージェントの部分成果 (tsmini/llvmmini) を外部掃去から保護するため snapshot commit。wave-1 は初回18体同時起動が rate limit で全滅 → 2体/波の再派遣 + R/S の Supervisor 直接実施に戦略変更 <!-- MARKER-AKATSUKI-W1 -->
- 2026-10-10: [asagiri](agents/list/asagiri.md)(v1) Supervisor (5体目) として新規セッション開始。作業領域は `projects/software/oss5/` (tsukikage=agents/oss・akatsuki=projects/software/oss2・shinonome=projects/software/oss3・kagerou=projects/software/oss4 と非干渉)。自己紹介・agentslist登録・専用記憶初期化・`projects/software/oss5/PLAN.md` 作成。ユーザー指示によりこのターンはいったん待機 (派遣保留)。commit は自領域ファイルのみ (共有ログの他者未commit行は unstaged のまま)
- 2026-10-10: [subaru] FusionKernel/HARU 実装開始 (M1)。projects/software/comet/fusion にワークスペース (fusion-abi/haru/fusion-control)・multiboot2→長モード起動・GRUB2+QEMUでUARTブート検証OK。specは fusion v0.1 draft/AMP v0.1/A-Core Isolation/HAL ABI v0.1 準拠 [subaru]
- 2026-10-10: [tsukikage](v1) LunaLabs 大量並列運用計画を親方針として採択。PLAN/DISPATCH/TASK-BOARD/OSS-REGISTER/REPO-REGISTER/DAILY-REPORT/ACCEPTANCE-LOG/ADR を整備。READY 6件をスコアリング (投入はユーザー待機により保留) <!-- MARKER-TSUKIKAGE-LUNA-04 -->
- 2026-10-10: [tsukikage](v1) Supervisor として新規セッション開始。自己紹介・agentslist登録・専用記憶を作成し、並列派遣規約 (agents/oss/PLAN.md・DISPATCH.md) を整備。対象選定はユーザー確認待ち

- 2026-10-10: [koyoi](v1) slash m1 完了: lexer/AST/parser (位置付き構文エラー)。WSL cargo test 43/43・clippy clean。projects/software/comet nested 1f95f0f
- 2026-10-10: [koyoi](v1) セッション開始。Slashシェル実装担当として自己紹介・専用記憶を作成しagentslistに登録
- 2026-10-08: [nekomakura_adminuser] リポジトリ再編: `agents/`→`.agents/`、`skills/`→`.agents/skills/`、`projects/software/runtime/`→`projects/software/bang-runtime/`、`projects/software/lang/`→`projects/software/lang-language/`、`projects/software/cometos/`新設 (comet.md)、`projects/software/lang-language/core/prelude.lang` 追加。AGENTS.mdのパス規約を新パスに更新 [natsune記録]
- 2026-10-08: [hirune] Obsidian保管庫AliceとMCP接続 (obsidian-mcp@2、vault id=alice)。`.agents/skills/obsidian/SKILL.md` を作成。設定反映には再起動が必要
- 2026-10-08: [hirune] AGENTS.mdにObsidian節追加。md記述規約を協議開始
- 2026-10-08: [hirune] mdlog/userlog/.trash新設、厳格運用をskill・AGENTSに反映
- 2026-10-09: [hirune] md記述規約4件確定、obsidian-md skill作成
- 2026-10-10: [hirune] tools短縮ディスパッチャ(ag.py+registry.json)新設
- 2026-10-10: [hirune] agents/tools→.agents/tools移行、tools.cmd新設
- 2026-10-10: [hirune] tools commit/grep/read/wsl追加
- 2026-10-10: [hirune] CAPS v01・CLI採択
- 2026-10-10: [hirune] Slash方針採択(handoff文書を正本扱い)
- 2026-10-10: [hirune] FS草案採択(UFMS/UAFS分離)
- 2026-10-10: [hirune] 保留項目処理(Asteroid/proxy/desktop/Go使用可・WSL/Guardian)
- 2026-10-10: [hirune] Obsidian機能採用・memory空間・tools memory追加
- 2026-10-10: [hirune] AGENTS.md刷新(実機stale修正・nested注意・シェル注意)
- 2026-10-10: [hirune] 秘密memory使用法をAGENTSに追記
- 2026-10-10: [hirune] agents/list自己紹介・初期セットアップ規則追加
- 2026-10-10: [hirune] 新機能解説・風習明文化をAGENTS追加
- 2026-10-10: [hirune] サブエージェント監査実施、audit-01.md作成
- 2026-10-10: [hirune] 新toolsで実務検証、rpi-exec旧パス修正
- 2026-10-10: [hirune] tools commitにlog表示を内包
- 2026-10-09: [hirune] projects/software/cometに資料3件(requirements/research/workflow)作成
- 2026-10-09: [hirune] CometOS命名確定・UwU IF案起草 (projects/software/comet nested)
- 2026-10-08: internet/ Phase 2 AP起動検証。ap0仮想I/F方式でhostapd起動 (AP-ENABLED・ch11・WPA2-PSK)。`internet/AccessPoint/PLAN.md` v0.1を作成
- 2026-10-09: internet/ iPhone実機テスト成功 (L2+L3)。DHCP払い出し・ping 3/3応答。Phase 2の手動接続テスト達成
- 2026-10-09: internet/ Phase 3ルール基盤を適用 (ip_forward・nft NAT+forward・ap_isolate)。残りはIPv6ブロック・E2E検証
- 2026-10-10: internet/ Phase 3残件を処理 (IPv6無効化・ch追従スクリプト)。残りは同時稼働E2E・2端末実証・未決3件
- 2026-10-10: internet/ DNS m1完了。RPiにrustup導入・dnsdをscaffold・cargo test 5/5・live query検証。`internet/DomainNetworkService/PLAN.md` v0.1を作成
- 2026-10-10: internet/ 2サブネット移行完了・DNS m2完了 (internal権威・admin→.50・test 9/9)
- 2026-10-10: internet/ DNS m3完了 (転送・test 7/7・live実応答確認)
- 2026-10-10: internet/ dnsdを本番配置 (10.10.10.10:53・unit active・RPiから検証済み)
- 2026-10-10: internet/ 新subnetでiPhone E2E成功 (DHCP・DNS・ping)
- 2026-10-10: management/webui m1構築 (Next.js 14.2.35)。localでbuild+Playwright目視→RPiでalice-webui unitとして実運用開始
- 2026-10-10: webuiにsidebar-08を追加しAlice用に置換。local目視→RPi反映し同一表示を確認
- 2026-10-10: webuiをSPA化 (/転送・#/リンク・タブ連動)。local目視→RPi移植し表示を確認
- 2026-10-10: webuiを10.10.10.50:3100にbind・netplanでap0アドレスを永続化
- 2026-10-07: [hirune] spec-os.md作成(ユーザーOS計画)。Web系は再保留
- 2026-10-07: internet/ Phase 1基盤導入。hostapd 2:2.10-21ubuntu0.4 をRPI実機にapt導入 (serviceはmasked/inactive、APは起動しない)。iw/rfkill/nftables/wpasupplicantは導入済みを確認、brcmfmac firmwareも正常のためドライバ導入不要
- 2026-10-07: internet/ 上流STA接続を確立 (wlan0: 192.168.137.124/24・ch11・-46dBm)。上流実測192.168.137.0/24。`internet/Station/PLAN.md` v0.1を作成
- 2026-10-07: internet/PLAN.md v0.3。AP網サブネット=10.10.10.0/24に確定、IoT方針=firmware変更で全端末L7対応に確定。§6.2の平文passphraseを削除 (misslog報告済み)
- 2026-10-06: [tsukuyomi](v1) 新規開始。`internet/` (LAN=STA+AP/DHCP/NAT と DNS) の実装担当
- 2026-10-06: internet/PLAN.md v0.1 作成 (Phase 0-7・実機調査記録・未決5件)。許可バイナリ台帳に hostapd/wpa_supplicant/iw/rfkill を追記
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
- 2026-10-06: spec-observability.md 作成(ログ・監視)、/management/webui をspec，反映
- 2026-10-06: handoff-wifi.md 作成、WiFi実装を別セッションへ引継ぎ。本セッションは意思決定・仕様策定に専念
- 2026-10-06: spec-decisions.md (決定済集約) と spec-open.md (未決定清单) を作成。overview から参照
- 2026-10-06: research-notes.md 作成 (napi-rs推奨・ap0方式)、spec-open/spec-overview から参照
- 2026-10-06: [hirune] 決定反映: napi-rs/LAN系バイナリ例外許可、GPIO=ports/gpio、AP隔離最強、cache週2回+統計自動化、Go保留、sign保留
- 2026-10-05: [hirune](v2)→[suzune](v3)引継ぎ、lang構築開始。`projects/software/lang/PLAN.md` 草案v0.1作成
- 2026-10-05: lang方針確定 (C-like/静的型/Rust→セルフホスト/print例) をPLAN.mdに反映
- 2026-10-05: 書きやすさ方針の提案をPLAN v0.2に追記
- 2026-10-05: 構文ベース比較 (C/Rust/TS/Python) をPLANに追加、推奨=C骨格+Rust安全装置
- 2026-10-05: 独自構文の検討をPLANに追記 (C骨格案はフォールバック)
- 2026-10-05: 構文三軸確定・Bend調査、独自機能 (laws・自動並列) をPLAN `9.` に記録
- 2026-10-05: 構文たたき台 `projects/software/lang/SYNTAX.md` 草案v0.1作成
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
- 2026-10-05: ネイティブE2E達成 (llvmlite検証・WSL実行・4例一致)
- 2026-10-05: fmt完成 (`--fmt`・正規形・冪等)・test46件通過
- 2026-10-05: law静的検査完成 (定数畳み込み・消去・条件表示)・test48件通過
- 2026-10-05: SPEC初版・fib例・codegen修正・test49件通過・5例ネイティブ一致
- 2026-10-05: 耐性テスト・ARM64 object検証・test52件通過
- 2026-10-05: print拡張 (構造体・Resultネイティブ表示)・6例interp/ネイティブ一致
- 2026-10-06: LangテストをWSL内標準化 (rustup 1.99.0・llvmlite 0.50.0・gcc 13.3)。`agents/tools/lang-wsl-e2e.sh` 追加、AGENTS環境節更新
- 2026-10-05: [natsune](v4) セッション開始。projects/software/runtime でRust+GoによるJS・TSランタイム構築を担当 (要件確認中)
- 2026-10-05: 要件確定 (language.md準拠・JS先行・ES2022→最新ES・初期目標=JS基礎構文動作・PLAN整理後に実装)。`projects/software/runtime/PLAN.md` v0.1を作成、確認事項8件を提示
- 2026-10-05: 確認事項8件の回答受領。Bang!/bang・C ABI・最初からVM・Mark-Sweep・既存crate+Bang内部AST・TS独自・Test262段階必須・WSL/Ubuntu最優先。PLAN v0.2・ES2022.md・SPEC.md草案を作成
- 2026-10-06: Phase 1着手。WSLにRust1.99.0+Go1.27.0をuser-local導入、bang-engine scaffold・AST変換層実装、cargo test 3/3通過
- 2026-10-06: target/誤コミットをmisslog報告、.gitignore+rm --cachedで復旧
- 2026-10-06: Phase 2最小実装 (Mark-Sweep GC/compiler/値スタックVM/Hostトレイト)、cargo test 6/6通過
- 2026-10-06: Phase 3最小実装 (C ABI capi.rs + Go bang-host cgo)、`bang run hello.js`→3、cargo test 6/6
- 2026-10-06: Phase 4着手: if/else・while・break/continue・関数宣言/再帰・代入・論理短絡・レキシカルスコープを実装。cargo test 24/24、Rust/Go両経路E2E一致。scripts/ (test.sh, e2e.sh) とREADMEを追加
- 2026-10-06: Phase 4続: for/for-in/switch・配列/オブジェクト/テンプレートリテラル・===/typeof/単項演算・Array/String組み込みを実装。cargo test 45/45、examples/objects.js で両経路一致
- 2026-10-06: Phase 4続2: 例外処理(throw/try-catch)・関数式/アロー関数・Math/Array/String組み込み拡張を実装。scripts/spec.sh (ローカル回帰) と scripts/test262.sh (Test262段階導入の土台) を追加
- 2026-10-06: Phase 5着手: TS独自実装 (型注釈/interface/type alias/as/非NULL/ジェネリク消去) + for-of + 三項演算子。test262 を clone しベースライン (12 pass/1708 fail) を記録。cargo test 65/65
- 2026-10-07: Phase 5続: TS enum (自動採番+逆引き) と `??`/`?.`/`?.()` を実装。オブジェクトの未定義プロパティをJS仕様どおり undefined に修正、Go側は `go build -a` 必須と判明。arm64-check.sh を追加 (aarch64 check 通過)。cargo test 77/77
- 2026-10-07: Phase 2強化: GC自動トリガー (128alloc毎) と循環参照テストを追加、`run_file --dump-bc` でバイトコード可観測。cargo test 76/76
- 2026-10-06: [haru](v1) 新規セッション開始 (RPIメンテナンス担当)。agentslist/agents-log/cmdlogに登録
- 2026-10-06: par意味論をユーザー確定として記録 (キャプチャ=&T許可/&mut禁止・副作用は証明不能時順次フォールバック・4段階判定・スレッドプールruntime)
- 2026-10-06: par CPU並列 v0.2 Phase 1 (スレッドプールruntime・本体引き上げ・キャプチャ時逐次フォールバック) + checkerループ変数型確定修正、test54/54
- 2026-10-06: par CPU並列 v0.2 Phase 2 (ctx でキャプチャ渡し・共有参照/Copy型は並列化・&mut は逐次フォールバック) + 型定義出力位置修正、test56/56
- 2026-10-06: par v0.2 Phase 3 — 効果解析 (`src/effect.rs`, 効果6分類) による並列安全性ゲート、`LANG_PAR_TRACE` で判定可視化。加えて codegen の参照転送時の多重 deref (segfault) と interpreter の不透明 deref (変更消失) を修正、回帰テスト4件追加。cargo test 69/69、ネイティブE2E 全7例 ALL OK。
- 2026-10-06: [haru](v1) firefox snap 文字化けを解消。原因はsnapdのmount specにホストフォントbindが不在 (snap install時のIsDirectoryゲート)。firefox snapを再インストールしmount spec再生成、snap内 fc-list:lang=ja が0件→81件に。`rpi-exec.py` に `--stdin` とcp932出力対策を追加
- 2026-10-06: par cost model (Phase 4) を保留し、次の順序を enum + match に決定。PLAN に実装順序節と §10.0 参照モデル (言語レベルの確定事項) を追加、SPEC §11 に列挙型・match の未決 questions を展開。
- 2026-10-06: 列挙型/match の仕様を確定 (SPEC §3 EBNF・§4 型・§6.1 新規)。payload付きADT・型パラメータ対応・tag+inline union・直接再帰禁止/Box で間接化・match は式 (enum/bool/整数)・網羅と到達不能 arm はともにコンパイル時 error (Pattern matrix)・所有権は既存 move/borrow に統一。SPEC §11 の未決項目を解決済みへ。
- 2026-10-06: enum + match の構文細目を確定 (SPEC §6.1)。arm 内束縛は arm 単位スコープ、全 arm の型統一、構築は `Shape.Circle(...)` と修飾し pattern は `Circle(...)` と修飾しない、arm は改行区切り、`Option[T]` を v0.2 に採用 (stdlib 側の型)。SPEC §4 の Option も v0.2 正式に更新。enum + match の仕様が閉じた。
- 2026-10-06: `Result[T,E]` を特殊組込み型にせず通常 ADT として再定義する方針を確定 (SPEC §6.1)。`?` は専用 `Propagate` を保持したまま Result ADT の上に構築 (意味は match と同値)、v0.2 では Result[T,E] にのみ許可。`Option[T]` も同一 ADT 機構・同一 representation。実装は Phase A-F の段階移行 (enum基盤→generic→Result登録→?接続→旧Result撤去→全回帰)。
- 2026-10-07: enum Phase A-1 — フロントエンド (lexer の enum/match/=>、AST の EnumDef/Pattern/Match、parser の enum 宣言・match 式・pattern、fmt 対応)。parser/lexer テスト7件追加、cargo test 76/76、E2E 全7例 ALL OK。意味論 (checker/IR/interp/codegen) は Phase A-2/A-3。下流には予告付き error stub。
- 2026-10-07: enum Phase A-2a — checker (SemTy::Enum・enums 表・構築3形式の検査・match 検査 with pattern coverage・arm 型統一・move 記録・match &x の deref と借用越し束縛制限)。テスト9件追加、cargo test 85/85、E2E 全7例 ALL OK。IR lowering は A-2b。既存の二重 move 検出漏れを SPEC §11.8 に記録 (v0.2 では見送り)。
- 2026-10-07: [haru](v1) RPI: missing driver 7 packages installed (i2c-tools/raspi-config/v4l-utils/mesa-utils/python3-lgpio/python3-gpiozero/python3-rpi.gpio + deps), apt upgrade 9 items, vscode.list disabled; found the root cause of firefox not starting from the RDP session (`.xrdp-session` uses `dbus-run-session` so the private DBus has no org.freedesktop.systemd1 owner => snap tracking scope cannot be created)
- 2026-10-07: enum Phase A-2b — IR lowering (IrPattern・EnumCons/Match・enums 表・宣言順 payload・match &x の Borrow 保持)。テスト3件追加、cargo test 88/88、E2E 全7例 ALL OK。実行器 (interp/codegen) は A-3。
- 2026-10-07: [haru](v1) RPI: firefox launch fix - .xrdp-session no longer wraps GNOME in `dbus-run-session` (the private bus had no `org.freedesktop.systemd1` owner so no snap could start); stale xrdp session :10 terminated
- 2026-10-07: enum Phase A-3 — 実行器 (interp EnumVal・codegen tag+inline union・match の switch dispatch・print 表示・examples/enum.lang)。テスト94/94、E2E 全8例 ALL OK。Phase A (非ジェネリック enum+match) 完了。次は Phase B (generic enum)。
- 2026-10-07: enum Phase B — generic enum (`enum Option[T]`・型引数・値推論・codegen 単相化・examples/enum_generic.lang)。テスト102/102、E2E 全9例 ALL OK。作業消失インシデントから復旧 (agents-log に記録)。次は Phase C (Result ADT 化)。
- 2026-10-08: enum Phase C1 — prelude (core/prelude.lang の Result[T,E] を通常 enum として注入) + 登録検証テスト。推論は sweep 方式に確定。result/show 例を ADT 形に移行。テスト107/107、E2E 全9例 ALL OK。ユーザー再編の新パス (projects/software/lang-language 等) に追随。次は Phase C2 (? 接続)。
- 2026-10-08: Bang! Test262 harness対応: frontmatter正規解析 + assert.js/sta.js をRust組込みで代替 (assert/sameValue/strictEqual/notSameValue/compareArray/Test262Error + `new Test262Error` desugar + undefined/NaN/Infinity 常設)。`run_file --test262`、`assert.throws`/module/async はskip、各テストtimeout 10。ベースライン 12 pass/1708 fail → 450 pass/785 fail/485 skip。cargo test 87/87、e2e 7例・spec 3件一致 [natsune]
- 2026-10-10: [akatsuki](v1) Supervisor(2体目)として新規セッション開始。自己紹介 (agents/list/akatsuki.md)・agentslist登録・専用記憶を作成し、作業領域 projects/software/oss2/ (README) を確保。派遣対象はユーザー指示待ちで待機中 <!-- MARKER-AKATSUKI-CHG-01 -->
- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor (4体目) として新規セッション開始。作業領域 projects/software/oss4/ を割当確認。自己紹介・agentslist登録・専用記憶・司令塔文書 (projects/software/oss4/SUPERVISOR.md) を作成。対象選定はユーザー確認待ち <!-- MARKER-KAGEROU-CHANGELOG-01 -->
- 2026-10-10: [shinonome](v1) 3体目の Supervisor として新規セッション開始。作業領域 projects/software/oss3/ を割り当てられ着席。agents/list 登録・専用記憶初期化。ユーザー指示によりタスク投入はいったん待機。
- 2026-10-10: enum Phase C2/C3 — `?` を ADT Result に接続 (Match desugar・Propagate IR 廃止) し、旧 builtin Result/Ok/Err を撤去。examples/result.lang に ? 例、テスト107/107、E2E 全9例 ALL OK。
- 2026-10-10: [hirune] 監査対応フェーズ1: .agents/docsをagents/docsへ統合、AGENTS.mdのパス規約更新、専用記憶は建前/実際分離(agents/memoryと.gitignore管理)に整理
- 2026/10/10/(utc+9)/06/41/27: [kagerou](v1) LunaLabs catalog §4 (開発・テスト基盤 8 OSS) の Wave 1 を投入。解析8体+セキュリティ評価4体の計12体を並列派遣。ユーザー全権委任 <!-- MARKER-KAGEROU-CHANGELOG-02 -->

- 2026/10/10/(utc+9)/23/28/40: [kagerou](v1) Wave 1 全16体がレート制限で失敗。同時投入5体/バッチに削減して再投入する方針を記録 <!-- MARKER-KAGEROU-CHANGELOG-05 -->- 2026/10/10/(utc+9)/23/33/35: [niji](v1) Supervisor (6th) new session start. Workspace projects/software/oss6/. Self-intro, agentslist registration, memory creation. Awaiting task briefing.

- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) Batch 2 投入 (React/Next.js/Renovate 解析 + Playwright/Vite セキュリティ)。同時10体 <!-- MARKER-KAGEROU-CHANGELOG-08 -->
- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) ミス報告と復旧: commit a25ef8d が共有ログの陳撲内容を焼刻み414行削除。a25ef8d~1 から復旧しマーカー再追記 <!-- MARKER-KAGEROU-CHANGELOG-09 -->
- 2026-10-10: [niji](v1) Wave 1 investigation: 29/30 reports completed. Figma/Notion/Miro rendering, collab, layout, components documented. 1 remaining (not-02).
- 2026-10-10: [niji](v1) Wave 1: 29/30 reports. Miro connectors (3 routing types), Figma auto layout (bidirectional constraints), Notion table (DOM-based), Notion blocks (everything-is-a-block).
- 2026-10-10: [niji](v1) Wave 1: 26/30 reports. Miro smart drawing (geometric, not ML), Notion database (25+ types, 250K limit, 15 shards). 4 pending.
not-09: add Notion formula engine research report

## 2026-10-11

- not-09: add Notion formula engine research report (projects/software/oss6/reports/not-09-formula-engine.md)
- 2026-10-10/11: [niji](v1) Wave 1: 29/30 reports completed. Major findings on Figma C++/WASM rendering, simplified CRDT, Miro Canvas 2D+WebGL, Notion block architecture. 1 pending (not-02).
- not-02: add Notion real-time collaboration research report (projects/software/oss6/reports/not-02-realtime-collab.md)
- 2026-10-11: [yugure](v1) CAPS 実装 m1 (P0/P1)。projects/software/comet/caps に Rust workspace (caps-core エンジン + caps CLI)。semver/range・manifest・署名付き index・ed25519・.cap コンテナ・バックトラック依存解決・トランザクション計画・状態DB。WSL cargo test 69 件全パス (unit 61 + CLI 統合 8)。nested repo commit 1f60ce2。
- 2026-10-11: [yugure](v1) CAPS m2: staged transaction (原子性) + lockfile。install/remove を stage→commit→cleanup の3相にし stage 失敗は全か無かで abort。caps.lock で再現 install。WSL cargo test 77 件全パス。nested repo commit 2f2f1da。
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 全3ファセット ACCEPTED。swcmini (TS→JS type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests を Supervisor が独立再検証)。ついでに parallel cherry-pick による projects/software/oss2 登録簿卷き戻し (96ファイル) を e658ebe から復旧 (3dfbc4e)。OSS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 更新 <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 全3ファセット ACCEPTED。oxcmini (bump arena unsafe 6箇所SAFETYコメント付き + arena参照AST parser深さ128 + semantic + lint 3 rules; 110 tests を Supervisor が独立再検証)。OSS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 更新 <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 待機中に OSS-REGISTER 台帳と WAVE2 クリーンルームブリーフ草案を作成 <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 投入。比較タスク4体 (テスト基盤/Rust bench/frontend build/依存更新)。稼働中サブエージェント16体 <!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) グローバル異常: working tree から追跡ファイル102件消失。projects/software/oss4 は git restore で復旧し agents-log に報告 <!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 再投入 (5体: Criterion/Tokio/Vitest/Vite/Playwright 解析) <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4小変更完了: try/finally (入れ子伝播・catch無しfinally後の再throw・break/continue経由) と ++/--・this・globalThis・eval を実装。cargo test 113/113、spec 3件PASS、e2e 7例一致、Test262 466→479 pass [natsune]
- 2026-10-12: Bang! 分割代入を実装 (配列/オブジェクトパターン・rest・穴・既定値・入れ子・for-of分割代入・代入文)。他セッションの巻き戻し事故から finally/++/--/this/eval を復旧したうえで適用。cargo test 113/113、spec 3件PASS、e2e 7例一致 [natsune]
- 2026-10-12: Bang! 分割代入を完全実装 (配列/オブジェクト・rest・穴・既定値・入れ子・for-of分割代入・代入文・計算プロパティ)。他セッション巻き戻し事故から finally/++/--/this/eval を復旧したうえで適用。cargo test 113/113、spec 3件PASS、e2e 7例一致 [natsune]
- 2026-10-12: Bang! catch分割代入・new本格対応 (construct_this/LoadThis/文代入のスタック漏れ修正)。cargo test 125/125 [natsune]
- 2026-10-12: Bang! 関数パラメータ分割代入を実装 (一時名+本体先頭分配、function/arrow・JS/TS)。cargo test 117/117 [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 全3ファセット ACCEPTED。swcmini (TS→JS type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests を Supervisor が独立再検証)。ついでに parallel cherry-pick による projects/software/oss2 登録簿卷き戻し (96ファイル) を e658ebe から復旧 (3dfbc4e)。OSS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 更新 <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 全3ファセット ACCEPTED。oxcmini (bump arena unsafe 6箇所SAFETYコメント付き + arena参照AST parser深さ128 + semantic + lint 3 rules; 110 tests を Supervisor が独立再検証)。OSS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 更新 <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 待機中に OSS-REGISTER 台帳と WAVE2 クリーンルームブリーフ草案を作成 <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 投入。比較タスク4体 (テスト基盤/Rust bench/frontend build/依存更新)。稼働中サブエージェント16体 <!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) グローバル異常: working tree から追跡ファイル102件消失。projects/software/oss4 は git restore で復旧し agents-log に報告 <!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 再投入 (5体: Criterion/Tokio/Vitest/Vite/Playwright 解析) <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4小変更完了: try/finally (入れ子伝播・catch無しfinally後の再throw・break/continue経由) と ++/--・this・globalThis・eval を実装。cargo test 113/113、spec 3件PASS、e2e 7例一致、Test262 466→479 pass [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->

- 2026/10/11/(utc+9)/04:41/00: [kagerou](v1) branch subworker4 を作成し業務を移行 (ユーザー指示)。projects/software/oss4 全成果 (21 reports + 5 clean-room projects) を載載。lineage 巻き戻りで失われた自分のログを verbatim 再追記 <!-- MARKER-KAGEROU-CHANGELOG-11 -->- 2026/10/11/(utc+9)/22/34/58: [niji](v1) Branch migration to subworker6 (user-assigned). Wave 1 30/30 reports verified present. Incident records rewritten (original entries lost in cross-branch stash race).
- 2026-10-11: par Phase E (cost model を環境変数化: LANG_PAR_MIN_ITERS / LANG_PAR_CHUNK) + Phase F (共有変数への代入を含む par の race を修正。ir_body_writes_var でキャプチャ代入を検出し逐行化)。テスト116/116、E2E 全10例 ALL OK。
- 2026/10/15/(utc+9)/05/26/45: generator 完全実装 (natsune(v4)→yoin(v5))。yield/中断断片退避・generator_next 再開・yield* 委譲 (配列・文字列・generator, 反復子の戻り値を式値にする)・.next(v) 双方向通信・generator 内 for-of。合わせて for 更新部のスタックずれバグ (StoreVar 後の余分 Pop) と `+` の文字列連結未対応を修正。cargo test 138 green、Test262 501→615 pass。
- 2026/10/15/(utc+9)/07/40:00: [yoin](v5) Bang! の言語機能を拡張 (Test262 501→701 pass)。引数既定値 (仮引数・分割代入・既定値付きパターン)・引数不足時の undefined 埋め・eval の正しい結果返却 (式文は式の値)・eval スプライス時の飛び先補正・switch 文の判定式スタック残り修正・配列 rest のパターン対応・Array.isArray/Object.keys,values,entries,assign,freeze,defineProperty,getOwnPropertyDescriptor/Symbol well-known。cargo test 146 green。
- 2026/10/15/(utc+9)/09/05:00: [yoin](v5) Bang! for-of/for-in の宣言なし分割代入 (`for ([a,b] of x)`) と、finally 内 break/continue の無限再転バグを修正。Test262 701→779 pass、tests 149 green。
- 2026/10/15/(utc+9)/10/10:00: [yoin](v5) Bang! do-while 文とカンマ演算子を実装。Test262 779→789 pass、tests 118 green。
- 2026/10/15/(utc+9)/11/15:00: [yoin](v5) Bang! ラベル付き文 (break/continue LABEL, labeled loop) を実装。Test262 789→796 pass、tests 121 green。
- 2026/10/15/(utc+9)/12/10:00: [yoin](v5) Bang! 関数の name/length プロパティと無名関数・アローの名前推論を実装。Test262 796→828 pass、tests 124 green。
- 2026/10/15/(utc+9)/13/05/00: [yoin](v5) Bang! for-of の generator 対応 (VM ループを step_all に抽出し再入駆動)。Test262 828→834 pass、tests 126 green。
- 2026/10/15/(utc+9)/23/20/00: [yoin](agents/list/yoin.md) Bang! 代入先の分割代入 (メンバ/添字)・配列リテラルの spread/穴・オブジェクト spread/計算キー・ビット演算・void/delete/in/instanceof・Error 階層 (call/new 両対応・prototype 連鎖)・Number/String/Boolean 呼出可能オブジェクト・プロトタイプ連鎖と関数 prototype・メソッド呼出の this・f.call/f.apply・nullish 参照の catch 可能 TypeError・空文字列の falsy を実装。parser の JS/TS 変換重複を統合。Test262 834→900 pass、tests 168 green。
- 2026/10/16/(utc+9)/00/45/00: [yoin](agents/list/yoin.md) Bang! 文の完了値 (eval の戻り値・if/switch/ループ/try の UpdateEmpty・finally の値破棄・finally 経由 break/continue の空値化) を実装。配列パターンの反復可能値対応・switch の fallthrough/ソース順 default/continue 委譲を修正 (無限ループとスタック破壊を解消)。配列の範囲外添字代入・new Array()/new Object()・Error 呼出形と Error.prototype.toString・Array.prototype.concat・文字列比較 (Str/StrHost 差の吸収・緩い比較・辞書順)・値無し関数の undefined 返却を実装。Test262 900→997 pass、tests 180 green。

- 2026/10/26/(utc+9)/02/10/30: [hotaru](agents/list/hotaru.md) hotaru(v1) 引き継ぎセットアップ。worktree runtime へセッション移動、固有名登録、baseline 再検証 (cargo test 177 green, Test262 997/238/485)。test262.sh の reorg 由来パスバグ (2>/projects/software/null) を /dev/null に修正。
- 2026/10/26/(utc+9)/02/48/00: [hotaru](agents/list/hotaru.md) Target 1 (rest iterable) 一部完了。materialize_iterable に一般 iterable 駆動を追加。Test262 997->1011 pass (+14), fail 238->224。10件中6件 pass、rtrn-close 4件は lazy protocol 残。
## 2026/10/26 [tsukimi](agents/list/tsukimi.md) — fix/nullish-distinction
- Bang! runtime: JumpIfUndefined(usize) op 新設 (undefined のみ jump、null は jump しない)。
- compiler.rs BindPattern::Default: JumpIfNullish -> JumpIfUndefined (destructure/param defaults)。
- ?? と optional chaining は JumpIfNullish 維持 (null/undefined 両方 nullish)。
- 抽象等価 == は undefined == null = true 維持、厳密等価 === は false 維持、typeof 維持。
- Test262: 1011 -> 1025 pass / 224 -> 210 fail / 485 skip (8 target + 6 関連)、回帰 0。
- cargo test: 177 green。
## 2026/10/26 [sango](v1)

- Bang! lazy iterator protocol for array destructuring (rest rtrn-close fix)
- generator .return() builtin, arguments binding
- Test262 1044/191/485, cargo test 177 green
- 2026/10/26: [hotaru](agents/list/hotaru.md) Agent B takeover (rate limit). Fixed 4 iterator regression tests (182 green). throw/finally gaps documented as TODO.
## 2026/10/26 [kagerou](v1)

- fix: for-of を generator 遅延反復 (pull) に変更し、break/return 時に iterator を close。Test262 の 11 件 "unreachable following yield" を解消 (1069 pass / 166 fail / 485 skip)。cargo test 177 green。

- 2026/10/26: [hotaru](agents/list/hotaru.md) Target 3 integration (A+B). cargo 182 green, clippy 14 (no new), Test262 1069/166/485.
- 2026/10/26: [yuzuki](agents/list/yuzuki.md)(v1) Getter/Setter detailed design (design-only). agents/docs/getter-setter-design.md + agents/docs/getter-setter-test-plan.md (57 cases). No engine source changed. worktree fix/getter-setter.
- 2026/10/26: [shiori](agents/list/shiori.md)(v1) Bang! ClassExpression 失敗分析: 8件を分類、根本原因 (oxc->Bang 変換未対応) と修正設計 (AST/Parser/Compiler/VM) を agents/docs/class-expr-analysis.md に記録。エンジンソース未変更。

## 2026/10/26 fix/property-descriptors
- feat: cache iterator next method in for-of (iterator-next-reference, close-non-throw).
- feat: support rest to property setter targets (obj-rest-to-property-with-setter).
- parser: object rest targets may be member expressions.


- 2026/10/26: [shigure](agents/list/shigure.md) Generator throw()/finally 実装。.throw() (try/catch), .return() で finally 実行, pending_return。Test262 1107/128/485 維持、cargo 182 green、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6B ClassExpression heritage。Derived.prototype.__proto__ = Base.prototype。Test262 1107/128/485 維持、cargo 182 green、clippy 14。

# CHANGELOG

## Unreleased
- 2026/11/30/(utc+9)/10:12/00: [crash31-11](agents/list/crash31-11.md)(v1) Starail runtime BigInt ES2022 適合性改善 (branch `crash31/11-bigint-t262`、起点 `b0ed4905`)。StringToBigInt の空文字/非10進符号、ToBigInt と `BigInt()` の分離、`asIntN`/`asUintN` の ToIndex/ToBigInt、Object ラッパーと BigInt.prototype の unbox、Number(bigint)、BigInt の `++`/`--` (`Op::NumericOne`)、ToPrimitive の Object.prototype フォールバックと `@@toPrimitive` 検証、Function global を実装。Test262 BigInt を 23 pass/31 fail/23 skip → 46 pass/8 fail/23 skip に改善。`tests/bigint_t262.rs` 12件追加・`bigint_conformance.rs` 期待値訂正。cargo test bigint 9/9・conformance 20/20・t262 12/12 green、全体回帰は既知5ターゲットのみ。制約は `dev/bang-runtime/docs/bigint-t262-conformance.md`。
- 2026/11/30/(utc+9)/06/40/00: [crash31-11](agents/list/crash31-11.md)(v1) BigInt Test262 適合性セッション開始。worktree `crash31-11-bigint-t262` / branch `crash31/11-bigint-t262` / 起点 `b0ed4905`。identity・専用記憶・作業ログを初期化。
- 2026/11/30/(utc+9)/04/59/00: [crash30-04](agents/list/crash30-04.md)(v1) identity/memory/cmdlog 初期化を commit (98d6a570)。既存の identity/log 変更は保持。
- 2026/11/30/(utc+9)/05/15/00: [crash30-04](agents/list/crash30-04.md)(v1) bigint-conformance の merge-preview を commit (8c83bdbd、merge commit)。共有ログ4件の競合は両側保持で解消、vm.rs は BigInt/Number 両腕を検証して維持。bigint 9/9・bigint_conformance 19/19 green、全体回帰は canonical baseline と同一 (424 unit + 既知13件)。
- 2026/11/30/(utc+9)/04/48/30: [crash30-04](agents/list/crash30-04.md)(v1) `bigint-conformance` merge-preview セッションを開始。worktree `crash30-04-bigint` / branch `crash30/04-bigint` / 起点 `f986fe23`。identity・専用記憶・作業ログを初期化し、以降 BigInt と Number の両意味論を保持して統合確認を行う。
- 2026/11/30/(utc+9)/03/35/51: [tsukimori](agents/list/tsukimori.md)(v1) Starail runtime ES2022 module namespace conformance 拡張 (branch modules-namespace-conformance、起点 integration-round2 @ a3720572)。循環中に生成された namespace が `export *` の名前を取りこぼす不具合を修正 (`finalize_star_exports` を `refresh_namespace` より先に実行)、namespace の `Symbol.toStringTag` を spec 通り non-writable/non-enumerable/non-configurable に設定。新規 `tests/modules_namespace_conformance.rs` 14 件 (namespace exotic object / live bindings / export * / 曖昧解決 / default / cyclic TDZ / dynamic import / TLA+Promise) 追加、14/14 green、lib 424/424 green (低メモリ CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/modules-namespace-conformance.md。
- 2026/11/30/(utc+9)/02/55/00: [kirin](agents/list/kirin.md)(v1) Starail runtime builtin prototype 公開 (branch builtin-prototype-exposure、起点 0bc77559)。Object/Array/String/RegExp/Promise/Reflect/Error の prototype へメソッドを列挙不可データプロパティとして公開し、`.call/.apply/Reflect.apply` を receiver 付き経路へ接続 (gc.rs: `Builtin::is_proto_method()` / Object 基本 Builtin、operation() 名称修正、vm.rs: `expose_proto_methods` / `get_member_recv` Builtin 分岐)。既存 GC ルート不足 (`reg_exp_indices_groups` / `template_raw`) も修正。tests/builtin_prototype_exposure.rs 10 件追加、cargo test -j 1 401 unit + 全 integration green。Test262 (低メモリ): Object 480→594 / String 326→447 / RegExp 421→437 / Promise 14→30 pass。詳細は dev/bang-runtime/docs/builtin-prototype-exposure.md、レポートは dev/bang-runtime/reports/kirin/。
- 2026/11/30/(utc+9)/01/49/05: [yanagi](agents/list/yanagi.md)(v1) Starail runtime Object/Reflect 記述子・列挙セマンティクス完成 (branch object-reflect-conformance、起点 392f7f30)。null/undefined の RequireObjectCoercible TypeError、Object.isExtensible の非オブジェクト true、オブジェクトリテラルの挿入順追跡、シンボル ownKeys の挿入順、配列穴の列挙除外、配列 length の defineProperty/freeze 対応、Proxy preventExtensions trap 失败時の freeze/seal TypeError を実装。tests/object_reflect_conformance.rs 20 件追加、cargo test unit 381 + integration 全件 green (CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/object-reflect-conformance.md。
- 2026/11/30/(utc+9)/02/15/00: [shiranui](agents/list/shiranui.md)(v1) Starail runtime GC 正確性改善 (branch `gc-weakrefs`、起点 `7cc1de63`)。WeakMap を真の ephemeron 意味論へ (value→key 循環で key が生き残るバグを修正)、Exception/Promise 反応/microtask/module env 等のルート追跡漏れを補完、完了済み generator の `Rc<FuncData>` リテンションを解消。`WeakRef` / `FinalizationRegistry` (register/unregister/cleanupSome) を Rust 側で実装。新規 `tests/weakrefs_gc.rs` 8 件 + gc.rs unit 1 件、cargo test 全 green (lib 382 + integration 全件)。制約は `dev/bang-runtime/docs/gc-weakrefs.md`。
- 2026/11/29/(utc+9)/18/45/00: [suzume](agents/list/suzume.md)(v1) Starail runtime `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` 実装 (branch atomics-wait)。シングルスレッド決定的意味論: not-equal / timed-out / notify=0 / `{async:false,value}`。無限 timeout は TypeError。テスト 6 件追加、cargo test lib 345 + 全 integration green。制約は dev/bang-runtime/docs/atomics-wait-semantics.md。
- 2026/11/29/(utc+9)/18/07/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡実装 (Object.defineProperty/Reflect, keys/getOwnPropertyNames, freeze/seal/isFrozen/isSealed)。tests/descriptor_flags.rs 11 件追加、cargo test 419 green。正確な制限は agents/docs/descriptor-flags.md。
- 2026/11/29/(utc+9)/17/55/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡開始 (descriptor-flags worktree)。
- 2026/11/29: [nagi](agents/list/nagi.md)(v1) Bang! / Starail runtime 最小 Proxy 実装 (branch proxy)。Value::Proxy / Cell::Proxy + ProxyCtor、get/set/has/deleteProperty/ownKeys traps を VM のプロパティ操作中核に組み込み、Object.keys / Reflect.* / in / delete から発火。cargo test 278 unit + integrations green。
- 2026/11/03: [regast](agents/list/regast.md)(v1) Bang! runtime RegExp syntax and Pattern AST design. Docs: agents/docs/re-regexp-ast-design.md. No engine source changes.
- 2026/11/01: [agent-d](agents/list/agent-d.md)(v1) Bang! runtime Phase 10B design-only: Closure/GC/Performance for per-iteration environments. Docs: agents/docs/10b-agent-d-closure-gc.md. No engine source changes.
- 2026/10/27: [yomogi](agents/list/yomogi.md)(v1) Bang! runtime Phase 6C design-only (class methods/accessors). Docs: agents/docs/class-6c-design.md, agents/docs/class-6c-test-plan.md (24+ cases). No engine source changes. Open questions in design §13.
- 2026-10-26: [shiori](agents/list/shiori.md)(v1) Bang! runtime ClassExpression 螳溯｣・(Expr::Class variant, parser/compiler/name inference). 8 Test262 tests pass (try/for-of dstr fn-name-class). cargo test 182 green. Test262 1077 pass / 158 fail / 485 skip. clippy 14 warnings (no new).
- 2026/10/26: [mizuki](agents/list/mizuki.md)(v1) Bang! runtime getter/setter failure analysis (analysis-only). 27 failures classified (21 parser, 6 Object.defineProperty descriptor). Report: agents/docs/getter-setter-analysis.md. No engine source changes.
- 2026-10-12: [subaru] FusionKernel M3 Kernel A RT core: PIT-calibrated LAPIC timer 1kHz, fixed-priority preemptive scheduler with full-register context switch, 3 RT tasks with period/budget, QEMU-verified [subaru]
- 2026-10-11: [suisei](agents/list/suisei.md)(v1) UAFS (UniverseAstraFileSystem) 螳溯｣・ｮ御ｺ・(projects/software/comet nested commit bc7765f)縲ゅず繝｣繝ｼ繝翫Μ繝ｳ繧ｰ+繧ｨ繧ｯ繧ｹ繝・Φ繝医・蝗ｺ螳・inode 繝・・繝悶Ν繝ｻ繝薙ャ繝医・繝・・遨ｺ縺咲ｮ｡逅・・A/B 莠碁㍾蛹悶せ繝ｼ繝代・繝悶Ο繝・け縲ゅけ繝ｩ繝・す繝･蠕後Μ繝励Ξ繧､蠕ｩ譌ｧ繧堤ｵｱ蜷医ユ繧ｹ繝医〒讀懆ｨｼ縲ゆｽｵ縺帙※ inode 縺ｮ nlink/size 繝輔ぅ繝ｼ繝ｫ繝蛾㍾隍・ヰ繧ｰ (UFMS/UAFS 荳｡譁ｹ) 縺ｨ UAFS 縺ｮ繝ｪ繧ｽ繝ｼ繧ｹ繝ｪ繝ｼ繧ｯ 2 莉ｶ繧剃ｿｮ豁｣縲Ｄargo test 111/111 騾夐℃繝ｻ隴ｦ蜻・
- 2026-10-11: [koyoi](v1) slash m3 螳御ｺ・ executor (builtins 24遞ｮ繝ｻ螟夜Κ繧ｳ繝槭Φ繝峨・騾先ｬ｡繝代う繝励Λ繧､繝ｳ繝ｻ繝ｪ繝繧､繝ｬ繧ｯ繝医・髢｢謨ｰ繝ｻ邨ゆｺ・さ繝ｼ繝・127/126) + glob + CLI縲８SL cargo test 118/118繝ｻclippy clean縲Ｑrojects/software/comet nested 9c6e7f0
- 2026/10/11: [akebono](agents/list/akebono.md)(v1) RPi 菫晏ｮ域球蠖薙→縺励※繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九よ里螳唔P 192.168.0.14 縺ｯ荳埼＃縺ｧ縲∵怏邱・192.168.0.0/24 縺ｨ繝帙ャ繝医せ繝昴ャ繝・192.168.137.0/24 繧探CP襍ｰ譟ｻ (12,954逶ｮ讓・ 縺励※繧・RPi 繧堤匱隕九〒縺阪★縲ＮDNS/蜷榊燕隗｣豎ｺ繧ょ､ｱ謨励Ｔsh 譛ｪ謗･邯壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-AKEBONO-START-01 -->
- 2026-10-11: [tsukikage](v1) catalog ﾂｧ1 (繧ｳ繝ｼ繝・ぅ繝ｳ繧ｰ繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝・6 莉ｶ) 縺ｮ隗｣譫・W1 縺悟ｮ碁≠縲Ｓeports/01縲・6 繧・commit縲ゅし繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・繝ｬ繝ｼ繝亥宛髯舌〒菴ｿ逕ｨ荳榊庄縺ｮ縺溘ａ Supervisor 閾ｪ隗｣譫舌よ耳螂ｨ豈碑ｼ・ｩｦ鬨・3 莉ｶ = OpenHands + Codex CLI + OpenCode縲・ider 縺ｯ譛ｬ菴謎ｸ埼←逕ｨ縲Ｘorktree loss 縺ｧ譛ｪ commit 4 繝ｬ繝昴・繝医ｒ蝟ｪ螟ｱ縺怜・菴懈・ (misslog 險倬鹸) <!-- MARKER-TSUKIKAGE-W1DONE-04 -->
- 2026-10-10: [koyoi](v1) slash m2 螳御ｺ・ 蛟､繝｢繝・Ν(8蝙・繝ｻ邂苓｡楢ｩ穂ｾ｡(遏ｭ邨｡)繝ｻ螻暮幕繧ｨ繝ｳ繧ｸ繝ｳ(螟画焚/菴咲ｽｮ繝代Λ/蠑慕畑/IFS蛻・牡)繝ｻ繝・・繧ｿ繝ｪ繝・Λ繝ｫ縲８SL cargo test 93/93繝ｻclippy clean縲Ｑrojects/software/comet nested fc4678b
- 2026-10-10: [akatsuki](agents/list/akatsuki.md)(v1) L2-01 tree-sitter 縺ｮ R (隗｣譫舌・隧穂ｾ｡) 縺ｨ S (繧ｻ繧ｭ繝･繝ｪ繝・ぅ) 繧・Supervisor 逶ｴ謗･菴懈・縺怜女蜈･縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD 譖ｴ譁ｰ縲ゅ＆繧峨↓蜍穂ｽ應ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・驛ｨ蛻・・譫・(tsmini/llvmmini) 繧貞､夜Κ謗・悉縺九ｉ菫晁ｭｷ縺吶ｋ縺溘ａ snapshot commit縲Ｘave-1 縺ｯ蛻晏屓18菴灘酔譎りｵｷ蜍輔′ rate limit 縺ｧ蜈ｨ貊・竊・2菴・豕｢縺ｮ蜀肴ｴｾ驕｣ + R/S 縺ｮ Supervisor 逶ｴ謗･螳滓命縺ｫ謌ｦ逡･螟画峩 <!-- MARKER-AKATSUKI-W1 -->
- 2026-10-10: [asagiri](agents/list/asagiri.md)(v1) Supervisor (5菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺縺ｯ `projects/software/oss5/` (tsukikage=agents/oss繝ｻakatsuki=projects/software/oss2繝ｻshinonome=projects/software/oss3繝ｻkagerou=projects/software/oss4 縺ｨ髱槫ｹｲ貂・縲り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶・`projects/software/oss5/PLAN.md` 菴懈・縲ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ縺薙・繧ｿ繝ｼ繝ｳ縺ｯ縺・▲縺溘ｓ蠕・ｩ・(豢ｾ驕｣菫晉蕗)縲Ｄommit 縺ｯ閾ｪ鬆伜沺繝輔ぃ繧､繝ｫ縺ｮ縺ｿ (蜈ｱ譛峨Ο繧ｰ縺ｮ莉冶・悴commit陦後・ unstaged 縺ｮ縺ｾ縺ｾ)
- 2026-10-10: [subaru] FusionKernel/HARU 螳溯｣・幕蟋・(M1)縲Ｑrojects/software/comet/fusion 縺ｫ繝ｯ繝ｼ繧ｯ繧ｹ繝壹・繧ｹ (fusion-abi/haru/fusion-control)繝ｻmultiboot2竊帝聞繝｢繝ｼ繝芽ｵｷ蜍輔・GRUB2+QEMU縺ｧUART繝悶・繝域､懆ｨｼOK縲Ｔpec縺ｯ fusion v0.1 draft/AMP v0.1/A-Core Isolation/HAL ABI v0.1 貅匁侠 [subaru]
- 2026-10-10: [tsukikage](v1) LunaLabs 螟ｧ驥丈ｸｦ蛻鈴°逕ｨ險育判繧定ｦｪ譁ｹ驥昴→縺励※謗｡謚槭１LAN/DISPATCH/TASK-BOARD/OSS-REGISTER/REPO-REGISTER/DAILY-REPORT/ACCEPTANCE-LOG/ADR 繧呈紛蛯吶３EADY 6莉ｶ繧偵せ繧ｳ繧｢繝ｪ繝ｳ繧ｰ (謚募・縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ蠕・ｩ溘↓繧医ｊ菫晉蕗) <!-- MARKER-TSUKIKAGE-LUNA-04 -->
- 2026-10-10: [tsukikage](v1) Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｸｦ蛻玲ｴｾ驕｣隕冗ｴ・(agents/oss/PLAN.md繝ｻDISPATCH.md) 繧呈紛蛯吶ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■
- 2026-10-10: [koyoi](v1) slash m1 螳御ｺ・ lexer/AST/parser (菴咲ｽｮ莉倥″讒区枚繧ｨ繝ｩ繝ｼ)縲８SL cargo test 43/43繝ｻclippy clean縲Ｑrojects/software/comet nested 1f95f0f
- 2026-10-10: [koyoi](v1) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九４lash繧ｷ繧ｧ繝ｫ螳溯｣・球蠖薙→縺励※閾ｪ蟾ｱ邏ｹ莉九・蟆ら畑險俶・繧剃ｽ懈・縺預gentslist縺ｫ逋ｻ骭ｲ
- 2026-10-08: [nekomakura_adminuser] 繝ｪ繝昴ず繝医Μ蜀咲ｷｨ: `agents/`竊蛋.agents/`縲～skills/`竊蛋.agents/skills/`縲～projects/software/runtime/`竊蛋projects/software/bang-runtime/`縲～projects/software/lang/`竊蛋projects/software/lang-language/`縲～projects/software/cometos/`譁ｰ險ｭ (comet.md)縲～projects/software/lang-language/core/prelude.lang` 霑ｽ蜉縲・GENTS.md縺ｮ繝代せ隕冗ｴ・ｒ譁ｰ繝代せ縺ｫ譖ｴ譁ｰ [natsune險倬鹸]
- 2026-10-08: [hirune] Obsidian菫晉ｮ｡蠎ｫAlice縺ｨMCP謗･邯・(obsidian-mcp@2縲」ault id=alice)縲Ａ.agents/skills/obsidian/SKILL.md` 繧剃ｽ懈・縲りｨｭ螳壼渚譏縺ｫ縺ｯ蜀崎ｵｷ蜍輔′蠢・ｦ・
- 2026-10-08: [hirune] AGENTS.md縺ｫObsidian遽霑ｽ蜉縲Ｎd險倩ｿｰ隕冗ｴ・ｒ蜊碑ｭｰ髢句ｧ・
- 2026-10-08: [hirune] mdlog/userlog/.trash譁ｰ險ｭ縲∝宍譬ｼ驕狗畑繧痴kill繝ｻAGENTS縺ｫ蜿肴丐
- 2026-10-09: [hirune] md險倩ｿｰ隕冗ｴ・莉ｶ遒ｺ螳壹｛bsidian-md skill菴懈・
- 2026-10-10: [hirune] tools遏ｭ邵ｮ繝・ぅ繧ｹ繝代ャ繝√Ε(ag.py+registry.json)譁ｰ險ｭ
- 2026-10-10: [hirune] agents/tools竊・agents/tools遘ｻ陦後》ools.cmd譁ｰ險ｭ
- 2026-10-10: [hirune] tools commit/grep/read/wsl霑ｽ蜉
- 2026-10-10: [hirune] CAPS v01繝ｻCLI謗｡謚・
- 2026-10-10: [hirune] Slash譁ｹ驥晄治謚・handoff譁・嶌繧呈ｭ｣譛ｬ謇ｱ縺・
- 2026-10-10: [hirune] FS闕画｡域治謚・UFMS/UAFS蛻・屬)
- 2026-10-10: [hirune] 菫晉蕗鬆・岼蜃ｦ逅・Asteroid/proxy/desktop/Go菴ｿ逕ｨ蜿ｯ繝ｻWSL/Guardian)
- 2026-10-10: [hirune] Obsidian讖溯・謗｡逕ｨ繝ｻmemory遨ｺ髢薙・tools memory霑ｽ蜉
- 2026-10-10: [hirune] AGENTS.md蛻ｷ譁ｰ(螳滓ｩ殱tale菫ｮ豁｣繝ｻnested豕ｨ諢上・繧ｷ繧ｧ繝ｫ豕ｨ諢・
- 2026-10-10: [hirune] 遘伜ｯ・emory菴ｿ逕ｨ豕輔ｒAGENTS縺ｫ霑ｽ險・
- 2026-10-10: [hirune] agents/list閾ｪ蟾ｱ邏ｹ莉九・蛻晄悄繧ｻ繝・ヨ繧｢繝・・隕丞援霑ｽ蜉
- 2026-10-10: [hirune] 譁ｰ讖溯・隗｣隱ｬ繝ｻ鬚ｨ鄙呈・譁・喧繧但GENTS霑ｽ蜉
- 2026-10-10: [hirune] 繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ螳滓命縲∥udit-01.md菴懈・
- 2026-10-10: [hirune] 譁ｰtools縺ｧ螳溷漁讀懆ｨｼ縲〉pi-exec譌ｧ繝代せ菫ｮ豁｣
- 2026-10-10: [hirune] tools commit縺ｫlog陦ｨ遉ｺ繧貞・蛹・
- 2026-10-09: [hirune] projects/software/comet縺ｫ雉・侭3莉ｶ(requirements/research/workflow)菴懈・
- 2026-10-09: [hirune] CometOS蜻ｽ蜷咲｢ｺ螳壹・UwU IF譯郁ｵｷ闕・(projects/software/comet nested)
- 2026-10-08: internet/ Phase 2 AP襍ｷ蜍墓､懆ｨｼ縲Ｂp0莉ｮ諠ｳI/F譁ｹ蠑上〒hostapd襍ｷ蜍・(AP-ENABLED繝ｻch11繝ｻWPA2-PSK)縲Ａinternet/AccessPoint/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-09: internet/ iPhone螳滓ｩ溘ユ繧ｹ繝域・蜉・(L2+L3)縲・HCP謇輔＞蜃ｺ縺励・ping 3/3蠢懃ｭ斐１hase 2縺ｮ謇句虚謗･邯壹ユ繧ｹ繝磯＃謌・
- 2026-10-09: internet/ Phase 3繝ｫ繝ｼ繝ｫ蝓ｺ逶､繧帝←逕ｨ (ip_forward繝ｻnft NAT+forward繝ｻap_isolate)縲よｮ九ｊ縺ｯIPv6繝悶Ο繝・け繝ｻE2E讀懆ｨｼ
- 2026-10-10: internet/ Phase 3谿倶ｻｶ繧貞・逅・(IPv6辟｡蜉ｹ蛹悶・ch霑ｽ蠕薙せ繧ｯ繝ｪ繝励ヨ)縲よｮ九ｊ縺ｯ蜷梧凾遞ｼ蜒孔2E繝ｻ2遶ｯ譛ｫ螳溯ｨｼ繝ｻ譛ｪ豎ｺ3莉ｶ
- 2026-10-10: internet/ DNS m1螳御ｺ・３Pi縺ｫrustup蟆主・繝ｻdnsd繧痴caffold繝ｻcargo test 5/5繝ｻlive query讀懆ｨｼ縲Ａinternet/DomainNetworkService/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-10: internet/ 2繧ｵ繝悶ロ繝・ヨ遘ｻ陦悟ｮ御ｺ・・DNS m2螳御ｺ・(internal讓ｩ螽√・admin竊・50繝ｻtest 9/9)
- 2026-10-10: internet/ DNS m3螳御ｺ・(霆｢騾√・test 7/7繝ｻlive螳溷ｿ懃ｭ皮｢ｺ隱・
- 2026-10-10: internet/ dnsd繧呈悽逡ｪ驟咲ｽｮ (10.10.10.10:53繝ｻunit active繝ｻRPi縺九ｉ讀懆ｨｼ貂医∩)
- 2026-10-10: internet/ 譁ｰsubnet縺ｧiPhone E2E謌仙粥 (DHCP繝ｻDNS繝ｻping)
- 2026-10-10: management/webui m1讒狗ｯ・(Next.js 14.2.35)縲Ｍocal縺ｧbuild+Playwright逶ｮ隕問・RPi縺ｧalice-webui unit縺ｨ縺励※螳滄°逕ｨ髢句ｧ・
- 2026-10-10: webui縺ｫsidebar-08繧定ｿｽ蜉縺輸lice逕ｨ縺ｫ鄂ｮ謠帙Ｍocal逶ｮ隕問・RPi蜿肴丐縺怜酔荳陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧担PA蛹・(/霆｢騾√・#/繝ｪ繝ｳ繧ｯ繝ｻ繧ｿ繝夜｣蜍・縲Ｍocal逶ｮ隕問・RPi遘ｻ讀阪＠陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧・0.10.10.50:3100縺ｫbind繝ｻnetplan縺ｧap0繧｢繝峨Ξ繧ｹ繧呈ｰｸ邯壼喧
- 2026-10-07: [hirune] spec-os.md菴懈・(繝ｦ繝ｼ繧ｶ繝ｼOS險育判)縲８eb邉ｻ縺ｯ蜀堺ｿ晉蕗
- 2026-10-07: internet/ Phase 1蝓ｺ逶､蟆主・縲Ｉostapd 2:2.10-21ubuntu0.4 繧坦PI螳滓ｩ溘↓apt蟆主・ (service縺ｯmasked/inactive縲、P縺ｯ襍ｷ蜍輔＠縺ｪ縺・縲Ｊw/rfkill/nftables/wpasupplicant縺ｯ蟆主・貂医∩繧堤｢ｺ隱阪｜rcmfmac firmware繧よｭ｣蟶ｸ縺ｮ縺溘ａ繝峨Λ繧､繝仙ｰ主・荳崎ｦ・
- 2026-10-07: internet/ 荳頑ｵヾTA謗･邯壹ｒ遒ｺ遶・(wlan0: 192.168.137.124/24繝ｻch11繝ｻ-46dBm)縲ゆｸ頑ｵ∝ｮ滓ｸｬ192.168.137.0/24縲Ａinternet/Station/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-07: internet/PLAN.md v0.3縲・P邯ｲ繧ｵ繝悶ロ繝・ヨ=10.10.10.0/24縺ｫ遒ｺ螳壹！oT譁ｹ驥・firmware螟画峩縺ｧ蜈ｨ遶ｯ譛ｫL7蟇ｾ蠢懊↓遒ｺ螳壹つｧ6.2縺ｮ蟷ｳ譁㎝assphrase繧貞炎髯､ (misslog蝣ｱ蜻頑ｸ医∩)
- 2026-10-06: [tsukuyomi](v1) 譁ｰ隕城幕蟋九Ａinternet/` (LAN=STA+AP/DHCP/NAT 縺ｨ DNS) 縺ｮ螳溯｣・球蠖・
- 2026-10-06: internet/PLAN.md v0.1 菴懈・ (Phase 0-7繝ｻ螳滓ｩ溯ｪｿ譟ｻ險倬鹸繝ｻ譛ｪ豎ｺ5莉ｶ)縲りｨｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ縺ｫ hostapd/wpa_supplicant/iw/rfkill 繧定ｿｽ險・
- 2026-10-04: AGENTS.md縺ｫ驕狗畑蛻ｶ邏・ｒ霑ｽ蜉 (cmdlog險倬鹸縲∽ｸ榊庄騾・､画峩遖∵ｭ｢縲∫｢ｺ隱榊━蜈医《kills/agents-log/MEMORY驕狗畑縲・繧ｿ繝ｼ繝ｳ1commit縲，HANGELOG險倬鹸)
- 2026-10-04: 繝ｭ繝ｼ繧ｫ繝ｫskill霑ｽ蜉 agent-chat/commit/memory/debugging縲ヽEADME/LISENCE繧誕dd (遨ｺ繝輔ぃ繧､繝ｫ遒ｺ隱肴ｸ医∩)
- 2026-10-04: upstream skill蟆主・ anthropics19莉ｶ+mattpocock37莉ｶ繧痴kills/upstream縺ｫvendor縲《killsmp5莉ｶ繧帝∈螳・蜿ら・縺ｮ縺ｿ)
- 2026-10-04: agents鬆伜沺繧貞牡蠖・(temp/docs/tools)縲‥ocs縺九ｉagents/docs縺ｸ遘ｻ陦後、GENTS縺ｨlocal skill縺ｮ繝代せ譖ｴ譁ｰ
- 2026-10-04: 迺ｰ蠅・・遒ｺ隱阪ｒAGENTS/MEMORY縺ｫ險倬鹸縲∝ｮ壼梛繝・・繝ｫ agents/tools/rpi-exec.py 菴懈・
- 2026-10-04: 譌ｧdocs/3莉ｶ縺ｮ蜑企勁繧偵せ繝・・繧ｸ縺礼ｧｻ陦悟ｮ御ｺ・
- 2026-10-04: tester縺ｫsudo莉倅ｸ守｢ｺ隱阪、GENTS縺ｫsudo蜴ｳ譬ｼ蛻ｶ蠕｡縺ｨ繝溘せ蝣ｱ蜻願ｦ丞ｮ壹ｒ霑ｽ蜉
- 2026-10-05: 繧ｿ繧､繝繧ｹ繧ｿ繝ｳ繝怜ｽ｢蠑上ｒyyyy/mm/dd/(utc)/hh/mm/ss縺ｫ邨ｱ荳縲…heck-encoding.py菴懈・縲∵枚蟄怜喧縺・莉ｶ繧貞ｾｩ譌ｧ
- 2026-10-05: check-encoding.py縺ｮcp932蜃ｺ蜉幄誠縺｡繝ｻ閾ｪ蟾ｱ讀懷・繧剃ｿｮ豁｣
- 2026-10-05: 繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝亥崋譛牙錐蛻ｶ蠎ｦ繧定ｿｽ蜉縲ーmain](v1)竊端hirune](v2)繧堤匳骭ｲ
- 2026-10-05: 謚陦薙せ繧ｿ繝・け豎ｺ螳・(C++/Go/Rust/TS) 繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: NW/Web隕∽ｻｶ(STA+AP蜷梧凾繝ｻNAT髫阡ｽ繝ｻDNS蠑ｷ蛻ｶcache繝ｻNext.js/Astro繝ｻsign隱崎ｨｼ繝ｻ/management繝ｻ/storage)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 隕∽ｻｶ霑ｽ陬・STA蛻ｶ邏・ｨｱ螳ｹ繝ｻEthernet邂｡逅・ｰら畑繝ｻDNS蜈ｨ髱｢莉ｲ莉九・nekomakura.space+CF Tunnel繝ｻ蜈ｨ閾ｪ菴懊・shm蜈ｱ譛・繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 險ｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ譁ｰ險ｭ(cloudflared)縲∬ｦ∽ｻｶ霑ｽ陬・(蜷悟錐蜀・､悶ラ繝｡繧､繝ｳ繝ｻexpressway supervisor繝ｻ螟夜Κ蛻ｩ逕ｨ蜿ｯ繝ｻRust DNS繝ｻstorage quota)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: spec鄒､5莉ｶ繧呈嶌縺榊・縺励√し繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ2莉ｶ螳滓命縲∵欠鞫倥・閾ｪ諡・ｽ灘・繧剃ｿｮ豁｣
- 2026-10-05: DoH螟壼ｱ､蟇ｾ遲悶・DHCP閾ｪ菴懊・Rust shm繧ｳ繝阪け繧ｿ繧痴pec/MEMORY縺ｫ險倬鹸
- 2026-10-05: 蜀・ΚDNS=10.10.10.10遒ｺ螳壹…anary讀懆ｨｼ繝ｻUX蠖ｱ髻ｿ謨ｴ逅・ｒ險倬鹸
- 2026-10-05: DNS萓句､門芦驕斐・IPv6 block繝ｻDNSSEC閾ｪ蜑肴､懆ｨｼ繧定ｨ倬鹸
- 2026-10-05: PTR諡貞凄繝ｻcache髫主ｱ､繝ｻ荳埼＃譎Ｇallback繧定ｨ倬鹸
- 2026-10-06: spec-observability.md 菴懈・(繝ｭ繧ｰ繝ｻ逶｣隕・縲・management/webui 繧痴pec・悟渚譏
- 2026-10-06: handoff-wifi.md 菴懈・縲仝iFi螳溯｣・ｒ蛻･繧ｻ繝・す繝ｧ繝ｳ縺ｸ蠑慕ｶ吶℃縲よ悽繧ｻ繝・す繝ｧ繝ｳ縺ｯ諢乗晄ｱｺ螳壹・莉墓ｧ倡ｭ門ｮ壹↓蟆ょｿｵ
- 2026-10-06: spec-decisions.md (豎ｺ螳壽ｸ磯寔邏・ 縺ｨ spec-open.md (譛ｪ豎ｺ螳壽ｸ・黒) 繧剃ｽ懈・縲Ｐverview 縺九ｉ蜿ら・
- 2026-10-06: research-notes.md 菴懈・ (napi-rs謗ｨ螂ｨ繝ｻap0譁ｹ蠑・縲《pec-open/spec-overview 縺九ｉ蜿ら・
- 2026-10-06: [hirune] 豎ｺ螳壼渚譏: napi-rs/LAN邉ｻ繝舌う繝翫Μ萓句､冶ｨｱ蜿ｯ縲；PIO=ports/gpio縲、P髫秘屬譛蠑ｷ縲…ache騾ｱ2蝗・邨ｱ險郁・蜍募喧縲；o菫晉蕗縲《ign菫晉蕗
- 2026-10-05: [hirune](v2)竊端suzune](v3)蠑慕ｶ吶℃縲〕ang讒狗ｯ蛾幕蟋九Ａprojects/software/lang/PLAN.md` 闕画｡・0.1菴懈・
- 2026-10-05: lang譁ｹ驥晉｢ｺ螳・(C-like/髱咏噪蝙・Rust竊偵そ繝ｫ繝輔・繧ｹ繝・print萓・ 繧単LAN.md縺ｫ蜿肴丐
- 2026-10-05: 譖ｸ縺阪ｄ縺吶＆譁ｹ驥昴・謠先｡医ｒPLAN v0.2縺ｫ霑ｽ險・
- 2026-10-05: 讒区枚繝吶・繧ｹ豈碑ｼ・(C/Rust/TS/Python) 繧単LAN縺ｫ霑ｽ蜉縲∵耳螂ｨ=C鬪ｨ譬ｼ+Rust螳牙・陬・ｽｮ
- 2026-10-05: 迢ｬ閾ｪ讒区枚縺ｮ讀懆ｨ弱ｒPLAN縺ｫ霑ｽ險・(C鬪ｨ譬ｼ譯医・繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ)
- 2026-10-05: 讒区枚荳芽ｻｸ遒ｺ螳壹・Bend隱ｿ譟ｻ縲∫峡閾ｪ讖溯・ (laws繝ｻ閾ｪ蜍穂ｸｦ蛻・ 繧単LAN `9.` 縺ｫ險倬鹸
- 2026-10-05: 讒区枚縺溘◆縺榊床 `projects/software/lang/SYNTAX.md` 闕画｡・0.1菴懈・
- 2026-10-05: 蜿ら・繝ｻ繝昴う繝ｳ繧ｿ陦ｨ險倥ｒ遒ｺ螳・(`&T`/`&mut T`/`ptr T`/`p^`)
- 2026-10-05: 險隱槫錐Citrus繝ｻ讒区枚5鬆・岼遒ｺ螳壹ｒSYNTAX闕画｡・0.2縺ｫ險倬鹸
- 2026-10-05: 譬ｹ蟷ｹ9鬆・岼遒ｺ螳・(謇譛画ｨｩ繝ｻLLVM繝ｻpar繝ｻResult繝ｻparser遲・ 繧担YNTAX v0.3繝ｻPLAN縺ｫ險倬鹸
- 2026-10-05: AGENTS蛻ｶ邏・2霑ｽ蜉 (髟ｷ譛溷ｮ溯｣・・邯咏ｶ壽婿蠑・縲Ｄitrusc逹謇・ lexer螳梧・繝ｻtest8莉ｶ騾夐℃
- 2026-10-05: citrusc parser螳梧・ (AST+蜀榊ｸｰ荳矩剄/Pratt)繝ｻtest15莉ｶ騾夐℃繝ｻbuild隴ｦ蜻翫↑縺・
- 2026-10-05: citrusc checker螳梧・ (蝙九・謇譛画ｨｩ繝ｻ蛟溽畑)繝ｻtest25莉ｶ騾夐℃繝ｻexample4莉ｶcheck騾夐℃
- 2026-10-05: 險隱槫錐Citrus竊鱈ang縺ｫ謾ｹ蜷・(langc繝ｻ.lang繝ｻLang IR縺ｫ邨ｱ荳)
- 2026-10-05: Lang IR繝ｻ螳溯｡悟勣螳梧・繝ｻtest34莉ｶ騾夐℃繝ｻ`--run`縺ｧ4萓句ｮ溯｡・
- 2026-10-05: codegen螳梧・ (LLVM IR繝・く繧ｹ繝・繝ｻtest40莉ｶ騾夐℃繝ｻ`--emit-llvm`縺ｧ4萓句・蜉・
- 2026-10-05: runtime繝ｻ--build騾｣謳ｺ螳梧・繝ｻtest41莉ｶ騾夐℃ (clang蟆主・縺ｯ遒ｺ隱榊ｾ・■)
- 2026-10-05: 繝阪う繝・ぅ繝胞2E驕疲・ (llvmlite讀懆ｨｼ繝ｻWSL螳溯｡後・4萓倶ｸ閾ｴ)
- 2026-10-05: fmt螳梧・ (`--fmt`繝ｻ豁｣隕丞ｽ｢繝ｻ蜀ｪ遲・繝ｻtest46莉ｶ騾夐℃
- 2026-10-05: law髱咏噪讀懈渊螳梧・ (螳壽焚逡ｳ縺ｿ霎ｼ縺ｿ繝ｻ豸亥悉繝ｻ譚｡莉ｶ陦ｨ遉ｺ)繝ｻtest48莉ｶ騾夐℃
- 2026-10-05: SPEC蛻晉沿繝ｻfib萓九・codegen菫ｮ豁｣繝ｻtest49莉ｶ騾夐℃繝ｻ5萓九ロ繧､繝・ぅ繝紋ｸ閾ｴ
- 2026-10-05: 閠先ｧ繝・せ繝医・ARM64 object讀懆ｨｼ繝ｻtest52莉ｶ騾夐℃
- 2026-10-05: print諡｡蠑ｵ (讒矩菴薙・Result繝阪う繝・ぅ繝冶｡ｨ遉ｺ)繝ｻ6萓喫nterp/繝阪う繝・ぅ繝紋ｸ閾ｴ
- 2026-10-06: Lang繝・せ繝医ｒWSL蜀・ｨ呎ｺ門喧 (rustup 1.99.0繝ｻllvmlite 0.50.0繝ｻgcc 13.3)縲Ａagents/tools/lang-wsl-e2e.sh` 霑ｽ蜉縲、GENTS迺ｰ蠅・ｯ譖ｴ譁ｰ
- 2026-10-05: [natsune](v4) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九Ｑrojects/software/runtime 縺ｧRust+Go縺ｫ繧医ｋJS繝ｻTS繝ｩ繝ｳ繧ｿ繧､繝讒狗ｯ峨ｒ諡・ｽ・(隕∽ｻｶ遒ｺ隱堺ｸｭ)
- 2026-10-05: 隕∽ｻｶ遒ｺ螳・(language.md貅匁侠繝ｻJS蜈郁｡後・ES2022竊呈怙譁ｰES繝ｻ蛻晄悄逶ｮ讓・JS蝓ｺ遉取ｧ区枚蜍穂ｽ懊・PLAN謨ｴ逅・ｾ後↓螳溯｣・縲Ａprojects/software/runtime/PLAN.md` v0.1繧剃ｽ懈・縲∫｢ｺ隱堺ｺ矩・莉ｶ繧呈署遉ｺ
- 2026-10-05: 遒ｺ隱堺ｺ矩・莉ｶ縺ｮ蝗樒ｭ泌女鬆倥・ang!/bang繝ｻC ABI繝ｻ譛蛻昴°繧鰻M繝ｻMark-Sweep繝ｻ譌｢蟄歪rate+Bang蜀・ΚAST繝ｻTS迢ｬ閾ｪ繝ｻTest262谿ｵ髫主ｿ・医・WSL/Ubuntu譛蜆ｪ蜈医１LAN v0.2繝ｻES2022.md繝ｻSPEC.md闕画｡医ｒ菴懈・
- 2026-10-06: Phase 1逹謇九８SL縺ｫRust1.99.0+Go1.27.0繧置ser-local蟆主・縲｜ang-engine scaffold繝ｻAST螟画鋤螻､螳溯｣・…argo test 3/3騾夐℃
- 2026-10-06: target/隱､繧ｳ繝溘ャ繝医ｒmisslog蝣ｱ蜻翫・gitignore+rm --cached縺ｧ蠕ｩ譌ｧ
- 2026-10-06: Phase 2譛蟆丞ｮ溯｣・(Mark-Sweep GC/compiler/蛟､繧ｹ繧ｿ繝・けVM/Host繝医Ξ繧､繝・縲…argo test 6/6騾夐℃
- 2026-10-06: Phase 3譛蟆丞ｮ溯｣・(C ABI capi.rs + Go bang-host cgo)縲～bang run hello.js`竊・縲…argo test 6/6
- 2026-10-06: Phase 4逹謇・ if/else繝ｻwhile繝ｻbreak/continue繝ｻ髢｢謨ｰ螳｣險/蜀榊ｸｰ繝ｻ莉｣蜈･繝ｻ隲也炊遏ｭ邨｡繝ｻ繝ｬ繧ｭ繧ｷ繧ｫ繝ｫ繧ｹ繧ｳ繝ｼ繝励ｒ螳溯｣・Ｄargo test 24/24縲ヽust/Go荳｡邨瑚ｷｯE2E荳閾ｴ縲Ｔcripts/ (test.sh, e2e.sh) 縺ｨREADME繧定ｿｽ蜉
- 2026-10-06: Phase 4邯・ for/for-in/switch繝ｻ驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝・繝・Φ繝励Ξ繝ｼ繝医Μ繝・Λ繝ｫ繝ｻ===/typeof/蜊倬・ｼ皮ｮ励・Array/String邨・∩霎ｼ縺ｿ繧貞ｮ溯｣・Ｄargo test 45/45縲‘xamples/objects.js 縺ｧ荳｡邨瑚ｷｯ荳閾ｴ
- 2026-10-06: Phase 4邯・: 萓句､門・逅・throw/try-catch)繝ｻ髢｢謨ｰ蠑・繧｢繝ｭ繝ｼ髢｢謨ｰ繝ｻMath/Array/String邨・∩霎ｼ縺ｿ諡｡蠑ｵ繧貞ｮ溯｣・Ｔcripts/spec.sh (繝ｭ繝ｼ繧ｫ繝ｫ蝗槫ｸｰ) 縺ｨ scripts/test262.sh (Test262谿ｵ髫主ｰ主・縺ｮ蝨溷床) 繧定ｿｽ蜉
- 2026-10-06: Phase 5逹謇・ TS迢ｬ閾ｪ螳溯｣・(蝙区ｳｨ驥・interface/type alias/as/髱朦ULL/繧ｸ繧ｧ繝阪Μ繧ｯ豸亥悉) + for-of + 荳蛾・ｼ皮ｮ怜ｭ舌Ｕest262 繧・clone 縺励・繝ｼ繧ｹ繝ｩ繧､繝ｳ (12 pass/1708 fail) 繧定ｨ倬鹸縲Ｄargo test 65/65
- 2026-10-07: Phase 5邯・ TS enum (閾ｪ蜍墓治逡ｪ+騾・ｼ輔″) 縺ｨ `??`/`?.`/`?.()` 繧貞ｮ溯｣・ゅが繝悶ず繧ｧ繧ｯ繝医・譛ｪ螳夂ｾｩ繝励Ο繝代ユ繧｣繧谷S莉墓ｧ倥←縺翫ｊ undefined 縺ｫ菫ｮ豁｣縲；o蛛ｴ縺ｯ `go build -a` 蠢・医→蛻､譏弱Ｂrm64-check.sh 繧定ｿｽ蜉 (aarch64 check 騾夐℃)縲Ｄargo test 77/77
- 2026-10-07: Phase 2蠑ｷ蛹・ GC閾ｪ蜍輔ヨ繝ｪ繧ｬ繝ｼ (128alloc豈・ 縺ｨ蠕ｪ迺ｰ蜿ら・繝・せ繝医ｒ霑ｽ蜉縲～run_file --dump-bc` 縺ｧ繝舌う繝医さ繝ｼ繝牙庄隕ｳ貂ｬ縲Ｄargo test 76/76
- 2026-10-06: [haru](v1) 譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ・(RPI繝｡繝ｳ繝・リ繝ｳ繧ｹ諡・ｽ・縲Ｂgentslist/agents-log/cmdlog縺ｫ逋ｻ骭ｲ
- 2026-10-06: par諢丞袖隲悶ｒ繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ螳壹→縺励※險倬鹸 (繧ｭ繝｣繝励メ繝｣=&T險ｱ蜿ｯ/&mut遖∵ｭ｢繝ｻ蜑ｯ菴懃畑縺ｯ險ｼ譏惹ｸ崎・譎る・ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ繝ｻ4谿ｵ髫主愛螳壹・繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime)
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 1 (繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime繝ｻ譛ｬ菴灘ｼ輔″荳翫￡繝ｻ繧ｭ繝｣繝励メ繝｣譎る先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + checker繝ｫ繝ｼ繝怜､画焚蝙狗｢ｺ螳壻ｿｮ豁｣縲》est54/54
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 2 (ctx 縺ｧ繧ｭ繝｣繝励メ繝｣貂｡縺励・蜈ｱ譛牙盾辣ｧ/Copy蝙九・荳ｦ蛻怜喧繝ｻ&mut 縺ｯ騾先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + 蝙句ｮ夂ｾｩ蜃ｺ蜉帑ｽ咲ｽｮ菫ｮ豁｣縲》est56/56
- 2026-10-06: par v0.2 Phase 3 窶・蜉ｹ譫懆ｧ｣譫・(`src/effect.rs`, 蜉ｹ譫・蛻・｡・ 縺ｫ繧医ｋ荳ｦ蛻怜ｮ牙・諤ｧ繧ｲ繝ｼ繝医～LANG_PAR_TRACE` 縺ｧ蛻､螳壼庄隕門喧縲ょ刈縺医※ codegen 縺ｮ蜿ら・霆｢騾∵凾縺ｮ螟夐㍾ deref (segfault) 縺ｨ interpreter 縺ｮ荳埼乗・ deref (螟画峩豸亥､ｱ) 繧剃ｿｮ豁｣縲∝屓蟶ｰ繝・せ繝・莉ｶ霑ｽ蜉縲Ｄargo test 69/69縲√ロ繧､繝・ぅ繝胞2E 蜈ｨ7萓・ALL OK縲・
- 2026-10-06: [haru](v1) firefox snap 譁・ｭ怜喧縺代ｒ隗｣豸医ょ次蝗縺ｯsnapd縺ｮmount spec縺ｫ繝帙せ繝医ヵ繧ｩ繝ｳ繝・ind縺御ｸ榊惠 (snap install譎ゅ・IsDirectory繧ｲ繝ｼ繝・縲Ｇirefox snap繧貞・繧､繝ｳ繧ｹ繝医・繝ｫ縺洋ount spec蜀咲函謌舌《nap蜀・fc-list:lang=ja 縺・莉ｶ竊・1莉ｶ縺ｫ縲Ａrpi-exec.py` 縺ｫ `--stdin` 縺ｨcp932蜃ｺ蜉帛ｯｾ遲悶ｒ霑ｽ蜉
- 2026-10-06: par cost model (Phase 4) 繧剃ｿ晉蕗縺励∵ｬ｡縺ｮ鬆・ｺ上ｒ enum + match 縺ｫ豎ｺ螳壹１LAN 縺ｫ螳溯｣・・ｺ冗ｯ縺ｨ ﾂｧ10.0 蜿ら・繝｢繝・Ν (險隱槭Ξ繝吶Ν縺ｮ遒ｺ螳壻ｺ矩・ 繧定ｿｽ蜉縲ヾPEC ﾂｧ11 縺ｫ蛻玲嫌蝙九・match 縺ｮ譛ｪ豎ｺ questions 繧貞ｱ暮幕縲・
- 2026-10-06: 蛻玲嫌蝙・match 縺ｮ莉墓ｧ倥ｒ遒ｺ螳・(SPEC ﾂｧ3 EBNF繝ｻﾂｧ4 蝙九・ﾂｧ6.1 譁ｰ隕・縲Ｑayload莉倥″ADT繝ｻ蝙九ヱ繝ｩ繝｡繝ｼ繧ｿ蟇ｾ蠢懊・tag+inline union繝ｻ逶ｴ謗･蜀榊ｸｰ遖∵ｭ｢/Box 縺ｧ髢捺磁蛹悶・match 縺ｯ蠑・(enum/bool/謨ｴ謨ｰ)繝ｻ邯ｲ鄒・→蛻ｰ驕比ｸ崎・ arm 縺ｯ縺ｨ繧ゅ↓繧ｳ繝ｳ繝代う繝ｫ譎・error (Pattern matrix)繝ｻ謇譛画ｨｩ縺ｯ譌｢蟄・move/borrow 縺ｫ邨ｱ荳縲４PEC ﾂｧ11 縺ｮ譛ｪ豎ｺ鬆・岼繧定ｧ｣豎ｺ貂医∩縺ｸ縲・
- 2026-10-06: enum + match 縺ｮ讒区枚邏ｰ逶ｮ繧堤｢ｺ螳・(SPEC ﾂｧ6.1)縲Ｂrm 蜀・據邵帙・ arm 蜊倅ｽ阪せ繧ｳ繝ｼ繝励∝・ arm 縺ｮ蝙狗ｵｱ荳縲∵ｧ狗ｯ峨・ `Shape.Circle(...)` 縺ｨ菫ｮ鬟ｾ縺・pattern 縺ｯ `Circle(...)` 縺ｨ菫ｮ鬟ｾ縺励↑縺・∥rm 縺ｯ謾ｹ陦悟玄蛻・ｊ縲～Option[T]` 繧・v0.2 縺ｫ謗｡逕ｨ (stdlib 蛛ｴ縺ｮ蝙・縲４PEC ﾂｧ4 縺ｮ Option 繧・v0.2 豁｣蠑上↓譖ｴ譁ｰ縲Ｆnum + match 縺ｮ莉墓ｧ倥′髢峨§縺溘・
- 2026-10-06: `Result[T,E]` 繧堤音谿顔ｵ・ｾｼ縺ｿ蝙九↓縺帙★騾壼ｸｸ ADT 縺ｨ縺励※蜀榊ｮ夂ｾｩ縺吶ｋ譁ｹ驥昴ｒ遒ｺ螳・(SPEC ﾂｧ6.1)縲Ａ?` 縺ｯ蟆ら畑 `Propagate` 繧剃ｿ晄戟縺励◆縺ｾ縺ｾ Result ADT 縺ｮ荳翫↓讒狗ｯ・(諢丞袖縺ｯ match 縺ｨ蜷悟､)縲」0.2 縺ｧ縺ｯ Result[T,E] 縺ｫ縺ｮ縺ｿ險ｱ蜿ｯ縲ＡOption[T]` 繧ょ酔荳 ADT 讖滓ｧ九・蜷御ｸ representation縲ょｮ溯｣・・ Phase A-F 縺ｮ谿ｵ髫守ｧｻ陦・(enum蝓ｺ逶､竊暖eneric竊坦esult逋ｻ骭ｲ竊・謗･邯壺・譌ｧResult謦､蜴ｻ竊貞・蝗槫ｸｰ)縲・
- 2026-10-07: enum Phase A-1 窶・繝輔Ο繝ｳ繝医お繝ｳ繝・(lexer 縺ｮ enum/match/=>縲、ST 縺ｮ EnumDef/Pattern/Match縲｝arser 縺ｮ enum 螳｣險繝ｻmatch 蠑上・pattern縲’mt 蟇ｾ蠢・縲Ｑarser/lexer 繝・せ繝・莉ｶ霑ｽ蜉縲…argo test 76/76縲・2E 蜈ｨ7萓・ALL OK縲よэ蜻ｳ隲・(checker/IR/interp/codegen) 縺ｯ Phase A-2/A-3縲ゆｸ区ｵ√↓縺ｯ莠亥相莉倥″ error stub縲・
- 2026-10-07: enum Phase A-2a 窶・checker (SemTy::Enum繝ｻenums 陦ｨ繝ｻ讒狗ｯ・蠖｢蠑上・讀懈渊繝ｻmatch 讀懈渊 with pattern coverage繝ｻarm 蝙狗ｵｱ荳繝ｻmove 險倬鹸繝ｻmatch &x 縺ｮ deref 縺ｨ蛟溽畑雜翫＠譚溽ｸ帛宛髯・縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 85/85縲・2E 蜈ｨ7萓・ALL OK縲・R lowering 縺ｯ A-2b縲よ里蟄倥・莠碁㍾ move 讀懷・貍上ｌ繧・SPEC ﾂｧ11.8 縺ｫ險倬鹸 (v0.2 縺ｧ縺ｯ隕矩√ｊ)縲・
- 2026-10-07: [haru](v1) RPI: missing driver 7 packages installed (i2c-tools/raspi-config/v4l-utils/mesa-utils/python3-lgpio/python3-gpiozero/python3-rpi.gpio + deps), apt upgrade 9 items, vscode.list disabled; found the root cause of firefox not starting from the RDP session (`.xrdp-session` uses `dbus-run-session` so the private DBus has no org.freedesktop.systemd1 owner => snap tracking scope cannot be created)
- 2026-10-07: enum Phase A-2b 窶・IR lowering (IrPattern繝ｻEnumCons/Match繝ｻenums 陦ｨ繝ｻ螳｣險鬆・payload繝ｻmatch &x 縺ｮ Borrow 菫晄戟)縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 88/88縲・2E 蜈ｨ7萓・ALL OK縲ょｮ溯｡悟勣 (interp/codegen) 縺ｯ A-3縲・
- 2026-10-07: [haru](v1) RPI: firefox launch fix - .xrdp-session no longer wraps GNOME in `dbus-run-session` (the private bus had no `org.freedesktop.systemd1` owner so no snap could start); stale xrdp session :10 terminated
- 2026-10-07: enum Phase A-3 窶・螳溯｡悟勣 (interp EnumVal繝ｻcodegen tag+inline union繝ｻmatch 縺ｮ switch dispatch繝ｻprint 陦ｨ遉ｺ繝ｻexamples/enum.lang)縲ゅユ繧ｹ繝・4/94縲・2E 蜈ｨ8萓・ALL OK縲１hase A (髱槭ず繧ｧ繝阪Μ繝・け enum+match) 螳御ｺ・よｬ｡縺ｯ Phase B (generic enum)縲・
- 2026-10-07: enum Phase B 窶・generic enum (`enum Option[T]`繝ｻ蝙句ｼ墓焚繝ｻ蛟､謗ｨ隲悶・codegen 蜊倡嶌蛹悶・examples/enum_generic.lang)縲ゅユ繧ｹ繝・02/102縲・2E 蜈ｨ9萓・ALL OK縲ゆｽ懈･ｭ豸亥､ｱ繧､繝ｳ繧ｷ繝・Φ繝医°繧牙ｾｩ譌ｧ (agents-log 縺ｫ險倬鹸)縲よｬ｡縺ｯ Phase C (Result ADT 蛹・縲・
- 2026-10-08: enum Phase C1 窶・prelude (core/prelude.lang 縺ｮ Result[T,E] 繧帝壼ｸｸ enum 縺ｨ縺励※豕ｨ蜈･) + 逋ｻ骭ｲ讀懆ｨｼ繝・せ繝医よ耳隲悶・ sweep 譁ｹ蠑上↓遒ｺ螳壹Ｓesult/show 萓九ｒ ADT 蠖｢縺ｫ遘ｻ陦後ゅユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲ゅΘ繝ｼ繧ｶ繝ｼ蜀咲ｷｨ縺ｮ譁ｰ繝代せ (projects/software/lang-language 遲・ 縺ｫ霑ｽ髫上よｬ｡縺ｯ Phase C2 (? 謗･邯・縲・
- 2026-10-08: Bang! Test262 harness蟇ｾ蠢・ frontmatter豁｣隕剰ｧ｣譫・+ assert.js/sta.js 繧坦ust邨・ｾｼ縺ｿ縺ｧ莉｣譖ｿ (assert/sameValue/strictEqual/notSameValue/compareArray/Test262Error + `new Test262Error` desugar + undefined/NaN/Infinity 蟶ｸ險ｭ)縲Ａrun_file --test262`縲～assert.throws`/module/async 縺ｯskip縲∝推繝・せ繝・imeout 10縲ゅ・繝ｼ繧ｹ繝ｩ繧､繝ｳ 12 pass/1708 fail 竊・450 pass/785 fail/485 skip縲Ｄargo test 87/87縲‘2e 7萓九・spec 3莉ｶ荳閾ｴ [natsune]
- 2026-10-10: [akatsuki](v1) Supervisor(2菴鍋岼)縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉・(agents/list/akatsuki.md)繝ｻagentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｽ懈･ｭ鬆伜沺 projects/software/oss2/ (README) 繧堤｢ｺ菫昴よｴｾ驕｣蟇ｾ雎｡縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ蠕・■縺ｧ蠕・ｩ滉ｸｭ <!-- MARKER-AKATSUKI-CHG-01 -->
- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor (4菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss4/ 繧貞牡蠖鍋｢ｺ隱阪り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繝ｻ蜿ｸ莉､蝪疲枚譖ｸ (projects/software/oss4/SUPERVISOR.md) 繧剃ｽ懈・縲ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-KAGEROU-CHANGELOG-01 -->
- 2026-10-10: [shinonome](v1) 3菴鍋岼縺ｮ Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss3/ 繧貞牡繧雁ｽ薙※繧峨ｌ逹蟶ｭ縲Ｂgents/list 逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ繧ｿ繧ｹ繧ｯ謚募・縺ｯ縺・▲縺溘ｓ蠕・ｩ溘・
- 2026-10-10: enum Phase C2/C3 窶・`?` 繧・ADT Result 縺ｫ謗･邯・(Match desugar繝ｻPropagate IR 蟒・ｭ｢) 縺励∵立 builtin Result/Ok/Err 繧呈彫蜴ｻ縲Ｆxamples/result.lang 縺ｫ ? 萓九√ユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲・
- 2026-10-10: [hirune] 逶｣譟ｻ蟇ｾ蠢懊ヵ繧ｧ繝ｼ繧ｺ1: .agents/docs繧誕gents/docs縺ｸ邨ｱ蜷医、GENTS.md縺ｮ繝代せ隕冗ｴ・峩譁ｰ縲∝ｰら畑險俶・縺ｯ蟒ｺ蜑・螳滄圀蛻・屬(agents/memory縺ｨ.gitignore邂｡逅・縺ｫ謨ｴ逅・
- 2026/10/10/(utc+9)/06/41/27: [kagerou](v1) LunaLabs catalog ﾂｧ4 (髢狗匱繝ｻ繝・せ繝亥渕逶､ 8 OSS) 縺ｮ Wave 1 繧呈兜蜈･縲りｧ｣譫・菴・繧ｻ繧ｭ繝･繝ｪ繝・ぅ隧穂ｾ｡4菴薙・險・2菴薙ｒ荳ｦ蛻玲ｴｾ驕｣縲ゅΘ繝ｼ繧ｶ繝ｼ蜈ｨ讓ｩ蟋比ｻｻ <!-- MARKER-KAGEROU-CHANGELOG-02 -->
- 2026/10/10/(utc+9)/23/28/40: [kagerou](v1) Wave 1 蜈ｨ16菴薙′繝ｬ繝ｼ繝亥宛髯舌〒螟ｱ謨励ょ酔譎よ兜蜈･5菴・繝舌ャ繝√↓蜑頑ｸ帙＠縺ｦ蜀肴兜蜈･縺吶ｋ譁ｹ驥昴ｒ險倬鹸 <!-- MARKER-KAGEROU-CHANGELOG-05 -->- 2026/10/10/(utc+9)/23/33/35: [niji](v1) Supervisor (6th) new session start. Workspace projects/software/oss6/. Self-intro, agentslist registration, memory creation. Awaiting task briefing.
- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) Batch 2 謚募・ (React/Next.js/Renovate 隗｣譫・+ Playwright/Vite 繧ｻ繧ｭ繝･繝ｪ繝・ぅ)縲ょ酔譎・0菴・<!-- MARKER-KAGEROU-CHANGELOG-08 -->
- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) 繝溘せ蝣ｱ蜻翫→蠕ｩ譌ｧ: commit a25ef8d 縺悟・譛峨Ο繧ｰ縺ｮ髯ｳ謦ｲ蜀・ｮｹ繧堤┥蛻ｻ縺ｿ414陦悟炎髯､縲Ｂ25ef8d~1 縺九ｉ蠕ｩ譌ｧ縺励・繝ｼ繧ｫ繝ｼ蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-09 -->
- 2026-10-10: [niji](v1) Wave 1 investigation: 29/30 reports completed. Figma/Notion/Miro rendering, collab, layout, components documented. 1 remaining (not-02).
- 2026-10-10: [niji](v1) Wave 1: 29/30 reports. Miro connectors (3 routing types), Figma auto layout (bidirectional constraints), Notion table (DOM-based), Notion blocks (everything-is-a-block).
- 2026-10-10: [niji](v1) Wave 1: 26/30 reports. Miro smart drawing (geometric, not ML), Notion database (25+ types, 250K limit, 15 shards). 4 pending.
not-09: add Notion formula engine research report
## 2026-10-11
- not-09: add Notion formula engine research report (projects/software/oss6/reports/not-09-formula-engine.md)
- 2026-10-10/11: [niji](v1) Wave 1: 29/30 reports completed. Major findings on Figma C++/WASM rendering, simplified CRDT, Miro Canvas 2D+WebGL, Notion block architecture. 1 pending (not-02).
- not-02: add Notion real-time collaboration research report (projects/software/oss6/reports/not-02-realtime-collab.md)
- 2026-10-11: [yugure](v1) CAPS 螳溯｣・m1 (P0/P1)縲Ｑrojects/software/comet/caps 縺ｫ Rust workspace (caps-core 繧ｨ繝ｳ繧ｸ繝ｳ + caps CLI)縲Ｔemver/range繝ｻmanifest繝ｻ鄂ｲ蜷堺ｻ倥″ index繝ｻed25519繝ｻ.cap 繧ｳ繝ｳ繝・リ繝ｻ繝舌ャ繧ｯ繝医Λ繝・け萓晏ｭ倩ｧ｣豎ｺ繝ｻ繝医Λ繝ｳ繧ｶ繧ｯ繧ｷ繝ｧ繝ｳ險育判繝ｻ迥ｶ諷汽B縲８SL cargo test 69 莉ｶ蜈ｨ繝代せ (unit 61 + CLI 邨ｱ蜷・8)縲Ｏested repo commit 1f60ce2縲・
- 2026-10-11: [yugure](v1) CAPS m2: staged transaction (蜴溷ｭ先ｧ) + lockfile縲Ｊnstall/remove 繧・stage竊団ommit竊団leanup 縺ｮ3逶ｸ縺ｫ縺・stage 螟ｱ謨励・蜈ｨ縺狗┌縺九〒 abort縲Ｄaps.lock 縺ｧ蜀咲樟 install縲８SL cargo test 77 莉ｶ蜈ｨ繝代せ縲Ｏested repo commit 2f2f1da縲・
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医ヱ繧ｿ繝ｼ繝ｳ繝ｻrest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・縲ゆｻ悶そ繝・す繝ｧ繝ｳ縺ｮ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ悟・螳溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医・rest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・・險育ｮ励・繝ｭ繝代ユ繧｣)縲ゆｻ悶そ繝・す繝ｧ繝ｳ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! catch蛻・牡莉｣蜈･繝ｻnew譛ｬ譬ｼ蟇ｾ蠢・(construct_this/LoadThis/譁・ｻ｣蜈･縺ｮ繧ｹ繧ｿ繝・け貍上ｌ菫ｮ豁｣)縲Ｄargo test 125/125 [natsune]
- 2026-10-12: Bang! 髢｢謨ｰ繝代Λ繝｡繝ｼ繧ｿ蛻・牡莉｣蜈･繧貞ｮ溯｣・(荳譎ょ錐+譛ｬ菴灘・鬆ｭ蛻・・縲’unction/arrow繝ｻJS/TS)縲Ｄargo test 117/117 [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->
- 2026/10/11/(utc+9)/04:41/00: [kagerou](v1) branch subworker4 繧剃ｽ懈・縺玲･ｭ蜍吶ｒ遘ｻ陦・(繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ)縲Ｑrojects/software/oss4 蜈ｨ謌先棡 (21 reports + 5 clean-room projects) 繧定ｼ芽ｼ峨Ｍineage 蟾ｻ縺肴綾繧翫〒螟ｱ繧上ｌ縺溯・蛻・・繝ｭ繧ｰ繧・verbatim 蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-11 -->- 2026/10/11/(utc+9)/22/34/58: [niji](v1) Branch migration to subworker6 (user-assigned). Wave 1 30/30 reports verified present. Incident records rewritten (original entries lost in cross-branch stash race).
- 2026-10-11: par Phase E (cost model 繧堤腸蠅・､画焚蛹・ LANG_PAR_MIN_ITERS / LANG_PAR_CHUNK) + Phase F (蜈ｱ譛牙､画焚縺ｸ縺ｮ莉｣蜈･繧貞性繧 par 縺ｮ race 繧剃ｿｮ豁｣縲Ｊr_body_writes_var 縺ｧ繧ｭ繝｣繝励メ繝｣莉｣蜈･繧呈､懷・縺鈴占｡悟喧)縲ゅユ繧ｹ繝・16/116縲・2E 蜈ｨ10萓・ALL OK縲・
- 2026/10/15/(utc+9)/05/26/45: generator 螳悟・螳溯｣・(natsune(v4)竊馳oin(v5))縲Ｚield/荳ｭ譁ｭ譁ｭ迚・驕ｿ繝ｻgenerator_next 蜀埼幕繝ｻyield* 蟋碑ｭｲ (驟榊・繝ｻ譁・ｭ怜・繝ｻgenerator, 蜿榊ｾｩ蟄舌・謌ｻ繧雁､繧貞ｼ丞､縺ｫ縺吶ｋ)繝ｻ.next(v) 蜿梧婿蜷鷹壻ｿ｡繝ｻgenerator 蜀・for-of縲ょ粋繧上○縺ｦ for 譖ｴ譁ｰ驛ｨ縺ｮ繧ｹ繧ｿ繝・け縺壹ｌ繝舌げ (StoreVar 蠕後・菴吝・ Pop) 縺ｨ `+` 縺ｮ譁・ｭ怜・騾｣邨先悴蟇ｾ蠢懊ｒ菫ｮ豁｣縲Ｄargo test 138 green縲ゝest262 501竊・15 pass縲・
- 2026/10/15/(utc+9)/07/40:00: [yoin](v5) Bang! 縺ｮ險隱樊ｩ溯・繧呈僑蠑ｵ (Test262 501竊・01 pass)縲ょｼ墓焚譌｢螳壼､ (莉ｮ蠑墓焚繝ｻ蛻・牡莉｣蜈･繝ｻ譌｢螳壼､莉倥″繝代ち繝ｼ繝ｳ)繝ｻ蠑墓焚荳崎ｶｳ譎ゅ・ undefined 蝓九ａ繝ｻeval 縺ｮ豁｣縺励＞邨先棡霑泌唆 (蠑乗枚縺ｯ蠑上・蛟､)繝ｻeval 繧ｹ繝励Λ繧､繧ｹ譎ゅ・鬟帙・蜈郁｣懈ｭ｣繝ｻswitch 譁・・蛻､螳壼ｼ上せ繧ｿ繝・け谿九ｊ菫ｮ豁｣繝ｻ驟榊・ rest 縺ｮ繝代ち繝ｼ繝ｳ蟇ｾ蠢懊・Array.isArray/Object.keys,values,entries,assign,freeze,defineProperty,getOwnPropertyDescriptor/Symbol well-known縲Ｄargo test 146 green縲・
- 2026/10/15/(utc+9)/09/05:00: [yoin](v5) Bang! for-of/for-in 縺ｮ螳｣險縺ｪ縺怜・蜑ｲ莉｣蜈･ (`for ([a,b] of x)`) 縺ｨ縲’inally 蜀・break/continue 縺ｮ辟｡髯仙・霆｢繝舌げ繧剃ｿｮ豁｣縲５est262 701竊・79 pass縲》ests 149 green縲・
- 2026/10/15/(utc+9)/10/10:00: [yoin](v5) Bang! do-while 譁・→繧ｫ繝ｳ繝樊ｼ皮ｮ怜ｭ舌ｒ螳溯｣・５est262 779竊・89 pass縲》ests 118 green縲・
- 2026/10/15/(utc+9)/11/15:00: [yoin](v5) Bang! 繝ｩ繝吶Ν莉倥″譁・(break/continue LABEL, labeled loop) 繧貞ｮ溯｣・５est262 789竊・96 pass縲》ests 121 green縲・
- 2026/10/15/(utc+9)/12/10:00: [yoin](v5) Bang! 髢｢謨ｰ縺ｮ name/length 繝励Ο繝代ユ繧｣縺ｨ辟｡蜷埼未謨ｰ繝ｻ繧｢繝ｭ繝ｼ縺ｮ蜷榊燕謗ｨ隲悶ｒ螳溯｣・５est262 796竊・28 pass縲》ests 124 green縲・
- 2026/10/15/(utc+9)/13/05/00: [yoin](v5) Bang! for-of 縺ｮ generator 蟇ｾ蠢・(VM 繝ｫ繝ｼ繝励ｒ step_all 縺ｫ謚ｽ蜃ｺ縺怜・蜈･鬧・虚)縲５est262 828竊・34 pass縲》ests 126 green縲・
- 2026/10/15/(utc+9)/23/20/00: [yoin](agents/list/yoin.md) Bang! 莉｣蜈･蜈医・蛻・牡莉｣蜈･ (繝｡繝ｳ繝・豺ｻ蟄・繝ｻ驟榊・繝ｪ繝・Λ繝ｫ縺ｮ spread/遨ｴ繝ｻ繧ｪ繝悶ず繧ｧ繧ｯ繝・spread/險育ｮ励く繝ｼ繝ｻ繝薙ャ繝域ｼ皮ｮ励・void/delete/in/instanceof繝ｻError 髫主ｱ､ (call/new 荳｡蟇ｾ蠢懊・prototype 騾｣骼・繝ｻNumber/String/Boolean 蜻ｼ蜃ｺ蜿ｯ閭ｽ繧ｪ繝悶ず繧ｧ繧ｯ繝医・繝励Ο繝医ち繧､繝鈴｣骼悶→髢｢謨ｰ prototype繝ｻ繝｡繧ｽ繝・ラ蜻ｼ蜃ｺ縺ｮ this繝ｻf.call/f.apply繝ｻnullish 蜿ら・縺ｮ catch 蜿ｯ閭ｽ TypeError繝ｻ遨ｺ譁・ｭ怜・縺ｮ falsy 繧貞ｮ溯｣・Ｑarser 縺ｮ JS/TS 螟画鋤驥崎､・ｒ邨ｱ蜷医５est262 834竊・00 pass縲》ests 168 green縲・
- 2026/10/16/(utc+9)/00/45/00: [yoin](agents/list/yoin.md) Bang! 譁・・螳御ｺ・､ (eval 縺ｮ謌ｻ繧雁､繝ｻif/switch/繝ｫ繝ｼ繝・try 縺ｮ UpdateEmpty繝ｻfinally 縺ｮ蛟､遐ｴ譽・・finally 邨檎罰 break/continue 縺ｮ遨ｺ蛟､蛹・ 繧貞ｮ溯｣・る・蛻励ヱ繧ｿ繝ｼ繝ｳ縺ｮ蜿榊ｾｩ蜿ｯ閭ｽ蛟､蟇ｾ蠢懊・switch 縺ｮ fallthrough/繧ｽ繝ｼ繧ｹ鬆・default/continue 蟋碑ｭｲ繧剃ｿｮ豁｣ (辟｡髯舌Ν繝ｼ繝励→繧ｹ繧ｿ繝・け遐ｴ螢翫ｒ隗｣豸・縲る・蛻励・遽・峇螟匁ｷｻ蟄嶺ｻ｣蜈･繝ｻnew Array()/new Object()繝ｻError 蜻ｼ蜃ｺ蠖｢縺ｨ Error.prototype.toString繝ｻArray.prototype.concat繝ｻ譁・ｭ怜・豈碑ｼ・(Str/StrHost 蟾ｮ縺ｮ蜷ｸ蜿弱・邱ｩ縺・ｯ碑ｼ・・霎樊嶌鬆・繝ｻ蛟､辟｡縺鈴未謨ｰ縺ｮ undefined 霑泌唆繧貞ｮ溯｣・５est262 900竊・97 pass縲》ests 180 green縲・
- 2026/10/26/(utc+9)/02/10/30: [hotaru](agents/list/hotaru.md) hotaru(v1) 蠑輔″邯吶℃繧ｻ繝・ヨ繧｢繝・・縲Ｘorktree runtime 縺ｸ繧ｻ繝・す繝ｧ繝ｳ遘ｻ蜍輔∝崋譛牙錐逋ｻ骭ｲ縲｜aseline 蜀肴､懆ｨｼ (cargo test 177 green, Test262 997/238/485)縲Ｕest262.sh 縺ｮ reorg 逕ｱ譚･繝代せ繝舌げ (2>/projects/software/null) 繧・/dev/null 縺ｫ菫ｮ豁｣縲・
- 2026/10/26/(utc+9)/02/48/00: [hotaru](agents/list/hotaru.md) Target 1 (rest iterable) 荳驛ｨ螳御ｺ・Ｎaterialize_iterable 縺ｫ荳闊ｬ iterable 鬧・虚繧定ｿｽ蜉縲５est262 997->1011 pass (+14), fail 238->224縲・0莉ｶ荳ｭ6莉ｶ pass縲〉trn-close 4莉ｶ縺ｯ lazy protocol 谿九・
## 2026/10/26 [tsukimi](agents/list/tsukimi.md) 窶・fix/nullish-distinction
- Bang! runtime: JumpIfUndefined(usize) op 譁ｰ險ｭ (undefined 縺ｮ縺ｿ jump縲］ull 縺ｯ jump 縺励↑縺・縲・
- compiler.rs BindPattern::Default: JumpIfNullish -> JumpIfUndefined (destructure/param defaults)縲・
- ?? 縺ｨ optional chaining 縺ｯ JumpIfNullish 邯ｭ謖・(null/undefined 荳｡譁ｹ nullish)縲・
- 謚ｽ雎｡遲我ｾ｡ == 縺ｯ undefined == null = true 邯ｭ謖√∝宍蟇・ｭ我ｾ｡ === 縺ｯ false 邯ｭ謖√》ypeof 邯ｭ謖√・
- Test262: 1011 -> 1025 pass / 224 -> 210 fail / 485 skip (8 target + 6 髢｢騾｣)縲∝屓蟶ｰ 0縲・
- cargo test: 177 green縲・
## 2026/10/26 [sango](v1)
- Bang! lazy iterator protocol for array destructuring (rest rtrn-close fix)
- generator .return() builtin, arguments binding
- Test262 1044/191/485, cargo test 177 green
- 2026/10/26: [hotaru](agents/list/hotaru.md) Agent B takeover (rate limit). Fixed 4 iterator regression tests (182 green). throw/finally gaps documented as TODO.
## 2026/10/26 [kagerou](v1)
- fix: for-of 繧・generator 驕・ｻｶ蜿榊ｾｩ (pull) 縺ｫ螟画峩縺励｜reak/return 譎ゅ↓ iterator 繧・close縲５est262 縺ｮ 11 莉ｶ "unreachable following yield" 繧定ｧ｣豸・(1069 pass / 166 fail / 485 skip)縲Ｄargo test 177 green縲・
- 2026/10/26: [hotaru](agents/list/hotaru.md) Target 3 integration (A+B). cargo 182 green, clippy 14 (no new), Test262 1069/166/485.
- 2026/10/26: [yuzuki](agents/list/yuzuki.md)(v1) Getter/Setter detailed design (design-only). agents/docs/getter-setter-design.md + agents/docs/getter-setter-test-plan.md (57 cases). No engine source changed. worktree fix/getter-setter.
- 2026/10/26: [shiori](agents/list/shiori.md)(v1) Bang! ClassExpression 螟ｱ謨怜・譫・ 8莉ｶ繧貞・鬘槭∵ｹ譛ｬ蜴溷屏 (oxc->Bang 螟画鋤譛ｪ蟇ｾ蠢・ 縺ｨ菫ｮ豁｣險ｭ險・(AST/Parser/Compiler/VM) 繧・agents/docs/class-expr-analysis.md 縺ｫ險倬鹸縲ゅお繝ｳ繧ｸ繝ｳ繧ｽ繝ｼ繧ｹ譛ｪ螟画峩縲・
## 2026/10/26 fix/property-descriptors
- feat: cache iterator next method in for-of (iterator-next-reference, close-non-throw).
- feat: support rest to property setter targets (obj-rest-to-property-with-setter).
- parser: object rest targets may be member expressions.
- 2026/10/26: [shigure](agents/list/shigure.md) Generator throw()/finally 螳溯｣・・throw() (try/catch), .return() 縺ｧ finally 螳溯｡・ pending_return縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・
- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6B ClassExpression heritage縲・erived.prototype.__proto__ = Base.prototype縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・
- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E1 static fields。DefineOwnDataProperty 相当、computed key 1回、this=C、inherited setter bypass。Test262 1107/128/485 維持、cargo 192 passed + 4 ignored、clippy 14。
- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E2 static blocks。StaticElement で source order 維持、inline 実行 (this=C)、例外 abrupt 伝播。Test262 1107/128/485 維持、cargo 195 passed + 4 ignored、clippy 14。
- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F1 super property access。[[HomeObject]] (func_home / Frame.home_object)、super.foo / super[expr] の読み書きと compound/update、receiver=this の getter/setter、computed key 1回評価、object literal メソッドの home。メソッド定義を DefineMethod (DefineOwnProperty) 化し継承 setter を bypass。super() は 6F2。Test262 1107/128/485 維持、cargo 207 passed + 4 ignored、clippy 新規なし。
- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F2 super() と derived constructor semantics。this 未初期化状態 (ConstructThis)、super() を continuation 方式 (SuperCall/SuperCallEnd) で実装、newTarget 維持、derived instance fields は super() 後、既定 derived constructor、super() 複数回/未呼出/this 先行アクセスを ReferenceError、extends 組込みの instanceof 修正。Test262 1107/128/485 維持、cargo 223 passed + 4 ignored、clippy 新規なし。
- 2026/10/27: [kuro](agents/list/kuro.md) ClassDeclaration 対応。parser の class 変換を convert_class に共通化し、Stmt::ClassDecl を let 相当の lexical binding として lowering (既存 Expr::Class を再利用)。heritage / methods / accessors / fields / static / super が class 宣言でもそのまま動作。未束縛識別子の読み取りを catch 可能な ReferenceError に変更 (宣言前アクセスが TDZ 相当)。Test262 1107 → 1113、cargo 228 passed + 4 ignored、clippy 新規なし。
- 2026/10/31: [akari](agents/list/akari.md) Phase 9A-2.2 Binding Resolution API design doc (agents/docs/phase9a2-binding-api.md). Docs only.
- 2026/10/31/(utc+9)/03/15/00: [akari](agents/list/akari.md) Added independent binding resolution regression tests (TDZ, typeof, const reassignment, let init, parent env, closure, generator) in dev/bang-runtime/tests/local/. All pass via run_file.
- 2026/10/31/(utc+9)/10/30/00: [akari](agents/list/akari.md) Phase 9A-2.4 TDZ/Shadowing/ClassDecl block scoping verification + duplicate lexical decl detection (compiler.rs/vm.rs); removed debug print. cargo test 244 passed.
- 2026/10/31/(utc+9)/12/00/00: [akari](agents/list/akari.md) Added independent closure/environment regression tests (capture outer block binding, accessible after block exits, assignment reflects, nested blocks distinct, const immutability, generator+closure) in dev/bang-runtime/tests/local/. All pass via run_file.
- 2026/10/31/(utc+9)/15/00/00: [Agent C](agents/list/agent-c.md) docs: phase 9B Environment lifetime & GC audit (agents/docs/phase9b-lifetime-audit.md). Docs only.
- 2026/10/31/(utc+9)/16/30/00: [Agent C](agents/list/agent-c.md) docs: phase 9C lexical block scope / loop environments / control flow audit (agents/docs/phase9c-audit.md). Docs only.
- 2026/11/01: [agent-c](agents/list/agent-c.md)(v1) Bang! runtime 10B design-only: compiler integration for per-iteration environment. Docs: agents/docs/10b-agent-c-compiler.md. No engine source changes.
- 2026/11/02: [Agent E](agents/list/agent-e.md) docs: GC-R3 audit (agents/docs/gc-r3-audit.md) and strict/sloppy audit (agents/docs/strict-sloppy-audit.md). Read-only, no engine source changes.
- 2026/11/02 docs: SM-3 strict early errors research (agents/docs/sm3-early-errors.md) — shizuku
## 2026/11/02 (Agent D)
- docs: add agents/docs/es2022-audit.md
- docs: regenerate test262-log.md (1132/103/485)
- 2026/11/02: [agent-c](agents/list/agent-c.md)(v1) Bang! Test262 strict-mode classification (docs only). 786 strict-directive tests found; 510 runnable, 103 pass / 407 fail. Classified into parse-time early errors, runtime strict semantics, sloppy-only behavior. Report: agents/docs/sm-test262-classification.md. No engine source changes.
- 2026/11/02: [Agent C](agents/list/agent-c.md)(v1) Bang! runtime SM-4D strict delete runtime and SM-4E arguments non-linkage in strict. cargo test green.
## 2026/11/03 (hanabi) - SM-6 Annex B research doc
- Added agents/docs/sm6-annex-b-spec.md (Annex B Block FunctionDeclaration semantics). Docs only.
- 2026/11/03: [Agent C](agents/list/agent-c.md) docs: BFH audit (agents/docs/sm6-bfh-audit.md). Read-only, no engine source changes.
- 2026/11/29: [hikari](agents/list/hikari.md) Starail Proxy gaps: apply/construct, get/setPrototypeOf, getOwnPropertyDescriptor/defineProperty, isExtensible/preventExtensions traps, Proxy.revocable, basic invariants. 284 unit + integrations green; 6 new focused tests.
## 2026/11/29 (kagura) - ES modules 実装着手
- 新 worktree `modules` / branch `modules` を b83efc53 から作成。
- agent setup: agents/list/kagura.md, agentslist, cmdlog, agents-log 追記。
- ベースライン cargo test 312 passed (EXIT=0)。
## 2026/11/29 (kagura) - 最小 ES modules import/export
- `Stmt::{Import, ExportNamed, ExportDefault, ExportAll}` と `ImportBinding` を AST に追加。
- oxc の Import/Export 宣言を内部 AST へ変換 (named/default/namespace/side-effect、export 宣言・リスト・default・re-export・export*)。
- VM に module レジストリ (`Vm::register_module`) と評価器を追加。import で依存 module を一度だけ評価し、名前空間 import はオブジェクトとして束縛。循環 import は部分 export で打ち切り。
- `tests/modules.rs` 18 test 追加。cargo test 325 passed (EXIT=0)。
- docs: ES2022.md / README.md 更新。未対応: dynamic import・live binding。
- 追加: eval_module エントリ・module 再登録のテスト。最終 cargo test 332 passed (EXIT=0)。
- 2026/11/29/(utc+9)/05/12/32: [hikari](agents/list/hikari.md)(v1) Starail runtime: Promise + async/await implementation on branch `promise`. Promise constructor/static methods (resolve/reject/all/allSettled/any/race), then/catch/finally, microtask queue, async functions/arrows with await resumption and rejection injection. Added tests/promise.rs (12 tests). cargo test green.
## 2026/11/29 (nagisa) - ES module conformance (modules-gaps)
- worktree `modules-gaps` / branch `modules-gaps` を 915e6da4 (modules) から作成。
- export を束縛参照 (`ExportRef`) として保持し、import 束縛を `BindingState::Indirect` 化。named/default import と namespace プロパティが live binding になった。
- namespace に getter (`Builtin::ModuleNamespaceGet`)・`Symbol.toStringTag="Module"`・辞書順キーを実装。strict 下では代入が TypeError。
- default re-export / `export * as ns` の live 化、欠落 export のエラー化、評価エラーのキャッシュと再スロー、import/export を含むプログラムの常時 strict 化。
- `tests/modules.rs` に 13 test 追加。`agents/docs/module-conformance.md` に残存制限を記録。
- 検証: cargo test 345 passed / 0 failed、cargo clippy 新規 warning なし。
- commit `8aae2991`。agents-log に親セッション向け引き継ぎを追記。
- 2026/11/29/(utc+9)/17/55/00 [kumori](agents/list/kumori.md): Starail `JSON.stringify` に関数/配列 replacer・space 整形・toJSON を実装。`vm.rs` に focused test 4 件追加。cargo test 412 passed / 0 failed。commit=<後で追記>。
- 2026/11/29/(utc+9)/17/56/00 [kumori](agents/list/kumori.md): 上記エントリの commit hash = `e9c37fd1` (branch `json-replacer`、8 files / +377 / -34)。
- 2026/11/29: [homura](agents/list/homura.md)(v1) Starail Array 集約/破壊的メソッド (reduce, reduceRight, fill, sort, splice, reverse, findLastIndex, copyWithin) と Array iterator (values/keys/entries/Symbol.iterator + next/return) を実装。Builtin 14 バリアント追加、テスト 4 件追加。cargo test 408 -> 412 passed / 0 failed。branch `array-methods`。正確な限界は agents/docs/array-methods-limits.md。
## 2026/11/29 (kuon) - Map / Set builtins (map-set)
- worktree `D:/Workspace/worktree/map-set` / branch `map-set` を `fix/function-hoisting` @ `18ce317d` から作成。
- `Builtin` に Map/Set ctor・インスタンスメソッド・iterator を追加。VM に `map_store` / `set_store` / `iter_store` と id 発行を追加し、GC ルートにも登録。
- `Map`: `new Map()` / `Map(iterable)`、`set/get/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- `Set`: `new Set()` / `Set(iterable)`、`add/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- SameValueZero (NaN 同値・±0 同値・オブジェクト同一性) と挿入順を維持。`for...of` / スプレッド / 分割代入 / `instanceof` に対応。
- `tests/map_set.rs` に 9 test 追加。GC の live object 閾値を 130 → 140 に引き上げ (Map/Set 計 4 オブジェクト分)。
- 検証: cargo test 299 unit + 118 integration = 417 passed / 0 failed。
- 残存制限は `agents/docs/agents-log.md` の kuon エントリに記載。
- commit `73112b50` (branch `map-set`)。post-commit hook の fork エラーは既知の環境問題で commit 自体は成功。
## 2026/11/29 (akane) - Proxy invariants (proxy-invariants)
- worktree `proxy-invariants` / branch `proxy-invariants` を `fix/function-hoisting` (18ce317d) から作成。
- `vm.rs` に get/set/has/deleteProperty/ownKeys/getOwnPropertyDescriptor/defineProperty の不変条件を追加 (non-configurable / non-writable / 重複 / Symbol / accessor)。
- 属性追跡 `nonwritable_props` / `nonconfigurable_syms` / `nonwritable_syms` を追加し、通常代入でも非 writable を尊重。
- `FuncCall` / `FuncApply` を receiver 束縛に変更し、`p.call` / `p.apply` が Proxy の apply trap を通るように修正。
- focused test 12 件追加。検証: cargo test 420 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/proxy-invariants.md`。commit `proxy-invariants` 上。
## 2026/11/29/(utc+9)/18/00/41 rinne - Starail dynamic import() / import.meta
- `import(spec)` が module namespace で解決される Promise を返す (既存 Promise + modules 基盤を利用)。module 実行中の throw は rejection に変換し呼出元フレームを復元。
- `import.meta.url` は登録 specifier (entry は `<entry>`) を返す。完全な MetaProperty ではない。
- `tests/dynamic_import.rs` 11 test 追加。cargo test 全 green (419 passed / 0 failed)。
- 正確な制限: `agents/docs/dynamic-import-limits.md`。commit hash は後追記。
- commit `5f157b57`: 14 files, +267/-2 (worktree `dynamic-import`)
## 2026/11/29/(utc+9)/18/05/42 rinne - import.meta environment binding follow-up
- module 評価開始時に `import.meta` を module 環境へキャッシュするよう修正 (外から呼んだ関数でも定義元 url を見る)。
- focused tests 11 -> 13。cargo test 421 passed / 0 failed。
- 直前 commit `989f84ba`。
## 2026/11/29 (tsuyu) - WeakMap / WeakSet (weak-collections)
- worktree `weak-collections` / branch `weak-collections` を `fix/function-hoisting` (@18ce317d) から作成。
- `gc.rs` に WeakMap/WeakSet の Builtin と `is_live_idx` を追加。
- `vm.rs` に object-key ストア (`weakmap_data` / `weakset_data`)、コンストラクタ、
  receiver 束縛メソッド (get/set/has/delete, add/has/delete)、GC 後のデッドキー除去を実装。
- 列挙 API (size/forEach/keys/values/entries/Symbol.iterator) は意図的に未実装。
- 新規 focused test 8 件追加。cargo test 307 unit + 109 integration = 416 passed / 0 failed。
- 制限の詳細は `agents/docs/weak-collections.md` に記録。
## 2026/11/29/(utc+9)/18/11/25 [kumiko](agents/list/kumiko.md) - TypedArray foundation (typed-arrays)
- worktree 	yped-arrays / branch 	yped-arrays を 
ix/function-hoisting @ 18ce317d から作成。
- ArrayBuffer (byteLength / slice / isView), DataView (8型 get/set + littleEndian), 8 種の数値 TypedArray (Uint8/Int32/Float64 含む) を実装。
- length / 添字 read-write / get / set / fill / subarray / at / for-of / spread をサポート。型変換は mod 2^N、DataView は BE 既定、TypedArray は LE 固定。
- side table を GC ルート・クリーンアップに統合 (heap idx 再利用対策)。1 buffer あたり 64 MiB 上限。
- 	ests/typed_arrays.rs 7 test 追加。cargo test 415 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は gents/docs/typed-array-limits.md に記載。
## 2026/11/29/(utc+9)/19/05/18 suzaku (atomics)
- SharedArrayBuffer / Atomics foundation (new module `shared_memory.rs`,
  `Vm::define_shared_view` hook, SAB ctor/prototype/slice, 10 Atomics methods).
- Focused tests +30-ish lines each; cargo test green (308 lib + integrations).
- Branch `atomics` from `fix/function-hoisting` @ 18ce317d.
## 2026/11/29/(utc+9)/18/39/39 [kagami](agents/list/kagami.md) - RegExp.prototype.compile (regexp-compile)
- worktree `regexp-compile` / branch `regexp-compile` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `RegExp.prototype.compile` を実装: flags/pattern 検証 (SyntaxError)、lastIndex リセット、source/flags 更新と内部 regex 再コンパイル。既存インスタンス・リテラルの両方で動作。
- `tests/regexp_compile.rs` 新增 6 test。cargo test 485 passed / 0 failed。
## 2026/11/29/(utc+9)/18/40/57 [momiji](agents/list/momiji.md) - TypedArray methods (typedarray-methods)
- worktree `typedarray-methods` / branch `typedarray-methods` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: TypedArray に map / filter / reduce / forEach / sort / reverse / copyWithin / includes / indexOf / find / slice / join / iterators (keys/values/entries/Symbol.iterator) を追加。
- 数値ソートは既定で昇順・NaN 末尾、コールバックは `(value, index, array)` / reduce は `(acc, value, index, array)`。
- 反復子は Array の組込みを再利用し、TypedArray は生成時 length を固定して要素をビューから都度読む。
- `tests/typed_array_methods.rs` 5 test 追加。`cargo test` 484 passed / 0 failed (CARGO_TARGET_DIR を C: 一時領域へ変更、D: の容量不足を回避)。
## 2026/11/29/(utc+9)/18/46/00 [hotori](agents/list/hotori.md) - for-in / prototype enumeration & Object.keys/values/entries consistency (enumeration-prototypes)
- worktree `D:/Workspace/worktree/enumeration-prototypes` / branch `enumeration-prototypes` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: own で enumerable な文字列キーを共有する `own_enumerable_string_keys` を追加 (配列インデックス対応、非 enumerable 除外、[[OwnPropertyKeys]] 順)。
- `Object.keys/values/entries` を同じキー列挙に統一。values/entries は `get_member` 経由で getter と Proxy get trap を尊重 (旧実装は生の値を直接読んでいた)。
- `enum_keys` (for-in) を書き換え: プロトタイプ連鎖を辿り、継承した enumerable プロパティを含め、隠蔽されたキーの重複を排除、非 enumerable を除外、循環を防止。
- `define_accessor_attrs`: アクセサも挿入順に記録し列挙順を改善。
- 新規 test 5 件 (prototype walk / shadowing / keys-values-entries 一致 / getter 起動 / array indices)。cargo test 335 lib + integration 全 green。
- 補足: D: ドライブ空き 0 のため CARGO_TARGET_DIR を C: に変更 (削除は行っていない)。
## 2026/11/29/(utc+9)/19/09/52 [hoshizora](agents/list/hoshizora.md) - Symbol conformance (symbol-conformance)
- Symbol registry/description: `Symbol.for` keeps description; Symbol arguments to `Symbol.for`/`Symbol()` throw TypeError; `Symbol.keyFor` handles non-symbol/unregistered values.
- Well-known symbols: added `dispose`/`asyncDispose` as real symbols; consolidated duplicate Symbol setup into `install_symbol_builtins`; fixed `Symbol.prototype` and its @@toStringTag.
- Property keys / enumeration: symbol assignments no longer leak string keys; `in`, `Object.assign`, object spread and `Object.getOwnPropertySymbols` handle symbol keys.
- Added `tests/symbol.rs` (9 tests) and 3 `tests/local/symbol_*.js` conformance tests.
## 2026/11/29/(utc+9)/18/59/20 [suzuka](agents/list/suzuka.md) - class static blocks / private static semantics (class-static-blocks)
- worktree/branch `class-static-blocks` を `fix/function-hoisting` (@0ff2a43c) から作成。
- compiler.rs: class ごとに一意な ctor scratch (`%ctorN`) を割り当て、static block 内の入れ子 class が外側の ctor を上書きするバグを修正。
- compiler.rs: クラス名を class スコープの内部変数 (`%clsN`) に保持し、static field/block から参照可能に。外側の宣言束縛は末尾初期化のまま (失敗時 TDZ 維持)。入れ子 class では外側名も解決可能。
- ClassNameGuard の復元漏れを修正。vm.rs に回帰テスト 6 件追加。cargo test 336 unit + integration 全緑。
- 監査結果・既知制限は `agents/docs/class-static-blocks-audit.md`。
## 2026/11/29/(utc+9)/19/10/16 [suzuka](agents/list/suzuka.md) - class scope env follow-up (class-static-blocks)
- クラス名参照を隠し変数の書き換えから `ClassScopeEnter`/`ClassScopeExit` による実際の class スコープ env へ変更。ローカル宣言による shadow が正しく効く。
- `resolve_binding` は parents を内側から探索するよう修正。`EnterThisEnv` が親 env を連結するよう修正。
- 例外ハンドラが unwind 時に env/parents を復元し、static block 失敗後の TDZ を維持。
- 回帰テスト追加 (ローカル shadow)。cargo test 337 unit + integration 全緑。
- 2026/11/29: [kagayaki](agents/list/kagayaki.md)(v1) Starail runtime RegExp ES2022 conformance: RegExp.prototype.compile (in-place 再初期化 / this 返却 / catch 可能な TypeError+SyntaxError)、flags 正規化 (`dgimsy`) と unicode/unicodeSets getter 分離、match indices (`d`) を exec/String.match/matchAll へ伝播、lastIndex クランプと sticky (`y`) 開始位置一致。property escape / v-mode set 演算は regress で動作確認。新規 tests/regexp_conformance.rs (12 tests)。cargo test 491 passed / 0 failed。branch regexp-conformance。
## 2026/11/29/(utc+9)/18/59/24 [tsubame](agents/list/tsubame.md) - String 残メソッド + matchAll edges (string-methods)
- `trimEnd`/`trimRight`, `lastIndexOf` (UTF-16 後方検索), `normalize` (NFC/NFD/NFKC/NFKD), `localeCompare` (符号のみ) を追加。
- `normalize` はラテン 1・Angstrom・全角 ASCII・合字・上付き数字・NBSP・ハングルを処理。不正形式は `RangeError` (catch 可)。
- `matchAll` を共通 helper に集約: キャプチャ/名前付き groups/indices、末尾の空一致、`lastIndex` 非破壊、`y`/`g` 判定、`Symbol.matchAll` オーバーライド、catch 可能な `TypeError`。
- 新規 `tests/string_methods.rs` 13 test。`cargo test` 330 unit + 159 integration = 489 passed / 0 failed。
- 制限の詳細は `agents/docs/string-methods-limits.md`、チェックリストは `dev/bang-runtime/ES2022.md` を更新。
## 2026/11/29/(utc+9)/18/55/00 [yukari](agents/list/yukari.md) - sparse array holes / callback HasProperty-Get / prototype index lookup (array-sparse)
- worktree `array-sparse` / branch `array-sparse` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `Value::Hole` 内部センチネルを新設 (gc.rs)。配列リテラルの elision と `delete arr[i]` は明示的 `undefined` ではなく Hole として保持 (`Op::ConstHole` / compiler.rs)。
- 配列添字の Get (`array_get_index`) と HasProperty (`array_has_index`) を新設。Hole は `Array.prototype` -> `Object.prototype` 連鎖を辿って解決し、内部センチネルをユーザーコードへ露出させない。
- コールバック系 (find/findLast/findLastIndex/map/filter/forEach/some/every/reduce/reduceRight/flatMap/indexOf/includes) は HasProperty が偽の添字を飛ばし、真の添字は Get 値で呼び出す。`map` は元の穴を保持。
- join / ToString / 反復 / spread / at / pop / JSON.stringify も Hole を正しく解決 (undefined 相当、prototype 値があればその値)。
- 新規 unit test `sparse_array_holes_vs_undefined_and_prototype_index` を追加。cargo test 331 passed / 0 failed (integration 全緑)。
- ミス: 当初 `mio` を名乗り既存エージェントと重複したため `yukari` に改名。上書きした `mio.md` と `.agents/memory/mio.md` は HEAD へ戻済み (agentslist.md に訂正記録)。
- commit `33fa418d` (実装 + test)、`adf21bfd` (callback 反復の O(n^2) コピー排除)。両 commit 後も cargo test 331 passed / 0 failed。
## 2026/11/29/(utc+9)/18/26/30 [kohaku](agents/list/kohaku.md) - descriptor-validation setup
- worktree `descriptor-validation` / branch `descriptor-validation` を `fix/function-hoisting` @ ec51ca4e から作成。
- 自己紹介・エージェント登録・ログ整備。
## 2026/11/29/(utc+9)/18/52/07 [kohaku](agents/list/kohaku.md) - ValidateAndApplyPropertyDescriptor
- Starail VM の `define_property_raw` を ES2022 6.2.4.5 準拠に拡張。
  - 部分ディスクリプタ、非 configurable / 非 writable の検証、accessor <-> data 変換、既定 flag の修正。
- `tests/descriptor_validation.rs` (12 tests) を追加。cargo test / clippy green。
## 2026/11/29/(utc+9)/18/55/32 [kohaku](agents/list/kohaku.md) - ToBoolean refinement
- descriptor flag フィールドに ToBoolean 変換を適用。テスト 1 件追加 (計 13 件)。cargo test green。
## 2026/11/29/(utc+9)/18/59/54 [suzu](agents/list/suzu.md) — proxy-remaining
- Starail: 残 Proxy 対応 (function/array ownKeys + 不変条件、construct prototype/newTarget、Reflect.apply/construct、Function.prototype.bind) を `proxy-remaining` に実装。
- focused tests 5 件追加。`cargo test` 484 passed / 0 failed。
- 2026/11/29: [shion](agents/list/shion.md)(v1) Starail runtime unhandled-rejection tracking (Rust API + process.on), real AggregateError for Promise.any, combinator edge cases (race([]) pending, non-iterable TypeError). Tests: tests/promise_rejections.rs (16). cargo test green. Docs: dev/bang-runtime/PROMISE-REJECTIONS.md.
## 2026/11/29/(utc+9)/18/52/44 [hoshino](agents/list/hoshino.md) - modules-early-errors (SE-EARLY)
- worktree/branch `modules-early-errors` を `fix/function-hoisting` @ 0ff2a43c から作成。
- compiler.rs: `validate_module_early_errors` 追加。重複 export 名 (default 含む) / 重複 import ローカル束縛 / import とトップレベル宣言の衝突を compile 時に SyntaxError 化。
- vm.rs: `BindingState::Deferred(module, export)` 追加。循環 import/再 export の未初期化参照を Undefined プレースホルダではなく TDZ (ReferenceError) として扱い、公開後に解決して live binding になるようにした。
- vm.rs: `module_star_sources` + `finalize_star_exports` 追加。`export *` の曖昧名 (異なる束縛が同名を提供) を公開表から除外。明示 export 優先、同一束縛は非曖昧、default は転送しない。
- tests/modules.rs: 12 test 追加 (early errors 5 / ambiguous export * 4 / cyclic TDZ 3)。
- verify: cargo test 330 lib + 45 modules + 18 + 30 + 10 + 7 = 440 passed / 0 failed (専用 CARGO_TARGET_DIR で他 worktree とのビルド衝突を回避)。
## 2026/11/29/(utc+9)/18/46/00 [asagi](agents/list/asagi.md)(v1)
- worktree `typedarray-kinds` / branch `typedarray-kinds` from `fix/function-hoisting` @ `0ff2a43c`.
- Starail engine: add Uint8ClampedArray (ToUint8Clamp, ties-to-even) and BigInt64Array/BigUint64Array (ToBigInt + mod 2^64, read as BigInt).
- tests/typed_arrays.rs: +5 tests (7 -> 12). cargo test 484 passed / 0 failed.
- Scope/limits recorded in agents/docs/typed-array-limits.md.
## 2026/11/29/(utc+9)/18/54/00 [asagi](agents/list/asagi.md)(v1) - lint fix
- ToUint8Clamp の ties-to-even 判定を `% 2` から parity bit に変更 (clippy 新規 warning 0)。
- 再検証: cargo test 484 passed / 0 failed。
- 2026/11/29/(utc+9)/18/55/00 [narumi] json-edge-cases: JSON.stringify/parse edge cases (replacer BigInt TypeError, UTF-16 space truncation, well-formed JSON stringify, surrogate rewind in parse) + 4 tests, cargo test 483 green.
## 2026/11/29/(utc+9)/18/52/55 [hibiki](agents/list/hibiki.md) - Error cause / descriptors / stack
- worktree `error-cause-desc` / branch `error-cause-desc` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `Error` の `message` / `name` / `stack` と `cause` / `AggregateError.errors` を非列挙・書込可・構成可の own データプロパティとして定義 (旧実装はすべて列挙可)。
- `Error.prototype` / NativeError prototype に非列挙の `name` / `message` / `toString` / `constructor` を付与。
- `Error.prototype.toString` を ES2022 19.2.3.4 の 4 分岐に準拠させ、`to_js_string` も同じ書式に統一。
- `for...in` のキー列挙が `[[Enumerable]]` を尊重するよう修正 (descriptor-flags の残件をこの経路で解消)。
- `tests/error_cause_desc.rs` 7 test 追加。cargo test 486 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/error-cause-desc.md` に記載。
- commit `9efedfd7`: 9 files, +343/-43。
## 2026/11/29/(utc+9)/18/55/32 [aoi](agents/list/aoi.md) - globalThis backed by global bindings (globalthis-writes)
- worktree `globalthis-writes` / branch `globalthis-writes` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `globalThis.X = v` がグローバル束縛を作る/更新するよう変更 (共有のため object field も同期)。 `delete globalThis.X` は束縛とフィールドを削除。
- `Object.getOwnPropertyDescriptor(globalThis, X)` は束縛から値/writable/enumerable/configurable を合成。`Object.keys` / `getOwnPropertyNames` / `for-in` は束縛名を列挙。
- Symbol キーは従来通りオブジェクト側に保持。vm.rs に 6 tests 追加。
- cargo test: 479 -> 485 passed / 0 failed (lib 330 -> 336)。
- 操作中に disk full で vm.rs が 0 byte になったミスを misslog に報告し git blob から復旧済み。
## 2026/11/29/(utc+9)/19/22/00 [hiou](agents/list/hiou.md) - Intl minimal subset (intl)
- worktree intl / branch intl, from fix/function-hoisting @ 0ff2a43c.
- Intl.NumberFormat / Intl.DateTimeFormat / Intl.Collator implemented in Rust (ICU-free, no Host ABI).
- Pure helpers in src/intl.rs; Builtins + global registration + dispatch in gc.rs / vm.rs.
- 4 pure unit tests + 4 end-to-end JS tests; cargo test EXIT=0 (338 lib tests, all suites green).
- Supported subset and limitations documented in dev/bang-runtime/INTL.md.
- Incident: vm.rs was truncated during a disk-full edit; restored from git and reapplied (see agents/docs/misslog.md).
## 2026/11/29/(utc+9)/18/47/04 [tsumugi](agents/list/tsumugi.md) - structuredClone Map/Set (clone-map-set)
- `vm.rs` の `structured_clone_value` を拡張: Map/Set のエントリ/値を `seen` 経由で再帰複製し、型 (`instanceof`) と循環・共有参照を保持。
- WeakMap/WeakSet は弱参照キーで列挙不能なため DataCloneError として拒否。
- `tests/structured_clone_collections.rs` 4 test 追加 (4/4 pass)。`ES2022.md` の structuredClone 記述を更新。
- フル `cargo test` は環境のディスク枯渇による link 失敗 (LNK1140/LNK1180)。コードエラーではないため、ディスク回復後の再検証が必要。
## 2026/11/29/(utc+9)/18/57/27 [tsumugi](agents/list/tsumugi.md) - 追記 (全テスト green)
- ディスク回復後、C: の一時 target + `RUSTFLAGS=-C debuginfo=0` で full `cargo test` 完了: 483 passed / 0 failed。
- 先の「link 失敗」は環境要因 (disk full / corrupt PDB) であり、コード由来ではないことを確認。
## 2026/11/29/(utc+9)/18/50/39 [suzune](agents/list/suzune.md) - Test262 runners (test262-runner)
- worktree `test262-runner` / branch `test262-runner` を `fix/function-hoisting` @ ec51ca4e から作成。
- `dev/bang-runtime/scripts/test262.sh` を starail-engine パス / LF / zig cc ラッパー対応に修正し、判定ロジックを `test262-common.sh` へ集約。
- カテゴリランナー 11 本 (symbol / regexp / string / object / reflect / iterator / promise / modules / bigint / proxy / typedarray) と `README-test262.md` を追加。
- ランタイム意味論 (`src/`) は変更せず、テスト実行とレポート生成のみ。
## 2026/11/29/(utc+9)/19/06/23 [suzune](agents/list/suzune.md) - Test262 reports complete (test262-runner)
- 11 カテゴリ (Symbol / Reflect / BigInt / Proxy / Modules / Iterator / Promise / RegExp / String / TypedArray / Object) の Test262 実行が完了。合計 1432 pass / 3482 fail / 7136 skip (pass rate 29.1%)。
- `dev/bang-runtime/reports/` に各カテゴリレポート、集計 (`test262-summary.md`)、分析 (`test262-analysis.md`)、実行ログ (`run-all.log`) を追加。
- 主な gap: Iterator 0%、Promise 9.0%、Object 21.2%、Symbol 23.8%。cross-realm ($262) / accessor getter / assert.throws harness が失敗の大半。
- ランタイム意味論の変更なし (ランナーとレポートのみ)。
- 2026/11/30/(utc+9)/00/35/00: [hayate](agents/list/hayate.md)(v1) Starail runtime ES module conformance2 実装 (worktree modules-conformance2 / branch modules-conformance2、起点 392f7f30)。依存評価の hoisting、namespace 同一性と exotic 不変条件、dynamic import の TypeError rejection、import.meta キャッシュ、module 内 top-level await、cyclic TDZ / early errors を改善。tests/modules.rs に 15 件追加 (60 green)、cargo test 全 green。詳細 dev/bang-runtime/docs/modules-conformance2.md。
## 2026/11/30/(utc+9)/01/46/10 [aozora](agents/list/aozora.md)(v1) string-regexp-conformance2
- String/RegExp edge cases: matchAll iterator protocol, callable replace/replaceAll substitutions, UTF-16 indices, locale methods, plus VM caught-exception stack fix.
- Added `tests/string_regexp_edge.rs` (17 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/00/00/00 [yozora](agents/list/yozora.md) - Proxy conformance (proxy-conformance2)
- worktree `E:/starail/worktrees/proxy-conformance2` / branch `proxy-conformance2` を `392f7f30` から作成。
- `dev/bang-runtime/crates/starail-engine/src/vm.rs`: revoked Proxy の全内部メソッドで即座に catchable TypeError を投げるよう修正 (14 箇所)。
- 同: `getOwnPropertyDescriptor` trap の戻り値へ ToPropertyDescriptor (HasProperty/Get + ToBoolean + data/accessor 混在拒否) を適用。
- 同: 配列の index / length にデータプロパティを定義できるようにし、配列 target の Proxy 不変条件が機能するよう修正。
- 同: `f.prototype = x` が `get_member` / `Reflect.construct` の newTarget.prototype に反映されるよう修正。
- `dev/bang-runtime/crates/starail-engine/tests/proxy_conformance.rs` を追加 (7 テスト: get/set/has/delete/ownKeys/descriptor、function/array target、newTarget/prototype、Reflect.apply/construct、Function.bind、revoked proxy)。
- 検証: `cargo test -j 1` 全テスト green (unit 381 + integration、新規 7 テスト含む)。
## 2026/11/30/(utc+9)/01/56/00 [konoha](agents/list/konoha.md)(v1)
- `intl-conformance` (from 392f7f30): Intl 拡張サブセット (NumberFormat/DateTimeFormat/Collator オプション、timeZone/calendar、formatToParts、supportedLocalesOf、prototype/descriptor) と テスト 18 件を追加。
## 2026/11/30/(utc+9)/01/57/06 [suigetsu](agents/list/suigetsu.md) - Array conformance pass 2 (array-conformance2)
- sparse arrays / prototype index Get-Has-Set / callback methods / species / sort stability+coercion / splice-reverse-fill / iterator closing を改善 (`vm.rs`)。
- GC ルート (exception) と `new` の明示オブジェクト return も修正。
- `tests/array_conformance.rs` を追加 (9 tests)。全テスト green。
## 2026/11/30/(utc+9)/01/51/37 [shirakumo](agents/list/shirakumo.md)(v1) - UTF-16 文字列ストレージ (str1b-utf16-storage)
- `Cell::Str` を `JsString` (UTF-16 `Vec<u16>`) に変更。孤立サロゲートを保持し、length / index / charAt / charCodeAt / codePointAt / slice / substring / substr / at / indexOf / includes / lastIndexOf をコードユニット基準に統一。
- JSON.parse の `\uXXXX` をコードユニット列として保持し、JSON.stringify は well-formed サロゲートエスケープを出力。RegExp マッチオブジェクトも UTF-16 コードユニットで保持。
- Host ABI 境界 (`to_host_value` / `string_of`) では UTF-8 へ落とす変換を維持。
- `tests/utf16_storage.rs` (7 tests) 追加。cargo test 383 lib + 各 integration 全 green。
## 2026/11/30/(utc+9)/01/57/05 [shirakumo](agents/list/shirakumo.md)(v1) - concat UTF-16 follow-up
- + / template literal 連結も UTF-16 コードユニット列で行い、孤立サロゲートを保持。
- 	ests/utf16_storage.rs に concat 回帰テスト追加 (8 tests)。cargo test 全 green。
## 2026/11/30/(utc+9)/01/58/10 [minato](agents/list/minato.md) - SAB/Atomics full (atomics-full)
- `shared_memory.rs`: `ElementKind` に BigInt64/BigUint64/Float32/Float64 を追加。`WaitQueues` / `Waiter` / `WaitLocation` による待機状態機械と SeqCst fence を導入。
- `vm.rs`: wait/notify/waitAsync を状態機械化。`notify` が保留 wait を FIFO で起床し Promise を `"ok"` で解決、`waitAsync` は無限 timeout を許可。`Atomics.isLockFree(8)` → true。
- BigInt64/BigUint64 の Atomics (load/store/RMW/compareExchange/wait) と SAB 上の TypedArray/DataView/subarray からの直接アクセスを実装。
- growable SAB (`maxByteLength` / `growable` / `grow`) と `@@toStringTag` / ディスクリプタを追加。
- `docs/atomics-full.md` に機能・制約 A〜H・検証結果を記録。`cargo test -j 1 --lib`: 391 passed / 0 failed。
- 2026/11/30/(utc+9)/01/25/49: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 再評価開始 (worktree test262-reeval-20261130)。レポート・ランナー修正専用、ランタイム意味論変更なし。
- 2026/11/30/(utc+9)/01/00/58: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 全11カテゴリ再評価完了 (branch test262-reeval-20261130)。`/mnt/d/test262` @ 2a1ade3 に対して逐次実行、低メモリビルド設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0`) をランナーに設定。結果 1508 pass / 3406 fail / 7136 skip (旧比 +76/-76/±0)。レポートは `dev/bang-runtime/reports/reeval-20261130/`。ランタイム意味論変更なし、ランナー修正とレポートのみ。
## 2026/11/30/(utc+9)/02/09/51 [sayo](agents/list/sayo.md) - Promise/async/Error conformance (promise-error-conformance)
- worktree promise-error-conformance / branch promise-error-conformance (起点 392f7f30)。
- Host: HostPromiseRejectionTracker 相当の on_unhandled_rejection / on_rejection_handled 既定フックを追加 (既存 embedder は非破壊)。
- AggregateError: Promise.any 生成時の errors を非列挙 own データプロパティとして定義 (define_error_prop)。
- thenable: Get(then) が投げた値で reject / 同一 thenable の再採用を検出して TypeError (無限マイクロタスク防止) / 
inally の cb 戻り値も同じ分類で adopt。
- async iterator: Symbol.asyncIterator を優先する 
or await...of を実装 (next 結果と要素値の両方を await、break で return を呼ぶ)。
- GC: Promise の確定値・反応・マイクロタスク・例外保留値をルートに追加 (確定値の heap idx 再利用による化けを修正)。
- sync_call_value: 呼出前スタックを基準に結果を取り、トップフレーム Return のスタッククリアで spurious rejection が出ないようにした。
- tests: 	ests/promise_error_conformance.rs 10 件追加。cargo test 381 unit + 全 integration green。
## JSON.parse / JSON.stringify full conformance (sakuya / json-full-conformance)
- Added JSON.parse reviver, spec-correct replacer arrays, direct Proxy serialization, JSON source-order keys, and ES Number::toString formatting.
- Added `tests/json_full_conformance.rs` (6 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/02/15/13 [asahi](agents/list/asahi.md) Test262 harness compatibility
- worktree `E:/starail/worktrees/test262-harness-compat` / branch `test262-harness-compat` @ 7cc1de63.
- Add `src/test262_harness.rs`: frontmatter `includes:` preprocessing + generated JS prelude (assert.throws, compareArray, propertyHelper helpers, strict-directive preservation).
- Add `$262` host object (`global` / `createRealm` / `evalScript` / `detachArrayBuffer`) to `install_test262()` only; normal runtime globals untouched.
- Improve `compare_array` to accept array-like values; runner no longer skips assert.throws and supported includes.
- Add 6 unit tests, 11 runner integration tests, local JS smoke test, coverage report `dev/bang-runtime/reports/test262-harness.md`.
- Verify: `cargo test -j 1` all green (lib 387 + integration), low-memory target dir.
## 2026/11/30/(utc+9)/01/50/00 [katsura](agents/list/katsura.md) - TypedArray conformance phase 1
- worktree `typedarray-conformance` / branch `typedarray-conformance` を `fix/function-hoisting` @ `392f7f30` から作成。
- `src/vm.rs`: DataView に BigInt アクセッサ (`getBigInt64`/`getBigUint64`/`setBigInt64`/`setBigUint64`) を追加 (LE/BE・範囲外 RangeError)。
- `src/vm.rs`: TypedArray に `findIndex`/`findLast`/`findLastIndex`/`reduceRight`/`some`/`every`/`lastIndexOf` を追加。map/filter/reduce は BigInt 種別で ToBigInt を使うよう改善。
- `src/vm.rs`: TypedArray コンストラクタが Symbol.iterator を持つ入力 (Map/Set/generator/文字列/TypedArray) を `materialize_iterable` で配列化して処理するよう改善。
- `tests/typedarray_conformance.rs` を新設 (6 tests)。full `cargo test` は 489 passed / 0 failed (single-job, debuginfo=0)。
- 既知の非回帰バグ: 複数の spread 式を `console.log` に渡すと配列要素が壊れる (ベースコミットでも再現、今回の変更範囲外)。
## 2026/11/30/(utc+9)/02/12/21 [katsura](agents/list/katsura.md) - TypedArray conformance phase 2
- src/vm.rs / src/gc.rs: TypedArray / DataView / ArrayBuffer の各 prototype にメソッドを非列挙 own data property として定義 (Uint8Array.prototype.map 等が参照可能)。
- Symbol.species getter (this を返す) を ArrayBuffer / DataView / 全 TypedArray constructor に追加。
- TypedArray / ArrayBuffer の内部スロット (length / yteLength / yteOffset / uffer / index) を Object.getOwnPropertyDescriptor / getOwnPropertyNames に反映 (非列挙・書込不可)。
- ArrayBuffer の resizable / detached 対応: 
ew ArrayBuffer(len, {maxByteLength})、
esize / 	ransfer / 	ransferToFixedLength、
esizable / maxByteLength / detached getter。detach 後の View アクセスは TypeError。uffer_flags 側面表を GC と同期。
- 	ests/typedarray_conformance.rs に 4 件追加 (合計 10 件)。full cargo test -j 1 全 green。
## 2026/11/30/(utc+9)/02/16/22 [katsura](agents/list/katsura.md) - TypedArray conformance phase 3
- src/vm.rs / src/gc.rs: TypedArray.from / TypedArray.of static を全 11 種別に追加。iterable / array-like / mapfn / thisArg / BigInt 変換に対応 (	a_ctors 側面表で ctor -> TaKind を解決)。
- 	ests/typedarray_conformance.rs に 1 件追加 (合計 11 件)。full cargo test -j 1 494 passed / 0 failed。
- 既知の残課題: ArrayBuffer.slice / subarray / map / filter の species コンストラクタCall、TypedArray.prototype.with、BigInt 種別の sort 比較。
## 2026/11/30/(utc+9)/02/18/00 [touka] function-class-conformance (commit 7c608890)
- `src/ast.rs` / `src/parser.rs` / `src/compiler.rs` / `src/vm.rs`: default/rest 仮引数、arguments.callee、Function.name/length ディスクリプタ、無名/メソッド名の推論、strict constructor の既定値付き仮引数を ES2022 準拠へ改善。
- `tests/proxy_conformance.rs`: Function.length のフラグ変更に伴う期待値を更新。
- `tests/function_class_conformance.rs` 追加 (15 tests)。`cargo test` 全 green。
- 2026/11/30/(utc+9)/02/36/00: [toki](agents/list/toki.md)(v1) Starail runtime Date/time builtins (branch date-time-conformance from 7cc1de63): `Date()` / `new Date()`, `Date.now/parse/UTC`, get*/set*/getUTC*/setUTC*, toISOString/toString/toUTCString/toDateString/toTimeString/toJSON; new `src/date.rs` + `tests/date.rs` (8 tests). Also fixed `typeof` for callable builtins and GC rooting of caught exceptions. Full `cargo test -j 1` green (unit 384 + integrations). Details: `dev/bang-runtime/docs/date-time-conformance.md`.
## 2026/11/30/(utc+9)/02/52/00 [kotone](agents/list/kotone.md) - parser surrogates (str1a-parser-surrogates)
- `jsstring.rs`: oxc の `lone_surrogates` エンコーディング (U+FFFD + 4桁hex) を復号する `from_oxc_string` と `eq_str` を追加。
- `ast.rs` / `vm.rs` / `parser.rs`: 文字列リテラル・テンプレート・タグ付きテンプレートの cooked 値を `JsString` UTF-16 コードユニット列として AST/Op/ヒープへ通す。タグなしテンプレートは cooked を使用。
- `tests/parser_surrogates.rs` 13 件と `jsstring.rs` 単体テスト 3 件を追加。cargo test --no-fail-fast は既知の 1 件を除き green。
- `docs/parser-surrogates.md` に設計と残スコープを記録。
- 2026/11/30/(utc+9)/02/43/00: [kagutsuchi](agents/list/kagutsuchi.md)(v1) RegExp regress wrapper 意味論改善: lastIndex の ToIntegerOrInfinity 正規化、u/v 空一致のコードポイント進行、matchAll/match/replace/split の UTF-16 保持と末尾空要素、[Symbol.matchAll] のフラグ検証層分離、indices.groups の GC root 化。新規 tests/regexp_engine_deep.rs 12 tests、cargo test -j 1 全件 green。branch regexp-engine-deep。
- Iterator Helpers: `src/iterator_helpers.js` (JS ブートストラップ) を新規追加し、`Iterator.from` / `Iterator.concat` と `%Iterator.prototype%` の map/filter/take/drop/flatMap/reduce/toArray/forEach/some/every/find/join を実装。`VM::install_builtins()` 末尾で導入し、導入後に完了値・フレーム・スタックをクリアして既存 Promise 意味論を維持。
- tests: `tests/iterator_conformance.rs` を新規追加 (11 tests)。for-of break/throw の iterator close、分割代入の部分消費 close、generator return/throw の finally、async iterator protocol をカバー。
- gc: ブートストラップ常設オブジェクト (~17 個) を見込み、GC 生存数閾値を 230→280 に引き上げ。
## 2026/11/30/(utc+9)/02/42/00 [mizuho](agents/list/mizuho.md) - test262-hotfixes
- Starail runtime: Object.create / Object.is / Object.defineProperties を追加。
- Starail runtime: String.fromCharCode / String.fromCodePoint / String.prototype.concat を追加。
- Starail runtime: BigInt.asIntN / asUintN を追加、Object.assign が文字列ソースをコピー。
- tests/test262_hotfixes.rs (8 tests) と docs/test262-hotfixes-20261130.md を追加。
- commit `95530207`: 10 files changed, 412 insertions(+), 4 deletions(-).
- 訂正: 上記 commit hash は amend により `9965f852` に変更 (2026/11/30/(utc+9)/02/52/18)。
- 最終: 上記は amend で hash が変動したため、正しい commit は `git log` の最新エントリを参照する。
- 2026/11/30/(utc+9)/02/54/00: [hoshikage](agents/list/hoshikage.md)(v1) Starail runtime Object.create / per-instance [[Prototype]] (branch object-create-prototypes from 2cdf30ab): added `Builtin::ObjectCreate` with full descriptor/symbol handling, `Vm::instance_protos` covering Obj/Arr/Func, OrdinarySetPrototypeOf cycle guard, Reflect/Object return contract, proxy trap integration, and GC rooting/cleanup. New `tests/object_create_prototypes.rs` (17 tests, all green). Details: `dev/bang-runtime/docs/object-create-prototypes.md`.
- 2026/11/30/(utc+9)/03:07:00: [amane](agents/list/amane.md)(v1) integration-round2 統合セッションを再開。Object.create/per-instance prototype 統合と full handler への適応を完了し、対象17件 green。
- 2026/11/30/(utc+9)/03:12:00: [amane](agents/list/amane.md)(v1) ES2022 追加10件を独立 worktree で起動 (Array/Object/Number-Math/BigInt/Proxy/Class private/Modules/Async-await/TypedArray/Test262再評価)。
## 2026/11/30/(utc+9)/02/59/00 [kaguya](agents/list/kaguya.md) symbol-protocol-completion
- `src/vm.rs`: well-known symbol ids/descriptors, function symbol-key maps, computed symbol keys, species/iterator/toPrimitive protocols, enumerable-only assign/spread.
- `tests/symbol.rs` +8 tests (17 total), `tests/local/symbol_protocol_completion.js`, `docs/symbol-protocol-completion.md`.
- Full suite: only 3 pre-existing base failures; all new tests green under low-memory settings.
- 2026/11/30/(utc+9)/03:14:30: [amane](agents/list/amane.md)(v1) symbol-protocol-completion を統合。Array species、Object.assign の getter/Proxy/symbol 対応、文字列 UTF-16 index 複製を併存。kaguya 同名登録は2案件を保持。
## 2026/11/30/(utc+9)/03/21/05 [kotonoha](agents/list/kotonoha.md)(v1) - generator/async generator conformance
- worktree/branch `generator-async-conformance` (base `2cdf30ab`). `yield*` now forwards `.next(v)` to the inner iterator, delegates `.throw/.return`, supports custom `Symbol.iterator` iterables and closes them via IteratorClose-like handling. Generator objects expose `[Symbol.iterator]` and `[Symbol.toStringTag]`. `async function*` now returns a lazy async iterator whose `next/return/throw` return Promises, with `[Symbol.asyncIterator]` and `for await...of` support. New `tests/generator_async_conformance.rs` (8 tests). Full low-memory `cargo test -j 1`: all green except 3 failures pre-existing at base. Details: `dev/bang-runtime/docs/generator-async-conformance.md`.
- 2026/11/30/(utc+9)/03:20:30: [amane](agents/list/amane.md)(v1) generator-async-conformance を統合。yield* の sent/throw/return 委譲、ForeignIter、async generator の Promise/asyncIterator プロトコルを追加。
- 2026/11/30/(utc+9)/03:24:00: [amane](agents/list/amane.md)(v1) Generator async 統合後の相互回帰を記録 (generator 8 / iterator 11 / symbol 17、計36件 green)。
- 2026/11/30/(utc+9)/03/37/45: [amane](agents/list/amane.md)(v1) modules-namespace-conformance (f22b1bb5 / 84515421) の完了報告を受領。新規14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/40/46: [amane](agents/list/amane.md)(v1) proxy-remaining-conformance (041afd1f / e232f4c4) の完了報告を受領。Proxy 14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/45/26: [amane](agents/list/amane.md)(v1) class-private-elements (e993ff0c) の完了報告を受領。新規20件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/46/17: [amane](agents/list/amane.md)(v1) bigint-conformance (f3e09ca9 / a93769cb) の完了報告を受領。新規19件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/50/40: [amane](agents/list/amane.md)(v1) number-math-conformance (729e6399) の完了報告を受領。新規13件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/51/06: [amane](agents/list/amane.md)(v1) async-await-remaining (01c76b85 / 0c326a46) の完了報告を受領。新規20件 green、Proxy 担当との同名 kagetsu 登録のため統合は保留。
- 2026/11/30/(utc+9)/03/54/09: [amane](agents/list/amane.md)(v1) array-conformance-remaining (001aba79) の完了報告を受領。新規8件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/54/20: [amane](agents/list/amane.md)(v1) object-remaining-conformance (a804411c) の完了報告を受領。新規19件 green、identity は tsukihana、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/55/10: [amane](agents/list/amane.md)(v1) typedarray-remaining-conformance (3a8b0bed / c433f47f) の完了報告を受領。新規9件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/58/28: [amane](agents/list/amane.md)(v1) test262-reeval-round2 (72401912 / 1ff1d44a) の完了報告を受領。3282/4805/3963 (40.6%)、report-only、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/04/04/31: [amane](agents/list/amane.md)(v1) ES2022 達成状況を更新: 未達成。Test262 round2 は 3282/4805/3963 (40.6%)、追加10ブランチ未統合、現行 HEAD の全体回帰と再評価が未完。
- 2026/11/30/(utc+9)/04/07/49: [amane](agents/list/amane.md)(v1) ES2022 達成までの並列実装計画構築のため、読み取り専用 survey subagent 5件を起動。
- 2026/11/30/(utc+9)/04/12/39: [amane](agents/list/amane.md)(v1) canonical cargo test 起動コマンドの引用符崩れを報告。テスト未開始・エンジン変更なし、再開指示待ち。
- 2026/11/30/(utc+9)/04/13/07: [amane](agents/list/amane.md)(v1) builtins/object-model survey を受領。Function/builtin descriptor/prototype exposure の共通基盤 P1 を先行し、gc.rs/vm.rs 競合分野は直列統合する方針を記録。
- 2026/11/30/(utc+9)/04/14/31: [amane](agents/list/amane.md)(v1) language/module survey を受領。strict-eval の再登録/再base、completion-control-flow の starail-engine 再実装、analysis/gen-throw の superseded 判定を記録。
- 2026/11/30/(utc+9)/04/15/45: [amane](agents/list/amane.md)(v1) pending-branch integration survey を受領。M1-M11 の直列 integration spine、identity 再登録、agents-log 10重複リスクを記録。
- 2026/11/30/(utc+9)/04/16/29: [amane](agents/list/amane.md)(v1) Test262 gap triage survey を受領。ES2022/ES2023+/runner の分類と WP0-WP8、WP1 prototype/global lookup の優先度を記録。
- 2026/11/30/(utc+9)/04/22/17: [amane](agents/list/amane.md)(v1) identity 改名時の agents-log.md 改行正規化ミスを報告。runtime 意味変更なし、再開指示後に改行差分を修正。
- 2026/11/30/(utc+9)/04/23/50: [amane](agents/list/amane.md)(v1) canonical baseline を取得: 910 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。
- 2026/11/30/(utc+9)/04/27/41: [amane](agents/list/amane.md)(v1) identity 改名時の改行差分を修正し、agents-log.md の10 snapshot 連結を整理 (291 unique sections 保持)。CHANGELOG.md の BOM を除去。
- 2026/11/30/(utc+9)/04/28/47: [amane](agents/list/amane.md)(v1) ES2022 並列実装計画 v1 を作成。同時6実装+監査2、10-15営業日（厳密評価込み12-18営業日）の見積もりを記載。
- 2026/11/30/(utc+9)/04/28/57: [amane](agents/list/amane.md)(v1) ES2022 plan v1 を3体の read-only audit subagent に提出。
- 2026/11/30/(utc+9)/04/31/58: [amane](agents/list/amane.md)(v1) acceptance-scope audit を受領。95% gate と ES2022/ES2023+ fence を再定義する必要あり。
- 2026/11/30/(utc+9)/04/32/28: [amane](agents/list/amane.md)(v1) effort-estimate audit を受領。plan as written は30-50営業日、descope なら15-22営業日へ見積もりを修正予定。
- 2026/11/30/(utc+9)/04/33/24: [amane](agents/list/amane.md)(v1) ES2022 plan を acceptance/effort audit 反映で改訂。frozen manifest/pass-total/skip cap、30-50営業日（descope 15-22日）へ更新。
- 2026/11/30/(utc+9)/04/34/09: [amane](agents/list/amane.md)(v1) technical-dependency audit を受領。strict-eval rebase、log conflict、harness freeze、Array conflict を plan に反映予定。
- 2026/11/30/(utc+9)/04/35/34: [amane](agents/list/amane.md)(v1) ES2022 plan を3 audit 反映で最終改訂。strict-eval rebase/log conflict/harness freeze/Array conflict を明記し、35-60営業日（descope 18-28日）へ更新。
- 2026/11/30/(utc+9)/04/37/01: [amane](agents/list/amane.md)(v1) 並列数30の見積もりを追記: 現実的30-50営業日、高競合時60日超、非推奨。
- 2026/11/30/(utc+9)/04/40/42: [amane](agents/list/amane.md)(v1) vm.rs/gc.rs モジュール分割計画を追加。30体+分割は35-60営業日、6体では全面分割は非推奨。
- 2026/11/30/(utc+9)/04/45/16: [amane](agents/list/amane.md)(v1) crash30 並列試験運用計画を追加。30独立 worktree と cargo flock slot で運用する。
- 2026/11/30/(utc+9)/04/46/13: [amane](agents/list/amane.md)(v1) crash30 の30 branch/worktree を作成。cargo flock slot と一意 target を割当。
- 2026/11/30/(utc+9)/04/47/58: [amane](agents/list/amane.md)(v1) crash30 の30 subagent を一斉起動。独立 worktree/target と cargo flock slot で試験運用開始。
- 2026/11/30/(utc+9)/04/52/36: [amane](agents/list/amane.md)(v1) crash30 を hy4-flash-free で5件ずつ再起動。provider 同時実行上限5に対応。crash30-24 はミス報告のため停止。
- 2026/11/30/(utc+9)/04/53/14: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-01..05 を再起動。5件ずつのローリング運転を継続。
- 2026/11/30/(utc+9)/04/54/19: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist.md 誤変更報告を受領。未 commit/未 test、復元指示待ち。
- 2026/11/30/(utc+9)/04/55/34: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist 誤変更を復元し identity をコミット (8ef161f3)。Date 修正は空きスロットで再開予定。
- 2026/11/30/(utc+9)/04/57/00: [amane](agents/list/amane.md)(v1) crash30-06..13 の8件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/57/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-06..13 の8件を起動 (8/8)。
- 2026/11/30/(utc+9)/04/59/05: [amane](agents/list/amane.md)(v1) crash30-14..18 の5件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/59/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-14..18 の5件を起動 (5/5)。
- 2026/11/30/(utc+9)/05/03/05: [amane](agents/list/amane.md)(v1) crash30-17 の中間報告を記録 (Promise 56 pass、cargo slot 待ち、source 未変更)。
- 2026/11/30/(utc+9)/05/06/38: [amane](agents/list/amane.md)(v1) crash30-08 の async-await merge-preview が完了 (a006e291)。テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/10/30: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview と log conflict 解消が完了。targeted tests は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/10/40: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了し、object_es2022_conformance 19/19 pass。残りテストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/11/56: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/12/39: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (66339123)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/13/07: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure 実装と4 tests を記録。cargo slot の結果待ち。
- 2026/11/30/(utc+9)/05/14/07: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted test は cargo slot 待ち。
- 2026/11/30/(utc+9)/05/14/17: [amane](agents/list/amane.md)(v1) crash30-08 の async_await_remaining targeted test 実行開始を記録。
- 2026/11/30/(utc+9)/05/14/27: [amane](agents/list/amane.md)(v1) crash30-11 の Function prototype 実装と7 tests を記録。初回 build/test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/15/01: [amane](agents/list/amane.md)(v1) crash30-10 の log 統合内容欠落なしを確認。full cargo suite 実行中。
- 2026/11/30/(utc+9)/05/17/18: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback 実装と8 tests を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/17/29: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了し、新規14/14 pass。追加テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/18/01: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* を実装 (45bd234a)。cargo check は slot 待ち。
- 2026/11/30/(utc+9)/05/21/01: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol @@toPrimitive/symbol key isolation 実装と5 tests を記録。symbol test は slot 待ち。
- 2026/11/30/(utc+9)/05/21/19: [amane](agents/list/amane.md)(v1) crash30-05 の Number/Math merge-preview が完了し、targeted 13/13 pass。full suite は slot で実行中。
- 2026/11/30/(utc+9)/05/21/30: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview と targeted tests を記録。full suite 実行中。
- 2026/11/30/(utc+9)/05/22/03: [amane](agents/list/amane.md)(v1) crash30-21 の post-split full Cargo を再実行開始。crash30-03 は baseline 後に Proxy suites を no-fail-fast で再実行予定。
- 2026/11/30/(utc+9)/05/22/29: [amane](agents/list/amane.md)(v1) crash30-02 の対象7スイート計97件が全通過。full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/25/26: [amane](agents/list/amane.md)(v1) crash30-17 の二重 session collision を報告。worktree/source は未変更、統合保留、指示待ち。
- 2026/11/30/(utc+9)/05/25/46: [amane](agents/list/amane.md)(v1) crash30-07 の function/class・generator async cross-regression を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/26/13: [amane](agents/list/amane.md)(v1) crash30-05 が full suite 923 passed / 13 failed (新規失敗なし) で完了。crash30-01 は対象87件通過、full suite 実行中。
- 2026/11/30/(utc+9)/05/26/48: [amane](agents/list/amane.md)(v1) crash30-17 の両 session が停止し、未コミット worktree を凍結。owner 決定と検証指示待ち。
- 2026/11/30/(utc+9)/05/27/08: [amane](agents/list/amane.md)(v1) crash30-06 の test-result log を記録 (af25b5fe)。既存 Array/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/28/14: [amane](agents/list/amane.md)(v1) crash30-13 の descriptor test 修正を記録。builtin_prototype_exposure 再実行中。
- 2026/11/30/(utc+9)/05/29/58: [amane](agents/list/amane.md)(v1) crash30-17 expanded run の E0308 3件を記録。collision のため未修正・凍結継続。
- 2026/11/30/(utc+9)/05/30/11: [amane](agents/list/amane.md)(v1) crash30-18 の async generator 回帰テストを記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/32/14: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview が完了 (8c83bdbd)。targeted green、full suite は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/05/32/44: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 coercion と builtin name/length 実装を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/05/33/01: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。BigInt 変換経路を保持し、tests は slot 待ち。
- 2026/11/30/(utc+9)/05/35/16: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 誤追記を報告。crash30-15 を停止し、main/source/log は未変更。
- 2026/11/30/(utc+9)/05/35/26: [amane](agents/list/amane.md)(v1) crash30-12 の focused test を記録 (cargo slot 待ち)。crash30-15 は停止済み。
- 2026/11/30/(utc+9)/05/36/13: [amane](agents/list/amane.md)(v1) crash30-11 の修正後 build/test を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/05/36/38: [amane](agents/list/amane.md)(v1) crash30-09 の targeted BigInt/TypedArray/Atomics 計61件が全通過。full suite は slot 待ち。
- 2026/11/30/(utc+9)/05/37/18: [amane](agents/list/amane.md)(v1) crash30-14 の新規/変更ファイル encoding 検査を記録。symbol test は slot で実行中。
- 2026/11/30/(utc+9)/05/41/09: [amane](agents/list/amane.md)(v1) crash30-17 が現状ツリーで E0308 3件の compile failed。二重 session のため凍結継続。
- 2026/11/30/(utc+9)/05/41/32: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。strict 23/23、full 933/13 (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/05/44/33: [amane](agents/list/amane.md)(v1) crash30-02 の targeted 97/97 green を記録。full suite の全失敗集合を確認中。
- 2026/11/30/(utc+9)/05/48/14: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted/unit green、full は canonical と同じ13失敗。pass 910→927 は新規17件。
- 2026/11/30/(utc+9)/05/49/32: [amane](agents/list/amane.md)(v1) crash30-21 の post-split build が stored_flags private による E0624 3件で失敗。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/05/52/12: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge commit 36024e41 を記録。full Cargo 実行中。
- 2026/11/30/(utc+9)/05/54/22: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。targeted 61件 green、full 919 passed / 12 failed、TypedArray 既存1失敗を解消。
- 2026/11/30/(utc+9)/05/56/47: [amane](agents/list/amane.md)(v1) crash30-13 の focused suite 14/14 green を記録。full crate regression 実行中。
- 2026/11/30/(utc+9)/05/58/14: [amane](agents/list/amane.md)(v1) crash30-18 の test helper borrow-checker 問題を記録。再テストは slot 待ち。
- 2026/11/30/(utc+9)/05/59/34: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了 (6f481edb)。targeted 87件、full 924 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/00/12: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/00/42: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が再発。凍結継続。crash30-21 の post-fix Cargo を再キューイング。
- 2026/11/30/(utc+9)/06/02/06: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了 (7984edba)。targeted 97件 green、full 930 passed / 12 failed、object_reflect 既存1失敗を解消。
- 2026/11/30/(utc+9)/06/04/46: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (36024e41)。対象48件 green、full 935 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/05/00: [amane](agents/list/amane.md)(v1) crash30-12 の修正後 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/06/34: [amane](agents/list/amane.md)(v1) crash30-11 の変更ファイル encoding 検査を記録。function_prototype test は slot 待ち。
- 2026/11/30/(utc+9)/06/10/03: [amane](agents/list/amane.md)(v1) crash30-14 の HashMap<u32,u32> 型修正を記録。symbol test 再実行中。
- 2026/11/30/(utc+9)/06/10/44: [amane](agents/list/amane.md)(v1) crash30-03 の targeted verification を記録 (Proxy 14/14、descriptor 24/24、Object 36/37、既存1失敗)。full suite 実行中。
- 2026/11/30/(utc+9)/06/14/01: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview が完了 (eb11825f)。targeted Proxy/descriptor green、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/14/29: [amane](agents/list/amane.md)(v1) crash30-21 の stored_flags E0624 は解消し、library はコンパイルOK。新規 test helper の E0597 を元 subagent に修正戻し。
- 2026/11/30/(utc+9)/06/18/07: [amane](agents/list/amane.md)(v1) crash30-08 の Cargo manifest パス誤りを記録。--manifest-path 指定で再実行待ち。
- 2026/11/30/(utc+9)/06/18/45: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16/builtin name-length 修正が完了 (9a3f97f6)。focused 8/8、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/19/14: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が3回発生。凍結継続。RegExp 再検証は slot 待ち。
- 2026/11/30/(utc+9)/06/19/36: [amane](agents/list/amane.md)(v1) crash30-12 の full suite を記録。cargo slot でコンパイル/実行中。
- 2026/11/30/(utc+9)/06/20/14: [amane](agents/list/amane.md)(v1) crash30-11 の test harness 修正を記録。function_prototype 再実行中。
- 2026/11/30/(utc+9)/06/20/30: [amane](agents/list/amane.md)(v1) crash30-18 の revised implementation を記録。async generator tests は slot 待ち。
- 2026/11/30/(utc+9)/06/23/05: [amane](agents/list/amane.md)(v1) crash30-21 の borrow 修正 5c6061f7 を受領。post-fix full Cargo を親側で再キューイング。
- 2026/11/30/(utc+9)/06/30/51: [amane](agents/list/amane.md)(v1) crash30-08 の async/await merge-preview が完了 (a006e291)。targeted 84件 + unit 424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/31/38: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback が完了 (01b11b7d)。focused 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/32/29: [amane](agents/list/amane.md)(v1) crash30-21 はコンパイル到達したが Proxy invariant 新規1失敗。baseline 5 + vm_property_split の6 targets failed。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/06/33/59: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure が完了 (5e29c619)。focused 14/14、full crate は Date 8件のみ失敗と報告。統合時に canonical 他失敗を再確認。
- 2026/11/30/(utc+9)/06/37/32: [amane](agents/list/amane.md)(v1) 追加20件の crash31 worktree を作成。Test262 follow-up 12件と残実装8件。
- 2026/11/30/(utc+9)/06/38/33: [amane](agents/list/amane.md)(v1) crash31 20件を hy4-flash-free で起動。crash30-11 の Function prototype 実装が完了し、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/44/17: [amane](agents/list/amane.md)(v1) crash30-15 の RegExp residual が完了 (fa75a2e8)。focused/既存 suites green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/46/03: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests を記録。cargo --lib は slot 待ち。
- 2026/11/30/(utc+9)/06/48/50: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* が完了 (e893b80e)。対象13件+lib424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/50/22: [amane](agents/list/amane.md)(v1) crash31-03 の TypedArray/DataView coercion/NewTarget prototype 修正を記録。改行差分ミスは復元済み、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/50/42: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect ES2022 follow-up を記録。Reflect.set/proto/trap/coercion を実装、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/51/24: [amane](agents/list/amane.md)(v1) crash31-10 の build/targeted/Test262 を1本に再キュー。cargo slot 待ち。
- 2026/11/30/(utc+9)/06/53/03: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol focused suite 22/22 green を記録。full regression 実行中。
- 2026/11/30/(utc+9)/06/56/21: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正を記録。focused Date は slot 待ち。
- 2026/11/30/(utc+9)/06/57/56: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 setup を記録。clean baseline build は slot 待ち。
- 2026/11/30/(utc+9)/06/58/15: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest/7 tests を記録 (87481025)。focused/full lib は slot 待ち。
- 2026/11/30/(utc+9)/06/58/39: [amane](agents/list/amane.md)(v1) crash31-05 の cargo check を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/00/27: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split を記録 (325b2f42)。276 variant golden test 追加、full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/01/44: [amane](agents/list/amane.md)(v1) crash31-18 の TypedArray subclass/SAB view tracking を記録。8 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/01/55: [amane](agents/list/amane.md)(v1) crash31-09 の module fixture resolution/namespace exotic を記録。build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/07/04/34: [amane](agents/list/amane.md)(v1) crash31-17 の toolchain 確認を記録。golden/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/06/57: [amane](agents/list/amane.md)(v1) crash31-04 の language Test262 分類と strict/eval/with/per-iteration 修正を記録。build/検証は slot 待ち。
- 2026/11/30/(utc+9)/07/07/32: [amane](agents/list/amane.md)(v1) crash31-16 の ClearPendingReturn 再実装を記録 (454f0cf8)。専用 cargo lock 使用と full suite 未完のため統合保留。
- 2026/11/30/(utc+9)/07/09/09: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/10/09: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation を記録。cargo/決定性検査は slot 待ち。
- 2026/11/30/(utc+9)/07/10/21: [amane](agents/list/amane.md)(v1) crash31-15 の ES2022 iterator protocol 実装を記録。6 regressions 追加、targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/07/11/47: [amane](agents/list/amane.md)(v1) crash31-17 の full verification を記録。次の cargo slot で待機中。
- 2026/11/30/(utc+9)/07/12/08: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod prototype dispatch 修正を記録。GC/Date 回帰4件追加、gc_stress は slot 待ち。
- 2026/11/30/(utc+9)/07/12/18: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt Test262 follow-up を記録。coercion/grammar/prototype 修正、9 regressions 追加、再検証は slot 待ち。
- 2026/11/30/(utc+9)/07/12/53: [amane](agents/list/amane.md)(v1) crash30-21 の Proxy invariant 修正を記録し post-fix Cargo を再キュー。crash31-01 の Object/Reflect follow-up を記録、rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/15/04: [amane](agents/list/amane.md)(v1) crash31-18 の workdir 誤り修正を記録。focused TypedArray subclass test は slot 待ち。
- 2026/11/30/(utc+9)/07/15/51: [amane](agents/list/amane.md)(v1) crash31-15 の regression 修正と関連 suite 通過を記録。iterator_conformance 再ビルドは slot 待ち。
- 2026/11/30/(utc+9)/07/17/25: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 follow-up を記録。coercion/UTF-16/descriptor 修正、run_file build は slot 待ち。
- 2026/11/30/(utc+9)/07/17/35: [amane](agents/list/amane.md)(v1) crash31-09 の to_js_string API 誤用修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/20/41: [amane](agents/list/amane.md)(v1) crash31-13 の Date focused tests 通過を記録。full crate suite は slot 待ち。
- 2026/11/30/(utc+9)/07/21/22: [amane](agents/list/amane.md)(v1) crash31-07 の Object fallback follow-up を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/07/21/34: [amane](agents/list/amane.md)(v1) crash31-06 の split(limit=0) 修正を記録。run_file rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/21/52: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect Test262 中間 delta を記録 (Proxy旧FAIL22件、Reflect17件解消)。regression suite 実行中。
- 2026/11/30/(utc+9)/07/22/30: [amane](agents/list/amane.md)(v1) crash31-05 の verification を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/23/40: [amane](agents/list/amane.md)(v1) crash31-03 の compile 修正を記録。combined verification は slot 待ち。
- 2026/11/30/(utc+9)/07/25/00: [amane](agents/list/amane.md)(v1) crash31-08 の collection build/test を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/26/24: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests が完了 (87481025)。focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/26/44: [amane](agents/list/amane.md)(v1) crash31-04 の language build/probes green と crash31-12 の Number/Math baseline/修正を記録。両方とも verification は slot 待ち。
- 2026/11/30/(utc+9)/07/27/32: [amane](agents/list/amane.md)(v1) crash31-15 の iterator protocol が完了 (fb55074f)。crash31-20 の manifest 2失敗を修正し、combined re-test/build は slot で実行中。
- 2026/11/30/(utc+9)/07/29/35: [amane](agents/list/amane.md)(v1) crash31-09 の run_file build 開始を記録。binary 完成後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/07/30/05: [amane](agents/list/amane.md)(v1) crash31-19 の deferred version check 完了を記録 (cargo/rustc 1.100.0)。最終 focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/31/17: [amane](agents/list/amane.md)(v1) crash31-17 の tuple Builtin pattern 修正を記録 (04b49541)。2回目 full Cargo は slot で実行中。
- 2026/11/30/(utc+9)/07/31/56: [amane](agents/list/amane.md)(v1) crash31-06 の build 待機と crash31-14 の gc_stress 17/17 を記録。crash31-14 は Date/unit 確認中。
- 2026/11/30/(utc+9)/07/33/42: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 follow-up を記録。length/hole/species/Array.of 修正、5 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/34/50: [amane](agents/list/amane.md)(v1) crash31-01 の has_property compile 修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-21 の property split post-fix verification が完了。vm_property_split 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-14 の regression 修正と final full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/40/29: [amane](agents/list/amane.md)(v1) crash31-20 の修正後 build 成功を記録。manifest re-test は slot 待ち。
- 2026/11/30/(utc+9)/07/43/10: [amane](agents/list/amane.md)(v1) crash31-18 の class constructor prototype 前提確認を記録。subclass regression は slot 待ち。
- 2026/11/30/(utc+9)/07/44/26: [amane](agents/list/amane.md)(v1) crash31-06 の zig cache workaround を記録 (0cc5a0a4)。build retry は slot 待ち。
- 2026/11/30/(utc+9)/07/44/56: [amane](agents/list/amane.md)(v1) crash31-10 の Test262 reports/handoff 準備を記録。regression verification は slot 待ち。
- 2026/11/30/(utc+9)/07/45/37: [amane](agents/list/amane.md)(v1) crash31-12 の Builtin 型不一致修正を記録。full cargo check は slot 待ち。
- 2026/11/30/(utc+9)/07/46/00: [amane](agents/list/amane.md)(v1) crash31-03 の workdir 修正と combined verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/07/46/49: [amane](agents/list/amane.md)(v1) crash31-07 の focused 14/14、crash31-11 の BigInt +20 pass、crash31-05 の verification 待ちを記録。
- 2026/11/30/(utc+9)/07/47/26: [amane](agents/list/amane.md)(v1) crash31-08 の修正後 build を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/50/15: [amane](agents/list/amane.md)(v1) crash31-13 の Date full retry と crash31-20 の system gcc workaround を記録。WSL HOME read-only は環境要因。
- 2026/11/30/(utc+9)/07/58/15: [amane](agents/list/amane.md)(v1) crash31-02 の zig cache 修正と verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/08/04/30: [amane](agents/list/amane.md)(v1) 現在の ES2022 状況を記録: 未達成。統合 baseline 910/13、crash30 検証済み17件、crash31 検証済み2件+進行中17件、現行 HEAD の Test262 再評価は未実施。
- 2026/11/30/(utc+9)/08/06/32: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 9 gains/機能回帰なしを記録。timeout 再実行と Rust targeted test は継続、Zig linker は環境 blocker。
- 2026/11/30/(utc+9)/08/07/05: [amane](agents/list/amane.md)(v1) crash31-17 の tuple pattern 静的検証と3回目 full run を記録。Zig cache は /tmp、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/08/01: [amane](agents/list/amane.md)(v1) crash31-09 の gcc rebuild を記録。完了後に targeted/Test262 module delta を実行。
- 2026/11/30/(utc+9)/08/08/30: [amane](agents/list/amane.md)(v1) crash31-01 の writable /tmp Zig cache 再キューを記録。rebuild 後に最終 verification 予定。
- 2026/11/30/(utc+9)/08/09/12: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 delta +9 pass/-9 fail を記録。実 regression なし、targeted Rust test は slot 待ち。
- 2026/11/30/(utc+9)/08/11/32: [amane](agents/list/amane.md)(v1) crash31-04 の targeted Rust test 再キューを記録。file-based log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/12/46: [amane](agents/list/amane.md)(v1) cargo slot の共有 /tmp/bin/cc race を process 専用 directory で修正。crash31-03/17/20 の再キュー状況を記録。
- 2026/11/30/(utc+9)/08/13/34: [amane](agents/list/amane.md)(v1) crash31-06 の combined verification commit c0040288 を記録。cargo slot 取得待ち。
- 2026/11/30/(utc+9)/08/14/14: [amane](agents/list/amane.md)(v1) crash31-09 の gcc build slot 内実行を記録。完了後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/08/16/14: [amane](agents/list/amane.md)(v1) crash31-11 の code changes 完了と cargo slot 待ちを記録。wrapper は bypass しない。
- 2026/11/30/(utc+9)/08/17/13: [amane](agents/list/amane.md)(v1) crash31-08 の slot 待ちと crash31-13 の isolated-cache full suite を記録。
- 2026/11/30/(utc+9)/08/19/43: [amane](agents/list/amane.md)(v1) crash31-05 の verification/Test262 delta run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-18/14 の writable Zig cache retry を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-02 の checkpoint 55833433 を記録。verification は cargo slot 待ち。
- 2026/11/30/(utc+9)/08/24/22: [amane](agents/list/amane.md)(v1) crash31-12 の toPrecision/MIN_VALUE bug 修正を記録。regression suite は slot で再実行中。
- 2026/11/30/(utc+9)/08/26/42: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 +175 pass/-175 fail を記録。borrow 修正済み、Rust suites は slot 待ち。
- 2026/11/30/(utc+9)/08/27/16: [amane](agents/list/amane.md)(v1) crash31-07 の verification 再キューを記録。worktree-local log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/29/17: [amane](agents/list/amane.md)(v1) crash31-09 の build green と targeted/Test262 module 実行を記録。
- 2026/11/30/(utc+9)/08/30/17: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正が完了 (044d44ee)。Date 10/10、full 921 passed / 4 failed、canonical Date 8件を解消。
- 2026/11/30/(utc+9)/08/31/55: [amane](agents/list/amane.md)(v1) crash31-04 の最終 targeted test 待機を記録。logs/summary は準備済み。
- 2026/11/30/(utc+9)/08/34/16: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect 修正が完了 (f1654de3)。新規5/5・既存Proxy14/14、Test262 旧FAIL Proxy22件/Reflect17件解消。
- 2026/11/30/(utc+9)/08/35/32: [amane](agents/list/amane.md)(v1) crash31-11 の diff review と build/test slot 待ちを記録。通過後に full regression/final Test262 を実行。
- 2026/11/30/(utc+9)/08/37/00: [amane](agents/list/amane.md)(v1) crash31-12 の regression 21/21 green を記録。Test262 post-fix run は slot 待ち。
- 2026/11/30/(utc+9)/08/38/13: [amane](agents/list/amane.md)(v1) crash31-20 の verification 16/16 green と両 example build 成功を記録。manifest generation は継続中。
- 2026/11/30/(utc+9)/08/38/58: [amane](agents/list/amane.md)(v1) crash31-17 の full 911 passed / 13 failed と exhaustive 1/1 を記録。pristine baseline と失敗集合を照合中。
- 2026/11/30/(utc+9)/08/40/33: [amane](agents/list/amane.md)(v1) crash31-02 の test helper compile error 修正を記録。verification は cargo slot で再キュー済み。
- 2026/11/30/(utc+9)/08/43/48: [amane](agents/list/amane.md)(v1) crash31-18 の debug run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/46/46: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 pass 50->484 と namespace descriptor/[[Delete]] 修正を記録。targeted test 後に最終 rebuild。
- 2026/11/30/(utc+9)/08/50/10: [amane](agents/list/amane.md)(v1) crash31-05 の verification 待機を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/08/53/26: [amane](agents/list/amane.md)(v1) crash31-06 の最終 verification commit c399969f を記録。build/tests/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/08/56/06: [amane](agents/list/amane.md)(v1) crash31-20 の JSON defect 修正を記録。final verification/manifest regeneration は slot 待ち。
- 2026/11/30/(utc+9)/08/58/39: [amane](agents/list/amane.md)(v1) crash31-09 の最終 verification キューを記録。tests/rebuild/Test262 は1 slot で実行予定。
- 2026/11/30/(utc+9)/08/59/11: [amane](agents/list/amane.md)(v1) crash31-11 の shadowing 修正を記録。final build/tests/regression は slot 待ち。
- 2026/11/30/(utc+9)/09/04/06: [amane](agents/list/amane.md)(v1) crash31-04 の strict-language 修正が完了 (57e5b836)。Rust 14/14、Test262 +9 pass/-9 fail、full suite は Zig 環境 blocker で未完。
- 2026/11/30/(utc+9)/09/06/20: [amane](agents/list/amane.md)(v1) crash31-12 の builtin descriptor/fallback/format 修正を記録。verification は slot 待ち。
- 2026/11/30/(utc+9)/09/08/41: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split が完了 (3dce8109)。split 911/13 vs pristine 910/13、失敗名完全一致、回帰なし。
- 2026/11/30/(utc+9)/09/13/07: [amane](agents/list/amane.md)(v1) crash31-07 の builtin own-property fallback が完了 (a0fa2388)。focused 14/14、full は baseline 13失敗のみ、Test262 実質 delta 0。
- 2026/11/30/(utc+9)/09/15/16: [amane](agents/list/amane.md)(v1) crash31-18 の dispatch 修正を記録。debug rerun は cargo slot で待機中。
- 2026/11/30/(utc+9)/09/16/53: [amane](agents/list/amane.md)(v1) crash31-03 の2回目修正と crash31-08 の最終 build/test 待機を記録。両方とも cargo slot で検証待ち。
- 2026/11/30/(utc+9)/09/18/39: [amane](agents/list/amane.md)(v1) crash31-02 の Test262/Rust verification 並列実行を記録。完了後に delta を報告。
- 2026/11/30/(utc+9)/09/19/29: [amane](agents/list/amane.md)(v1) crash31-14 の targeted suites green を記録。full-suite regression は slot 待ち。
- 2026/11/30/(utc+9)/09/21/07: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 +30 net を記録。最終 Rust confirmation は slot 待ち。
- 2026/11/30/(utc+9)/09/25/18: [amane](agents/list/amane.md)(v1) crash31-11 の最終 verification キューを記録。rebuild 後に Test262 を再実行。
- 2026/11/30/(utc+9)/09/33/51: [amane](agents/list/amane.md)(v1) crash31-06 の at/concat dispatch 修正を記録 (dee310ac)。再検証は slot 待ち。
- 2026/11/30/(utc+9)/09/37/25: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch が完了 (17a82a87)。gc_stress 17/17、date 8/8、full suite は既存 Proxy 1件のみ。
- 2026/11/30/(utc+9)/09/42/35: [amane](agents/list/amane.md)(v1) crash31-02 の full suite コンパイル中を記録。logs は draft 済み、完了後に最終化。
- 2026/11/30/(utc+9)/09/43/10: [amane](agents/list/amane.md)(v1) crash31-12 の builtin hasOwnProperty 修正と crash31-18 の focused suite 待機を記録。両方とも cargo slot で検証中。
- 2026/11/30/(utc+9)/09/47/09: [amane](agents/list/amane.md)(v1) crash31-09 の最終 Rust/Test262 rerun を記録。両方 green 後に commit/report。
- 2026/11/30/(utc+9)/09/51/43: [amane](agents/list/amane.md)(v1) crash31-11 の最終 spec fixes を記録。現行 best 43/11/23、Symbol/@@toPrimitive 6件解消を狙う。
- 2026/11/30/(utc+9)/09/54/53: [amane](agents/list/amane.md)(v1) crash31-20 の resolution 修正と crash31-06 の String +185/-185 delta を記録。focused/最終 verification は slot 待ち。
- 2026/11/30/(utc+9)/09/55/53: [amane](agents/list/amane.md)(v1) crash31-02 の outdated legacy expectation 修正を記録。full suite 再実行は slot 待ち。
- 2026/11/30/(utc+9)/09/56/38: [amane](agents/list/amane.md)(v1) crash31-12 の最終 Test262 と crash31-18 の full suite を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/10/03/41: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 485/218 (engine 182 / runner 35 / negative 1) を記録。targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/10/04/17: [amane](agents/list/amane.md)(v1) crash31-08 の build/test/full suite を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/10/07/57: [amane](agents/list/amane.md)(v1) crash31-03 の3回目修正 61267564 を記録。最終 build/suites/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/10/08/44: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt conformance が完了 (81abfa7a)。Test262 +23 pass、Rust 41件 green、full suite は既知5 target のみ。
- 2026/11/30/(utc+9)/10/10/03: [amane](agents/list/amane.md)(v1) crash31-02 の Array conformance が完了 (9076b7fb)。Test262 +30 net、Rust 22/22、full suite は baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/22/07: [amane](agents/list/amane.md)(v1) crash31-09 の targeted assertion 修正を記録。最終 rerun は slot 待ち、通過後に full suite/commit。
- 2026/11/30/(utc+9)/10/24/35: [amane](agents/list/amane.md)(v1) crash31 統合候補の branch tip/runtime commit/overlap を audit。Date/GC、Iterator、Atomics から serial integration を開始する方針を記録。
- 2026/11/30/(utc+9)/10/25/19: [amane](agents/list/amane.md)(v1) merge guard が untracked temp を dirty と誤判定したため merge を拒否。source 変更なし。tracked diff のみを見る判定へ修正。
- 2026/11/30/(utc+9)/10/25/42: [amane](agents/list/amane.md)(v1) merge guard の自己 cmdlog 追記を dirty 判定から除外。source 変更なし。
- 2026/11/30/(utc+9)/10/26/08: [amane](agents/list/amane.md)(v1) merge helper のログを試行後書きへ変更。crash31-05 Promise 完了を記録 (Test262 +21 pass、新規11件 green)。
- 2026/11/30/(utc+9)/06/51/22: [crash31-14](agents/list/crash31-14.md)(v1) セッション開始の identity 登録・専用 memory 準備・WSL slot 確認を記録。baseline cargo test は Cargo.toml パス誤りで失敗、再実行は slot 待ち。
- 2026/11/30/(utc+9)/07/05/00: [crash31-14](agents/list/crash31-14.md)(v1) DateMethod を is_proto_method() に追加し、Date.prototype.* の receiver 経路を復旧。gc_stress に決定論的回帰 2件、vm.rs に date_values stale idx 直接検証 1件を追加。slot 待ちで検証は継続。
- 2026/11/30/(utc+9)/07/10/00: [crash31-14](agents/list/crash31-14.md)(v1) 回帰 test を強化 (GC 跨ぎの Date 値、live/dead side table エントリ)。cargo slot は他 agent で渋滞中、検証待ち。
- 2026/11/30/(utc+9)/07/20/00: [crash31-14](agents/list/crash31-14.md)(v1) cargo test --test gc_stress が 17 passed / 0 failed。`regression_date_value_does_not_leak_across_reused_idx` を含む全 Date 回帰が green。unit test + date suite の追加検証は slot 待ち。
- 2026/11/30/(utc+9)/07/50/00: [crash31-14](agents/list/crash31-14.md)(v1) unit `gc_prunes_stale_date_value_idxs` 1/1、canonical `date` suite 8/8 pass (旧 8 failed を解消)。全 suite 回帰確認は slot 待ち。zig キャッシュは ReadOnlyFileSystem 回避のため ZIG_GLOBAL_CACHE_DIR=/tmp を使用。
- 2026/11/30/(utc+9)/08/05/00: [crash31-14](agents/list/crash31-14.md)(v1) 全 suite 完了: 425 unit + 全 integration green。唯一の失敗 `proxy_own_keys_trap_drives_keys_values_entries_and_forin` は他 worktree の baseline と同一の既存失敗で、Date 変更とは無関係。push せず完了。
- 2026/11/30/(utc+9)/10/27/07: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch/GC Date regression を serial merge。追記ログ conflict は両側保持で解決、統合ツリー検証は後続。
- 2026/11/30/(utc+9)/10/28/48: [amane](agents/list/amane.md)(v1) merge14 統合ツリーの GC/Date targeted verification を共有 cargo slot へキュー。2aa5f20 の検証結果は後続。
- 2026/11/30/(utc+9)/10/30/12: [amane](agents/list/amane.md)(v1) merge14 の runtime 一致を確認。crash31-13/15/19 の diff を review し、Date receiver binding -> Iterator -> Atomics の順で統合予定。
- 2026/11/30/(utc+9)/10/31/17: [amane](agents/list/amane.md)(v1) merge14 verification 初回ジョブが120秒 tool timeout で SIGTERM。source 変更なし、3600秒 timeout で再キュー。
- 2026/11/30/(utc+9)/10/31/25: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation が完了 (1e34c31e)。17/17、examples build OK、artifact hash/JSON を確認。engine semantics 変更なし。
- 2026/11/30/(utc+9)/10/31/40: [amane](agents/list/amane.md)(v1) crash31-06 の String ES2022 conformance が完了 (e1e0a705)。Test262 +185 pass/-185 fail、新規7/7・既存8/8、full は branch baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/32/04: [amane](agents/list/amane.md)(v1) crash31-20 manifest と crash31-06 String の最終検証/artifact 確認を記録するための commit。
- 2026/11/30/(utc+9)/10/32/41: [amane](agents/list/amane.md)(v1) crash31-20 の run_file negative observation と opt-in strict validation を review。既定 Test262 policy は不変、manifest hash/JSON 確認済み。
- 2026/11/30/(utc+9)/10/34/23: [amane](agents/list/amane.md)(v1) crash31-01 の Object/Reflect conformance が完了 (61334738)。focused 99/99、Test262 Object +422 pass、Reflect +27 pass、new fail 0。
- 2026/11/30/(utc+9)/10/34/47: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect 完了を記録。crash31-10 の Reflect.set は別実装で overlap するため、01 先行・10 は semantic conflict resolution 方針を確定。
- 2026/11/30/(utc+9)/10/35/44: [amane](agents/list/amane.md)(v1) crash31-13/15/19/01 の merge-tree conflict を予測。append log 4 file は両側保持 resolver、runtime conflict は停止方針を記録。
- 2026/11/30/(utc+9)/10/37/46: [amane](agents/list/amane.md)(v1) merge14 の統合検証が完了 (date 8/8、gc_stress 17/17、GC unit 1/1)。runtime 一致と初回 timeout 再実行解消を記録。
- 2026/11/30/(utc+9)/07/49/03: [crash31-13](agents/list/crash31-13.md) fixed canonical Date 8 failures: bind Builtin::DateMethod to receiver in Vm::get_member_recv (own fields + prototype chain); added date_methods_keep_their_receiver and es2022_deterministic_edges tests; updated date-time-conformance doc. Focused date suite 10/10 pass via crash30_cargo_slot.sh; full crate regression retry queued (first attempt hit transient zig cache link error).
- 2026/11/30/(utc+9)/07/49/21: [crash31-13](agents/list/crash31-13.md) commit 044d44ee on crash31/13-date-canonical (9 files, +154): receiver binding fix + 2 tests + doc + identity/log registration; no push.
- 2026/11/30/(utc+9)/08/29/22: [crash31-13](agents/list/crash31-13.md) verification (crash31-13): full crate suite 921 passed / 4 failed (43 targets) via crash30_cargo_slot.sh with isolated Zig cache; date 10/10 pass, canonical 8 fixed, no new regressions; remaining 4 failures are pre-existing canonical baseline targets.
- 2026/11/30/(utc+9)/10/38/29: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver binding を serial merge。追記4 file conflict は両側保持、merge14 dispatch との併存を確認。統合 Date suite は後続。
- 2026/11/30/(utc+9)/10/39/38: [amane](agents/list/amane.md)(v1) crash31-13 Date receiver binding を統合 (4d28d232)。date suite を共有 cargo slot で検証予定。
- 2026/11/30/(utc+9)/10/40/40: [amane](agents/list/amane.md)(v1) merge13 後の crash31-01/15/19/10 を merge-tree 予測。runtime auto-merge、Reflect.set は01/10の実装併存を統合後に確認する方針を記録。
- 2026/11/30/(utc+9)/10/44/46: [amane](agents/list/amane.md)(v1) crash31-01 runtime diff を事前 review。prototype/wrapper GC/descriptor を確認し、Reflect.set は crash31-10 実装を優先する統合方針、primitive coercion 2点を残存監査項目として記録。
- 2026/11/30/(utc+9)/11/14/32: [amane](agents/list/amane.md)(v1) crash31-02 Array runtime diff を review。species/hole/length を確認し、Array.of の this-constructor 未対応と length 安全弁を残存項目として記録。
- 2026/11/30/(utc+9)/11/16/41: [amane](agents/list/amane.md)(v1) merge13 の統合 date suite が10/10で完了。Date dispatch/receiver binding の併存を確認し、crash31-01 Object/Reflect 統合へ進む。
- 2026/11/30/(utc+9)/03/50/37: [shinonome](agents/list/shinonome.md)(v1) Starail runtime Object ES2022 残セマンティクス (branch object-remaining-conformance from a3720572): `Object.getOwnPropertyDescriptors` / `Object.fromEntries` を追加、ObjectCtor の ToObject ラッパ (side table + 各組み込み prototype)、ToPropertyDescriptor 検証、defineProperties の Symbol/非列挙対応、Object/Reflect の境界差、Proxy descriptor 完全化と不変条件を実装。`tests/object_es2022_conformance.rs` (19 tests, all green) 追加。ES2022 外の Object.groupBy (ES2024) / toSorted (ES2023) はスキップ。全テストで新規回帰なし (既存失敗のみ)。詳細: dev/bang-runtime/docs/object-es2022-conformance.md。
- 2026/11/30/(utc+9)/03/51/31: 訂正: Object ES2022 担当セッション名を [shinonome](agents/list/shinonome.md)(v1) から [tsukihana](agents/list/tsukihana.md)(v1) に改名 (既存 Supervisor と重複)。上書きした既存ファイルは HEAD から復旧。コード変更はなし。
- 2026/11/30/(utc+9)/06/00/49: [crash30-02](agents/list/crash30-02.md) object-remaining-conformance の merge-preview (7984edba) と両側保持の競合解消。object/descriptor 系 97 tests green、全 cargo は既存 date 8 失敗のみ。
- 2026/11/30/(utc+9)/07/25/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect ES2022 適合。ベースライン Object 1567 pass / 1760 fail / 84 skip、Reflect 41 pass / 49 fail / 63 skip。暗黙の Object.prototype 継承 (`lookup_proto`) / Reflect.set receiver / OrdinarySetPrototypeOf SameValue / Reflect 引数 TypeError / ToPropertyKey / Object.assign ToObject を修正。`tests/object_t262_semantics.rs` (9 tests) と分類レポートを追加。
- 2026/11/30/(utc+9)/10/22/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect 最終検証完了。低メモリランナー同条件で Object 1567→1989 pass (1760→1338 fail、+422)、Reflect 41→68 pass (49→22 fail、+27)、skip 不変。暗黙の Object.prototype 継承 (`lookup_proto`) が最大レバレッジ (旧 Object 失敗の 684 件が `undefined is not a function`)。Reflect.set receiver / setPrototypeOf SameValue / 引数 TypeError / ToPropertyKey / Object.assign ToObject / Object.prototype の [[Prototype]]=null を修正。`tests/object_t262_semantics.rs` 9 件追加、focused Rust 99 passed / 0 failed。未修正ブロッカー: Proxy trap 例外の `false` 化とハーネス assert.throws の Test262Error 判定。詳細: dev/bang-runtime/docs/object-reflect-t262-crash31-01.md。push せず。
- 2026/11/30/(utc+9)/11/17/19: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect conformance を serial merge。crash30-02 base/identity を含み、追記4 file conflict は両側保持。Date 修正との併存を確認、統合 Object/Reflect 検証は後続。
- 2026/11/30/(utc+9)/11/18/15: [amane](agents/list/amane.md)(v1) crash31-08 Collection (+273 pass) と crash31-12 Number/Math (+87 pass) の最終検証を記録。focused 9/9・23/23、full は各 branch baseline 失敗のみ。
- 2026/11/30/(utc+9)/11/18/41: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass/SAB view tracking が完了 (933e5161)。focused 8/8、lib 424/424、full は branch baseline Date 8失敗のみ。
- 2026/11/30/(utc+9)/11/18/54: [amane](agents/list/amane.md)(v1) crash31-01 を統合 (069aeec0)。Object/Reflect/descriptor focused suites を検証予定。crash31-08/12/18 の最終結果も記録。
- 2026/11/30/(utc+9)/11/19/59: [amane](agents/list/amane.md)(v1) merge01 の統合 Object/Reflect/descriptor suites が78/78で完了。crash31-10 Proxy/Reflect diff を reviewし、reflect_set/trap callability は採用、Reflect target 検査は01の Object 要求を保持する統合手順を記録。
- 2026/11/30/(utc+9)/07/26/01: [crash31-15](agents/list/crash31-15.md)(v1) Starail runtime ES2022 iterator protocol 残課題修正 (branch crash31/15-iterator-protocol、起点 fa1d97c3)。vm.rs に GetMethod / GetIterator / IteratorStep / IteratorClose の共通 helper を追加し、for-of・分割代入・yield*・async next を接続。next()/return() 結果の Object 検証、done の ToBoolean 解釈、呼出不可メソッドの catchable TypeError、空配列パターンの IteratorClose を実装。tests/iterator_conformance.rs に6件回帰追加 (17/17 green)。ES2025 Iterator helpers は未変更。詳細は dev/bang-runtime/docs/iterator-protocol-residual.md。
- 2026/11/30/(utc+9)/07/26/31: [crash31-15](agents/list/crash31-15.md)(v1) commit fb55074f (crash31/15-iterator-protocol): ES2022 iterator protocol residual fix recorded.
- 2026/11/30/(utc+9)/11/20/30: [amane](agents/list/amane.md)(v1) crash31-15 iterator protocol を serial merge。追記4 file conflict は両側保持、GetIterator/IteratorClose と Date/Object 変更の併存を確認。統合 iterator suite は後続。
- 2026/11/30/(utc+9)/11/20/59: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance が完了 (91750552)。targeted 43/43、Test262 +42 pass/-42 fail、残存は主に ES2022 対象外。
- 2026/11/30/(utc+9)/11/21/10: [amane](agents/list/amane.md)(v1) crash31-15 を統合 (9d30c4b7)。iterator/related 7 suites を検証予定。crash31-03 TypedArray/DataView 最終結果も記録。
- 2026/11/30/(utc+9)/11/21/39: [amane](agents/list/amane.md)(v1) crash31-03/18 の TypedArrayFrom/Of overlap を review。03->18の順で統合し、subclass construction と03の coercion/species 修正を併合する方針を記録。
- 2026/11/30/(utc+9)/11/22/17: [amane](agents/list/amane.md)(v1) merge15 の iterator/related 7 suites が86/86で完了。Date/Object/Reflect との回帰なし、crash31-19 Atomics 統合へ進む。
- 2026/11/30/(utc+9)/06/56/57: [crash31-19](agents/list/crash31-19.md)(v1) Atomics 系ドキュメントを `atomics-deviations.md` に統合 (正本)。`atomics-wait-semantics.md` を superseded とし `atomics-full.md` に正本参照を追記。許容逸脱 A/B/C/D/E/F/I の回帰テスト7件を追加 (ランタイム意味論変更なし)。検証は cargo slot 混雑のため再キュー中。
- 2026/11/30/(utc+9)/07/24/55: [crash31-19](agents/list/crash31-19.md)(v1) commit `87481025` の検証結果: focused `deviation_*` 7/7 pass、full lib 431 passed / 0 failed (cargo slot 経由、専用 target `/mnt/e/starail-target-crash31-19-atomics-deviation`)。新規 warning なし。
- 2026/11/30/(utc+9)/11/22/46: [amane](agents/list/amane.md)(v1) crash31-19 Atomics deviation manifest/tests を serial merge。runtime behavior 変更なし、追記4 file conflict は両側保持。統合 lib/focused 検証は後続。
- 2026/11/30/(utc+9)/11/23/15: [amane](agents/list/amane.md)(v1) crash31-19 を統合 (bca1e601)。full lib test をキューし、Atomics deviation と既存 merge の unit 回帰を確認予定。
- 2026/11/30/(utc+9)/11/24/10: [amane](agents/list/amane.md)(v1) merge19 の full lib が432/432で完了。remaining merge-tree を予測し、Proxy10/BigInt11/fallback07/TypedArray03 の runtime conflict を記録。
- 2026/11/30/(utc+9)/04/55/33: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03 専用記憶を作成し、proxy-remaining-conformance マージ検証の初期ログを記録
﻿# CHANGELOG
## 2026/11/30/(utc+9)/03/40/00 [kagetsu](agents/list/kagetsu.md) - proxy-remaining-conformance
- `src/vm.rs`: Proxy の IsCallable を target に依存 (再帰)、`typeof` 判定を `type_name` に統一、call/construct で非 callable target を明示 TypeError 化。
- `src/vm.rs`: getOwnPropertyDescriptor trap で ToPropertyDescriptor の get/set callable 検証を追加。`instanceof` を Proxy の [[GetPrototypeOf]] / [[Get]] 経由にし revocation で catch 可能な TypeError。
- `tests/proxy_remaining_conformance.rs` 新規追加 (7 tests)。`proxy_conformance` と合わせ 14/14 pass。既存失敗 13 件は起点 a3720572 と同一 (新規回帰なし)。
- `dev/bang-runtime/docs/proxy-remaining-conformance.md` 引継ぎメモ追加。起点 integration-round2 @ a3720572、branch proxy-remaining-conformance。push なし。
- commit `041afd1f`: 9 files changed, 324 insertions(+), 40 deletions(-). branch proxy-remaining-conformance (no push).
- 2026/11/30/(utc+9)/06/13/11: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03: proxy-remaining-conformance を merge-preview 統合。4件のログ conflict を追記型で解消し、両 descriptor check (既存 invalid descriptor + source accessor callable) を保持。対象テストは proxy 14/14・descriptor 24/24・object 36/37 (1件は起点既知失敗)、full cargo も slot で検証
- 2026/11/30/(utc+9)/06/46/01: [crash31-10](agents/list/crash31-10.md)(v1) crash31-10: Test262 Proxy/Reflect ES2022 fixes. vm.rs: Reflect.set receiver (ES2022 9.1.9) via new Vm::reflect_set, set_prototype_of SameValue(V,current)->true, Proxy non-callable trap -> TypeError, Reflect.get/has/deleteProperty RequireObjectCoercible. New tests/proxy_reflect_es2022.rs (5 tests) + handoff doc. Build/test queued on shared cargo slot (not yet verified). base eb11825f, branch crash31/10-proxy-reflect-t262, no push.- 2026/11/30/(utc+9)/06/49/10: [crash31-10](agents/list/crash31-10.md)(v1) follow-up: Reflect.set step 4.d falls through to 9.1.9 step 5 receiver descriptor checks (accessor / non-writable receiver returns false). commit 6899d8fc; build/test still queued on shared slot.
- 2026/11/30/(utc+9)/07/55/00: [crash31-10](agents/list/crash31-10.md)(v1) Test262 Proxy/Reflect run recorded (reports/crash31-10): Proxy 213 pass / 74 fail / 24 skip, Reflect 36 pass / 54 fail / 63 skip. 22 Proxy + 17 Reflect prior FAIL cases resolved; fix test helper Rc borrow; retry verification via slot.
- 2026/11/30/(utc+9)/08/10/00: [crash31-10](agents/list/crash31-10.md)(v1) verification complete via shared slot: run_file build OK; proxy_reflect_es2022 5/5, proxy_conformance 7/7, proxy_remaining_conformance 7/7, object_reflect_conformance 19/20 (one pre-existing entries failure). Final handoff doc updated. no push.
- 2026/11/30/(utc+9)/11/27/12: [amane](agents/list/amane.md)(v1) crash31-10 Proxy/Reflect follow-up を serial merge。Object01 target 検査と Proxy10 reflect_set/trap callability を併合、未参照 reflect_set_value を削除。統合 suites は後続。
- 2026/11/30/(utc+9)/11/27/50: [amane](agents/list/amane.md)(v1) crash31-10 を統合 (310cb1b0)。Proxy/Reflect/Object 7 suites を検証予定。reflect_set と Object01 target 検査を併合。
- 2026/11/30/(utc+9)/11/29/19: [amane](agents/list/amane.md)(v1) merge10 の Proxy/Reflect/Object suites が80/80で完了。crash31-11 BigInt diff を reviewし、Object01 wrapper side table を優先、Function global 重複回避のため crash30/11 を先行統合する方針。
- 2026/11/30/(utc+9)/06/35/41: [crash30-11](agents/list/crash30-11.md)(v1) crash30 task 11: global Function / Function.prototype / 組込み関数の own name-length ディスクリプタ / builtin prototype 公開の基盤を実装。新規テスト7件 (7/7 green)。`cargo test -j 1 --no-fail-fast` は 917 passed / 13 failed (既存 baseline と一致、回帰なし)。
- 2026/11/30/(utc+9)/11/30/46: [amane](agents/list/amane.md)(v1) crash30-11 Function global/prototype を serial merge。Proxy/Function prototype-chain arm を併合、BigInt11 の minimal Function 重複を回避。統合 function suite は後続。
- 2026/11/30/(utc+9)/11/31/24: [amane](agents/list/amane.md)(v1) crash30-11 を統合 (724a9b87)。Function/builtin/Object/Proxy 5 suites を検証予定。BigInt11 の Function 重複を回避。
- 2026/11/30/(utc+9)/11/35/55: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance が完了 (f93f6ff8)。targeted 97/97、Test262 module pass 50->485、残存218件を分類。
- 2026/11/30/(utc+9)/11/38/28: [amane](agents/list/amane.md)(v1) Function11 統合失敗2件を修正し57/57で確認。Object.prototype tag を維持し Function.prototype builtin tag を先行返却、Builtin/Method own descriptor/ownKeys 経路を復旧。
- 2026/11/30/(utc+9)/03/28/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性作業開始 (branch bigint-conformance、起点 integration-round2 @ a3720572)。以降この名で記録する。
- 2026/11/30/(utc+9)/03/45/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性完成 (branch bigint-conformance、起点 integration-round2 @ a3720572)。厳格 StringToBigInt / ToBigInt(ToPrimitive) / BigInt の符号・ゼロ規則 / `**` べき乗と負指数 RangeError / BigInt↔Number 正確比較 / asIntN/asUintN ToIndex と巨大 bits 対応 / BigInt.prototype.toString・valueOf・toLocaleString と descriptor 公開 / TypedArray・DataView 連携。tests/bigint_conformance.rs 19 件追加、cargo test lib 424 + integration 全件 green (5 ターゲットは起点と同一失敗で回帰なし)。低メモリ (CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 / -j 1)。詳細は dev/bang-runtime/docs/bigint-conformance.md。
- 2026/11/30/(utc+9)/03/46/00: [kuzunoha](agents/list/kuzunoha.md)(v1) commit f3e09ca9 (BigInt conformance 実装 + 19 tests + docs + identity/logs)。push なし。
- 2026/11/30/(utc+9)/11/41/07: [amane](agents/list/amane.md)(v1) crash31-11 BigInt conformance を serial merge。Object01 wrapper side table を主にし、BigInt coercion/@@toPrimitive を併合。minimal Function を削除し BigInt prototype を full Function へ接続。
- 2026/11/30/(utc+9)/11/42/07: [amane](agents/list/amane.md)(v1) crash31-11 を統合 (6fcb770a)。BigInt/Function/Object/TypedArray 8 suites を検証予定。wrapper side table と full Function を併合。
- 2026/11/30/(utc+9)/11/46/18: [amane](agents/list/amane.md)(v1) BigInt11 ObjectCtor の余分な brace を削除。再検証は109 pass / 1 known baseline fail、新規回帰なし。typed_array_static_from_and_of は crash31-03 で解消予定。
- 2026/11/30/(utc+9)/04/59/10: [crash30-06(v1)] identity registered and dedicated memory prepared (commit d13e934c)
## 2026/11/30/(utc+9)/03/52/33 [kozue](agents/list/kozue.md) - array-conformance-remaining
- Starail runtime: `Array.from` / `Array.fromAsync` (async iterator + async mapfn + Promise reaction ステートマシン) を追加。
- Starail runtime: species を真の `Symbol.species` 優先へ改善、array-like 汎用 length 強制、live hole/iteration セマンティクス、sort/copyWithin/fill/reverse の端数処理を改善。
- `tests/array_conformance_remaining.rs` (8 tests) と `agents/docs/array-conformance-remaining.md` を追加。
- 検証: array_conformance 9/9 + array_conformance_remaining 8/8。全 suite の既存 5 目標失敗は起点と同一。
- commit hash は `git log` の最新エントリを参照 (通常どおり追記専用)。
- 2026/11/30/(utc+9)/05/13/16: [crash30-06(v1)] merge-preview array-conformance-remaining: resolved vm.rs species conflict (genuine Symbol.species + string-key fallback + constructor guard preserved) and append-only log conflicts (full HEAD history + kozue unique sections, LF restored)
- 2026/11/30/(utc+9)/05/26/52: [crash30-06(v1)] array_conformance_remaining targeted test 8/8 pass via crash30 build slot; species + constructor guard resolution verified (commit af25b5fe)
- 2026/11/30/(utc+9)/05/46/32: [crash30-06(v1)] verification via crash30 build slot: array_conformance 9/9 + array_conformance_remaining 8/8 pass; full cargo --no-fail-fast 13 failures exactly matching canonical baseline (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1), no new regressions
- 2026/11/30/(utc+9)/08/10/00: [crash31-02(v1)] setup + Test262 Array runner: crash31-02 identity/memory, test262-array.sh (Array + ArrayIteratorPrototype, ES2023+ toSorted/toReversed/toSpliced/with excluded via T262_EXCLUDE), common runner opt-in exclude support, baseline report 1396 pass / 1336 fail / 378 skip, failure classification doc (150 areas / root-cause triage).
- 2026/11/30/(utc+9)/09/10/00: [crash31-02(v1)] ES2022 Array semantics: ArraySetLength via arr.length assignment (ToUint32/ToLength + RangeError; growth uses holes), Array.of builtin, includes/find/findLast/findLastIndex visit holes via Get, ArraySpeciesCreate propagates Get errors and falls back to intrinsic %Array% instead of a shadowable global. New tests/array_t262_regressions.rs (5 tests). Test262 Array 1396/1336/378 -> 1426/1306/378 (+30 net, 31 fixed / 1 exposed). Array suites 9/9 + 8/8 + 5/5 pass via crash30 cargo slot with unique target. Commits 55833433, de89a32a.
- 2026/11/30/(utc+9)/09/40/00: [crash31-02(v1)] full cargo test -j 1 --no-fail-fast via crash30 slot: lib 424/424 green; only the 5 canonical baseline targets still fail (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1 = 13), no new regressions. Corrected outdated lib expectation (findLastIndex on a hole now 1 per ES2022). Final commit (logs + expectation) recorded by git log.
- 2026/11/30/(utc+9)/11/47/10: [amane](agents/list/amane.md)(v1) crash31-02 Array conformance を serial merge。Array.of/length/species/hole を統合、追記4 file conflict は両側保持。統合 Array/Object suites は後続。
- 2026/11/30/(utc+9)/11/47/54: [amane](agents/list/amane.md)(v1) crash31-02 を統合 (5b18f142)。Array/Object/Iterator 6 suites を検証予定。
- 2026/11/30/(utc+9)/11/49/19: [amane](agents/list/amane.md)(v1) Array02 の統合6 suites が78/78で完了。BigInt/Function/Object/Iterator との回帰なし、strict04 統合へ進む。
- 2026/11/30/(utc+9)/04/58/50: [crash30-10](agents/list/crash30-10.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。
## 2026/11/30/(utc+9)/02/40/00 [mizuho](agents/list/mizuho.md) - strict/eval/with worktree init
- 新規 worktree \strict-eval-with\ (base 2cdf30ab)。strict/eval/with 信義完善への準備。
## 2026/11/30/(utc+9)/03/20/00 [mizuho](agents/list/mizuho.md) - strict/eval/with semantics
- src/ast.rs / src/parser.rs: Stmt::With 追加、oxc WithStatement 変換。
- src/compiler.rs: with の early error (strict) と WithEnter/WithLeave 生成、delete <識別子> の strict early error、strict 継承 (compile_with_strict / compile_function_body)。
- src/vm.rs: オブジェクト環境レコード (with_obj) による Load/Store/Delete 解決、strict rguments.callee poison-pill、直接/間接 eval の strict 継承・非文字列 Identity・捕捉可能 SyntaxError。
- 	ests/strict_eval_with.rs 追加 (23 tests, 23 green)。docs/strict-eval-with.md 追加。
- 2026/11/30/(utc+9)/04/21/44: [shizuru](agents/list/shizuru.md)(v1) identity 訂正 (mizuho -> shizuru)。strict/eval/with conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/05/00/53: [crash30-10](agents/list/crash30-10.md)(v1) merge-preview `strict-eval-with` (shizuru / 7c7c98f2) onto `f986fe23`: resolve append-only log conflicts by keeping current base and appending theirs-only sections (Symbol/Iterator/Object.create/Generator retained); add `tests/strict_eval_with.rs`.
- 2026/11/30/(utc+9)/05/41/01: [crash30-10](agents/list/crash30-10.md)(v1) full cargo (slot, unique target): 933 passed / 13 failed — 13 failures are the known canonical baseline (date x8, gc_stress x1, object_reflect_conformance x1, test262_harness x2, typedarray_conformance x1); strict_eval_with 23/23 green, no regressions from merge.
- 2026/11/30/(utc+9)/06/41/00: [crash31-04](agents/list/crash31-04.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。
- 2026/11/30/(utc+9)/08/35/00: [crash31-04](agents/list/crash31-04.md)(v1) strict-language lane 実装: compiler.rs に strict early error validator (予約名/eval・arguments 束縛・重複仮引数、strict 継承)、with/eval 完了値、for-in/of per-iteration env の後始末を追加。tests/strict_language.rs (14 tests) と Test262 language 6 subsets の baseline/after レポート・分類を追加。pass 1465→1474 (+9)、新規 regression なし。
- 2026/11/30/(utc+9)/11/51/41: [amane](agents/list/amane.md)(v1) crash31-04 strict-language conformance を serial merge。Function/eval conflict を両側保持で解決し、strict early-error/completion を統合。統合 strict suites は後続。
- 2026/11/30/(utc+9)/11/52/37: [amane](agents/list/amane.md)(v1) crash31-04 を統合 (703ce251)。strict/eval/Function/Iterator 5 suites を検証予定。
- 2026/11/30/(utc+9)/11/53/49: [amane](agents/list/amane.md)(v1) strict04 の統合5 suites が69/69で完了。Function/eval/Iterator との回帰なし、fallback07 統合へ進む。
- 2026/11/30/(utc+9)/05/02/00: [crash30-12](agents/list/crash30-12.md)(v1) crash30 task 12 (object-prototype-fallback) 着手。base f986fe23。
- 2026/11/30/(utc+9)/06/30/03: [crash30-12](agents/list/crash30-12.md)(v1) Object literal の既定 Object.prototype フォールバックと null-prototype 境界を修正。組み込み関数値 (Builtin/Method) が Function/Object prototype へ到達するよう補完。focused test 9件追加。cargo test --no-fail-fast = 919 passed / 13 failed (13件は既知 baseline、新規回帰なし)。
- commit 01b11b7d: crash30-12 object-prototype-fallback (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/06/40/00: [crash31-07](agents/list/crash31-07.md)(v1) crash31 task 07 (object-fallback-t262) 着手。base crash30/12 @ 01b11b7d。
- commit a0fa2388: crash31-07 builtin function own-property fallback + Test262 Object/Function subset (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/11/55/55: [amane](agents/list/amane.md)(v1) crash31-07 builtin own-property fallback を serial merge。wrapper/builtin own side table を併存、effective_proto/builtin_function_member を統合。統合 Object/Function suites は後続。
- 2026/11/30/(utc+9)/11/56/32: [amane](agents/list/amane.md)(v1) crash31-07 を統合 (573c2a22)。Object/Function/builtin 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/12/58: [amane](agents/list/amane.md)(v1) fallback07 の Builtin/Method Function surface を修正。user own property 限定早期 return、name/length/constructor、Object.prototype Method 束縛、既存 Method arm の fallback 委譲を復元し、Object.create.length 期待をES2022の2へ修正。6 suites 83/83で確認。
- 2026/11/30/(utc+9)/04/54/21: [crash30-05](agents/list/crash30-05.md)(v1) crash30 task 05 セッション初期セットアップ。identity/専用記憶/agentslist/cmdlog を追記 (既存の途中変更は保持)。
## 2026/11/30/(utc+9)/03/55/00 [yayoi](agents/list/yayoi.md)(v1) - number-math-conformance
- `gc.rs`: ES2022 の Math 全関数 / Number 静的・prototype メソッドの Builtin 追加、`name()` / `is_proto_method()` 更新。
- `vm.rs`: ToNumber 文字列解釈 (`Infinity` / `0x` 等) 改善と完全 ToNumber (`to_number_full`)、Math 全関数 (丸め / ±0 / NaN / Infinity / pow / hypot / imul / clz32 / fround / random 等)、Number 定数・静的メソッド・prototype メソッド (toString(radix)/toFixed/toExponential/toPrecision/valueOf)、ディスクリプタ公開、`new Number()` ラッパー、`Math[Symbol.toStringTag]`。
- `tests/number_math_conformance.rs` 新規追加 (13 tests、全 green)。全体回帰はベース既存の失敗のみ (date / gc_stress / object_reflect / test262_harness / typedarray)。
- 2026/11/30/(utc+9)/05/20/36: [crash30-05](agents/list/crash30-05.md)(v1) number-math merge の対象テスト 13/13 green を記録。全体 cargo (--no-fail-fast) を slot 経由で実行中。
- 2026/11/30/(utc+9)/05/25/17: [crash30-05](agents/list/crash30-05.md)(v1) number-math-conformance merge preview 完了。BigInt/Number ヘルパー併存を確認、4つの append-only ログ競合を両側保持で解消。対象 13/13 green、全体 923 passed / 13 failed (既存ベースラインと同一、新規失敗なし)。commit bea04c4f / 2a9ac5b6。
## 2026/11/30/(utc+9)/07/22/00 [crash31-12](agents/list/crash31-12.md)(v1) - Number/Math Test262
- Add `dev/bang-runtime/scripts/test262-number-math.sh` and
  `reports/test262-number-math.md` baseline: 398 pass / 214 fail / 55 skip on
  `built-ins/Number` + `built-ins/Math` (corpus 4e4505c3).
- `gc.rs`: add `GlobalIsFinite` / `GlobalIsNaN` builtins for the ES2022 global
  numeric helpers; `name` / `operation` mappings updated.
- `vm.rs`: synthesise own `name` / `length` descriptors for builtin functions
  (`builtin_length` table), fix non-configurable `delete`, initialise
  `Number.prototype.[[NumberData]]` to +0, bind global `parseInt` / `parseFloat`
  / `isFinite` / `isNaN`, fix `Number.MIN_VALUE` (2^-1074), `Number("+0x..")`,
  `Math.pow(±1, ±∞)`, `Math.round` edge cases, all-argument coercion in
  `Math.min` / `Math.max`, and exact significant-digit rounding plus argument
  validation in `toExponential` / `toPrecision`.
- `tests/number_math_conformance.rs`: add 8 Test262-derived regression tests.
- `reports/test262-number-math-classification.md`: baseline failure classes and
  out-of-scope ES2023+/runner-gap classification.
## 2026/11/30/(utc+9)/10/50/00 [crash31-12](agents/list/crash31-12.md)(v1) - verification
- Focused `number_math_conformance` 23/23 green (10 new tests).
- Test262 Number/Math final: 485 pass / 127 fail / 55 skip (baseline 398/214/55;
  +87 pass, -87 fail).
- Full cargo suite: 933 pass / 13 fail / 44 targets; 13 failures match base
  canonical set; no regressions.
- 2026/11/30/(utc+9)/12/16/00: [amane](agents/list/amane.md)(v1) crash31-12 Number/Math conformance を serial merge。BigInt/Number prototype/primitive を併合し、Builtin arity を Number/Math 補正+既存 fallback で統一。統合 suites は後続。
- 2026/11/30/(utc+9)/12/16/37: [amane](agents/list/amane.md)(v1) crash31-12 を統合 (1decc2d5)。Number/Math/Function/BigInt/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/24/44: [amane](agents/list/amane.md)(v1) Number12 の Builtin/Method descriptor name を function_name() へ統一し、null-prototype hasOwnProperty fallback と Builtin user property delete を修正。Function Promise 誤表示と fallback 3件を解消、5 suites 74/74で確認。
## 2026/11/30/(utc+9)/06/17/36 [crash30-16](agents/list/crash30-16.md) - crash30/16-string-utf16 (base f986fe23)
- String UTF-16 residual: String.prototype charAt/charCodeAt/codePointAt now coerce receiver via RequireObjectCoercible+ToString (custom toString respected) and position via ToNumber/ToIntegerOrInfinity (Symbol/BigInt TypeError, arrays/objects ToPrimitive); lone-surrogate code-unit paths preserved; fromCharCode/fromCodePoint argument coercion aligned. No ES2024 isWellFormed/toWellFormed.
- Builtin name/length: added Builtin::arity(); Value::Builtin/Value::Method expose name/length as non-writable, non-enumerable, configurable own data properties (incl. bound methods and Object.getOwnPropertyNames); Object.getOwnPropertyDescriptor routes these values through builtin_own_data.
- Tests: dev/bang-runtime/crates/starail-engine/tests/string_utf16_residual.rs (8 tests) all green. Full cargo test -j 1 --no-fail-fast: 13 failures in the same 5 baseline targets (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1) - no new regressions.
- Docs: dev/bang-runtime/docs/string-utf16-residual.md. All cargo via crash30 slot script with unique target /mnt/e/starail-target-crash30-16-string-utf16. No push.
- [2026/11/30/(utc+9)/06/18/04] commit 9a3f97f6 (crash30/16-string-utf16): crash30-16 String UTF-16 coercion / builtin name-length descriptors + 8 focused tests + identity/logs.
## 2026/11/30/(utc+9)/06/56/50 [crash31-06](agents/list/crash31-06.md) - session setup
- Registered identity crash31-06 (v1), self-intro `agents/list/crash31-06.md`, dedicated memory `.agents/memory/crash31-06.md`, append-only logs. Branch `crash31/06-string-t262` @ base `9a179c62`. Unique target `/mnt/e/starail-target-crash31-06-string-t262`; all cargo via crash30 slot. ES2024 isWellFormed/toWellFormed out of scope. No push.
## 2026/11/30/(utc+9)/07/17/05 [crash31-06](agents/list/crash31-06.md) - String ES2022 implementation (verification pending)
- String Test262 baseline captured with base-commit `run_file`: 521 pass / 619 fail / 83 skip. Failure classification recorded in `dev/bang-runtime/docs/string-t262.md`.
- Engine: String.prototype receiver coercion (RequireObjectCoercible + ToString, Symbol TypeError), UTF-16 code-unit semantics for at/startsWith/endsWith/pad*/repeat/trim*/split, ToIntegerOrInfinity/Symbol-safe numeric args, ToUint32 split limit, ES2022 builtin `length` values (fromCharCode 1, padStart/padEnd 1). ES2024 isWellFormed/toWellFormed untouched.
- Tests: new `tests/string_t262_semantics.rs` (7 tests); updated arity expectation in `tests/string_utf16_residual.rs`. Verification still queued on the crash30 cargo slot.
## 2026/11/30/(utc+9)/07/21/07 [crash31-06](agents/list/crash31-06.md) - split limit=0 guard
- `String.prototype.split` no longer injects a `[""]` element when the computed limit is 0 (ES2022 `lim = ToUint32(limit)`). Verification pending.
## 2026/11/30/(utc+9)/08/52/33 [crash31-06](agents/list/crash31-06.md) - argument ToString coercion + test expectation fixes
- `to_string_arg_units` now routes object arguments through ToPrimitive(hint string), so custom `toString` is honoured for String method arguments (spec ToString).
- Regression test rewritten to use `String.prototype.<m>.call(obj, ...)`; corrected endsWith endPosition and split-limit expectations. Full suite confirmed the 13 pre-existing baseline failures only (no new engine regressions).
## 2026/11/30/(utc+9)/09/32/50 [crash31-06](agents/list/crash31-06.md) - String.prototype at/concat call dispatch
- Added `StrAt` and `StrConcat` to `Builtin::is_proto_method()` so `String.prototype.at.call(s, i)` / `concat.call(s, ...)` route through `invoke_method` with an explicit receiver instead of falling through to `call_builtin` (which returned `undefined`).
## 2026/11/30/(utc+9)/10/22/37 [crash31-06](agents/list/crash31-06.md) - final verification
- Test262 String (final): 706 pass / 434 fail / 83 skip vs baseline 521 / 619 / 83 => +185 pass, -185 fail. Engine changes: receiver ToString coercion, UTF-16 code units, ToIntegerOrInfinity/ToUint32 argument coercion, ES2022 length descriptors, StrAt/StrConcat prototype-method dispatch. ES2024 isWellFormed/toWellFormed untouched.
- Full Rust suite: only the 13 pre-existing baseline failures remain (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1).
- 2026/11/30/(utc+9)/12/27/14: [amane](agents/list/amane.md)(v1) crash31-06 String conformance を serial merge。numeric helper と UTF-16/coercion helper を併合し、Builtin/Method surface を保持。統合 String suites は後続。
- 2026/11/30/(utc+9)/12/27/53: [amane](agents/list/amane.md)(v1) crash31-06 を統合 (214217f8)。String/Number/Function/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/36/57: [amane](agents/list/amane.md)(v1) String06 primitive_method brace と重複 Builtin/Method arm を修正し、padStart/padEnd を function_length の1引数リストへ追加。trim.length 期待をES2022の1へ修正し、5 suites 59/59で確認。
- 2026/11/30/(utc+9)/04/59/00: [crash30-08](agents/list/crash30-08.md)(v1) セッション初期セットアップ。既存の部分 identity を保持したまま登録、専用記憶を作成、merge-preview 対象と制約を記録。
- 2026/11/30/(utc+9)/03/49/07: [kagetsu](agents/list/kagetsu.md) Starail runtime ES2022 async/await 残意味論実装 (branch async-await-remaining、起点 integration-round2 @ a3720572)。thenable assimilation in await、executor 例外の Promise reject 化 (外側 try への漏洩防止)、ネスト await、async function の非 constructible 化、Promise サブクラス species / `this` 対応を実装。tests/async_await_remaining.rs 20 件 green、424 unit ほか integration 全件 (既知失敗 12 件は起点と同一)。詳細は dev/bang-runtime/docs/async-await-remaining.md。
- 2026/11/30/(utc+9)/04/21/44: [sazanka](agents/list/sazanka.md)(v1) identity 訂正 (kagetsu -> sazanka)。async/await remaining conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/06/30/00: [crash30-08](agents/list/crash30-08.md)(v1) async-await-remaining の merge-preview を検証。対象テスト84件 + unit 424 件 green、全スイートは既知13件のみ失敗 (回帰なし)。
- 2026/11/30/(utc+9)/06/42/03: [crash31-05](agents/list/crash31-05.md)(v1) セッション初期セットアップ。identity 登録・専用記憶作成・Test262 Promise ベースライン (14 pass / 142 fail / 576 skip) と ES2022 失敗分類着手を記録。
- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) Test262 Promise/async ES2022 適合改善。capability (this/NewPromiseCapability)、combinator の直接 Invoke、thenable thenAction 保持、Promise メソッド独自プロパティ優先、builtin arity を修正。回帰 11 件追加。Test262 Promise 56->68 pass (同一ハーネス)、既知失敗以外の回帰なし。
- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) 数値訂正: Test262 Promise は同一ハーネス baseline 56/208/468 -> 77/187/468 (+21 pass / -21 fail、FAIL->PASS 21 件、回帰 0)。
- 2026/11/30/(utc+9)/12/39/31: [amane](agents/list/amane.md)(v1) crash31-05 Promise conformance を serial merge。Builtin/Method property を統合 helper へ統一し、Promise capability/combinator/thenable を併合。統合 Promise suites は後続。
- 2026/11/30/(utc+9)/12/40/09: [amane](agents/list/amane.md)(v1) crash31-05 を統合 (2271788b)。Promise/async/Function 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/44/53: [amane](agents/list/amane.md)(v1) Promise05 の内部 Promise arity を builtin_length へ統合。executor/combinator element の length 0 を修正し、6 suites 72/72で確認。
- 2026/11/30/(utc+9)/06/32/42: [crash30-13](agents/list/crash30-13.md)(v1) Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry の prototype メソッドを own 非列挙データプロパティとして公開。WeakRef/Finalization builtin を is_proto_method に追加し .call/.apply を対応。フォーカス14件 + 回帰444件通过 (date.rs 8件は事前失敗)。
- [2026/11/30/(utc+9)/07:24/00] [crash31-08](agents/list/crash31-08.md) collection Test262 baseline (244/533/112) + ES2022 fixes (descriptors/iterator/weak) + 10 regressions (build pending)
- [2026/11/30/(utc+9)/10/25/00] [crash31-08](agents/list/crash31-08.md) collection Test262 final 517/372/0 (+273/-161/-112); ES2022 descriptors/iterator/weak semantics + 10 regressions + isConstructor harness + runner fix (no push)
- 2026/11/30/(utc+9)/12/46/51: [amane](agents/list/amane.md)(v1) crash31-08 Collection conformance を serial merge。String/共通/Collection arity を f64 で統合し、統合 helper/descriptor/has_property を保持。統合 Collection suites は後続。
- 2026/11/30/(utc+9)/12/47/40: [amane](agents/list/amane.md)(v1) crash31-08 を統合 (baedfdee)。Collection/MapSet/builtin/Function/Promise と isConstructor を検証予定。
- 2026/11/30/(utc+9)/12/53/22: [amane](agents/list/amane.md)(v1) Collection08 arity brace と MapSet/WeakMapSet length を修正し、50/50 + is_constructor 1/1で確認。重複 Builtin/Method arm も除去。
- 2026/11/30/(utc+9)/04/58/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 parallel trial task 01: pending branch `modules-namespace-conformance` (f22b1bb5 / 84515421) を `crash30/01-modules-namespace` (base f986fe23) へ merge preview。共有 append-only ログ (agents-log / agentslist / cmdlog) のコンフリクトを両側保持で解消、vm.rs は自動マージで双方の変更 (star-export 順序入替 + @@toStringTag フラグ) を維持。低メモリ build slot 経由で modules_namespace_conformance 対象テストと全体 cargo を検証。詳細は本文ログ参照。
- 2026/11/30/(utc+9)/05/36/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 task 01 検証完了。低メモリ build slot (CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-01-modules-namespace) で `cargo test -j 1 --test modules_namespace_conformance` 14/14、`--test modules` 60/60、`--test dynamic_import` 13/13、全体 `cargo test -j 1 --no-fail-fast` は 924 passed / 13 failed / 5 binaries。失敗13件は親が記録した base 141fc537 の既存失敗 (date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 / typedarray_conformance 1) と完全一致し、親910件からの+14は本件の新規テスト14件。新規回帰なし。
- 2026/11/30/(utc+9)/06/41/30: [crash31-09](agents/list/crash31-09.md)(v1) identity setup on crash31/09-modules-t262 (base crash30/01-modules-namespace @ 163a00d0). No engine change.
- 2026/11/30/(utc+9)/07/16/00: [crash31-09](agents/list/crash31-09.md)(v1) WIP: Test262 module runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic fixes + regressions. Build/test pending on cargo slot.
- 2026/11/30/(utc+9)/10/26/00: [crash31-09](agents/list/crash31-09.md)(v1) Test262 module-code runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic/early-error fixes + regressions. Targeted 97 green; full suite 13 pre-existing failures unchanged; Test262 pass 50->485, skip 598->52. No push.
- 2026/11/30/(utc+9)/12/55/09: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance を serial merge。namespace exotic descriptor/define を追加し、Builtin/wrapper 経路を保持。統合 module suites は後続。
- 2026/11/30/(utc+9)/12/55/43: [amane](agents/list/amane.md)(v1) crash31-09 を統合 (5ee664ff)。module/namespace/strict 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/56/47: [amane](agents/list/amane.md)(v1) Modules09 の統合5 suites が111/111で完了。namespace/Builtin/wrapper の回帰なし、TypedArray03 統合へ進む。
- 2026/11/30/(utc+9)/04/59/30: [crash30-09](agents/list/crash30-09.md)(v1) initial setup: identity, dedicated memory, cmdlog/agentslist/changelog entries for crash30 ID 09.
- 2026/11/30/(utc+9)/03/54/00: [yukina](agents/list/yukina.md)(v1) ES2022 TypedArray/DataView 残り準拠 (branch `typedarray-remaining-conformance` from `integration-round2` @ `a3720572`): prototype accessor descriptors, integer-index exotic semantics, detached/resizable buffers, species for slice/subarray/map/filter/ArrayBuffer.slice, DataView offsets. Added `tests/typedarray_remaining.rs` (9 tests, all green). Details: `dev/bang-runtime/docs/typedarray-remaining-conformance.md`.
- 2026/11/30/(utc+9)/03/56/00: commit `3a8b0bed` (11 files, +805/-41) recorded for the above TypedArray/DataView conformance work.
- 2026/11/30/(utc+9)/05/01/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview of typedarray-remaining-conformance: code auto-merged clean, shared append-only logs conflicted and resolved by appending only unique incoming lines.
- 2026/11/30/(utc+9)/05/08/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview commit: typedarray-remaining-conformance auto-merged in vm.rs/gc.rs/tests/docs; append-only log conflicts resolved by keeping current-base lines and appending incoming unique lines. BigInt conversion path unchanged. Test verification in progress.
- 2026/11/30/(utc+9)/05/26/00: [crash30-09](agents/list/crash30-09.md)(v1) targeted verification of merge b107048c: 9+5+12+11+8 integration tests and 16 atomics unit tests all green; BigInt conversion regressions preserved.
- 2026/11/30/(utc+9)/05/41/00: [crash30-09](agents/list/crash30-09.md)(v1) full cargo verification: 919 passed / 12 failed in 4 documented pre-existing suites (date/gc_stress/object_reflect_conformance/test262_harness); no new regressions from typedarray merge.
## 2026/11/30/(utc+9)/06/52/00 [crash31-03](agents/list/crash31-03.md)
- Add ES2022 TypedArray residual fixes (ToIndex truncation, NewTarget prototype selection) + 6 Rust regressions; report doc. Verification pending.
## 2026/11/30/(utc+9)/11/00/00 [crash31-03](agents/list/crash31-03.md)
- Final verification: all 5 TypedArray suites green; Test262 TypedArray category 461 pass / 413 fail / 1853 skip (+42/-42 vs pre-fix). Report updated with ES2022 classification and blockers.
- 2026/11/30/(utc+9)/12/58/22: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance を serial merge。prototype-method 一覧を TypedArray/ArrayBuffer と Date/Intl 併存で統合。misslog 両側報告を保持。統合 suites は後続。
- 2026/11/30/(utc+9)/12/58/55: [amane](agents/list/amane.md)(v1) crash31-03 を統合 (236de7da)。TypedArray/DataView/Date/GC 7 suites を検証予定。
- 2026/11/30/(utc+9)/13/00/08: [amane](agents/list/amane.md)(v1) TypedArray03 の統合7 suites が70/70で完了。Date/GC/prototype dispatch の回帰なし、TypedArray18 統合へ進む。
## 2026/11/30/(utc+9)/07/20/00 [crash31-18](agents/list/crash31-18.md)
- TypedArray.from/of: subclass receiver を func_super / [[Prototype]] で解決し、`new C(len)` (TypedArrayCreate) で生成するように変更。
- growable SharedArrayBuffer: length 引数なしの view を length-tracking とし、grow 時に length/byteLength と Atomics 用 SharedView.elements を追従。grow の戻り値を undefined に修正。Float16 は対象外。
- 回帰テスト `tests/typedarray_subclass_residual.rs` (8 tests) と記録を追加。
## 2026/11/30/(utc+9)/09/15/00 [crash31-18](agents/list/crash31-18.md)
- fix: gc.rs `is_proto_method` に `TypedArrayFrom` / `TypedArrayOf` を追加し、receiver 付き経路へ流す (全 from/of 回帰テスト green)。
- focused `typedarray_subclass_residual` 8/8 PASS、full crate は従来の Date 8件のみ失敗。
- SAB grow の戻り値変更は既存 unit test との互換のため取り消し (view tracking は維持)。
- 2026/11/30/(utc+9)/13/02/09: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass を serial merge。track_length に統一し、subclass constructor と SAB grow view tracking を併合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/02/50: [amane](agents/list/amane.md)(v1) crash31-18 を統合 (ffd7743b)。subclass/TypedArray/Date/GC 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/04/03: [amane](agents/list/amane.md)(v1) TypedArray18 の統合6 suites が65/65で完了。subclass/SAB/Date/GC の回帰なし、Test262 manifest20 統合へ進む。
- [2026/11/30/(utc+9)/06/43/51] [crash31-20](agents/list/crash31-20.md)(v1) crash31 task 20 (t262-manifest-negative) started at base fa1d97c3; identity registered, scope = ES2022 manifest + negative validation, no engine semantics change.
- [2026/11/30/(utc+9)/06/50/00] [crash31-20](agents/list/crash31-20.md)(v1) ES2022 Test262 manifest module + generator binary + staged negative observation added; runner strict-negative validation is opt-in. No engine semantics change.
- [2026/11/30/(utc+9)/07/05/00] [crash31-20](agents/list/crash31-20.md)(v1) commit 7c30b02c: ES2022 Test262 manifest module / generator / negative observation / opt-in strict runner validation / report skeleton. cargo verification queued on shared slot; no push.
- [2026/11/30/(utc+9)/07/15/00] [crash31-20](agents/list/crash31-20.md)(v1) first unit run 14 pass / 2 fail (scope denylist gating, uncaught-error prefix); both fixed in test262_manifest.rs, re-test queued via slot. No engine semantics change.
- [2026/11/30/(utc+9)/07/48/00] [crash31-20](agents/list/crash31-20.md)(v1) WSL home read-only broke the shared zig cc wrapper (cache ReadOnlyFileSystem + clang bus error); re-test via same slot with system gcc on PATH. Environment issue only, no engine/source change.
- [2026/11/30/(utc+9)/07/55/00] [crash31-20](agents/list/crash31-20.md)(v1) verification green: 16/16 manifest+negative unit tests, examples build via slot with system gcc. Manifest generation from corpus 2a1ade3 in progress.
- [2026/11/30/(utc+9)/08/05/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: first manifest artifact had a double-comma JSON defect (stable hash but invalid JSON). Fixed with regression assertion; regenerating. Old hash 9fca3b41... superseded.
- [2026/11/30/(utc+9)/08/15/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: 22 module tests wrongly flagged unknown-phase because Test262 `resolution` phase was missing from the allowlist; added it with a unit test and regenerated manifest. Hash superseded again.
- [2026/11/30/(utc+9)/08/30/00] [crash31-20](agents/list/crash31-20.md)(v1) task complete: 17/17 tests green, frozen ES2022 manifest published (hash f2cf3112..., 47463 in-scope / 36535 runnable / 17560 skip reasons / 4278 negative / 0 invalid), report written. No engine semantics change, no push.
- [2026/11/30/(utc+9)/08/32/00] [crash31-20](agents/list/crash31-20.md)(v1) commits: 7c30b02c (manifest/negative module + generator + runner opt-in + identity), 3bc83e1a (frozen manifest hash f2cf3112 + 17/17 verification + report). No push.
- 2026/11/30/(utc+9)/13/05/27: [amane](agents/list/amane.md)(v1) crash31-20 Test262 manifest を serial merge。run_file module/negative usage を併存し、manifest generator/observation/strict validation を統合。engine semantics 変更なし。
- 2026/11/30/(utc+9)/13/06/05: [amane](agents/list/amane.md)(v1) crash31-20 を統合 (c3808f30)。manifest unit と t262_manifest/run_file build を検証予定。
- 2026/11/30/(utc+9)/13/07/11: [amane](agents/list/amane.md)(v1) manifest20 の unit 17/17 と examples build が完了。残り crash30 候補の洗い出しへ進む。
- 2026/11/30/(utc+9)/13/08/06: [amane](agents/list/amane.md)(v1) 残り crash30-07/15/18/21 と crash31-17 を audit。class-private->async-generator->RegExp->property split の順で統合し、GC split は最後に判断。
- 2026/11/30/(utc+9)/04/58/45: [crash30-07](agents/list/crash30-07.md)(v1) identity 設定 (自己紹介・agentslist・専用記憶) と merge preview 記録を追加。前回 MISSTEP の未 commit ログ差分を保持して commit する。
- 2026/11/30/(utc+9)/03/45/00: [kotori](agents/list/kotori.md)(v1) Starail runtime ES2022 class private elements (branch `class-private-elements` from `integration-round2` @ `a3720572`): `vm.rs` で public/private instance field を `InstanceFieldInit` の宣言順リストへ統合し、`#v = 7; f = this.#v;` を修正。`compiler.rs` で入れ子 class の private name 保持変数へ `DeclareVar` を追加し ReferenceError を修正。新規 `tests/class_private_elements.rs` (20 tests, all green) と `docs/class-private-elements.md`。full cargo test の失敗は起点と同一で新規回帰なし。`strict-eval-with` は未変更。
- 2026/11/30/(utc+9)/05/27/00: [crash30-07](agents/list/crash30-07.md)(v1) `class-private-elements` (e993ff0c) を f986fe23 へ 3-way merge。追記専用ログ 3 ファイルのみ conflict し ours+theirs 追記で解決、コード側は auto-merge clean。strict/generator 操作の焦点 tests 5 件を追加し `class_private_elements` 25/25、`function_class_conformance` 15/15、`generator_async_conformance` 8/8 green を確認。slot script + 専用 target を使用、push なし。
- 2026/11/30/(utc+9)/06/03/51: [crash30-07](agents/list/crash30-07.md)(v1) full `cargo test -j 1 --no-fail-fast` を slot 経由で完了。935 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。13 失敗は baseline と同一で新規回帰なし (baseline 910 + 新規 25 = 935)。
- 2026/11/30/(utc+9)/13/08/45: [amane](agents/list/amane.md)(v1) crash30-07 class-private を serial merge。strict/generator private scope を統合、追記4 file conflict は両側保持。統合 class suite は後続。
- 2026/11/30/(utc+9)/13/09/27: [amane](agents/list/amane.md)(v1) crash30-07 を統合 (ef1b39b7)。private/strict/generator/class 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/10/43: [amane](agents/list/amane.md)(v1) class-private07 の統合4 suites が62/62で完了。private/strict/generator/class の回帰なし、async-generator18 統合へ進む。
- 2026/11/30/(utc+9)/05/22/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `45bd234a` — async generator の yield 値 auto-await と yield* over async iterables を実装 (AwaitAsyncGen / LoadAsyncResult / MakeIter asyncIterator 優先)、テスト5件と設計メモを追加。検証は cargo slot 待ちで継続。
- 2026/11/30/(utc+9)/06/30/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `e893b80e` — AwaitAsyncGen を自己完結型へ改訂 (fulfilled は同期解決、pending のみ中断)、async iterator は ForeignIter で包まず保持、async generator の .throw() は pending_throw 注入方式へ。検証: cargo check 0 error、full cargo test で新規 5/5・lib 424/424・generator_async_conformance 8/8 pass、既知 13 failures のみ (新規回帰なし)。
- 2026/11/30/(utc+9)/13/12/24: [amane](agents/list/amane.md)(v1) crash30-18 async-generator を serial merge。async iterator 優先と iter_get_method 検査を併合し、auto-await/yield*/throw protocol を統合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/13/15: [amane](agents/list/amane.md)(v1) crash30-18 を統合 (a300ba86)。async-gen/generator/iterator/Promise 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/14/16: [amane](agents/list/amane.md)(v1) async-generator18 の統合4 suites が41/41で完了。iterator/Promise の回帰なし、RegExp15 統合へ進む。
## 2026/11/30/(utc+9)/06/42/46 [crash30-15](agents/list/crash30-15.md)
- feat(regexp): ES2022 residual conformance (dotAll code units, ctor return, descriptors, legacy exec Array)
- test(regexp): add 9 focused ES2022 residual regressions
- docs(regexp): record residual fixes and verification in dev/bang-runtime/docs/regexp-es2022-residual.md
- 2026/11/30/(utc+9)/13/15/38: [amane](agents/list/amane.md)(v1) crash30-15 RegExp residual を serial merge。RegExp flag getter/constructor と Number/TypedArray 経路を併合。統合 RegExp suites は後続。
- 2026/11/30/(utc+9)/13/16/32: [amane](agents/list/amane.md)(v1) crash30-15 を統合 (c311753d)。RegExp/String/Proxy 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/17/46: [amane](agents/list/amane.md)(v1) RegExp15 の統合6 suites が62/62で完了。property/GC structural splits は conflict リスクと ES2022 必要性から defer、統合 HEAD の full regression へ進む。
- 2026/11/30/(utc+9)/13/18/20: [amane](agents/list/amane.md)(v1) 統合 HEAD の full Cargo regression をキュー。branch-local 改善は統合結果と混同せず、fresh Test262 前に failure set を確定する。
- 2026/11/30/(utc+9)/13/43/11: [amane](agents/list/amane.md)(v1) 統合 full regression の6失敗を修正。Array.fromAsync GC root、Bound Method 期待、GC 閾値、SAB ToIndex 期待、harness Symbol/Test262Error を訂正し focused 4/4。full retry 予定。
- 2026/11/30/(utc+9)/13/43/52: [amane](agents/list/amane.md)(v1) full regression retry をキュー。harness 12件と full suite を d8852899 で再検証する。
- 2026/11/30/(utc+9)/13/49/41: [amane](agents/list/amane.md)(v1) 統合 full regression が0 failure (harness 12/12、lib 449/449、全 integrations green)。fresh Test262 core11+追加 categories をキュー。
- 2026/11/30/(utc+9)/14/26/38: [amane](agents/list/amane.md)(v1) fresh Test262 の継続状態を記録し、frozen policy と ES2022 evidence checklist の read-only audit を2体起動。ES2022 claim は保留。\n- 2026/11/30/(utc+9)/14/31/26: [amane](agents/list/amane.md)(v1) 一時 failure triage の Modules raw failure 過少集計を報告。runtime/fresh Test262/full regression への影響なし。修正は指示待ち。\n- 2026/11/30/(utc+9)/19/12/12: [amane](agents/list/amane.md)(v1) fresh Test262 全23カテゴリを公開。ES2022 in-scope evaluated union は9562 pass / 5682 fail / 2333 skip（54.40%、skip 13.27%、manifest coverage 37.03%）。full Cargo 0 failed。runner/strict-negative/coverage blocker により ES2022 は未達成。ES2022.md と監査文書を更新。\n- 2026/11/30/(utc+9)/20/34/16: [amane](agents/list/amane.md)(v1) ES2022 改善を9 workstream に分割し、専用 worktree/target と Cargo/Test262 直列 slot を準備。Wave 1 として coverage/skip-harness/fail-classify/performance を起動。\n
- 2026/11/30/(utc+9)/20/43/08: [amane](agents/list/amane.md)(v1) amane-perf の自己追加行のみの CRLF 修復を許可。historical bytes は変更しない。
- 2026/11/30/(utc+9)/20/45/31: [amane](agents/list/amane.md)(v1) amane-classify の UTF-8 Python read-only 分析への修正と続行を許可。child mistake-report commit a53ee553、影響なし。
- 2026/11/30/(utc+9)/21/08/19: [amane](agents/list/amane.md)(v1) amane-classify の分類出力続行を許可。過去 cmdlog 行は変更せず、訂正は新規追記のみ。child commit 49860fc1、分析5,682件 intact。
- 2026/12/01/(utc+9)/00/20/02: [amane](agents/list/amane.md)(v1) Wave 1 を `opencode-go/hy4-flash-free` で再起動。coverage / skip-harness / fail-classify / performance の4体。
- 2026/12/01/(utc+9)/00/22/34: [amane](agents/list/amane.md)(v1) Wave 1 の amane-classify が完了。5,682件分類、commit aef09b16。runner zero と strict negative が blocker。
- 2026/12/01/(utc+9)/01/05/09: [amane](agents/list/amane.md)(v1) amane-skip を Hy4 flash Free で再起動。Wave 1 継続。
- 2026/12/01/(utc+9)/01/07/57: [amane](agents/list/amane.md)(v1) Hy4 flash Free unavailable のため amane-skip / amane-perf を Iceman Contributor Free で再起動。
- 2026/12/01/(utc+9)/01/12/06: [amane](agents/list/amane.md)(v1) Wave 1 の amane-perf が完了。commit 20c5ee21、focused 3/3、full Cargo 1275 passed / 0 failed。arrays_strings -28.76%、gc -11.82% を evidence 付きで記録。
- 2026/12/01/(utc+9)/01/13/59: [amane](agents/list/amane.md)(v1) amane-cov を Iceman Contributor Free で再起動。Hy4 flash Free unavailable。
- 2026/12/01/(utc+9)/01/14/51: [amane](agents/list/amane.md)(v1) Wave 1 の amane-skip が完了。v2 candidate hash 22FB86D48EE55BAB602B61D8DA4CFE9B527D4BF6946099707F999F1DEC32DB29、skip -3027、runnable +2733。ES2022 は未達成。
- 2026/12/01/(utc+9)/01/20/21: [amane](agents/list/amane.md)(v1) Wave 2 を5体起動（object-array / regexp-string / typedarray-date / promise-language / regression）。Wave 1 結果を入力に共通原因修正と回帰維持を並行実施。
- 2026/12/01/(utc+9)/01/34/32: [amane](agents/list/amane.md)(v1) Wave 2 の amane-regress が完了。commit 2bd7d115、full Cargo 1271 passed / 0 failed / 69 entries、artifact check 28 files OK。
- 2026/12/01/(utc+9)/01/42/14: [amane](agents/list/amane.md)(v1) Wave 2 の amane-regex が完了。commit f611b8a7、focused RegExp tests green。Test262 未実行、ES2022 未達成。
- 2026/12/01/(utc+9)/01/45/07: [amane](agents/list/amane.md)(v1) Wave 2 の amane-promise が完了。commit 178777d9、Promise capability/species/with-binding fixes。Test262 未実行、ES2022 未達成。
- 2026/12/01/(utc+9)/01/51/44: [amane](agents/list/amane.md)(v1) Wave 2 の amane-obj が完了。commit 0000620d、focused 21/21、Test262 spot checks 5/5。ES2022 未達成。
- 2026/12/01/(utc+9)/02/03/02: [amane](agents/list/amane.md)(v1) Wave 2 の amane-ta が完了。commit d08ad4d7、lib date 16/16、spot checks 12 PASS。Date setter arg coercion throw に stack underflow blocker。
- 2026/11/30/(utc+9)/14/26/38: [amane](agents/list/amane.md)(v1) fresh Test262 の継続状態を記録し、frozen policy と ES2022 evidence checklist の read-only audit を2体起動。ES2022 claim は保留。\n- 2026/11/30/(utc+9)/14/31/26: [amane](agents/list/amane.md)(v1) 一時 failure triage の Modules raw failure 過少集計を報告。runtime/fresh Test262/full regression への影響なし。修正は指示待ち。\n- 2026/11/30/(utc+9)/19/12/12: [amane](agents/list/amane.md)(v1) fresh Test262 全23カテゴリを公開。ES2022 in-scope evaluated union は9562 pass / 5682 fail / 2333 skip（54.40%、skip 13.27%、manifest coverage 37.03%）。full Cargo 0 failed。runner/strict-negative/coverage blocker により ES2022 は未達成。ES2022.md と監査文書を更新。\n
## 2026/12/01/(utc+9)/01/55/00 [amane-obj](agents/list/amane-obj.md)
- vm: treat Builtin/Method as object values in is_object_value; fix Object.defineProperties to skip non-enumerable own keys; add ToObject and apply to array callback/search/reduction methods; instanceof uses declared_proto for Obj prototype traversal.
- tests: add focused regressions in array_t262_regressions.rs and descriptor_flags.rs.
- 2026/12/01/(utc+9)/04/24/46: [amane](agents/list/amane.md)(v1) `es2022-object-array` を統合。focused tests 12/12 + 19/19、full Cargo regression 0 failed。\n
- 2026/12/01/(utc+9)/04/25/42: [amane](agents/list/amane.md)(v1) Reflect.construct の newTarget constructor 検証と Object.defineProperties の non-enumerable skip を修正。focused/full regression green。\n
## 2026/12/01/(utc+9)/01/39/05 [amane-regex](agents/list/amane-regex.md)
- fix(regexp): make exec match result index/input/groups/indices visible as own enumerable data properties (hasOwn, ownKeys, Object.keys, getOwnPropertyDescriptor)
- fix(regexp): ToString RegExpExec/RegExpTest/Symbol.match/search/replace/split/matchAll string argument; throw TypeError for Symbol
- fix(regexp): throw TypeError when RegExpExec/RegExpTest receiver is not a RegExp object
- test(regexp): add 4 focused regressions in regexp_es2022_residual (arg coercion, receiver validation, match named property descriptors/enumerability, Symbol.match/search arg coercion)
- 2026/12/01/(utc+9)/04/26/23: [amane](agents/list/amane.md)(v1) `es2022-object-array` を統合。focused tests 12/12 + 19/19、full Cargo regression 0 failed。\n
- 2026/12/01/(utc+9)/04/35/44: [amane](agents/list/amane.md)(v1) `es2022-regexp-string` を統合。focused tests 12/12 + 19/19、full Cargo regression 0 failed。\n
## 2026/11/30/(utc+9)/22/35/00 [amane-ta](agents/list/amane-ta.md)
- Date: fix prototype/ctor/static descriptor flags, DateMethod name/length metadata, TimeClip -0 normalization, invalid-date setter semantics, missing-arg setter coercion, constructor default day, to_number_full coercion in Date paths.
- Atomics: fix method descriptor flags, Symbol.toStringTag configurability, function lengths, isLockFree coercion.
- VM: avoid pushing method result when exception pending after call_method.
- Tests: spot-checked targeted Date Test262 cases; stack underflow remains for Date setter arg-coercion throw path in harness.
- 2026/12/01/(utc+9)/04/37/11: [amane](agents/list/amane.md)(v1) `es2022-regexp-string` を統合。focused tests 12/12 + 19/19、full Cargo regression 0 failed。\n
- 2026/12/01/(utc+9)/01/42/40 [amane-promise](agents/list/amane-promise.md): Promise capability receiver checks (resolve/reject/combinators throw on non-constructor), Promise.prototype.then/catch/finally catchable TypeError on non-Promise, with @@unscopables and with-env var leak fix; added focused regression tests (4). Verified promise/strict_eval_with suites green.
- 2026/12/01/(utc+9)/04/44/04: [amane](agents/list/amane.md)(v1) `es2022-regexp-string` を統合。focused tests 12/12 + 19/19、full Cargo regression 0 failed。\n
- 2026/11/30/(utc+9)/14/26/38: [amane](agents/list/amane.md)(v1) fresh Test262 の継続状態を記録し、frozen policy と ES2022 evidence checklist の read-only audit を2体起動。ES2022 claim は保留。\n- 2026/11/30/(utc+9)/14/31/26: [amane](agents/list/amane.md)(v1) 一時 failure triage の Modules raw failure 過少集計を報告。runtime/fresh Test262/full regression への影響なし。修正は指示待ち。\n- 2026/11/30/(utc+9)/19/12/12: [amane](agents/list/amane.md)(v1) fresh Test262 全23カテゴリを公開。ES2022 in-scope evaluated union は9562 pass / 5682 fail / 2333 skip（54.40%、skip 13.27%、manifest coverage 37.03%）。full Cargo 0 failed。runner/strict-negative/coverage blocker により ES2022 は未達成。ES2022.md と監査文書を更新。\n- 2026/12/01/(utc+9)/01/35/00: [amane-regress](agents/list/amane-regress.md)(v1) ES2022 regression harness/matrix: added `scripts/es2022-regression.sh` (slot+mandated env), `scripts/es2022-artifact-check.sh`, and `dev/bang-runtime/docs/es2022-regression-matrix.md`; ran full cargo regression baseline (69 entries, 1271 passed, 0 failed; lib 449, harness 12, doc-tests 0). No runtime semantics changes.
- 2026/12/01/(utc+9)/04/53/19: [amane](agents/list/amane.md)(v1) `es2022-regression` を統合。full Cargo regression 0 failed。\n
# CHANGELOG

## Unreleased
- 2026/11/30/(utc+9)/20:36/12: [amane-cov](agents/list/amane-cov.md)(v1) ES2022 Test262 coverage wave1 セッション開始。worktree `E:/starail/worktrees/es2022-coverage` / branch `es2022-coverage` / 起点 `integration-round2` @ `0116944e`。凍結 manifest と23カテゴリの integrated baseline を監査し、未評価路径のみを順次実行する runner・raw report・union coverage を作成する。runtime 意味論変更なし、専用 target、共通 cargo/Test262 slot、push 禁止。
- 2026/11/30/(utc+9)/21/00/00: [amane-cov](agents/list/amane-cov.md)(v1) 凍結 ES2022 manifest の coverage planner・逐次 category runner・raw aggregator を追加。23カテゴリ baseline を再構築し、重複除去17,577件・残り29,886件・10個の disjoint path lists を検証。run_file を専用 target と cargo slot で build (SHA-256 `f09435272ef728f8104743c747efbc016cbf5391731389508e399da6cfe8bd55`)、harness smoke 117件は29 pass/44 fail/44 skip。全29,886件の逐次実行は継続中で、branch-local wave は integrated baseline と合算した delta として扱わない。
- 2026/11/30/(utc+9)/10:12/00: [crash31-11](agents/list/crash31-11.md)(v1) Starail runtime BigInt ES2022 適合性改善 (branch `crash31/11-bigint-t262`、起点 `b0ed4905`)。StringToBigInt の空文字/非10進符号、ToBigInt と `BigInt()` の分離、`asIntN`/`asUintN` の ToIndex/ToBigInt、Object ラッパーと BigInt.prototype の unbox、Number(bigint)、BigInt の `++`/`--` (`Op::NumericOne`)、ToPrimitive の Object.prototype フォールバックと `@@toPrimitive` 検証、Function global を実装。Test262 BigInt を 23 pass/31 fail/23 skip → 46 pass/8 fail/23 skip に改善。`tests/bigint_t262.rs` 12件追加・`bigint_conformance.rs` 期待値訂正。cargo test bigint 9/9・conformance 20/20・t262 12/12 green、全体回帰は既知5ターゲットのみ。制約は `dev/bang-runtime/docs/bigint-t262-conformance.md`。
- 2026/11/30/(utc+9)/06/40/00: [crash31-11](agents/list/crash31-11.md)(v1) BigInt Test262 適合性セッション開始。worktree `crash31-11-bigint-t262` / branch `crash31/11-bigint-t262` / 起点 `b0ed4905`。identity・専用記憶・作業ログを初期化。
- 2026/11/30/(utc+9)/04/59/00: [crash30-04](agents/list/crash30-04.md)(v1) identity/memory/cmdlog 初期化を commit (98d6a570)。既存の identity/log 変更は保持。
- 2026/11/30/(utc+9)/05/15/00: [crash30-04](agents/list/crash30-04.md)(v1) bigint-conformance の merge-preview を commit (8c83bdbd、merge commit)。共有ログ4件の競合は両側保持で解消、vm.rs は BigInt/Number 両腕を検証して維持。bigint 9/9・bigint_conformance 19/19 green、全体回帰は canonical baseline と同一 (424 unit + 既知13件)。
- 2026/11/30/(utc+9)/04/48/30: [crash30-04](agents/list/crash30-04.md)(v1) `bigint-conformance` merge-preview セッションを開始。worktree `crash30-04-bigint` / branch `crash30/04-bigint` / 起点 `f986fe23`。identity・専用記憶・作業ログを初期化し、以降 BigInt と Number の両意味論を保持して統合確認を行う。
- 2026/11/30/(utc+9)/03/35/51: [tsukimori](agents/list/tsukimori.md)(v1) Starail runtime ES2022 module namespace conformance 拡張 (branch modules-namespace-conformance、起点 integration-round2 @ a3720572)。循環中に生成された namespace が `export *` の名前を取りこぼす不具合を修正 (`finalize_star_exports` を `refresh_namespace` より先に実行)、namespace の `Symbol.toStringTag` を spec 通り non-writable/non-enumerable/non-configurable に設定。新規 `tests/modules_namespace_conformance.rs` 14 件 (namespace exotic object / live bindings / export * / 曖昧解決 / default / cyclic TDZ / dynamic import / TLA+Promise) 追加、14/14 green、lib 424/424 green (低メモリ CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/modules-namespace-conformance.md。
- 2026/11/30/(utc+9)/02/55/00: [kirin](agents/list/kirin.md)(v1) Starail runtime builtin prototype 公開 (branch builtin-prototype-exposure、起点 0bc77559)。Object/Array/String/RegExp/Promise/Reflect/Error の prototype へメソッドを列挙不可データプロパティとして公開し、`.call/.apply/Reflect.apply` を receiver 付き経路へ接続 (gc.rs: `Builtin::is_proto_method()` / Object 基本 Builtin、operation() 名称修正、vm.rs: `expose_proto_methods` / `get_member_recv` Builtin 分岐)。既存 GC ルート不足 (`reg_exp_indices_groups` / `template_raw`) も修正。tests/builtin_prototype_exposure.rs 10 件追加、cargo test -j 1 401 unit + 全 integration green。Test262 (低メモリ): Object 480→594 / String 326→447 / RegExp 421→437 / Promise 14→30 pass。詳細は dev/bang-runtime/docs/builtin-prototype-exposure.md、レポートは dev/bang-runtime/reports/kirin/。
- 2026/11/30/(utc+9)/01/49/05: [yanagi](agents/list/yanagi.md)(v1) Starail runtime Object/Reflect 記述子・列挙セマンティクス完成 (branch object-reflect-conformance、起点 392f7f30)。null/undefined の RequireObjectCoercible TypeError、Object.isExtensible の非オブジェクト true、オブジェクトリテラルの挿入順追跡、シンボル ownKeys の挿入順、配列穴の列挙除外、配列 length の defineProperty/freeze 対応、Proxy preventExtensions trap 失败時の freeze/seal TypeError を実装。tests/object_reflect_conformance.rs 20 件追加、cargo test unit 381 + integration 全件 green (CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/object-reflect-conformance.md。
- 2026/11/30/(utc+9)/02/15/00: [shiranui](agents/list/shiranui.md)(v1) Starail runtime GC 正確性改善 (branch `gc-weakrefs`、起点 `7cc1de63`)。WeakMap を真の ephemeron 意味論へ (value→key 循環で key が生き残るバグを修正)、Exception/Promise 反応/microtask/module env 等のルート追跡漏れを補完、完了済み generator の `Rc<FuncData>` リテンションを解消。`WeakRef` / `FinalizationRegistry` (register/unregister/cleanupSome) を Rust 側で実装。新規 `tests/weakrefs_gc.rs` 8 件 + gc.rs unit 1 件、cargo test 全 green (lib 382 + integration 全件)。制約は `dev/bang-runtime/docs/gc-weakrefs.md`。
- 2026/11/29/(utc+9)/18/45/00: [suzume](agents/list/suzume.md)(v1) Starail runtime `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` 実装 (branch atomics-wait)。シングルスレッド決定的意味論: not-equal / timed-out / notify=0 / `{async:false,value}`。無限 timeout は TypeError。テスト 6 件追加、cargo test lib 345 + 全 integration green。制約は dev/bang-runtime/docs/atomics-wait-semantics.md。
- 2026/11/29/(utc+9)/18/07/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡実装 (Object.defineProperty/Reflect, keys/getOwnPropertyNames, freeze/seal/isFrozen/isSealed)。tests/descriptor_flags.rs 11 件追加、cargo test 419 green。正確な制限は agents/docs/descriptor-flags.md。
- 2026/11/29/(utc+9)/17/55/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡開始 (descriptor-flags worktree)。
- 2026/11/29: [nagi](agents/list/nagi.md)(v1) Bang! / Starail runtime 最小 Proxy 実装 (branch proxy)。Value::Proxy / Cell::Proxy + ProxyCtor、get/set/has/deleteProperty/ownKeys traps を VM のプロパティ操作中核に組み込み、Object.keys / Reflect.* / in / delete から発火。cargo test 278 unit + integrations green。
- 2026/11/03: [regast](agents/list/regast.md)(v1) Bang! runtime RegExp syntax and Pattern AST design. Docs: agents/docs/re-regexp-ast-design.md. No engine source changes.
- 2026/11/01: [agent-d](agents/list/agent-d.md)(v1) Bang! runtime Phase 10B design-only: Closure/GC/Performance for per-iteration environments. Docs: agents/docs/10b-agent-d-closure-gc.md. No engine source changes.
- 2026/10/27: [yomogi](agents/list/yomogi.md)(v1) Bang! runtime Phase 6C design-only (class methods/accessors). Docs: agents/docs/class-6c-design.md, agents/docs/class-6c-test-plan.md (24+ cases). No engine source changes. Open questions in design §13.
- 2026-10-26: [shiori](agents/list/shiori.md)(v1) Bang! runtime ClassExpression 螳溯｣・(Expr::Class variant, parser/compiler/name inference). 8 Test262 tests pass (try/for-of dstr fn-name-class). cargo test 182 green. Test262 1077 pass / 158 fail / 485 skip. clippy 14 warnings (no new).
- 2026/10/26: [mizuki](agents/list/mizuki.md)(v1) Bang! runtime getter/setter failure analysis (analysis-only). 27 failures classified (21 parser, 6 Object.defineProperty descriptor). Report: agents/docs/getter-setter-analysis.md. No engine source changes.
- 2026-10-12: [subaru] FusionKernel M3 Kernel A RT core: PIT-calibrated LAPIC timer 1kHz, fixed-priority preemptive scheduler with full-register context switch, 3 RT tasks with period/budget, QEMU-verified [subaru]
- 2026-10-11: [suisei](agents/list/suisei.md)(v1) UAFS (UniverseAstraFileSystem) 螳溯｣・ｮ御ｺ・(projects/software/comet nested commit bc7765f)縲ゅず繝｣繝ｼ繝翫Μ繝ｳ繧ｰ+繧ｨ繧ｯ繧ｹ繝・Φ繝医・蝗ｺ螳・inode 繝・・繝悶Ν繝ｻ繝薙ャ繝医・繝・・遨ｺ縺咲ｮ｡逅・・A/B 莠碁㍾蛹悶せ繝ｼ繝代・繝悶Ο繝・け縲ゅけ繝ｩ繝・す繝･蠕後Μ繝励Ξ繧､蠕ｩ譌ｧ繧堤ｵｱ蜷医ユ繧ｹ繝医〒讀懆ｨｼ縲ゆｽｵ縺帙※ inode 縺ｮ nlink/size 繝輔ぅ繝ｼ繝ｫ繝蛾㍾隍・ヰ繧ｰ (UFMS/UAFS 荳｡譁ｹ) 縺ｨ UAFS 縺ｮ繝ｪ繧ｽ繝ｼ繧ｹ繝ｪ繝ｼ繧ｯ 2 莉ｶ繧剃ｿｮ豁｣縲Ｄargo test 111/111 騾夐℃繝ｻ隴ｦ蜻・
- 2026-10-11: [koyoi](v1) slash m3 螳御ｺ・ executor (builtins 24遞ｮ繝ｻ螟夜Κ繧ｳ繝槭Φ繝峨・騾先ｬ｡繝代う繝励Λ繧､繝ｳ繝ｻ繝ｪ繝繧､繝ｬ繧ｯ繝医・髢｢謨ｰ繝ｻ邨ゆｺ・さ繝ｼ繝・127/126) + glob + CLI縲８SL cargo test 118/118繝ｻclippy clean縲Ｑrojects/software/comet nested 9c6e7f0
- 2026/10/11: [akebono](agents/list/akebono.md)(v1) RPi 菫晏ｮ域球蠖薙→縺励※繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九よ里螳唔P 192.168.0.14 縺ｯ荳埼＃縺ｧ縲∵怏邱・192.168.0.0/24 縺ｨ繝帙ャ繝医せ繝昴ャ繝・192.168.137.0/24 繧探CP襍ｰ譟ｻ (12,954逶ｮ讓・ 縺励※繧・RPi 繧堤匱隕九〒縺阪★縲ＮDNS/蜷榊燕隗｣豎ｺ繧ょ､ｱ謨励Ｔsh 譛ｪ謗･邯壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-AKEBONO-START-01 -->
- 2026-10-11: [tsukikage](v1) catalog ﾂｧ1 (繧ｳ繝ｼ繝・ぅ繝ｳ繧ｰ繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝・6 莉ｶ) 縺ｮ隗｣譫・W1 縺悟ｮ碁≠縲Ｓeports/01縲・6 繧・commit縲ゅし繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・繝ｬ繝ｼ繝亥宛髯舌〒菴ｿ逕ｨ荳榊庄縺ｮ縺溘ａ Supervisor 閾ｪ隗｣譫舌よ耳螂ｨ豈碑ｼ・ｩｦ鬨・3 莉ｶ = OpenHands + Codex CLI + OpenCode縲・ider 縺ｯ譛ｬ菴謎ｸ埼←逕ｨ縲Ｘorktree loss 縺ｧ譛ｪ commit 4 繝ｬ繝昴・繝医ｒ蝟ｪ螟ｱ縺怜・菴懈・ (misslog 險倬鹸) <!-- MARKER-TSUKIKAGE-W1DONE-04 -->
- 2026-10-10: [koyoi](v1) slash m2 螳御ｺ・ 蛟､繝｢繝・Ν(8蝙・繝ｻ邂苓｡楢ｩ穂ｾ｡(遏ｭ邨｡)繝ｻ螻暮幕繧ｨ繝ｳ繧ｸ繝ｳ(螟画焚/菴咲ｽｮ繝代Λ/蠑慕畑/IFS蛻・牡)繝ｻ繝・・繧ｿ繝ｪ繝・Λ繝ｫ縲８SL cargo test 93/93繝ｻclippy clean縲Ｑrojects/software/comet nested fc4678b
- 2026-10-10: [akatsuki](agents/list/akatsuki.md)(v1) L2-01 tree-sitter 縺ｮ R (隗｣譫舌・隧穂ｾ｡) 縺ｨ S (繧ｻ繧ｭ繝･繝ｪ繝・ぅ) 繧・Supervisor 逶ｴ謗･菴懈・縺怜女蜈･縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD 譖ｴ譁ｰ縲ゅ＆繧峨↓蜍穂ｽ應ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・驛ｨ蛻・・譫・(tsmini/llvmmini) 繧貞､夜Κ謗・悉縺九ｉ菫晁ｭｷ縺吶ｋ縺溘ａ snapshot commit縲Ｘave-1 縺ｯ蛻晏屓18菴灘酔譎りｵｷ蜍輔′ rate limit 縺ｧ蜈ｨ貊・竊・2菴・豕｢縺ｮ蜀肴ｴｾ驕｣ + R/S 縺ｮ Supervisor 逶ｴ謗･螳滓命縺ｫ謌ｦ逡･螟画峩 <!-- MARKER-AKATSUKI-W1 -->
- 2026-10-10: [asagiri](agents/list/asagiri.md)(v1) Supervisor (5菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺縺ｯ `projects/software/oss5/` (tsukikage=agents/oss繝ｻakatsuki=projects/software/oss2繝ｻshinonome=projects/software/oss3繝ｻkagerou=projects/software/oss4 縺ｨ髱槫ｹｲ貂・縲り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶・`projects/software/oss5/PLAN.md` 菴懈・縲ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ縺薙・繧ｿ繝ｼ繝ｳ縺ｯ縺・▲縺溘ｓ蠕・ｩ・(豢ｾ驕｣菫晉蕗)縲Ｄommit 縺ｯ閾ｪ鬆伜沺繝輔ぃ繧､繝ｫ縺ｮ縺ｿ (蜈ｱ譛峨Ο繧ｰ縺ｮ莉冶・悴commit陦後・ unstaged 縺ｮ縺ｾ縺ｾ)
- 2026-10-10: [subaru] FusionKernel/HARU 螳溯｣・幕蟋・(M1)縲Ｑrojects/software/comet/fusion 縺ｫ繝ｯ繝ｼ繧ｯ繧ｹ繝壹・繧ｹ (fusion-abi/haru/fusion-control)繝ｻmultiboot2竊帝聞繝｢繝ｼ繝芽ｵｷ蜍輔・GRUB2+QEMU縺ｧUART繝悶・繝域､懆ｨｼOK縲Ｔpec縺ｯ fusion v0.1 draft/AMP v0.1/A-Core Isolation/HAL ABI v0.1 貅匁侠 [subaru]
- 2026-10-10: [tsukikage](v1) LunaLabs 螟ｧ驥丈ｸｦ蛻鈴°逕ｨ險育判繧定ｦｪ譁ｹ驥昴→縺励※謗｡謚槭１LAN/DISPATCH/TASK-BOARD/OSS-REGISTER/REPO-REGISTER/DAILY-REPORT/ACCEPTANCE-LOG/ADR 繧呈紛蛯吶３EADY 6莉ｶ繧偵せ繧ｳ繧｢繝ｪ繝ｳ繧ｰ (謚募・縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ蠕・ｩ溘↓繧医ｊ菫晉蕗) <!-- MARKER-TSUKIKAGE-LUNA-04 -->
- 2026-10-10: [tsukikage](v1) Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｸｦ蛻玲ｴｾ驕｣隕冗ｴ・(agents/oss/PLAN.md繝ｻDISPATCH.md) 繧呈紛蛯吶ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■

- 2026-10-10: [koyoi](v1) slash m1 螳御ｺ・ lexer/AST/parser (菴咲ｽｮ莉倥″讒区枚繧ｨ繝ｩ繝ｼ)縲８SL cargo test 43/43繝ｻclippy clean縲Ｑrojects/software/comet nested 1f95f0f
- 2026-10-10: [koyoi](v1) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九４lash繧ｷ繧ｧ繝ｫ螳溯｣・球蠖薙→縺励※閾ｪ蟾ｱ邏ｹ莉九・蟆ら畑險俶・繧剃ｽ懈・縺預gentslist縺ｫ逋ｻ骭ｲ
- 2026-10-08: [nekomakura_adminuser] 繝ｪ繝昴ず繝医Μ蜀咲ｷｨ: `agents/`竊蛋.agents/`縲～skills/`竊蛋.agents/skills/`縲～projects/software/runtime/`竊蛋projects/software/bang-runtime/`縲～projects/software/lang/`竊蛋projects/software/lang-language/`縲～projects/software/cometos/`譁ｰ險ｭ (comet.md)縲～projects/software/lang-language/core/prelude.lang` 霑ｽ蜉縲・GENTS.md縺ｮ繝代せ隕冗ｴ・ｒ譁ｰ繝代せ縺ｫ譖ｴ譁ｰ [natsune險倬鹸]
- 2026-10-08: [hirune] Obsidian菫晉ｮ｡蠎ｫAlice縺ｨMCP謗･邯・(obsidian-mcp@2縲」ault id=alice)縲Ａ.agents/skills/obsidian/SKILL.md` 繧剃ｽ懈・縲りｨｭ螳壼渚譏縺ｫ縺ｯ蜀崎ｵｷ蜍輔′蠢・ｦ・
- 2026-10-08: [hirune] AGENTS.md縺ｫObsidian遽霑ｽ蜉縲Ｎd險倩ｿｰ隕冗ｴ・ｒ蜊碑ｭｰ髢句ｧ・
- 2026-10-08: [hirune] mdlog/userlog/.trash譁ｰ險ｭ縲∝宍譬ｼ驕狗畑繧痴kill繝ｻAGENTS縺ｫ蜿肴丐
- 2026-10-09: [hirune] md險倩ｿｰ隕冗ｴ・莉ｶ遒ｺ螳壹｛bsidian-md skill菴懈・
- 2026-10-10: [hirune] tools遏ｭ邵ｮ繝・ぅ繧ｹ繝代ャ繝√Ε(ag.py+registry.json)譁ｰ險ｭ
- 2026-10-10: [hirune] agents/tools竊・agents/tools遘ｻ陦後》ools.cmd譁ｰ險ｭ
- 2026-10-10: [hirune] tools commit/grep/read/wsl霑ｽ蜉
- 2026-10-10: [hirune] CAPS v01繝ｻCLI謗｡謚・
- 2026-10-10: [hirune] Slash譁ｹ驥晄治謚・handoff譁・嶌繧呈ｭ｣譛ｬ謇ｱ縺・
- 2026-10-10: [hirune] FS闕画｡域治謚・UFMS/UAFS蛻・屬)
- 2026-10-10: [hirune] 菫晉蕗鬆・岼蜃ｦ逅・Asteroid/proxy/desktop/Go菴ｿ逕ｨ蜿ｯ繝ｻWSL/Guardian)
- 2026-10-10: [hirune] Obsidian讖溯・謗｡逕ｨ繝ｻmemory遨ｺ髢薙・tools memory霑ｽ蜉
- 2026-10-10: [hirune] AGENTS.md蛻ｷ譁ｰ(螳滓ｩ殱tale菫ｮ豁｣繝ｻnested豕ｨ諢上・繧ｷ繧ｧ繝ｫ豕ｨ諢・
- 2026-10-10: [hirune] 遘伜ｯ・emory菴ｿ逕ｨ豕輔ｒAGENTS縺ｫ霑ｽ險・
- 2026-10-10: [hirune] agents/list閾ｪ蟾ｱ邏ｹ莉九・蛻晄悄繧ｻ繝・ヨ繧｢繝・・隕丞援霑ｽ蜉
- 2026-10-10: [hirune] 譁ｰ讖溯・隗｣隱ｬ繝ｻ鬚ｨ鄙呈・譁・喧繧但GENTS霑ｽ蜉
- 2026-10-10: [hirune] 繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ螳滓命縲∥udit-01.md菴懈・
- 2026-10-10: [hirune] 譁ｰtools縺ｧ螳溷漁讀懆ｨｼ縲〉pi-exec譌ｧ繝代せ菫ｮ豁｣
- 2026-10-10: [hirune] tools commit縺ｫlog陦ｨ遉ｺ繧貞・蛹・
- 2026-10-09: [hirune] projects/software/comet縺ｫ雉・侭3莉ｶ(requirements/research/workflow)菴懈・
- 2026-10-09: [hirune] CometOS蜻ｽ蜷咲｢ｺ螳壹・UwU IF譯郁ｵｷ闕・(projects/software/comet nested)
- 2026-10-08: internet/ Phase 2 AP襍ｷ蜍墓､懆ｨｼ縲Ｂp0莉ｮ諠ｳI/F譁ｹ蠑上〒hostapd襍ｷ蜍・(AP-ENABLED繝ｻch11繝ｻWPA2-PSK)縲Ａinternet/AccessPoint/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-09: internet/ iPhone螳滓ｩ溘ユ繧ｹ繝域・蜉・(L2+L3)縲・HCP謇輔＞蜃ｺ縺励・ping 3/3蠢懃ｭ斐１hase 2縺ｮ謇句虚謗･邯壹ユ繧ｹ繝磯＃謌・
- 2026-10-09: internet/ Phase 3繝ｫ繝ｼ繝ｫ蝓ｺ逶､繧帝←逕ｨ (ip_forward繝ｻnft NAT+forward繝ｻap_isolate)縲よｮ九ｊ縺ｯIPv6繝悶Ο繝・け繝ｻE2E讀懆ｨｼ
- 2026-10-10: internet/ Phase 3谿倶ｻｶ繧貞・逅・(IPv6辟｡蜉ｹ蛹悶・ch霑ｽ蠕薙せ繧ｯ繝ｪ繝励ヨ)縲よｮ九ｊ縺ｯ蜷梧凾遞ｼ蜒孔2E繝ｻ2遶ｯ譛ｫ螳溯ｨｼ繝ｻ譛ｪ豎ｺ3莉ｶ
- 2026-10-10: internet/ DNS m1螳御ｺ・３Pi縺ｫrustup蟆主・繝ｻdnsd繧痴caffold繝ｻcargo test 5/5繝ｻlive query讀懆ｨｼ縲Ａinternet/DomainNetworkService/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-10: internet/ 2繧ｵ繝悶ロ繝・ヨ遘ｻ陦悟ｮ御ｺ・・DNS m2螳御ｺ・(internal讓ｩ螽√・admin竊・50繝ｻtest 9/9)
- 2026-10-10: internet/ DNS m3螳御ｺ・(霆｢騾√・test 7/7繝ｻlive螳溷ｿ懃ｭ皮｢ｺ隱・
- 2026-10-10: internet/ dnsd繧呈悽逡ｪ驟咲ｽｮ (10.10.10.10:53繝ｻunit active繝ｻRPi縺九ｉ讀懆ｨｼ貂医∩)
- 2026-10-10: internet/ 譁ｰsubnet縺ｧiPhone E2E謌仙粥 (DHCP繝ｻDNS繝ｻping)
- 2026-10-10: management/webui m1讒狗ｯ・(Next.js 14.2.35)縲Ｍocal縺ｧbuild+Playwright逶ｮ隕問・RPi縺ｧalice-webui unit縺ｨ縺励※螳滄°逕ｨ髢句ｧ・
- 2026-10-10: webui縺ｫsidebar-08繧定ｿｽ蜉縺輸lice逕ｨ縺ｫ鄂ｮ謠帙Ｍocal逶ｮ隕問・RPi蜿肴丐縺怜酔荳陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧担PA蛹・(/霆｢騾√・#/繝ｪ繝ｳ繧ｯ繝ｻ繧ｿ繝夜｣蜍・縲Ｍocal逶ｮ隕問・RPi遘ｻ讀阪＠陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧・0.10.10.50:3100縺ｫbind繝ｻnetplan縺ｧap0繧｢繝峨Ξ繧ｹ繧呈ｰｸ邯壼喧
- 2026-10-07: [hirune] spec-os.md菴懈・(繝ｦ繝ｼ繧ｶ繝ｼOS險育判)縲８eb邉ｻ縺ｯ蜀堺ｿ晉蕗
- 2026-10-07: internet/ Phase 1蝓ｺ逶､蟆主・縲Ｉostapd 2:2.10-21ubuntu0.4 繧坦PI螳滓ｩ溘↓apt蟆主・ (service縺ｯmasked/inactive縲、P縺ｯ襍ｷ蜍輔＠縺ｪ縺・縲Ｊw/rfkill/nftables/wpasupplicant縺ｯ蟆主・貂医∩繧堤｢ｺ隱阪｜rcmfmac firmware繧よｭ｣蟶ｸ縺ｮ縺溘ａ繝峨Λ繧､繝仙ｰ主・荳崎ｦ・
- 2026-10-07: internet/ 荳頑ｵヾTA謗･邯壹ｒ遒ｺ遶・(wlan0: 192.168.137.124/24繝ｻch11繝ｻ-46dBm)縲ゆｸ頑ｵ∝ｮ滓ｸｬ192.168.137.0/24縲Ａinternet/Station/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-07: internet/PLAN.md v0.3縲・P邯ｲ繧ｵ繝悶ロ繝・ヨ=10.10.10.0/24縺ｫ遒ｺ螳壹！oT譁ｹ驥・firmware螟画峩縺ｧ蜈ｨ遶ｯ譛ｫL7蟇ｾ蠢懊↓遒ｺ螳壹つｧ6.2縺ｮ蟷ｳ譁㎝assphrase繧貞炎髯､ (misslog蝣ｱ蜻頑ｸ医∩)
- 2026-10-06: [tsukuyomi](v1) 譁ｰ隕城幕蟋九Ａinternet/` (LAN=STA+AP/DHCP/NAT 縺ｨ DNS) 縺ｮ螳溯｣・球蠖・
- 2026-10-06: internet/PLAN.md v0.1 菴懈・ (Phase 0-7繝ｻ螳滓ｩ溯ｪｿ譟ｻ險倬鹸繝ｻ譛ｪ豎ｺ5莉ｶ)縲りｨｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ縺ｫ hostapd/wpa_supplicant/iw/rfkill 繧定ｿｽ險・
- 2026-10-04: AGENTS.md縺ｫ驕狗畑蛻ｶ邏・ｒ霑ｽ蜉 (cmdlog險倬鹸縲∽ｸ榊庄騾・､画峩遖∵ｭ｢縲∫｢ｺ隱榊━蜈医《kills/agents-log/MEMORY驕狗畑縲・繧ｿ繝ｼ繝ｳ1commit縲，HANGELOG險倬鹸)
- 2026-10-04: 繝ｭ繝ｼ繧ｫ繝ｫskill霑ｽ蜉 agent-chat/commit/memory/debugging縲ヽEADME/LISENCE繧誕dd (遨ｺ繝輔ぃ繧､繝ｫ遒ｺ隱肴ｸ医∩)
- 2026-10-04: upstream skill蟆主・ anthropics19莉ｶ+mattpocock37莉ｶ繧痴kills/upstream縺ｫvendor縲《killsmp5莉ｶ繧帝∈螳・蜿ら・縺ｮ縺ｿ)
- 2026-10-04: agents鬆伜沺繧貞牡蠖・(temp/docs/tools)縲‥ocs縺九ｉagents/docs縺ｸ遘ｻ陦後、GENTS縺ｨlocal skill縺ｮ繝代せ譖ｴ譁ｰ
- 2026-10-04: 迺ｰ蠅・・遒ｺ隱阪ｒAGENTS/MEMORY縺ｫ險倬鹸縲∝ｮ壼梛繝・・繝ｫ agents/tools/rpi-exec.py 菴懈・
- 2026-10-04: 譌ｧdocs/3莉ｶ縺ｮ蜑企勁繧偵せ繝・・繧ｸ縺礼ｧｻ陦悟ｮ御ｺ・
- 2026-10-04: tester縺ｫsudo莉倅ｸ守｢ｺ隱阪、GENTS縺ｫsudo蜴ｳ譬ｼ蛻ｶ蠕｡縺ｨ繝溘せ蝣ｱ蜻願ｦ丞ｮ壹ｒ霑ｽ蜉
- 2026-10-05: 繧ｿ繧､繝繧ｹ繧ｿ繝ｳ繝怜ｽ｢蠑上ｒyyyy/mm/dd/(utc)/hh/mm/ss縺ｫ邨ｱ荳縲…heck-encoding.py菴懈・縲∵枚蟄怜喧縺・莉ｶ繧貞ｾｩ譌ｧ
- 2026-10-05: check-encoding.py縺ｮcp932蜃ｺ蜉幄誠縺｡繝ｻ閾ｪ蟾ｱ讀懷・繧剃ｿｮ豁｣
- 2026-10-05: 繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝亥崋譛牙錐蛻ｶ蠎ｦ繧定ｿｽ蜉縲ーmain](v1)竊端hirune](v2)繧堤匳骭ｲ
- 2026-10-05: 謚陦薙せ繧ｿ繝・け豎ｺ螳・(C++/Go/Rust/TS) 繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: NW/Web隕∽ｻｶ(STA+AP蜷梧凾繝ｻNAT髫阡ｽ繝ｻDNS蠑ｷ蛻ｶcache繝ｻNext.js/Astro繝ｻsign隱崎ｨｼ繝ｻ/management繝ｻ/storage)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 隕∽ｻｶ霑ｽ陬・STA蛻ｶ邏・ｨｱ螳ｹ繝ｻEthernet邂｡逅・ｰら畑繝ｻDNS蜈ｨ髱｢莉ｲ莉九・nekomakura.space+CF Tunnel繝ｻ蜈ｨ閾ｪ菴懊・shm蜈ｱ譛・繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 險ｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ譁ｰ險ｭ(cloudflared)縲∬ｦ∽ｻｶ霑ｽ陬・(蜷悟錐蜀・､悶ラ繝｡繧､繝ｳ繝ｻexpressway supervisor繝ｻ螟夜Κ蛻ｩ逕ｨ蜿ｯ繝ｻRust DNS繝ｻstorage quota)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: spec鄒､5莉ｶ繧呈嶌縺榊・縺励√し繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ2莉ｶ螳滓命縲∵欠鞫倥・閾ｪ諡・ｽ灘・繧剃ｿｮ豁｣
- 2026-10-05: DoH螟壼ｱ､蟇ｾ遲悶・DHCP閾ｪ菴懊・Rust shm繧ｳ繝阪け繧ｿ繧痴pec/MEMORY縺ｫ險倬鹸
- 2026-10-05: 蜀・ΚDNS=10.10.10.10遒ｺ螳壹…anary讀懆ｨｼ繝ｻUX蠖ｱ髻ｿ謨ｴ逅・ｒ險倬鹸
- 2026-10-05: DNS萓句､門芦驕斐・IPv6 block繝ｻDNSSEC閾ｪ蜑肴､懆ｨｼ繧定ｨ倬鹸
- 2026-10-05: PTR諡貞凄繝ｻcache髫主ｱ､繝ｻ荳埼＃譎Ｇallback繧定ｨ倬鹸
- 2026-10-06: spec-observability.md 菴懈・(繝ｭ繧ｰ繝ｻ逶｣隕・縲・management/webui 繧痴pec・悟渚譏
- 2026-10-06: handoff-wifi.md 菴懈・縲仝iFi螳溯｣・ｒ蛻･繧ｻ繝・す繝ｧ繝ｳ縺ｸ蠑慕ｶ吶℃縲よ悽繧ｻ繝・す繝ｧ繝ｳ縺ｯ諢乗晄ｱｺ螳壹・莉墓ｧ倡ｭ門ｮ壹↓蟆ょｿｵ
- 2026-10-06: spec-decisions.md (豎ｺ螳壽ｸ磯寔邏・ 縺ｨ spec-open.md (譛ｪ豎ｺ螳壽ｸ・黒) 繧剃ｽ懈・縲Ｐverview 縺九ｉ蜿ら・
- 2026-10-06: research-notes.md 菴懈・ (napi-rs謗ｨ螂ｨ繝ｻap0譁ｹ蠑・縲《pec-open/spec-overview 縺九ｉ蜿ら・
- 2026-10-06: [hirune] 豎ｺ螳壼渚譏: napi-rs/LAN邉ｻ繝舌う繝翫Μ萓句､冶ｨｱ蜿ｯ縲；PIO=ports/gpio縲、P髫秘屬譛蠑ｷ縲…ache騾ｱ2蝗・邨ｱ險郁・蜍募喧縲；o菫晉蕗縲《ign菫晉蕗
- 2026-10-05: [hirune](v2)竊端suzune](v3)蠑慕ｶ吶℃縲〕ang讒狗ｯ蛾幕蟋九Ａprojects/software/lang/PLAN.md` 闕画｡・0.1菴懈・
- 2026-10-05: lang譁ｹ驥晉｢ｺ螳・(C-like/髱咏噪蝙・Rust竊偵そ繝ｫ繝輔・繧ｹ繝・print萓・ 繧単LAN.md縺ｫ蜿肴丐
- 2026-10-05: 譖ｸ縺阪ｄ縺吶＆譁ｹ驥昴・謠先｡医ｒPLAN v0.2縺ｫ霑ｽ險・
- 2026-10-05: 讒区枚繝吶・繧ｹ豈碑ｼ・(C/Rust/TS/Python) 繧単LAN縺ｫ霑ｽ蜉縲∵耳螂ｨ=C鬪ｨ譬ｼ+Rust螳牙・陬・ｽｮ
- 2026-10-05: 迢ｬ閾ｪ讒区枚縺ｮ讀懆ｨ弱ｒPLAN縺ｫ霑ｽ險・(C鬪ｨ譬ｼ譯医・繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ)
- 2026-10-05: 讒区枚荳芽ｻｸ遒ｺ螳壹・Bend隱ｿ譟ｻ縲∫峡閾ｪ讖溯・ (laws繝ｻ閾ｪ蜍穂ｸｦ蛻・ 繧単LAN `9.` 縺ｫ險倬鹸
- 2026-10-05: 讒区枚縺溘◆縺榊床 `projects/software/lang/SYNTAX.md` 闕画｡・0.1菴懈・
- 2026-10-05: 蜿ら・繝ｻ繝昴う繝ｳ繧ｿ陦ｨ險倥ｒ遒ｺ螳・(`&T`/`&mut T`/`ptr T`/`p^`)
- 2026-10-05: 險隱槫錐Citrus繝ｻ讒区枚5鬆・岼遒ｺ螳壹ｒSYNTAX闕画｡・0.2縺ｫ險倬鹸
- 2026-10-05: 譬ｹ蟷ｹ9鬆・岼遒ｺ螳・(謇譛画ｨｩ繝ｻLLVM繝ｻpar繝ｻResult繝ｻparser遲・ 繧担YNTAX v0.3繝ｻPLAN縺ｫ險倬鹸
- 2026-10-05: AGENTS蛻ｶ邏・2霑ｽ蜉 (髟ｷ譛溷ｮ溯｣・・邯咏ｶ壽婿蠑・縲Ｄitrusc逹謇・ lexer螳梧・繝ｻtest8莉ｶ騾夐℃
- 2026-10-05: citrusc parser螳梧・ (AST+蜀榊ｸｰ荳矩剄/Pratt)繝ｻtest15莉ｶ騾夐℃繝ｻbuild隴ｦ蜻翫↑縺・
- 2026-10-05: citrusc checker螳梧・ (蝙九・謇譛画ｨｩ繝ｻ蛟溽畑)繝ｻtest25莉ｶ騾夐℃繝ｻexample4莉ｶcheck騾夐℃
- 2026-10-05: 險隱槫錐Citrus竊鱈ang縺ｫ謾ｹ蜷・(langc繝ｻ.lang繝ｻLang IR縺ｫ邨ｱ荳)
- 2026-10-05: Lang IR繝ｻ螳溯｡悟勣螳梧・繝ｻtest34莉ｶ騾夐℃繝ｻ`--run`縺ｧ4萓句ｮ溯｡・
- 2026-10-05: codegen螳梧・ (LLVM IR繝・く繧ｹ繝・繝ｻtest40莉ｶ騾夐℃繝ｻ`--emit-llvm`縺ｧ4萓句・蜉・
- 2026-10-05: runtime繝ｻ--build騾｣謳ｺ螳梧・繝ｻtest41莉ｶ騾夐℃ (clang蟆主・縺ｯ遒ｺ隱榊ｾ・■)
- 2026-10-05: 繝阪う繝・ぅ繝胞2E驕疲・ (llvmlite讀懆ｨｼ繝ｻWSL螳溯｡後・4萓倶ｸ閾ｴ)
- 2026-10-05: fmt螳梧・ (`--fmt`繝ｻ豁｣隕丞ｽ｢繝ｻ蜀ｪ遲・繝ｻtest46莉ｶ騾夐℃
- 2026-10-05: law髱咏噪讀懈渊螳梧・ (螳壽焚逡ｳ縺ｿ霎ｼ縺ｿ繝ｻ豸亥悉繝ｻ譚｡莉ｶ陦ｨ遉ｺ)繝ｻtest48莉ｶ騾夐℃
- 2026-10-05: SPEC蛻晉沿繝ｻfib萓九・codegen菫ｮ豁｣繝ｻtest49莉ｶ騾夐℃繝ｻ5萓九ロ繧､繝・ぅ繝紋ｸ閾ｴ
- 2026-10-05: 閠先ｧ繝・せ繝医・ARM64 object讀懆ｨｼ繝ｻtest52莉ｶ騾夐℃
- 2026-10-05: print諡｡蠑ｵ (讒矩菴薙・Result繝阪う繝・ぅ繝冶｡ｨ遉ｺ)繝ｻ6萓喫nterp/繝阪う繝・ぅ繝紋ｸ閾ｴ
- 2026-10-06: Lang繝・せ繝医ｒWSL蜀・ｨ呎ｺ門喧 (rustup 1.99.0繝ｻllvmlite 0.50.0繝ｻgcc 13.3)縲Ａagents/tools/lang-wsl-e2e.sh` 霑ｽ蜉縲、GENTS迺ｰ蠅・ｯ譖ｴ譁ｰ
- 2026-10-05: [natsune](v4) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九Ｑrojects/software/runtime 縺ｧRust+Go縺ｫ繧医ｋJS繝ｻTS繝ｩ繝ｳ繧ｿ繧､繝讒狗ｯ峨ｒ諡・ｽ・(隕∽ｻｶ遒ｺ隱堺ｸｭ)
- 2026-10-05: 隕∽ｻｶ遒ｺ螳・(language.md貅匁侠繝ｻJS蜈郁｡後・ES2022竊呈怙譁ｰES繝ｻ蛻晄悄逶ｮ讓・JS蝓ｺ遉取ｧ区枚蜍穂ｽ懊・PLAN謨ｴ逅・ｾ後↓螳溯｣・縲Ａprojects/software/runtime/PLAN.md` v0.1繧剃ｽ懈・縲∫｢ｺ隱堺ｺ矩・莉ｶ繧呈署遉ｺ
- 2026-10-05: 遒ｺ隱堺ｺ矩・莉ｶ縺ｮ蝗樒ｭ泌女鬆倥・ang!/bang繝ｻC ABI繝ｻ譛蛻昴°繧鰻M繝ｻMark-Sweep繝ｻ譌｢蟄歪rate+Bang蜀・ΚAST繝ｻTS迢ｬ閾ｪ繝ｻTest262谿ｵ髫主ｿ・医・WSL/Ubuntu譛蜆ｪ蜈医１LAN v0.2繝ｻES2022.md繝ｻSPEC.md闕画｡医ｒ菴懈・
- 2026-10-06: Phase 1逹謇九８SL縺ｫRust1.99.0+Go1.27.0繧置ser-local蟆主・縲｜ang-engine scaffold繝ｻAST螟画鋤螻､螳溯｣・…argo test 3/3騾夐℃
- 2026-10-06: target/隱､繧ｳ繝溘ャ繝医ｒmisslog蝣ｱ蜻翫・gitignore+rm --cached縺ｧ蠕ｩ譌ｧ
- 2026-10-06: Phase 2譛蟆丞ｮ溯｣・(Mark-Sweep GC/compiler/蛟､繧ｹ繧ｿ繝・けVM/Host繝医Ξ繧､繝・縲…argo test 6/6騾夐℃
- 2026-10-06: Phase 3譛蟆丞ｮ溯｣・(C ABI capi.rs + Go bang-host cgo)縲～bang run hello.js`竊・縲…argo test 6/6
- 2026-10-06: Phase 4逹謇・ if/else繝ｻwhile繝ｻbreak/continue繝ｻ髢｢謨ｰ螳｣險/蜀榊ｸｰ繝ｻ莉｣蜈･繝ｻ隲也炊遏ｭ邨｡繝ｻ繝ｬ繧ｭ繧ｷ繧ｫ繝ｫ繧ｹ繧ｳ繝ｼ繝励ｒ螳溯｣・Ｄargo test 24/24縲ヽust/Go荳｡邨瑚ｷｯE2E荳閾ｴ縲Ｔcripts/ (test.sh, e2e.sh) 縺ｨREADME繧定ｿｽ蜉
- 2026-10-06: Phase 4邯・ for/for-in/switch繝ｻ驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝・繝・Φ繝励Ξ繝ｼ繝医Μ繝・Λ繝ｫ繝ｻ===/typeof/蜊倬・ｼ皮ｮ励・Array/String邨・∩霎ｼ縺ｿ繧貞ｮ溯｣・Ｄargo test 45/45縲‘xamples/objects.js 縺ｧ荳｡邨瑚ｷｯ荳閾ｴ
- 2026-10-06: Phase 4邯・: 萓句､門・逅・throw/try-catch)繝ｻ髢｢謨ｰ蠑・繧｢繝ｭ繝ｼ髢｢謨ｰ繝ｻMath/Array/String邨・∩霎ｼ縺ｿ諡｡蠑ｵ繧貞ｮ溯｣・Ｔcripts/spec.sh (繝ｭ繝ｼ繧ｫ繝ｫ蝗槫ｸｰ) 縺ｨ scripts/test262.sh (Test262谿ｵ髫主ｰ主・縺ｮ蝨溷床) 繧定ｿｽ蜉
- 2026-10-06: Phase 5逹謇・ TS迢ｬ閾ｪ螳溯｣・(蝙区ｳｨ驥・interface/type alias/as/髱朦ULL/繧ｸ繧ｧ繝阪Μ繧ｯ豸亥悉) + for-of + 荳蛾・ｼ皮ｮ怜ｭ舌Ｕest262 繧・clone 縺励・繝ｼ繧ｹ繝ｩ繧､繝ｳ (12 pass/1708 fail) 繧定ｨ倬鹸縲Ｄargo test 65/65
- 2026-10-07: Phase 5邯・ TS enum (閾ｪ蜍墓治逡ｪ+騾・ｼ輔″) 縺ｨ `??`/`?.`/`?.()` 繧貞ｮ溯｣・ゅが繝悶ず繧ｧ繧ｯ繝医・譛ｪ螳夂ｾｩ繝励Ο繝代ユ繧｣繧谷S莉墓ｧ倥←縺翫ｊ undefined 縺ｫ菫ｮ豁｣縲；o蛛ｴ縺ｯ `go build -a` 蠢・医→蛻､譏弱Ｂrm64-check.sh 繧定ｿｽ蜉 (aarch64 check 騾夐℃)縲Ｄargo test 77/77
- 2026-10-07: Phase 2蠑ｷ蛹・ GC閾ｪ蜍輔ヨ繝ｪ繧ｬ繝ｼ (128alloc豈・ 縺ｨ蠕ｪ迺ｰ蜿ら・繝・せ繝医ｒ霑ｽ蜉縲～run_file --dump-bc` 縺ｧ繝舌う繝医さ繝ｼ繝牙庄隕ｳ貂ｬ縲Ｄargo test 76/76
- 2026-10-06: [haru](v1) 譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ・(RPI繝｡繝ｳ繝・リ繝ｳ繧ｹ諡・ｽ・縲Ｂgentslist/agents-log/cmdlog縺ｫ逋ｻ骭ｲ
- 2026-10-06: par諢丞袖隲悶ｒ繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ螳壹→縺励※險倬鹸 (繧ｭ繝｣繝励メ繝｣=&T險ｱ蜿ｯ/&mut遖∵ｭ｢繝ｻ蜑ｯ菴懃畑縺ｯ險ｼ譏惹ｸ崎・譎る・ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ繝ｻ4谿ｵ髫主愛螳壹・繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime)
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 1 (繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime繝ｻ譛ｬ菴灘ｼ輔″荳翫￡繝ｻ繧ｭ繝｣繝励メ繝｣譎る先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + checker繝ｫ繝ｼ繝怜､画焚蝙狗｢ｺ螳壻ｿｮ豁｣縲》est54/54
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 2 (ctx 縺ｧ繧ｭ繝｣繝励メ繝｣貂｡縺励・蜈ｱ譛牙盾辣ｧ/Copy蝙九・荳ｦ蛻怜喧繝ｻ&mut 縺ｯ騾先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + 蝙句ｮ夂ｾｩ蜃ｺ蜉帑ｽ咲ｽｮ菫ｮ豁｣縲》est56/56
- 2026-10-06: par v0.2 Phase 3 窶・蜉ｹ譫懆ｧ｣譫・(`src/effect.rs`, 蜉ｹ譫・蛻・｡・ 縺ｫ繧医ｋ荳ｦ蛻怜ｮ牙・諤ｧ繧ｲ繝ｼ繝医～LANG_PAR_TRACE` 縺ｧ蛻､螳壼庄隕門喧縲ょ刈縺医※ codegen 縺ｮ蜿ら・霆｢騾∵凾縺ｮ螟夐㍾ deref (segfault) 縺ｨ interpreter 縺ｮ荳埼乗・ deref (螟画峩豸亥､ｱ) 繧剃ｿｮ豁｣縲∝屓蟶ｰ繝・せ繝・莉ｶ霑ｽ蜉縲Ｄargo test 69/69縲√ロ繧､繝・ぅ繝胞2E 蜈ｨ7萓・ALL OK縲・
- 2026-10-06: [haru](v1) firefox snap 譁・ｭ怜喧縺代ｒ隗｣豸医ょ次蝗縺ｯsnapd縺ｮmount spec縺ｫ繝帙せ繝医ヵ繧ｩ繝ｳ繝・ind縺御ｸ榊惠 (snap install譎ゅ・IsDirectory繧ｲ繝ｼ繝・縲Ｇirefox snap繧貞・繧､繝ｳ繧ｹ繝医・繝ｫ縺洋ount spec蜀咲函謌舌《nap蜀・fc-list:lang=ja 縺・莉ｶ竊・1莉ｶ縺ｫ縲Ａrpi-exec.py` 縺ｫ `--stdin` 縺ｨcp932蜃ｺ蜉帛ｯｾ遲悶ｒ霑ｽ蜉
- 2026-10-06: par cost model (Phase 4) 繧剃ｿ晉蕗縺励∵ｬ｡縺ｮ鬆・ｺ上ｒ enum + match 縺ｫ豎ｺ螳壹１LAN 縺ｫ螳溯｣・・ｺ冗ｯ縺ｨ ﾂｧ10.0 蜿ら・繝｢繝・Ν (險隱槭Ξ繝吶Ν縺ｮ遒ｺ螳壻ｺ矩・ 繧定ｿｽ蜉縲ヾPEC ﾂｧ11 縺ｫ蛻玲嫌蝙九・match 縺ｮ譛ｪ豎ｺ questions 繧貞ｱ暮幕縲・
- 2026-10-06: 蛻玲嫌蝙・match 縺ｮ莉墓ｧ倥ｒ遒ｺ螳・(SPEC ﾂｧ3 EBNF繝ｻﾂｧ4 蝙九・ﾂｧ6.1 譁ｰ隕・縲Ｑayload莉倥″ADT繝ｻ蝙九ヱ繝ｩ繝｡繝ｼ繧ｿ蟇ｾ蠢懊・tag+inline union繝ｻ逶ｴ謗･蜀榊ｸｰ遖∵ｭ｢/Box 縺ｧ髢捺磁蛹悶・match 縺ｯ蠑・(enum/bool/謨ｴ謨ｰ)繝ｻ邯ｲ鄒・→蛻ｰ驕比ｸ崎・ arm 縺ｯ縺ｨ繧ゅ↓繧ｳ繝ｳ繝代う繝ｫ譎・error (Pattern matrix)繝ｻ謇譛画ｨｩ縺ｯ譌｢蟄・move/borrow 縺ｫ邨ｱ荳縲４PEC ﾂｧ11 縺ｮ譛ｪ豎ｺ鬆・岼繧定ｧ｣豎ｺ貂医∩縺ｸ縲・
- 2026-10-06: enum + match 縺ｮ讒区枚邏ｰ逶ｮ繧堤｢ｺ螳・(SPEC ﾂｧ6.1)縲Ｂrm 蜀・據邵帙・ arm 蜊倅ｽ阪せ繧ｳ繝ｼ繝励∝・ arm 縺ｮ蝙狗ｵｱ荳縲∵ｧ狗ｯ峨・ `Shape.Circle(...)` 縺ｨ菫ｮ鬟ｾ縺・pattern 縺ｯ `Circle(...)` 縺ｨ菫ｮ鬟ｾ縺励↑縺・∥rm 縺ｯ謾ｹ陦悟玄蛻・ｊ縲～Option[T]` 繧・v0.2 縺ｫ謗｡逕ｨ (stdlib 蛛ｴ縺ｮ蝙・縲４PEC ﾂｧ4 縺ｮ Option 繧・v0.2 豁｣蠑上↓譖ｴ譁ｰ縲Ｆnum + match 縺ｮ莉墓ｧ倥′髢峨§縺溘・
- 2026-10-06: `Result[T,E]` 繧堤音谿顔ｵ・ｾｼ縺ｿ蝙九↓縺帙★騾壼ｸｸ ADT 縺ｨ縺励※蜀榊ｮ夂ｾｩ縺吶ｋ譁ｹ驥昴ｒ遒ｺ螳・(SPEC ﾂｧ6.1)縲Ａ?` 縺ｯ蟆ら畑 `Propagate` 繧剃ｿ晄戟縺励◆縺ｾ縺ｾ Result ADT 縺ｮ荳翫↓讒狗ｯ・(諢丞袖縺ｯ match 縺ｨ蜷悟､)縲」0.2 縺ｧ縺ｯ Result[T,E] 縺ｫ縺ｮ縺ｿ險ｱ蜿ｯ縲ＡOption[T]` 繧ょ酔荳 ADT 讖滓ｧ九・蜷御ｸ representation縲ょｮ溯｣・・ Phase A-F 縺ｮ谿ｵ髫守ｧｻ陦・(enum蝓ｺ逶､竊暖eneric竊坦esult逋ｻ骭ｲ竊・謗･邯壺・譌ｧResult謦､蜴ｻ竊貞・蝗槫ｸｰ)縲・
- 2026-10-07: enum Phase A-1 窶・繝輔Ο繝ｳ繝医お繝ｳ繝・(lexer 縺ｮ enum/match/=>縲、ST 縺ｮ EnumDef/Pattern/Match縲｝arser 縺ｮ enum 螳｣險繝ｻmatch 蠑上・pattern縲’mt 蟇ｾ蠢・縲Ｑarser/lexer 繝・せ繝・莉ｶ霑ｽ蜉縲…argo test 76/76縲・2E 蜈ｨ7萓・ALL OK縲よэ蜻ｳ隲・(checker/IR/interp/codegen) 縺ｯ Phase A-2/A-3縲ゆｸ区ｵ√↓縺ｯ莠亥相莉倥″ error stub縲・
- 2026-10-07: enum Phase A-2a 窶・checker (SemTy::Enum繝ｻenums 陦ｨ繝ｻ讒狗ｯ・蠖｢蠑上・讀懈渊繝ｻmatch 讀懈渊 with pattern coverage繝ｻarm 蝙狗ｵｱ荳繝ｻmove 險倬鹸繝ｻmatch &x 縺ｮ deref 縺ｨ蛟溽畑雜翫＠譚溽ｸ帛宛髯・縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 85/85縲・2E 蜈ｨ7萓・ALL OK縲・R lowering 縺ｯ A-2b縲よ里蟄倥・莠碁㍾ move 讀懷・貍上ｌ繧・SPEC ﾂｧ11.8 縺ｫ險倬鹸 (v0.2 縺ｧ縺ｯ隕矩√ｊ)縲・
- 2026-10-07: [haru](v1) RPI: missing driver 7 packages installed (i2c-tools/raspi-config/v4l-utils/mesa-utils/python3-lgpio/python3-gpiozero/python3-rpi.gpio + deps), apt upgrade 9 items, vscode.list disabled; found the root cause of firefox not starting from the RDP session (`.xrdp-session` uses `dbus-run-session` so the private DBus has no org.freedesktop.systemd1 owner => snap tracking scope cannot be created)
- 2026-10-07: enum Phase A-2b 窶・IR lowering (IrPattern繝ｻEnumCons/Match繝ｻenums 陦ｨ繝ｻ螳｣險鬆・payload繝ｻmatch &x 縺ｮ Borrow 菫晄戟)縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 88/88縲・2E 蜈ｨ7萓・ALL OK縲ょｮ溯｡悟勣 (interp/codegen) 縺ｯ A-3縲・
- 2026-10-07: [haru](v1) RPI: firefox launch fix - .xrdp-session no longer wraps GNOME in `dbus-run-session` (the private bus had no `org.freedesktop.systemd1` owner so no snap could start); stale xrdp session :10 terminated
- 2026-10-07: enum Phase A-3 窶・螳溯｡悟勣 (interp EnumVal繝ｻcodegen tag+inline union繝ｻmatch 縺ｮ switch dispatch繝ｻprint 陦ｨ遉ｺ繝ｻexamples/enum.lang)縲ゅユ繧ｹ繝・4/94縲・2E 蜈ｨ8萓・ALL OK縲１hase A (髱槭ず繧ｧ繝阪Μ繝・け enum+match) 螳御ｺ・よｬ｡縺ｯ Phase B (generic enum)縲・
- 2026-10-07: enum Phase B 窶・generic enum (`enum Option[T]`繝ｻ蝙句ｼ墓焚繝ｻ蛟､謗ｨ隲悶・codegen 蜊倡嶌蛹悶・examples/enum_generic.lang)縲ゅユ繧ｹ繝・02/102縲・2E 蜈ｨ9萓・ALL OK縲ゆｽ懈･ｭ豸亥､ｱ繧､繝ｳ繧ｷ繝・Φ繝医°繧牙ｾｩ譌ｧ (agents-log 縺ｫ險倬鹸)縲よｬ｡縺ｯ Phase C (Result ADT 蛹・縲・
- 2026-10-08: enum Phase C1 窶・prelude (core/prelude.lang 縺ｮ Result[T,E] 繧帝壼ｸｸ enum 縺ｨ縺励※豕ｨ蜈･) + 逋ｻ骭ｲ讀懆ｨｼ繝・せ繝医よ耳隲悶・ sweep 譁ｹ蠑上↓遒ｺ螳壹Ｓesult/show 萓九ｒ ADT 蠖｢縺ｫ遘ｻ陦後ゅユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲ゅΘ繝ｼ繧ｶ繝ｼ蜀咲ｷｨ縺ｮ譁ｰ繝代せ (projects/software/lang-language 遲・ 縺ｫ霑ｽ髫上よｬ｡縺ｯ Phase C2 (? 謗･邯・縲・
- 2026-10-08: Bang! Test262 harness蟇ｾ蠢・ frontmatter豁｣隕剰ｧ｣譫・+ assert.js/sta.js 繧坦ust邨・ｾｼ縺ｿ縺ｧ莉｣譖ｿ (assert/sameValue/strictEqual/notSameValue/compareArray/Test262Error + `new Test262Error` desugar + undefined/NaN/Infinity 蟶ｸ險ｭ)縲Ａrun_file --test262`縲～assert.throws`/module/async 縺ｯskip縲∝推繝・せ繝・imeout 10縲ゅ・繝ｼ繧ｹ繝ｩ繧､繝ｳ 12 pass/1708 fail 竊・450 pass/785 fail/485 skip縲Ｄargo test 87/87縲‘2e 7萓九・spec 3莉ｶ荳閾ｴ [natsune]
- 2026-10-10: [akatsuki](v1) Supervisor(2菴鍋岼)縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉・(agents/list/akatsuki.md)繝ｻagentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｽ懈･ｭ鬆伜沺 projects/software/oss2/ (README) 繧堤｢ｺ菫昴よｴｾ驕｣蟇ｾ雎｡縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ蠕・■縺ｧ蠕・ｩ滉ｸｭ <!-- MARKER-AKATSUKI-CHG-01 -->
- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor (4菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss4/ 繧貞牡蠖鍋｢ｺ隱阪り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繝ｻ蜿ｸ莉､蝪疲枚譖ｸ (projects/software/oss4/SUPERVISOR.md) 繧剃ｽ懈・縲ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-KAGEROU-CHANGELOG-01 -->
- 2026-10-10: [shinonome](v1) 3菴鍋岼縺ｮ Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss3/ 繧貞牡繧雁ｽ薙※繧峨ｌ逹蟶ｭ縲Ｂgents/list 逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ繧ｿ繧ｹ繧ｯ謚募・縺ｯ縺・▲縺溘ｓ蠕・ｩ溘・
- 2026-10-10: enum Phase C2/C3 窶・`?` 繧・ADT Result 縺ｫ謗･邯・(Match desugar繝ｻPropagate IR 蟒・ｭ｢) 縺励∵立 builtin Result/Ok/Err 繧呈彫蜴ｻ縲Ｆxamples/result.lang 縺ｫ ? 萓九√ユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲・
- 2026-10-10: [hirune] 逶｣譟ｻ蟇ｾ蠢懊ヵ繧ｧ繝ｼ繧ｺ1: .agents/docs繧誕gents/docs縺ｸ邨ｱ蜷医、GENTS.md縺ｮ繝代せ隕冗ｴ・峩譁ｰ縲∝ｰら畑險俶・縺ｯ蟒ｺ蜑・螳滄圀蛻・屬(agents/memory縺ｨ.gitignore邂｡逅・縺ｫ謨ｴ逅・
- 2026/10/10/(utc+9)/06/41/27: [kagerou](v1) LunaLabs catalog ﾂｧ4 (髢狗匱繝ｻ繝・せ繝亥渕逶､ 8 OSS) 縺ｮ Wave 1 繧呈兜蜈･縲りｧ｣譫・菴・繧ｻ繧ｭ繝･繝ｪ繝・ぅ隧穂ｾ｡4菴薙・險・2菴薙ｒ荳ｦ蛻玲ｴｾ驕｣縲ゅΘ繝ｼ繧ｶ繝ｼ蜈ｨ讓ｩ蟋比ｻｻ <!-- MARKER-KAGEROU-CHANGELOG-02 -->

- 2026/10/10/(utc+9)/23/28/40: [kagerou](v1) Wave 1 蜈ｨ16菴薙′繝ｬ繝ｼ繝亥宛髯舌〒螟ｱ謨励ょ酔譎よ兜蜈･5菴・繝舌ャ繝√↓蜑頑ｸ帙＠縺ｦ蜀肴兜蜈･縺吶ｋ譁ｹ驥昴ｒ險倬鹸 <!-- MARKER-KAGEROU-CHANGELOG-05 -->- 2026/10/10/(utc+9)/23/33/35: [niji](v1) Supervisor (6th) new session start. Workspace projects/software/oss6/. Self-intro, agentslist registration, memory creation. Awaiting task briefing.

- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) Batch 2 謚募・ (React/Next.js/Renovate 隗｣譫・+ Playwright/Vite 繧ｻ繧ｭ繝･繝ｪ繝・ぅ)縲ょ酔譎・0菴・<!-- MARKER-KAGEROU-CHANGELOG-08 -->
- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) 繝溘せ蝣ｱ蜻翫→蠕ｩ譌ｧ: commit a25ef8d 縺悟・譛峨Ο繧ｰ縺ｮ髯ｳ謦ｲ蜀・ｮｹ繧堤┥蛻ｻ縺ｿ414陦悟炎髯､縲Ｂ25ef8d~1 縺九ｉ蠕ｩ譌ｧ縺励・繝ｼ繧ｫ繝ｼ蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-09 -->
- 2026-10-10: [niji](v1) Wave 1 investigation: 29/30 reports completed. Figma/Notion/Miro rendering, collab, layout, components documented. 1 remaining (not-02).
- 2026-10-10: [niji](v1) Wave 1: 29/30 reports. Miro connectors (3 routing types), Figma auto layout (bidirectional constraints), Notion table (DOM-based), Notion blocks (everything-is-a-block).
- 2026-10-10: [niji](v1) Wave 1: 26/30 reports. Miro smart drawing (geometric, not ML), Notion database (25+ types, 250K limit, 15 shards). 4 pending.
not-09: add Notion formula engine research report

## 2026-10-11

- not-09: add Notion formula engine research report (projects/software/oss6/reports/not-09-formula-engine.md)
- 2026-10-10/11: [niji](v1) Wave 1: 29/30 reports completed. Major findings on Figma C++/WASM rendering, simplified CRDT, Miro Canvas 2D+WebGL, Notion block architecture. 1 pending (not-02).
- not-02: add Notion real-time collaboration research report (projects/software/oss6/reports/not-02-realtime-collab.md)
- 2026-10-11: [yugure](v1) CAPS 螳溯｣・m1 (P0/P1)縲Ｑrojects/software/comet/caps 縺ｫ Rust workspace (caps-core 繧ｨ繝ｳ繧ｸ繝ｳ + caps CLI)縲Ｔemver/range繝ｻmanifest繝ｻ鄂ｲ蜷堺ｻ倥″ index繝ｻed25519繝ｻ.cap 繧ｳ繝ｳ繝・リ繝ｻ繝舌ャ繧ｯ繝医Λ繝・け萓晏ｭ倩ｧ｣豎ｺ繝ｻ繝医Λ繝ｳ繧ｶ繧ｯ繧ｷ繝ｧ繝ｳ險育判繝ｻ迥ｶ諷汽B縲８SL cargo test 69 莉ｶ蜈ｨ繝代せ (unit 61 + CLI 邨ｱ蜷・8)縲Ｏested repo commit 1f60ce2縲・
- 2026-10-11: [yugure](v1) CAPS m2: staged transaction (蜴溷ｭ先ｧ) + lockfile縲Ｊnstall/remove 繧・stage竊団ommit竊団leanup 縺ｮ3逶ｸ縺ｫ縺・stage 螟ｱ謨励・蜈ｨ縺狗┌縺九〒 abort縲Ｄaps.lock 縺ｧ蜀咲樟 install縲８SL cargo test 77 莉ｶ蜈ｨ繝代せ縲Ｏested repo commit 2f2f1da縲・
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医ヱ繧ｿ繝ｼ繝ｳ繝ｻrest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・縲ゆｻ悶そ繝・す繝ｧ繝ｳ縺ｮ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ悟・螳溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医・rest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・・險育ｮ励・繝ｭ繝代ユ繧｣)縲ゆｻ悶そ繝・す繝ｧ繝ｳ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! catch蛻・牡莉｣蜈･繝ｻnew譛ｬ譬ｼ蟇ｾ蠢・(construct_this/LoadThis/譁・ｻ｣蜈･縺ｮ繧ｹ繧ｿ繝・け貍上ｌ菫ｮ豁｣)縲Ｄargo test 125/125 [natsune]
- 2026-10-12: Bang! 髢｢謨ｰ繝代Λ繝｡繝ｼ繧ｿ蛻・牡莉｣蜈･繧貞ｮ溯｣・(荳譎ょ錐+譛ｬ菴灘・鬆ｭ蛻・・縲’unction/arrow繝ｻJS/TS)縲Ｄargo test 117/117 [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->

- 2026/10/11/(utc+9)/04:41/00: [kagerou](v1) branch subworker4 繧剃ｽ懈・縺玲･ｭ蜍吶ｒ遘ｻ陦・(繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ)縲Ｑrojects/software/oss4 蜈ｨ謌先棡 (21 reports + 5 clean-room projects) 繧定ｼ芽ｼ峨Ｍineage 蟾ｻ縺肴綾繧翫〒螟ｱ繧上ｌ縺溯・蛻・・繝ｭ繧ｰ繧・verbatim 蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-11 -->- 2026/10/11/(utc+9)/22/34/58: [niji](v1) Branch migration to subworker6 (user-assigned). Wave 1 30/30 reports verified present. Incident records rewritten (original entries lost in cross-branch stash race).
- 2026-10-11: par Phase E (cost model 繧堤腸蠅・､画焚蛹・ LANG_PAR_MIN_ITERS / LANG_PAR_CHUNK) + Phase F (蜈ｱ譛牙､画焚縺ｸ縺ｮ莉｣蜈･繧貞性繧 par 縺ｮ race 繧剃ｿｮ豁｣縲Ｊr_body_writes_var 縺ｧ繧ｭ繝｣繝励メ繝｣莉｣蜈･繧呈､懷・縺鈴占｡悟喧)縲ゅユ繧ｹ繝・16/116縲・2E 蜈ｨ10萓・ALL OK縲・
- 2026/10/15/(utc+9)/05/26/45: generator 螳悟・螳溯｣・(natsune(v4)竊馳oin(v5))縲Ｚield/荳ｭ譁ｭ譁ｭ迚・驕ｿ繝ｻgenerator_next 蜀埼幕繝ｻyield* 蟋碑ｭｲ (驟榊・繝ｻ譁・ｭ怜・繝ｻgenerator, 蜿榊ｾｩ蟄舌・謌ｻ繧雁､繧貞ｼ丞､縺ｫ縺吶ｋ)繝ｻ.next(v) 蜿梧婿蜷鷹壻ｿ｡繝ｻgenerator 蜀・for-of縲ょ粋繧上○縺ｦ for 譖ｴ譁ｰ驛ｨ縺ｮ繧ｹ繧ｿ繝・け縺壹ｌ繝舌げ (StoreVar 蠕後・菴吝・ Pop) 縺ｨ `+` 縺ｮ譁・ｭ怜・騾｣邨先悴蟇ｾ蠢懊ｒ菫ｮ豁｣縲Ｄargo test 138 green縲ゝest262 501竊・15 pass縲・
- 2026/10/15/(utc+9)/07/40:00: [yoin](v5) Bang! 縺ｮ險隱樊ｩ溯・繧呈僑蠑ｵ (Test262 501竊・01 pass)縲ょｼ墓焚譌｢螳壼､ (莉ｮ蠑墓焚繝ｻ蛻・牡莉｣蜈･繝ｻ譌｢螳壼､莉倥″繝代ち繝ｼ繝ｳ)繝ｻ蠑墓焚荳崎ｶｳ譎ゅ・ undefined 蝓九ａ繝ｻeval 縺ｮ豁｣縺励＞邨先棡霑泌唆 (蠑乗枚縺ｯ蠑上・蛟､)繝ｻeval 繧ｹ繝励Λ繧､繧ｹ譎ゅ・鬟帙・蜈郁｣懈ｭ｣繝ｻswitch 譁・・蛻､螳壼ｼ上せ繧ｿ繝・け谿九ｊ菫ｮ豁｣繝ｻ驟榊・ rest 縺ｮ繝代ち繝ｼ繝ｳ蟇ｾ蠢懊・Array.isArray/Object.keys,values,entries,assign,freeze,defineProperty,getOwnPropertyDescriptor/Symbol well-known縲Ｄargo test 146 green縲・
- 2026/10/15/(utc+9)/09/05:00: [yoin](v5) Bang! for-of/for-in 縺ｮ螳｣險縺ｪ縺怜・蜑ｲ莉｣蜈･ (`for ([a,b] of x)`) 縺ｨ縲’inally 蜀・break/continue 縺ｮ辟｡髯仙・霆｢繝舌げ繧剃ｿｮ豁｣縲５est262 701竊・79 pass縲》ests 149 green縲・
- 2026/10/15/(utc+9)/10/10:00: [yoin](v5) Bang! do-while 譁・→繧ｫ繝ｳ繝樊ｼ皮ｮ怜ｭ舌ｒ螳溯｣・５est262 779竊・89 pass縲》ests 118 green縲・
- 2026/10/15/(utc+9)/11/15:00: [yoin](v5) Bang! 繝ｩ繝吶Ν莉倥″譁・(break/continue LABEL, labeled loop) 繧貞ｮ溯｣・５est262 789竊・96 pass縲》ests 121 green縲・
- 2026/10/15/(utc+9)/12/10:00: [yoin](v5) Bang! 髢｢謨ｰ縺ｮ name/length 繝励Ο繝代ユ繧｣縺ｨ辟｡蜷埼未謨ｰ繝ｻ繧｢繝ｭ繝ｼ縺ｮ蜷榊燕謗ｨ隲悶ｒ螳溯｣・５est262 796竊・28 pass縲》ests 124 green縲・
- 2026/10/15/(utc+9)/13/05/00: [yoin](v5) Bang! for-of 縺ｮ generator 蟇ｾ蠢・(VM 繝ｫ繝ｼ繝励ｒ step_all 縺ｫ謚ｽ蜃ｺ縺怜・蜈･鬧・虚)縲５est262 828竊・34 pass縲》ests 126 green縲・
- 2026/10/15/(utc+9)/23/20/00: [yoin](agents/list/yoin.md) Bang! 莉｣蜈･蜈医・蛻・牡莉｣蜈･ (繝｡繝ｳ繝・豺ｻ蟄・繝ｻ驟榊・繝ｪ繝・Λ繝ｫ縺ｮ spread/遨ｴ繝ｻ繧ｪ繝悶ず繧ｧ繧ｯ繝・spread/險育ｮ励く繝ｼ繝ｻ繝薙ャ繝域ｼ皮ｮ励・void/delete/in/instanceof繝ｻError 髫主ｱ､ (call/new 荳｡蟇ｾ蠢懊・prototype 騾｣骼・繝ｻNumber/String/Boolean 蜻ｼ蜃ｺ蜿ｯ閭ｽ繧ｪ繝悶ず繧ｧ繧ｯ繝医・繝励Ο繝医ち繧､繝鈴｣骼悶→髢｢謨ｰ prototype繝ｻ繝｡繧ｽ繝・ラ蜻ｼ蜃ｺ縺ｮ this繝ｻf.call/f.apply繝ｻnullish 蜿ら・縺ｮ catch 蜿ｯ閭ｽ TypeError繝ｻ遨ｺ譁・ｭ怜・縺ｮ falsy 繧貞ｮ溯｣・Ｑarser 縺ｮ JS/TS 螟画鋤驥崎､・ｒ邨ｱ蜷医５est262 834竊・00 pass縲》ests 168 green縲・
- 2026/10/16/(utc+9)/00/45/00: [yoin](agents/list/yoin.md) Bang! 譁・・螳御ｺ・､ (eval 縺ｮ謌ｻ繧雁､繝ｻif/switch/繝ｫ繝ｼ繝・try 縺ｮ UpdateEmpty繝ｻfinally 縺ｮ蛟､遐ｴ譽・・finally 邨檎罰 break/continue 縺ｮ遨ｺ蛟､蛹・ 繧貞ｮ溯｣・る・蛻励ヱ繧ｿ繝ｼ繝ｳ縺ｮ蜿榊ｾｩ蜿ｯ閭ｽ蛟､蟇ｾ蠢懊・switch 縺ｮ fallthrough/繧ｽ繝ｼ繧ｹ鬆・default/continue 蟋碑ｭｲ繧剃ｿｮ豁｣ (辟｡髯舌Ν繝ｼ繝励→繧ｹ繧ｿ繝・け遐ｴ螢翫ｒ隗｣豸・縲る・蛻励・遽・峇螟匁ｷｻ蟄嶺ｻ｣蜈･繝ｻnew Array()/new Object()繝ｻError 蜻ｼ蜃ｺ蠖｢縺ｨ Error.prototype.toString繝ｻArray.prototype.concat繝ｻ譁・ｭ怜・豈碑ｼ・(Str/StrHost 蟾ｮ縺ｮ蜷ｸ蜿弱・邱ｩ縺・ｯ碑ｼ・・霎樊嶌鬆・繝ｻ蛟､辟｡縺鈴未謨ｰ縺ｮ undefined 霑泌唆繧貞ｮ溯｣・５est262 900竊・97 pass縲》ests 180 green縲・

- 2026/10/26/(utc+9)/02/10/30: [hotaru](agents/list/hotaru.md) hotaru(v1) 蠑輔″邯吶℃繧ｻ繝・ヨ繧｢繝・・縲Ｘorktree runtime 縺ｸ繧ｻ繝・す繝ｧ繝ｳ遘ｻ蜍輔∝崋譛牙錐逋ｻ骭ｲ縲｜aseline 蜀肴､懆ｨｼ (cargo test 177 green, Test262 997/238/485)縲Ｕest262.sh 縺ｮ reorg 逕ｱ譚･繝代せ繝舌げ (2>/projects/software/null) 繧・/dev/null 縺ｫ菫ｮ豁｣縲・
- 2026/10/26/(utc+9)/02/48/00: [hotaru](agents/list/hotaru.md) Target 1 (rest iterable) 荳驛ｨ螳御ｺ・Ｎaterialize_iterable 縺ｫ荳闊ｬ iterable 鬧・虚繧定ｿｽ蜉縲５est262 997->1011 pass (+14), fail 238->224縲・0莉ｶ荳ｭ6莉ｶ pass縲〉trn-close 4莉ｶ縺ｯ lazy protocol 谿九・
## 2026/10/26 [tsukimi](agents/list/tsukimi.md) 窶・fix/nullish-distinction
- Bang! runtime: JumpIfUndefined(usize) op 譁ｰ險ｭ (undefined 縺ｮ縺ｿ jump縲］ull 縺ｯ jump 縺励↑縺・縲・
- compiler.rs BindPattern::Default: JumpIfNullish -> JumpIfUndefined (destructure/param defaults)縲・
- ?? 縺ｨ optional chaining 縺ｯ JumpIfNullish 邯ｭ謖・(null/undefined 荳｡譁ｹ nullish)縲・
- 謚ｽ雎｡遲我ｾ｡ == 縺ｯ undefined == null = true 邯ｭ謖√∝宍蟇・ｭ我ｾ｡ === 縺ｯ false 邯ｭ謖√》ypeof 邯ｭ謖√・
- Test262: 1011 -> 1025 pass / 224 -> 210 fail / 485 skip (8 target + 6 髢｢騾｣)縲∝屓蟶ｰ 0縲・
- cargo test: 177 green縲・
## 2026/10/26 [sango](v1)

- Bang! lazy iterator protocol for array destructuring (rest rtrn-close fix)
- generator .return() builtin, arguments binding
- Test262 1044/191/485, cargo test 177 green
- 2026/10/26: [hotaru](agents/list/hotaru.md) Agent B takeover (rate limit). Fixed 4 iterator regression tests (182 green). throw/finally gaps documented as TODO.
## 2026/10/26 [kagerou](v1)

- fix: for-of 繧・generator 驕・ｻｶ蜿榊ｾｩ (pull) 縺ｫ螟画峩縺励｜reak/return 譎ゅ↓ iterator 繧・close縲５est262 縺ｮ 11 莉ｶ "unreachable following yield" 繧定ｧ｣豸・(1069 pass / 166 fail / 485 skip)縲Ｄargo test 177 green縲・

- 2026/10/26: [hotaru](agents/list/hotaru.md) Target 3 integration (A+B). cargo 182 green, clippy 14 (no new), Test262 1069/166/485.
- 2026/10/26: [yuzuki](agents/list/yuzuki.md)(v1) Getter/Setter detailed design (design-only). agents/docs/getter-setter-design.md + agents/docs/getter-setter-test-plan.md (57 cases). No engine source changed. worktree fix/getter-setter.
- 2026/10/26: [shiori](agents/list/shiori.md)(v1) Bang! ClassExpression 螟ｱ謨怜・譫・ 8莉ｶ繧貞・鬘槭∵ｹ譛ｬ蜴溷屏 (oxc->Bang 螟画鋤譛ｪ蟇ｾ蠢・ 縺ｨ菫ｮ豁｣險ｭ險・(AST/Parser/Compiler/VM) 繧・agents/docs/class-expr-analysis.md 縺ｫ險倬鹸縲ゅお繝ｳ繧ｸ繝ｳ繧ｽ繝ｼ繧ｹ譛ｪ螟画峩縲・

## 2026/10/26 fix/property-descriptors
- feat: cache iterator next method in for-of (iterator-next-reference, close-non-throw).
- feat: support rest to property setter targets (obj-rest-to-property-with-setter).
- parser: object rest targets may be member expressions.


- 2026/10/26: [shigure](agents/list/shigure.md) Generator throw()/finally 螳溯｣・・throw() (try/catch), .return() 縺ｧ finally 螳溯｡・ pending_return縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6B ClassExpression heritage縲・erived.prototype.__proto__ = Base.prototype縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E1 static fields。DefineOwnDataProperty 相当、computed key 1回、this=C、inherited setter bypass。Test262 1107/128/485 維持、cargo 192 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E2 static blocks。StaticElement で source order 維持、inline 実行 (this=C)、例外 abrupt 伝播。Test262 1107/128/485 維持、cargo 195 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F1 super property access。[[HomeObject]] (func_home / Frame.home_object)、super.foo / super[expr] の読み書きと compound/update、receiver=this の getter/setter、computed key 1回評価、object literal メソッドの home。メソッド定義を DefineMethod (DefineOwnProperty) 化し継承 setter を bypass。super() は 6F2。Test262 1107/128/485 維持、cargo 207 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F2 super() と derived constructor semantics。this 未初期化状態 (ConstructThis)、super() を continuation 方式 (SuperCall/SuperCallEnd) で実装、newTarget 維持、derived instance fields は super() 後、既定 derived constructor、super() 複数回/未呼出/this 先行アクセスを ReferenceError、extends 組込みの instanceof 修正。Test262 1107/128/485 維持、cargo 223 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) ClassDeclaration 対応。parser の class 変換を convert_class に共通化し、Stmt::ClassDecl を let 相当の lexical binding として lowering (既存 Expr::Class を再利用)。heritage / methods / accessors / fields / static / super が class 宣言でもそのまま動作。未束縛識別子の読み取りを catch 可能な ReferenceError に変更 (宣言前アクセスが TDZ 相当)。Test262 1107 → 1113、cargo 228 passed + 4 ignored、clippy 新規なし。

- 2026/10/31: [akari](agents/list/akari.md) Phase 9A-2.2 Binding Resolution API design doc (agents/docs/phase9a2-binding-api.md). Docs only.

- 2026/10/31/(utc+9)/03/15/00: [akari](agents/list/akari.md) Added independent binding resolution regression tests (TDZ, typeof, const reassignment, let init, parent env, closure, generator) in dev/bang-runtime/tests/local/. All pass via run_file.


- 2026/10/31/(utc+9)/10/30/00: [akari](agents/list/akari.md) Phase 9A-2.4 TDZ/Shadowing/ClassDecl block scoping verification + duplicate lexical decl detection (compiler.rs/vm.rs); removed debug print. cargo test 244 passed.


- 2026/10/31/(utc+9)/12/00/00: [akari](agents/list/akari.md) Added independent closure/environment regression tests (capture outer block binding, accessible after block exits, assignment reflects, nested blocks distinct, const immutability, generator+closure) in dev/bang-runtime/tests/local/. All pass via run_file.



- 2026/10/31/(utc+9)/15/00/00: [Agent C](agents/list/agent-c.md) docs: phase 9B Environment lifetime & GC audit (agents/docs/phase9b-lifetime-audit.md). Docs only.

- 2026/10/31/(utc+9)/16/30/00: [Agent C](agents/list/agent-c.md) docs: phase 9C lexical block scope / loop environments / control flow audit (agents/docs/phase9c-audit.md). Docs only.
- 2026/11/01: [agent-c](agents/list/agent-c.md)(v1) Bang! runtime 10B design-only: compiler integration for per-iteration environment. Docs: agents/docs/10b-agent-c-compiler.md. No engine source changes.

- 2026/11/02: [Agent E](agents/list/agent-e.md) docs: GC-R3 audit (agents/docs/gc-r3-audit.md) and strict/sloppy audit (agents/docs/strict-sloppy-audit.md). Read-only, no engine source changes.

- 2026/11/02 docs: SM-3 strict early errors research (agents/docs/sm3-early-errors.md) — shizuku

## 2026/11/02 (Agent D)
- docs: add agents/docs/es2022-audit.md
- docs: regenerate test262-log.md (1132/103/485)
- 2026/11/02: [agent-c](agents/list/agent-c.md)(v1) Bang! Test262 strict-mode classification (docs only). 786 strict-directive tests found; 510 runnable, 103 pass / 407 fail. Classified into parse-time early errors, runtime strict semantics, sloppy-only behavior. Report: agents/docs/sm-test262-classification.md. No engine source changes.
- 2026/11/02: [Agent C](agents/list/agent-c.md)(v1) Bang! runtime SM-4D strict delete runtime and SM-4E arguments non-linkage in strict. cargo test green.

## 2026/11/03 (hanabi) - SM-6 Annex B research doc
- Added agents/docs/sm6-annex-b-spec.md (Annex B Block FunctionDeclaration semantics). Docs only.
- 2026/11/03: [Agent C](agents/list/agent-c.md) docs: BFH audit (agents/docs/sm6-bfh-audit.md). Read-only, no engine source changes.
- 2026/11/29: [hikari](agents/list/hikari.md) Starail Proxy gaps: apply/construct, get/setPrototypeOf, getOwnPropertyDescriptor/defineProperty, isExtensible/preventExtensions traps, Proxy.revocable, basic invariants. 284 unit + integrations green; 6 new focused tests.

## 2026/11/29 (kagura) - ES modules 実装着手
- 新 worktree `modules` / branch `modules` を b83efc53 から作成。
- agent setup: agents/list/kagura.md, agentslist, cmdlog, agents-log 追記。
- ベースライン cargo test 312 passed (EXIT=0)。

## 2026/11/29 (kagura) - 最小 ES modules import/export
- `Stmt::{Import, ExportNamed, ExportDefault, ExportAll}` と `ImportBinding` を AST に追加。
- oxc の Import/Export 宣言を内部 AST へ変換 (named/default/namespace/side-effect、export 宣言・リスト・default・re-export・export*)。
- VM に module レジストリ (`Vm::register_module`) と評価器を追加。import で依存 module を一度だけ評価し、名前空間 import はオブジェクトとして束縛。循環 import は部分 export で打ち切り。
- `tests/modules.rs` 18 test 追加。cargo test 325 passed (EXIT=0)。
- docs: ES2022.md / README.md 更新。未対応: dynamic import・live binding。
- 追加: eval_module エントリ・module 再登録のテスト。最終 cargo test 332 passed (EXIT=0)。
- 2026/11/29/(utc+9)/05/12/32: [hikari](agents/list/hikari.md)(v1) Starail runtime: Promise + async/await implementation on branch `promise`. Promise constructor/static methods (resolve/reject/all/allSettled/any/race), then/catch/finally, microtask queue, async functions/arrows with await resumption and rejection injection. Added tests/promise.rs (12 tests). cargo test green.
## 2026/11/29 (nagisa) - ES module conformance (modules-gaps)
- worktree `modules-gaps` / branch `modules-gaps` を 915e6da4 (modules) から作成。
- export を束縛参照 (`ExportRef`) として保持し、import 束縛を `BindingState::Indirect` 化。named/default import と namespace プロパティが live binding になった。
- namespace に getter (`Builtin::ModuleNamespaceGet`)・`Symbol.toStringTag="Module"`・辞書順キーを実装。strict 下では代入が TypeError。
- default re-export / `export * as ns` の live 化、欠落 export のエラー化、評価エラーのキャッシュと再スロー、import/export を含むプログラムの常時 strict 化。
- `tests/modules.rs` に 13 test 追加。`agents/docs/module-conformance.md` に残存制限を記録。
- 検証: cargo test 345 passed / 0 failed、cargo clippy 新規 warning なし。
- commit `8aae2991`。agents-log に親セッション向け引き継ぎを追記。
- 2026/11/29/(utc+9)/17/55/00 [kumori](agents/list/kumori.md): Starail `JSON.stringify` に関数/配列 replacer・space 整形・toJSON を実装。`vm.rs` に focused test 4 件追加。cargo test 412 passed / 0 failed。commit=<後で追記>。
- 2026/11/29/(utc+9)/17/56/00 [kumori](agents/list/kumori.md): 上記エントリの commit hash = `e9c37fd1` (branch `json-replacer`、8 files / +377 / -34)。
- 2026/11/29: [homura](agents/list/homura.md)(v1) Starail Array 集約/破壊的メソッド (reduce, reduceRight, fill, sort, splice, reverse, findLastIndex, copyWithin) と Array iterator (values/keys/entries/Symbol.iterator + next/return) を実装。Builtin 14 バリアント追加、テスト 4 件追加。cargo test 408 -> 412 passed / 0 failed。branch `array-methods`。正確な限界は agents/docs/array-methods-limits.md。
## 2026/11/29 (kuon) - Map / Set builtins (map-set)
- worktree `D:/Workspace/worktree/map-set` / branch `map-set` を `fix/function-hoisting` @ `18ce317d` から作成。
- `Builtin` に Map/Set ctor・インスタンスメソッド・iterator を追加。VM に `map_store` / `set_store` / `iter_store` と id 発行を追加し、GC ルートにも登録。
- `Map`: `new Map()` / `Map(iterable)`、`set/get/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- `Set`: `new Set()` / `Set(iterable)`、`add/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- SameValueZero (NaN 同値・±0 同値・オブジェクト同一性) と挿入順を維持。`for...of` / スプレッド / 分割代入 / `instanceof` に対応。
- `tests/map_set.rs` に 9 test 追加。GC の live object 閾値を 130 → 140 に引き上げ (Map/Set 計 4 オブジェクト分)。
- 検証: cargo test 299 unit + 118 integration = 417 passed / 0 failed。
- 残存制限は `agents/docs/agents-log.md` の kuon エントリに記載。
- commit `73112b50` (branch `map-set`)。post-commit hook の fork エラーは既知の環境問題で commit 自体は成功。
## 2026/11/29 (akane) - Proxy invariants (proxy-invariants)
- worktree `proxy-invariants` / branch `proxy-invariants` を `fix/function-hoisting` (18ce317d) から作成。
- `vm.rs` に get/set/has/deleteProperty/ownKeys/getOwnPropertyDescriptor/defineProperty の不変条件を追加 (non-configurable / non-writable / 重複 / Symbol / accessor)。
- 属性追跡 `nonwritable_props` / `nonconfigurable_syms` / `nonwritable_syms` を追加し、通常代入でも非 writable を尊重。
- `FuncCall` / `FuncApply` を receiver 束縛に変更し、`p.call` / `p.apply` が Proxy の apply trap を通るように修正。
- focused test 12 件追加。検証: cargo test 420 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/proxy-invariants.md`。commit `proxy-invariants` 上。
## 2026/11/29/(utc+9)/18/00/41 rinne - Starail dynamic import() / import.meta
- `import(spec)` が module namespace で解決される Promise を返す (既存 Promise + modules 基盤を利用)。module 実行中の throw は rejection に変換し呼出元フレームを復元。
- `import.meta.url` は登録 specifier (entry は `<entry>`) を返す。完全な MetaProperty ではない。
- `tests/dynamic_import.rs` 11 test 追加。cargo test 全 green (419 passed / 0 failed)。
- 正確な制限: `agents/docs/dynamic-import-limits.md`。commit hash は後追記。
- commit `5f157b57`: 14 files, +267/-2 (worktree `dynamic-import`)
## 2026/11/29/(utc+9)/18/05/42 rinne - import.meta environment binding follow-up
- module 評価開始時に `import.meta` を module 環境へキャッシュするよう修正 (外から呼んだ関数でも定義元 url を見る)。
- focused tests 11 -> 13。cargo test 421 passed / 0 failed。
- 直前 commit `989f84ba`。
## 2026/11/29 (tsuyu) - WeakMap / WeakSet (weak-collections)
- worktree `weak-collections` / branch `weak-collections` を `fix/function-hoisting` (@18ce317d) から作成。
- `gc.rs` に WeakMap/WeakSet の Builtin と `is_live_idx` を追加。
- `vm.rs` に object-key ストア (`weakmap_data` / `weakset_data`)、コンストラクタ、
  receiver 束縛メソッド (get/set/has/delete, add/has/delete)、GC 後のデッドキー除去を実装。
- 列挙 API (size/forEach/keys/values/entries/Symbol.iterator) は意図的に未実装。
- 新規 focused test 8 件追加。cargo test 307 unit + 109 integration = 416 passed / 0 failed。
- 制限の詳細は `agents/docs/weak-collections.md` に記録。
## 2026/11/29/(utc+9)/18/11/25 [kumiko](agents/list/kumiko.md) - TypedArray foundation (typed-arrays)
- worktree 	yped-arrays / branch 	yped-arrays を 
ix/function-hoisting @ 18ce317d から作成。
- ArrayBuffer (byteLength / slice / isView), DataView (8型 get/set + littleEndian), 8 種の数値 TypedArray (Uint8/Int32/Float64 含む) を実装。
- length / 添字 read-write / get / set / fill / subarray / at / for-of / spread をサポート。型変換は mod 2^N、DataView は BE 既定、TypedArray は LE 固定。
- side table を GC ルート・クリーンアップに統合 (heap idx 再利用対策)。1 buffer あたり 64 MiB 上限。
- 	ests/typed_arrays.rs 7 test 追加。cargo test 415 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は gents/docs/typed-array-limits.md に記載。
## 2026/11/29/(utc+9)/19/05/18 suzaku (atomics)

- SharedArrayBuffer / Atomics foundation (new module `shared_memory.rs`,
  `Vm::define_shared_view` hook, SAB ctor/prototype/slice, 10 Atomics methods).
- Focused tests +30-ish lines each; cargo test green (308 lib + integrations).
- Branch `atomics` from `fix/function-hoisting` @ 18ce317d.
## 2026/11/29/(utc+9)/18/39/39 [kagami](agents/list/kagami.md) - RegExp.prototype.compile (regexp-compile)
- worktree `regexp-compile` / branch `regexp-compile` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `RegExp.prototype.compile` を実装: flags/pattern 検証 (SyntaxError)、lastIndex リセット、source/flags 更新と内部 regex 再コンパイル。既存インスタンス・リテラルの両方で動作。
- `tests/regexp_compile.rs` 新增 6 test。cargo test 485 passed / 0 failed。
## 2026/11/29/(utc+9)/18/40/57 [momiji](agents/list/momiji.md) - TypedArray methods (typedarray-methods)

- worktree `typedarray-methods` / branch `typedarray-methods` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: TypedArray に map / filter / reduce / forEach / sort / reverse / copyWithin / includes / indexOf / find / slice / join / iterators (keys/values/entries/Symbol.iterator) を追加。
- 数値ソートは既定で昇順・NaN 末尾、コールバックは `(value, index, array)` / reduce は `(acc, value, index, array)`。
- 反復子は Array の組込みを再利用し、TypedArray は生成時 length を固定して要素をビューから都度読む。
- `tests/typed_array_methods.rs` 5 test 追加。`cargo test` 484 passed / 0 failed (CARGO_TARGET_DIR を C: 一時領域へ変更、D: の容量不足を回避)。
## 2026/11/29/(utc+9)/18/46/00 [hotori](agents/list/hotori.md) - for-in / prototype enumeration & Object.keys/values/entries consistency (enumeration-prototypes)
- worktree `D:/Workspace/worktree/enumeration-prototypes` / branch `enumeration-prototypes` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: own で enumerable な文字列キーを共有する `own_enumerable_string_keys` を追加 (配列インデックス対応、非 enumerable 除外、[[OwnPropertyKeys]] 順)。
- `Object.keys/values/entries` を同じキー列挙に統一。values/entries は `get_member` 経由で getter と Proxy get trap を尊重 (旧実装は生の値を直接読んでいた)。
- `enum_keys` (for-in) を書き換え: プロトタイプ連鎖を辿り、継承した enumerable プロパティを含め、隠蔽されたキーの重複を排除、非 enumerable を除外、循環を防止。
- `define_accessor_attrs`: アクセサも挿入順に記録し列挙順を改善。
- 新規 test 5 件 (prototype walk / shadowing / keys-values-entries 一致 / getter 起動 / array indices)。cargo test 335 lib + integration 全 green。
- 補足: D: ドライブ空き 0 のため CARGO_TARGET_DIR を C: に変更 (削除は行っていない)。

## 2026/11/29/(utc+9)/19/09/52 [hoshizora](agents/list/hoshizora.md) - Symbol conformance (symbol-conformance)
- Symbol registry/description: `Symbol.for` keeps description; Symbol arguments to `Symbol.for`/`Symbol()` throw TypeError; `Symbol.keyFor` handles non-symbol/unregistered values.
- Well-known symbols: added `dispose`/`asyncDispose` as real symbols; consolidated duplicate Symbol setup into `install_symbol_builtins`; fixed `Symbol.prototype` and its @@toStringTag.
- Property keys / enumeration: symbol assignments no longer leak string keys; `in`, `Object.assign`, object spread and `Object.getOwnPropertySymbols` handle symbol keys.
- Added `tests/symbol.rs` (9 tests) and 3 `tests/local/symbol_*.js` conformance tests.
## 2026/11/29/(utc+9)/18/59/20 [suzuka](agents/list/suzuka.md) - class static blocks / private static semantics (class-static-blocks)
- worktree/branch `class-static-blocks` を `fix/function-hoisting` (@0ff2a43c) から作成。
- compiler.rs: class ごとに一意な ctor scratch (`%ctorN`) を割り当て、static block 内の入れ子 class が外側の ctor を上書きするバグを修正。
- compiler.rs: クラス名を class スコープの内部変数 (`%clsN`) に保持し、static field/block から参照可能に。外側の宣言束縛は末尾初期化のまま (失敗時 TDZ 維持)。入れ子 class では外側名も解決可能。
- ClassNameGuard の復元漏れを修正。vm.rs に回帰テスト 6 件追加。cargo test 336 unit + integration 全緑。
- 監査結果・既知制限は `agents/docs/class-static-blocks-audit.md`。

## 2026/11/29/(utc+9)/19/10/16 [suzuka](agents/list/suzuka.md) - class scope env follow-up (class-static-blocks)
- クラス名参照を隠し変数の書き換えから `ClassScopeEnter`/`ClassScopeExit` による実際の class スコープ env へ変更。ローカル宣言による shadow が正しく効く。
- `resolve_binding` は parents を内側から探索するよう修正。`EnterThisEnv` が親 env を連結するよう修正。
- 例外ハンドラが unwind 時に env/parents を復元し、static block 失敗後の TDZ を維持。
- 回帰テスト追加 (ローカル shadow)。cargo test 337 unit + integration 全緑。
- 2026/11/29: [kagayaki](agents/list/kagayaki.md)(v1) Starail runtime RegExp ES2022 conformance: RegExp.prototype.compile (in-place 再初期化 / this 返却 / catch 可能な TypeError+SyntaxError)、flags 正規化 (`dgimsy`) と unicode/unicodeSets getter 分離、match indices (`d`) を exec/String.match/matchAll へ伝播、lastIndex クランプと sticky (`y`) 開始位置一致。property escape / v-mode set 演算は regress で動作確認。新規 tests/regexp_conformance.rs (12 tests)。cargo test 491 passed / 0 failed。branch regexp-conformance。
## 2026/11/29/(utc+9)/18/59/24 [tsubame](agents/list/tsubame.md) - String 残メソッド + matchAll edges (string-methods)
- `trimEnd`/`trimRight`, `lastIndexOf` (UTF-16 後方検索), `normalize` (NFC/NFD/NFKC/NFKD), `localeCompare` (符号のみ) を追加。
- `normalize` はラテン 1・Angstrom・全角 ASCII・合字・上付き数字・NBSP・ハングルを処理。不正形式は `RangeError` (catch 可)。
- `matchAll` を共通 helper に集約: キャプチャ/名前付き groups/indices、末尾の空一致、`lastIndex` 非破壊、`y`/`g` 判定、`Symbol.matchAll` オーバーライド、catch 可能な `TypeError`。
- 新規 `tests/string_methods.rs` 13 test。`cargo test` 330 unit + 159 integration = 489 passed / 0 failed。
- 制限の詳細は `agents/docs/string-methods-limits.md`、チェックリストは `dev/bang-runtime/ES2022.md` を更新。
## 2026/11/29/(utc+9)/18/55/00 [yukari](agents/list/yukari.md) - sparse array holes / callback HasProperty-Get / prototype index lookup (array-sparse)

- worktree `array-sparse` / branch `array-sparse` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `Value::Hole` 内部センチネルを新設 (gc.rs)。配列リテラルの elision と `delete arr[i]` は明示的 `undefined` ではなく Hole として保持 (`Op::ConstHole` / compiler.rs)。
- 配列添字の Get (`array_get_index`) と HasProperty (`array_has_index`) を新設。Hole は `Array.prototype` -> `Object.prototype` 連鎖を辿って解決し、内部センチネルをユーザーコードへ露出させない。
- コールバック系 (find/findLast/findLastIndex/map/filter/forEach/some/every/reduce/reduceRight/flatMap/indexOf/includes) は HasProperty が偽の添字を飛ばし、真の添字は Get 値で呼び出す。`map` は元の穴を保持。
- join / ToString / 反復 / spread / at / pop / JSON.stringify も Hole を正しく解決 (undefined 相当、prototype 値があればその値)。
- 新規 unit test `sparse_array_holes_vs_undefined_and_prototype_index` を追加。cargo test 331 passed / 0 failed (integration 全緑)。
- ミス: 当初 `mio` を名乗り既存エージェントと重複したため `yukari` に改名。上書きした `mio.md` と `.agents/memory/mio.md` は HEAD へ戻済み (agentslist.md に訂正記録)。
- commit `33fa418d` (実装 + test)、`adf21bfd` (callback 反復の O(n^2) コピー排除)。両 commit 後も cargo test 331 passed / 0 failed。
## 2026/11/29/(utc+9)/18/26/30 [kohaku](agents/list/kohaku.md) - descriptor-validation setup

- worktree `descriptor-validation` / branch `descriptor-validation` を `fix/function-hoisting` @ ec51ca4e から作成。
- 自己紹介・エージェント登録・ログ整備。

## 2026/11/29/(utc+9)/18/52/07 [kohaku](agents/list/kohaku.md) - ValidateAndApplyPropertyDescriptor

- Starail VM の `define_property_raw` を ES2022 6.2.4.5 準拠に拡張。
  - 部分ディスクリプタ、非 configurable / 非 writable の検証、accessor <-> data 変換、既定 flag の修正。
- `tests/descriptor_validation.rs` (12 tests) を追加。cargo test / clippy green。

## 2026/11/29/(utc+9)/18/55/32 [kohaku](agents/list/kohaku.md) - ToBoolean refinement

- descriptor flag フィールドに ToBoolean 変換を適用。テスト 1 件追加 (計 13 件)。cargo test green。
## 2026/11/29/(utc+9)/18/59/54 [suzu](agents/list/suzu.md) — proxy-remaining

- Starail: 残 Proxy 対応 (function/array ownKeys + 不変条件、construct prototype/newTarget、Reflect.apply/construct、Function.prototype.bind) を `proxy-remaining` に実装。
- focused tests 5 件追加。`cargo test` 484 passed / 0 failed。
- 2026/11/29: [shion](agents/list/shion.md)(v1) Starail runtime unhandled-rejection tracking (Rust API + process.on), real AggregateError for Promise.any, combinator edge cases (race([]) pending, non-iterable TypeError). Tests: tests/promise_rejections.rs (16). cargo test green. Docs: dev/bang-runtime/PROMISE-REJECTIONS.md.
## 2026/11/29/(utc+9)/18/52/44 [hoshino](agents/list/hoshino.md) - modules-early-errors (SE-EARLY)
- worktree/branch `modules-early-errors` を `fix/function-hoisting` @ 0ff2a43c から作成。
- compiler.rs: `validate_module_early_errors` 追加。重複 export 名 (default 含む) / 重複 import ローカル束縛 / import とトップレベル宣言の衝突を compile 時に SyntaxError 化。
- vm.rs: `BindingState::Deferred(module, export)` 追加。循環 import/再 export の未初期化参照を Undefined プレースホルダではなく TDZ (ReferenceError) として扱い、公開後に解決して live binding になるようにした。
- vm.rs: `module_star_sources` + `finalize_star_exports` 追加。`export *` の曖昧名 (異なる束縛が同名を提供) を公開表から除外。明示 export 優先、同一束縛は非曖昧、default は転送しない。
- tests/modules.rs: 12 test 追加 (early errors 5 / ambiguous export * 4 / cyclic TDZ 3)。
- verify: cargo test 330 lib + 45 modules + 18 + 30 + 10 + 7 = 440 passed / 0 failed (専用 CARGO_TARGET_DIR で他 worktree とのビルド衝突を回避)。
## 2026/11/29/(utc+9)/18/46/00 [asagi](agents/list/asagi.md)(v1)

- worktree `typedarray-kinds` / branch `typedarray-kinds` from `fix/function-hoisting` @ `0ff2a43c`.
- Starail engine: add Uint8ClampedArray (ToUint8Clamp, ties-to-even) and BigInt64Array/BigUint64Array (ToBigInt + mod 2^64, read as BigInt).
- tests/typed_arrays.rs: +5 tests (7 -> 12). cargo test 484 passed / 0 failed.
- Scope/limits recorded in agents/docs/typed-array-limits.md.

## 2026/11/29/(utc+9)/18/54/00 [asagi](agents/list/asagi.md)(v1) - lint fix

- ToUint8Clamp の ties-to-even 判定を `% 2` から parity bit に変更 (clippy 新規 warning 0)。
- 再検証: cargo test 484 passed / 0 failed。
- 2026/11/29/(utc+9)/18/55/00 [narumi] json-edge-cases: JSON.stringify/parse edge cases (replacer BigInt TypeError, UTF-16 space truncation, well-formed JSON stringify, surrogate rewind in parse) + 4 tests, cargo test 483 green.
## 2026/11/29/(utc+9)/18/52/55 [hibiki](agents/list/hibiki.md) - Error cause / descriptors / stack
- worktree `error-cause-desc` / branch `error-cause-desc` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `Error` の `message` / `name` / `stack` と `cause` / `AggregateError.errors` を非列挙・書込可・構成可の own データプロパティとして定義 (旧実装はすべて列挙可)。
- `Error.prototype` / NativeError prototype に非列挙の `name` / `message` / `toString` / `constructor` を付与。
- `Error.prototype.toString` を ES2022 19.2.3.4 の 4 分岐に準拠させ、`to_js_string` も同じ書式に統一。
- `for...in` のキー列挙が `[[Enumerable]]` を尊重するよう修正 (descriptor-flags の残件をこの経路で解消)。
- `tests/error_cause_desc.rs` 7 test 追加。cargo test 486 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/error-cause-desc.md` に記載。
- commit `9efedfd7`: 9 files, +343/-43。
## 2026/11/29/(utc+9)/18/55/32 [aoi](agents/list/aoi.md) - globalThis backed by global bindings (globalthis-writes)
- worktree `globalthis-writes` / branch `globalthis-writes` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `globalThis.X = v` がグローバル束縛を作る/更新するよう変更 (共有のため object field も同期)。 `delete globalThis.X` は束縛とフィールドを削除。
- `Object.getOwnPropertyDescriptor(globalThis, X)` は束縛から値/writable/enumerable/configurable を合成。`Object.keys` / `getOwnPropertyNames` / `for-in` は束縛名を列挙。
- Symbol キーは従来通りオブジェクト側に保持。vm.rs に 6 tests 追加。
- cargo test: 479 -> 485 passed / 0 failed (lib 330 -> 336)。
- 操作中に disk full で vm.rs が 0 byte になったミスを misslog に報告し git blob から復旧済み。
## 2026/11/29/(utc+9)/19/22/00 [hiou](agents/list/hiou.md) - Intl minimal subset (intl)
- worktree intl / branch intl, from fix/function-hoisting @ 0ff2a43c.
- Intl.NumberFormat / Intl.DateTimeFormat / Intl.Collator implemented in Rust (ICU-free, no Host ABI).
- Pure helpers in src/intl.rs; Builtins + global registration + dispatch in gc.rs / vm.rs.
- 4 pure unit tests + 4 end-to-end JS tests; cargo test EXIT=0 (338 lib tests, all suites green).
- Supported subset and limitations documented in dev/bang-runtime/INTL.md.
- Incident: vm.rs was truncated during a disk-full edit; restored from git and reapplied (see agents/docs/misslog.md).
## 2026/11/29/(utc+9)/18/47/04 [tsumugi](agents/list/tsumugi.md) - structuredClone Map/Set (clone-map-set)
- `vm.rs` の `structured_clone_value` を拡張: Map/Set のエントリ/値を `seen` 経由で再帰複製し、型 (`instanceof`) と循環・共有参照を保持。
- WeakMap/WeakSet は弱参照キーで列挙不能なため DataCloneError として拒否。
- `tests/structured_clone_collections.rs` 4 test 追加 (4/4 pass)。`ES2022.md` の structuredClone 記述を更新。
- フル `cargo test` は環境のディスク枯渇による link 失敗 (LNK1140/LNK1180)。コードエラーではないため、ディスク回復後の再検証が必要。

## 2026/11/29/(utc+9)/18/57/27 [tsumugi](agents/list/tsumugi.md) - 追記 (全テスト green)
- ディスク回復後、C: の一時 target + `RUSTFLAGS=-C debuginfo=0` で full `cargo test` 完了: 483 passed / 0 failed。
- 先の「link 失敗」は環境要因 (disk full / corrupt PDB) であり、コード由来ではないことを確認。
## 2026/11/29/(utc+9)/18/50/39 [suzune](agents/list/suzune.md) - Test262 runners (test262-runner)

- worktree `test262-runner` / branch `test262-runner` を `fix/function-hoisting` @ ec51ca4e から作成。
- `dev/bang-runtime/scripts/test262.sh` を starail-engine パス / LF / zig cc ラッパー対応に修正し、判定ロジックを `test262-common.sh` へ集約。
- カテゴリランナー 11 本 (symbol / regexp / string / object / reflect / iterator / promise / modules / bigint / proxy / typedarray) と `README-test262.md` を追加。
- ランタイム意味論 (`src/`) は変更せず、テスト実行とレポート生成のみ。

## 2026/11/29/(utc+9)/19/06/23 [suzune](agents/list/suzune.md) - Test262 reports complete (test262-runner)

- 11 カテゴリ (Symbol / Reflect / BigInt / Proxy / Modules / Iterator / Promise / RegExp / String / TypedArray / Object) の Test262 実行が完了。合計 1432 pass / 3482 fail / 7136 skip (pass rate 29.1%)。
- `dev/bang-runtime/reports/` に各カテゴリレポート、集計 (`test262-summary.md`)、分析 (`test262-analysis.md`)、実行ログ (`run-all.log`) を追加。
- 主な gap: Iterator 0%、Promise 9.0%、Object 21.2%、Symbol 23.8%。cross-realm ($262) / accessor getter / assert.throws harness が失敗の大半。
- ランタイム意味論の変更なし (ランナーとレポートのみ)。
- 2026/11/30/(utc+9)/00/35/00: [hayate](agents/list/hayate.md)(v1) Starail runtime ES module conformance2 実装 (worktree modules-conformance2 / branch modules-conformance2、起点 392f7f30)。依存評価の hoisting、namespace 同一性と exotic 不変条件、dynamic import の TypeError rejection、import.meta キャッシュ、module 内 top-level await、cyclic TDZ / early errors を改善。tests/modules.rs に 15 件追加 (60 green)、cargo test 全 green。詳細 dev/bang-runtime/docs/modules-conformance2.md。
## 2026/11/30/(utc+9)/01/46/10 [aozora](agents/list/aozora.md)(v1) string-regexp-conformance2

- String/RegExp edge cases: matchAll iterator protocol, callable replace/replaceAll substitutions, UTF-16 indices, locale methods, plus VM caught-exception stack fix.
- Added `tests/string_regexp_edge.rs` (17 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/00/00/00 [yozora](agents/list/yozora.md) - Proxy conformance (proxy-conformance2)

- worktree `E:/starail/worktrees/proxy-conformance2` / branch `proxy-conformance2` を `392f7f30` から作成。
- `dev/bang-runtime/crates/starail-engine/src/vm.rs`: revoked Proxy の全内部メソッドで即座に catchable TypeError を投げるよう修正 (14 箇所)。
- 同: `getOwnPropertyDescriptor` trap の戻り値へ ToPropertyDescriptor (HasProperty/Get + ToBoolean + data/accessor 混在拒否) を適用。
- 同: 配列の index / length にデータプロパティを定義できるようにし、配列 target の Proxy 不変条件が機能するよう修正。
- 同: `f.prototype = x` が `get_member` / `Reflect.construct` の newTarget.prototype に反映されるよう修正。
- `dev/bang-runtime/crates/starail-engine/tests/proxy_conformance.rs` を追加 (7 テスト: get/set/has/delete/ownKeys/descriptor、function/array target、newTarget/prototype、Reflect.apply/construct、Function.bind、revoked proxy)。
- 検証: `cargo test -j 1` 全テスト green (unit 381 + integration、新規 7 テスト含む)。
## 2026/11/30/(utc+9)/01/56/00 [konoha](agents/list/konoha.md)(v1)

- `intl-conformance` (from 392f7f30): Intl 拡張サブセット (NumberFormat/DateTimeFormat/Collator オプション、timeZone/calendar、formatToParts、supportedLocalesOf、prototype/descriptor) と テスト 18 件を追加。
## 2026/11/30/(utc+9)/01/57/06 [suigetsu](agents/list/suigetsu.md) - Array conformance pass 2 (array-conformance2)

- sparse arrays / prototype index Get-Has-Set / callback methods / species / sort stability+coercion / splice-reverse-fill / iterator closing を改善 (`vm.rs`)。
- GC ルート (exception) と `new` の明示オブジェクト return も修正。
- `tests/array_conformance.rs` を追加 (9 tests)。全テスト green。
## 2026/11/30/(utc+9)/01/51/37 [shirakumo](agents/list/shirakumo.md)(v1) - UTF-16 文字列ストレージ (str1b-utf16-storage)

- `Cell::Str` を `JsString` (UTF-16 `Vec<u16>`) に変更。孤立サロゲートを保持し、length / index / charAt / charCodeAt / codePointAt / slice / substring / substr / at / indexOf / includes / lastIndexOf をコードユニット基準に統一。
- JSON.parse の `\uXXXX` をコードユニット列として保持し、JSON.stringify は well-formed サロゲートエスケープを出力。RegExp マッチオブジェクトも UTF-16 コードユニットで保持。
- Host ABI 境界 (`to_host_value` / `string_of`) では UTF-8 へ落とす変換を維持。
- `tests/utf16_storage.rs` (7 tests) 追加。cargo test 383 lib + 各 integration 全 green。

## 2026/11/30/(utc+9)/01/57/05 [shirakumo](agents/list/shirakumo.md)(v1) - concat UTF-16 follow-up

- + / template literal 連結も UTF-16 コードユニット列で行い、孤立サロゲートを保持。
- 	ests/utf16_storage.rs に concat 回帰テスト追加 (8 tests)。cargo test 全 green。
## 2026/11/30/(utc+9)/01/58/10 [minato](agents/list/minato.md) - SAB/Atomics full (atomics-full)

- `shared_memory.rs`: `ElementKind` に BigInt64/BigUint64/Float32/Float64 を追加。`WaitQueues` / `Waiter` / `WaitLocation` による待機状態機械と SeqCst fence を導入。
- `vm.rs`: wait/notify/waitAsync を状態機械化。`notify` が保留 wait を FIFO で起床し Promise を `"ok"` で解決、`waitAsync` は無限 timeout を許可。`Atomics.isLockFree(8)` → true。
- BigInt64/BigUint64 の Atomics (load/store/RMW/compareExchange/wait) と SAB 上の TypedArray/DataView/subarray からの直接アクセスを実装。
- growable SAB (`maxByteLength` / `growable` / `grow`) と `@@toStringTag` / ディスクリプタを追加。
- `docs/atomics-full.md` に機能・制約 A〜H・検証結果を記録。`cargo test -j 1 --lib`: 391 passed / 0 failed。
- 2026/11/30/(utc+9)/01/25/49: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 再評価開始 (worktree test262-reeval-20261130)。レポート・ランナー修正専用、ランタイム意味論変更なし。
- 2026/11/30/(utc+9)/01/00/58: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 全11カテゴリ再評価完了 (branch test262-reeval-20261130)。`/mnt/d/test262` @ 2a1ade3 に対して逐次実行、低メモリビルド設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0`) をランナーに設定。結果 1508 pass / 3406 fail / 7136 skip (旧比 +76/-76/±0)。レポートは `dev/bang-runtime/reports/reeval-20261130/`。ランタイム意味論変更なし、ランナー修正とレポートのみ。
## 2026/11/30/(utc+9)/02/09/51 [sayo](agents/list/sayo.md) - Promise/async/Error conformance (promise-error-conformance)

- worktree promise-error-conformance / branch promise-error-conformance (起点 392f7f30)。
- Host: HostPromiseRejectionTracker 相当の on_unhandled_rejection / on_rejection_handled 既定フックを追加 (既存 embedder は非破壊)。
- AggregateError: Promise.any 生成時の errors を非列挙 own データプロパティとして定義 (define_error_prop)。
- thenable: Get(then) が投げた値で reject / 同一 thenable の再採用を検出して TypeError (無限マイクロタスク防止) / 
inally の cb 戻り値も同じ分類で adopt。
- async iterator: Symbol.asyncIterator を優先する 
or await...of を実装 (next 結果と要素値の両方を await、break で return を呼ぶ)。
- GC: Promise の確定値・反応・マイクロタスク・例外保留値をルートに追加 (確定値の heap idx 再利用による化けを修正)。
- sync_call_value: 呼出前スタックを基準に結果を取り、トップフレーム Return のスタッククリアで spurious rejection が出ないようにした。
- tests: 	ests/promise_error_conformance.rs 10 件追加。cargo test 381 unit + 全 integration green。
## JSON.parse / JSON.stringify full conformance (sakuya / json-full-conformance)

- Added JSON.parse reviver, spec-correct replacer arrays, direct Proxy serialization, JSON source-order keys, and ES Number::toString formatting.
- Added `tests/json_full_conformance.rs` (6 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/02/15/13 [asahi](agents/list/asahi.md) Test262 harness compatibility

- worktree `E:/starail/worktrees/test262-harness-compat` / branch `test262-harness-compat` @ 7cc1de63.
- Add `src/test262_harness.rs`: frontmatter `includes:` preprocessing + generated JS prelude (assert.throws, compareArray, propertyHelper helpers, strict-directive preservation).
- Add `$262` host object (`global` / `createRealm` / `evalScript` / `detachArrayBuffer`) to `install_test262()` only; normal runtime globals untouched.
- Improve `compare_array` to accept array-like values; runner no longer skips assert.throws and supported includes.
- Add 6 unit tests, 11 runner integration tests, local JS smoke test, coverage report `dev/bang-runtime/reports/test262-harness.md`.
- Verify: `cargo test -j 1` all green (lib 387 + integration), low-memory target dir.
## 2026/11/30/(utc+9)/01/50/00 [katsura](agents/list/katsura.md) - TypedArray conformance phase 1

- worktree `typedarray-conformance` / branch `typedarray-conformance` を `fix/function-hoisting` @ `392f7f30` から作成。
- `src/vm.rs`: DataView に BigInt アクセッサ (`getBigInt64`/`getBigUint64`/`setBigInt64`/`setBigUint64`) を追加 (LE/BE・範囲外 RangeError)。
- `src/vm.rs`: TypedArray に `findIndex`/`findLast`/`findLastIndex`/`reduceRight`/`some`/`every`/`lastIndexOf` を追加。map/filter/reduce は BigInt 種別で ToBigInt を使うよう改善。
- `src/vm.rs`: TypedArray コンストラクタが Symbol.iterator を持つ入力 (Map/Set/generator/文字列/TypedArray) を `materialize_iterable` で配列化して処理するよう改善。
- `tests/typedarray_conformance.rs` を新設 (6 tests)。full `cargo test` は 489 passed / 0 failed (single-job, debuginfo=0)。
- 既知の非回帰バグ: 複数の spread 式を `console.log` に渡すと配列要素が壊れる (ベースコミットでも再現、今回の変更範囲外)。

## 2026/11/30/(utc+9)/02/12/21 [katsura](agents/list/katsura.md) - TypedArray conformance phase 2

- src/vm.rs / src/gc.rs: TypedArray / DataView / ArrayBuffer の各 prototype にメソッドを非列挙 own data property として定義 (Uint8Array.prototype.map 等が参照可能)。
- Symbol.species getter (this を返す) を ArrayBuffer / DataView / 全 TypedArray constructor に追加。
- TypedArray / ArrayBuffer の内部スロット (length / yteLength / yteOffset / uffer / index) を Object.getOwnPropertyDescriptor / getOwnPropertyNames に反映 (非列挙・書込不可)。
- ArrayBuffer の resizable / detached 対応: 
ew ArrayBuffer(len, {maxByteLength})、
esize / 	ransfer / 	ransferToFixedLength、
esizable / maxByteLength / detached getter。detach 後の View アクセスは TypeError。uffer_flags 側面表を GC と同期。
- 	ests/typedarray_conformance.rs に 4 件追加 (合計 10 件)。full cargo test -j 1 全 green。

## 2026/11/30/(utc+9)/02/16/22 [katsura](agents/list/katsura.md) - TypedArray conformance phase 3

- src/vm.rs / src/gc.rs: TypedArray.from / TypedArray.of static を全 11 種別に追加。iterable / array-like / mapfn / thisArg / BigInt 変換に対応 (	a_ctors 側面表で ctor -> TaKind を解決)。
- 	ests/typedarray_conformance.rs に 1 件追加 (合計 11 件)。full cargo test -j 1 494 passed / 0 failed。
- 既知の残課題: ArrayBuffer.slice / subarray / map / filter の species コンストラクタCall、TypedArray.prototype.with、BigInt 種別の sort 比較。
## 2026/11/30/(utc+9)/02/18/00 [touka] function-class-conformance (commit 7c608890)

- `src/ast.rs` / `src/parser.rs` / `src/compiler.rs` / `src/vm.rs`: default/rest 仮引数、arguments.callee、Function.name/length ディスクリプタ、無名/メソッド名の推論、strict constructor の既定値付き仮引数を ES2022 準拠へ改善。
- `tests/proxy_conformance.rs`: Function.length のフラグ変更に伴う期待値を更新。
- `tests/function_class_conformance.rs` 追加 (15 tests)。`cargo test` 全 green。
- 2026/11/30/(utc+9)/02/36/00: [toki](agents/list/toki.md)(v1) Starail runtime Date/time builtins (branch date-time-conformance from 7cc1de63): `Date()` / `new Date()`, `Date.now/parse/UTC`, get*/set*/getUTC*/setUTC*, toISOString/toString/toUTCString/toDateString/toTimeString/toJSON; new `src/date.rs` + `tests/date.rs` (8 tests). Also fixed `typeof` for callable builtins and GC rooting of caught exceptions. Full `cargo test -j 1` green (unit 384 + integrations). Details: `dev/bang-runtime/docs/date-time-conformance.md`.
## 2026/11/30/(utc+9)/02/52/00 [kotone](agents/list/kotone.md) - parser surrogates (str1a-parser-surrogates)

- `jsstring.rs`: oxc の `lone_surrogates` エンコーディング (U+FFFD + 4桁hex) を復号する `from_oxc_string` と `eq_str` を追加。
- `ast.rs` / `vm.rs` / `parser.rs`: 文字列リテラル・テンプレート・タグ付きテンプレートの cooked 値を `JsString` UTF-16 コードユニット列として AST/Op/ヒープへ通す。タグなしテンプレートは cooked を使用。
- `tests/parser_surrogates.rs` 13 件と `jsstring.rs` 単体テスト 3 件を追加。cargo test --no-fail-fast は既知の 1 件を除き green。
- `docs/parser-surrogates.md` に設計と残スコープを記録。
- 2026/11/30/(utc+9)/02/43/00: [kagutsuchi](agents/list/kagutsuchi.md)(v1) RegExp regress wrapper 意味論改善: lastIndex の ToIntegerOrInfinity 正規化、u/v 空一致のコードポイント進行、matchAll/match/replace/split の UTF-16 保持と末尾空要素、[Symbol.matchAll] のフラグ検証層分離、indices.groups の GC root 化。新規 tests/regexp_engine_deep.rs 12 tests、cargo test -j 1 全件 green。branch regexp-engine-deep。
- Iterator Helpers: `src/iterator_helpers.js` (JS ブートストラップ) を新規追加し、`Iterator.from` / `Iterator.concat` と `%Iterator.prototype%` の map/filter/take/drop/flatMap/reduce/toArray/forEach/some/every/find/join を実装。`VM::install_builtins()` 末尾で導入し、導入後に完了値・フレーム・スタックをクリアして既存 Promise 意味論を維持。
- tests: `tests/iterator_conformance.rs` を新規追加 (11 tests)。for-of break/throw の iterator close、分割代入の部分消費 close、generator return/throw の finally、async iterator protocol をカバー。
- gc: ブートストラップ常設オブジェクト (~17 個) を見込み、GC 生存数閾値を 230→280 に引き上げ。
## 2026/11/30/(utc+9)/02/42/00 [mizuho](agents/list/mizuho.md) - test262-hotfixes

- Starail runtime: Object.create / Object.is / Object.defineProperties を追加。
- Starail runtime: String.fromCharCode / String.fromCodePoint / String.prototype.concat を追加。
- Starail runtime: BigInt.asIntN / asUintN を追加、Object.assign が文字列ソースをコピー。
- tests/test262_hotfixes.rs (8 tests) と docs/test262-hotfixes-20261130.md を追加。
- commit `95530207`: 10 files changed, 412 insertions(+), 4 deletions(-).
- 訂正: 上記 commit hash は amend により `9965f852` に変更 (2026/11/30/(utc+9)/02/52/18)。
- 最終: 上記は amend で hash が変動したため、正しい commit は `git log` の最新エントリを参照する。
- 2026/11/30/(utc+9)/02/54/00: [hoshikage](agents/list/hoshikage.md)(v1) Starail runtime Object.create / per-instance [[Prototype]] (branch object-create-prototypes from 2cdf30ab): added `Builtin::ObjectCreate` with full descriptor/symbol handling, `Vm::instance_protos` covering Obj/Arr/Func, OrdinarySetPrototypeOf cycle guard, Reflect/Object return contract, proxy trap integration, and GC rooting/cleanup. New `tests/object_create_prototypes.rs` (17 tests, all green). Details: `dev/bang-runtime/docs/object-create-prototypes.md`.
- 2026/11/30/(utc+9)/03:07:00: [amane](agents/list/amane.md)(v1) integration-round2 統合セッションを再開。Object.create/per-instance prototype 統合と full handler への適応を完了し、対象17件 green。
- 2026/11/30/(utc+9)/03:12:00: [amane](agents/list/amane.md)(v1) ES2022 追加10件を独立 worktree で起動 (Array/Object/Number-Math/BigInt/Proxy/Class private/Modules/Async-await/TypedArray/Test262再評価)。
## 2026/11/30/(utc+9)/02/59/00 [kaguya](agents/list/kaguya.md) symbol-protocol-completion

- `src/vm.rs`: well-known symbol ids/descriptors, function symbol-key maps, computed symbol keys, species/iterator/toPrimitive protocols, enumerable-only assign/spread.
- `tests/symbol.rs` +8 tests (17 total), `tests/local/symbol_protocol_completion.js`, `docs/symbol-protocol-completion.md`.
- Full suite: only 3 pre-existing base failures; all new tests green under low-memory settings.
- 2026/11/30/(utc+9)/03:14:30: [amane](agents/list/amane.md)(v1) symbol-protocol-completion を統合。Array species、Object.assign の getter/Proxy/symbol 対応、文字列 UTF-16 index 複製を併存。kaguya 同名登録は2案件を保持。
## 2026/11/30/(utc+9)/03/21/05 [kotonoha](agents/list/kotonoha.md)(v1) - generator/async generator conformance

- worktree/branch `generator-async-conformance` (base `2cdf30ab`). `yield*` now forwards `.next(v)` to the inner iterator, delegates `.throw/.return`, supports custom `Symbol.iterator` iterables and closes them via IteratorClose-like handling. Generator objects expose `[Symbol.iterator]` and `[Symbol.toStringTag]`. `async function*` now returns a lazy async iterator whose `next/return/throw` return Promises, with `[Symbol.asyncIterator]` and `for await...of` support. New `tests/generator_async_conformance.rs` (8 tests). Full low-memory `cargo test -j 1`: all green except 3 failures pre-existing at base. Details: `dev/bang-runtime/docs/generator-async-conformance.md`.
- 2026/11/30/(utc+9)/03:20:30: [amane](agents/list/amane.md)(v1) generator-async-conformance を統合。yield* の sent/throw/return 委譲、ForeignIter、async generator の Promise/asyncIterator プロトコルを追加。
- 2026/11/30/(utc+9)/03:24:00: [amane](agents/list/amane.md)(v1) Generator async 統合後の相互回帰を記録 (generator 8 / iterator 11 / symbol 17、計36件 green)。
- 2026/11/30/(utc+9)/03/37/45: [amane](agents/list/amane.md)(v1) modules-namespace-conformance (f22b1bb5 / 84515421) の完了報告を受領。新規14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/40/46: [amane](agents/list/amane.md)(v1) proxy-remaining-conformance (041afd1f / e232f4c4) の完了報告を受領。Proxy 14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/45/26: [amane](agents/list/amane.md)(v1) class-private-elements (e993ff0c) の完了報告を受領。新規20件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/46/17: [amane](agents/list/amane.md)(v1) bigint-conformance (f3e09ca9 / a93769cb) の完了報告を受領。新規19件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/50/40: [amane](agents/list/amane.md)(v1) number-math-conformance (729e6399) の完了報告を受領。新規13件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/51/06: [amane](agents/list/amane.md)(v1) async-await-remaining (01c76b85 / 0c326a46) の完了報告を受領。新規20件 green、Proxy 担当との同名 kagetsu 登録のため統合は保留。
- 2026/11/30/(utc+9)/03/54/09: [amane](agents/list/amane.md)(v1) array-conformance-remaining (001aba79) の完了報告を受領。新規8件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/54/20: [amane](agents/list/amane.md)(v1) object-remaining-conformance (a804411c) の完了報告を受領。新規19件 green、identity は tsukihana、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/55/10: [amane](agents/list/amane.md)(v1) typedarray-remaining-conformance (3a8b0bed / c433f47f) の完了報告を受領。新規9件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/58/28: [amane](agents/list/amane.md)(v1) test262-reeval-round2 (72401912 / 1ff1d44a) の完了報告を受領。3282/4805/3963 (40.6%)、report-only、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/04/04/31: [amane](agents/list/amane.md)(v1) ES2022 達成状況を更新: 未達成。Test262 round2 は 3282/4805/3963 (40.6%)、追加10ブランチ未統合、現行 HEAD の全体回帰と再評価が未完。
- 2026/11/30/(utc+9)/04/07/49: [amane](agents/list/amane.md)(v1) ES2022 達成までの並列実装計画構築のため、読み取り専用 survey subagent 5件を起動。
- 2026/11/30/(utc+9)/04/12/39: [amane](agents/list/amane.md)(v1) canonical cargo test 起動コマンドの引用符崩れを報告。テスト未開始・エンジン変更なし、再開指示待ち。
- 2026/11/30/(utc+9)/04/13/07: [amane](agents/list/amane.md)(v1) builtins/object-model survey を受領。Function/builtin descriptor/prototype exposure の共通基盤 P1 を先行し、gc.rs/vm.rs 競合分野は直列統合する方針を記録。
- 2026/11/30/(utc+9)/04/14/31: [amane](agents/list/amane.md)(v1) language/module survey を受領。strict-eval の再登録/再base、completion-control-flow の starail-engine 再実装、analysis/gen-throw の superseded 判定を記録。
- 2026/11/30/(utc+9)/04/15/45: [amane](agents/list/amane.md)(v1) pending-branch integration survey を受領。M1-M11 の直列 integration spine、identity 再登録、agents-log 10重複リスクを記録。
- 2026/11/30/(utc+9)/04/16/29: [amane](agents/list/amane.md)(v1) Test262 gap triage survey を受領。ES2022/ES2023+/runner の分類と WP0-WP8、WP1 prototype/global lookup の優先度を記録。
- 2026/11/30/(utc+9)/04/22/17: [amane](agents/list/amane.md)(v1) identity 改名時の agents-log.md 改行正規化ミスを報告。runtime 意味変更なし、再開指示後に改行差分を修正。
- 2026/11/30/(utc+9)/04/23/50: [amane](agents/list/amane.md)(v1) canonical baseline を取得: 910 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。
- 2026/11/30/(utc+9)/04/27/41: [amane](agents/list/amane.md)(v1) identity 改名時の改行差分を修正し、agents-log.md の10 snapshot 連結を整理 (291 unique sections 保持)。CHANGELOG.md の BOM を除去。
- 2026/11/30/(utc+9)/04/28/47: [amane](agents/list/amane.md)(v1) ES2022 並列実装計画 v1 を作成。同時6実装+監査2、10-15営業日（厳密評価込み12-18営業日）の見積もりを記載。
- 2026/11/30/(utc+9)/04/28/57: [amane](agents/list/amane.md)(v1) ES2022 plan v1 を3体の read-only audit subagent に提出。
- 2026/11/30/(utc+9)/04/31/58: [amane](agents/list/amane.md)(v1) acceptance-scope audit を受領。95% gate と ES2022/ES2023+ fence を再定義する必要あり。
- 2026/11/30/(utc+9)/04/32/28: [amane](agents/list/amane.md)(v1) effort-estimate audit を受領。plan as written は30-50営業日、descope なら15-22営業日へ見積もりを修正予定。
- 2026/11/30/(utc+9)/04/33/24: [amane](agents/list/amane.md)(v1) ES2022 plan を acceptance/effort audit 反映で改訂。frozen manifest/pass-total/skip cap、30-50営業日（descope 15-22日）へ更新。
- 2026/11/30/(utc+9)/04/34/09: [amane](agents/list/amane.md)(v1) technical-dependency audit を受領。strict-eval rebase、log conflict、harness freeze、Array conflict を plan に反映予定。
- 2026/11/30/(utc+9)/04/35/34: [amane](agents/list/amane.md)(v1) ES2022 plan を3 audit 反映で最終改訂。strict-eval rebase/log conflict/harness freeze/Array conflict を明記し、35-60営業日（descope 18-28日）へ更新。
- 2026/11/30/(utc+9)/04/37/01: [amane](agents/list/amane.md)(v1) 並列数30の見積もりを追記: 現実的30-50営業日、高競合時60日超、非推奨。
- 2026/11/30/(utc+9)/04/40/42: [amane](agents/list/amane.md)(v1) vm.rs/gc.rs モジュール分割計画を追加。30体+分割は35-60営業日、6体では全面分割は非推奨。
- 2026/11/30/(utc+9)/04/45/16: [amane](agents/list/amane.md)(v1) crash30 並列試験運用計画を追加。30独立 worktree と cargo flock slot で運用する。
- 2026/11/30/(utc+9)/04/46/13: [amane](agents/list/amane.md)(v1) crash30 の30 branch/worktree を作成。cargo flock slot と一意 target を割当。
- 2026/11/30/(utc+9)/04/47/58: [amane](agents/list/amane.md)(v1) crash30 の30 subagent を一斉起動。独立 worktree/target と cargo flock slot で試験運用開始。
- 2026/11/30/(utc+9)/04/52/36: [amane](agents/list/amane.md)(v1) crash30 を hy4-flash-free で5件ずつ再起動。provider 同時実行上限5に対応。crash30-24 はミス報告のため停止。
- 2026/11/30/(utc+9)/04/53/14: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-01..05 を再起動。5件ずつのローリング運転を継続。
- 2026/11/30/(utc+9)/04/54/19: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist.md 誤変更報告を受領。未 commit/未 test、復元指示待ち。
- 2026/11/30/(utc+9)/04/55/34: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist 誤変更を復元し identity をコミット (8ef161f3)。Date 修正は空きスロットで再開予定。
- 2026/11/30/(utc+9)/04/57/00: [amane](agents/list/amane.md)(v1) crash30-06..13 の8件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/57/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-06..13 の8件を起動 (8/8)。
- 2026/11/30/(utc+9)/04/59/05: [amane](agents/list/amane.md)(v1) crash30-14..18 の5件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/59/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-14..18 の5件を起動 (5/5)。
- 2026/11/30/(utc+9)/05/03/05: [amane](agents/list/amane.md)(v1) crash30-17 の中間報告を記録 (Promise 56 pass、cargo slot 待ち、source 未変更)。
- 2026/11/30/(utc+9)/05/06/38: [amane](agents/list/amane.md)(v1) crash30-08 の async-await merge-preview が完了 (a006e291)。テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/10/30: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview と log conflict 解消が完了。targeted tests は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/10/40: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了し、object_es2022_conformance 19/19 pass。残りテストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/11/56: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/12/39: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (66339123)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/13/07: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure 実装と4 tests を記録。cargo slot の結果待ち。
- 2026/11/30/(utc+9)/05/14/07: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted test は cargo slot 待ち。
- 2026/11/30/(utc+9)/05/14/17: [amane](agents/list/amane.md)(v1) crash30-08 の async_await_remaining targeted test 実行開始を記録。
- 2026/11/30/(utc+9)/05/14/27: [amane](agents/list/amane.md)(v1) crash30-11 の Function prototype 実装と7 tests を記録。初回 build/test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/15/01: [amane](agents/list/amane.md)(v1) crash30-10 の log 統合内容欠落なしを確認。full cargo suite 実行中。
- 2026/11/30/(utc+9)/05/17/18: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback 実装と8 tests を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/17/29: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了し、新規14/14 pass。追加テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/18/01: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* を実装 (45bd234a)。cargo check は slot 待ち。
- 2026/11/30/(utc+9)/05/21/01: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol @@toPrimitive/symbol key isolation 実装と5 tests を記録。symbol test は slot 待ち。
- 2026/11/30/(utc+9)/05/21/19: [amane](agents/list/amane.md)(v1) crash30-05 の Number/Math merge-preview が完了し、targeted 13/13 pass。full suite は slot で実行中。
- 2026/11/30/(utc+9)/05/21/30: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview と targeted tests を記録。full suite 実行中。
- 2026/11/30/(utc+9)/05/22/03: [amane](agents/list/amane.md)(v1) crash30-21 の post-split full Cargo を再実行開始。crash30-03 は baseline 後に Proxy suites を no-fail-fast で再実行予定。
- 2026/11/30/(utc+9)/05/22/29: [amane](agents/list/amane.md)(v1) crash30-02 の対象7スイート計97件が全通過。full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/25/26: [amane](agents/list/amane.md)(v1) crash30-17 の二重 session collision を報告。worktree/source は未変更、統合保留、指示待ち。
- 2026/11/30/(utc+9)/05/25/46: [amane](agents/list/amane.md)(v1) crash30-07 の function/class・generator async cross-regression を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/26/13: [amane](agents/list/amane.md)(v1) crash30-05 が full suite 923 passed / 13 failed (新規失敗なし) で完了。crash30-01 は対象87件通過、full suite 実行中。
- 2026/11/30/(utc+9)/05/26/48: [amane](agents/list/amane.md)(v1) crash30-17 の両 session が停止し、未コミット worktree を凍結。owner 決定と検証指示待ち。
- 2026/11/30/(utc+9)/05/27/08: [amane](agents/list/amane.md)(v1) crash30-06 の test-result log を記録 (af25b5fe)。既存 Array/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/28/14: [amane](agents/list/amane.md)(v1) crash30-13 の descriptor test 修正を記録。builtin_prototype_exposure 再実行中。
- 2026/11/30/(utc+9)/05/29/58: [amane](agents/list/amane.md)(v1) crash30-17 expanded run の E0308 3件を記録。collision のため未修正・凍結継続。
- 2026/11/30/(utc+9)/05/30/11: [amane](agents/list/amane.md)(v1) crash30-18 の async generator 回帰テストを記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/32/14: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview が完了 (8c83bdbd)。targeted green、full suite は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/05/32/44: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 coercion と builtin name/length 実装を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/05/33/01: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。BigInt 変換経路を保持し、tests は slot 待ち。
- 2026/11/30/(utc+9)/05/35/16: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 誤追記を報告。crash30-15 を停止し、main/source/log は未変更。
- 2026/11/30/(utc+9)/05/35/26: [amane](agents/list/amane.md)(v1) crash30-12 の focused test を記録 (cargo slot 待ち)。crash30-15 は停止済み。
- 2026/11/30/(utc+9)/05/36/13: [amane](agents/list/amane.md)(v1) crash30-11 の修正後 build/test を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/05/36/38: [amane](agents/list/amane.md)(v1) crash30-09 の targeted BigInt/TypedArray/Atomics 計61件が全通過。full suite は slot 待ち。
- 2026/11/30/(utc+9)/05/37/18: [amane](agents/list/amane.md)(v1) crash30-14 の新規/変更ファイル encoding 検査を記録。symbol test は slot で実行中。
- 2026/11/30/(utc+9)/05/41/09: [amane](agents/list/amane.md)(v1) crash30-17 が現状ツリーで E0308 3件の compile failed。二重 session のため凍結継続。
- 2026/11/30/(utc+9)/05/41/32: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。strict 23/23、full 933/13 (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/05/44/33: [amane](agents/list/amane.md)(v1) crash30-02 の targeted 97/97 green を記録。full suite の全失敗集合を確認中。
- 2026/11/30/(utc+9)/05/48/14: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted/unit green、full は canonical と同じ13失敗。pass 910→927 は新規17件。
- 2026/11/30/(utc+9)/05/49/32: [amane](agents/list/amane.md)(v1) crash30-21 の post-split build が stored_flags private による E0624 3件で失敗。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/05/52/12: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge commit 36024e41 を記録。full Cargo 実行中。
- 2026/11/30/(utc+9)/05/54/22: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。targeted 61件 green、full 919 passed / 12 failed、TypedArray 既存1失敗を解消。
- 2026/11/30/(utc+9)/05/56/47: [amane](agents/list/amane.md)(v1) crash30-13 の focused suite 14/14 green を記録。full crate regression 実行中。
- 2026/11/30/(utc+9)/05/58/14: [amane](agents/list/amane.md)(v1) crash30-18 の test helper borrow-checker 問題を記録。再テストは slot 待ち。
- 2026/11/30/(utc+9)/05/59/34: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了 (6f481edb)。targeted 87件、full 924 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/00/12: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/00/42: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が再発。凍結継続。crash30-21 の post-fix Cargo を再キューイング。
- 2026/11/30/(utc+9)/06/02/06: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了 (7984edba)。targeted 97件 green、full 930 passed / 12 failed、object_reflect 既存1失敗を解消。
- 2026/11/30/(utc+9)/06/04/46: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (36024e41)。対象48件 green、full 935 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/05/00: [amane](agents/list/amane.md)(v1) crash30-12 の修正後 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/06/34: [amane](agents/list/amane.md)(v1) crash30-11 の変更ファイル encoding 検査を記録。function_prototype test は slot 待ち。
- 2026/11/30/(utc+9)/06/10/03: [amane](agents/list/amane.md)(v1) crash30-14 の HashMap<u32,u32> 型修正を記録。symbol test 再実行中。
- 2026/11/30/(utc+9)/06/10/44: [amane](agents/list/amane.md)(v1) crash30-03 の targeted verification を記録 (Proxy 14/14、descriptor 24/24、Object 36/37、既存1失敗)。full suite 実行中。
- 2026/11/30/(utc+9)/06/14/01: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview が完了 (eb11825f)。targeted Proxy/descriptor green、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/14/29: [amane](agents/list/amane.md)(v1) crash30-21 の stored_flags E0624 は解消し、library はコンパイルOK。新規 test helper の E0597 を元 subagent に修正戻し。
- 2026/11/30/(utc+9)/06/18/07: [amane](agents/list/amane.md)(v1) crash30-08 の Cargo manifest パス誤りを記録。--manifest-path 指定で再実行待ち。
- 2026/11/30/(utc+9)/06/18/45: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16/builtin name-length 修正が完了 (9a3f97f6)。focused 8/8、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/19/14: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が3回発生。凍結継続。RegExp 再検証は slot 待ち。
- 2026/11/30/(utc+9)/06/19/36: [amane](agents/list/amane.md)(v1) crash30-12 の full suite を記録。cargo slot でコンパイル/実行中。
- 2026/11/30/(utc+9)/06/20/14: [amane](agents/list/amane.md)(v1) crash30-11 の test harness 修正を記録。function_prototype 再実行中。
- 2026/11/30/(utc+9)/06/20/30: [amane](agents/list/amane.md)(v1) crash30-18 の revised implementation を記録。async generator tests は slot 待ち。
- 2026/11/30/(utc+9)/06/23/05: [amane](agents/list/amane.md)(v1) crash30-21 の borrow 修正 5c6061f7 を受領。post-fix full Cargo を親側で再キューイング。
- 2026/11/30/(utc+9)/06/30/51: [amane](agents/list/amane.md)(v1) crash30-08 の async/await merge-preview が完了 (a006e291)。targeted 84件 + unit 424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/31/38: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback が完了 (01b11b7d)。focused 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/32/29: [amane](agents/list/amane.md)(v1) crash30-21 はコンパイル到達したが Proxy invariant 新規1失敗。baseline 5 + vm_property_split の6 targets failed。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/06/33/59: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure が完了 (5e29c619)。focused 14/14、full crate は Date 8件のみ失敗と報告。統合時に canonical 他失敗を再確認。
- 2026/11/30/(utc+9)/06/37/32: [amane](agents/list/amane.md)(v1) 追加20件の crash31 worktree を作成。Test262 follow-up 12件と残実装8件。
- 2026/11/30/(utc+9)/06/38/33: [amane](agents/list/amane.md)(v1) crash31 20件を hy4-flash-free で起動。crash30-11 の Function prototype 実装が完了し、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/44/17: [amane](agents/list/amane.md)(v1) crash30-15 の RegExp residual が完了 (fa75a2e8)。focused/既存 suites green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/46/03: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests を記録。cargo --lib は slot 待ち。
- 2026/11/30/(utc+9)/06/48/50: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* が完了 (e893b80e)。対象13件+lib424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/50/22: [amane](agents/list/amane.md)(v1) crash31-03 の TypedArray/DataView coercion/NewTarget prototype 修正を記録。改行差分ミスは復元済み、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/50/42: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect ES2022 follow-up を記録。Reflect.set/proto/trap/coercion を実装、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/51/24: [amane](agents/list/amane.md)(v1) crash31-10 の build/targeted/Test262 を1本に再キュー。cargo slot 待ち。
- 2026/11/30/(utc+9)/06/53/03: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol focused suite 22/22 green を記録。full regression 実行中。
- 2026/11/30/(utc+9)/06/56/21: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正を記録。focused Date は slot 待ち。
- 2026/11/30/(utc+9)/06/57/56: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 setup を記録。clean baseline build は slot 待ち。
- 2026/11/30/(utc+9)/06/58/15: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest/7 tests を記録 (87481025)。focused/full lib は slot 待ち。
- 2026/11/30/(utc+9)/06/58/39: [amane](agents/list/amane.md)(v1) crash31-05 の cargo check を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/00/27: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split を記録 (325b2f42)。276 variant golden test 追加、full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/01/44: [amane](agents/list/amane.md)(v1) crash31-18 の TypedArray subclass/SAB view tracking を記録。8 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/01/55: [amane](agents/list/amane.md)(v1) crash31-09 の module fixture resolution/namespace exotic を記録。build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/07/04/34: [amane](agents/list/amane.md)(v1) crash31-17 の toolchain 確認を記録。golden/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/06/57: [amane](agents/list/amane.md)(v1) crash31-04 の language Test262 分類と strict/eval/with/per-iteration 修正を記録。build/検証は slot 待ち。
- 2026/11/30/(utc+9)/07/07/32: [amane](agents/list/amane.md)(v1) crash31-16 の ClearPendingReturn 再実装を記録 (454f0cf8)。専用 cargo lock 使用と full suite 未完のため統合保留。
- 2026/11/30/(utc+9)/07/09/09: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/10/09: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation を記録。cargo/決定性検査は slot 待ち。
- 2026/11/30/(utc+9)/07/10/21: [amane](agents/list/amane.md)(v1) crash31-15 の ES2022 iterator protocol 実装を記録。6 regressions 追加、targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/07/11/47: [amane](agents/list/amane.md)(v1) crash31-17 の full verification を記録。次の cargo slot で待機中。
- 2026/11/30/(utc+9)/07/12/08: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod prototype dispatch 修正を記録。GC/Date 回帰4件追加、gc_stress は slot 待ち。
- 2026/11/30/(utc+9)/07/12/18: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt Test262 follow-up を記録。coercion/grammar/prototype 修正、9 regressions 追加、再検証は slot 待ち。
- 2026/11/30/(utc+9)/07/12/53: [amane](agents/list/amane.md)(v1) crash30-21 の Proxy invariant 修正を記録し post-fix Cargo を再キュー。crash31-01 の Object/Reflect follow-up を記録、rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/15/04: [amane](agents/list/amane.md)(v1) crash31-18 の workdir 誤り修正を記録。focused TypedArray subclass test は slot 待ち。
- 2026/11/30/(utc+9)/07/15/51: [amane](agents/list/amane.md)(v1) crash31-15 の regression 修正と関連 suite 通過を記録。iterator_conformance 再ビルドは slot 待ち。
- 2026/11/30/(utc+9)/07/17/25: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 follow-up を記録。coercion/UTF-16/descriptor 修正、run_file build は slot 待ち。
- 2026/11/30/(utc+9)/07/17/35: [amane](agents/list/amane.md)(v1) crash31-09 の to_js_string API 誤用修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/20/41: [amane](agents/list/amane.md)(v1) crash31-13 の Date focused tests 通過を記録。full crate suite は slot 待ち。
- 2026/11/30/(utc+9)/07/21/22: [amane](agents/list/amane.md)(v1) crash31-07 の Object fallback follow-up を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/07/21/34: [amane](agents/list/amane.md)(v1) crash31-06 の split(limit=0) 修正を記録。run_file rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/21/52: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect Test262 中間 delta を記録 (Proxy旧FAIL22件、Reflect17件解消)。regression suite 実行中。
- 2026/11/30/(utc+9)/07/22/30: [amane](agents/list/amane.md)(v1) crash31-05 の verification を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/23/40: [amane](agents/list/amane.md)(v1) crash31-03 の compile 修正を記録。combined verification は slot 待ち。
- 2026/11/30/(utc+9)/07/25/00: [amane](agents/list/amane.md)(v1) crash31-08 の collection build/test を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/26/24: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests が完了 (87481025)。focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/26/44: [amane](agents/list/amane.md)(v1) crash31-04 の language build/probes green と crash31-12 の Number/Math baseline/修正を記録。両方とも verification は slot 待ち。
- 2026/11/30/(utc+9)/07/27/32: [amane](agents/list/amane.md)(v1) crash31-15 の iterator protocol が完了 (fb55074f)。crash31-20 の manifest 2失敗を修正し、combined re-test/build は slot で実行中。
- 2026/11/30/(utc+9)/07/29/35: [amane](agents/list/amane.md)(v1) crash31-09 の run_file build 開始を記録。binary 完成後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/07/30/05: [amane](agents/list/amane.md)(v1) crash31-19 の deferred version check 完了を記録 (cargo/rustc 1.100.0)。最終 focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/31/17: [amane](agents/list/amane.md)(v1) crash31-17 の tuple Builtin pattern 修正を記録 (04b49541)。2回目 full Cargo は slot で実行中。
- 2026/11/30/(utc+9)/07/31/56: [amane](agents/list/amane.md)(v1) crash31-06 の build 待機と crash31-14 の gc_stress 17/17 を記録。crash31-14 は Date/unit 確認中。
- 2026/11/30/(utc+9)/07/33/42: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 follow-up を記録。length/hole/species/Array.of 修正、5 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/34/50: [amane](agents/list/amane.md)(v1) crash31-01 の has_property compile 修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-21 の property split post-fix verification が完了。vm_property_split 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-14 の regression 修正と final full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/40/29: [amane](agents/list/amane.md)(v1) crash31-20 の修正後 build 成功を記録。manifest re-test は slot 待ち。
- 2026/11/30/(utc+9)/07/43/10: [amane](agents/list/amane.md)(v1) crash31-18 の class constructor prototype 前提確認を記録。subclass regression は slot 待ち。
- 2026/11/30/(utc+9)/07/44/26: [amane](agents/list/amane.md)(v1) crash31-06 の zig cache workaround を記録 (0cc5a0a4)。build retry は slot 待ち。
- 2026/11/30/(utc+9)/07/44/56: [amane](agents/list/amane.md)(v1) crash31-10 の Test262 reports/handoff 準備を記録。regression verification は slot 待ち。
- 2026/11/30/(utc+9)/07/45/37: [amane](agents/list/amane.md)(v1) crash31-12 の Builtin 型不一致修正を記録。full cargo check は slot 待ち。
- 2026/11/30/(utc+9)/07/46/00: [amane](agents/list/amane.md)(v1) crash31-03 の workdir 修正と combined verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/07/46/49: [amane](agents/list/amane.md)(v1) crash31-07 の focused 14/14、crash31-11 の BigInt +20 pass、crash31-05 の verification 待ちを記録。
- 2026/11/30/(utc+9)/07/47/26: [amane](agents/list/amane.md)(v1) crash31-08 の修正後 build を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/50/15: [amane](agents/list/amane.md)(v1) crash31-13 の Date full retry と crash31-20 の system gcc workaround を記録。WSL HOME read-only は環境要因。
- 2026/11/30/(utc+9)/07/58/15: [amane](agents/list/amane.md)(v1) crash31-02 の zig cache 修正と verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/08/04/30: [amane](agents/list/amane.md)(v1) 現在の ES2022 状況を記録: 未達成。統合 baseline 910/13、crash30 検証済み17件、crash31 検証済み2件+進行中17件、現行 HEAD の Test262 再評価は未実施。
- 2026/11/30/(utc+9)/08/06/32: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 9 gains/機能回帰なしを記録。timeout 再実行と Rust targeted test は継続、Zig linker は環境 blocker。
- 2026/11/30/(utc+9)/08/07/05: [amane](agents/list/amane.md)(v1) crash31-17 の tuple pattern 静的検証と3回目 full run を記録。Zig cache は /tmp、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/08/01: [amane](agents/list/amane.md)(v1) crash31-09 の gcc rebuild を記録。完了後に targeted/Test262 module delta を実行。
- 2026/11/30/(utc+9)/08/08/30: [amane](agents/list/amane.md)(v1) crash31-01 の writable /tmp Zig cache 再キューを記録。rebuild 後に最終 verification 予定。
- 2026/11/30/(utc+9)/08/09/12: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 delta +9 pass/-9 fail を記録。実 regression なし、targeted Rust test は slot 待ち。
- 2026/11/30/(utc+9)/08/11/32: [amane](agents/list/amane.md)(v1) crash31-04 の targeted Rust test 再キューを記録。file-based log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/12/46: [amane](agents/list/amane.md)(v1) cargo slot の共有 /tmp/bin/cc race を process 専用 directory で修正。crash31-03/17/20 の再キュー状況を記録。
- 2026/11/30/(utc+9)/08/13/34: [amane](agents/list/amane.md)(v1) crash31-06 の combined verification commit c0040288 を記録。cargo slot 取得待ち。
- 2026/11/30/(utc+9)/08/14/14: [amane](agents/list/amane.md)(v1) crash31-09 の gcc build slot 内実行を記録。完了後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/08/16/14: [amane](agents/list/amane.md)(v1) crash31-11 の code changes 完了と cargo slot 待ちを記録。wrapper は bypass しない。
- 2026/11/30/(utc+9)/08/17/13: [amane](agents/list/amane.md)(v1) crash31-08 の slot 待ちと crash31-13 の isolated-cache full suite を記録。
- 2026/11/30/(utc+9)/08/19/43: [amane](agents/list/amane.md)(v1) crash31-05 の verification/Test262 delta run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-18/14 の writable Zig cache retry を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-02 の checkpoint 55833433 を記録。verification は cargo slot 待ち。
- 2026/11/30/(utc+9)/08/24/22: [amane](agents/list/amane.md)(v1) crash31-12 の toPrecision/MIN_VALUE bug 修正を記録。regression suite は slot で再実行中。
- 2026/11/30/(utc+9)/08/26/42: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 +175 pass/-175 fail を記録。borrow 修正済み、Rust suites は slot 待ち。
- 2026/11/30/(utc+9)/08/27/16: [amane](agents/list/amane.md)(v1) crash31-07 の verification 再キューを記録。worktree-local log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/29/17: [amane](agents/list/amane.md)(v1) crash31-09 の build green と targeted/Test262 module 実行を記録。
- 2026/11/30/(utc+9)/08/30/17: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正が完了 (044d44ee)。Date 10/10、full 921 passed / 4 failed、canonical Date 8件を解消。
- 2026/11/30/(utc+9)/08/31/55: [amane](agents/list/amane.md)(v1) crash31-04 の最終 targeted test 待機を記録。logs/summary は準備済み。
- 2026/11/30/(utc+9)/08/34/16: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect 修正が完了 (f1654de3)。新規5/5・既存Proxy14/14、Test262 旧FAIL Proxy22件/Reflect17件解消。
- 2026/11/30/(utc+9)/08/35/32: [amane](agents/list/amane.md)(v1) crash31-11 の diff review と build/test slot 待ちを記録。通過後に full regression/final Test262 を実行。
- 2026/11/30/(utc+9)/08/37/00: [amane](agents/list/amane.md)(v1) crash31-12 の regression 21/21 green を記録。Test262 post-fix run は slot 待ち。
- 2026/11/30/(utc+9)/08/38/13: [amane](agents/list/amane.md)(v1) crash31-20 の verification 16/16 green と両 example build 成功を記録。manifest generation は継続中。
- 2026/11/30/(utc+9)/08/38/58: [amane](agents/list/amane.md)(v1) crash31-17 の full 911 passed / 13 failed と exhaustive 1/1 を記録。pristine baseline と失敗集合を照合中。
- 2026/11/30/(utc+9)/08/40/33: [amane](agents/list/amane.md)(v1) crash31-02 の test helper compile error 修正を記録。verification は cargo slot で再キュー済み。
- 2026/11/30/(utc+9)/08/43/48: [amane](agents/list/amane.md)(v1) crash31-18 の debug run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/46/46: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 pass 50->484 と namespace descriptor/[[Delete]] 修正を記録。targeted test 後に最終 rebuild。
- 2026/11/30/(utc+9)/08/50/10: [amane](agents/list/amane.md)(v1) crash31-05 の verification 待機を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/08/53/26: [amane](agents/list/amane.md)(v1) crash31-06 の最終 verification commit c399969f を記録。build/tests/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/08/56/06: [amane](agents/list/amane.md)(v1) crash31-20 の JSON defect 修正を記録。final verification/manifest regeneration は slot 待ち。
- 2026/11/30/(utc+9)/08/58/39: [amane](agents/list/amane.md)(v1) crash31-09 の最終 verification キューを記録。tests/rebuild/Test262 は1 slot で実行予定。
- 2026/11/30/(utc+9)/08/59/11: [amane](agents/list/amane.md)(v1) crash31-11 の shadowing 修正を記録。final build/tests/regression は slot 待ち。
- 2026/11/30/(utc+9)/09/04/06: [amane](agents/list/amane.md)(v1) crash31-04 の strict-language 修正が完了 (57e5b836)。Rust 14/14、Test262 +9 pass/-9 fail、full suite は Zig 環境 blocker で未完。
- 2026/11/30/(utc+9)/09/06/20: [amane](agents/list/amane.md)(v1) crash31-12 の builtin descriptor/fallback/format 修正を記録。verification は slot 待ち。
- 2026/11/30/(utc+9)/09/08/41: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split が完了 (3dce8109)。split 911/13 vs pristine 910/13、失敗名完全一致、回帰なし。
- 2026/11/30/(utc+9)/09/13/07: [amane](agents/list/amane.md)(v1) crash31-07 の builtin own-property fallback が完了 (a0fa2388)。focused 14/14、full は baseline 13失敗のみ、Test262 実質 delta 0。
- 2026/11/30/(utc+9)/09/15/16: [amane](agents/list/amane.md)(v1) crash31-18 の dispatch 修正を記録。debug rerun は cargo slot で待機中。
- 2026/11/30/(utc+9)/09/16/53: [amane](agents/list/amane.md)(v1) crash31-03 の2回目修正と crash31-08 の最終 build/test 待機を記録。両方とも cargo slot で検証待ち。
- 2026/11/30/(utc+9)/09/18/39: [amane](agents/list/amane.md)(v1) crash31-02 の Test262/Rust verification 並列実行を記録。完了後に delta を報告。
- 2026/11/30/(utc+9)/09/19/29: [amane](agents/list/amane.md)(v1) crash31-14 の targeted suites green を記録。full-suite regression は slot 待ち。
- 2026/11/30/(utc+9)/09/21/07: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 +30 net を記録。最終 Rust confirmation は slot 待ち。
- 2026/11/30/(utc+9)/09/25/18: [amane](agents/list/amane.md)(v1) crash31-11 の最終 verification キューを記録。rebuild 後に Test262 を再実行。
- 2026/11/30/(utc+9)/09/33/51: [amane](agents/list/amane.md)(v1) crash31-06 の at/concat dispatch 修正を記録 (dee310ac)。再検証は slot 待ち。
- 2026/11/30/(utc+9)/09/37/25: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch が完了 (17a82a87)。gc_stress 17/17、date 8/8、full suite は既存 Proxy 1件のみ。
- 2026/11/30/(utc+9)/09/42/35: [amane](agents/list/amane.md)(v1) crash31-02 の full suite コンパイル中を記録。logs は draft 済み、完了後に最終化。
- 2026/11/30/(utc+9)/09/43/10: [amane](agents/list/amane.md)(v1) crash31-12 の builtin hasOwnProperty 修正と crash31-18 の focused suite 待機を記録。両方とも cargo slot で検証中。
- 2026/11/30/(utc+9)/09/47/09: [amane](agents/list/amane.md)(v1) crash31-09 の最終 Rust/Test262 rerun を記録。両方 green 後に commit/report。
- 2026/11/30/(utc+9)/09/51/43: [amane](agents/list/amane.md)(v1) crash31-11 の最終 spec fixes を記録。現行 best 43/11/23、Symbol/@@toPrimitive 6件解消を狙う。
- 2026/11/30/(utc+9)/09/54/53: [amane](agents/list/amane.md)(v1) crash31-20 の resolution 修正と crash31-06 の String +185/-185 delta を記録。focused/最終 verification は slot 待ち。
- 2026/11/30/(utc+9)/09/55/53: [amane](agents/list/amane.md)(v1) crash31-02 の outdated legacy expectation 修正を記録。full suite 再実行は slot 待ち。
- 2026/11/30/(utc+9)/09/56/38: [amane](agents/list/amane.md)(v1) crash31-12 の最終 Test262 と crash31-18 の full suite を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/10/03/41: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 485/218 (engine 182 / runner 35 / negative 1) を記録。targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/10/04/17: [amane](agents/list/amane.md)(v1) crash31-08 の build/test/full suite を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/10/07/57: [amane](agents/list/amane.md)(v1) crash31-03 の3回目修正 61267564 を記録。最終 build/suites/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/10/08/44: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt conformance が完了 (81abfa7a)。Test262 +23 pass、Rust 41件 green、full suite は既知5 target のみ。
- 2026/11/30/(utc+9)/10/10/03: [amane](agents/list/amane.md)(v1) crash31-02 の Array conformance が完了 (9076b7fb)。Test262 +30 net、Rust 22/22、full suite は baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/22/07: [amane](agents/list/amane.md)(v1) crash31-09 の targeted assertion 修正を記録。最終 rerun は slot 待ち、通過後に full suite/commit。
- 2026/11/30/(utc+9)/10/24/35: [amane](agents/list/amane.md)(v1) crash31 統合候補の branch tip/runtime commit/overlap を audit。Date/GC、Iterator、Atomics から serial integration を開始する方針を記録。
- 2026/11/30/(utc+9)/10/25/19: [amane](agents/list/amane.md)(v1) merge guard が untracked temp を dirty と誤判定したため merge を拒否。source 変更なし。tracked diff のみを見る判定へ修正。
- 2026/11/30/(utc+9)/10/25/42: [amane](agents/list/amane.md)(v1) merge guard の自己 cmdlog 追記を dirty 判定から除外。source 変更なし。
- 2026/11/30/(utc+9)/10/26/08: [amane](agents/list/amane.md)(v1) merge helper のログを試行後書きへ変更。crash31-05 Promise 完了を記録 (Test262 +21 pass、新規11件 green)。
- 2026/11/30/(utc+9)/06/51/22: [crash31-14](agents/list/crash31-14.md)(v1) セッション開始の identity 登録・専用 memory 準備・WSL slot 確認を記録。baseline cargo test は Cargo.toml パス誤りで失敗、再実行は slot 待ち。
- 2026/11/30/(utc+9)/07/05/00: [crash31-14](agents/list/crash31-14.md)(v1) DateMethod を is_proto_method() に追加し、Date.prototype.* の receiver 経路を復旧。gc_stress に決定論的回帰 2件、vm.rs に date_values stale idx 直接検証 1件を追加。slot 待ちで検証は継続。
- 2026/11/30/(utc+9)/07/10/00: [crash31-14](agents/list/crash31-14.md)(v1) 回帰 test を強化 (GC 跨ぎの Date 値、live/dead side table エントリ)。cargo slot は他 agent で渋滞中、検証待ち。
- 2026/11/30/(utc+9)/07/20/00: [crash31-14](agents/list/crash31-14.md)(v1) cargo test --test gc_stress が 17 passed / 0 failed。`regression_date_value_does_not_leak_across_reused_idx` を含む全 Date 回帰が green。unit test + date suite の追加検証は slot 待ち。
- 2026/11/30/(utc+9)/07/50/00: [crash31-14](agents/list/crash31-14.md)(v1) unit `gc_prunes_stale_date_value_idxs` 1/1、canonical `date` suite 8/8 pass (旧 8 failed を解消)。全 suite 回帰確認は slot 待ち。zig キャッシュは ReadOnlyFileSystem 回避のため ZIG_GLOBAL_CACHE_DIR=/tmp を使用。
- 2026/11/30/(utc+9)/08/05/00: [crash31-14](agents/list/crash31-14.md)(v1) 全 suite 完了: 425 unit + 全 integration green。唯一の失敗 `proxy_own_keys_trap_drives_keys_values_entries_and_forin` は他 worktree の baseline と同一の既存失敗で、Date 変更とは無関係。push せず完了。
- 2026/11/30/(utc+9)/10/27/07: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch/GC Date regression を serial merge。追記ログ conflict は両側保持で解決、統合ツリー検証は後続。
- 2026/11/30/(utc+9)/10/28/48: [amane](agents/list/amane.md)(v1) merge14 統合ツリーの GC/Date targeted verification を共有 cargo slot へキュー。2aa5f20 の検証結果は後続。
- 2026/11/30/(utc+9)/10/30/12: [amane](agents/list/amane.md)(v1) merge14 の runtime 一致を確認。crash31-13/15/19 の diff を review し、Date receiver binding -> Iterator -> Atomics の順で統合予定。
- 2026/11/30/(utc+9)/10/31/17: [amane](agents/list/amane.md)(v1) merge14 verification 初回ジョブが120秒 tool timeout で SIGTERM。source 変更なし、3600秒 timeout で再キュー。
- 2026/11/30/(utc+9)/10/31/25: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation が完了 (1e34c31e)。17/17、examples build OK、artifact hash/JSON を確認。engine semantics 変更なし。
- 2026/11/30/(utc+9)/10/31/40: [amane](agents/list/amane.md)(v1) crash31-06 の String ES2022 conformance が完了 (e1e0a705)。Test262 +185 pass/-185 fail、新規7/7・既存8/8、full は branch baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/32/04: [amane](agents/list/amane.md)(v1) crash31-20 manifest と crash31-06 String の最終検証/artifact 確認を記録するための commit。
- 2026/11/30/(utc+9)/10/32/41: [amane](agents/list/amane.md)(v1) crash31-20 の run_file negative observation と opt-in strict validation を review。既定 Test262 policy は不変、manifest hash/JSON 確認済み。
- 2026/11/30/(utc+9)/10/34/23: [amane](agents/list/amane.md)(v1) crash31-01 の Object/Reflect conformance が完了 (61334738)。focused 99/99、Test262 Object +422 pass、Reflect +27 pass、new fail 0。
- 2026/11/30/(utc+9)/10/34/47: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect 完了を記録。crash31-10 の Reflect.set は別実装で overlap するため、01 先行・10 は semantic conflict resolution 方針を確定。
- 2026/11/30/(utc+9)/10/35/44: [amane](agents/list/amane.md)(v1) crash31-13/15/19/01 の merge-tree conflict を予測。append log 4 file は両側保持 resolver、runtime conflict は停止方針を記録。
- 2026/11/30/(utc+9)/10/37/46: [amane](agents/list/amane.md)(v1) merge14 の統合検証が完了 (date 8/8、gc_stress 17/17、GC unit 1/1)。runtime 一致と初回 timeout 再実行解消を記録。
- 2026/11/30/(utc+9)/07/49/03: [crash31-13](agents/list/crash31-13.md) fixed canonical Date 8 failures: bind Builtin::DateMethod to receiver in Vm::get_member_recv (own fields + prototype chain); added date_methods_keep_their_receiver and es2022_deterministic_edges tests; updated date-time-conformance doc. Focused date suite 10/10 pass via crash30_cargo_slot.sh; full crate regression retry queued (first attempt hit transient zig cache link error).
- 2026/11/30/(utc+9)/07/49/21: [crash31-13](agents/list/crash31-13.md) commit 044d44ee on crash31/13-date-canonical (9 files, +154): receiver binding fix + 2 tests + doc + identity/log registration; no push.
- 2026/11/30/(utc+9)/08/29/22: [crash31-13](agents/list/crash31-13.md) verification (crash31-13): full crate suite 921 passed / 4 failed (43 targets) via crash30_cargo_slot.sh with isolated Zig cache; date 10/10 pass, canonical 8 fixed, no new regressions; remaining 4 failures are pre-existing canonical baseline targets.
- 2026/11/30/(utc+9)/10/38/29: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver binding を serial merge。追記4 file conflict は両側保持、merge14 dispatch との併存を確認。統合 Date suite は後続。
- 2026/11/30/(utc+9)/10/39/38: [amane](agents/list/amane.md)(v1) crash31-13 Date receiver binding を統合 (4d28d232)。date suite を共有 cargo slot で検証予定。
- 2026/11/30/(utc+9)/10/40/40: [amane](agents/list/amane.md)(v1) merge13 後の crash31-01/15/19/10 を merge-tree 予測。runtime auto-merge、Reflect.set は01/10の実装併存を統合後に確認する方針を記録。
- 2026/11/30/(utc+9)/10/44/46: [amane](agents/list/amane.md)(v1) crash31-01 runtime diff を事前 review。prototype/wrapper GC/descriptor を確認し、Reflect.set は crash31-10 実装を優先する統合方針、primitive coercion 2点を残存監査項目として記録。
- 2026/11/30/(utc+9)/11/14/32: [amane](agents/list/amane.md)(v1) crash31-02 Array runtime diff を review。species/hole/length を確認し、Array.of の this-constructor 未対応と length 安全弁を残存項目として記録。
- 2026/11/30/(utc+9)/11/16/41: [amane](agents/list/amane.md)(v1) merge13 の統合 date suite が10/10で完了。Date dispatch/receiver binding の併存を確認し、crash31-01 Object/Reflect 統合へ進む。


- 2026/11/30/(utc+9)/03/50/37: [shinonome](agents/list/shinonome.md)(v1) Starail runtime Object ES2022 残セマンティクス (branch object-remaining-conformance from a3720572): `Object.getOwnPropertyDescriptors` / `Object.fromEntries` を追加、ObjectCtor の ToObject ラッパ (side table + 各組み込み prototype)、ToPropertyDescriptor 検証、defineProperties の Symbol/非列挙対応、Object/Reflect の境界差、Proxy descriptor 完全化と不変条件を実装。`tests/object_es2022_conformance.rs` (19 tests, all green) 追加。ES2022 外の Object.groupBy (ES2024) / toSorted (ES2023) はスキップ。全テストで新規回帰なし (既存失敗のみ)。詳細: dev/bang-runtime/docs/object-es2022-conformance.md。

- 2026/11/30/(utc+9)/03/51/31: 訂正: Object ES2022 担当セッション名を [shinonome](agents/list/shinonome.md)(v1) から [tsukihana](agents/list/tsukihana.md)(v1) に改名 (既存 Supervisor と重複)。上書きした既存ファイルは HEAD から復旧。コード変更はなし。

- 2026/11/30/(utc+9)/06/00/49: [crash30-02](agents/list/crash30-02.md) object-remaining-conformance の merge-preview (7984edba) と両側保持の競合解消。object/descriptor 系 97 tests green、全 cargo は既存 date 8 失敗のみ。

- 2026/11/30/(utc+9)/07/25/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect ES2022 適合。ベースライン Object 1567 pass / 1760 fail / 84 skip、Reflect 41 pass / 49 fail / 63 skip。暗黙の Object.prototype 継承 (`lookup_proto`) / Reflect.set receiver / OrdinarySetPrototypeOf SameValue / Reflect 引数 TypeError / ToPropertyKey / Object.assign ToObject を修正。`tests/object_t262_semantics.rs` (9 tests) と分類レポートを追加。

- 2026/11/30/(utc+9)/10/22/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect 最終検証完了。低メモリランナー同条件で Object 1567→1989 pass (1760→1338 fail、+422)、Reflect 41→68 pass (49→22 fail、+27)、skip 不変。暗黙の Object.prototype 継承 (`lookup_proto`) が最大レバレッジ (旧 Object 失敗の 684 件が `undefined is not a function`)。Reflect.set receiver / setPrototypeOf SameValue / 引数 TypeError / ToPropertyKey / Object.assign ToObject / Object.prototype の [[Prototype]]=null を修正。`tests/object_t262_semantics.rs` 9 件追加、focused Rust 99 passed / 0 failed。未修正ブロッカー: Proxy trap 例外の `false` 化とハーネス assert.throws の Test262Error 判定。詳細: dev/bang-runtime/docs/object-reflect-t262-crash31-01.md。push せず。
- 2026/11/30/(utc+9)/11/17/19: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect conformance を serial merge。crash30-02 base/identity を含み、追記4 file conflict は両側保持。Date 修正との併存を確認、統合 Object/Reflect 検証は後続。
- 2026/11/30/(utc+9)/11/18/15: [amane](agents/list/amane.md)(v1) crash31-08 Collection (+273 pass) と crash31-12 Number/Math (+87 pass) の最終検証を記録。focused 9/9・23/23、full は各 branch baseline 失敗のみ。
- 2026/11/30/(utc+9)/11/18/41: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass/SAB view tracking が完了 (933e5161)。focused 8/8、lib 424/424、full は branch baseline Date 8失敗のみ。
- 2026/11/30/(utc+9)/11/18/54: [amane](agents/list/amane.md)(v1) crash31-01 を統合 (069aeec0)。Object/Reflect/descriptor focused suites を検証予定。crash31-08/12/18 の最終結果も記録。
- 2026/11/30/(utc+9)/11/19/59: [amane](agents/list/amane.md)(v1) merge01 の統合 Object/Reflect/descriptor suites が78/78で完了。crash31-10 Proxy/Reflect diff を reviewし、reflect_set/trap callability は採用、Reflect target 検査は01の Object 要求を保持する統合手順を記録。
- 2026/11/30/(utc+9)/07/26/01: [crash31-15](agents/list/crash31-15.md)(v1) Starail runtime ES2022 iterator protocol 残課題修正 (branch crash31/15-iterator-protocol、起点 fa1d97c3)。vm.rs に GetMethod / GetIterator / IteratorStep / IteratorClose の共通 helper を追加し、for-of・分割代入・yield*・async next を接続。next()/return() 結果の Object 検証、done の ToBoolean 解釈、呼出不可メソッドの catchable TypeError、空配列パターンの IteratorClose を実装。tests/iterator_conformance.rs に6件回帰追加 (17/17 green)。ES2025 Iterator helpers は未変更。詳細は dev/bang-runtime/docs/iterator-protocol-residual.md。
- 2026/11/30/(utc+9)/07/26/31: [crash31-15](agents/list/crash31-15.md)(v1) commit fb55074f (crash31/15-iterator-protocol): ES2022 iterator protocol residual fix recorded.
- 2026/11/30/(utc+9)/11/20/30: [amane](agents/list/amane.md)(v1) crash31-15 iterator protocol を serial merge。追記4 file conflict は両側保持、GetIterator/IteratorClose と Date/Object 変更の併存を確認。統合 iterator suite は後続。
- 2026/11/30/(utc+9)/11/20/59: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance が完了 (91750552)。targeted 43/43、Test262 +42 pass/-42 fail、残存は主に ES2022 対象外。
- 2026/11/30/(utc+9)/11/21/10: [amane](agents/list/amane.md)(v1) crash31-15 を統合 (9d30c4b7)。iterator/related 7 suites を検証予定。crash31-03 TypedArray/DataView 最終結果も記録。
- 2026/11/30/(utc+9)/11/21/39: [amane](agents/list/amane.md)(v1) crash31-03/18 の TypedArrayFrom/Of overlap を review。03->18の順で統合し、subclass construction と03の coercion/species 修正を併合する方針を記録。
- 2026/11/30/(utc+9)/11/22/17: [amane](agents/list/amane.md)(v1) merge15 の iterator/related 7 suites が86/86で完了。Date/Object/Reflect との回帰なし、crash31-19 Atomics 統合へ進む。
- 2026/11/30/(utc+9)/06/56/57: [crash31-19](agents/list/crash31-19.md)(v1) Atomics 系ドキュメントを `atomics-deviations.md` に統合 (正本)。`atomics-wait-semantics.md` を superseded とし `atomics-full.md` に正本参照を追記。許容逸脱 A/B/C/D/E/F/I の回帰テスト7件を追加 (ランタイム意味論変更なし)。検証は cargo slot 混雑のため再キュー中。
- 2026/11/30/(utc+9)/07/24/55: [crash31-19](agents/list/crash31-19.md)(v1) commit `87481025` の検証結果: focused `deviation_*` 7/7 pass、full lib 431 passed / 0 failed (cargo slot 経由、専用 target `/mnt/e/starail-target-crash31-19-atomics-deviation`)。新規 warning なし。
- 2026/11/30/(utc+9)/11/22/46: [amane](agents/list/amane.md)(v1) crash31-19 Atomics deviation manifest/tests を serial merge。runtime behavior 変更なし、追記4 file conflict は両側保持。統合 lib/focused 検証は後続。
- 2026/11/30/(utc+9)/11/23/15: [amane](agents/list/amane.md)(v1) crash31-19 を統合 (bca1e601)。full lib test をキューし、Atomics deviation と既存 merge の unit 回帰を確認予定。
- 2026/11/30/(utc+9)/11/24/10: [amane](agents/list/amane.md)(v1) merge19 の full lib が432/432で完了。remaining merge-tree を予測し、Proxy10/BigInt11/fallback07/TypedArray03 の runtime conflict を記録。
- 2026/11/30/(utc+9)/04/55/33: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03 専用記憶を作成し、proxy-remaining-conformance マージ検証の初期ログを記録
﻿# CHANGELOG
## 2026/11/30/(utc+9)/03/40/00 [kagetsu](agents/list/kagetsu.md) - proxy-remaining-conformance
- `src/vm.rs`: Proxy の IsCallable を target に依存 (再帰)、`typeof` 判定を `type_name` に統一、call/construct で非 callable target を明示 TypeError 化。
- `src/vm.rs`: getOwnPropertyDescriptor trap で ToPropertyDescriptor の get/set callable 検証を追加。`instanceof` を Proxy の [[GetPrototypeOf]] / [[Get]] 経由にし revocation で catch 可能な TypeError。
- `tests/proxy_remaining_conformance.rs` 新規追加 (7 tests)。`proxy_conformance` と合わせ 14/14 pass。既存失敗 13 件は起点 a3720572 と同一 (新規回帰なし)。
- `dev/bang-runtime/docs/proxy-remaining-conformance.md` 引継ぎメモ追加。起点 integration-round2 @ a3720572、branch proxy-remaining-conformance。push なし。
- commit `041afd1f`: 9 files changed, 324 insertions(+), 40 deletions(-). branch proxy-remaining-conformance (no push).
- 2026/11/30/(utc+9)/06/13/11: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03: proxy-remaining-conformance を merge-preview 統合。4件のログ conflict を追記型で解消し、両 descriptor check (既存 invalid descriptor + source accessor callable) を保持。対象テストは proxy 14/14・descriptor 24/24・object 36/37 (1件は起点既知失敗)、full cargo も slot で検証
- 2026/11/30/(utc+9)/06/46/01: [crash31-10](agents/list/crash31-10.md)(v1) crash31-10: Test262 Proxy/Reflect ES2022 fixes. vm.rs: Reflect.set receiver (ES2022 9.1.9) via new Vm::reflect_set, set_prototype_of SameValue(V,current)->true, Proxy non-callable trap -> TypeError, Reflect.get/has/deleteProperty RequireObjectCoercible. New tests/proxy_reflect_es2022.rs (5 tests) + handoff doc. Build/test queued on shared cargo slot (not yet verified). base eb11825f, branch crash31/10-proxy-reflect-t262, no push.- 2026/11/30/(utc+9)/06/49/10: [crash31-10](agents/list/crash31-10.md)(v1) follow-up: Reflect.set step 4.d falls through to 9.1.9 step 5 receiver descriptor checks (accessor / non-writable receiver returns false). commit 6899d8fc; build/test still queued on shared slot.
- 2026/11/30/(utc+9)/07/55/00: [crash31-10](agents/list/crash31-10.md)(v1) Test262 Proxy/Reflect run recorded (reports/crash31-10): Proxy 213 pass / 74 fail / 24 skip, Reflect 36 pass / 54 fail / 63 skip. 22 Proxy + 17 Reflect prior FAIL cases resolved; fix test helper Rc borrow; retry verification via slot.
- 2026/11/30/(utc+9)/08/10/00: [crash31-10](agents/list/crash31-10.md)(v1) verification complete via shared slot: run_file build OK; proxy_reflect_es2022 5/5, proxy_conformance 7/7, proxy_remaining_conformance 7/7, object_reflect_conformance 19/20 (one pre-existing entries failure). Final handoff doc updated. no push.
- 2026/11/30/(utc+9)/11/27/12: [amane](agents/list/amane.md)(v1) crash31-10 Proxy/Reflect follow-up を serial merge。Object01 target 検査と Proxy10 reflect_set/trap callability を併合、未参照 reflect_set_value を削除。統合 suites は後続。
- 2026/11/30/(utc+9)/11/27/50: [amane](agents/list/amane.md)(v1) crash31-10 を統合 (310cb1b0)。Proxy/Reflect/Object 7 suites を検証予定。reflect_set と Object01 target 検査を併合。
- 2026/11/30/(utc+9)/11/29/19: [amane](agents/list/amane.md)(v1) merge10 の Proxy/Reflect/Object suites が80/80で完了。crash31-11 BigInt diff を reviewし、Object01 wrapper side table を優先、Function global 重複回避のため crash30/11 を先行統合する方針。
- 2026/11/30/(utc+9)/06/35/41: [crash30-11](agents/list/crash30-11.md)(v1) crash30 task 11: global Function / Function.prototype / 組込み関数の own name-length ディスクリプタ / builtin prototype 公開の基盤を実装。新規テスト7件 (7/7 green)。`cargo test -j 1 --no-fail-fast` は 917 passed / 13 failed (既存 baseline と一致、回帰なし)。
- 2026/11/30/(utc+9)/11/30/46: [amane](agents/list/amane.md)(v1) crash30-11 Function global/prototype を serial merge。Proxy/Function prototype-chain arm を併合、BigInt11 の minimal Function 重複を回避。統合 function suite は後続。
- 2026/11/30/(utc+9)/11/31/24: [amane](agents/list/amane.md)(v1) crash30-11 を統合 (724a9b87)。Function/builtin/Object/Proxy 5 suites を検証予定。BigInt11 の Function 重複を回避。
- 2026/11/30/(utc+9)/11/35/55: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance が完了 (f93f6ff8)。targeted 97/97、Test262 module pass 50->485、残存218件を分類。
- 2026/11/30/(utc+9)/11/38/28: [amane](agents/list/amane.md)(v1) Function11 統合失敗2件を修正し57/57で確認。Object.prototype tag を維持し Function.prototype builtin tag を先行返却、Builtin/Method own descriptor/ownKeys 経路を復旧。
- 2026/11/30/(utc+9)/03/28/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性作業開始 (branch bigint-conformance、起点 integration-round2 @ a3720572)。以降この名で記録する。
- 2026/11/30/(utc+9)/03/45/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性完成 (branch bigint-conformance、起点 integration-round2 @ a3720572)。厳格 StringToBigInt / ToBigInt(ToPrimitive) / BigInt の符号・ゼロ規則 / `**` べき乗と負指数 RangeError / BigInt↔Number 正確比較 / asIntN/asUintN ToIndex と巨大 bits 対応 / BigInt.prototype.toString・valueOf・toLocaleString と descriptor 公開 / TypedArray・DataView 連携。tests/bigint_conformance.rs 19 件追加、cargo test lib 424 + integration 全件 green (5 ターゲットは起点と同一失敗で回帰なし)。低メモリ (CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 / -j 1)。詳細は dev/bang-runtime/docs/bigint-conformance.md。
- 2026/11/30/(utc+9)/03/46/00: [kuzunoha](agents/list/kuzunoha.md)(v1) commit f3e09ca9 (BigInt conformance 実装 + 19 tests + docs + identity/logs)。push なし。
- 2026/11/30/(utc+9)/11/41/07: [amane](agents/list/amane.md)(v1) crash31-11 BigInt conformance を serial merge。Object01 wrapper side table を主にし、BigInt coercion/@@toPrimitive を併合。minimal Function を削除し BigInt prototype を full Function へ接続。
- 2026/11/30/(utc+9)/11/42/07: [amane](agents/list/amane.md)(v1) crash31-11 を統合 (6fcb770a)。BigInt/Function/Object/TypedArray 8 suites を検証予定。wrapper side table と full Function を併合。
- 2026/11/30/(utc+9)/11/46/18: [amane](agents/list/amane.md)(v1) BigInt11 ObjectCtor の余分な brace を削除。再検証は109 pass / 1 known baseline fail、新規回帰なし。typed_array_static_from_and_of は crash31-03 で解消予定。
- 2026/11/30/(utc+9)/04/59/10: [crash30-06(v1)] identity registered and dedicated memory prepared (commit d13e934c)
## 2026/11/30/(utc+9)/03/52/33 [kozue](agents/list/kozue.md) - array-conformance-remaining
- Starail runtime: `Array.from` / `Array.fromAsync` (async iterator + async mapfn + Promise reaction ステートマシン) を追加。
- Starail runtime: species を真の `Symbol.species` 優先へ改善、array-like 汎用 length 強制、live hole/iteration セマンティクス、sort/copyWithin/fill/reverse の端数処理を改善。
- `tests/array_conformance_remaining.rs` (8 tests) と `agents/docs/array-conformance-remaining.md` を追加。
- 検証: array_conformance 9/9 + array_conformance_remaining 8/8。全 suite の既存 5 目標失敗は起点と同一。
- commit hash は `git log` の最新エントリを参照 (通常どおり追記専用)。
- 2026/11/30/(utc+9)/05/13/16: [crash30-06(v1)] merge-preview array-conformance-remaining: resolved vm.rs species conflict (genuine Symbol.species + string-key fallback + constructor guard preserved) and append-only log conflicts (full HEAD history + kozue unique sections, LF restored)
- 2026/11/30/(utc+9)/05/26/52: [crash30-06(v1)] array_conformance_remaining targeted test 8/8 pass via crash30 build slot; species + constructor guard resolution verified (commit af25b5fe)
- 2026/11/30/(utc+9)/05/46/32: [crash30-06(v1)] verification via crash30 build slot: array_conformance 9/9 + array_conformance_remaining 8/8 pass; full cargo --no-fail-fast 13 failures exactly matching canonical baseline (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1), no new regressions
- 2026/11/30/(utc+9)/08/10/00: [crash31-02(v1)] setup + Test262 Array runner: crash31-02 identity/memory, test262-array.sh (Array + ArrayIteratorPrototype, ES2023+ toSorted/toReversed/toSpliced/with excluded via T262_EXCLUDE), common runner opt-in exclude support, baseline report 1396 pass / 1336 fail / 378 skip, failure classification doc (150 areas / root-cause triage).
- 2026/11/30/(utc+9)/09/10/00: [crash31-02(v1)] ES2022 Array semantics: ArraySetLength via arr.length assignment (ToUint32/ToLength + RangeError; growth uses holes), Array.of builtin, includes/find/findLast/findLastIndex visit holes via Get, ArraySpeciesCreate propagates Get errors and falls back to intrinsic %Array% instead of a shadowable global. New tests/array_t262_regressions.rs (5 tests). Test262 Array 1396/1336/378 -> 1426/1306/378 (+30 net, 31 fixed / 1 exposed). Array suites 9/9 + 8/8 + 5/5 pass via crash30 cargo slot with unique target. Commits 55833433, de89a32a.
- 2026/11/30/(utc+9)/09/40/00: [crash31-02(v1)] full cargo test -j 1 --no-fail-fast via crash30 slot: lib 424/424 green; only the 5 canonical baseline targets still fail (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1 = 13), no new regressions. Corrected outdated lib expectation (findLastIndex on a hole now 1 per ES2022). Final commit (logs + expectation) recorded by git log.
- 2026/11/30/(utc+9)/11/47/10: [amane](agents/list/amane.md)(v1) crash31-02 Array conformance を serial merge。Array.of/length/species/hole を統合、追記4 file conflict は両側保持。統合 Array/Object suites は後続。
- 2026/11/30/(utc+9)/11/47/54: [amane](agents/list/amane.md)(v1) crash31-02 を統合 (5b18f142)。Array/Object/Iterator 6 suites を検証予定。
- 2026/11/30/(utc+9)/11/49/19: [amane](agents/list/amane.md)(v1) Array02 の統合6 suites が78/78で完了。BigInt/Function/Object/Iterator との回帰なし、strict04 統合へ進む。
- 2026/11/30/(utc+9)/04/58/50: [crash30-10](agents/list/crash30-10.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。

## 2026/11/30/(utc+9)/02/40/00 [mizuho](agents/list/mizuho.md) - strict/eval/with worktree init

- 新規 worktree \strict-eval-with\ (base 2cdf30ab)。strict/eval/with 信義完善への準備。


## 2026/11/30/(utc+9)/03/20/00 [mizuho](agents/list/mizuho.md) - strict/eval/with semantics

- src/ast.rs / src/parser.rs: Stmt::With 追加、oxc WithStatement 変換。
- src/compiler.rs: with の early error (strict) と WithEnter/WithLeave 生成、delete <識別子> の strict early error、strict 継承 (compile_with_strict / compile_function_body)。
- src/vm.rs: オブジェクト環境レコード (with_obj) による Load/Store/Delete 解決、strict rguments.callee poison-pill、直接/間接 eval の strict 継承・非文字列 Identity・捕捉可能 SyntaxError。
- 	ests/strict_eval_with.rs 追加 (23 tests, 23 green)。docs/strict-eval-with.md 追加。
- 2026/11/30/(utc+9)/04/21/44: [shizuru](agents/list/shizuru.md)(v1) identity 訂正 (mizuho -> shizuru)。strict/eval/with conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/05/00/53: [crash30-10](agents/list/crash30-10.md)(v1) merge-preview `strict-eval-with` (shizuru / 7c7c98f2) onto `f986fe23`: resolve append-only log conflicts by keeping current base and appending theirs-only sections (Symbol/Iterator/Object.create/Generator retained); add `tests/strict_eval_with.rs`.
- 2026/11/30/(utc+9)/05/41/01: [crash30-10](agents/list/crash30-10.md)(v1) full cargo (slot, unique target): 933 passed / 13 failed — 13 failures are the known canonical baseline (date x8, gc_stress x1, object_reflect_conformance x1, test262_harness x2, typedarray_conformance x1); strict_eval_with 23/23 green, no regressions from merge.
- 2026/11/30/(utc+9)/06/41/00: [crash31-04](agents/list/crash31-04.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。
- 2026/11/30/(utc+9)/08/35/00: [crash31-04](agents/list/crash31-04.md)(v1) strict-language lane 実装: compiler.rs に strict early error validator (予約名/eval・arguments 束縛・重複仮引数、strict 継承)、with/eval 完了値、for-in/of per-iteration env の後始末を追加。tests/strict_language.rs (14 tests) と Test262 language 6 subsets の baseline/after レポート・分類を追加。pass 1465→1474 (+9)、新規 regression なし。
- 2026/11/30/(utc+9)/11/51/41: [amane](agents/list/amane.md)(v1) crash31-04 strict-language conformance を serial merge。Function/eval conflict を両側保持で解決し、strict early-error/completion を統合。統合 strict suites は後続。
- 2026/11/30/(utc+9)/11/52/37: [amane](agents/list/amane.md)(v1) crash31-04 を統合 (703ce251)。strict/eval/Function/Iterator 5 suites を検証予定。
- 2026/11/30/(utc+9)/11/53/49: [amane](agents/list/amane.md)(v1) strict04 の統合5 suites が69/69で完了。Function/eval/Iterator との回帰なし、fallback07 統合へ進む。
- 2026/11/30/(utc+9)/05/02/00: [crash30-12](agents/list/crash30-12.md)(v1) crash30 task 12 (object-prototype-fallback) 着手。base f986fe23。
- 2026/11/30/(utc+9)/06/30/03: [crash30-12](agents/list/crash30-12.md)(v1) Object literal の既定 Object.prototype フォールバックと null-prototype 境界を修正。組み込み関数値 (Builtin/Method) が Function/Object prototype へ到達するよう補完。focused test 9件追加。cargo test --no-fail-fast = 919 passed / 13 failed (13件は既知 baseline、新規回帰なし)。
- commit 01b11b7d: crash30-12 object-prototype-fallback (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/06/40/00: [crash31-07](agents/list/crash31-07.md)(v1) crash31 task 07 (object-fallback-t262) 着手。base crash30/12 @ 01b11b7d。
- commit a0fa2388: crash31-07 builtin function own-property fallback + Test262 Object/Function subset (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/11/55/55: [amane](agents/list/amane.md)(v1) crash31-07 builtin own-property fallback を serial merge。wrapper/builtin own side table を併存、effective_proto/builtin_function_member を統合。統合 Object/Function suites は後続。
- 2026/11/30/(utc+9)/11/56/32: [amane](agents/list/amane.md)(v1) crash31-07 を統合 (573c2a22)。Object/Function/builtin 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/12/58: [amane](agents/list/amane.md)(v1) fallback07 の Builtin/Method Function surface を修正。user own property 限定早期 return、name/length/constructor、Object.prototype Method 束縛、既存 Method arm の fallback 委譲を復元し、Object.create.length 期待をES2022の2へ修正。6 suites 83/83で確認。
- 2026/11/30/(utc+9)/04/54/21: [crash30-05](agents/list/crash30-05.md)(v1) crash30 task 05 セッション初期セットアップ。identity/専用記憶/agentslist/cmdlog を追記 (既存の途中変更は保持)。

## 2026/11/30/(utc+9)/03/55/00 [yayoi](agents/list/yayoi.md)(v1) - number-math-conformance

- `gc.rs`: ES2022 の Math 全関数 / Number 静的・prototype メソッドの Builtin 追加、`name()` / `is_proto_method()` 更新。
- `vm.rs`: ToNumber 文字列解釈 (`Infinity` / `0x` 等) 改善と完全 ToNumber (`to_number_full`)、Math 全関数 (丸め / ±0 / NaN / Infinity / pow / hypot / imul / clz32 / fround / random 等)、Number 定数・静的メソッド・prototype メソッド (toString(radix)/toFixed/toExponential/toPrecision/valueOf)、ディスクリプタ公開、`new Number()` ラッパー、`Math[Symbol.toStringTag]`。
- `tests/number_math_conformance.rs` 新規追加 (13 tests、全 green)。全体回帰はベース既存の失敗のみ (date / gc_stress / object_reflect / test262_harness / typedarray)。
- 2026/11/30/(utc+9)/05/20/36: [crash30-05](agents/list/crash30-05.md)(v1) number-math merge の対象テスト 13/13 green を記録。全体 cargo (--no-fail-fast) を slot 経由で実行中。
- 2026/11/30/(utc+9)/05/25/17: [crash30-05](agents/list/crash30-05.md)(v1) number-math-conformance merge preview 完了。BigInt/Number ヘルパー併存を確認、4つの append-only ログ競合を両側保持で解消。対象 13/13 green、全体 923 passed / 13 failed (既存ベースラインと同一、新規失敗なし)。commit bea04c4f / 2a9ac5b6。

## 2026/11/30/(utc+9)/07/22/00 [crash31-12](agents/list/crash31-12.md)(v1) - Number/Math Test262

- Add `dev/bang-runtime/scripts/test262-number-math.sh` and
  `reports/test262-number-math.md` baseline: 398 pass / 214 fail / 55 skip on
  `built-ins/Number` + `built-ins/Math` (corpus 4e4505c3).
- `gc.rs`: add `GlobalIsFinite` / `GlobalIsNaN` builtins for the ES2022 global
  numeric helpers; `name` / `operation` mappings updated.
- `vm.rs`: synthesise own `name` / `length` descriptors for builtin functions
  (`builtin_length` table), fix non-configurable `delete`, initialise
  `Number.prototype.[[NumberData]]` to +0, bind global `parseInt` / `parseFloat`
  / `isFinite` / `isNaN`, fix `Number.MIN_VALUE` (2^-1074), `Number("+0x..")`,
  `Math.pow(±1, ±∞)`, `Math.round` edge cases, all-argument coercion in
  `Math.min` / `Math.max`, and exact significant-digit rounding plus argument
  validation in `toExponential` / `toPrecision`.
- `tests/number_math_conformance.rs`: add 8 Test262-derived regression tests.
- `reports/test262-number-math-classification.md`: baseline failure classes and
  out-of-scope ES2023+/runner-gap classification.

## 2026/11/30/(utc+9)/10/50/00 [crash31-12](agents/list/crash31-12.md)(v1) - verification

- Focused `number_math_conformance` 23/23 green (10 new tests).
- Test262 Number/Math final: 485 pass / 127 fail / 55 skip (baseline 398/214/55;
  +87 pass, -87 fail).
- Full cargo suite: 933 pass / 13 fail / 44 targets; 13 failures match base
  canonical set; no regressions.
- 2026/11/30/(utc+9)/12/16/00: [amane](agents/list/amane.md)(v1) crash31-12 Number/Math conformance を serial merge。BigInt/Number prototype/primitive を併合し、Builtin arity を Number/Math 補正+既存 fallback で統一。統合 suites は後続。
- 2026/11/30/(utc+9)/12/16/37: [amane](agents/list/amane.md)(v1) crash31-12 を統合 (1decc2d5)。Number/Math/Function/BigInt/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/24/44: [amane](agents/list/amane.md)(v1) Number12 の Builtin/Method descriptor name を function_name() へ統一し、null-prototype hasOwnProperty fallback と Builtin user property delete を修正。Function Promise 誤表示と fallback 3件を解消、5 suites 74/74で確認。

## 2026/11/30/(utc+9)/06/17/36 [crash30-16](agents/list/crash30-16.md) - crash30/16-string-utf16 (base f986fe23)

- String UTF-16 residual: String.prototype charAt/charCodeAt/codePointAt now coerce receiver via RequireObjectCoercible+ToString (custom toString respected) and position via ToNumber/ToIntegerOrInfinity (Symbol/BigInt TypeError, arrays/objects ToPrimitive); lone-surrogate code-unit paths preserved; fromCharCode/fromCodePoint argument coercion aligned. No ES2024 isWellFormed/toWellFormed.
- Builtin name/length: added Builtin::arity(); Value::Builtin/Value::Method expose name/length as non-writable, non-enumerable, configurable own data properties (incl. bound methods and Object.getOwnPropertyNames); Object.getOwnPropertyDescriptor routes these values through builtin_own_data.
- Tests: dev/bang-runtime/crates/starail-engine/tests/string_utf16_residual.rs (8 tests) all green. Full cargo test -j 1 --no-fail-fast: 13 failures in the same 5 baseline targets (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1) - no new regressions.
- Docs: dev/bang-runtime/docs/string-utf16-residual.md. All cargo via crash30 slot script with unique target /mnt/e/starail-target-crash30-16-string-utf16. No push.
- [2026/11/30/(utc+9)/06/18/04] commit 9a3f97f6 (crash30/16-string-utf16): crash30-16 String UTF-16 coercion / builtin name-length descriptors + 8 focused tests + identity/logs.

## 2026/11/30/(utc+9)/06/56/50 [crash31-06](agents/list/crash31-06.md) - session setup

- Registered identity crash31-06 (v1), self-intro `agents/list/crash31-06.md`, dedicated memory `.agents/memory/crash31-06.md`, append-only logs. Branch `crash31/06-string-t262` @ base `9a179c62`. Unique target `/mnt/e/starail-target-crash31-06-string-t262`; all cargo via crash30 slot. ES2024 isWellFormed/toWellFormed out of scope. No push.

## 2026/11/30/(utc+9)/07/17/05 [crash31-06](agents/list/crash31-06.md) - String ES2022 implementation (verification pending)

- String Test262 baseline captured with base-commit `run_file`: 521 pass / 619 fail / 83 skip. Failure classification recorded in `dev/bang-runtime/docs/string-t262.md`.
- Engine: String.prototype receiver coercion (RequireObjectCoercible + ToString, Symbol TypeError), UTF-16 code-unit semantics for at/startsWith/endsWith/pad*/repeat/trim*/split, ToIntegerOrInfinity/Symbol-safe numeric args, ToUint32 split limit, ES2022 builtin `length` values (fromCharCode 1, padStart/padEnd 1). ES2024 isWellFormed/toWellFormed untouched.
- Tests: new `tests/string_t262_semantics.rs` (7 tests); updated arity expectation in `tests/string_utf16_residual.rs`. Verification still queued on the crash30 cargo slot.

## 2026/11/30/(utc+9)/07/21/07 [crash31-06](agents/list/crash31-06.md) - split limit=0 guard

- `String.prototype.split` no longer injects a `[""]` element when the computed limit is 0 (ES2022 `lim = ToUint32(limit)`). Verification pending.

## 2026/11/30/(utc+9)/08/52/33 [crash31-06](agents/list/crash31-06.md) - argument ToString coercion + test expectation fixes

- `to_string_arg_units` now routes object arguments through ToPrimitive(hint string), so custom `toString` is honoured for String method arguments (spec ToString).
- Regression test rewritten to use `String.prototype.<m>.call(obj, ...)`; corrected endsWith endPosition and split-limit expectations. Full suite confirmed the 13 pre-existing baseline failures only (no new engine regressions).

## 2026/11/30/(utc+9)/09/32/50 [crash31-06](agents/list/crash31-06.md) - String.prototype at/concat call dispatch

- Added `StrAt` and `StrConcat` to `Builtin::is_proto_method()` so `String.prototype.at.call(s, i)` / `concat.call(s, ...)` route through `invoke_method` with an explicit receiver instead of falling through to `call_builtin` (which returned `undefined`).

## 2026/11/30/(utc+9)/10/22/37 [crash31-06](agents/list/crash31-06.md) - final verification

- Test262 String (final): 706 pass / 434 fail / 83 skip vs baseline 521 / 619 / 83 => +185 pass, -185 fail. Engine changes: receiver ToString coercion, UTF-16 code units, ToIntegerOrInfinity/ToUint32 argument coercion, ES2022 length descriptors, StrAt/StrConcat prototype-method dispatch. ES2024 isWellFormed/toWellFormed untouched.
- Full Rust suite: only the 13 pre-existing baseline failures remain (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1).
- 2026/11/30/(utc+9)/12/27/14: [amane](agents/list/amane.md)(v1) crash31-06 String conformance を serial merge。numeric helper と UTF-16/coercion helper を併合し、Builtin/Method surface を保持。統合 String suites は後続。
- 2026/11/30/(utc+9)/12/27/53: [amane](agents/list/amane.md)(v1) crash31-06 を統合 (214217f8)。String/Number/Function/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/36/57: [amane](agents/list/amane.md)(v1) String06 primitive_method brace と重複 Builtin/Method arm を修正し、padStart/padEnd を function_length の1引数リストへ追加。trim.length 期待をES2022の1へ修正し、5 suites 59/59で確認。
- 2026/11/30/(utc+9)/04/59/00: [crash30-08](agents/list/crash30-08.md)(v1) セッション初期セットアップ。既存の部分 identity を保持したまま登録、専用記憶を作成、merge-preview 対象と制約を記録。

- 2026/11/30/(utc+9)/03/49/07: [kagetsu](agents/list/kagetsu.md) Starail runtime ES2022 async/await 残意味論実装 (branch async-await-remaining、起点 integration-round2 @ a3720572)。thenable assimilation in await、executor 例外の Promise reject 化 (外側 try への漏洩防止)、ネスト await、async function の非 constructible 化、Promise サブクラス species / `this` 対応を実装。tests/async_await_remaining.rs 20 件 green、424 unit ほか integration 全件 (既知失敗 12 件は起点と同一)。詳細は dev/bang-runtime/docs/async-await-remaining.md。
- 2026/11/30/(utc+9)/04/21/44: [sazanka](agents/list/sazanka.md)(v1) identity 訂正 (kagetsu -> sazanka)。async/await remaining conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/06/30/00: [crash30-08](agents/list/crash30-08.md)(v1) async-await-remaining の merge-preview を検証。対象テスト84件 + unit 424 件 green、全スイートは既知13件のみ失敗 (回帰なし)。

- 2026/11/30/(utc+9)/06/42/03: [crash31-05](agents/list/crash31-05.md)(v1) セッション初期セットアップ。identity 登録・専用記憶作成・Test262 Promise ベースライン (14 pass / 142 fail / 576 skip) と ES2022 失敗分類着手を記録。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) Test262 Promise/async ES2022 適合改善。capability (this/NewPromiseCapability)、combinator の直接 Invoke、thenable thenAction 保持、Promise メソッド独自プロパティ優先、builtin arity を修正。回帰 11 件追加。Test262 Promise 56->68 pass (同一ハーネス)、既知失敗以外の回帰なし。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) 数値訂正: Test262 Promise は同一ハーネス baseline 56/208/468 -> 77/187/468 (+21 pass / -21 fail、FAIL->PASS 21 件、回帰 0)。
- 2026/11/30/(utc+9)/12/39/31: [amane](agents/list/amane.md)(v1) crash31-05 Promise conformance を serial merge。Builtin/Method property を統合 helper へ統一し、Promise capability/combinator/thenable を併合。統合 Promise suites は後続。
- 2026/11/30/(utc+9)/12/40/09: [amane](agents/list/amane.md)(v1) crash31-05 を統合 (2271788b)。Promise/async/Function 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/44/53: [amane](agents/list/amane.md)(v1) Promise05 の内部 Promise arity を builtin_length へ統合。executor/combinator element の length 0 を修正し、6 suites 72/72で確認。
- 2026/11/30/(utc+9)/06/32/42: [crash30-13](agents/list/crash30-13.md)(v1) Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry の prototype メソッドを own 非列挙データプロパティとして公開。WeakRef/Finalization builtin を is_proto_method に追加し .call/.apply を対応。フォーカス14件 + 回帰444件通过 (date.rs 8件は事前失敗)。

- [2026/11/30/(utc+9)/07:24/00] [crash31-08](agents/list/crash31-08.md) collection Test262 baseline (244/533/112) + ES2022 fixes (descriptors/iterator/weak) + 10 regressions (build pending)

- [2026/11/30/(utc+9)/10/25/00] [crash31-08](agents/list/crash31-08.md) collection Test262 final 517/372/0 (+273/-161/-112); ES2022 descriptors/iterator/weak semantics + 10 regressions + isConstructor harness + runner fix (no push)
- 2026/11/30/(utc+9)/12/46/51: [amane](agents/list/amane.md)(v1) crash31-08 Collection conformance を serial merge。String/共通/Collection arity を f64 で統合し、統合 helper/descriptor/has_property を保持。統合 Collection suites は後続。
- 2026/11/30/(utc+9)/12/47/40: [amane](agents/list/amane.md)(v1) crash31-08 を統合 (baedfdee)。Collection/MapSet/builtin/Function/Promise と isConstructor を検証予定。
- 2026/11/30/(utc+9)/12/53/22: [amane](agents/list/amane.md)(v1) Collection08 arity brace と MapSet/WeakMapSet length を修正し、50/50 + is_constructor 1/1で確認。重複 Builtin/Method arm も除去。
- 2026/11/30/(utc+9)/04/58/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 parallel trial task 01: pending branch `modules-namespace-conformance` (f22b1bb5 / 84515421) を `crash30/01-modules-namespace` (base f986fe23) へ merge preview。共有 append-only ログ (agents-log / agentslist / cmdlog) のコンフリクトを両側保持で解消、vm.rs は自動マージで双方の変更 (star-export 順序入替 + @@toStringTag フラグ) を維持。低メモリ build slot 経由で modules_namespace_conformance 対象テストと全体 cargo を検証。詳細は本文ログ参照。
- 2026/11/30/(utc+9)/05/36/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 task 01 検証完了。低メモリ build slot (CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-01-modules-namespace) で `cargo test -j 1 --test modules_namespace_conformance` 14/14、`--test modules` 60/60、`--test dynamic_import` 13/13、全体 `cargo test -j 1 --no-fail-fast` は 924 passed / 13 failed / 5 binaries。失敗13件は親が記録した base 141fc537 の既存失敗 (date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 / typedarray_conformance 1) と完全一致し、親910件からの+14は本件の新規テスト14件。新規回帰なし。
- 2026/11/30/(utc+9)/06/41/30: [crash31-09](agents/list/crash31-09.md)(v1) identity setup on crash31/09-modules-t262 (base crash30/01-modules-namespace @ 163a00d0). No engine change.
- 2026/11/30/(utc+9)/07/16/00: [crash31-09](agents/list/crash31-09.md)(v1) WIP: Test262 module runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic fixes + regressions. Build/test pending on cargo slot.
- 2026/11/30/(utc+9)/10/26/00: [crash31-09](agents/list/crash31-09.md)(v1) Test262 module-code runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic/early-error fixes + regressions. Targeted 97 green; full suite 13 pre-existing failures unchanged; Test262 pass 50->485, skip 598->52. No push.
- 2026/11/30/(utc+9)/12/55/09: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance を serial merge。namespace exotic descriptor/define を追加し、Builtin/wrapper 経路を保持。統合 module suites は後続。
- 2026/11/30/(utc+9)/12/55/43: [amane](agents/list/amane.md)(v1) crash31-09 を統合 (5ee664ff)。module/namespace/strict 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/56/47: [amane](agents/list/amane.md)(v1) Modules09 の統合5 suites が111/111で完了。namespace/Builtin/wrapper の回帰なし、TypedArray03 統合へ進む。
- 2026/11/30/(utc+9)/04/59/30: [crash30-09](agents/list/crash30-09.md)(v1) initial setup: identity, dedicated memory, cmdlog/agentslist/changelog entries for crash30 ID 09.
- 2026/11/30/(utc+9)/03/54/00: [yukina](agents/list/yukina.md)(v1) ES2022 TypedArray/DataView 残り準拠 (branch `typedarray-remaining-conformance` from `integration-round2` @ `a3720572`): prototype accessor descriptors, integer-index exotic semantics, detached/resizable buffers, species for slice/subarray/map/filter/ArrayBuffer.slice, DataView offsets. Added `tests/typedarray_remaining.rs` (9 tests, all green). Details: `dev/bang-runtime/docs/typedarray-remaining-conformance.md`.
- 2026/11/30/(utc+9)/03/56/00: commit `3a8b0bed` (11 files, +805/-41) recorded for the above TypedArray/DataView conformance work.
- 2026/11/30/(utc+9)/05/01/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview of typedarray-remaining-conformance: code auto-merged clean, shared append-only logs conflicted and resolved by appending only unique incoming lines.
- 2026/11/30/(utc+9)/05/08/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview commit: typedarray-remaining-conformance auto-merged in vm.rs/gc.rs/tests/docs; append-only log conflicts resolved by keeping current-base lines and appending incoming unique lines. BigInt conversion path unchanged. Test verification in progress.
- 2026/11/30/(utc+9)/05/26/00: [crash30-09](agents/list/crash30-09.md)(v1) targeted verification of merge b107048c: 9+5+12+11+8 integration tests and 16 atomics unit tests all green; BigInt conversion regressions preserved.
- 2026/11/30/(utc+9)/05/41/00: [crash30-09](agents/list/crash30-09.md)(v1) full cargo verification: 919 passed / 12 failed in 4 documented pre-existing suites (date/gc_stress/object_reflect_conformance/test262_harness); no new regressions from typedarray merge.

## 2026/11/30/(utc+9)/06/52/00 [crash31-03](agents/list/crash31-03.md)

- Add ES2022 TypedArray residual fixes (ToIndex truncation, NewTarget prototype selection) + 6 Rust regressions; report doc. Verification pending.

## 2026/11/30/(utc+9)/11/00/00 [crash31-03](agents/list/crash31-03.md)

- Final verification: all 5 TypedArray suites green; Test262 TypedArray category 461 pass / 413 fail / 1853 skip (+42/-42 vs pre-fix). Report updated with ES2022 classification and blockers.
- 2026/11/30/(utc+9)/12/58/22: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance を serial merge。prototype-method 一覧を TypedArray/ArrayBuffer と Date/Intl 併存で統合。misslog 両側報告を保持。統合 suites は後続。
- 2026/11/30/(utc+9)/12/58/55: [amane](agents/list/amane.md)(v1) crash31-03 を統合 (236de7da)。TypedArray/DataView/Date/GC 7 suites を検証予定。
- 2026/11/30/(utc+9)/13/00/08: [amane](agents/list/amane.md)(v1) TypedArray03 の統合7 suites が70/70で完了。Date/GC/prototype dispatch の回帰なし、TypedArray18 統合へ進む。

## 2026/11/30/(utc+9)/07/20/00 [crash31-18](agents/list/crash31-18.md)

- TypedArray.from/of: subclass receiver を func_super / [[Prototype]] で解決し、`new C(len)` (TypedArrayCreate) で生成するように変更。
- growable SharedArrayBuffer: length 引数なしの view を length-tracking とし、grow 時に length/byteLength と Atomics 用 SharedView.elements を追従。grow の戻り値を undefined に修正。Float16 は対象外。
- 回帰テスト `tests/typedarray_subclass_residual.rs` (8 tests) と記録を追加。

## 2026/11/30/(utc+9)/09/15/00 [crash31-18](agents/list/crash31-18.md)

- fix: gc.rs `is_proto_method` に `TypedArrayFrom` / `TypedArrayOf` を追加し、receiver 付き経路へ流す (全 from/of 回帰テスト green)。
- focused `typedarray_subclass_residual` 8/8 PASS、full crate は従来の Date 8件のみ失敗。
- SAB grow の戻り値変更は既存 unit test との互換のため取り消し (view tracking は維持)。
- 2026/11/30/(utc+9)/13/02/09: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass を serial merge。track_length に統一し、subclass constructor と SAB grow view tracking を併合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/02/50: [amane](agents/list/amane.md)(v1) crash31-18 を統合 (ffd7743b)。subclass/TypedArray/Date/GC 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/04/03: [amane](agents/list/amane.md)(v1) TypedArray18 の統合6 suites が65/65で完了。subclass/SAB/Date/GC の回帰なし、Test262 manifest20 統合へ進む。
- [2026/11/30/(utc+9)/06/43/51] [crash31-20](agents/list/crash31-20.md)(v1) crash31 task 20 (t262-manifest-negative) started at base fa1d97c3; identity registered, scope = ES2022 manifest + negative validation, no engine semantics change.
- [2026/11/30/(utc+9)/06/50/00] [crash31-20](agents/list/crash31-20.md)(v1) ES2022 Test262 manifest module + generator binary + staged negative observation added; runner strict-negative validation is opt-in. No engine semantics change.
- [2026/11/30/(utc+9)/07/05/00] [crash31-20](agents/list/crash31-20.md)(v1) commit 7c30b02c: ES2022 Test262 manifest module / generator / negative observation / opt-in strict runner validation / report skeleton. cargo verification queued on shared slot; no push.
- [2026/11/30/(utc+9)/07/15/00] [crash31-20](agents/list/crash31-20.md)(v1) first unit run 14 pass / 2 fail (scope denylist gating, uncaught-error prefix); both fixed in test262_manifest.rs, re-test queued via slot. No engine semantics change.
- [2026/11/30/(utc+9)/07/48/00] [crash31-20](agents/list/crash31-20.md)(v1) WSL home read-only broke the shared zig cc wrapper (cache ReadOnlyFileSystem + clang bus error); re-test via same slot with system gcc on PATH. Environment issue only, no engine/source change.
- [2026/11/30/(utc+9)/07/55/00] [crash31-20](agents/list/crash31-20.md)(v1) verification green: 16/16 manifest+negative unit tests, examples build via slot with system gcc. Manifest generation from corpus 2a1ade3 in progress.
- [2026/11/30/(utc+9)/08/05/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: first manifest artifact had a double-comma JSON defect (stable hash but invalid JSON). Fixed with regression assertion; regenerating. Old hash 9fca3b41... superseded.
- [2026/11/30/(utc+9)/08/15/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: 22 module tests wrongly flagged unknown-phase because Test262 `resolution` phase was missing from the allowlist; added it with a unit test and regenerated manifest. Hash superseded again.
- [2026/11/30/(utc+9)/08/30/00] [crash31-20](agents/list/crash31-20.md)(v1) task complete: 17/17 tests green, frozen ES2022 manifest published (hash f2cf3112..., 47463 in-scope / 36535 runnable / 17560 skip reasons / 4278 negative / 0 invalid), report written. No engine semantics change, no push.
- [2026/11/30/(utc+9)/08/32/00] [crash31-20](agents/list/crash31-20.md)(v1) commits: 7c30b02c (manifest/negative module + generator + runner opt-in + identity), 3bc83e1a (frozen manifest hash f2cf3112 + 17/17 verification + report). No push.
- 2026/11/30/(utc+9)/13/05/27: [amane](agents/list/amane.md)(v1) crash31-20 Test262 manifest を serial merge。run_file module/negative usage を併存し、manifest generator/observation/strict validation を統合。engine semantics 変更なし。
- 2026/11/30/(utc+9)/13/06/05: [amane](agents/list/amane.md)(v1) crash31-20 を統合 (c3808f30)。manifest unit と t262_manifest/run_file build を検証予定。
- 2026/11/30/(utc+9)/13/07/11: [amane](agents/list/amane.md)(v1) manifest20 の unit 17/17 と examples build が完了。残り crash30 候補の洗い出しへ進む。
- 2026/11/30/(utc+9)/13/08/06: [amane](agents/list/amane.md)(v1) 残り crash30-07/15/18/21 と crash31-17 を audit。class-private->async-generator->RegExp->property split の順で統合し、GC split は最後に判断。
- 2026/11/30/(utc+9)/04/58/45: [crash30-07](agents/list/crash30-07.md)(v1) identity 設定 (自己紹介・agentslist・専用記憶) と merge preview 記録を追加。前回 MISSTEP の未 commit ログ差分を保持して commit する。
- 2026/11/30/(utc+9)/03/45/00: [kotori](agents/list/kotori.md)(v1) Starail runtime ES2022 class private elements (branch `class-private-elements` from `integration-round2` @ `a3720572`): `vm.rs` で public/private instance field を `InstanceFieldInit` の宣言順リストへ統合し、`#v = 7; f = this.#v;` を修正。`compiler.rs` で入れ子 class の private name 保持変数へ `DeclareVar` を追加し ReferenceError を修正。新規 `tests/class_private_elements.rs` (20 tests, all green) と `docs/class-private-elements.md`。full cargo test の失敗は起点と同一で新規回帰なし。`strict-eval-with` は未変更。
- 2026/11/30/(utc+9)/05/27/00: [crash30-07](agents/list/crash30-07.md)(v1) `class-private-elements` (e993ff0c) を f986fe23 へ 3-way merge。追記専用ログ 3 ファイルのみ conflict し ours+theirs 追記で解決、コード側は auto-merge clean。strict/generator 操作の焦点 tests 5 件を追加し `class_private_elements` 25/25、`function_class_conformance` 15/15、`generator_async_conformance` 8/8 green を確認。slot script + 専用 target を使用、push なし。
- 2026/11/30/(utc+9)/06/03/51: [crash30-07](agents/list/crash30-07.md)(v1) full `cargo test -j 1 --no-fail-fast` を slot 経由で完了。935 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。13 失敗は baseline と同一で新規回帰なし (baseline 910 + 新規 25 = 935)。
- 2026/11/30/(utc+9)/13/08/45: [amane](agents/list/amane.md)(v1) crash30-07 class-private を serial merge。strict/generator private scope を統合、追記4 file conflict は両側保持。統合 class suite は後続。
- 2026/11/30/(utc+9)/13/09/27: [amane](agents/list/amane.md)(v1) crash30-07 を統合 (ef1b39b7)。private/strict/generator/class 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/10/43: [amane](agents/list/amane.md)(v1) class-private07 の統合4 suites が62/62で完了。private/strict/generator/class の回帰なし、async-generator18 統合へ進む。
- 2026/11/30/(utc+9)/05/22/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `45bd234a` — async generator の yield 値 auto-await と yield* over async iterables を実装 (AwaitAsyncGen / LoadAsyncResult / MakeIter asyncIterator 優先)、テスト5件と設計メモを追加。検証は cargo slot 待ちで継続。
- 2026/11/30/(utc+9)/06/30/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `e893b80e` — AwaitAsyncGen を自己完結型へ改訂 (fulfilled は同期解決、pending のみ中断)、async iterator は ForeignIter で包まず保持、async generator の .throw() は pending_throw 注入方式へ。検証: cargo check 0 error、full cargo test で新規 5/5・lib 424/424・generator_async_conformance 8/8 pass、既知 13 failures のみ (新規回帰なし)。
- 2026/11/30/(utc+9)/13/12/24: [amane](agents/list/amane.md)(v1) crash30-18 async-generator を serial merge。async iterator 優先と iter_get_method 検査を併合し、auto-await/yield*/throw protocol を統合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/13/15: [amane](agents/list/amane.md)(v1) crash30-18 を統合 (a300ba86)。async-gen/generator/iterator/Promise 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/14/16: [amane](agents/list/amane.md)(v1) async-generator18 の統合4 suites が41/41で完了。iterator/Promise の回帰なし、RegExp15 統合へ進む。

## 2026/11/30/(utc+9)/06/42/46 [crash30-15](agents/list/crash30-15.md)

- feat(regexp): ES2022 residual conformance (dotAll code units, ctor return, descriptors, legacy exec Array)
- test(regexp): add 9 focused ES2022 residual regressions
- docs(regexp): record residual fixes and verification in dev/bang-runtime/docs/regexp-es2022-residual.md
- 2026/11/30/(utc+9)/13/15/38: [amane](agents/list/amane.md)(v1) crash30-15 RegExp residual を serial merge。RegExp flag getter/constructor と Number/TypedArray 経路を併合。統合 RegExp suites は後続。
- 2026/11/30/(utc+9)/13/16/32: [amane](agents/list/amane.md)(v1) crash30-15 を統合 (c311753d)。RegExp/String/Proxy 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/17/46: [amane](agents/list/amane.md)(v1) RegExp15 の統合6 suites が62/62で完了。property/GC structural splits は conflict リスクと ES2022 必要性から defer、統合 HEAD の full regression へ進む。
- 2026/11/30/(utc+9)/13/18/20: [amane](agents/list/amane.md)(v1) 統合 HEAD の full Cargo regression をキュー。branch-local 改善は統合結果と混同せず、fresh Test262 前に failure set を確定する。
- 2026/11/30/(utc+9)/13/43/11: [amane](agents/list/amane.md)(v1) 統合 full regression の6失敗を修正。Array.fromAsync GC root、Bound Method 期待、GC 閾値、SAB ToIndex 期待、harness Symbol/Test262Error を訂正し focused 4/4。full retry 予定。
- 2026/11/30/(utc+9)/13/43/52: [amane](agents/list/amane.md)(v1) full regression retry をキュー。harness 12件と full suite を d8852899 で再検証する。
- 2026/11/30/(utc+9)/13/49/41: [amane](agents/list/amane.md)(v1) 統合 full regression が0 failure (harness 12/12、lib 449/449、全 integrations green)。fresh Test262 core11+追加 categories をキュー。
- 2026/11/30/(utc+9)/14/26/38: [amane](agents/list/amane.md)(v1) fresh Test262 の継続状態を記録し、frozen policy と ES2022 evidence checklist の read-only audit を2体起動。ES2022 claim は保留。\n- 2026/11/30/(utc+9)/14/31/26: [amane](agents/list/amane.md)(v1) 一時 failure triage の Modules raw failure 過少集計を報告。runtime/fresh Test262/full regression への影響なし。修正は指示待ち。\n- 2026/11/30/(utc+9)/19/12/12: [amane](agents/list/amane.md)(v1) fresh Test262 全23カテゴリを公開。ES2022 in-scope evaluated union は9562 pass / 5682 fail / 2333 skip（54.40%、skip 13.27%、manifest coverage 37.03%）。full Cargo 0 failed。runner/strict-negative/coverage blocker により ES2022 は未達成。ES2022.md と監査文書を更新。\n
- 2026/12/01/(utc+9)/00/21/00: [amane-cov](agents/list/amane-cov.md)(v1) wave1 再開。実行中スクリプト編集による EOF 中断を報告し、raw 欠損なし (16,925 行) を確認。未実行 12,961 路径のみ verify slot 経由で継続し、集約レポートを追加予定。runtime/凍結 manifest/他 worktree 変更なし、push なし、ES2022 未主張。
- 2026/12/01/(utc+9)/01/16/12: [amane-cov](agents/list/amane-cov.md)(v1) ES2022 coverage wave1 05-09完了・集計。raw 29,886件(pass=12697 fail=9665 skip=7524)を検証し、baseline 17,577とのdedup union 47,463/47,463(100%)・remaining uncovered 0を `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/` に出力。runtime/manifest変更なし、ES2022未主張。
- 2026/12/01/(utc+9)/04/56/31: [amane](agents/list/amane.md)(v1) `es2022-coverage` を統合。Test262 coverage wave1 報告を追加。\\n
# CHANGELOG

## Unreleased
- 2026/11/30/(utc+9)/20/39/00: [amane-skip](agents/list/amane-skip.md)(v1) Test262 skip/harness session started in `es2022-skip-harness` @ `0116944e`. Registered identity and dedicated memory; frozen v1 manifest remains untouched.
- 2026/11/30/(utc+9)/10:12/00: [crash31-11](agents/list/crash31-11.md)(v1) Starail runtime BigInt ES2022 適合性改善 (branch `crash31/11-bigint-t262`、起点 `b0ed4905`)。StringToBigInt の空文字/非10進符号、ToBigInt と `BigInt()` の分離、`asIntN`/`asUintN` の ToIndex/ToBigInt、Object ラッパーと BigInt.prototype の unbox、Number(bigint)、BigInt の `++`/`--` (`Op::NumericOne`)、ToPrimitive の Object.prototype フォールバックと `@@toPrimitive` 検証、Function global を実装。Test262 BigInt を 23 pass/31 fail/23 skip → 46 pass/8 fail/23 skip に改善。`tests/bigint_t262.rs` 12件追加・`bigint_conformance.rs` 期待値訂正。cargo test bigint 9/9・conformance 20/20・t262 12/12 green、全体回帰は既知5ターゲットのみ。制約は `dev/bang-runtime/docs/bigint-t262-conformance.md`。
- 2026/11/30/(utc+9)/06/40/00: [crash31-11](agents/list/crash31-11.md)(v1) BigInt Test262 適合性セッション開始。worktree `crash31-11-bigint-t262` / branch `crash31/11-bigint-t262` / 起点 `b0ed4905`。identity・専用記憶・作業ログを初期化。
- 2026/11/30/(utc+9)/04/59/00: [crash30-04](agents/list/crash30-04.md)(v1) identity/memory/cmdlog 初期化を commit (98d6a570)。既存の identity/log 変更は保持。
- 2026/11/30/(utc+9)/05/15/00: [crash30-04](agents/list/crash30-04.md)(v1) bigint-conformance の merge-preview を commit (8c83bdbd、merge commit)。共有ログ4件の競合は両側保持で解消、vm.rs は BigInt/Number 両腕を検証して維持。bigint 9/9・bigint_conformance 19/19 green、全体回帰は canonical baseline と同一 (424 unit + 既知13件)。
- 2026/11/30/(utc+9)/04/48/30: [crash30-04](agents/list/crash30-04.md)(v1) `bigint-conformance` merge-preview セッションを開始。worktree `crash30-04-bigint` / branch `crash30/04-bigint` / 起点 `f986fe23`。identity・専用記憶・作業ログを初期化し、以降 BigInt と Number の両意味論を保持して統合確認を行う。
- 2026/11/30/(utc+9)/03/35/51: [tsukimori](agents/list/tsukimori.md)(v1) Starail runtime ES2022 module namespace conformance 拡張 (branch modules-namespace-conformance、起点 integration-round2 @ a3720572)。循環中に生成された namespace が `export *` の名前を取りこぼす不具合を修正 (`finalize_star_exports` を `refresh_namespace` より先に実行)、namespace の `Symbol.toStringTag` を spec 通り non-writable/non-enumerable/non-configurable に設定。新規 `tests/modules_namespace_conformance.rs` 14 件 (namespace exotic object / live bindings / export * / 曖昧解決 / default / cyclic TDZ / dynamic import / TLA+Promise) 追加、14/14 green、lib 424/424 green (低メモリ CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/modules-namespace-conformance.md。
- 2026/11/30/(utc+9)/02/55/00: [kirin](agents/list/kirin.md)(v1) Starail runtime builtin prototype 公開 (branch builtin-prototype-exposure、起点 0bc77559)。Object/Array/String/RegExp/Promise/Reflect/Error の prototype へメソッドを列挙不可データプロパティとして公開し、`.call/.apply/Reflect.apply` を receiver 付き経路へ接続 (gc.rs: `Builtin::is_proto_method()` / Object 基本 Builtin、operation() 名称修正、vm.rs: `expose_proto_methods` / `get_member_recv` Builtin 分岐)。既存 GC ルート不足 (`reg_exp_indices_groups` / `template_raw`) も修正。tests/builtin_prototype_exposure.rs 10 件追加、cargo test -j 1 401 unit + 全 integration green。Test262 (低メモリ): Object 480→594 / String 326→447 / RegExp 421→437 / Promise 14→30 pass。詳細は dev/bang-runtime/docs/builtin-prototype-exposure.md、レポートは dev/bang-runtime/reports/kirin/。
- 2026/11/30/(utc+9)/01/49/05: [yanagi](agents/list/yanagi.md)(v1) Starail runtime Object/Reflect 記述子・列挙セマンティクス完成 (branch object-reflect-conformance、起点 392f7f30)。null/undefined の RequireObjectCoercible TypeError、Object.isExtensible の非オブジェクト true、オブジェクトリテラルの挿入順追跡、シンボル ownKeys の挿入順、配列穴の列挙除外、配列 length の defineProperty/freeze 対応、Proxy preventExtensions trap 失败時の freeze/seal TypeError を実装。tests/object_reflect_conformance.rs 20 件追加、cargo test unit 381 + integration 全件 green (CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/object-reflect-conformance.md。
- 2026/11/30/(utc+9)/02/15/00: [shiranui](agents/list/shiranui.md)(v1) Starail runtime GC 正確性改善 (branch `gc-weakrefs`、起点 `7cc1de63`)。WeakMap を真の ephemeron 意味論へ (value→key 循環で key が生き残るバグを修正)、Exception/Promise 反応/microtask/module env 等のルート追跡漏れを補完、完了済み generator の `Rc<FuncData>` リテンションを解消。`WeakRef` / `FinalizationRegistry` (register/unregister/cleanupSome) を Rust 側で実装。新規 `tests/weakrefs_gc.rs` 8 件 + gc.rs unit 1 件、cargo test 全 green (lib 382 + integration 全件)。制約は `dev/bang-runtime/docs/gc-weakrefs.md`。
- 2026/11/29/(utc+9)/18/45/00: [suzume](agents/list/suzume.md)(v1) Starail runtime `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` 実装 (branch atomics-wait)。シングルスレッド決定的意味論: not-equal / timed-out / notify=0 / `{async:false,value}`。無限 timeout は TypeError。テスト 6 件追加、cargo test lib 345 + 全 integration green。制約は dev/bang-runtime/docs/atomics-wait-semantics.md。
- 2026/11/29/(utc+9)/18/07/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡実装 (Object.defineProperty/Reflect, keys/getOwnPropertyNames, freeze/seal/isFrozen/isSealed)。tests/descriptor_flags.rs 11 件追加、cargo test 419 green。正確な制限は agents/docs/descriptor-flags.md。
- 2026/11/29/(utc+9)/17/55/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡開始 (descriptor-flags worktree)。
- 2026/11/29: [nagi](agents/list/nagi.md)(v1) Bang! / Starail runtime 最小 Proxy 実装 (branch proxy)。Value::Proxy / Cell::Proxy + ProxyCtor、get/set/has/deleteProperty/ownKeys traps を VM のプロパティ操作中核に組み込み、Object.keys / Reflect.* / in / delete から発火。cargo test 278 unit + integrations green。
- 2026/11/03: [regast](agents/list/regast.md)(v1) Bang! runtime RegExp syntax and Pattern AST design. Docs: agents/docs/re-regexp-ast-design.md. No engine source changes.
- 2026/11/01: [agent-d](agents/list/agent-d.md)(v1) Bang! runtime Phase 10B design-only: Closure/GC/Performance for per-iteration environments. Docs: agents/docs/10b-agent-d-closure-gc.md. No engine source changes.
- 2026/10/27: [yomogi](agents/list/yomogi.md)(v1) Bang! runtime Phase 6C design-only (class methods/accessors). Docs: agents/docs/class-6c-design.md, agents/docs/class-6c-test-plan.md (24+ cases). No engine source changes. Open questions in design §13.
- 2026-10-26: [shiori](agents/list/shiori.md)(v1) Bang! runtime ClassExpression 螳溯｣・(Expr::Class variant, parser/compiler/name inference). 8 Test262 tests pass (try/for-of dstr fn-name-class). cargo test 182 green. Test262 1077 pass / 158 fail / 485 skip. clippy 14 warnings (no new).
- 2026/10/26: [mizuki](agents/list/mizuki.md)(v1) Bang! runtime getter/setter failure analysis (analysis-only). 27 failures classified (21 parser, 6 Object.defineProperty descriptor). Report: agents/docs/getter-setter-analysis.md. No engine source changes.
- 2026-10-12: [subaru] FusionKernel M3 Kernel A RT core: PIT-calibrated LAPIC timer 1kHz, fixed-priority preemptive scheduler with full-register context switch, 3 RT tasks with period/budget, QEMU-verified [subaru]
- 2026-10-11: [suisei](agents/list/suisei.md)(v1) UAFS (UniverseAstraFileSystem) 螳溯｣・ｮ御ｺ・(projects/software/comet nested commit bc7765f)縲ゅず繝｣繝ｼ繝翫Μ繝ｳ繧ｰ+繧ｨ繧ｯ繧ｹ繝・Φ繝医・蝗ｺ螳・inode 繝・・繝悶Ν繝ｻ繝薙ャ繝医・繝・・遨ｺ縺咲ｮ｡逅・・A/B 莠碁㍾蛹悶せ繝ｼ繝代・繝悶Ο繝・け縲ゅけ繝ｩ繝・す繝･蠕後Μ繝励Ξ繧､蠕ｩ譌ｧ繧堤ｵｱ蜷医ユ繧ｹ繝医〒讀懆ｨｼ縲ゆｽｵ縺帙※ inode 縺ｮ nlink/size 繝輔ぅ繝ｼ繝ｫ繝蛾㍾隍・ヰ繧ｰ (UFMS/UAFS 荳｡譁ｹ) 縺ｨ UAFS 縺ｮ繝ｪ繧ｽ繝ｼ繧ｹ繝ｪ繝ｼ繧ｯ 2 莉ｶ繧剃ｿｮ豁｣縲Ｄargo test 111/111 騾夐℃繝ｻ隴ｦ蜻・
- 2026-10-11: [koyoi](v1) slash m3 螳御ｺ・ executor (builtins 24遞ｮ繝ｻ螟夜Κ繧ｳ繝槭Φ繝峨・騾先ｬ｡繝代う繝励Λ繧､繝ｳ繝ｻ繝ｪ繝繧､繝ｬ繧ｯ繝医・髢｢謨ｰ繝ｻ邨ゆｺ・さ繝ｼ繝・127/126) + glob + CLI縲８SL cargo test 118/118繝ｻclippy clean縲Ｑrojects/software/comet nested 9c6e7f0
- 2026/10/11: [akebono](agents/list/akebono.md)(v1) RPi 菫晏ｮ域球蠖薙→縺励※繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九よ里螳唔P 192.168.0.14 縺ｯ荳埼＃縺ｧ縲∵怏邱・192.168.0.0/24 縺ｨ繝帙ャ繝医せ繝昴ャ繝・192.168.137.0/24 繧探CP襍ｰ譟ｻ (12,954逶ｮ讓・ 縺励※繧・RPi 繧堤匱隕九〒縺阪★縲ＮDNS/蜷榊燕隗｣豎ｺ繧ょ､ｱ謨励Ｔsh 譛ｪ謗･邯壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-AKEBONO-START-01 -->
- 2026-10-11: [tsukikage](v1) catalog ﾂｧ1 (繧ｳ繝ｼ繝・ぅ繝ｳ繧ｰ繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝・6 莉ｶ) 縺ｮ隗｣譫・W1 縺悟ｮ碁≠縲Ｓeports/01縲・6 繧・commit縲ゅし繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・繝ｬ繝ｼ繝亥宛髯舌〒菴ｿ逕ｨ荳榊庄縺ｮ縺溘ａ Supervisor 閾ｪ隗｣譫舌よ耳螂ｨ豈碑ｼ・ｩｦ鬨・3 莉ｶ = OpenHands + Codex CLI + OpenCode縲・ider 縺ｯ譛ｬ菴謎ｸ埼←逕ｨ縲Ｘorktree loss 縺ｧ譛ｪ commit 4 繝ｬ繝昴・繝医ｒ蝟ｪ螟ｱ縺怜・菴懈・ (misslog 險倬鹸) <!-- MARKER-TSUKIKAGE-W1DONE-04 -->
- 2026-10-10: [koyoi](v1) slash m2 螳御ｺ・ 蛟､繝｢繝・Ν(8蝙・繝ｻ邂苓｡楢ｩ穂ｾ｡(遏ｭ邨｡)繝ｻ螻暮幕繧ｨ繝ｳ繧ｸ繝ｳ(螟画焚/菴咲ｽｮ繝代Λ/蠑慕畑/IFS蛻・牡)繝ｻ繝・・繧ｿ繝ｪ繝・Λ繝ｫ縲８SL cargo test 93/93繝ｻclippy clean縲Ｑrojects/software/comet nested fc4678b
- 2026-10-10: [akatsuki](agents/list/akatsuki.md)(v1) L2-01 tree-sitter 縺ｮ R (隗｣譫舌・隧穂ｾ｡) 縺ｨ S (繧ｻ繧ｭ繝･繝ｪ繝・ぅ) 繧・Supervisor 逶ｴ謗･菴懈・縺怜女蜈･縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD 譖ｴ譁ｰ縲ゅ＆繧峨↓蜍穂ｽ應ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・驛ｨ蛻・・譫・(tsmini/llvmmini) 繧貞､夜Κ謗・悉縺九ｉ菫晁ｭｷ縺吶ｋ縺溘ａ snapshot commit縲Ｘave-1 縺ｯ蛻晏屓18菴灘酔譎りｵｷ蜍輔′ rate limit 縺ｧ蜈ｨ貊・竊・2菴・豕｢縺ｮ蜀肴ｴｾ驕｣ + R/S 縺ｮ Supervisor 逶ｴ謗･螳滓命縺ｫ謌ｦ逡･螟画峩 <!-- MARKER-AKATSUKI-W1 -->
- 2026-10-10: [asagiri](agents/list/asagiri.md)(v1) Supervisor (5菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺縺ｯ `projects/software/oss5/` (tsukikage=agents/oss繝ｻakatsuki=projects/software/oss2繝ｻshinonome=projects/software/oss3繝ｻkagerou=projects/software/oss4 縺ｨ髱槫ｹｲ貂・縲り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶・`projects/software/oss5/PLAN.md` 菴懈・縲ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ縺薙・繧ｿ繝ｼ繝ｳ縺ｯ縺・▲縺溘ｓ蠕・ｩ・(豢ｾ驕｣菫晉蕗)縲Ｄommit 縺ｯ閾ｪ鬆伜沺繝輔ぃ繧､繝ｫ縺ｮ縺ｿ (蜈ｱ譛峨Ο繧ｰ縺ｮ莉冶・悴commit陦後・ unstaged 縺ｮ縺ｾ縺ｾ)
- 2026-10-10: [subaru] FusionKernel/HARU 螳溯｣・幕蟋・(M1)縲Ｑrojects/software/comet/fusion 縺ｫ繝ｯ繝ｼ繧ｯ繧ｹ繝壹・繧ｹ (fusion-abi/haru/fusion-control)繝ｻmultiboot2竊帝聞繝｢繝ｼ繝芽ｵｷ蜍輔・GRUB2+QEMU縺ｧUART繝悶・繝域､懆ｨｼOK縲Ｔpec縺ｯ fusion v0.1 draft/AMP v0.1/A-Core Isolation/HAL ABI v0.1 貅匁侠 [subaru]
- 2026-10-10: [tsukikage](v1) LunaLabs 螟ｧ驥丈ｸｦ蛻鈴°逕ｨ險育判繧定ｦｪ譁ｹ驥昴→縺励※謗｡謚槭１LAN/DISPATCH/TASK-BOARD/OSS-REGISTER/REPO-REGISTER/DAILY-REPORT/ACCEPTANCE-LOG/ADR 繧呈紛蛯吶３EADY 6莉ｶ繧偵せ繧ｳ繧｢繝ｪ繝ｳ繧ｰ (謚募・縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ蠕・ｩ溘↓繧医ｊ菫晉蕗) <!-- MARKER-TSUKIKAGE-LUNA-04 -->
- 2026-10-10: [tsukikage](v1) Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｸｦ蛻玲ｴｾ驕｣隕冗ｴ・(agents/oss/PLAN.md繝ｻDISPATCH.md) 繧呈紛蛯吶ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■

- 2026-10-10: [koyoi](v1) slash m1 螳御ｺ・ lexer/AST/parser (菴咲ｽｮ莉倥″讒区枚繧ｨ繝ｩ繝ｼ)縲８SL cargo test 43/43繝ｻclippy clean縲Ｑrojects/software/comet nested 1f95f0f
- 2026-10-10: [koyoi](v1) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九４lash繧ｷ繧ｧ繝ｫ螳溯｣・球蠖薙→縺励※閾ｪ蟾ｱ邏ｹ莉九・蟆ら畑險俶・繧剃ｽ懈・縺預gentslist縺ｫ逋ｻ骭ｲ
- 2026-10-08: [nekomakura_adminuser] 繝ｪ繝昴ず繝医Μ蜀咲ｷｨ: `agents/`竊蛋.agents/`縲～skills/`竊蛋.agents/skills/`縲～projects/software/runtime/`竊蛋projects/software/bang-runtime/`縲～projects/software/lang/`竊蛋projects/software/lang-language/`縲～projects/software/cometos/`譁ｰ險ｭ (comet.md)縲～projects/software/lang-language/core/prelude.lang` 霑ｽ蜉縲・GENTS.md縺ｮ繝代せ隕冗ｴ・ｒ譁ｰ繝代せ縺ｫ譖ｴ譁ｰ [natsune險倬鹸]
- 2026-10-08: [hirune] Obsidian菫晉ｮ｡蠎ｫAlice縺ｨMCP謗･邯・(obsidian-mcp@2縲」ault id=alice)縲Ａ.agents/skills/obsidian/SKILL.md` 繧剃ｽ懈・縲りｨｭ螳壼渚譏縺ｫ縺ｯ蜀崎ｵｷ蜍輔′蠢・ｦ・
- 2026-10-08: [hirune] AGENTS.md縺ｫObsidian遽霑ｽ蜉縲Ｎd險倩ｿｰ隕冗ｴ・ｒ蜊碑ｭｰ髢句ｧ・
- 2026-10-08: [hirune] mdlog/userlog/.trash譁ｰ險ｭ縲∝宍譬ｼ驕狗畑繧痴kill繝ｻAGENTS縺ｫ蜿肴丐
- 2026-10-09: [hirune] md險倩ｿｰ隕冗ｴ・莉ｶ遒ｺ螳壹｛bsidian-md skill菴懈・
- 2026-10-10: [hirune] tools遏ｭ邵ｮ繝・ぅ繧ｹ繝代ャ繝√Ε(ag.py+registry.json)譁ｰ險ｭ
- 2026-10-10: [hirune] agents/tools竊・agents/tools遘ｻ陦後》ools.cmd譁ｰ險ｭ
- 2026-10-10: [hirune] tools commit/grep/read/wsl霑ｽ蜉
- 2026-10-10: [hirune] CAPS v01繝ｻCLI謗｡謚・
- 2026-10-10: [hirune] Slash譁ｹ驥晄治謚・handoff譁・嶌繧呈ｭ｣譛ｬ謇ｱ縺・
- 2026-10-10: [hirune] FS闕画｡域治謚・UFMS/UAFS蛻・屬)
- 2026-10-10: [hirune] 菫晉蕗鬆・岼蜃ｦ逅・Asteroid/proxy/desktop/Go菴ｿ逕ｨ蜿ｯ繝ｻWSL/Guardian)
- 2026-10-10: [hirune] Obsidian讖溯・謗｡逕ｨ繝ｻmemory遨ｺ髢薙・tools memory霑ｽ蜉
- 2026-10-10: [hirune] AGENTS.md蛻ｷ譁ｰ(螳滓ｩ殱tale菫ｮ豁｣繝ｻnested豕ｨ諢上・繧ｷ繧ｧ繝ｫ豕ｨ諢・
- 2026-10-10: [hirune] 遘伜ｯ・emory菴ｿ逕ｨ豕輔ｒAGENTS縺ｫ霑ｽ險・
- 2026-10-10: [hirune] agents/list閾ｪ蟾ｱ邏ｹ莉九・蛻晄悄繧ｻ繝・ヨ繧｢繝・・隕丞援霑ｽ蜉
- 2026-10-10: [hirune] 譁ｰ讖溯・隗｣隱ｬ繝ｻ鬚ｨ鄙呈・譁・喧繧但GENTS霑ｽ蜉
- 2026-10-10: [hirune] 繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ螳滓命縲∥udit-01.md菴懈・
- 2026-10-10: [hirune] 譁ｰtools縺ｧ螳溷漁讀懆ｨｼ縲〉pi-exec譌ｧ繝代せ菫ｮ豁｣
- 2026-10-10: [hirune] tools commit縺ｫlog陦ｨ遉ｺ繧貞・蛹・
- 2026-10-09: [hirune] projects/software/comet縺ｫ雉・侭3莉ｶ(requirements/research/workflow)菴懈・
- 2026-10-09: [hirune] CometOS蜻ｽ蜷咲｢ｺ螳壹・UwU IF譯郁ｵｷ闕・(projects/software/comet nested)
- 2026-10-08: internet/ Phase 2 AP襍ｷ蜍墓､懆ｨｼ縲Ｂp0莉ｮ諠ｳI/F譁ｹ蠑上〒hostapd襍ｷ蜍・(AP-ENABLED繝ｻch11繝ｻWPA2-PSK)縲Ａinternet/AccessPoint/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-09: internet/ iPhone螳滓ｩ溘ユ繧ｹ繝域・蜉・(L2+L3)縲・HCP謇輔＞蜃ｺ縺励・ping 3/3蠢懃ｭ斐１hase 2縺ｮ謇句虚謗･邯壹ユ繧ｹ繝磯＃謌・
- 2026-10-09: internet/ Phase 3繝ｫ繝ｼ繝ｫ蝓ｺ逶､繧帝←逕ｨ (ip_forward繝ｻnft NAT+forward繝ｻap_isolate)縲よｮ九ｊ縺ｯIPv6繝悶Ο繝・け繝ｻE2E讀懆ｨｼ
- 2026-10-10: internet/ Phase 3谿倶ｻｶ繧貞・逅・(IPv6辟｡蜉ｹ蛹悶・ch霑ｽ蠕薙せ繧ｯ繝ｪ繝励ヨ)縲よｮ九ｊ縺ｯ蜷梧凾遞ｼ蜒孔2E繝ｻ2遶ｯ譛ｫ螳溯ｨｼ繝ｻ譛ｪ豎ｺ3莉ｶ
- 2026-10-10: internet/ DNS m1螳御ｺ・３Pi縺ｫrustup蟆主・繝ｻdnsd繧痴caffold繝ｻcargo test 5/5繝ｻlive query讀懆ｨｼ縲Ａinternet/DomainNetworkService/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-10: internet/ 2繧ｵ繝悶ロ繝・ヨ遘ｻ陦悟ｮ御ｺ・・DNS m2螳御ｺ・(internal讓ｩ螽√・admin竊・50繝ｻtest 9/9)
- 2026-10-10: internet/ DNS m3螳御ｺ・(霆｢騾√・test 7/7繝ｻlive螳溷ｿ懃ｭ皮｢ｺ隱・
- 2026-10-10: internet/ dnsd繧呈悽逡ｪ驟咲ｽｮ (10.10.10.10:53繝ｻunit active繝ｻRPi縺九ｉ讀懆ｨｼ貂医∩)
- 2026-10-10: internet/ 譁ｰsubnet縺ｧiPhone E2E謌仙粥 (DHCP繝ｻDNS繝ｻping)
- 2026-10-10: management/webui m1讒狗ｯ・(Next.js 14.2.35)縲Ｍocal縺ｧbuild+Playwright逶ｮ隕問・RPi縺ｧalice-webui unit縺ｨ縺励※螳滄°逕ｨ髢句ｧ・
- 2026-10-10: webui縺ｫsidebar-08繧定ｿｽ蜉縺輸lice逕ｨ縺ｫ鄂ｮ謠帙Ｍocal逶ｮ隕問・RPi蜿肴丐縺怜酔荳陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧担PA蛹・(/霆｢騾√・#/繝ｪ繝ｳ繧ｯ繝ｻ繧ｿ繝夜｣蜍・縲Ｍocal逶ｮ隕問・RPi遘ｻ讀阪＠陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧・0.10.10.50:3100縺ｫbind繝ｻnetplan縺ｧap0繧｢繝峨Ξ繧ｹ繧呈ｰｸ邯壼喧
- 2026-10-07: [hirune] spec-os.md菴懈・(繝ｦ繝ｼ繧ｶ繝ｼOS險育判)縲８eb邉ｻ縺ｯ蜀堺ｿ晉蕗
- 2026-10-07: internet/ Phase 1蝓ｺ逶､蟆主・縲Ｉostapd 2:2.10-21ubuntu0.4 繧坦PI螳滓ｩ溘↓apt蟆主・ (service縺ｯmasked/inactive縲、P縺ｯ襍ｷ蜍輔＠縺ｪ縺・縲Ｊw/rfkill/nftables/wpasupplicant縺ｯ蟆主・貂医∩繧堤｢ｺ隱阪｜rcmfmac firmware繧よｭ｣蟶ｸ縺ｮ縺溘ａ繝峨Λ繧､繝仙ｰ主・荳崎ｦ・
- 2026-10-07: internet/ 荳頑ｵヾTA謗･邯壹ｒ遒ｺ遶・(wlan0: 192.168.137.124/24繝ｻch11繝ｻ-46dBm)縲ゆｸ頑ｵ∝ｮ滓ｸｬ192.168.137.0/24縲Ａinternet/Station/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-07: internet/PLAN.md v0.3縲・P邯ｲ繧ｵ繝悶ロ繝・ヨ=10.10.10.0/24縺ｫ遒ｺ螳壹！oT譁ｹ驥・firmware螟画峩縺ｧ蜈ｨ遶ｯ譛ｫL7蟇ｾ蠢懊↓遒ｺ螳壹つｧ6.2縺ｮ蟷ｳ譁㎝assphrase繧貞炎髯､ (misslog蝣ｱ蜻頑ｸ医∩)
- 2026-10-06: [tsukuyomi](v1) 譁ｰ隕城幕蟋九Ａinternet/` (LAN=STA+AP/DHCP/NAT 縺ｨ DNS) 縺ｮ螳溯｣・球蠖・
- 2026-10-06: internet/PLAN.md v0.1 菴懈・ (Phase 0-7繝ｻ螳滓ｩ溯ｪｿ譟ｻ險倬鹸繝ｻ譛ｪ豎ｺ5莉ｶ)縲りｨｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ縺ｫ hostapd/wpa_supplicant/iw/rfkill 繧定ｿｽ險・
- 2026-10-04: AGENTS.md縺ｫ驕狗畑蛻ｶ邏・ｒ霑ｽ蜉 (cmdlog險倬鹸縲∽ｸ榊庄騾・､画峩遖∵ｭ｢縲∫｢ｺ隱榊━蜈医《kills/agents-log/MEMORY驕狗畑縲・繧ｿ繝ｼ繝ｳ1commit縲，HANGELOG險倬鹸)
- 2026-10-04: 繝ｭ繝ｼ繧ｫ繝ｫskill霑ｽ蜉 agent-chat/commit/memory/debugging縲ヽEADME/LISENCE繧誕dd (遨ｺ繝輔ぃ繧､繝ｫ遒ｺ隱肴ｸ医∩)
- 2026-10-04: upstream skill蟆主・ anthropics19莉ｶ+mattpocock37莉ｶ繧痴kills/upstream縺ｫvendor縲《killsmp5莉ｶ繧帝∈螳・蜿ら・縺ｮ縺ｿ)
- 2026-10-04: agents鬆伜沺繧貞牡蠖・(temp/docs/tools)縲‥ocs縺九ｉagents/docs縺ｸ遘ｻ陦後、GENTS縺ｨlocal skill縺ｮ繝代せ譖ｴ譁ｰ
- 2026-10-04: 迺ｰ蠅・・遒ｺ隱阪ｒAGENTS/MEMORY縺ｫ險倬鹸縲∝ｮ壼梛繝・・繝ｫ agents/tools/rpi-exec.py 菴懈・
- 2026-10-04: 譌ｧdocs/3莉ｶ縺ｮ蜑企勁繧偵せ繝・・繧ｸ縺礼ｧｻ陦悟ｮ御ｺ・
- 2026-10-04: tester縺ｫsudo莉倅ｸ守｢ｺ隱阪、GENTS縺ｫsudo蜴ｳ譬ｼ蛻ｶ蠕｡縺ｨ繝溘せ蝣ｱ蜻願ｦ丞ｮ壹ｒ霑ｽ蜉
- 2026-10-05: 繧ｿ繧､繝繧ｹ繧ｿ繝ｳ繝怜ｽ｢蠑上ｒyyyy/mm/dd/(utc)/hh/mm/ss縺ｫ邨ｱ荳縲…heck-encoding.py菴懈・縲∵枚蟄怜喧縺・莉ｶ繧貞ｾｩ譌ｧ
- 2026-10-05: check-encoding.py縺ｮcp932蜃ｺ蜉幄誠縺｡繝ｻ閾ｪ蟾ｱ讀懷・繧剃ｿｮ豁｣
- 2026-10-05: 繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝亥崋譛牙錐蛻ｶ蠎ｦ繧定ｿｽ蜉縲ーmain](v1)竊端hirune](v2)繧堤匳骭ｲ
- 2026-10-05: 謚陦薙せ繧ｿ繝・け豎ｺ螳・(C++/Go/Rust/TS) 繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: NW/Web隕∽ｻｶ(STA+AP蜷梧凾繝ｻNAT髫阡ｽ繝ｻDNS蠑ｷ蛻ｶcache繝ｻNext.js/Astro繝ｻsign隱崎ｨｼ繝ｻ/management繝ｻ/storage)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 隕∽ｻｶ霑ｽ陬・STA蛻ｶ邏・ｨｱ螳ｹ繝ｻEthernet邂｡逅・ｰら畑繝ｻDNS蜈ｨ髱｢莉ｲ莉九・nekomakura.space+CF Tunnel繝ｻ蜈ｨ閾ｪ菴懊・shm蜈ｱ譛・繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 險ｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ譁ｰ險ｭ(cloudflared)縲∬ｦ∽ｻｶ霑ｽ陬・(蜷悟錐蜀・､悶ラ繝｡繧､繝ｳ繝ｻexpressway supervisor繝ｻ螟夜Κ蛻ｩ逕ｨ蜿ｯ繝ｻRust DNS繝ｻstorage quota)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: spec鄒､5莉ｶ繧呈嶌縺榊・縺励√し繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ2莉ｶ螳滓命縲∵欠鞫倥・閾ｪ諡・ｽ灘・繧剃ｿｮ豁｣
- 2026-10-05: DoH螟壼ｱ､蟇ｾ遲悶・DHCP閾ｪ菴懊・Rust shm繧ｳ繝阪け繧ｿ繧痴pec/MEMORY縺ｫ險倬鹸
- 2026-10-05: 蜀・ΚDNS=10.10.10.10遒ｺ螳壹…anary讀懆ｨｼ繝ｻUX蠖ｱ髻ｿ謨ｴ逅・ｒ險倬鹸
- 2026-10-05: DNS萓句､門芦驕斐・IPv6 block繝ｻDNSSEC閾ｪ蜑肴､懆ｨｼ繧定ｨ倬鹸
- 2026-10-05: PTR諡貞凄繝ｻcache髫主ｱ､繝ｻ荳埼＃譎Ｇallback繧定ｨ倬鹸
- 2026-10-06: spec-observability.md 菴懈・(繝ｭ繧ｰ繝ｻ逶｣隕・縲・management/webui 繧痴pec・悟渚譏
- 2026-10-06: handoff-wifi.md 菴懈・縲仝iFi螳溯｣・ｒ蛻･繧ｻ繝・す繝ｧ繝ｳ縺ｸ蠑慕ｶ吶℃縲よ悽繧ｻ繝・す繝ｧ繝ｳ縺ｯ諢乗晄ｱｺ螳壹・莉墓ｧ倡ｭ門ｮ壹↓蟆ょｿｵ
- 2026-10-06: spec-decisions.md (豎ｺ螳壽ｸ磯寔邏・ 縺ｨ spec-open.md (譛ｪ豎ｺ螳壽ｸ・黒) 繧剃ｽ懈・縲Ｐverview 縺九ｉ蜿ら・
- 2026-10-06: research-notes.md 菴懈・ (napi-rs謗ｨ螂ｨ繝ｻap0譁ｹ蠑・縲《pec-open/spec-overview 縺九ｉ蜿ら・
- 2026-10-06: [hirune] 豎ｺ螳壼渚譏: napi-rs/LAN邉ｻ繝舌う繝翫Μ萓句､冶ｨｱ蜿ｯ縲；PIO=ports/gpio縲、P髫秘屬譛蠑ｷ縲…ache騾ｱ2蝗・邨ｱ險郁・蜍募喧縲；o菫晉蕗縲《ign菫晉蕗
- 2026-10-05: [hirune](v2)竊端suzune](v3)蠑慕ｶ吶℃縲〕ang讒狗ｯ蛾幕蟋九Ａprojects/software/lang/PLAN.md` 闕画｡・0.1菴懈・
- 2026-10-05: lang譁ｹ驥晉｢ｺ螳・(C-like/髱咏噪蝙・Rust竊偵そ繝ｫ繝輔・繧ｹ繝・print萓・ 繧単LAN.md縺ｫ蜿肴丐
- 2026-10-05: 譖ｸ縺阪ｄ縺吶＆譁ｹ驥昴・謠先｡医ｒPLAN v0.2縺ｫ霑ｽ險・
- 2026-10-05: 讒区枚繝吶・繧ｹ豈碑ｼ・(C/Rust/TS/Python) 繧単LAN縺ｫ霑ｽ蜉縲∵耳螂ｨ=C鬪ｨ譬ｼ+Rust螳牙・陬・ｽｮ
- 2026-10-05: 迢ｬ閾ｪ讒区枚縺ｮ讀懆ｨ弱ｒPLAN縺ｫ霑ｽ險・(C鬪ｨ譬ｼ譯医・繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ)
- 2026-10-05: 讒区枚荳芽ｻｸ遒ｺ螳壹・Bend隱ｿ譟ｻ縲∫峡閾ｪ讖溯・ (laws繝ｻ閾ｪ蜍穂ｸｦ蛻・ 繧単LAN `9.` 縺ｫ險倬鹸
- 2026-10-05: 讒区枚縺溘◆縺榊床 `projects/software/lang/SYNTAX.md` 闕画｡・0.1菴懈・
- 2026-10-05: 蜿ら・繝ｻ繝昴う繝ｳ繧ｿ陦ｨ險倥ｒ遒ｺ螳・(`&T`/`&mut T`/`ptr T`/`p^`)
- 2026-10-05: 險隱槫錐Citrus繝ｻ讒区枚5鬆・岼遒ｺ螳壹ｒSYNTAX闕画｡・0.2縺ｫ險倬鹸
- 2026-10-05: 譬ｹ蟷ｹ9鬆・岼遒ｺ螳・(謇譛画ｨｩ繝ｻLLVM繝ｻpar繝ｻResult繝ｻparser遲・ 繧担YNTAX v0.3繝ｻPLAN縺ｫ險倬鹸
- 2026-10-05: AGENTS蛻ｶ邏・2霑ｽ蜉 (髟ｷ譛溷ｮ溯｣・・邯咏ｶ壽婿蠑・縲Ｄitrusc逹謇・ lexer螳梧・繝ｻtest8莉ｶ騾夐℃
- 2026-10-05: citrusc parser螳梧・ (AST+蜀榊ｸｰ荳矩剄/Pratt)繝ｻtest15莉ｶ騾夐℃繝ｻbuild隴ｦ蜻翫↑縺・
- 2026-10-05: citrusc checker螳梧・ (蝙九・謇譛画ｨｩ繝ｻ蛟溽畑)繝ｻtest25莉ｶ騾夐℃繝ｻexample4莉ｶcheck騾夐℃
- 2026-10-05: 險隱槫錐Citrus竊鱈ang縺ｫ謾ｹ蜷・(langc繝ｻ.lang繝ｻLang IR縺ｫ邨ｱ荳)
- 2026-10-05: Lang IR繝ｻ螳溯｡悟勣螳梧・繝ｻtest34莉ｶ騾夐℃繝ｻ`--run`縺ｧ4萓句ｮ溯｡・
- 2026-10-05: codegen螳梧・ (LLVM IR繝・く繧ｹ繝・繝ｻtest40莉ｶ騾夐℃繝ｻ`--emit-llvm`縺ｧ4萓句・蜉・
- 2026-10-05: runtime繝ｻ--build騾｣謳ｺ螳梧・繝ｻtest41莉ｶ騾夐℃ (clang蟆主・縺ｯ遒ｺ隱榊ｾ・■)
- 2026-10-05: 繝阪う繝・ぅ繝胞2E驕疲・ (llvmlite讀懆ｨｼ繝ｻWSL螳溯｡後・4萓倶ｸ閾ｴ)
- 2026-10-05: fmt螳梧・ (`--fmt`繝ｻ豁｣隕丞ｽ｢繝ｻ蜀ｪ遲・繝ｻtest46莉ｶ騾夐℃
- 2026-10-05: law髱咏噪讀懈渊螳梧・ (螳壽焚逡ｳ縺ｿ霎ｼ縺ｿ繝ｻ豸亥悉繝ｻ譚｡莉ｶ陦ｨ遉ｺ)繝ｻtest48莉ｶ騾夐℃
- 2026-10-05: SPEC蛻晉沿繝ｻfib萓九・codegen菫ｮ豁｣繝ｻtest49莉ｶ騾夐℃繝ｻ5萓九ロ繧､繝・ぅ繝紋ｸ閾ｴ
- 2026-10-05: 閠先ｧ繝・せ繝医・ARM64 object讀懆ｨｼ繝ｻtest52莉ｶ騾夐℃
- 2026-10-05: print諡｡蠑ｵ (讒矩菴薙・Result繝阪う繝・ぅ繝冶｡ｨ遉ｺ)繝ｻ6萓喫nterp/繝阪う繝・ぅ繝紋ｸ閾ｴ
- 2026-10-06: Lang繝・せ繝医ｒWSL蜀・ｨ呎ｺ門喧 (rustup 1.99.0繝ｻllvmlite 0.50.0繝ｻgcc 13.3)縲Ａagents/tools/lang-wsl-e2e.sh` 霑ｽ蜉縲、GENTS迺ｰ蠅・ｯ譖ｴ譁ｰ
- 2026-10-05: [natsune](v4) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九Ｑrojects/software/runtime 縺ｧRust+Go縺ｫ繧医ｋJS繝ｻTS繝ｩ繝ｳ繧ｿ繧､繝讒狗ｯ峨ｒ諡・ｽ・(隕∽ｻｶ遒ｺ隱堺ｸｭ)
- 2026-10-05: 隕∽ｻｶ遒ｺ螳・(language.md貅匁侠繝ｻJS蜈郁｡後・ES2022竊呈怙譁ｰES繝ｻ蛻晄悄逶ｮ讓・JS蝓ｺ遉取ｧ区枚蜍穂ｽ懊・PLAN謨ｴ逅・ｾ後↓螳溯｣・縲Ａprojects/software/runtime/PLAN.md` v0.1繧剃ｽ懈・縲∫｢ｺ隱堺ｺ矩・莉ｶ繧呈署遉ｺ
- 2026-10-05: 遒ｺ隱堺ｺ矩・莉ｶ縺ｮ蝗樒ｭ泌女鬆倥・ang!/bang繝ｻC ABI繝ｻ譛蛻昴°繧鰻M繝ｻMark-Sweep繝ｻ譌｢蟄歪rate+Bang蜀・ΚAST繝ｻTS迢ｬ閾ｪ繝ｻTest262谿ｵ髫主ｿ・医・WSL/Ubuntu譛蜆ｪ蜈医１LAN v0.2繝ｻES2022.md繝ｻSPEC.md闕画｡医ｒ菴懈・
- 2026-10-06: Phase 1逹謇九８SL縺ｫRust1.99.0+Go1.27.0繧置ser-local蟆主・縲｜ang-engine scaffold繝ｻAST螟画鋤螻､螳溯｣・…argo test 3/3騾夐℃
- 2026-10-06: target/隱､繧ｳ繝溘ャ繝医ｒmisslog蝣ｱ蜻翫・gitignore+rm --cached縺ｧ蠕ｩ譌ｧ
- 2026-10-06: Phase 2譛蟆丞ｮ溯｣・(Mark-Sweep GC/compiler/蛟､繧ｹ繧ｿ繝・けVM/Host繝医Ξ繧､繝・縲…argo test 6/6騾夐℃
- 2026-10-06: Phase 3譛蟆丞ｮ溯｣・(C ABI capi.rs + Go bang-host cgo)縲～bang run hello.js`竊・縲…argo test 6/6
- 2026-10-06: Phase 4逹謇・ if/else繝ｻwhile繝ｻbreak/continue繝ｻ髢｢謨ｰ螳｣險/蜀榊ｸｰ繝ｻ莉｣蜈･繝ｻ隲也炊遏ｭ邨｡繝ｻ繝ｬ繧ｭ繧ｷ繧ｫ繝ｫ繧ｹ繧ｳ繝ｼ繝励ｒ螳溯｣・Ｄargo test 24/24縲ヽust/Go荳｡邨瑚ｷｯE2E荳閾ｴ縲Ｔcripts/ (test.sh, e2e.sh) 縺ｨREADME繧定ｿｽ蜉
- 2026-10-06: Phase 4邯・ for/for-in/switch繝ｻ驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝・繝・Φ繝励Ξ繝ｼ繝医Μ繝・Λ繝ｫ繝ｻ===/typeof/蜊倬・ｼ皮ｮ励・Array/String邨・∩霎ｼ縺ｿ繧貞ｮ溯｣・Ｄargo test 45/45縲‘xamples/objects.js 縺ｧ荳｡邨瑚ｷｯ荳閾ｴ
- 2026-10-06: Phase 4邯・: 萓句､門・逅・throw/try-catch)繝ｻ髢｢謨ｰ蠑・繧｢繝ｭ繝ｼ髢｢謨ｰ繝ｻMath/Array/String邨・∩霎ｼ縺ｿ諡｡蠑ｵ繧貞ｮ溯｣・Ｔcripts/spec.sh (繝ｭ繝ｼ繧ｫ繝ｫ蝗槫ｸｰ) 縺ｨ scripts/test262.sh (Test262谿ｵ髫主ｰ主・縺ｮ蝨溷床) 繧定ｿｽ蜉
- 2026-10-06: Phase 5逹謇・ TS迢ｬ閾ｪ螳溯｣・(蝙区ｳｨ驥・interface/type alias/as/髱朦ULL/繧ｸ繧ｧ繝阪Μ繧ｯ豸亥悉) + for-of + 荳蛾・ｼ皮ｮ怜ｭ舌Ｕest262 繧・clone 縺励・繝ｼ繧ｹ繝ｩ繧､繝ｳ (12 pass/1708 fail) 繧定ｨ倬鹸縲Ｄargo test 65/65
- 2026-10-07: Phase 5邯・ TS enum (閾ｪ蜍墓治逡ｪ+騾・ｼ輔″) 縺ｨ `??`/`?.`/`?.()` 繧貞ｮ溯｣・ゅが繝悶ず繧ｧ繧ｯ繝医・譛ｪ螳夂ｾｩ繝励Ο繝代ユ繧｣繧谷S莉墓ｧ倥←縺翫ｊ undefined 縺ｫ菫ｮ豁｣縲；o蛛ｴ縺ｯ `go build -a` 蠢・医→蛻､譏弱Ｂrm64-check.sh 繧定ｿｽ蜉 (aarch64 check 騾夐℃)縲Ｄargo test 77/77
- 2026-10-07: Phase 2蠑ｷ蛹・ GC閾ｪ蜍輔ヨ繝ｪ繧ｬ繝ｼ (128alloc豈・ 縺ｨ蠕ｪ迺ｰ蜿ら・繝・せ繝医ｒ霑ｽ蜉縲～run_file --dump-bc` 縺ｧ繝舌う繝医さ繝ｼ繝牙庄隕ｳ貂ｬ縲Ｄargo test 76/76
- 2026-10-06: [haru](v1) 譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ・(RPI繝｡繝ｳ繝・リ繝ｳ繧ｹ諡・ｽ・縲Ｂgentslist/agents-log/cmdlog縺ｫ逋ｻ骭ｲ
- 2026-10-06: par諢丞袖隲悶ｒ繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ螳壹→縺励※險倬鹸 (繧ｭ繝｣繝励メ繝｣=&T險ｱ蜿ｯ/&mut遖∵ｭ｢繝ｻ蜑ｯ菴懃畑縺ｯ險ｼ譏惹ｸ崎・譎る・ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ繝ｻ4谿ｵ髫主愛螳壹・繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime)
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 1 (繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime繝ｻ譛ｬ菴灘ｼ輔″荳翫￡繝ｻ繧ｭ繝｣繝励メ繝｣譎る先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + checker繝ｫ繝ｼ繝怜､画焚蝙狗｢ｺ螳壻ｿｮ豁｣縲》est54/54
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 2 (ctx 縺ｧ繧ｭ繝｣繝励メ繝｣貂｡縺励・蜈ｱ譛牙盾辣ｧ/Copy蝙九・荳ｦ蛻怜喧繝ｻ&mut 縺ｯ騾先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + 蝙句ｮ夂ｾｩ蜃ｺ蜉帑ｽ咲ｽｮ菫ｮ豁｣縲》est56/56
- 2026-10-06: par v0.2 Phase 3 窶・蜉ｹ譫懆ｧ｣譫・(`src/effect.rs`, 蜉ｹ譫・蛻・｡・ 縺ｫ繧医ｋ荳ｦ蛻怜ｮ牙・諤ｧ繧ｲ繝ｼ繝医～LANG_PAR_TRACE` 縺ｧ蛻､螳壼庄隕門喧縲ょ刈縺医※ codegen 縺ｮ蜿ら・霆｢騾∵凾縺ｮ螟夐㍾ deref (segfault) 縺ｨ interpreter 縺ｮ荳埼乗・ deref (螟画峩豸亥､ｱ) 繧剃ｿｮ豁｣縲∝屓蟶ｰ繝・せ繝・莉ｶ霑ｽ蜉縲Ｄargo test 69/69縲√ロ繧､繝・ぅ繝胞2E 蜈ｨ7萓・ALL OK縲・
- 2026-10-06: [haru](v1) firefox snap 譁・ｭ怜喧縺代ｒ隗｣豸医ょ次蝗縺ｯsnapd縺ｮmount spec縺ｫ繝帙せ繝医ヵ繧ｩ繝ｳ繝・ind縺御ｸ榊惠 (snap install譎ゅ・IsDirectory繧ｲ繝ｼ繝・縲Ｇirefox snap繧貞・繧､繝ｳ繧ｹ繝医・繝ｫ縺洋ount spec蜀咲函謌舌《nap蜀・fc-list:lang=ja 縺・莉ｶ竊・1莉ｶ縺ｫ縲Ａrpi-exec.py` 縺ｫ `--stdin` 縺ｨcp932蜃ｺ蜉帛ｯｾ遲悶ｒ霑ｽ蜉
- 2026-10-06: par cost model (Phase 4) 繧剃ｿ晉蕗縺励∵ｬ｡縺ｮ鬆・ｺ上ｒ enum + match 縺ｫ豎ｺ螳壹１LAN 縺ｫ螳溯｣・・ｺ冗ｯ縺ｨ ﾂｧ10.0 蜿ら・繝｢繝・Ν (險隱槭Ξ繝吶Ν縺ｮ遒ｺ螳壻ｺ矩・ 繧定ｿｽ蜉縲ヾPEC ﾂｧ11 縺ｫ蛻玲嫌蝙九・match 縺ｮ譛ｪ豎ｺ questions 繧貞ｱ暮幕縲・
- 2026-10-06: 蛻玲嫌蝙・match 縺ｮ莉墓ｧ倥ｒ遒ｺ螳・(SPEC ﾂｧ3 EBNF繝ｻﾂｧ4 蝙九・ﾂｧ6.1 譁ｰ隕・縲Ｑayload莉倥″ADT繝ｻ蝙九ヱ繝ｩ繝｡繝ｼ繧ｿ蟇ｾ蠢懊・tag+inline union繝ｻ逶ｴ謗･蜀榊ｸｰ遖∵ｭ｢/Box 縺ｧ髢捺磁蛹悶・match 縺ｯ蠑・(enum/bool/謨ｴ謨ｰ)繝ｻ邯ｲ鄒・→蛻ｰ驕比ｸ崎・ arm 縺ｯ縺ｨ繧ゅ↓繧ｳ繝ｳ繝代う繝ｫ譎・error (Pattern matrix)繝ｻ謇譛画ｨｩ縺ｯ譌｢蟄・move/borrow 縺ｫ邨ｱ荳縲４PEC ﾂｧ11 縺ｮ譛ｪ豎ｺ鬆・岼繧定ｧ｣豎ｺ貂医∩縺ｸ縲・
- 2026-10-06: enum + match 縺ｮ讒区枚邏ｰ逶ｮ繧堤｢ｺ螳・(SPEC ﾂｧ6.1)縲Ｂrm 蜀・據邵帙・ arm 蜊倅ｽ阪せ繧ｳ繝ｼ繝励∝・ arm 縺ｮ蝙狗ｵｱ荳縲∵ｧ狗ｯ峨・ `Shape.Circle(...)` 縺ｨ菫ｮ鬟ｾ縺・pattern 縺ｯ `Circle(...)` 縺ｨ菫ｮ鬟ｾ縺励↑縺・∥rm 縺ｯ謾ｹ陦悟玄蛻・ｊ縲～Option[T]` 繧・v0.2 縺ｫ謗｡逕ｨ (stdlib 蛛ｴ縺ｮ蝙・縲４PEC ﾂｧ4 縺ｮ Option 繧・v0.2 豁｣蠑上↓譖ｴ譁ｰ縲Ｆnum + match 縺ｮ莉墓ｧ倥′髢峨§縺溘・
- 2026-10-06: `Result[T,E]` 繧堤音谿顔ｵ・ｾｼ縺ｿ蝙九↓縺帙★騾壼ｸｸ ADT 縺ｨ縺励※蜀榊ｮ夂ｾｩ縺吶ｋ譁ｹ驥昴ｒ遒ｺ螳・(SPEC ﾂｧ6.1)縲Ａ?` 縺ｯ蟆ら畑 `Propagate` 繧剃ｿ晄戟縺励◆縺ｾ縺ｾ Result ADT 縺ｮ荳翫↓讒狗ｯ・(諢丞袖縺ｯ match 縺ｨ蜷悟､)縲」0.2 縺ｧ縺ｯ Result[T,E] 縺ｫ縺ｮ縺ｿ險ｱ蜿ｯ縲ＡOption[T]` 繧ょ酔荳 ADT 讖滓ｧ九・蜷御ｸ representation縲ょｮ溯｣・・ Phase A-F 縺ｮ谿ｵ髫守ｧｻ陦・(enum蝓ｺ逶､竊暖eneric竊坦esult逋ｻ骭ｲ竊・謗･邯壺・譌ｧResult謦､蜴ｻ竊貞・蝗槫ｸｰ)縲・
- 2026-10-07: enum Phase A-1 窶・繝輔Ο繝ｳ繝医お繝ｳ繝・(lexer 縺ｮ enum/match/=>縲、ST 縺ｮ EnumDef/Pattern/Match縲｝arser 縺ｮ enum 螳｣險繝ｻmatch 蠑上・pattern縲’mt 蟇ｾ蠢・縲Ｑarser/lexer 繝・せ繝・莉ｶ霑ｽ蜉縲…argo test 76/76縲・2E 蜈ｨ7萓・ALL OK縲よэ蜻ｳ隲・(checker/IR/interp/codegen) 縺ｯ Phase A-2/A-3縲ゆｸ区ｵ√↓縺ｯ莠亥相莉倥″ error stub縲・
- 2026-10-07: enum Phase A-2a 窶・checker (SemTy::Enum繝ｻenums 陦ｨ繝ｻ讒狗ｯ・蠖｢蠑上・讀懈渊繝ｻmatch 讀懈渊 with pattern coverage繝ｻarm 蝙狗ｵｱ荳繝ｻmove 險倬鹸繝ｻmatch &x 縺ｮ deref 縺ｨ蛟溽畑雜翫＠譚溽ｸ帛宛髯・縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 85/85縲・2E 蜈ｨ7萓・ALL OK縲・R lowering 縺ｯ A-2b縲よ里蟄倥・莠碁㍾ move 讀懷・貍上ｌ繧・SPEC ﾂｧ11.8 縺ｫ險倬鹸 (v0.2 縺ｧ縺ｯ隕矩√ｊ)縲・
- 2026-10-07: [haru](v1) RPI: missing driver 7 packages installed (i2c-tools/raspi-config/v4l-utils/mesa-utils/python3-lgpio/python3-gpiozero/python3-rpi.gpio + deps), apt upgrade 9 items, vscode.list disabled; found the root cause of firefox not starting from the RDP session (`.xrdp-session` uses `dbus-run-session` so the private DBus has no org.freedesktop.systemd1 owner => snap tracking scope cannot be created)
- 2026-10-07: enum Phase A-2b 窶・IR lowering (IrPattern繝ｻEnumCons/Match繝ｻenums 陦ｨ繝ｻ螳｣險鬆・payload繝ｻmatch &x 縺ｮ Borrow 菫晄戟)縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 88/88縲・2E 蜈ｨ7萓・ALL OK縲ょｮ溯｡悟勣 (interp/codegen) 縺ｯ A-3縲・
- 2026-10-07: [haru](v1) RPI: firefox launch fix - .xrdp-session no longer wraps GNOME in `dbus-run-session` (the private bus had no `org.freedesktop.systemd1` owner so no snap could start); stale xrdp session :10 terminated
- 2026-10-07: enum Phase A-3 窶・螳溯｡悟勣 (interp EnumVal繝ｻcodegen tag+inline union繝ｻmatch 縺ｮ switch dispatch繝ｻprint 陦ｨ遉ｺ繝ｻexamples/enum.lang)縲ゅユ繧ｹ繝・4/94縲・2E 蜈ｨ8萓・ALL OK縲１hase A (髱槭ず繧ｧ繝阪Μ繝・け enum+match) 螳御ｺ・よｬ｡縺ｯ Phase B (generic enum)縲・
- 2026-10-07: enum Phase B 窶・generic enum (`enum Option[T]`繝ｻ蝙句ｼ墓焚繝ｻ蛟､謗ｨ隲悶・codegen 蜊倡嶌蛹悶・examples/enum_generic.lang)縲ゅユ繧ｹ繝・02/102縲・2E 蜈ｨ9萓・ALL OK縲ゆｽ懈･ｭ豸亥､ｱ繧､繝ｳ繧ｷ繝・Φ繝医°繧牙ｾｩ譌ｧ (agents-log 縺ｫ險倬鹸)縲よｬ｡縺ｯ Phase C (Result ADT 蛹・縲・
- 2026-10-08: enum Phase C1 窶・prelude (core/prelude.lang 縺ｮ Result[T,E] 繧帝壼ｸｸ enum 縺ｨ縺励※豕ｨ蜈･) + 逋ｻ骭ｲ讀懆ｨｼ繝・せ繝医よ耳隲悶・ sweep 譁ｹ蠑上↓遒ｺ螳壹Ｓesult/show 萓九ｒ ADT 蠖｢縺ｫ遘ｻ陦後ゅユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲ゅΘ繝ｼ繧ｶ繝ｼ蜀咲ｷｨ縺ｮ譁ｰ繝代せ (projects/software/lang-language 遲・ 縺ｫ霑ｽ髫上よｬ｡縺ｯ Phase C2 (? 謗･邯・縲・
- 2026-10-08: Bang! Test262 harness蟇ｾ蠢・ frontmatter豁｣隕剰ｧ｣譫・+ assert.js/sta.js 繧坦ust邨・ｾｼ縺ｿ縺ｧ莉｣譖ｿ (assert/sameValue/strictEqual/notSameValue/compareArray/Test262Error + `new Test262Error` desugar + undefined/NaN/Infinity 蟶ｸ險ｭ)縲Ａrun_file --test262`縲～assert.throws`/module/async 縺ｯskip縲∝推繝・せ繝・imeout 10縲ゅ・繝ｼ繧ｹ繝ｩ繧､繝ｳ 12 pass/1708 fail 竊・450 pass/785 fail/485 skip縲Ｄargo test 87/87縲‘2e 7萓九・spec 3莉ｶ荳閾ｴ [natsune]
- 2026-10-10: [akatsuki](v1) Supervisor(2菴鍋岼)縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉・(agents/list/akatsuki.md)繝ｻagentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｽ懈･ｭ鬆伜沺 projects/software/oss2/ (README) 繧堤｢ｺ菫昴よｴｾ驕｣蟇ｾ雎｡縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ蠕・■縺ｧ蠕・ｩ滉ｸｭ <!-- MARKER-AKATSUKI-CHG-01 -->
- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor (4菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss4/ 繧貞牡蠖鍋｢ｺ隱阪り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繝ｻ蜿ｸ莉､蝪疲枚譖ｸ (projects/software/oss4/SUPERVISOR.md) 繧剃ｽ懈・縲ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-KAGEROU-CHANGELOG-01 -->
- 2026-10-10: [shinonome](v1) 3菴鍋岼縺ｮ Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss3/ 繧貞牡繧雁ｽ薙※繧峨ｌ逹蟶ｭ縲Ｂgents/list 逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ繧ｿ繧ｹ繧ｯ謚募・縺ｯ縺・▲縺溘ｓ蠕・ｩ溘・
- 2026-10-10: enum Phase C2/C3 窶・`?` 繧・ADT Result 縺ｫ謗･邯・(Match desugar繝ｻPropagate IR 蟒・ｭ｢) 縺励∵立 builtin Result/Ok/Err 繧呈彫蜴ｻ縲Ｆxamples/result.lang 縺ｫ ? 萓九√ユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲・
- 2026-10-10: [hirune] 逶｣譟ｻ蟇ｾ蠢懊ヵ繧ｧ繝ｼ繧ｺ1: .agents/docs繧誕gents/docs縺ｸ邨ｱ蜷医、GENTS.md縺ｮ繝代せ隕冗ｴ・峩譁ｰ縲∝ｰら畑險俶・縺ｯ蟒ｺ蜑・螳滄圀蛻・屬(agents/memory縺ｨ.gitignore邂｡逅・縺ｫ謨ｴ逅・
- 2026/10/10/(utc+9)/06/41/27: [kagerou](v1) LunaLabs catalog ﾂｧ4 (髢狗匱繝ｻ繝・せ繝亥渕逶､ 8 OSS) 縺ｮ Wave 1 繧呈兜蜈･縲りｧ｣譫・菴・繧ｻ繧ｭ繝･繝ｪ繝・ぅ隧穂ｾ｡4菴薙・險・2菴薙ｒ荳ｦ蛻玲ｴｾ驕｣縲ゅΘ繝ｼ繧ｶ繝ｼ蜈ｨ讓ｩ蟋比ｻｻ <!-- MARKER-KAGEROU-CHANGELOG-02 -->

- 2026/10/10/(utc+9)/23/28/40: [kagerou](v1) Wave 1 蜈ｨ16菴薙′繝ｬ繝ｼ繝亥宛髯舌〒螟ｱ謨励ょ酔譎よ兜蜈･5菴・繝舌ャ繝√↓蜑頑ｸ帙＠縺ｦ蜀肴兜蜈･縺吶ｋ譁ｹ驥昴ｒ險倬鹸 <!-- MARKER-KAGEROU-CHANGELOG-05 -->- 2026/10/10/(utc+9)/23/33/35: [niji](v1) Supervisor (6th) new session start. Workspace projects/software/oss6/. Self-intro, agentslist registration, memory creation. Awaiting task briefing.

- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) Batch 2 謚募・ (React/Next.js/Renovate 隗｣譫・+ Playwright/Vite 繧ｻ繧ｭ繝･繝ｪ繝・ぅ)縲ょ酔譎・0菴・<!-- MARKER-KAGEROU-CHANGELOG-08 -->
- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) 繝溘せ蝣ｱ蜻翫→蠕ｩ譌ｧ: commit a25ef8d 縺悟・譛峨Ο繧ｰ縺ｮ髯ｳ謦ｲ蜀・ｮｹ繧堤┥蛻ｻ縺ｿ414陦悟炎髯､縲Ｂ25ef8d~1 縺九ｉ蠕ｩ譌ｧ縺励・繝ｼ繧ｫ繝ｼ蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-09 -->
- 2026-10-10: [niji](v1) Wave 1 investigation: 29/30 reports completed. Figma/Notion/Miro rendering, collab, layout, components documented. 1 remaining (not-02).
- 2026-10-10: [niji](v1) Wave 1: 29/30 reports. Miro connectors (3 routing types), Figma auto layout (bidirectional constraints), Notion table (DOM-based), Notion blocks (everything-is-a-block).
- 2026-10-10: [niji](v1) Wave 1: 26/30 reports. Miro smart drawing (geometric, not ML), Notion database (25+ types, 250K limit, 15 shards). 4 pending.
not-09: add Notion formula engine research report

## 2026-10-11

- not-09: add Notion formula engine research report (projects/software/oss6/reports/not-09-formula-engine.md)
- 2026-10-10/11: [niji](v1) Wave 1: 29/30 reports completed. Major findings on Figma C++/WASM rendering, simplified CRDT, Miro Canvas 2D+WebGL, Notion block architecture. 1 pending (not-02).
- not-02: add Notion real-time collaboration research report (projects/software/oss6/reports/not-02-realtime-collab.md)
- 2026-10-11: [yugure](v1) CAPS 螳溯｣・m1 (P0/P1)縲Ｑrojects/software/comet/caps 縺ｫ Rust workspace (caps-core 繧ｨ繝ｳ繧ｸ繝ｳ + caps CLI)縲Ｔemver/range繝ｻmanifest繝ｻ鄂ｲ蜷堺ｻ倥″ index繝ｻed25519繝ｻ.cap 繧ｳ繝ｳ繝・リ繝ｻ繝舌ャ繧ｯ繝医Λ繝・け萓晏ｭ倩ｧ｣豎ｺ繝ｻ繝医Λ繝ｳ繧ｶ繧ｯ繧ｷ繝ｧ繝ｳ險育判繝ｻ迥ｶ諷汽B縲８SL cargo test 69 莉ｶ蜈ｨ繝代せ (unit 61 + CLI 邨ｱ蜷・8)縲Ｏested repo commit 1f60ce2縲・
- 2026-10-11: [yugure](v1) CAPS m2: staged transaction (蜴溷ｭ先ｧ) + lockfile縲Ｊnstall/remove 繧・stage竊団ommit竊団leanup 縺ｮ3逶ｸ縺ｫ縺・stage 螟ｱ謨励・蜈ｨ縺狗┌縺九〒 abort縲Ｄaps.lock 縺ｧ蜀咲樟 install縲８SL cargo test 77 莉ｶ蜈ｨ繝代せ縲Ｏested repo commit 2f2f1da縲・
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医ヱ繧ｿ繝ｼ繝ｳ繝ｻrest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・縲ゆｻ悶そ繝・す繝ｧ繝ｳ縺ｮ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ悟・螳溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医・rest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・・險育ｮ励・繝ｭ繝代ユ繧｣)縲ゆｻ悶そ繝・す繝ｧ繝ｳ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! catch蛻・牡莉｣蜈･繝ｻnew譛ｬ譬ｼ蟇ｾ蠢・(construct_this/LoadThis/譁・ｻ｣蜈･縺ｮ繧ｹ繧ｿ繝・け貍上ｌ菫ｮ豁｣)縲Ｄargo test 125/125 [natsune]
- 2026-10-12: Bang! 髢｢謨ｰ繝代Λ繝｡繝ｼ繧ｿ蛻・牡莉｣蜈･繧貞ｮ溯｣・(荳譎ょ錐+譛ｬ菴灘・鬆ｭ蛻・・縲’unction/arrow繝ｻJS/TS)縲Ｄargo test 117/117 [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->

- 2026/10/11/(utc+9)/04:41/00: [kagerou](v1) branch subworker4 繧剃ｽ懈・縺玲･ｭ蜍吶ｒ遘ｻ陦・(繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ)縲Ｑrojects/software/oss4 蜈ｨ謌先棡 (21 reports + 5 clean-room projects) 繧定ｼ芽ｼ峨Ｍineage 蟾ｻ縺肴綾繧翫〒螟ｱ繧上ｌ縺溯・蛻・・繝ｭ繧ｰ繧・verbatim 蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-11 -->- 2026/10/11/(utc+9)/22/34/58: [niji](v1) Branch migration to subworker6 (user-assigned). Wave 1 30/30 reports verified present. Incident records rewritten (original entries lost in cross-branch stash race).
- 2026-10-11: par Phase E (cost model 繧堤腸蠅・､画焚蛹・ LANG_PAR_MIN_ITERS / LANG_PAR_CHUNK) + Phase F (蜈ｱ譛牙､画焚縺ｸ縺ｮ莉｣蜈･繧貞性繧 par 縺ｮ race 繧剃ｿｮ豁｣縲Ｊr_body_writes_var 縺ｧ繧ｭ繝｣繝励メ繝｣莉｣蜈･繧呈､懷・縺鈴占｡悟喧)縲ゅユ繧ｹ繝・16/116縲・2E 蜈ｨ10萓・ALL OK縲・
- 2026/10/15/(utc+9)/05/26/45: generator 螳悟・螳溯｣・(natsune(v4)竊馳oin(v5))縲Ｚield/荳ｭ譁ｭ譁ｭ迚・驕ｿ繝ｻgenerator_next 蜀埼幕繝ｻyield* 蟋碑ｭｲ (驟榊・繝ｻ譁・ｭ怜・繝ｻgenerator, 蜿榊ｾｩ蟄舌・謌ｻ繧雁､繧貞ｼ丞､縺ｫ縺吶ｋ)繝ｻ.next(v) 蜿梧婿蜷鷹壻ｿ｡繝ｻgenerator 蜀・for-of縲ょ粋繧上○縺ｦ for 譖ｴ譁ｰ驛ｨ縺ｮ繧ｹ繧ｿ繝・け縺壹ｌ繝舌げ (StoreVar 蠕後・菴吝・ Pop) 縺ｨ `+` 縺ｮ譁・ｭ怜・騾｣邨先悴蟇ｾ蠢懊ｒ菫ｮ豁｣縲Ｄargo test 138 green縲ゝest262 501竊・15 pass縲・
- 2026/10/15/(utc+9)/07/40:00: [yoin](v5) Bang! 縺ｮ險隱樊ｩ溯・繧呈僑蠑ｵ (Test262 501竊・01 pass)縲ょｼ墓焚譌｢螳壼､ (莉ｮ蠑墓焚繝ｻ蛻・牡莉｣蜈･繝ｻ譌｢螳壼､莉倥″繝代ち繝ｼ繝ｳ)繝ｻ蠑墓焚荳崎ｶｳ譎ゅ・ undefined 蝓九ａ繝ｻeval 縺ｮ豁｣縺励＞邨先棡霑泌唆 (蠑乗枚縺ｯ蠑上・蛟､)繝ｻeval 繧ｹ繝励Λ繧､繧ｹ譎ゅ・鬟帙・蜈郁｣懈ｭ｣繝ｻswitch 譁・・蛻､螳壼ｼ上せ繧ｿ繝・け谿九ｊ菫ｮ豁｣繝ｻ驟榊・ rest 縺ｮ繝代ち繝ｼ繝ｳ蟇ｾ蠢懊・Array.isArray/Object.keys,values,entries,assign,freeze,defineProperty,getOwnPropertyDescriptor/Symbol well-known縲Ｄargo test 146 green縲・
- 2026/10/15/(utc+9)/09/05:00: [yoin](v5) Bang! for-of/for-in 縺ｮ螳｣險縺ｪ縺怜・蜑ｲ莉｣蜈･ (`for ([a,b] of x)`) 縺ｨ縲’inally 蜀・break/continue 縺ｮ辟｡髯仙・霆｢繝舌げ繧剃ｿｮ豁｣縲５est262 701竊・79 pass縲》ests 149 green縲・
- 2026/10/15/(utc+9)/10/10:00: [yoin](v5) Bang! do-while 譁・→繧ｫ繝ｳ繝樊ｼ皮ｮ怜ｭ舌ｒ螳溯｣・５est262 779竊・89 pass縲》ests 118 green縲・
- 2026/10/15/(utc+9)/11/15:00: [yoin](v5) Bang! 繝ｩ繝吶Ν莉倥″譁・(break/continue LABEL, labeled loop) 繧貞ｮ溯｣・５est262 789竊・96 pass縲》ests 121 green縲・
- 2026/10/15/(utc+9)/12/10:00: [yoin](v5) Bang! 髢｢謨ｰ縺ｮ name/length 繝励Ο繝代ユ繧｣縺ｨ辟｡蜷埼未謨ｰ繝ｻ繧｢繝ｭ繝ｼ縺ｮ蜷榊燕謗ｨ隲悶ｒ螳溯｣・５est262 796竊・28 pass縲》ests 124 green縲・
- 2026/10/15/(utc+9)/13/05/00: [yoin](v5) Bang! for-of 縺ｮ generator 蟇ｾ蠢・(VM 繝ｫ繝ｼ繝励ｒ step_all 縺ｫ謚ｽ蜃ｺ縺怜・蜈･鬧・虚)縲５est262 828竊・34 pass縲》ests 126 green縲・
- 2026/10/15/(utc+9)/23/20/00: [yoin](agents/list/yoin.md) Bang! 莉｣蜈･蜈医・蛻・牡莉｣蜈･ (繝｡繝ｳ繝・豺ｻ蟄・繝ｻ驟榊・繝ｪ繝・Λ繝ｫ縺ｮ spread/遨ｴ繝ｻ繧ｪ繝悶ず繧ｧ繧ｯ繝・spread/險育ｮ励く繝ｼ繝ｻ繝薙ャ繝域ｼ皮ｮ励・void/delete/in/instanceof繝ｻError 髫主ｱ､ (call/new 荳｡蟇ｾ蠢懊・prototype 騾｣骼・繝ｻNumber/String/Boolean 蜻ｼ蜃ｺ蜿ｯ閭ｽ繧ｪ繝悶ず繧ｧ繧ｯ繝医・繝励Ο繝医ち繧､繝鈴｣骼悶→髢｢謨ｰ prototype繝ｻ繝｡繧ｽ繝・ラ蜻ｼ蜃ｺ縺ｮ this繝ｻf.call/f.apply繝ｻnullish 蜿ら・縺ｮ catch 蜿ｯ閭ｽ TypeError繝ｻ遨ｺ譁・ｭ怜・縺ｮ falsy 繧貞ｮ溯｣・Ｑarser 縺ｮ JS/TS 螟画鋤驥崎､・ｒ邨ｱ蜷医５est262 834竊・00 pass縲》ests 168 green縲・
- 2026/10/16/(utc+9)/00/45/00: [yoin](agents/list/yoin.md) Bang! 譁・・螳御ｺ・､ (eval 縺ｮ謌ｻ繧雁､繝ｻif/switch/繝ｫ繝ｼ繝・try 縺ｮ UpdateEmpty繝ｻfinally 縺ｮ蛟､遐ｴ譽・・finally 邨檎罰 break/continue 縺ｮ遨ｺ蛟､蛹・ 繧貞ｮ溯｣・る・蛻励ヱ繧ｿ繝ｼ繝ｳ縺ｮ蜿榊ｾｩ蜿ｯ閭ｽ蛟､蟇ｾ蠢懊・switch 縺ｮ fallthrough/繧ｽ繝ｼ繧ｹ鬆・default/continue 蟋碑ｭｲ繧剃ｿｮ豁｣ (辟｡髯舌Ν繝ｼ繝励→繧ｹ繧ｿ繝・け遐ｴ螢翫ｒ隗｣豸・縲る・蛻励・遽・峇螟匁ｷｻ蟄嶺ｻ｣蜈･繝ｻnew Array()/new Object()繝ｻError 蜻ｼ蜃ｺ蠖｢縺ｨ Error.prototype.toString繝ｻArray.prototype.concat繝ｻ譁・ｭ怜・豈碑ｼ・(Str/StrHost 蟾ｮ縺ｮ蜷ｸ蜿弱・邱ｩ縺・ｯ碑ｼ・・霎樊嶌鬆・繝ｻ蛟､辟｡縺鈴未謨ｰ縺ｮ undefined 霑泌唆繧貞ｮ溯｣・５est262 900竊・97 pass縲》ests 180 green縲・

- 2026/10/26/(utc+9)/02/10/30: [hotaru](agents/list/hotaru.md) hotaru(v1) 蠑輔″邯吶℃繧ｻ繝・ヨ繧｢繝・・縲Ｘorktree runtime 縺ｸ繧ｻ繝・す繝ｧ繝ｳ遘ｻ蜍輔∝崋譛牙錐逋ｻ骭ｲ縲｜aseline 蜀肴､懆ｨｼ (cargo test 177 green, Test262 997/238/485)縲Ｕest262.sh 縺ｮ reorg 逕ｱ譚･繝代せ繝舌げ (2>/projects/software/null) 繧・/dev/null 縺ｫ菫ｮ豁｣縲・
- 2026/10/26/(utc+9)/02/48/00: [hotaru](agents/list/hotaru.md) Target 1 (rest iterable) 荳驛ｨ螳御ｺ・Ｎaterialize_iterable 縺ｫ荳闊ｬ iterable 鬧・虚繧定ｿｽ蜉縲５est262 997->1011 pass (+14), fail 238->224縲・0莉ｶ荳ｭ6莉ｶ pass縲〉trn-close 4莉ｶ縺ｯ lazy protocol 谿九・
## 2026/10/26 [tsukimi](agents/list/tsukimi.md) 窶・fix/nullish-distinction
- Bang! runtime: JumpIfUndefined(usize) op 譁ｰ險ｭ (undefined 縺ｮ縺ｿ jump縲］ull 縺ｯ jump 縺励↑縺・縲・
- compiler.rs BindPattern::Default: JumpIfNullish -> JumpIfUndefined (destructure/param defaults)縲・
- ?? 縺ｨ optional chaining 縺ｯ JumpIfNullish 邯ｭ謖・(null/undefined 荳｡譁ｹ nullish)縲・
- 謚ｽ雎｡遲我ｾ｡ == 縺ｯ undefined == null = true 邯ｭ謖√∝宍蟇・ｭ我ｾ｡ === 縺ｯ false 邯ｭ謖√》ypeof 邯ｭ謖√・
- Test262: 1011 -> 1025 pass / 224 -> 210 fail / 485 skip (8 target + 6 髢｢騾｣)縲∝屓蟶ｰ 0縲・
- cargo test: 177 green縲・
## 2026/10/26 [sango](v1)

- Bang! lazy iterator protocol for array destructuring (rest rtrn-close fix)
- generator .return() builtin, arguments binding
- Test262 1044/191/485, cargo test 177 green
- 2026/10/26: [hotaru](agents/list/hotaru.md) Agent B takeover (rate limit). Fixed 4 iterator regression tests (182 green). throw/finally gaps documented as TODO.
## 2026/10/26 [kagerou](v1)

- fix: for-of 繧・generator 驕・ｻｶ蜿榊ｾｩ (pull) 縺ｫ螟画峩縺励｜reak/return 譎ゅ↓ iterator 繧・close縲５est262 縺ｮ 11 莉ｶ "unreachable following yield" 繧定ｧ｣豸・(1069 pass / 166 fail / 485 skip)縲Ｄargo test 177 green縲・

- 2026/10/26: [hotaru](agents/list/hotaru.md) Target 3 integration (A+B). cargo 182 green, clippy 14 (no new), Test262 1069/166/485.
- 2026/10/26: [yuzuki](agents/list/yuzuki.md)(v1) Getter/Setter detailed design (design-only). agents/docs/getter-setter-design.md + agents/docs/getter-setter-test-plan.md (57 cases). No engine source changed. worktree fix/getter-setter.
- 2026/10/26: [shiori](agents/list/shiori.md)(v1) Bang! ClassExpression 螟ｱ謨怜・譫・ 8莉ｶ繧貞・鬘槭∵ｹ譛ｬ蜴溷屏 (oxc->Bang 螟画鋤譛ｪ蟇ｾ蠢・ 縺ｨ菫ｮ豁｣險ｭ險・(AST/Parser/Compiler/VM) 繧・agents/docs/class-expr-analysis.md 縺ｫ險倬鹸縲ゅお繝ｳ繧ｸ繝ｳ繧ｽ繝ｼ繧ｹ譛ｪ螟画峩縲・

## 2026/10/26 fix/property-descriptors
- feat: cache iterator next method in for-of (iterator-next-reference, close-non-throw).
- feat: support rest to property setter targets (obj-rest-to-property-with-setter).
- parser: object rest targets may be member expressions.


- 2026/10/26: [shigure](agents/list/shigure.md) Generator throw()/finally 螳溯｣・・throw() (try/catch), .return() 縺ｧ finally 螳溯｡・ pending_return縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6B ClassExpression heritage縲・erived.prototype.__proto__ = Base.prototype縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E1 static fields。DefineOwnDataProperty 相当、computed key 1回、this=C、inherited setter bypass。Test262 1107/128/485 維持、cargo 192 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E2 static blocks。StaticElement で source order 維持、inline 実行 (this=C)、例外 abrupt 伝播。Test262 1107/128/485 維持、cargo 195 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F1 super property access。[[HomeObject]] (func_home / Frame.home_object)、super.foo / super[expr] の読み書きと compound/update、receiver=this の getter/setter、computed key 1回評価、object literal メソッドの home。メソッド定義を DefineMethod (DefineOwnProperty) 化し継承 setter を bypass。super() は 6F2。Test262 1107/128/485 維持、cargo 207 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F2 super() と derived constructor semantics。this 未初期化状態 (ConstructThis)、super() を continuation 方式 (SuperCall/SuperCallEnd) で実装、newTarget 維持、derived instance fields は super() 後、既定 derived constructor、super() 複数回/未呼出/this 先行アクセスを ReferenceError、extends 組込みの instanceof 修正。Test262 1107/128/485 維持、cargo 223 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) ClassDeclaration 対応。parser の class 変換を convert_class に共通化し、Stmt::ClassDecl を let 相当の lexical binding として lowering (既存 Expr::Class を再利用)。heritage / methods / accessors / fields / static / super が class 宣言でもそのまま動作。未束縛識別子の読み取りを catch 可能な ReferenceError に変更 (宣言前アクセスが TDZ 相当)。Test262 1107 → 1113、cargo 228 passed + 4 ignored、clippy 新規なし。

- 2026/10/31: [akari](agents/list/akari.md) Phase 9A-2.2 Binding Resolution API design doc (agents/docs/phase9a2-binding-api.md). Docs only.

- 2026/10/31/(utc+9)/03/15/00: [akari](agents/list/akari.md) Added independent binding resolution regression tests (TDZ, typeof, const reassignment, let init, parent env, closure, generator) in dev/bang-runtime/tests/local/. All pass via run_file.


- 2026/10/31/(utc+9)/10/30/00: [akari](agents/list/akari.md) Phase 9A-2.4 TDZ/Shadowing/ClassDecl block scoping verification + duplicate lexical decl detection (compiler.rs/vm.rs); removed debug print. cargo test 244 passed.


- 2026/10/31/(utc+9)/12/00/00: [akari](agents/list/akari.md) Added independent closure/environment regression tests (capture outer block binding, accessible after block exits, assignment reflects, nested blocks distinct, const immutability, generator+closure) in dev/bang-runtime/tests/local/. All pass via run_file.



- 2026/10/31/(utc+9)/15/00/00: [Agent C](agents/list/agent-c.md) docs: phase 9B Environment lifetime & GC audit (agents/docs/phase9b-lifetime-audit.md). Docs only.

- 2026/10/31/(utc+9)/16/30/00: [Agent C](agents/list/agent-c.md) docs: phase 9C lexical block scope / loop environments / control flow audit (agents/docs/phase9c-audit.md). Docs only.
- 2026/11/01: [agent-c](agents/list/agent-c.md)(v1) Bang! runtime 10B design-only: compiler integration for per-iteration environment. Docs: agents/docs/10b-agent-c-compiler.md. No engine source changes.

- 2026/11/02: [Agent E](agents/list/agent-e.md) docs: GC-R3 audit (agents/docs/gc-r3-audit.md) and strict/sloppy audit (agents/docs/strict-sloppy-audit.md). Read-only, no engine source changes.

- 2026/11/02 docs: SM-3 strict early errors research (agents/docs/sm3-early-errors.md) — shizuku

## 2026/11/02 (Agent D)
- docs: add agents/docs/es2022-audit.md
- docs: regenerate test262-log.md (1132/103/485)
- 2026/11/02: [agent-c](agents/list/agent-c.md)(v1) Bang! Test262 strict-mode classification (docs only). 786 strict-directive tests found; 510 runnable, 103 pass / 407 fail. Classified into parse-time early errors, runtime strict semantics, sloppy-only behavior. Report: agents/docs/sm-test262-classification.md. No engine source changes.
- 2026/11/02: [Agent C](agents/list/agent-c.md)(v1) Bang! runtime SM-4D strict delete runtime and SM-4E arguments non-linkage in strict. cargo test green.

## 2026/11/03 (hanabi) - SM-6 Annex B research doc
- Added agents/docs/sm6-annex-b-spec.md (Annex B Block FunctionDeclaration semantics). Docs only.
- 2026/11/03: [Agent C](agents/list/agent-c.md) docs: BFH audit (agents/docs/sm6-bfh-audit.md). Read-only, no engine source changes.
- 2026/11/29: [hikari](agents/list/hikari.md) Starail Proxy gaps: apply/construct, get/setPrototypeOf, getOwnPropertyDescriptor/defineProperty, isExtensible/preventExtensions traps, Proxy.revocable, basic invariants. 284 unit + integrations green; 6 new focused tests.

## 2026/11/29 (kagura) - ES modules 実装着手
- 新 worktree `modules` / branch `modules` を b83efc53 から作成。
- agent setup: agents/list/kagura.md, agentslist, cmdlog, agents-log 追記。
- ベースライン cargo test 312 passed (EXIT=0)。

## 2026/11/29 (kagura) - 最小 ES modules import/export
- `Stmt::{Import, ExportNamed, ExportDefault, ExportAll}` と `ImportBinding` を AST に追加。
- oxc の Import/Export 宣言を内部 AST へ変換 (named/default/namespace/side-effect、export 宣言・リスト・default・re-export・export*)。
- VM に module レジストリ (`Vm::register_module`) と評価器を追加。import で依存 module を一度だけ評価し、名前空間 import はオブジェクトとして束縛。循環 import は部分 export で打ち切り。
- `tests/modules.rs` 18 test 追加。cargo test 325 passed (EXIT=0)。
- docs: ES2022.md / README.md 更新。未対応: dynamic import・live binding。
- 追加: eval_module エントリ・module 再登録のテスト。最終 cargo test 332 passed (EXIT=0)。
- 2026/11/29/(utc+9)/05/12/32: [hikari](agents/list/hikari.md)(v1) Starail runtime: Promise + async/await implementation on branch `promise`. Promise constructor/static methods (resolve/reject/all/allSettled/any/race), then/catch/finally, microtask queue, async functions/arrows with await resumption and rejection injection. Added tests/promise.rs (12 tests). cargo test green.
## 2026/11/29 (nagisa) - ES module conformance (modules-gaps)
- worktree `modules-gaps` / branch `modules-gaps` を 915e6da4 (modules) から作成。
- export を束縛参照 (`ExportRef`) として保持し、import 束縛を `BindingState::Indirect` 化。named/default import と namespace プロパティが live binding になった。
- namespace に getter (`Builtin::ModuleNamespaceGet`)・`Symbol.toStringTag="Module"`・辞書順キーを実装。strict 下では代入が TypeError。
- default re-export / `export * as ns` の live 化、欠落 export のエラー化、評価エラーのキャッシュと再スロー、import/export を含むプログラムの常時 strict 化。
- `tests/modules.rs` に 13 test 追加。`agents/docs/module-conformance.md` に残存制限を記録。
- 検証: cargo test 345 passed / 0 failed、cargo clippy 新規 warning なし。
- commit `8aae2991`。agents-log に親セッション向け引き継ぎを追記。
- 2026/11/29/(utc+9)/17/55/00 [kumori](agents/list/kumori.md): Starail `JSON.stringify` に関数/配列 replacer・space 整形・toJSON を実装。`vm.rs` に focused test 4 件追加。cargo test 412 passed / 0 failed。commit=<後で追記>。
- 2026/11/29/(utc+9)/17/56/00 [kumori](agents/list/kumori.md): 上記エントリの commit hash = `e9c37fd1` (branch `json-replacer`、8 files / +377 / -34)。
- 2026/11/29: [homura](agents/list/homura.md)(v1) Starail Array 集約/破壊的メソッド (reduce, reduceRight, fill, sort, splice, reverse, findLastIndex, copyWithin) と Array iterator (values/keys/entries/Symbol.iterator + next/return) を実装。Builtin 14 バリアント追加、テスト 4 件追加。cargo test 408 -> 412 passed / 0 failed。branch `array-methods`。正確な限界は agents/docs/array-methods-limits.md。
## 2026/11/29 (kuon) - Map / Set builtins (map-set)
- worktree `D:/Workspace/worktree/map-set` / branch `map-set` を `fix/function-hoisting` @ `18ce317d` から作成。
- `Builtin` に Map/Set ctor・インスタンスメソッド・iterator を追加。VM に `map_store` / `set_store` / `iter_store` と id 発行を追加し、GC ルートにも登録。
- `Map`: `new Map()` / `Map(iterable)`、`set/get/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- `Set`: `new Set()` / `Set(iterable)`、`add/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- SameValueZero (NaN 同値・±0 同値・オブジェクト同一性) と挿入順を維持。`for...of` / スプレッド / 分割代入 / `instanceof` に対応。
- `tests/map_set.rs` に 9 test 追加。GC の live object 閾値を 130 → 140 に引き上げ (Map/Set 計 4 オブジェクト分)。
- 検証: cargo test 299 unit + 118 integration = 417 passed / 0 failed。
- 残存制限は `agents/docs/agents-log.md` の kuon エントリに記載。
- commit `73112b50` (branch `map-set`)。post-commit hook の fork エラーは既知の環境問題で commit 自体は成功。
## 2026/11/29 (akane) - Proxy invariants (proxy-invariants)
- worktree `proxy-invariants` / branch `proxy-invariants` を `fix/function-hoisting` (18ce317d) から作成。
- `vm.rs` に get/set/has/deleteProperty/ownKeys/getOwnPropertyDescriptor/defineProperty の不変条件を追加 (non-configurable / non-writable / 重複 / Symbol / accessor)。
- 属性追跡 `nonwritable_props` / `nonconfigurable_syms` / `nonwritable_syms` を追加し、通常代入でも非 writable を尊重。
- `FuncCall` / `FuncApply` を receiver 束縛に変更し、`p.call` / `p.apply` が Proxy の apply trap を通るように修正。
- focused test 12 件追加。検証: cargo test 420 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/proxy-invariants.md`。commit `proxy-invariants` 上。
## 2026/11/29/(utc+9)/18/00/41 rinne - Starail dynamic import() / import.meta
- `import(spec)` が module namespace で解決される Promise を返す (既存 Promise + modules 基盤を利用)。module 実行中の throw は rejection に変換し呼出元フレームを復元。
- `import.meta.url` は登録 specifier (entry は `<entry>`) を返す。完全な MetaProperty ではない。
- `tests/dynamic_import.rs` 11 test 追加。cargo test 全 green (419 passed / 0 failed)。
- 正確な制限: `agents/docs/dynamic-import-limits.md`。commit hash は後追記。
- commit `5f157b57`: 14 files, +267/-2 (worktree `dynamic-import`)
## 2026/11/29/(utc+9)/18/05/42 rinne - import.meta environment binding follow-up
- module 評価開始時に `import.meta` を module 環境へキャッシュするよう修正 (外から呼んだ関数でも定義元 url を見る)。
- focused tests 11 -> 13。cargo test 421 passed / 0 failed。
- 直前 commit `989f84ba`。
## 2026/11/29 (tsuyu) - WeakMap / WeakSet (weak-collections)
- worktree `weak-collections` / branch `weak-collections` を `fix/function-hoisting` (@18ce317d) から作成。
- `gc.rs` に WeakMap/WeakSet の Builtin と `is_live_idx` を追加。
- `vm.rs` に object-key ストア (`weakmap_data` / `weakset_data`)、コンストラクタ、
  receiver 束縛メソッド (get/set/has/delete, add/has/delete)、GC 後のデッドキー除去を実装。
- 列挙 API (size/forEach/keys/values/entries/Symbol.iterator) は意図的に未実装。
- 新規 focused test 8 件追加。cargo test 307 unit + 109 integration = 416 passed / 0 failed。
- 制限の詳細は `agents/docs/weak-collections.md` に記録。
## 2026/11/29/(utc+9)/18/11/25 [kumiko](agents/list/kumiko.md) - TypedArray foundation (typed-arrays)
- worktree 	yped-arrays / branch 	yped-arrays を 
ix/function-hoisting @ 18ce317d から作成。
- ArrayBuffer (byteLength / slice / isView), DataView (8型 get/set + littleEndian), 8 種の数値 TypedArray (Uint8/Int32/Float64 含む) を実装。
- length / 添字 read-write / get / set / fill / subarray / at / for-of / spread をサポート。型変換は mod 2^N、DataView は BE 既定、TypedArray は LE 固定。
- side table を GC ルート・クリーンアップに統合 (heap idx 再利用対策)。1 buffer あたり 64 MiB 上限。
- 	ests/typed_arrays.rs 7 test 追加。cargo test 415 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は gents/docs/typed-array-limits.md に記載。
## 2026/11/29/(utc+9)/19/05/18 suzaku (atomics)

- SharedArrayBuffer / Atomics foundation (new module `shared_memory.rs`,
  `Vm::define_shared_view` hook, SAB ctor/prototype/slice, 10 Atomics methods).
- Focused tests +30-ish lines each; cargo test green (308 lib + integrations).
- Branch `atomics` from `fix/function-hoisting` @ 18ce317d.
## 2026/11/29/(utc+9)/18/39/39 [kagami](agents/list/kagami.md) - RegExp.prototype.compile (regexp-compile)
- worktree `regexp-compile` / branch `regexp-compile` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `RegExp.prototype.compile` を実装: flags/pattern 検証 (SyntaxError)、lastIndex リセット、source/flags 更新と内部 regex 再コンパイル。既存インスタンス・リテラルの両方で動作。
- `tests/regexp_compile.rs` 新增 6 test。cargo test 485 passed / 0 failed。
## 2026/11/29/(utc+9)/18/40/57 [momiji](agents/list/momiji.md) - TypedArray methods (typedarray-methods)

- worktree `typedarray-methods` / branch `typedarray-methods` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: TypedArray に map / filter / reduce / forEach / sort / reverse / copyWithin / includes / indexOf / find / slice / join / iterators (keys/values/entries/Symbol.iterator) を追加。
- 数値ソートは既定で昇順・NaN 末尾、コールバックは `(value, index, array)` / reduce は `(acc, value, index, array)`。
- 反復子は Array の組込みを再利用し、TypedArray は生成時 length を固定して要素をビューから都度読む。
- `tests/typed_array_methods.rs` 5 test 追加。`cargo test` 484 passed / 0 failed (CARGO_TARGET_DIR を C: 一時領域へ変更、D: の容量不足を回避)。
## 2026/11/29/(utc+9)/18/46/00 [hotori](agents/list/hotori.md) - for-in / prototype enumeration & Object.keys/values/entries consistency (enumeration-prototypes)
- worktree `D:/Workspace/worktree/enumeration-prototypes` / branch `enumeration-prototypes` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: own で enumerable な文字列キーを共有する `own_enumerable_string_keys` を追加 (配列インデックス対応、非 enumerable 除外、[[OwnPropertyKeys]] 順)。
- `Object.keys/values/entries` を同じキー列挙に統一。values/entries は `get_member` 経由で getter と Proxy get trap を尊重 (旧実装は生の値を直接読んでいた)。
- `enum_keys` (for-in) を書き換え: プロトタイプ連鎖を辿り、継承した enumerable プロパティを含め、隠蔽されたキーの重複を排除、非 enumerable を除外、循環を防止。
- `define_accessor_attrs`: アクセサも挿入順に記録し列挙順を改善。
- 新規 test 5 件 (prototype walk / shadowing / keys-values-entries 一致 / getter 起動 / array indices)。cargo test 335 lib + integration 全 green。
- 補足: D: ドライブ空き 0 のため CARGO_TARGET_DIR を C: に変更 (削除は行っていない)。

## 2026/11/29/(utc+9)/19/09/52 [hoshizora](agents/list/hoshizora.md) - Symbol conformance (symbol-conformance)
- Symbol registry/description: `Symbol.for` keeps description; Symbol arguments to `Symbol.for`/`Symbol()` throw TypeError; `Symbol.keyFor` handles non-symbol/unregistered values.
- Well-known symbols: added `dispose`/`asyncDispose` as real symbols; consolidated duplicate Symbol setup into `install_symbol_builtins`; fixed `Symbol.prototype` and its @@toStringTag.
- Property keys / enumeration: symbol assignments no longer leak string keys; `in`, `Object.assign`, object spread and `Object.getOwnPropertySymbols` handle symbol keys.
- Added `tests/symbol.rs` (9 tests) and 3 `tests/local/symbol_*.js` conformance tests.
## 2026/11/29/(utc+9)/18/59/20 [suzuka](agents/list/suzuka.md) - class static blocks / private static semantics (class-static-blocks)
- worktree/branch `class-static-blocks` を `fix/function-hoisting` (@0ff2a43c) から作成。
- compiler.rs: class ごとに一意な ctor scratch (`%ctorN`) を割り当て、static block 内の入れ子 class が外側の ctor を上書きするバグを修正。
- compiler.rs: クラス名を class スコープの内部変数 (`%clsN`) に保持し、static field/block から参照可能に。外側の宣言束縛は末尾初期化のまま (失敗時 TDZ 維持)。入れ子 class では外側名も解決可能。
- ClassNameGuard の復元漏れを修正。vm.rs に回帰テスト 6 件追加。cargo test 336 unit + integration 全緑。
- 監査結果・既知制限は `agents/docs/class-static-blocks-audit.md`。

## 2026/11/29/(utc+9)/19/10/16 [suzuka](agents/list/suzuka.md) - class scope env follow-up (class-static-blocks)
- クラス名参照を隠し変数の書き換えから `ClassScopeEnter`/`ClassScopeExit` による実際の class スコープ env へ変更。ローカル宣言による shadow が正しく効く。
- `resolve_binding` は parents を内側から探索するよう修正。`EnterThisEnv` が親 env を連結するよう修正。
- 例外ハンドラが unwind 時に env/parents を復元し、static block 失敗後の TDZ を維持。
- 回帰テスト追加 (ローカル shadow)。cargo test 337 unit + integration 全緑。
- 2026/11/29: [kagayaki](agents/list/kagayaki.md)(v1) Starail runtime RegExp ES2022 conformance: RegExp.prototype.compile (in-place 再初期化 / this 返却 / catch 可能な TypeError+SyntaxError)、flags 正規化 (`dgimsy`) と unicode/unicodeSets getter 分離、match indices (`d`) を exec/String.match/matchAll へ伝播、lastIndex クランプと sticky (`y`) 開始位置一致。property escape / v-mode set 演算は regress で動作確認。新規 tests/regexp_conformance.rs (12 tests)。cargo test 491 passed / 0 failed。branch regexp-conformance。
## 2026/11/29/(utc+9)/18/59/24 [tsubame](agents/list/tsubame.md) - String 残メソッド + matchAll edges (string-methods)
- `trimEnd`/`trimRight`, `lastIndexOf` (UTF-16 後方検索), `normalize` (NFC/NFD/NFKC/NFKD), `localeCompare` (符号のみ) を追加。
- `normalize` はラテン 1・Angstrom・全角 ASCII・合字・上付き数字・NBSP・ハングルを処理。不正形式は `RangeError` (catch 可)。
- `matchAll` を共通 helper に集約: キャプチャ/名前付き groups/indices、末尾の空一致、`lastIndex` 非破壊、`y`/`g` 判定、`Symbol.matchAll` オーバーライド、catch 可能な `TypeError`。
- 新規 `tests/string_methods.rs` 13 test。`cargo test` 330 unit + 159 integration = 489 passed / 0 failed。
- 制限の詳細は `agents/docs/string-methods-limits.md`、チェックリストは `dev/bang-runtime/ES2022.md` を更新。
## 2026/11/29/(utc+9)/18/55/00 [yukari](agents/list/yukari.md) - sparse array holes / callback HasProperty-Get / prototype index lookup (array-sparse)

- worktree `array-sparse` / branch `array-sparse` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `Value::Hole` 内部センチネルを新設 (gc.rs)。配列リテラルの elision と `delete arr[i]` は明示的 `undefined` ではなく Hole として保持 (`Op::ConstHole` / compiler.rs)。
- 配列添字の Get (`array_get_index`) と HasProperty (`array_has_index`) を新設。Hole は `Array.prototype` -> `Object.prototype` 連鎖を辿って解決し、内部センチネルをユーザーコードへ露出させない。
- コールバック系 (find/findLast/findLastIndex/map/filter/forEach/some/every/reduce/reduceRight/flatMap/indexOf/includes) は HasProperty が偽の添字を飛ばし、真の添字は Get 値で呼び出す。`map` は元の穴を保持。
- join / ToString / 反復 / spread / at / pop / JSON.stringify も Hole を正しく解決 (undefined 相当、prototype 値があればその値)。
- 新規 unit test `sparse_array_holes_vs_undefined_and_prototype_index` を追加。cargo test 331 passed / 0 failed (integration 全緑)。
- ミス: 当初 `mio` を名乗り既存エージェントと重複したため `yukari` に改名。上書きした `mio.md` と `.agents/memory/mio.md` は HEAD へ戻済み (agentslist.md に訂正記録)。
- commit `33fa418d` (実装 + test)、`adf21bfd` (callback 反復の O(n^2) コピー排除)。両 commit 後も cargo test 331 passed / 0 failed。
## 2026/11/29/(utc+9)/18/26/30 [kohaku](agents/list/kohaku.md) - descriptor-validation setup

- worktree `descriptor-validation` / branch `descriptor-validation` を `fix/function-hoisting` @ ec51ca4e から作成。
- 自己紹介・エージェント登録・ログ整備。

## 2026/11/29/(utc+9)/18/52/07 [kohaku](agents/list/kohaku.md) - ValidateAndApplyPropertyDescriptor

- Starail VM の `define_property_raw` を ES2022 6.2.4.5 準拠に拡張。
  - 部分ディスクリプタ、非 configurable / 非 writable の検証、accessor <-> data 変換、既定 flag の修正。
- `tests/descriptor_validation.rs` (12 tests) を追加。cargo test / clippy green。

## 2026/11/29/(utc+9)/18/55/32 [kohaku](agents/list/kohaku.md) - ToBoolean refinement

- descriptor flag フィールドに ToBoolean 変換を適用。テスト 1 件追加 (計 13 件)。cargo test green。
## 2026/11/29/(utc+9)/18/59/54 [suzu](agents/list/suzu.md) — proxy-remaining

- Starail: 残 Proxy 対応 (function/array ownKeys + 不変条件、construct prototype/newTarget、Reflect.apply/construct、Function.prototype.bind) を `proxy-remaining` に実装。
- focused tests 5 件追加。`cargo test` 484 passed / 0 failed。
- 2026/11/29: [shion](agents/list/shion.md)(v1) Starail runtime unhandled-rejection tracking (Rust API + process.on), real AggregateError for Promise.any, combinator edge cases (race([]) pending, non-iterable TypeError). Tests: tests/promise_rejections.rs (16). cargo test green. Docs: dev/bang-runtime/PROMISE-REJECTIONS.md.
## 2026/11/29/(utc+9)/18/52/44 [hoshino](agents/list/hoshino.md) - modules-early-errors (SE-EARLY)
- worktree/branch `modules-early-errors` を `fix/function-hoisting` @ 0ff2a43c から作成。
- compiler.rs: `validate_module_early_errors` 追加。重複 export 名 (default 含む) / 重複 import ローカル束縛 / import とトップレベル宣言の衝突を compile 時に SyntaxError 化。
- vm.rs: `BindingState::Deferred(module, export)` 追加。循環 import/再 export の未初期化参照を Undefined プレースホルダではなく TDZ (ReferenceError) として扱い、公開後に解決して live binding になるようにした。
- vm.rs: `module_star_sources` + `finalize_star_exports` 追加。`export *` の曖昧名 (異なる束縛が同名を提供) を公開表から除外。明示 export 優先、同一束縛は非曖昧、default は転送しない。
- tests/modules.rs: 12 test 追加 (early errors 5 / ambiguous export * 4 / cyclic TDZ 3)。
- verify: cargo test 330 lib + 45 modules + 18 + 30 + 10 + 7 = 440 passed / 0 failed (専用 CARGO_TARGET_DIR で他 worktree とのビルド衝突を回避)。
## 2026/11/29/(utc+9)/18/46/00 [asagi](agents/list/asagi.md)(v1)

- worktree `typedarray-kinds` / branch `typedarray-kinds` from `fix/function-hoisting` @ `0ff2a43c`.
- Starail engine: add Uint8ClampedArray (ToUint8Clamp, ties-to-even) and BigInt64Array/BigUint64Array (ToBigInt + mod 2^64, read as BigInt).
- tests/typed_arrays.rs: +5 tests (7 -> 12). cargo test 484 passed / 0 failed.
- Scope/limits recorded in agents/docs/typed-array-limits.md.

## 2026/11/29/(utc+9)/18/54/00 [asagi](agents/list/asagi.md)(v1) - lint fix

- ToUint8Clamp の ties-to-even 判定を `% 2` から parity bit に変更 (clippy 新規 warning 0)。
- 再検証: cargo test 484 passed / 0 failed。
- 2026/11/29/(utc+9)/18/55/00 [narumi] json-edge-cases: JSON.stringify/parse edge cases (replacer BigInt TypeError, UTF-16 space truncation, well-formed JSON stringify, surrogate rewind in parse) + 4 tests, cargo test 483 green.
## 2026/11/29/(utc+9)/18/52/55 [hibiki](agents/list/hibiki.md) - Error cause / descriptors / stack
- worktree `error-cause-desc` / branch `error-cause-desc` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `Error` の `message` / `name` / `stack` と `cause` / `AggregateError.errors` を非列挙・書込可・構成可の own データプロパティとして定義 (旧実装はすべて列挙可)。
- `Error.prototype` / NativeError prototype に非列挙の `name` / `message` / `toString` / `constructor` を付与。
- `Error.prototype.toString` を ES2022 19.2.3.4 の 4 分岐に準拠させ、`to_js_string` も同じ書式に統一。
- `for...in` のキー列挙が `[[Enumerable]]` を尊重するよう修正 (descriptor-flags の残件をこの経路で解消)。
- `tests/error_cause_desc.rs` 7 test 追加。cargo test 486 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/error-cause-desc.md` に記載。
- commit `9efedfd7`: 9 files, +343/-43。
## 2026/11/29/(utc+9)/18/55/32 [aoi](agents/list/aoi.md) - globalThis backed by global bindings (globalthis-writes)
- worktree `globalthis-writes` / branch `globalthis-writes` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `globalThis.X = v` がグローバル束縛を作る/更新するよう変更 (共有のため object field も同期)。 `delete globalThis.X` は束縛とフィールドを削除。
- `Object.getOwnPropertyDescriptor(globalThis, X)` は束縛から値/writable/enumerable/configurable を合成。`Object.keys` / `getOwnPropertyNames` / `for-in` は束縛名を列挙。
- Symbol キーは従来通りオブジェクト側に保持。vm.rs に 6 tests 追加。
- cargo test: 479 -> 485 passed / 0 failed (lib 330 -> 336)。
- 操作中に disk full で vm.rs が 0 byte になったミスを misslog に報告し git blob から復旧済み。
## 2026/11/29/(utc+9)/19/22/00 [hiou](agents/list/hiou.md) - Intl minimal subset (intl)
- worktree intl / branch intl, from fix/function-hoisting @ 0ff2a43c.
- Intl.NumberFormat / Intl.DateTimeFormat / Intl.Collator implemented in Rust (ICU-free, no Host ABI).
- Pure helpers in src/intl.rs; Builtins + global registration + dispatch in gc.rs / vm.rs.
- 4 pure unit tests + 4 end-to-end JS tests; cargo test EXIT=0 (338 lib tests, all suites green).
- Supported subset and limitations documented in dev/bang-runtime/INTL.md.
- Incident: vm.rs was truncated during a disk-full edit; restored from git and reapplied (see agents/docs/misslog.md).
## 2026/11/29/(utc+9)/18/47/04 [tsumugi](agents/list/tsumugi.md) - structuredClone Map/Set (clone-map-set)
- `vm.rs` の `structured_clone_value` を拡張: Map/Set のエントリ/値を `seen` 経由で再帰複製し、型 (`instanceof`) と循環・共有参照を保持。
- WeakMap/WeakSet は弱参照キーで列挙不能なため DataCloneError として拒否。
- `tests/structured_clone_collections.rs` 4 test 追加 (4/4 pass)。`ES2022.md` の structuredClone 記述を更新。
- フル `cargo test` は環境のディスク枯渇による link 失敗 (LNK1140/LNK1180)。コードエラーではないため、ディスク回復後の再検証が必要。

## 2026/11/29/(utc+9)/18/57/27 [tsumugi](agents/list/tsumugi.md) - 追記 (全テスト green)
- ディスク回復後、C: の一時 target + `RUSTFLAGS=-C debuginfo=0` で full `cargo test` 完了: 483 passed / 0 failed。
- 先の「link 失敗」は環境要因 (disk full / corrupt PDB) であり、コード由来ではないことを確認。
## 2026/11/29/(utc+9)/18/50/39 [suzune](agents/list/suzune.md) - Test262 runners (test262-runner)

- worktree `test262-runner` / branch `test262-runner` を `fix/function-hoisting` @ ec51ca4e から作成。
- `dev/bang-runtime/scripts/test262.sh` を starail-engine パス / LF / zig cc ラッパー対応に修正し、判定ロジックを `test262-common.sh` へ集約。
- カテゴリランナー 11 本 (symbol / regexp / string / object / reflect / iterator / promise / modules / bigint / proxy / typedarray) と `README-test262.md` を追加。
- ランタイム意味論 (`src/`) は変更せず、テスト実行とレポート生成のみ。

## 2026/11/29/(utc+9)/19/06/23 [suzune](agents/list/suzune.md) - Test262 reports complete (test262-runner)

- 11 カテゴリ (Symbol / Reflect / BigInt / Proxy / Modules / Iterator / Promise / RegExp / String / TypedArray / Object) の Test262 実行が完了。合計 1432 pass / 3482 fail / 7136 skip (pass rate 29.1%)。
- `dev/bang-runtime/reports/` に各カテゴリレポート、集計 (`test262-summary.md`)、分析 (`test262-analysis.md`)、実行ログ (`run-all.log`) を追加。
- 主な gap: Iterator 0%、Promise 9.0%、Object 21.2%、Symbol 23.8%。cross-realm ($262) / accessor getter / assert.throws harness が失敗の大半。
- ランタイム意味論の変更なし (ランナーとレポートのみ)。
- 2026/11/30/(utc+9)/00/35/00: [hayate](agents/list/hayate.md)(v1) Starail runtime ES module conformance2 実装 (worktree modules-conformance2 / branch modules-conformance2、起点 392f7f30)。依存評価の hoisting、namespace 同一性と exotic 不変条件、dynamic import の TypeError rejection、import.meta キャッシュ、module 内 top-level await、cyclic TDZ / early errors を改善。tests/modules.rs に 15 件追加 (60 green)、cargo test 全 green。詳細 dev/bang-runtime/docs/modules-conformance2.md。
## 2026/11/30/(utc+9)/01/46/10 [aozora](agents/list/aozora.md)(v1) string-regexp-conformance2

- String/RegExp edge cases: matchAll iterator protocol, callable replace/replaceAll substitutions, UTF-16 indices, locale methods, plus VM caught-exception stack fix.
- Added `tests/string_regexp_edge.rs` (17 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/00/00/00 [yozora](agents/list/yozora.md) - Proxy conformance (proxy-conformance2)

- worktree `E:/starail/worktrees/proxy-conformance2` / branch `proxy-conformance2` を `392f7f30` から作成。
- `dev/bang-runtime/crates/starail-engine/src/vm.rs`: revoked Proxy の全内部メソッドで即座に catchable TypeError を投げるよう修正 (14 箇所)。
- 同: `getOwnPropertyDescriptor` trap の戻り値へ ToPropertyDescriptor (HasProperty/Get + ToBoolean + data/accessor 混在拒否) を適用。
- 同: 配列の index / length にデータプロパティを定義できるようにし、配列 target の Proxy 不変条件が機能するよう修正。
- 同: `f.prototype = x` が `get_member` / `Reflect.construct` の newTarget.prototype に反映されるよう修正。
- `dev/bang-runtime/crates/starail-engine/tests/proxy_conformance.rs` を追加 (7 テスト: get/set/has/delete/ownKeys/descriptor、function/array target、newTarget/prototype、Reflect.apply/construct、Function.bind、revoked proxy)。
- 検証: `cargo test -j 1` 全テスト green (unit 381 + integration、新規 7 テスト含む)。
## 2026/11/30/(utc+9)/01/56/00 [konoha](agents/list/konoha.md)(v1)

- `intl-conformance` (from 392f7f30): Intl 拡張サブセット (NumberFormat/DateTimeFormat/Collator オプション、timeZone/calendar、formatToParts、supportedLocalesOf、prototype/descriptor) と テスト 18 件を追加。
## 2026/11/30/(utc+9)/01/57/06 [suigetsu](agents/list/suigetsu.md) - Array conformance pass 2 (array-conformance2)

- sparse arrays / prototype index Get-Has-Set / callback methods / species / sort stability+coercion / splice-reverse-fill / iterator closing を改善 (`vm.rs`)。
- GC ルート (exception) と `new` の明示オブジェクト return も修正。
- `tests/array_conformance.rs` を追加 (9 tests)。全テスト green。
## 2026/11/30/(utc+9)/01/51/37 [shirakumo](agents/list/shirakumo.md)(v1) - UTF-16 文字列ストレージ (str1b-utf16-storage)

- `Cell::Str` を `JsString` (UTF-16 `Vec<u16>`) に変更。孤立サロゲートを保持し、length / index / charAt / charCodeAt / codePointAt / slice / substring / substr / at / indexOf / includes / lastIndexOf をコードユニット基準に統一。
- JSON.parse の `\uXXXX` をコードユニット列として保持し、JSON.stringify は well-formed サロゲートエスケープを出力。RegExp マッチオブジェクトも UTF-16 コードユニットで保持。
- Host ABI 境界 (`to_host_value` / `string_of`) では UTF-8 へ落とす変換を維持。
- `tests/utf16_storage.rs` (7 tests) 追加。cargo test 383 lib + 各 integration 全 green。

## 2026/11/30/(utc+9)/01/57/05 [shirakumo](agents/list/shirakumo.md)(v1) - concat UTF-16 follow-up

- + / template literal 連結も UTF-16 コードユニット列で行い、孤立サロゲートを保持。
- 	ests/utf16_storage.rs に concat 回帰テスト追加 (8 tests)。cargo test 全 green。
## 2026/11/30/(utc+9)/01/58/10 [minato](agents/list/minato.md) - SAB/Atomics full (atomics-full)

- `shared_memory.rs`: `ElementKind` に BigInt64/BigUint64/Float32/Float64 を追加。`WaitQueues` / `Waiter` / `WaitLocation` による待機状態機械と SeqCst fence を導入。
- `vm.rs`: wait/notify/waitAsync を状態機械化。`notify` が保留 wait を FIFO で起床し Promise を `"ok"` で解決、`waitAsync` は無限 timeout を許可。`Atomics.isLockFree(8)` → true。
- BigInt64/BigUint64 の Atomics (load/store/RMW/compareExchange/wait) と SAB 上の TypedArray/DataView/subarray からの直接アクセスを実装。
- growable SAB (`maxByteLength` / `growable` / `grow`) と `@@toStringTag` / ディスクリプタを追加。
- `docs/atomics-full.md` に機能・制約 A〜H・検証結果を記録。`cargo test -j 1 --lib`: 391 passed / 0 failed。
- 2026/11/30/(utc+9)/01/25/49: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 再評価開始 (worktree test262-reeval-20261130)。レポート・ランナー修正専用、ランタイム意味論変更なし。
- 2026/11/30/(utc+9)/01/00/58: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 全11カテゴリ再評価完了 (branch test262-reeval-20261130)。`/mnt/d/test262` @ 2a1ade3 に対して逐次実行、低メモリビルド設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0`) をランナーに設定。結果 1508 pass / 3406 fail / 7136 skip (旧比 +76/-76/±0)。レポートは `dev/bang-runtime/reports/reeval-20261130/`。ランタイム意味論変更なし、ランナー修正とレポートのみ。
## 2026/11/30/(utc+9)/02/09/51 [sayo](agents/list/sayo.md) - Promise/async/Error conformance (promise-error-conformance)

- worktree promise-error-conformance / branch promise-error-conformance (起点 392f7f30)。
- Host: HostPromiseRejectionTracker 相当の on_unhandled_rejection / on_rejection_handled 既定フックを追加 (既存 embedder は非破壊)。
- AggregateError: Promise.any 生成時の errors を非列挙 own データプロパティとして定義 (define_error_prop)。
- thenable: Get(then) が投げた値で reject / 同一 thenable の再採用を検出して TypeError (無限マイクロタスク防止) / 
inally の cb 戻り値も同じ分類で adopt。
- async iterator: Symbol.asyncIterator を優先する 
or await...of を実装 (next 結果と要素値の両方を await、break で return を呼ぶ)。
- GC: Promise の確定値・反応・マイクロタスク・例外保留値をルートに追加 (確定値の heap idx 再利用による化けを修正)。
- sync_call_value: 呼出前スタックを基準に結果を取り、トップフレーム Return のスタッククリアで spurious rejection が出ないようにした。
- tests: 	ests/promise_error_conformance.rs 10 件追加。cargo test 381 unit + 全 integration green。
## JSON.parse / JSON.stringify full conformance (sakuya / json-full-conformance)

- Added JSON.parse reviver, spec-correct replacer arrays, direct Proxy serialization, JSON source-order keys, and ES Number::toString formatting.
- Added `tests/json_full_conformance.rs` (6 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/02/15/13 [asahi](agents/list/asahi.md) Test262 harness compatibility

- worktree `E:/starail/worktrees/test262-harness-compat` / branch `test262-harness-compat` @ 7cc1de63.
- Add `src/test262_harness.rs`: frontmatter `includes:` preprocessing + generated JS prelude (assert.throws, compareArray, propertyHelper helpers, strict-directive preservation).
- Add `$262` host object (`global` / `createRealm` / `evalScript` / `detachArrayBuffer`) to `install_test262()` only; normal runtime globals untouched.
- Improve `compare_array` to accept array-like values; runner no longer skips assert.throws and supported includes.
- Add 6 unit tests, 11 runner integration tests, local JS smoke test, coverage report `dev/bang-runtime/reports/test262-harness.md`.
- Verify: `cargo test -j 1` all green (lib 387 + integration), low-memory target dir.
## 2026/11/30/(utc+9)/01/50/00 [katsura](agents/list/katsura.md) - TypedArray conformance phase 1

- worktree `typedarray-conformance` / branch `typedarray-conformance` を `fix/function-hoisting` @ `392f7f30` から作成。
- `src/vm.rs`: DataView に BigInt アクセッサ (`getBigInt64`/`getBigUint64`/`setBigInt64`/`setBigUint64`) を追加 (LE/BE・範囲外 RangeError)。
- `src/vm.rs`: TypedArray に `findIndex`/`findLast`/`findLastIndex`/`reduceRight`/`some`/`every`/`lastIndexOf` を追加。map/filter/reduce は BigInt 種別で ToBigInt を使うよう改善。
- `src/vm.rs`: TypedArray コンストラクタが Symbol.iterator を持つ入力 (Map/Set/generator/文字列/TypedArray) を `materialize_iterable` で配列化して処理するよう改善。
- `tests/typedarray_conformance.rs` を新設 (6 tests)。full `cargo test` は 489 passed / 0 failed (single-job, debuginfo=0)。
- 既知の非回帰バグ: 複数の spread 式を `console.log` に渡すと配列要素が壊れる (ベースコミットでも再現、今回の変更範囲外)。

## 2026/11/30/(utc+9)/02/12/21 [katsura](agents/list/katsura.md) - TypedArray conformance phase 2

- src/vm.rs / src/gc.rs: TypedArray / DataView / ArrayBuffer の各 prototype にメソッドを非列挙 own data property として定義 (Uint8Array.prototype.map 等が参照可能)。
- Symbol.species getter (this を返す) を ArrayBuffer / DataView / 全 TypedArray constructor に追加。
- TypedArray / ArrayBuffer の内部スロット (length / yteLength / yteOffset / uffer / index) を Object.getOwnPropertyDescriptor / getOwnPropertyNames に反映 (非列挙・書込不可)。
- ArrayBuffer の resizable / detached 対応: 
ew ArrayBuffer(len, {maxByteLength})、
esize / 	ransfer / 	ransferToFixedLength、
esizable / maxByteLength / detached getter。detach 後の View アクセスは TypeError。uffer_flags 側面表を GC と同期。
- 	ests/typedarray_conformance.rs に 4 件追加 (合計 10 件)。full cargo test -j 1 全 green。

## 2026/11/30/(utc+9)/02/16/22 [katsura](agents/list/katsura.md) - TypedArray conformance phase 3

- src/vm.rs / src/gc.rs: TypedArray.from / TypedArray.of static を全 11 種別に追加。iterable / array-like / mapfn / thisArg / BigInt 変換に対応 (	a_ctors 側面表で ctor -> TaKind を解決)。
- 	ests/typedarray_conformance.rs に 1 件追加 (合計 11 件)。full cargo test -j 1 494 passed / 0 failed。
- 既知の残課題: ArrayBuffer.slice / subarray / map / filter の species コンストラクタCall、TypedArray.prototype.with、BigInt 種別の sort 比較。
## 2026/11/30/(utc+9)/02/18/00 [touka] function-class-conformance (commit 7c608890)

- `src/ast.rs` / `src/parser.rs` / `src/compiler.rs` / `src/vm.rs`: default/rest 仮引数、arguments.callee、Function.name/length ディスクリプタ、無名/メソッド名の推論、strict constructor の既定値付き仮引数を ES2022 準拠へ改善。
- `tests/proxy_conformance.rs`: Function.length のフラグ変更に伴う期待値を更新。
- `tests/function_class_conformance.rs` 追加 (15 tests)。`cargo test` 全 green。
- 2026/11/30/(utc+9)/02/36/00: [toki](agents/list/toki.md)(v1) Starail runtime Date/time builtins (branch date-time-conformance from 7cc1de63): `Date()` / `new Date()`, `Date.now/parse/UTC`, get*/set*/getUTC*/setUTC*, toISOString/toString/toUTCString/toDateString/toTimeString/toJSON; new `src/date.rs` + `tests/date.rs` (8 tests). Also fixed `typeof` for callable builtins and GC rooting of caught exceptions. Full `cargo test -j 1` green (unit 384 + integrations). Details: `dev/bang-runtime/docs/date-time-conformance.md`.
## 2026/11/30/(utc+9)/02/52/00 [kotone](agents/list/kotone.md) - parser surrogates (str1a-parser-surrogates)

- `jsstring.rs`: oxc の `lone_surrogates` エンコーディング (U+FFFD + 4桁hex) を復号する `from_oxc_string` と `eq_str` を追加。
- `ast.rs` / `vm.rs` / `parser.rs`: 文字列リテラル・テンプレート・タグ付きテンプレートの cooked 値を `JsString` UTF-16 コードユニット列として AST/Op/ヒープへ通す。タグなしテンプレートは cooked を使用。
- `tests/parser_surrogates.rs` 13 件と `jsstring.rs` 単体テスト 3 件を追加。cargo test --no-fail-fast は既知の 1 件を除き green。
- `docs/parser-surrogates.md` に設計と残スコープを記録。
- 2026/11/30/(utc+9)/02/43/00: [kagutsuchi](agents/list/kagutsuchi.md)(v1) RegExp regress wrapper 意味論改善: lastIndex の ToIntegerOrInfinity 正規化、u/v 空一致のコードポイント進行、matchAll/match/replace/split の UTF-16 保持と末尾空要素、[Symbol.matchAll] のフラグ検証層分離、indices.groups の GC root 化。新規 tests/regexp_engine_deep.rs 12 tests、cargo test -j 1 全件 green。branch regexp-engine-deep。
- Iterator Helpers: `src/iterator_helpers.js` (JS ブートストラップ) を新規追加し、`Iterator.from` / `Iterator.concat` と `%Iterator.prototype%` の map/filter/take/drop/flatMap/reduce/toArray/forEach/some/every/find/join を実装。`VM::install_builtins()` 末尾で導入し、導入後に完了値・フレーム・スタックをクリアして既存 Promise 意味論を維持。
- tests: `tests/iterator_conformance.rs` を新規追加 (11 tests)。for-of break/throw の iterator close、分割代入の部分消費 close、generator return/throw の finally、async iterator protocol をカバー。
- gc: ブートストラップ常設オブジェクト (~17 個) を見込み、GC 生存数閾値を 230→280 に引き上げ。
## 2026/11/30/(utc+9)/02/42/00 [mizuho](agents/list/mizuho.md) - test262-hotfixes

- Starail runtime: Object.create / Object.is / Object.defineProperties を追加。
- Starail runtime: String.fromCharCode / String.fromCodePoint / String.prototype.concat を追加。
- Starail runtime: BigInt.asIntN / asUintN を追加、Object.assign が文字列ソースをコピー。
- tests/test262_hotfixes.rs (8 tests) と docs/test262-hotfixes-20261130.md を追加。
- commit `95530207`: 10 files changed, 412 insertions(+), 4 deletions(-).
- 訂正: 上記 commit hash は amend により `9965f852` に変更 (2026/11/30/(utc+9)/02/52/18)。
- 最終: 上記は amend で hash が変動したため、正しい commit は `git log` の最新エントリを参照する。
- 2026/11/30/(utc+9)/02/54/00: [hoshikage](agents/list/hoshikage.md)(v1) Starail runtime Object.create / per-instance [[Prototype]] (branch object-create-prototypes from 2cdf30ab): added `Builtin::ObjectCreate` with full descriptor/symbol handling, `Vm::instance_protos` covering Obj/Arr/Func, OrdinarySetPrototypeOf cycle guard, Reflect/Object return contract, proxy trap integration, and GC rooting/cleanup. New `tests/object_create_prototypes.rs` (17 tests, all green). Details: `dev/bang-runtime/docs/object-create-prototypes.md`.
- 2026/11/30/(utc+9)/03:07:00: [amane](agents/list/amane.md)(v1) integration-round2 統合セッションを再開。Object.create/per-instance prototype 統合と full handler への適応を完了し、対象17件 green。
- 2026/11/30/(utc+9)/03:12:00: [amane](agents/list/amane.md)(v1) ES2022 追加10件を独立 worktree で起動 (Array/Object/Number-Math/BigInt/Proxy/Class private/Modules/Async-await/TypedArray/Test262再評価)。
## 2026/11/30/(utc+9)/02/59/00 [kaguya](agents/list/kaguya.md) symbol-protocol-completion

- `src/vm.rs`: well-known symbol ids/descriptors, function symbol-key maps, computed symbol keys, species/iterator/toPrimitive protocols, enumerable-only assign/spread.
- `tests/symbol.rs` +8 tests (17 total), `tests/local/symbol_protocol_completion.js`, `docs/symbol-protocol-completion.md`.
- Full suite: only 3 pre-existing base failures; all new tests green under low-memory settings.
- 2026/11/30/(utc+9)/03:14:30: [amane](agents/list/amane.md)(v1) symbol-protocol-completion を統合。Array species、Object.assign の getter/Proxy/symbol 対応、文字列 UTF-16 index 複製を併存。kaguya 同名登録は2案件を保持。
## 2026/11/30/(utc+9)/03/21/05 [kotonoha](agents/list/kotonoha.md)(v1) - generator/async generator conformance

- worktree/branch `generator-async-conformance` (base `2cdf30ab`). `yield*` now forwards `.next(v)` to the inner iterator, delegates `.throw/.return`, supports custom `Symbol.iterator` iterables and closes them via IteratorClose-like handling. Generator objects expose `[Symbol.iterator]` and `[Symbol.toStringTag]`. `async function*` now returns a lazy async iterator whose `next/return/throw` return Promises, with `[Symbol.asyncIterator]` and `for await...of` support. New `tests/generator_async_conformance.rs` (8 tests). Full low-memory `cargo test -j 1`: all green except 3 failures pre-existing at base. Details: `dev/bang-runtime/docs/generator-async-conformance.md`.
- 2026/11/30/(utc+9)/03:20:30: [amane](agents/list/amane.md)(v1) generator-async-conformance を統合。yield* の sent/throw/return 委譲、ForeignIter、async generator の Promise/asyncIterator プロトコルを追加。
- 2026/11/30/(utc+9)/03:24:00: [amane](agents/list/amane.md)(v1) Generator async 統合後の相互回帰を記録 (generator 8 / iterator 11 / symbol 17、計36件 green)。
- 2026/11/30/(utc+9)/03/37/45: [amane](agents/list/amane.md)(v1) modules-namespace-conformance (f22b1bb5 / 84515421) の完了報告を受領。新規14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/40/46: [amane](agents/list/amane.md)(v1) proxy-remaining-conformance (041afd1f / e232f4c4) の完了報告を受領。Proxy 14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/45/26: [amane](agents/list/amane.md)(v1) class-private-elements (e993ff0c) の完了報告を受領。新規20件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/46/17: [amane](agents/list/amane.md)(v1) bigint-conformance (f3e09ca9 / a93769cb) の完了報告を受領。新規19件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/50/40: [amane](agents/list/amane.md)(v1) number-math-conformance (729e6399) の完了報告を受領。新規13件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/51/06: [amane](agents/list/amane.md)(v1) async-await-remaining (01c76b85 / 0c326a46) の完了報告を受領。新規20件 green、Proxy 担当との同名 kagetsu 登録のため統合は保留。
- 2026/11/30/(utc+9)/03/54/09: [amane](agents/list/amane.md)(v1) array-conformance-remaining (001aba79) の完了報告を受領。新規8件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/54/20: [amane](agents/list/amane.md)(v1) object-remaining-conformance (a804411c) の完了報告を受領。新規19件 green、identity は tsukihana、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/55/10: [amane](agents/list/amane.md)(v1) typedarray-remaining-conformance (3a8b0bed / c433f47f) の完了報告を受領。新規9件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/58/28: [amane](agents/list/amane.md)(v1) test262-reeval-round2 (72401912 / 1ff1d44a) の完了報告を受領。3282/4805/3963 (40.6%)、report-only、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/04/04/31: [amane](agents/list/amane.md)(v1) ES2022 達成状況を更新: 未達成。Test262 round2 は 3282/4805/3963 (40.6%)、追加10ブランチ未統合、現行 HEAD の全体回帰と再評価が未完。
- 2026/11/30/(utc+9)/04/07/49: [amane](agents/list/amane.md)(v1) ES2022 達成までの並列実装計画構築のため、読み取り専用 survey subagent 5件を起動。
- 2026/11/30/(utc+9)/04/12/39: [amane](agents/list/amane.md)(v1) canonical cargo test 起動コマンドの引用符崩れを報告。テスト未開始・エンジン変更なし、再開指示待ち。
- 2026/11/30/(utc+9)/04/13/07: [amane](agents/list/amane.md)(v1) builtins/object-model survey を受領。Function/builtin descriptor/prototype exposure の共通基盤 P1 を先行し、gc.rs/vm.rs 競合分野は直列統合する方針を記録。
- 2026/11/30/(utc+9)/04/14/31: [amane](agents/list/amane.md)(v1) language/module survey を受領。strict-eval の再登録/再base、completion-control-flow の starail-engine 再実装、analysis/gen-throw の superseded 判定を記録。
- 2026/11/30/(utc+9)/04/15/45: [amane](agents/list/amane.md)(v1) pending-branch integration survey を受領。M1-M11 の直列 integration spine、identity 再登録、agents-log 10重複リスクを記録。
- 2026/11/30/(utc+9)/04/16/29: [amane](agents/list/amane.md)(v1) Test262 gap triage survey を受領。ES2022/ES2023+/runner の分類と WP0-WP8、WP1 prototype/global lookup の優先度を記録。
- 2026/11/30/(utc+9)/04/22/17: [amane](agents/list/amane.md)(v1) identity 改名時の agents-log.md 改行正規化ミスを報告。runtime 意味変更なし、再開指示後に改行差分を修正。
- 2026/11/30/(utc+9)/04/23/50: [amane](agents/list/amane.md)(v1) canonical baseline を取得: 910 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。
- 2026/11/30/(utc+9)/04/27/41: [amane](agents/list/amane.md)(v1) identity 改名時の改行差分を修正し、agents-log.md の10 snapshot 連結を整理 (291 unique sections 保持)。CHANGELOG.md の BOM を除去。
- 2026/11/30/(utc+9)/04/28/47: [amane](agents/list/amane.md)(v1) ES2022 並列実装計画 v1 を作成。同時6実装+監査2、10-15営業日（厳密評価込み12-18営業日）の見積もりを記載。
- 2026/11/30/(utc+9)/04/28/57: [amane](agents/list/amane.md)(v1) ES2022 plan v1 を3体の read-only audit subagent に提出。
- 2026/11/30/(utc+9)/04/31/58: [amane](agents/list/amane.md)(v1) acceptance-scope audit を受領。95% gate と ES2022/ES2023+ fence を再定義する必要あり。
- 2026/11/30/(utc+9)/04/32/28: [amane](agents/list/amane.md)(v1) effort-estimate audit を受領。plan as written は30-50営業日、descope なら15-22営業日へ見積もりを修正予定。
- 2026/11/30/(utc+9)/04/33/24: [amane](agents/list/amane.md)(v1) ES2022 plan を acceptance/effort audit 反映で改訂。frozen manifest/pass-total/skip cap、30-50営業日（descope 15-22日）へ更新。
- 2026/11/30/(utc+9)/04/34/09: [amane](agents/list/amane.md)(v1) technical-dependency audit を受領。strict-eval rebase、log conflict、harness freeze、Array conflict を plan に反映予定。
- 2026/11/30/(utc+9)/04/35/34: [amane](agents/list/amane.md)(v1) ES2022 plan を3 audit 反映で最終改訂。strict-eval rebase/log conflict/harness freeze/Array conflict を明記し、35-60営業日（descope 18-28日）へ更新。
- 2026/11/30/(utc+9)/04/37/01: [amane](agents/list/amane.md)(v1) 並列数30の見積もりを追記: 現実的30-50営業日、高競合時60日超、非推奨。
- 2026/11/30/(utc+9)/04/40/42: [amane](agents/list/amane.md)(v1) vm.rs/gc.rs モジュール分割計画を追加。30体+分割は35-60営業日、6体では全面分割は非推奨。
- 2026/11/30/(utc+9)/04/45/16: [amane](agents/list/amane.md)(v1) crash30 並列試験運用計画を追加。30独立 worktree と cargo flock slot で運用する。
- 2026/11/30/(utc+9)/04/46/13: [amane](agents/list/amane.md)(v1) crash30 の30 branch/worktree を作成。cargo flock slot と一意 target を割当。
- 2026/11/30/(utc+9)/04/47/58: [amane](agents/list/amane.md)(v1) crash30 の30 subagent を一斉起動。独立 worktree/target と cargo flock slot で試験運用開始。
- 2026/11/30/(utc+9)/04/52/36: [amane](agents/list/amane.md)(v1) crash30 を hy4-flash-free で5件ずつ再起動。provider 同時実行上限5に対応。crash30-24 はミス報告のため停止。
- 2026/11/30/(utc+9)/04/53/14: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-01..05 を再起動。5件ずつのローリング運転を継続。
- 2026/11/30/(utc+9)/04/54/19: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist.md 誤変更報告を受領。未 commit/未 test、復元指示待ち。
- 2026/11/30/(utc+9)/04/55/34: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist 誤変更を復元し identity をコミット (8ef161f3)。Date 修正は空きスロットで再開予定。
- 2026/11/30/(utc+9)/04/57/00: [amane](agents/list/amane.md)(v1) crash30-06..13 の8件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/57/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-06..13 の8件を起動 (8/8)。
- 2026/11/30/(utc+9)/04/59/05: [amane](agents/list/amane.md)(v1) crash30-14..18 の5件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/59/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-14..18 の5件を起動 (5/5)。
- 2026/11/30/(utc+9)/05/03/05: [amane](agents/list/amane.md)(v1) crash30-17 の中間報告を記録 (Promise 56 pass、cargo slot 待ち、source 未変更)。
- 2026/11/30/(utc+9)/05/06/38: [amane](agents/list/amane.md)(v1) crash30-08 の async-await merge-preview が完了 (a006e291)。テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/10/30: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview と log conflict 解消が完了。targeted tests は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/10/40: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了し、object_es2022_conformance 19/19 pass。残りテストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/11/56: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/12/39: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (66339123)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/13/07: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure 実装と4 tests を記録。cargo slot の結果待ち。
- 2026/11/30/(utc+9)/05/14/07: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted test は cargo slot 待ち。
- 2026/11/30/(utc+9)/05/14/17: [amane](agents/list/amane.md)(v1) crash30-08 の async_await_remaining targeted test 実行開始を記録。
- 2026/11/30/(utc+9)/05/14/27: [amane](agents/list/amane.md)(v1) crash30-11 の Function prototype 実装と7 tests を記録。初回 build/test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/15/01: [amane](agents/list/amane.md)(v1) crash30-10 の log 統合内容欠落なしを確認。full cargo suite 実行中。
- 2026/11/30/(utc+9)/05/17/18: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback 実装と8 tests を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/17/29: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了し、新規14/14 pass。追加テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/18/01: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* を実装 (45bd234a)。cargo check は slot 待ち。
- 2026/11/30/(utc+9)/05/21/01: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol @@toPrimitive/symbol key isolation 実装と5 tests を記録。symbol test は slot 待ち。
- 2026/11/30/(utc+9)/05/21/19: [amane](agents/list/amane.md)(v1) crash30-05 の Number/Math merge-preview が完了し、targeted 13/13 pass。full suite は slot で実行中。
- 2026/11/30/(utc+9)/05/21/30: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview と targeted tests を記録。full suite 実行中。
- 2026/11/30/(utc+9)/05/22/03: [amane](agents/list/amane.md)(v1) crash30-21 の post-split full Cargo を再実行開始。crash30-03 は baseline 後に Proxy suites を no-fail-fast で再実行予定。
- 2026/11/30/(utc+9)/05/22/29: [amane](agents/list/amane.md)(v1) crash30-02 の対象7スイート計97件が全通過。full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/25/26: [amane](agents/list/amane.md)(v1) crash30-17 の二重 session collision を報告。worktree/source は未変更、統合保留、指示待ち。
- 2026/11/30/(utc+9)/05/25/46: [amane](agents/list/amane.md)(v1) crash30-07 の function/class・generator async cross-regression を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/26/13: [amane](agents/list/amane.md)(v1) crash30-05 が full suite 923 passed / 13 failed (新規失敗なし) で完了。crash30-01 は対象87件通過、full suite 実行中。
- 2026/11/30/(utc+9)/05/26/48: [amane](agents/list/amane.md)(v1) crash30-17 の両 session が停止し、未コミット worktree を凍結。owner 決定と検証指示待ち。
- 2026/11/30/(utc+9)/05/27/08: [amane](agents/list/amane.md)(v1) crash30-06 の test-result log を記録 (af25b5fe)。既存 Array/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/28/14: [amane](agents/list/amane.md)(v1) crash30-13 の descriptor test 修正を記録。builtin_prototype_exposure 再実行中。
- 2026/11/30/(utc+9)/05/29/58: [amane](agents/list/amane.md)(v1) crash30-17 expanded run の E0308 3件を記録。collision のため未修正・凍結継続。
- 2026/11/30/(utc+9)/05/30/11: [amane](agents/list/amane.md)(v1) crash30-18 の async generator 回帰テストを記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/32/14: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview が完了 (8c83bdbd)。targeted green、full suite は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/05/32/44: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 coercion と builtin name/length 実装を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/05/33/01: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。BigInt 変換経路を保持し、tests は slot 待ち。
- 2026/11/30/(utc+9)/05/35/16: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 誤追記を報告。crash30-15 を停止し、main/source/log は未変更。
- 2026/11/30/(utc+9)/05/35/26: [amane](agents/list/amane.md)(v1) crash30-12 の focused test を記録 (cargo slot 待ち)。crash30-15 は停止済み。
- 2026/11/30/(utc+9)/05/36/13: [amane](agents/list/amane.md)(v1) crash30-11 の修正後 build/test を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/05/36/38: [amane](agents/list/amane.md)(v1) crash30-09 の targeted BigInt/TypedArray/Atomics 計61件が全通過。full suite は slot 待ち。
- 2026/11/30/(utc+9)/05/37/18: [amane](agents/list/amane.md)(v1) crash30-14 の新規/変更ファイル encoding 検査を記録。symbol test は slot で実行中。
- 2026/11/30/(utc+9)/05/41/09: [amane](agents/list/amane.md)(v1) crash30-17 が現状ツリーで E0308 3件の compile failed。二重 session のため凍結継続。
- 2026/11/30/(utc+9)/05/41/32: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。strict 23/23、full 933/13 (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/05/44/33: [amane](agents/list/amane.md)(v1) crash30-02 の targeted 97/97 green を記録。full suite の全失敗集合を確認中。
- 2026/11/30/(utc+9)/05/48/14: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted/unit green、full は canonical と同じ13失敗。pass 910→927 は新規17件。
- 2026/11/30/(utc+9)/05/49/32: [amane](agents/list/amane.md)(v1) crash30-21 の post-split build が stored_flags private による E0624 3件で失敗。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/05/52/12: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge commit 36024e41 を記録。full Cargo 実行中。
- 2026/11/30/(utc+9)/05/54/22: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。targeted 61件 green、full 919 passed / 12 failed、TypedArray 既存1失敗を解消。
- 2026/11/30/(utc+9)/05/56/47: [amane](agents/list/amane.md)(v1) crash30-13 の focused suite 14/14 green を記録。full crate regression 実行中。
- 2026/11/30/(utc+9)/05/58/14: [amane](agents/list/amane.md)(v1) crash30-18 の test helper borrow-checker 問題を記録。再テストは slot 待ち。
- 2026/11/30/(utc+9)/05/59/34: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了 (6f481edb)。targeted 87件、full 924 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/00/12: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/00/42: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が再発。凍結継続。crash30-21 の post-fix Cargo を再キューイング。
- 2026/11/30/(utc+9)/06/02/06: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了 (7984edba)。targeted 97件 green、full 930 passed / 12 failed、object_reflect 既存1失敗を解消。
- 2026/11/30/(utc+9)/06/04/46: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (36024e41)。対象48件 green、full 935 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/05/00: [amane](agents/list/amane.md)(v1) crash30-12 の修正後 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/06/34: [amane](agents/list/amane.md)(v1) crash30-11 の変更ファイル encoding 検査を記録。function_prototype test は slot 待ち。
- 2026/11/30/(utc+9)/06/10/03: [amane](agents/list/amane.md)(v1) crash30-14 の HashMap<u32,u32> 型修正を記録。symbol test 再実行中。
- 2026/11/30/(utc+9)/06/10/44: [amane](agents/list/amane.md)(v1) crash30-03 の targeted verification を記録 (Proxy 14/14、descriptor 24/24、Object 36/37、既存1失敗)。full suite 実行中。
- 2026/11/30/(utc+9)/06/14/01: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview が完了 (eb11825f)。targeted Proxy/descriptor green、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/14/29: [amane](agents/list/amane.md)(v1) crash30-21 の stored_flags E0624 は解消し、library はコンパイルOK。新規 test helper の E0597 を元 subagent に修正戻し。
- 2026/11/30/(utc+9)/06/18/07: [amane](agents/list/amane.md)(v1) crash30-08 の Cargo manifest パス誤りを記録。--manifest-path 指定で再実行待ち。
- 2026/11/30/(utc+9)/06/18/45: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16/builtin name-length 修正が完了 (9a3f97f6)。focused 8/8、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/19/14: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が3回発生。凍結継続。RegExp 再検証は slot 待ち。
- 2026/11/30/(utc+9)/06/19/36: [amane](agents/list/amane.md)(v1) crash30-12 の full suite を記録。cargo slot でコンパイル/実行中。
- 2026/11/30/(utc+9)/06/20/14: [amane](agents/list/amane.md)(v1) crash30-11 の test harness 修正を記録。function_prototype 再実行中。
- 2026/11/30/(utc+9)/06/20/30: [amane](agents/list/amane.md)(v1) crash30-18 の revised implementation を記録。async generator tests は slot 待ち。
- 2026/11/30/(utc+9)/06/23/05: [amane](agents/list/amane.md)(v1) crash30-21 の borrow 修正 5c6061f7 を受領。post-fix full Cargo を親側で再キューイング。
- 2026/11/30/(utc+9)/06/30/51: [amane](agents/list/amane.md)(v1) crash30-08 の async/await merge-preview が完了 (a006e291)。targeted 84件 + unit 424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/31/38: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback が完了 (01b11b7d)。focused 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/32/29: [amane](agents/list/amane.md)(v1) crash30-21 はコンパイル到達したが Proxy invariant 新規1失敗。baseline 5 + vm_property_split の6 targets failed。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/06/33/59: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure が完了 (5e29c619)。focused 14/14、full crate は Date 8件のみ失敗と報告。統合時に canonical 他失敗を再確認。
- 2026/11/30/(utc+9)/06/37/32: [amane](agents/list/amane.md)(v1) 追加20件の crash31 worktree を作成。Test262 follow-up 12件と残実装8件。
- 2026/11/30/(utc+9)/06/38/33: [amane](agents/list/amane.md)(v1) crash31 20件を hy4-flash-free で起動。crash30-11 の Function prototype 実装が完了し、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/44/17: [amane](agents/list/amane.md)(v1) crash30-15 の RegExp residual が完了 (fa75a2e8)。focused/既存 suites green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/46/03: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests を記録。cargo --lib は slot 待ち。
- 2026/11/30/(utc+9)/06/48/50: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* が完了 (e893b80e)。対象13件+lib424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/50/22: [amane](agents/list/amane.md)(v1) crash31-03 の TypedArray/DataView coercion/NewTarget prototype 修正を記録。改行差分ミスは復元済み、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/50/42: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect ES2022 follow-up を記録。Reflect.set/proto/trap/coercion を実装、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/51/24: [amane](agents/list/amane.md)(v1) crash31-10 の build/targeted/Test262 を1本に再キュー。cargo slot 待ち。
- 2026/11/30/(utc+9)/06/53/03: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol focused suite 22/22 green を記録。full regression 実行中。
- 2026/11/30/(utc+9)/06/56/21: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正を記録。focused Date は slot 待ち。
- 2026/11/30/(utc+9)/06/57/56: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 setup を記録。clean baseline build は slot 待ち。
- 2026/11/30/(utc+9)/06/58/15: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest/7 tests を記録 (87481025)。focused/full lib は slot 待ち。
- 2026/11/30/(utc+9)/06/58/39: [amane](agents/list/amane.md)(v1) crash31-05 の cargo check を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/00/27: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split を記録 (325b2f42)。276 variant golden test 追加、full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/01/44: [amane](agents/list/amane.md)(v1) crash31-18 の TypedArray subclass/SAB view tracking を記録。8 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/01/55: [amane](agents/list/amane.md)(v1) crash31-09 の module fixture resolution/namespace exotic を記録。build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/07/04/34: [amane](agents/list/amane.md)(v1) crash31-17 の toolchain 確認を記録。golden/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/06/57: [amane](agents/list/amane.md)(v1) crash31-04 の language Test262 分類と strict/eval/with/per-iteration 修正を記録。build/検証は slot 待ち。
- 2026/11/30/(utc+9)/07/07/32: [amane](agents/list/amane.md)(v1) crash31-16 の ClearPendingReturn 再実装を記録 (454f0cf8)。専用 cargo lock 使用と full suite 未完のため統合保留。
- 2026/11/30/(utc+9)/07/09/09: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/10/09: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation を記録。cargo/決定性検査は slot 待ち。
- 2026/11/30/(utc+9)/07/10/21: [amane](agents/list/amane.md)(v1) crash31-15 の ES2022 iterator protocol 実装を記録。6 regressions 追加、targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/07/11/47: [amane](agents/list/amane.md)(v1) crash31-17 の full verification を記録。次の cargo slot で待機中。
- 2026/11/30/(utc+9)/07/12/08: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod prototype dispatch 修正を記録。GC/Date 回帰4件追加、gc_stress は slot 待ち。
- 2026/11/30/(utc+9)/07/12/18: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt Test262 follow-up を記録。coercion/grammar/prototype 修正、9 regressions 追加、再検証は slot 待ち。
- 2026/11/30/(utc+9)/07/12/53: [amane](agents/list/amane.md)(v1) crash30-21 の Proxy invariant 修正を記録し post-fix Cargo を再キュー。crash31-01 の Object/Reflect follow-up を記録、rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/15/04: [amane](agents/list/amane.md)(v1) crash31-18 の workdir 誤り修正を記録。focused TypedArray subclass test は slot 待ち。
- 2026/11/30/(utc+9)/07/15/51: [amane](agents/list/amane.md)(v1) crash31-15 の regression 修正と関連 suite 通過を記録。iterator_conformance 再ビルドは slot 待ち。
- 2026/11/30/(utc+9)/07/17/25: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 follow-up を記録。coercion/UTF-16/descriptor 修正、run_file build は slot 待ち。
- 2026/11/30/(utc+9)/07/17/35: [amane](agents/list/amane.md)(v1) crash31-09 の to_js_string API 誤用修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/20/41: [amane](agents/list/amane.md)(v1) crash31-13 の Date focused tests 通過を記録。full crate suite は slot 待ち。
- 2026/11/30/(utc+9)/07/21/22: [amane](agents/list/amane.md)(v1) crash31-07 の Object fallback follow-up を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/07/21/34: [amane](agents/list/amane.md)(v1) crash31-06 の split(limit=0) 修正を記録。run_file rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/21/52: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect Test262 中間 delta を記録 (Proxy旧FAIL22件、Reflect17件解消)。regression suite 実行中。
- 2026/11/30/(utc+9)/07/22/30: [amane](agents/list/amane.md)(v1) crash31-05 の verification を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/23/40: [amane](agents/list/amane.md)(v1) crash31-03 の compile 修正を記録。combined verification は slot 待ち。
- 2026/11/30/(utc+9)/07/25/00: [amane](agents/list/amane.md)(v1) crash31-08 の collection build/test を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/26/24: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests が完了 (87481025)。focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/26/44: [amane](agents/list/amane.md)(v1) crash31-04 の language build/probes green と crash31-12 の Number/Math baseline/修正を記録。両方とも verification は slot 待ち。
- 2026/11/30/(utc+9)/07/27/32: [amane](agents/list/amane.md)(v1) crash31-15 の iterator protocol が完了 (fb55074f)。crash31-20 の manifest 2失敗を修正し、combined re-test/build は slot で実行中。
- 2026/11/30/(utc+9)/07/29/35: [amane](agents/list/amane.md)(v1) crash31-09 の run_file build 開始を記録。binary 完成後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/07/30/05: [amane](agents/list/amane.md)(v1) crash31-19 の deferred version check 完了を記録 (cargo/rustc 1.100.0)。最終 focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/31/17: [amane](agents/list/amane.md)(v1) crash31-17 の tuple Builtin pattern 修正を記録 (04b49541)。2回目 full Cargo は slot で実行中。
- 2026/11/30/(utc+9)/07/31/56: [amane](agents/list/amane.md)(v1) crash31-06 の build 待機と crash31-14 の gc_stress 17/17 を記録。crash31-14 は Date/unit 確認中。
- 2026/11/30/(utc+9)/07/33/42: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 follow-up を記録。length/hole/species/Array.of 修正、5 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/34/50: [amane](agents/list/amane.md)(v1) crash31-01 の has_property compile 修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-21 の property split post-fix verification が完了。vm_property_split 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-14 の regression 修正と final full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/40/29: [amane](agents/list/amane.md)(v1) crash31-20 の修正後 build 成功を記録。manifest re-test は slot 待ち。
- 2026/11/30/(utc+9)/07/43/10: [amane](agents/list/amane.md)(v1) crash31-18 の class constructor prototype 前提確認を記録。subclass regression は slot 待ち。
- 2026/11/30/(utc+9)/07/44/26: [amane](agents/list/amane.md)(v1) crash31-06 の zig cache workaround を記録 (0cc5a0a4)。build retry は slot 待ち。
- 2026/11/30/(utc+9)/07/44/56: [amane](agents/list/amane.md)(v1) crash31-10 の Test262 reports/handoff 準備を記録。regression verification は slot 待ち。
- 2026/11/30/(utc+9)/07/45/37: [amane](agents/list/amane.md)(v1) crash31-12 の Builtin 型不一致修正を記録。full cargo check は slot 待ち。
- 2026/11/30/(utc+9)/07/46/00: [amane](agents/list/amane.md)(v1) crash31-03 の workdir 修正と combined verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/07/46/49: [amane](agents/list/amane.md)(v1) crash31-07 の focused 14/14、crash31-11 の BigInt +20 pass、crash31-05 の verification 待ちを記録。
- 2026/11/30/(utc+9)/07/47/26: [amane](agents/list/amane.md)(v1) crash31-08 の修正後 build を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/50/15: [amane](agents/list/amane.md)(v1) crash31-13 の Date full retry と crash31-20 の system gcc workaround を記録。WSL HOME read-only は環境要因。
- 2026/11/30/(utc+9)/07/58/15: [amane](agents/list/amane.md)(v1) crash31-02 の zig cache 修正と verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/08/04/30: [amane](agents/list/amane.md)(v1) 現在の ES2022 状況を記録: 未達成。統合 baseline 910/13、crash30 検証済み17件、crash31 検証済み2件+進行中17件、現行 HEAD の Test262 再評価は未実施。
- 2026/11/30/(utc+9)/08/06/32: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 9 gains/機能回帰なしを記録。timeout 再実行と Rust targeted test は継続、Zig linker は環境 blocker。
- 2026/11/30/(utc+9)/08/07/05: [amane](agents/list/amane.md)(v1) crash31-17 の tuple pattern 静的検証と3回目 full run を記録。Zig cache は /tmp、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/08/01: [amane](agents/list/amane.md)(v1) crash31-09 の gcc rebuild を記録。完了後に targeted/Test262 module delta を実行。
- 2026/11/30/(utc+9)/08/08/30: [amane](agents/list/amane.md)(v1) crash31-01 の writable /tmp Zig cache 再キューを記録。rebuild 後に最終 verification 予定。
- 2026/11/30/(utc+9)/08/09/12: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 delta +9 pass/-9 fail を記録。実 regression なし、targeted Rust test は slot 待ち。
- 2026/11/30/(utc+9)/08/11/32: [amane](agents/list/amane.md)(v1) crash31-04 の targeted Rust test 再キューを記録。file-based log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/12/46: [amane](agents/list/amane.md)(v1) cargo slot の共有 /tmp/bin/cc race を process 専用 directory で修正。crash31-03/17/20 の再キュー状況を記録。
- 2026/11/30/(utc+9)/08/13/34: [amane](agents/list/amane.md)(v1) crash31-06 の combined verification commit c0040288 を記録。cargo slot 取得待ち。
- 2026/11/30/(utc+9)/08/14/14: [amane](agents/list/amane.md)(v1) crash31-09 の gcc build slot 内実行を記録。完了後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/08/16/14: [amane](agents/list/amane.md)(v1) crash31-11 の code changes 完了と cargo slot 待ちを記録。wrapper は bypass しない。
- 2026/11/30/(utc+9)/08/17/13: [amane](agents/list/amane.md)(v1) crash31-08 の slot 待ちと crash31-13 の isolated-cache full suite を記録。
- 2026/11/30/(utc+9)/08/19/43: [amane](agents/list/amane.md)(v1) crash31-05 の verification/Test262 delta run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-18/14 の writable Zig cache retry を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-02 の checkpoint 55833433 を記録。verification は cargo slot 待ち。
- 2026/11/30/(utc+9)/08/24/22: [amane](agents/list/amane.md)(v1) crash31-12 の toPrecision/MIN_VALUE bug 修正を記録。regression suite は slot で再実行中。
- 2026/11/30/(utc+9)/08/26/42: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 +175 pass/-175 fail を記録。borrow 修正済み、Rust suites は slot 待ち。
- 2026/11/30/(utc+9)/08/27/16: [amane](agents/list/amane.md)(v1) crash31-07 の verification 再キューを記録。worktree-local log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/29/17: [amane](agents/list/amane.md)(v1) crash31-09 の build green と targeted/Test262 module 実行を記録。
- 2026/11/30/(utc+9)/08/30/17: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正が完了 (044d44ee)。Date 10/10、full 921 passed / 4 failed、canonical Date 8件を解消。
- 2026/11/30/(utc+9)/08/31/55: [amane](agents/list/amane.md)(v1) crash31-04 の最終 targeted test 待機を記録。logs/summary は準備済み。
- 2026/11/30/(utc+9)/08/34/16: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect 修正が完了 (f1654de3)。新規5/5・既存Proxy14/14、Test262 旧FAIL Proxy22件/Reflect17件解消。
- 2026/11/30/(utc+9)/08/35/32: [amane](agents/list/amane.md)(v1) crash31-11 の diff review と build/test slot 待ちを記録。通過後に full regression/final Test262 を実行。
- 2026/11/30/(utc+9)/08/37/00: [amane](agents/list/amane.md)(v1) crash31-12 の regression 21/21 green を記録。Test262 post-fix run は slot 待ち。
- 2026/11/30/(utc+9)/08/38/13: [amane](agents/list/amane.md)(v1) crash31-20 の verification 16/16 green と両 example build 成功を記録。manifest generation は継続中。
- 2026/11/30/(utc+9)/08/38/58: [amane](agents/list/amane.md)(v1) crash31-17 の full 911 passed / 13 failed と exhaustive 1/1 を記録。pristine baseline と失敗集合を照合中。
- 2026/11/30/(utc+9)/08/40/33: [amane](agents/list/amane.md)(v1) crash31-02 の test helper compile error 修正を記録。verification は cargo slot で再キュー済み。
- 2026/11/30/(utc+9)/08/43/48: [amane](agents/list/amane.md)(v1) crash31-18 の debug run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/46/46: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 pass 50->484 と namespace descriptor/[[Delete]] 修正を記録。targeted test 後に最終 rebuild。
- 2026/11/30/(utc+9)/08/50/10: [amane](agents/list/amane.md)(v1) crash31-05 の verification 待機を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/08/53/26: [amane](agents/list/amane.md)(v1) crash31-06 の最終 verification commit c399969f を記録。build/tests/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/08/56/06: [amane](agents/list/amane.md)(v1) crash31-20 の JSON defect 修正を記録。final verification/manifest regeneration は slot 待ち。
- 2026/11/30/(utc+9)/08/58/39: [amane](agents/list/amane.md)(v1) crash31-09 の最終 verification キューを記録。tests/rebuild/Test262 は1 slot で実行予定。
- 2026/11/30/(utc+9)/08/59/11: [amane](agents/list/amane.md)(v1) crash31-11 の shadowing 修正を記録。final build/tests/regression は slot 待ち。
- 2026/11/30/(utc+9)/09/04/06: [amane](agents/list/amane.md)(v1) crash31-04 の strict-language 修正が完了 (57e5b836)。Rust 14/14、Test262 +9 pass/-9 fail、full suite は Zig 環境 blocker で未完。
- 2026/11/30/(utc+9)/09/06/20: [amane](agents/list/amane.md)(v1) crash31-12 の builtin descriptor/fallback/format 修正を記録。verification は slot 待ち。
- 2026/11/30/(utc+9)/09/08/41: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split が完了 (3dce8109)。split 911/13 vs pristine 910/13、失敗名完全一致、回帰なし。
- 2026/11/30/(utc+9)/09/13/07: [amane](agents/list/amane.md)(v1) crash31-07 の builtin own-property fallback が完了 (a0fa2388)。focused 14/14、full は baseline 13失敗のみ、Test262 実質 delta 0。
- 2026/11/30/(utc+9)/09/15/16: [amane](agents/list/amane.md)(v1) crash31-18 の dispatch 修正を記録。debug rerun は cargo slot で待機中。
- 2026/11/30/(utc+9)/09/16/53: [amane](agents/list/amane.md)(v1) crash31-03 の2回目修正と crash31-08 の最終 build/test 待機を記録。両方とも cargo slot で検証待ち。
- 2026/11/30/(utc+9)/09/18/39: [amane](agents/list/amane.md)(v1) crash31-02 の Test262/Rust verification 並列実行を記録。完了後に delta を報告。
- 2026/11/30/(utc+9)/09/19/29: [amane](agents/list/amane.md)(v1) crash31-14 の targeted suites green を記録。full-suite regression は slot 待ち。
- 2026/11/30/(utc+9)/09/21/07: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 +30 net を記録。最終 Rust confirmation は slot 待ち。
- 2026/11/30/(utc+9)/09/25/18: [amane](agents/list/amane.md)(v1) crash31-11 の最終 verification キューを記録。rebuild 後に Test262 を再実行。
- 2026/11/30/(utc+9)/09/33/51: [amane](agents/list/amane.md)(v1) crash31-06 の at/concat dispatch 修正を記録 (dee310ac)。再検証は slot 待ち。
- 2026/11/30/(utc+9)/09/37/25: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch が完了 (17a82a87)。gc_stress 17/17、date 8/8、full suite は既存 Proxy 1件のみ。
- 2026/11/30/(utc+9)/09/42/35: [amane](agents/list/amane.md)(v1) crash31-02 の full suite コンパイル中を記録。logs は draft 済み、完了後に最終化。
- 2026/11/30/(utc+9)/09/43/10: [amane](agents/list/amane.md)(v1) crash31-12 の builtin hasOwnProperty 修正と crash31-18 の focused suite 待機を記録。両方とも cargo slot で検証中。
- 2026/11/30/(utc+9)/09/47/09: [amane](agents/list/amane.md)(v1) crash31-09 の最終 Rust/Test262 rerun を記録。両方 green 後に commit/report。
- 2026/11/30/(utc+9)/09/51/43: [amane](agents/list/amane.md)(v1) crash31-11 の最終 spec fixes を記録。現行 best 43/11/23、Symbol/@@toPrimitive 6件解消を狙う。
- 2026/11/30/(utc+9)/09/54/53: [amane](agents/list/amane.md)(v1) crash31-20 の resolution 修正と crash31-06 の String +185/-185 delta を記録。focused/最終 verification は slot 待ち。
- 2026/11/30/(utc+9)/09/55/53: [amane](agents/list/amane.md)(v1) crash31-02 の outdated legacy expectation 修正を記録。full suite 再実行は slot 待ち。
- 2026/11/30/(utc+9)/09/56/38: [amane](agents/list/amane.md)(v1) crash31-12 の最終 Test262 と crash31-18 の full suite を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/10/03/41: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 485/218 (engine 182 / runner 35 / negative 1) を記録。targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/10/04/17: [amane](agents/list/amane.md)(v1) crash31-08 の build/test/full suite を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/10/07/57: [amane](agents/list/amane.md)(v1) crash31-03 の3回目修正 61267564 を記録。最終 build/suites/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/10/08/44: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt conformance が完了 (81abfa7a)。Test262 +23 pass、Rust 41件 green、full suite は既知5 target のみ。
- 2026/11/30/(utc+9)/10/10/03: [amane](agents/list/amane.md)(v1) crash31-02 の Array conformance が完了 (9076b7fb)。Test262 +30 net、Rust 22/22、full suite は baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/22/07: [amane](agents/list/amane.md)(v1) crash31-09 の targeted assertion 修正を記録。最終 rerun は slot 待ち、通過後に full suite/commit。
- 2026/11/30/(utc+9)/10/24/35: [amane](agents/list/amane.md)(v1) crash31 統合候補の branch tip/runtime commit/overlap を audit。Date/GC、Iterator、Atomics から serial integration を開始する方針を記録。
- 2026/11/30/(utc+9)/10/25/19: [amane](agents/list/amane.md)(v1) merge guard が untracked temp を dirty と誤判定したため merge を拒否。source 変更なし。tracked diff のみを見る判定へ修正。
- 2026/11/30/(utc+9)/10/25/42: [amane](agents/list/amane.md)(v1) merge guard の自己 cmdlog 追記を dirty 判定から除外。source 変更なし。
- 2026/11/30/(utc+9)/10/26/08: [amane](agents/list/amane.md)(v1) merge helper のログを試行後書きへ変更。crash31-05 Promise 完了を記録 (Test262 +21 pass、新規11件 green)。
- 2026/11/30/(utc+9)/06/51/22: [crash31-14](agents/list/crash31-14.md)(v1) セッション開始の identity 登録・専用 memory 準備・WSL slot 確認を記録。baseline cargo test は Cargo.toml パス誤りで失敗、再実行は slot 待ち。
- 2026/11/30/(utc+9)/07/05/00: [crash31-14](agents/list/crash31-14.md)(v1) DateMethod を is_proto_method() に追加し、Date.prototype.* の receiver 経路を復旧。gc_stress に決定論的回帰 2件、vm.rs に date_values stale idx 直接検証 1件を追加。slot 待ちで検証は継続。
- 2026/11/30/(utc+9)/07/10/00: [crash31-14](agents/list/crash31-14.md)(v1) 回帰 test を強化 (GC 跨ぎの Date 値、live/dead side table エントリ)。cargo slot は他 agent で渋滞中、検証待ち。
- 2026/11/30/(utc+9)/07/20/00: [crash31-14](agents/list/crash31-14.md)(v1) cargo test --test gc_stress が 17 passed / 0 failed。`regression_date_value_does_not_leak_across_reused_idx` を含む全 Date 回帰が green。unit test + date suite の追加検証は slot 待ち。
- 2026/11/30/(utc+9)/07/50/00: [crash31-14](agents/list/crash31-14.md)(v1) unit `gc_prunes_stale_date_value_idxs` 1/1、canonical `date` suite 8/8 pass (旧 8 failed を解消)。全 suite 回帰確認は slot 待ち。zig キャッシュは ReadOnlyFileSystem 回避のため ZIG_GLOBAL_CACHE_DIR=/tmp を使用。
- 2026/11/30/(utc+9)/08/05/00: [crash31-14](agents/list/crash31-14.md)(v1) 全 suite 完了: 425 unit + 全 integration green。唯一の失敗 `proxy_own_keys_trap_drives_keys_values_entries_and_forin` は他 worktree の baseline と同一の既存失敗で、Date 変更とは無関係。push せず完了。
- 2026/11/30/(utc+9)/10/27/07: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch/GC Date regression を serial merge。追記ログ conflict は両側保持で解決、統合ツリー検証は後続。
- 2026/11/30/(utc+9)/10/28/48: [amane](agents/list/amane.md)(v1) merge14 統合ツリーの GC/Date targeted verification を共有 cargo slot へキュー。2aa5f20 の検証結果は後続。
- 2026/11/30/(utc+9)/10/30/12: [amane](agents/list/amane.md)(v1) merge14 の runtime 一致を確認。crash31-13/15/19 の diff を review し、Date receiver binding -> Iterator -> Atomics の順で統合予定。
- 2026/11/30/(utc+9)/10/31/17: [amane](agents/list/amane.md)(v1) merge14 verification 初回ジョブが120秒 tool timeout で SIGTERM。source 変更なし、3600秒 timeout で再キュー。
- 2026/11/30/(utc+9)/10/31/25: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation が完了 (1e34c31e)。17/17、examples build OK、artifact hash/JSON を確認。engine semantics 変更なし。
- 2026/11/30/(utc+9)/10/31/40: [amane](agents/list/amane.md)(v1) crash31-06 の String ES2022 conformance が完了 (e1e0a705)。Test262 +185 pass/-185 fail、新規7/7・既存8/8、full は branch baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/32/04: [amane](agents/list/amane.md)(v1) crash31-20 manifest と crash31-06 String の最終検証/artifact 確認を記録するための commit。
- 2026/11/30/(utc+9)/10/32/41: [amane](agents/list/amane.md)(v1) crash31-20 の run_file negative observation と opt-in strict validation を review。既定 Test262 policy は不変、manifest hash/JSON 確認済み。
- 2026/11/30/(utc+9)/10/34/23: [amane](agents/list/amane.md)(v1) crash31-01 の Object/Reflect conformance が完了 (61334738)。focused 99/99、Test262 Object +422 pass、Reflect +27 pass、new fail 0。
- 2026/11/30/(utc+9)/10/34/47: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect 完了を記録。crash31-10 の Reflect.set は別実装で overlap するため、01 先行・10 は semantic conflict resolution 方針を確定。
- 2026/11/30/(utc+9)/10/35/44: [amane](agents/list/amane.md)(v1) crash31-13/15/19/01 の merge-tree conflict を予測。append log 4 file は両側保持 resolver、runtime conflict は停止方針を記録。
- 2026/11/30/(utc+9)/10/37/46: [amane](agents/list/amane.md)(v1) merge14 の統合検証が完了 (date 8/8、gc_stress 17/17、GC unit 1/1)。runtime 一致と初回 timeout 再実行解消を記録。
- 2026/11/30/(utc+9)/07/49/03: [crash31-13](agents/list/crash31-13.md) fixed canonical Date 8 failures: bind Builtin::DateMethod to receiver in Vm::get_member_recv (own fields + prototype chain); added date_methods_keep_their_receiver and es2022_deterministic_edges tests; updated date-time-conformance doc. Focused date suite 10/10 pass via crash30_cargo_slot.sh; full crate regression retry queued (first attempt hit transient zig cache link error).
- 2026/11/30/(utc+9)/07/49/21: [crash31-13](agents/list/crash31-13.md) commit 044d44ee on crash31/13-date-canonical (9 files, +154): receiver binding fix + 2 tests + doc + identity/log registration; no push.
- 2026/11/30/(utc+9)/08/29/22: [crash31-13](agents/list/crash31-13.md) verification (crash31-13): full crate suite 921 passed / 4 failed (43 targets) via crash30_cargo_slot.sh with isolated Zig cache; date 10/10 pass, canonical 8 fixed, no new regressions; remaining 4 failures are pre-existing canonical baseline targets.
- 2026/11/30/(utc+9)/10/38/29: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver binding を serial merge。追記4 file conflict は両側保持、merge14 dispatch との併存を確認。統合 Date suite は後続。
- 2026/11/30/(utc+9)/10/39/38: [amane](agents/list/amane.md)(v1) crash31-13 Date receiver binding を統合 (4d28d232)。date suite を共有 cargo slot で検証予定。
- 2026/11/30/(utc+9)/10/40/40: [amane](agents/list/amane.md)(v1) merge13 後の crash31-01/15/19/10 を merge-tree 予測。runtime auto-merge、Reflect.set は01/10の実装併存を統合後に確認する方針を記録。
- 2026/11/30/(utc+9)/10/44/46: [amane](agents/list/amane.md)(v1) crash31-01 runtime diff を事前 review。prototype/wrapper GC/descriptor を確認し、Reflect.set は crash31-10 実装を優先する統合方針、primitive coercion 2点を残存監査項目として記録。
- 2026/11/30/(utc+9)/11/14/32: [amane](agents/list/amane.md)(v1) crash31-02 Array runtime diff を review。species/hole/length を確認し、Array.of の this-constructor 未対応と length 安全弁を残存項目として記録。
- 2026/11/30/(utc+9)/11/16/41: [amane](agents/list/amane.md)(v1) merge13 の統合 date suite が10/10で完了。Date dispatch/receiver binding の併存を確認し、crash31-01 Object/Reflect 統合へ進む。


- 2026/11/30/(utc+9)/03/50/37: [shinonome](agents/list/shinonome.md)(v1) Starail runtime Object ES2022 残セマンティクス (branch object-remaining-conformance from a3720572): `Object.getOwnPropertyDescriptors` / `Object.fromEntries` を追加、ObjectCtor の ToObject ラッパ (side table + 各組み込み prototype)、ToPropertyDescriptor 検証、defineProperties の Symbol/非列挙対応、Object/Reflect の境界差、Proxy descriptor 完全化と不変条件を実装。`tests/object_es2022_conformance.rs` (19 tests, all green) 追加。ES2022 外の Object.groupBy (ES2024) / toSorted (ES2023) はスキップ。全テストで新規回帰なし (既存失敗のみ)。詳細: dev/bang-runtime/docs/object-es2022-conformance.md。

- 2026/11/30/(utc+9)/03/51/31: 訂正: Object ES2022 担当セッション名を [shinonome](agents/list/shinonome.md)(v1) から [tsukihana](agents/list/tsukihana.md)(v1) に改名 (既存 Supervisor と重複)。上書きした既存ファイルは HEAD から復旧。コード変更はなし。

- 2026/11/30/(utc+9)/06/00/49: [crash30-02](agents/list/crash30-02.md) object-remaining-conformance の merge-preview (7984edba) と両側保持の競合解消。object/descriptor 系 97 tests green、全 cargo は既存 date 8 失敗のみ。

- 2026/11/30/(utc+9)/07/25/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect ES2022 適合。ベースライン Object 1567 pass / 1760 fail / 84 skip、Reflect 41 pass / 49 fail / 63 skip。暗黙の Object.prototype 継承 (`lookup_proto`) / Reflect.set receiver / OrdinarySetPrototypeOf SameValue / Reflect 引数 TypeError / ToPropertyKey / Object.assign ToObject を修正。`tests/object_t262_semantics.rs` (9 tests) と分類レポートを追加。

- 2026/11/30/(utc+9)/10/22/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect 最終検証完了。低メモリランナー同条件で Object 1567→1989 pass (1760→1338 fail、+422)、Reflect 41→68 pass (49→22 fail、+27)、skip 不変。暗黙の Object.prototype 継承 (`lookup_proto`) が最大レバレッジ (旧 Object 失敗の 684 件が `undefined is not a function`)。Reflect.set receiver / setPrototypeOf SameValue / 引数 TypeError / ToPropertyKey / Object.assign ToObject / Object.prototype の [[Prototype]]=null を修正。`tests/object_t262_semantics.rs` 9 件追加、focused Rust 99 passed / 0 failed。未修正ブロッカー: Proxy trap 例外の `false` 化とハーネス assert.throws の Test262Error 判定。詳細: dev/bang-runtime/docs/object-reflect-t262-crash31-01.md。push せず。
- 2026/11/30/(utc+9)/11/17/19: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect conformance を serial merge。crash30-02 base/identity を含み、追記4 file conflict は両側保持。Date 修正との併存を確認、統合 Object/Reflect 検証は後続。
- 2026/11/30/(utc+9)/11/18/15: [amane](agents/list/amane.md)(v1) crash31-08 Collection (+273 pass) と crash31-12 Number/Math (+87 pass) の最終検証を記録。focused 9/9・23/23、full は各 branch baseline 失敗のみ。
- 2026/11/30/(utc+9)/11/18/41: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass/SAB view tracking が完了 (933e5161)。focused 8/8、lib 424/424、full は branch baseline Date 8失敗のみ。
- 2026/11/30/(utc+9)/11/18/54: [amane](agents/list/amane.md)(v1) crash31-01 を統合 (069aeec0)。Object/Reflect/descriptor focused suites を検証予定。crash31-08/12/18 の最終結果も記録。
- 2026/11/30/(utc+9)/11/19/59: [amane](agents/list/amane.md)(v1) merge01 の統合 Object/Reflect/descriptor suites が78/78で完了。crash31-10 Proxy/Reflect diff を reviewし、reflect_set/trap callability は採用、Reflect target 検査は01の Object 要求を保持する統合手順を記録。
- 2026/11/30/(utc+9)/07/26/01: [crash31-15](agents/list/crash31-15.md)(v1) Starail runtime ES2022 iterator protocol 残課題修正 (branch crash31/15-iterator-protocol、起点 fa1d97c3)。vm.rs に GetMethod / GetIterator / IteratorStep / IteratorClose の共通 helper を追加し、for-of・分割代入・yield*・async next を接続。next()/return() 結果の Object 検証、done の ToBoolean 解釈、呼出不可メソッドの catchable TypeError、空配列パターンの IteratorClose を実装。tests/iterator_conformance.rs に6件回帰追加 (17/17 green)。ES2025 Iterator helpers は未変更。詳細は dev/bang-runtime/docs/iterator-protocol-residual.md。
- 2026/11/30/(utc+9)/07/26/31: [crash31-15](agents/list/crash31-15.md)(v1) commit fb55074f (crash31/15-iterator-protocol): ES2022 iterator protocol residual fix recorded.
- 2026/11/30/(utc+9)/11/20/30: [amane](agents/list/amane.md)(v1) crash31-15 iterator protocol を serial merge。追記4 file conflict は両側保持、GetIterator/IteratorClose と Date/Object 変更の併存を確認。統合 iterator suite は後続。
- 2026/11/30/(utc+9)/11/20/59: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance が完了 (91750552)。targeted 43/43、Test262 +42 pass/-42 fail、残存は主に ES2022 対象外。
- 2026/11/30/(utc+9)/11/21/10: [amane](agents/list/amane.md)(v1) crash31-15 を統合 (9d30c4b7)。iterator/related 7 suites を検証予定。crash31-03 TypedArray/DataView 最終結果も記録。
- 2026/11/30/(utc+9)/11/21/39: [amane](agents/list/amane.md)(v1) crash31-03/18 の TypedArrayFrom/Of overlap を review。03->18の順で統合し、subclass construction と03の coercion/species 修正を併合する方針を記録。
- 2026/11/30/(utc+9)/11/22/17: [amane](agents/list/amane.md)(v1) merge15 の iterator/related 7 suites が86/86で完了。Date/Object/Reflect との回帰なし、crash31-19 Atomics 統合へ進む。
- 2026/11/30/(utc+9)/06/56/57: [crash31-19](agents/list/crash31-19.md)(v1) Atomics 系ドキュメントを `atomics-deviations.md` に統合 (正本)。`atomics-wait-semantics.md` を superseded とし `atomics-full.md` に正本参照を追記。許容逸脱 A/B/C/D/E/F/I の回帰テスト7件を追加 (ランタイム意味論変更なし)。検証は cargo slot 混雑のため再キュー中。
- 2026/11/30/(utc+9)/07/24/55: [crash31-19](agents/list/crash31-19.md)(v1) commit `87481025` の検証結果: focused `deviation_*` 7/7 pass、full lib 431 passed / 0 failed (cargo slot 経由、専用 target `/mnt/e/starail-target-crash31-19-atomics-deviation`)。新規 warning なし。
- 2026/11/30/(utc+9)/11/22/46: [amane](agents/list/amane.md)(v1) crash31-19 Atomics deviation manifest/tests を serial merge。runtime behavior 変更なし、追記4 file conflict は両側保持。統合 lib/focused 検証は後続。
- 2026/11/30/(utc+9)/11/23/15: [amane](agents/list/amane.md)(v1) crash31-19 を統合 (bca1e601)。full lib test をキューし、Atomics deviation と既存 merge の unit 回帰を確認予定。
- 2026/11/30/(utc+9)/11/24/10: [amane](agents/list/amane.md)(v1) merge19 の full lib が432/432で完了。remaining merge-tree を予測し、Proxy10/BigInt11/fallback07/TypedArray03 の runtime conflict を記録。
- 2026/11/30/(utc+9)/04/55/33: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03 専用記憶を作成し、proxy-remaining-conformance マージ検証の初期ログを記録
﻿# CHANGELOG
## 2026/11/30/(utc+9)/03/40/00 [kagetsu](agents/list/kagetsu.md) - proxy-remaining-conformance
- `src/vm.rs`: Proxy の IsCallable を target に依存 (再帰)、`typeof` 判定を `type_name` に統一、call/construct で非 callable target を明示 TypeError 化。
- `src/vm.rs`: getOwnPropertyDescriptor trap で ToPropertyDescriptor の get/set callable 検証を追加。`instanceof` を Proxy の [[GetPrototypeOf]] / [[Get]] 経由にし revocation で catch 可能な TypeError。
- `tests/proxy_remaining_conformance.rs` 新規追加 (7 tests)。`proxy_conformance` と合わせ 14/14 pass。既存失敗 13 件は起点 a3720572 と同一 (新規回帰なし)。
- `dev/bang-runtime/docs/proxy-remaining-conformance.md` 引継ぎメモ追加。起点 integration-round2 @ a3720572、branch proxy-remaining-conformance。push なし。
- commit `041afd1f`: 9 files changed, 324 insertions(+), 40 deletions(-). branch proxy-remaining-conformance (no push).
- 2026/11/30/(utc+9)/06/13/11: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03: proxy-remaining-conformance を merge-preview 統合。4件のログ conflict を追記型で解消し、両 descriptor check (既存 invalid descriptor + source accessor callable) を保持。対象テストは proxy 14/14・descriptor 24/24・object 36/37 (1件は起点既知失敗)、full cargo も slot で検証
- 2026/11/30/(utc+9)/06/46/01: [crash31-10](agents/list/crash31-10.md)(v1) crash31-10: Test262 Proxy/Reflect ES2022 fixes. vm.rs: Reflect.set receiver (ES2022 9.1.9) via new Vm::reflect_set, set_prototype_of SameValue(V,current)->true, Proxy non-callable trap -> TypeError, Reflect.get/has/deleteProperty RequireObjectCoercible. New tests/proxy_reflect_es2022.rs (5 tests) + handoff doc. Build/test queued on shared cargo slot (not yet verified). base eb11825f, branch crash31/10-proxy-reflect-t262, no push.- 2026/11/30/(utc+9)/06/49/10: [crash31-10](agents/list/crash31-10.md)(v1) follow-up: Reflect.set step 4.d falls through to 9.1.9 step 5 receiver descriptor checks (accessor / non-writable receiver returns false). commit 6899d8fc; build/test still queued on shared slot.
- 2026/11/30/(utc+9)/07/55/00: [crash31-10](agents/list/crash31-10.md)(v1) Test262 Proxy/Reflect run recorded (reports/crash31-10): Proxy 213 pass / 74 fail / 24 skip, Reflect 36 pass / 54 fail / 63 skip. 22 Proxy + 17 Reflect prior FAIL cases resolved; fix test helper Rc borrow; retry verification via slot.
- 2026/11/30/(utc+9)/08/10/00: [crash31-10](agents/list/crash31-10.md)(v1) verification complete via shared slot: run_file build OK; proxy_reflect_es2022 5/5, proxy_conformance 7/7, proxy_remaining_conformance 7/7, object_reflect_conformance 19/20 (one pre-existing entries failure). Final handoff doc updated. no push.
- 2026/11/30/(utc+9)/11/27/12: [amane](agents/list/amane.md)(v1) crash31-10 Proxy/Reflect follow-up を serial merge。Object01 target 検査と Proxy10 reflect_set/trap callability を併合、未参照 reflect_set_value を削除。統合 suites は後続。
- 2026/11/30/(utc+9)/11/27/50: [amane](agents/list/amane.md)(v1) crash31-10 を統合 (310cb1b0)。Proxy/Reflect/Object 7 suites を検証予定。reflect_set と Object01 target 検査を併合。
- 2026/11/30/(utc+9)/11/29/19: [amane](agents/list/amane.md)(v1) merge10 の Proxy/Reflect/Object suites が80/80で完了。crash31-11 BigInt diff を reviewし、Object01 wrapper side table を優先、Function global 重複回避のため crash30/11 を先行統合する方針。
- 2026/11/30/(utc+9)/06/35/41: [crash30-11](agents/list/crash30-11.md)(v1) crash30 task 11: global Function / Function.prototype / 組込み関数の own name-length ディスクリプタ / builtin prototype 公開の基盤を実装。新規テスト7件 (7/7 green)。`cargo test -j 1 --no-fail-fast` は 917 passed / 13 failed (既存 baseline と一致、回帰なし)。
- 2026/11/30/(utc+9)/11/30/46: [amane](agents/list/amane.md)(v1) crash30-11 Function global/prototype を serial merge。Proxy/Function prototype-chain arm を併合、BigInt11 の minimal Function 重複を回避。統合 function suite は後続。
- 2026/11/30/(utc+9)/11/31/24: [amane](agents/list/amane.md)(v1) crash30-11 を統合 (724a9b87)。Function/builtin/Object/Proxy 5 suites を検証予定。BigInt11 の Function 重複を回避。
- 2026/11/30/(utc+9)/11/35/55: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance が完了 (f93f6ff8)。targeted 97/97、Test262 module pass 50->485、残存218件を分類。
- 2026/11/30/(utc+9)/11/38/28: [amane](agents/list/amane.md)(v1) Function11 統合失敗2件を修正し57/57で確認。Object.prototype tag を維持し Function.prototype builtin tag を先行返却、Builtin/Method own descriptor/ownKeys 経路を復旧。
- 2026/11/30/(utc+9)/03/28/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性作業開始 (branch bigint-conformance、起点 integration-round2 @ a3720572)。以降この名で記録する。
- 2026/11/30/(utc+9)/03/45/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性完成 (branch bigint-conformance、起点 integration-round2 @ a3720572)。厳格 StringToBigInt / ToBigInt(ToPrimitive) / BigInt の符号・ゼロ規則 / `**` べき乗と負指数 RangeError / BigInt↔Number 正確比較 / asIntN/asUintN ToIndex と巨大 bits 対応 / BigInt.prototype.toString・valueOf・toLocaleString と descriptor 公開 / TypedArray・DataView 連携。tests/bigint_conformance.rs 19 件追加、cargo test lib 424 + integration 全件 green (5 ターゲットは起点と同一失敗で回帰なし)。低メモリ (CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 / -j 1)。詳細は dev/bang-runtime/docs/bigint-conformance.md。
- 2026/11/30/(utc+9)/03/46/00: [kuzunoha](agents/list/kuzunoha.md)(v1) commit f3e09ca9 (BigInt conformance 実装 + 19 tests + docs + identity/logs)。push なし。
- 2026/11/30/(utc+9)/11/41/07: [amane](agents/list/amane.md)(v1) crash31-11 BigInt conformance を serial merge。Object01 wrapper side table を主にし、BigInt coercion/@@toPrimitive を併合。minimal Function を削除し BigInt prototype を full Function へ接続。
- 2026/11/30/(utc+9)/11/42/07: [amane](agents/list/amane.md)(v1) crash31-11 を統合 (6fcb770a)。BigInt/Function/Object/TypedArray 8 suites を検証予定。wrapper side table と full Function を併合。
- 2026/11/30/(utc+9)/11/46/18: [amane](agents/list/amane.md)(v1) BigInt11 ObjectCtor の余分な brace を削除。再検証は109 pass / 1 known baseline fail、新規回帰なし。typed_array_static_from_and_of は crash31-03 で解消予定。
- 2026/11/30/(utc+9)/04/59/10: [crash30-06(v1)] identity registered and dedicated memory prepared (commit d13e934c)
## 2026/11/30/(utc+9)/03/52/33 [kozue](agents/list/kozue.md) - array-conformance-remaining
- Starail runtime: `Array.from` / `Array.fromAsync` (async iterator + async mapfn + Promise reaction ステートマシン) を追加。
- Starail runtime: species を真の `Symbol.species` 優先へ改善、array-like 汎用 length 強制、live hole/iteration セマンティクス、sort/copyWithin/fill/reverse の端数処理を改善。
- `tests/array_conformance_remaining.rs` (8 tests) と `agents/docs/array-conformance-remaining.md` を追加。
- 検証: array_conformance 9/9 + array_conformance_remaining 8/8。全 suite の既存 5 目標失敗は起点と同一。
- commit hash は `git log` の最新エントリを参照 (通常どおり追記専用)。
- 2026/11/30/(utc+9)/05/13/16: [crash30-06(v1)] merge-preview array-conformance-remaining: resolved vm.rs species conflict (genuine Symbol.species + string-key fallback + constructor guard preserved) and append-only log conflicts (full HEAD history + kozue unique sections, LF restored)
- 2026/11/30/(utc+9)/05/26/52: [crash30-06(v1)] array_conformance_remaining targeted test 8/8 pass via crash30 build slot; species + constructor guard resolution verified (commit af25b5fe)
- 2026/11/30/(utc+9)/05/46/32: [crash30-06(v1)] verification via crash30 build slot: array_conformance 9/9 + array_conformance_remaining 8/8 pass; full cargo --no-fail-fast 13 failures exactly matching canonical baseline (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1), no new regressions
- 2026/11/30/(utc+9)/08/10/00: [crash31-02(v1)] setup + Test262 Array runner: crash31-02 identity/memory, test262-array.sh (Array + ArrayIteratorPrototype, ES2023+ toSorted/toReversed/toSpliced/with excluded via T262_EXCLUDE), common runner opt-in exclude support, baseline report 1396 pass / 1336 fail / 378 skip, failure classification doc (150 areas / root-cause triage).
- 2026/11/30/(utc+9)/09/10/00: [crash31-02(v1)] ES2022 Array semantics: ArraySetLength via arr.length assignment (ToUint32/ToLength + RangeError; growth uses holes), Array.of builtin, includes/find/findLast/findLastIndex visit holes via Get, ArraySpeciesCreate propagates Get errors and falls back to intrinsic %Array% instead of a shadowable global. New tests/array_t262_regressions.rs (5 tests). Test262 Array 1396/1336/378 -> 1426/1306/378 (+30 net, 31 fixed / 1 exposed). Array suites 9/9 + 8/8 + 5/5 pass via crash30 cargo slot with unique target. Commits 55833433, de89a32a.
- 2026/11/30/(utc+9)/09/40/00: [crash31-02(v1)] full cargo test -j 1 --no-fail-fast via crash30 slot: lib 424/424 green; only the 5 canonical baseline targets still fail (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1 = 13), no new regressions. Corrected outdated lib expectation (findLastIndex on a hole now 1 per ES2022). Final commit (logs + expectation) recorded by git log.
- 2026/11/30/(utc+9)/11/47/10: [amane](agents/list/amane.md)(v1) crash31-02 Array conformance を serial merge。Array.of/length/species/hole を統合、追記4 file conflict は両側保持。統合 Array/Object suites は後続。
- 2026/11/30/(utc+9)/11/47/54: [amane](agents/list/amane.md)(v1) crash31-02 を統合 (5b18f142)。Array/Object/Iterator 6 suites を検証予定。
- 2026/11/30/(utc+9)/11/49/19: [amane](agents/list/amane.md)(v1) Array02 の統合6 suites が78/78で完了。BigInt/Function/Object/Iterator との回帰なし、strict04 統合へ進む。
- 2026/11/30/(utc+9)/04/58/50: [crash30-10](agents/list/crash30-10.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。

## 2026/11/30/(utc+9)/02/40/00 [mizuho](agents/list/mizuho.md) - strict/eval/with worktree init

- 新規 worktree \strict-eval-with\ (base 2cdf30ab)。strict/eval/with 信義完善への準備。


## 2026/11/30/(utc+9)/03/20/00 [mizuho](agents/list/mizuho.md) - strict/eval/with semantics

- src/ast.rs / src/parser.rs: Stmt::With 追加、oxc WithStatement 変換。
- src/compiler.rs: with の early error (strict) と WithEnter/WithLeave 生成、delete <識別子> の strict early error、strict 継承 (compile_with_strict / compile_function_body)。
- src/vm.rs: オブジェクト環境レコード (with_obj) による Load/Store/Delete 解決、strict rguments.callee poison-pill、直接/間接 eval の strict 継承・非文字列 Identity・捕捉可能 SyntaxError。
- 	ests/strict_eval_with.rs 追加 (23 tests, 23 green)。docs/strict-eval-with.md 追加。
- 2026/11/30/(utc+9)/04/21/44: [shizuru](agents/list/shizuru.md)(v1) identity 訂正 (mizuho -> shizuru)。strict/eval/with conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/05/00/53: [crash30-10](agents/list/crash30-10.md)(v1) merge-preview `strict-eval-with` (shizuru / 7c7c98f2) onto `f986fe23`: resolve append-only log conflicts by keeping current base and appending theirs-only sections (Symbol/Iterator/Object.create/Generator retained); add `tests/strict_eval_with.rs`.
- 2026/11/30/(utc+9)/05/41/01: [crash30-10](agents/list/crash30-10.md)(v1) full cargo (slot, unique target): 933 passed / 13 failed — 13 failures are the known canonical baseline (date x8, gc_stress x1, object_reflect_conformance x1, test262_harness x2, typedarray_conformance x1); strict_eval_with 23/23 green, no regressions from merge.
- 2026/11/30/(utc+9)/06/41/00: [crash31-04](agents/list/crash31-04.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。
- 2026/11/30/(utc+9)/08/35/00: [crash31-04](agents/list/crash31-04.md)(v1) strict-language lane 実装: compiler.rs に strict early error validator (予約名/eval・arguments 束縛・重複仮引数、strict 継承)、with/eval 完了値、for-in/of per-iteration env の後始末を追加。tests/strict_language.rs (14 tests) と Test262 language 6 subsets の baseline/after レポート・分類を追加。pass 1465→1474 (+9)、新規 regression なし。
- 2026/11/30/(utc+9)/11/51/41: [amane](agents/list/amane.md)(v1) crash31-04 strict-language conformance を serial merge。Function/eval conflict を両側保持で解決し、strict early-error/completion を統合。統合 strict suites は後続。
- 2026/11/30/(utc+9)/11/52/37: [amane](agents/list/amane.md)(v1) crash31-04 を統合 (703ce251)。strict/eval/Function/Iterator 5 suites を検証予定。
- 2026/11/30/(utc+9)/11/53/49: [amane](agents/list/amane.md)(v1) strict04 の統合5 suites が69/69で完了。Function/eval/Iterator との回帰なし、fallback07 統合へ進む。
- 2026/11/30/(utc+9)/05/02/00: [crash30-12](agents/list/crash30-12.md)(v1) crash30 task 12 (object-prototype-fallback) 着手。base f986fe23。
- 2026/11/30/(utc+9)/06/30/03: [crash30-12](agents/list/crash30-12.md)(v1) Object literal の既定 Object.prototype フォールバックと null-prototype 境界を修正。組み込み関数値 (Builtin/Method) が Function/Object prototype へ到達するよう補完。focused test 9件追加。cargo test --no-fail-fast = 919 passed / 13 failed (13件は既知 baseline、新規回帰なし)。
- commit 01b11b7d: crash30-12 object-prototype-fallback (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/06/40/00: [crash31-07](agents/list/crash31-07.md)(v1) crash31 task 07 (object-fallback-t262) 着手。base crash30/12 @ 01b11b7d。
- commit a0fa2388: crash31-07 builtin function own-property fallback + Test262 Object/Function subset (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/11/55/55: [amane](agents/list/amane.md)(v1) crash31-07 builtin own-property fallback を serial merge。wrapper/builtin own side table を併存、effective_proto/builtin_function_member を統合。統合 Object/Function suites は後続。
- 2026/11/30/(utc+9)/11/56/32: [amane](agents/list/amane.md)(v1) crash31-07 を統合 (573c2a22)。Object/Function/builtin 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/12/58: [amane](agents/list/amane.md)(v1) fallback07 の Builtin/Method Function surface を修正。user own property 限定早期 return、name/length/constructor、Object.prototype Method 束縛、既存 Method arm の fallback 委譲を復元し、Object.create.length 期待をES2022の2へ修正。6 suites 83/83で確認。
- 2026/11/30/(utc+9)/04/54/21: [crash30-05](agents/list/crash30-05.md)(v1) crash30 task 05 セッション初期セットアップ。identity/専用記憶/agentslist/cmdlog を追記 (既存の途中変更は保持)。

## 2026/11/30/(utc+9)/03/55/00 [yayoi](agents/list/yayoi.md)(v1) - number-math-conformance

- `gc.rs`: ES2022 の Math 全関数 / Number 静的・prototype メソッドの Builtin 追加、`name()` / `is_proto_method()` 更新。
- `vm.rs`: ToNumber 文字列解釈 (`Infinity` / `0x` 等) 改善と完全 ToNumber (`to_number_full`)、Math 全関数 (丸め / ±0 / NaN / Infinity / pow / hypot / imul / clz32 / fround / random 等)、Number 定数・静的メソッド・prototype メソッド (toString(radix)/toFixed/toExponential/toPrecision/valueOf)、ディスクリプタ公開、`new Number()` ラッパー、`Math[Symbol.toStringTag]`。
- `tests/number_math_conformance.rs` 新規追加 (13 tests、全 green)。全体回帰はベース既存の失敗のみ (date / gc_stress / object_reflect / test262_harness / typedarray)。
- 2026/11/30/(utc+9)/05/20/36: [crash30-05](agents/list/crash30-05.md)(v1) number-math merge の対象テスト 13/13 green を記録。全体 cargo (--no-fail-fast) を slot 経由で実行中。
- 2026/11/30/(utc+9)/05/25/17: [crash30-05](agents/list/crash30-05.md)(v1) number-math-conformance merge preview 完了。BigInt/Number ヘルパー併存を確認、4つの append-only ログ競合を両側保持で解消。対象 13/13 green、全体 923 passed / 13 failed (既存ベースラインと同一、新規失敗なし)。commit bea04c4f / 2a9ac5b6。

## 2026/11/30/(utc+9)/07/22/00 [crash31-12](agents/list/crash31-12.md)(v1) - Number/Math Test262

- Add `dev/bang-runtime/scripts/test262-number-math.sh` and
  `reports/test262-number-math.md` baseline: 398 pass / 214 fail / 55 skip on
  `built-ins/Number` + `built-ins/Math` (corpus 4e4505c3).
- `gc.rs`: add `GlobalIsFinite` / `GlobalIsNaN` builtins for the ES2022 global
  numeric helpers; `name` / `operation` mappings updated.
- `vm.rs`: synthesise own `name` / `length` descriptors for builtin functions
  (`builtin_length` table), fix non-configurable `delete`, initialise
  `Number.prototype.[[NumberData]]` to +0, bind global `parseInt` / `parseFloat`
  / `isFinite` / `isNaN`, fix `Number.MIN_VALUE` (2^-1074), `Number("+0x..")`,
  `Math.pow(±1, ±∞)`, `Math.round` edge cases, all-argument coercion in
  `Math.min` / `Math.max`, and exact significant-digit rounding plus argument
  validation in `toExponential` / `toPrecision`.
- `tests/number_math_conformance.rs`: add 8 Test262-derived regression tests.
- `reports/test262-number-math-classification.md`: baseline failure classes and
  out-of-scope ES2023+/runner-gap classification.

## 2026/11/30/(utc+9)/10/50/00 [crash31-12](agents/list/crash31-12.md)(v1) - verification

- Focused `number_math_conformance` 23/23 green (10 new tests).
- Test262 Number/Math final: 485 pass / 127 fail / 55 skip (baseline 398/214/55;
  +87 pass, -87 fail).
- Full cargo suite: 933 pass / 13 fail / 44 targets; 13 failures match base
  canonical set; no regressions.
- 2026/11/30/(utc+9)/12/16/00: [amane](agents/list/amane.md)(v1) crash31-12 Number/Math conformance を serial merge。BigInt/Number prototype/primitive を併合し、Builtin arity を Number/Math 補正+既存 fallback で統一。統合 suites は後続。
- 2026/11/30/(utc+9)/12/16/37: [amane](agents/list/amane.md)(v1) crash31-12 を統合 (1decc2d5)。Number/Math/Function/BigInt/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/24/44: [amane](agents/list/amane.md)(v1) Number12 の Builtin/Method descriptor name を function_name() へ統一し、null-prototype hasOwnProperty fallback と Builtin user property delete を修正。Function Promise 誤表示と fallback 3件を解消、5 suites 74/74で確認。

## 2026/11/30/(utc+9)/06/17/36 [crash30-16](agents/list/crash30-16.md) - crash30/16-string-utf16 (base f986fe23)

- String UTF-16 residual: String.prototype charAt/charCodeAt/codePointAt now coerce receiver via RequireObjectCoercible+ToString (custom toString respected) and position via ToNumber/ToIntegerOrInfinity (Symbol/BigInt TypeError, arrays/objects ToPrimitive); lone-surrogate code-unit paths preserved; fromCharCode/fromCodePoint argument coercion aligned. No ES2024 isWellFormed/toWellFormed.
- Builtin name/length: added Builtin::arity(); Value::Builtin/Value::Method expose name/length as non-writable, non-enumerable, configurable own data properties (incl. bound methods and Object.getOwnPropertyNames); Object.getOwnPropertyDescriptor routes these values through builtin_own_data.
- Tests: dev/bang-runtime/crates/starail-engine/tests/string_utf16_residual.rs (8 tests) all green. Full cargo test -j 1 --no-fail-fast: 13 failures in the same 5 baseline targets (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1) - no new regressions.
- Docs: dev/bang-runtime/docs/string-utf16-residual.md. All cargo via crash30 slot script with unique target /mnt/e/starail-target-crash30-16-string-utf16. No push.
- [2026/11/30/(utc+9)/06/18/04] commit 9a3f97f6 (crash30/16-string-utf16): crash30-16 String UTF-16 coercion / builtin name-length descriptors + 8 focused tests + identity/logs.

## 2026/11/30/(utc+9)/06/56/50 [crash31-06](agents/list/crash31-06.md) - session setup

- Registered identity crash31-06 (v1), self-intro `agents/list/crash31-06.md`, dedicated memory `.agents/memory/crash31-06.md`, append-only logs. Branch `crash31/06-string-t262` @ base `9a179c62`. Unique target `/mnt/e/starail-target-crash31-06-string-t262`; all cargo via crash30 slot. ES2024 isWellFormed/toWellFormed out of scope. No push.

## 2026/11/30/(utc+9)/07/17/05 [crash31-06](agents/list/crash31-06.md) - String ES2022 implementation (verification pending)

- String Test262 baseline captured with base-commit `run_file`: 521 pass / 619 fail / 83 skip. Failure classification recorded in `dev/bang-runtime/docs/string-t262.md`.
- Engine: String.prototype receiver coercion (RequireObjectCoercible + ToString, Symbol TypeError), UTF-16 code-unit semantics for at/startsWith/endsWith/pad*/repeat/trim*/split, ToIntegerOrInfinity/Symbol-safe numeric args, ToUint32 split limit, ES2022 builtin `length` values (fromCharCode 1, padStart/padEnd 1). ES2024 isWellFormed/toWellFormed untouched.
- Tests: new `tests/string_t262_semantics.rs` (7 tests); updated arity expectation in `tests/string_utf16_residual.rs`. Verification still queued on the crash30 cargo slot.

## 2026/11/30/(utc+9)/07/21/07 [crash31-06](agents/list/crash31-06.md) - split limit=0 guard

- `String.prototype.split` no longer injects a `[""]` element when the computed limit is 0 (ES2022 `lim = ToUint32(limit)`). Verification pending.

## 2026/11/30/(utc+9)/08/52/33 [crash31-06](agents/list/crash31-06.md) - argument ToString coercion + test expectation fixes

- `to_string_arg_units` now routes object arguments through ToPrimitive(hint string), so custom `toString` is honoured for String method arguments (spec ToString).
- Regression test rewritten to use `String.prototype.<m>.call(obj, ...)`; corrected endsWith endPosition and split-limit expectations. Full suite confirmed the 13 pre-existing baseline failures only (no new engine regressions).

## 2026/11/30/(utc+9)/09/32/50 [crash31-06](agents/list/crash31-06.md) - String.prototype at/concat call dispatch

- Added `StrAt` and `StrConcat` to `Builtin::is_proto_method()` so `String.prototype.at.call(s, i)` / `concat.call(s, ...)` route through `invoke_method` with an explicit receiver instead of falling through to `call_builtin` (which returned `undefined`).

## 2026/11/30/(utc+9)/10/22/37 [crash31-06](agents/list/crash31-06.md) - final verification

- Test262 String (final): 706 pass / 434 fail / 83 skip vs baseline 521 / 619 / 83 => +185 pass, -185 fail. Engine changes: receiver ToString coercion, UTF-16 code units, ToIntegerOrInfinity/ToUint32 argument coercion, ES2022 length descriptors, StrAt/StrConcat prototype-method dispatch. ES2024 isWellFormed/toWellFormed untouched.
- Full Rust suite: only the 13 pre-existing baseline failures remain (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1).
- 2026/11/30/(utc+9)/12/27/14: [amane](agents/list/amane.md)(v1) crash31-06 String conformance を serial merge。numeric helper と UTF-16/coercion helper を併合し、Builtin/Method surface を保持。統合 String suites は後続。
- 2026/11/30/(utc+9)/12/27/53: [amane](agents/list/amane.md)(v1) crash31-06 を統合 (214217f8)。String/Number/Function/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/36/57: [amane](agents/list/amane.md)(v1) String06 primitive_method brace と重複 Builtin/Method arm を修正し、padStart/padEnd を function_length の1引数リストへ追加。trim.length 期待をES2022の1へ修正し、5 suites 59/59で確認。
- 2026/11/30/(utc+9)/04/59/00: [crash30-08](agents/list/crash30-08.md)(v1) セッション初期セットアップ。既存の部分 identity を保持したまま登録、専用記憶を作成、merge-preview 対象と制約を記録。

- 2026/11/30/(utc+9)/03/49/07: [kagetsu](agents/list/kagetsu.md) Starail runtime ES2022 async/await 残意味論実装 (branch async-await-remaining、起点 integration-round2 @ a3720572)。thenable assimilation in await、executor 例外の Promise reject 化 (外側 try への漏洩防止)、ネスト await、async function の非 constructible 化、Promise サブクラス species / `this` 対応を実装。tests/async_await_remaining.rs 20 件 green、424 unit ほか integration 全件 (既知失敗 12 件は起点と同一)。詳細は dev/bang-runtime/docs/async-await-remaining.md。
- 2026/11/30/(utc+9)/04/21/44: [sazanka](agents/list/sazanka.md)(v1) identity 訂正 (kagetsu -> sazanka)。async/await remaining conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/06/30/00: [crash30-08](agents/list/crash30-08.md)(v1) async-await-remaining の merge-preview を検証。対象テスト84件 + unit 424 件 green、全スイートは既知13件のみ失敗 (回帰なし)。

- 2026/11/30/(utc+9)/06/42/03: [crash31-05](agents/list/crash31-05.md)(v1) セッション初期セットアップ。identity 登録・専用記憶作成・Test262 Promise ベースライン (14 pass / 142 fail / 576 skip) と ES2022 失敗分類着手を記録。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) Test262 Promise/async ES2022 適合改善。capability (this/NewPromiseCapability)、combinator の直接 Invoke、thenable thenAction 保持、Promise メソッド独自プロパティ優先、builtin arity を修正。回帰 11 件追加。Test262 Promise 56->68 pass (同一ハーネス)、既知失敗以外の回帰なし。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) 数値訂正: Test262 Promise は同一ハーネス baseline 56/208/468 -> 77/187/468 (+21 pass / -21 fail、FAIL->PASS 21 件、回帰 0)。
- 2026/11/30/(utc+9)/12/39/31: [amane](agents/list/amane.md)(v1) crash31-05 Promise conformance を serial merge。Builtin/Method property を統合 helper へ統一し、Promise capability/combinator/thenable を併合。統合 Promise suites は後続。
- 2026/11/30/(utc+9)/12/40/09: [amane](agents/list/amane.md)(v1) crash31-05 を統合 (2271788b)。Promise/async/Function 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/44/53: [amane](agents/list/amane.md)(v1) Promise05 の内部 Promise arity を builtin_length へ統合。executor/combinator element の length 0 を修正し、6 suites 72/72で確認。
- 2026/11/30/(utc+9)/06/32/42: [crash30-13](agents/list/crash30-13.md)(v1) Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry の prototype メソッドを own 非列挙データプロパティとして公開。WeakRef/Finalization builtin を is_proto_method に追加し .call/.apply を対応。フォーカス14件 + 回帰444件通过 (date.rs 8件は事前失敗)。

- [2026/11/30/(utc+9)/07:24/00] [crash31-08](agents/list/crash31-08.md) collection Test262 baseline (244/533/112) + ES2022 fixes (descriptors/iterator/weak) + 10 regressions (build pending)

- [2026/11/30/(utc+9)/10/25/00] [crash31-08](agents/list/crash31-08.md) collection Test262 final 517/372/0 (+273/-161/-112); ES2022 descriptors/iterator/weak semantics + 10 regressions + isConstructor harness + runner fix (no push)
- 2026/11/30/(utc+9)/12/46/51: [amane](agents/list/amane.md)(v1) crash31-08 Collection conformance を serial merge。String/共通/Collection arity を f64 で統合し、統合 helper/descriptor/has_property を保持。統合 Collection suites は後続。
- 2026/11/30/(utc+9)/12/47/40: [amane](agents/list/amane.md)(v1) crash31-08 を統合 (baedfdee)。Collection/MapSet/builtin/Function/Promise と isConstructor を検証予定。
- 2026/11/30/(utc+9)/12/53/22: [amane](agents/list/amane.md)(v1) Collection08 arity brace と MapSet/WeakMapSet length を修正し、50/50 + is_constructor 1/1で確認。重複 Builtin/Method arm も除去。
- 2026/11/30/(utc+9)/04/58/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 parallel trial task 01: pending branch `modules-namespace-conformance` (f22b1bb5 / 84515421) を `crash30/01-modules-namespace` (base f986fe23) へ merge preview。共有 append-only ログ (agents-log / agentslist / cmdlog) のコンフリクトを両側保持で解消、vm.rs は自動マージで双方の変更 (star-export 順序入替 + @@toStringTag フラグ) を維持。低メモリ build slot 経由で modules_namespace_conformance 対象テストと全体 cargo を検証。詳細は本文ログ参照。
- 2026/11/30/(utc+9)/05/36/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 task 01 検証完了。低メモリ build slot (CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-01-modules-namespace) で `cargo test -j 1 --test modules_namespace_conformance` 14/14、`--test modules` 60/60、`--test dynamic_import` 13/13、全体 `cargo test -j 1 --no-fail-fast` は 924 passed / 13 failed / 5 binaries。失敗13件は親が記録した base 141fc537 の既存失敗 (date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 / typedarray_conformance 1) と完全一致し、親910件からの+14は本件の新規テスト14件。新規回帰なし。
- 2026/11/30/(utc+9)/06/41/30: [crash31-09](agents/list/crash31-09.md)(v1) identity setup on crash31/09-modules-t262 (base crash30/01-modules-namespace @ 163a00d0). No engine change.
- 2026/11/30/(utc+9)/07/16/00: [crash31-09](agents/list/crash31-09.md)(v1) WIP: Test262 module runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic fixes + regressions. Build/test pending on cargo slot.
- 2026/11/30/(utc+9)/10/26/00: [crash31-09](agents/list/crash31-09.md)(v1) Test262 module-code runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic/early-error fixes + regressions. Targeted 97 green; full suite 13 pre-existing failures unchanged; Test262 pass 50->485, skip 598->52. No push.
- 2026/11/30/(utc+9)/12/55/09: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance を serial merge。namespace exotic descriptor/define を追加し、Builtin/wrapper 経路を保持。統合 module suites は後続。
- 2026/11/30/(utc+9)/12/55/43: [amane](agents/list/amane.md)(v1) crash31-09 を統合 (5ee664ff)。module/namespace/strict 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/56/47: [amane](agents/list/amane.md)(v1) Modules09 の統合5 suites が111/111で完了。namespace/Builtin/wrapper の回帰なし、TypedArray03 統合へ進む。
- 2026/11/30/(utc+9)/04/59/30: [crash30-09](agents/list/crash30-09.md)(v1) initial setup: identity, dedicated memory, cmdlog/agentslist/changelog entries for crash30 ID 09.
- 2026/11/30/(utc+9)/03/54/00: [yukina](agents/list/yukina.md)(v1) ES2022 TypedArray/DataView 残り準拠 (branch `typedarray-remaining-conformance` from `integration-round2` @ `a3720572`): prototype accessor descriptors, integer-index exotic semantics, detached/resizable buffers, species for slice/subarray/map/filter/ArrayBuffer.slice, DataView offsets. Added `tests/typedarray_remaining.rs` (9 tests, all green). Details: `dev/bang-runtime/docs/typedarray-remaining-conformance.md`.
- 2026/11/30/(utc+9)/03/56/00: commit `3a8b0bed` (11 files, +805/-41) recorded for the above TypedArray/DataView conformance work.
- 2026/11/30/(utc+9)/05/01/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview of typedarray-remaining-conformance: code auto-merged clean, shared append-only logs conflicted and resolved by appending only unique incoming lines.
- 2026/11/30/(utc+9)/05/08/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview commit: typedarray-remaining-conformance auto-merged in vm.rs/gc.rs/tests/docs; append-only log conflicts resolved by keeping current-base lines and appending incoming unique lines. BigInt conversion path unchanged. Test verification in progress.
- 2026/11/30/(utc+9)/05/26/00: [crash30-09](agents/list/crash30-09.md)(v1) targeted verification of merge b107048c: 9+5+12+11+8 integration tests and 16 atomics unit tests all green; BigInt conversion regressions preserved.
- 2026/11/30/(utc+9)/05/41/00: [crash30-09](agents/list/crash30-09.md)(v1) full cargo verification: 919 passed / 12 failed in 4 documented pre-existing suites (date/gc_stress/object_reflect_conformance/test262_harness); no new regressions from typedarray merge.

## 2026/11/30/(utc+9)/06/52/00 [crash31-03](agents/list/crash31-03.md)

- Add ES2022 TypedArray residual fixes (ToIndex truncation, NewTarget prototype selection) + 6 Rust regressions; report doc. Verification pending.

## 2026/11/30/(utc+9)/11/00/00 [crash31-03](agents/list/crash31-03.md)

- Final verification: all 5 TypedArray suites green; Test262 TypedArray category 461 pass / 413 fail / 1853 skip (+42/-42 vs pre-fix). Report updated with ES2022 classification and blockers.
- 2026/11/30/(utc+9)/12/58/22: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance を serial merge。prototype-method 一覧を TypedArray/ArrayBuffer と Date/Intl 併存で統合。misslog 両側報告を保持。統合 suites は後続。
- 2026/11/30/(utc+9)/12/58/55: [amane](agents/list/amane.md)(v1) crash31-03 を統合 (236de7da)。TypedArray/DataView/Date/GC 7 suites を検証予定。
- 2026/11/30/(utc+9)/13/00/08: [amane](agents/list/amane.md)(v1) TypedArray03 の統合7 suites が70/70で完了。Date/GC/prototype dispatch の回帰なし、TypedArray18 統合へ進む。

## 2026/11/30/(utc+9)/07/20/00 [crash31-18](agents/list/crash31-18.md)

- TypedArray.from/of: subclass receiver を func_super / [[Prototype]] で解決し、`new C(len)` (TypedArrayCreate) で生成するように変更。
- growable SharedArrayBuffer: length 引数なしの view を length-tracking とし、grow 時に length/byteLength と Atomics 用 SharedView.elements を追従。grow の戻り値を undefined に修正。Float16 は対象外。
- 回帰テスト `tests/typedarray_subclass_residual.rs` (8 tests) と記録を追加。

## 2026/11/30/(utc+9)/09/15/00 [crash31-18](agents/list/crash31-18.md)

- fix: gc.rs `is_proto_method` に `TypedArrayFrom` / `TypedArrayOf` を追加し、receiver 付き経路へ流す (全 from/of 回帰テスト green)。
- focused `typedarray_subclass_residual` 8/8 PASS、full crate は従来の Date 8件のみ失敗。
- SAB grow の戻り値変更は既存 unit test との互換のため取り消し (view tracking は維持)。
- 2026/11/30/(utc+9)/13/02/09: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass を serial merge。track_length に統一し、subclass constructor と SAB grow view tracking を併合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/02/50: [amane](agents/list/amane.md)(v1) crash31-18 を統合 (ffd7743b)。subclass/TypedArray/Date/GC 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/04/03: [amane](agents/list/amane.md)(v1) TypedArray18 の統合6 suites が65/65で完了。subclass/SAB/Date/GC の回帰なし、Test262 manifest20 統合へ進む。
- [2026/11/30/(utc+9)/06/43/51] [crash31-20](agents/list/crash31-20.md)(v1) crash31 task 20 (t262-manifest-negative) started at base fa1d97c3; identity registered, scope = ES2022 manifest + negative validation, no engine semantics change.
- [2026/11/30/(utc+9)/06/50/00] [crash31-20](agents/list/crash31-20.md)(v1) ES2022 Test262 manifest module + generator binary + staged negative observation added; runner strict-negative validation is opt-in. No engine semantics change.
- [2026/11/30/(utc+9)/07/05/00] [crash31-20](agents/list/crash31-20.md)(v1) commit 7c30b02c: ES2022 Test262 manifest module / generator / negative observation / opt-in strict runner validation / report skeleton. cargo verification queued on shared slot; no push.
- [2026/11/30/(utc+9)/07/15/00] [crash31-20](agents/list/crash31-20.md)(v1) first unit run 14 pass / 2 fail (scope denylist gating, uncaught-error prefix); both fixed in test262_manifest.rs, re-test queued via slot. No engine semantics change.
- [2026/11/30/(utc+9)/07/48/00] [crash31-20](agents/list/crash31-20.md)(v1) WSL home read-only broke the shared zig cc wrapper (cache ReadOnlyFileSystem + clang bus error); re-test via same slot with system gcc on PATH. Environment issue only, no engine/source change.
- [2026/11/30/(utc+9)/07/55/00] [crash31-20](agents/list/crash31-20.md)(v1) verification green: 16/16 manifest+negative unit tests, examples build via slot with system gcc. Manifest generation from corpus 2a1ade3 in progress.
- [2026/11/30/(utc+9)/08/05/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: first manifest artifact had a double-comma JSON defect (stable hash but invalid JSON). Fixed with regression assertion; regenerating. Old hash 9fca3b41... superseded.
- [2026/11/30/(utc+9)/08/15/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: 22 module tests wrongly flagged unknown-phase because Test262 `resolution` phase was missing from the allowlist; added it with a unit test and regenerated manifest. Hash superseded again.
- [2026/11/30/(utc+9)/08/30/00] [crash31-20](agents/list/crash31-20.md)(v1) task complete: 17/17 tests green, frozen ES2022 manifest published (hash f2cf3112..., 47463 in-scope / 36535 runnable / 17560 skip reasons / 4278 negative / 0 invalid), report written. No engine semantics change, no push.
- [2026/11/30/(utc+9)/08/32/00] [crash31-20](agents/list/crash31-20.md)(v1) commits: 7c30b02c (manifest/negative module + generator + runner opt-in + identity), 3bc83e1a (frozen manifest hash f2cf3112 + 17/17 verification + report). No push.
- 2026/11/30/(utc+9)/13/05/27: [amane](agents/list/amane.md)(v1) crash31-20 Test262 manifest を serial merge。run_file module/negative usage を併存し、manifest generator/observation/strict validation を統合。engine semantics 変更なし。
- 2026/11/30/(utc+9)/13/06/05: [amane](agents/list/amane.md)(v1) crash31-20 を統合 (c3808f30)。manifest unit と t262_manifest/run_file build を検証予定。
- 2026/11/30/(utc+9)/13/07/11: [amane](agents/list/amane.md)(v1) manifest20 の unit 17/17 と examples build が完了。残り crash30 候補の洗い出しへ進む。
- 2026/11/30/(utc+9)/13/08/06: [amane](agents/list/amane.md)(v1) 残り crash30-07/15/18/21 と crash31-17 を audit。class-private->async-generator->RegExp->property split の順で統合し、GC split は最後に判断。
- 2026/11/30/(utc+9)/04/58/45: [crash30-07](agents/list/crash30-07.md)(v1) identity 設定 (自己紹介・agentslist・専用記憶) と merge preview 記録を追加。前回 MISSTEP の未 commit ログ差分を保持して commit する。
- 2026/11/30/(utc+9)/03/45/00: [kotori](agents/list/kotori.md)(v1) Starail runtime ES2022 class private elements (branch `class-private-elements` from `integration-round2` @ `a3720572`): `vm.rs` で public/private instance field を `InstanceFieldInit` の宣言順リストへ統合し、`#v = 7; f = this.#v;` を修正。`compiler.rs` で入れ子 class の private name 保持変数へ `DeclareVar` を追加し ReferenceError を修正。新規 `tests/class_private_elements.rs` (20 tests, all green) と `docs/class-private-elements.md`。full cargo test の失敗は起点と同一で新規回帰なし。`strict-eval-with` は未変更。
- 2026/11/30/(utc+9)/05/27/00: [crash30-07](agents/list/crash30-07.md)(v1) `class-private-elements` (e993ff0c) を f986fe23 へ 3-way merge。追記専用ログ 3 ファイルのみ conflict し ours+theirs 追記で解決、コード側は auto-merge clean。strict/generator 操作の焦点 tests 5 件を追加し `class_private_elements` 25/25、`function_class_conformance` 15/15、`generator_async_conformance` 8/8 green を確認。slot script + 専用 target を使用、push なし。
- 2026/11/30/(utc+9)/06/03/51: [crash30-07](agents/list/crash30-07.md)(v1) full `cargo test -j 1 --no-fail-fast` を slot 経由で完了。935 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。13 失敗は baseline と同一で新規回帰なし (baseline 910 + 新規 25 = 935)。
- 2026/11/30/(utc+9)/13/08/45: [amane](agents/list/amane.md)(v1) crash30-07 class-private を serial merge。strict/generator private scope を統合、追記4 file conflict は両側保持。統合 class suite は後続。
- 2026/11/30/(utc+9)/13/09/27: [amane](agents/list/amane.md)(v1) crash30-07 を統合 (ef1b39b7)。private/strict/generator/class 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/10/43: [amane](agents/list/amane.md)(v1) class-private07 の統合4 suites が62/62で完了。private/strict/generator/class の回帰なし、async-generator18 統合へ進む。
- 2026/11/30/(utc+9)/05/22/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `45bd234a` — async generator の yield 値 auto-await と yield* over async iterables を実装 (AwaitAsyncGen / LoadAsyncResult / MakeIter asyncIterator 優先)、テスト5件と設計メモを追加。検証は cargo slot 待ちで継続。
- 2026/11/30/(utc+9)/06/30/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `e893b80e` — AwaitAsyncGen を自己完結型へ改訂 (fulfilled は同期解決、pending のみ中断)、async iterator は ForeignIter で包まず保持、async generator の .throw() は pending_throw 注入方式へ。検証: cargo check 0 error、full cargo test で新規 5/5・lib 424/424・generator_async_conformance 8/8 pass、既知 13 failures のみ (新規回帰なし)。
- 2026/11/30/(utc+9)/13/12/24: [amane](agents/list/amane.md)(v1) crash30-18 async-generator を serial merge。async iterator 優先と iter_get_method 検査を併合し、auto-await/yield*/throw protocol を統合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/13/15: [amane](agents/list/amane.md)(v1) crash30-18 を統合 (a300ba86)。async-gen/generator/iterator/Promise 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/14/16: [amane](agents/list/amane.md)(v1) async-generator18 の統合4 suites が41/41で完了。iterator/Promise の回帰なし、RegExp15 統合へ進む。

## 2026/11/30/(utc+9)/06/42/46 [crash30-15](agents/list/crash30-15.md)

- feat(regexp): ES2022 residual conformance (dotAll code units, ctor return, descriptors, legacy exec Array)
- test(regexp): add 9 focused ES2022 residual regressions
- docs(regexp): record residual fixes and verification in dev/bang-runtime/docs/regexp-es2022-residual.md
- 2026/11/30/(utc+9)/13/15/38: [amane](agents/list/amane.md)(v1) crash30-15 RegExp residual を serial merge。RegExp flag getter/constructor と Number/TypedArray 経路を併合。統合 RegExp suites は後続。
- 2026/11/30/(utc+9)/13/16/32: [amane](agents/list/amane.md)(v1) crash30-15 を統合 (c311753d)。RegExp/String/Proxy 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/17/46: [amane](agents/list/amane.md)(v1) RegExp15 の統合6 suites が62/62で完了。property/GC structural splits は conflict リスクと ES2022 必要性から defer、統合 HEAD の full regression へ進む。
- 2026/11/30/(utc+9)/13/18/20: [amane](agents/list/amane.md)(v1) 統合 HEAD の full Cargo regression をキュー。branch-local 改善は統合結果と混同せず、fresh Test262 前に failure set を確定する。
- 2026/11/30/(utc+9)/13/43/11: [amane](agents/list/amane.md)(v1) 統合 full regression の6失敗を修正。Array.fromAsync GC root、Bound Method 期待、GC 閾値、SAB ToIndex 期待、harness Symbol/Test262Error を訂正し focused 4/4。full retry 予定。
- 2026/11/30/(utc+9)/13/43/52: [amane](agents/list/amane.md)(v1) full regression retry をキュー。harness 12件と full suite を d8852899 で再検証する。
- 2026/11/30/(utc+9)/13/49/41: [amane](agents/list/amane.md)(v1) 統合 full regression が0 failure (harness 12/12、lib 449/449、全 integrations green)。fresh Test262 core11+追加 categories をキュー。
- 2026/11/30/(utc+9)/14/26/38: [amane](agents/list/amane.md)(v1) fresh Test262 の継続状態を記録し、frozen policy と ES2022 evidence checklist の read-only audit を2体起動。ES2022 claim は保留。\n- 2026/11/30/(utc+9)/14/31/26: [amane](agents/list/amane.md)(v1) 一時 failure triage の Modules raw failure 過少集計を報告。runtime/fresh Test262/full regression への影響なし。修正は指示待ち。\n- 2026/11/30/(utc+9)/19/12/12: [amane](agents/list/amane.md)(v1) fresh Test262 全23カテゴリを公開。ES2022 in-scope evaluated union は9562 pass / 5682 fail / 2333 skip（54.40%、skip 13.27%、manifest coverage 37.03%）。full Cargo 0 failed。runner/strict-negative/coverage blocker により ES2022 は未達成。ES2022.md と監査文書を更新。\n
## 2026/12/01/(utc+9)/01/11/49 [amane-skip](agents/list/amane-skip.md)

- Finalized Test262 skip-harness v2 candidate artifacts (no engine semantics, no ES2022 claim).
- Generated/verified `dev/bang-runtime/test262-es2022-manifest-v2-candidate.json` (schema 2, policy starail-test262-prelude-v2-candidate, corpus 2a1ade303f72d3de80565c921d685222405c32ce, SHA-256 22FB86D48EE55BAB602B61D8DA4CFE9B527D4BF6946099707F999F1DEC32DB29).
- Counts: v1 frozen 47463/17560 skip/29903 runnable vs v2 candidate 47169/14533 skip/32636 runnable, excluded_fixtures 294; delta skip -3027, runnable +2733, entries -294.
- Docs/tests: updated `dev/bang-runtime/docs/test262-skip-v2.md`; `python tests/test262_skip_policy_test.py` PASS; `bash scripts/test262-common.test.sh` PASS.
- Focused cargo re-run via mandated slot was blocked by shared lock this session; prior recorded green remains lib 31/31, integration 20/20 (2026/12/01/(utc+9)/00/52/00). Blockers: strict assignment, detachArrayBuffer marker-only, UShr decimalToHexString, nativeFunctionMatcher source, async/module flags, Temporal/Intl/proposal helpers.
- 2026/12/01/(utc+9)/04/57/00: [amane](agents/list/amane.md)(v1) `es2022-skip-harness` を統合。\\n
# CHANGELOG

## Unreleased
- 2026/11/30/(utc+9)/20/58/00: [amane-classify](agents/list/amane-classify.md)(v1) Continued the read-only ES2022 classifier after user authorization; reconstructed all 5,682 deduplicated failures and refined feature/root-cause/disposition taxonomy. Output generation is paused after an append-only cmdlog timestamp typo was reported; historical log content is preserved.
- 2026/11/30/(utc+9)/20/40/00: [amane-classify](agents/list/amane-classify.md)(v1) ES2022 failure-classification session initialized in `es2022-fail-classify` @ `0116944e`; identity, dedicated memory, and append-only logs registered. A read-only inline Python inspection failed due PowerShell backtick quoting; no files or test results were affected, and work is paused pending user instruction.
- 2026/11/30/(utc+9)/10:12/00: [crash31-11](agents/list/crash31-11.md)(v1) Starail runtime BigInt ES2022 適合性改善 (branch `crash31/11-bigint-t262`、起点 `b0ed4905`)。StringToBigInt の空文字/非10進符号、ToBigInt と `BigInt()` の分離、`asIntN`/`asUintN` の ToIndex/ToBigInt、Object ラッパーと BigInt.prototype の unbox、Number(bigint)、BigInt の `++`/`--` (`Op::NumericOne`)、ToPrimitive の Object.prototype フォールバックと `@@toPrimitive` 検証、Function global を実装。Test262 BigInt を 23 pass/31 fail/23 skip → 46 pass/8 fail/23 skip に改善。`tests/bigint_t262.rs` 12件追加・`bigint_conformance.rs` 期待値訂正。cargo test bigint 9/9・conformance 20/20・t262 12/12 green、全体回帰は既知5ターゲットのみ。制約は `dev/bang-runtime/docs/bigint-t262-conformance.md`。
- 2026/11/30/(utc+9)/06/40/00: [crash31-11](agents/list/crash31-11.md)(v1) BigInt Test262 適合性セッション開始。worktree `crash31-11-bigint-t262` / branch `crash31/11-bigint-t262` / 起点 `b0ed4905`。identity・専用記憶・作業ログを初期化。
- 2026/11/30/(utc+9)/04/59/00: [crash30-04](agents/list/crash30-04.md)(v1) identity/memory/cmdlog 初期化を commit (98d6a570)。既存の identity/log 変更は保持。
- 2026/11/30/(utc+9)/05/15/00: [crash30-04](agents/list/crash30-04.md)(v1) bigint-conformance の merge-preview を commit (8c83bdbd、merge commit)。共有ログ4件の競合は両側保持で解消、vm.rs は BigInt/Number 両腕を検証して維持。bigint 9/9・bigint_conformance 19/19 green、全体回帰は canonical baseline と同一 (424 unit + 既知13件)。
- 2026/11/30/(utc+9)/04/48/30: [crash30-04](agents/list/crash30-04.md)(v1) `bigint-conformance` merge-preview セッションを開始。worktree `crash30-04-bigint` / branch `crash30/04-bigint` / 起点 `f986fe23`。identity・専用記憶・作業ログを初期化し、以降 BigInt と Number の両意味論を保持して統合確認を行う。
- 2026/11/30/(utc+9)/03/35/51: [tsukimori](agents/list/tsukimori.md)(v1) Starail runtime ES2022 module namespace conformance 拡張 (branch modules-namespace-conformance、起点 integration-round2 @ a3720572)。循環中に生成された namespace が `export *` の名前を取りこぼす不具合を修正 (`finalize_star_exports` を `refresh_namespace` より先に実行)、namespace の `Symbol.toStringTag` を spec 通り non-writable/non-enumerable/non-configurable に設定。新規 `tests/modules_namespace_conformance.rs` 14 件 (namespace exotic object / live bindings / export * / 曖昧解決 / default / cyclic TDZ / dynamic import / TLA+Promise) 追加、14/14 green、lib 424/424 green (低メモリ CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/modules-namespace-conformance.md。
- 2026/11/30/(utc+9)/02/55/00: [kirin](agents/list/kirin.md)(v1) Starail runtime builtin prototype 公開 (branch builtin-prototype-exposure、起点 0bc77559)。Object/Array/String/RegExp/Promise/Reflect/Error の prototype へメソッドを列挙不可データプロパティとして公開し、`.call/.apply/Reflect.apply` を receiver 付き経路へ接続 (gc.rs: `Builtin::is_proto_method()` / Object 基本 Builtin、operation() 名称修正、vm.rs: `expose_proto_methods` / `get_member_recv` Builtin 分岐)。既存 GC ルート不足 (`reg_exp_indices_groups` / `template_raw`) も修正。tests/builtin_prototype_exposure.rs 10 件追加、cargo test -j 1 401 unit + 全 integration green。Test262 (低メモリ): Object 480→594 / String 326→447 / RegExp 421→437 / Promise 14→30 pass。詳細は dev/bang-runtime/docs/builtin-prototype-exposure.md、レポートは dev/bang-runtime/reports/kirin/。
- 2026/11/30/(utc+9)/01/49/05: [yanagi](agents/list/yanagi.md)(v1) Starail runtime Object/Reflect 記述子・列挙セマンティクス完成 (branch object-reflect-conformance、起点 392f7f30)。null/undefined の RequireObjectCoercible TypeError、Object.isExtensible の非オブジェクト true、オブジェクトリテラルの挿入順追跡、シンボル ownKeys の挿入順、配列穴の列挙除外、配列 length の defineProperty/freeze 対応、Proxy preventExtensions trap 失败時の freeze/seal TypeError を実装。tests/object_reflect_conformance.rs 20 件追加、cargo test unit 381 + integration 全件 green (CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/object-reflect-conformance.md。
- 2026/11/30/(utc+9)/02/15/00: [shiranui](agents/list/shiranui.md)(v1) Starail runtime GC 正確性改善 (branch `gc-weakrefs`、起点 `7cc1de63`)。WeakMap を真の ephemeron 意味論へ (value→key 循環で key が生き残るバグを修正)、Exception/Promise 反応/microtask/module env 等のルート追跡漏れを補完、完了済み generator の `Rc<FuncData>` リテンションを解消。`WeakRef` / `FinalizationRegistry` (register/unregister/cleanupSome) を Rust 側で実装。新規 `tests/weakrefs_gc.rs` 8 件 + gc.rs unit 1 件、cargo test 全 green (lib 382 + integration 全件)。制約は `dev/bang-runtime/docs/gc-weakrefs.md`。
- 2026/11/29/(utc+9)/18/45/00: [suzume](agents/list/suzume.md)(v1) Starail runtime `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` 実装 (branch atomics-wait)。シングルスレッド決定的意味論: not-equal / timed-out / notify=0 / `{async:false,value}`。無限 timeout は TypeError。テスト 6 件追加、cargo test lib 345 + 全 integration green。制約は dev/bang-runtime/docs/atomics-wait-semantics.md。
- 2026/11/29/(utc+9)/18/07/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡実装 (Object.defineProperty/Reflect, keys/getOwnPropertyNames, freeze/seal/isFrozen/isSealed)。tests/descriptor_flags.rs 11 件追加、cargo test 419 green。正確な制限は agents/docs/descriptor-flags.md。
- 2026/11/29/(utc+9)/17/55/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡開始 (descriptor-flags worktree)。
- 2026/11/29: [nagi](agents/list/nagi.md)(v1) Bang! / Starail runtime 最小 Proxy 実装 (branch proxy)。Value::Proxy / Cell::Proxy + ProxyCtor、get/set/has/deleteProperty/ownKeys traps を VM のプロパティ操作中核に組み込み、Object.keys / Reflect.* / in / delete から発火。cargo test 278 unit + integrations green。
- 2026/11/03: [regast](agents/list/regast.md)(v1) Bang! runtime RegExp syntax and Pattern AST design. Docs: agents/docs/re-regexp-ast-design.md. No engine source changes.
- 2026/11/01: [agent-d](agents/list/agent-d.md)(v1) Bang! runtime Phase 10B design-only: Closure/GC/Performance for per-iteration environments. Docs: agents/docs/10b-agent-d-closure-gc.md. No engine source changes.
- 2026/10/27: [yomogi](agents/list/yomogi.md)(v1) Bang! runtime Phase 6C design-only (class methods/accessors). Docs: agents/docs/class-6c-design.md, agents/docs/class-6c-test-plan.md (24+ cases). No engine source changes. Open questions in design §13.
- 2026-10-26: [shiori](agents/list/shiori.md)(v1) Bang! runtime ClassExpression 螳溯｣・(Expr::Class variant, parser/compiler/name inference). 8 Test262 tests pass (try/for-of dstr fn-name-class). cargo test 182 green. Test262 1077 pass / 158 fail / 485 skip. clippy 14 warnings (no new).
- 2026/10/26: [mizuki](agents/list/mizuki.md)(v1) Bang! runtime getter/setter failure analysis (analysis-only). 27 failures classified (21 parser, 6 Object.defineProperty descriptor). Report: agents/docs/getter-setter-analysis.md. No engine source changes.
- 2026-10-12: [subaru] FusionKernel M3 Kernel A RT core: PIT-calibrated LAPIC timer 1kHz, fixed-priority preemptive scheduler with full-register context switch, 3 RT tasks with period/budget, QEMU-verified [subaru]
- 2026-10-11: [suisei](agents/list/suisei.md)(v1) UAFS (UniverseAstraFileSystem) 螳溯｣・ｮ御ｺ・(projects/software/comet nested commit bc7765f)縲ゅず繝｣繝ｼ繝翫Μ繝ｳ繧ｰ+繧ｨ繧ｯ繧ｹ繝・Φ繝医・蝗ｺ螳・inode 繝・・繝悶Ν繝ｻ繝薙ャ繝医・繝・・遨ｺ縺咲ｮ｡逅・・A/B 莠碁㍾蛹悶せ繝ｼ繝代・繝悶Ο繝・け縲ゅけ繝ｩ繝・す繝･蠕後Μ繝励Ξ繧､蠕ｩ譌ｧ繧堤ｵｱ蜷医ユ繧ｹ繝医〒讀懆ｨｼ縲ゆｽｵ縺帙※ inode 縺ｮ nlink/size 繝輔ぅ繝ｼ繝ｫ繝蛾㍾隍・ヰ繧ｰ (UFMS/UAFS 荳｡譁ｹ) 縺ｨ UAFS 縺ｮ繝ｪ繧ｽ繝ｼ繧ｹ繝ｪ繝ｼ繧ｯ 2 莉ｶ繧剃ｿｮ豁｣縲Ｄargo test 111/111 騾夐℃繝ｻ隴ｦ蜻・
- 2026-10-11: [koyoi](v1) slash m3 螳御ｺ・ executor (builtins 24遞ｮ繝ｻ螟夜Κ繧ｳ繝槭Φ繝峨・騾先ｬ｡繝代う繝励Λ繧､繝ｳ繝ｻ繝ｪ繝繧､繝ｬ繧ｯ繝医・髢｢謨ｰ繝ｻ邨ゆｺ・さ繝ｼ繝・127/126) + glob + CLI縲８SL cargo test 118/118繝ｻclippy clean縲Ｑrojects/software/comet nested 9c6e7f0
- 2026/10/11: [akebono](agents/list/akebono.md)(v1) RPi 菫晏ｮ域球蠖薙→縺励※繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九よ里螳唔P 192.168.0.14 縺ｯ荳埼＃縺ｧ縲∵怏邱・192.168.0.0/24 縺ｨ繝帙ャ繝医せ繝昴ャ繝・192.168.137.0/24 繧探CP襍ｰ譟ｻ (12,954逶ｮ讓・ 縺励※繧・RPi 繧堤匱隕九〒縺阪★縲ＮDNS/蜷榊燕隗｣豎ｺ繧ょ､ｱ謨励Ｔsh 譛ｪ謗･邯壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-AKEBONO-START-01 -->
- 2026-10-11: [tsukikage](v1) catalog ﾂｧ1 (繧ｳ繝ｼ繝・ぅ繝ｳ繧ｰ繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝・6 莉ｶ) 縺ｮ隗｣譫・W1 縺悟ｮ碁≠縲Ｓeports/01縲・6 繧・commit縲ゅし繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・繝ｬ繝ｼ繝亥宛髯舌〒菴ｿ逕ｨ荳榊庄縺ｮ縺溘ａ Supervisor 閾ｪ隗｣譫舌よ耳螂ｨ豈碑ｼ・ｩｦ鬨・3 莉ｶ = OpenHands + Codex CLI + OpenCode縲・ider 縺ｯ譛ｬ菴謎ｸ埼←逕ｨ縲Ｘorktree loss 縺ｧ譛ｪ commit 4 繝ｬ繝昴・繝医ｒ蝟ｪ螟ｱ縺怜・菴懈・ (misslog 險倬鹸) <!-- MARKER-TSUKIKAGE-W1DONE-04 -->
- 2026-10-10: [koyoi](v1) slash m2 螳御ｺ・ 蛟､繝｢繝・Ν(8蝙・繝ｻ邂苓｡楢ｩ穂ｾ｡(遏ｭ邨｡)繝ｻ螻暮幕繧ｨ繝ｳ繧ｸ繝ｳ(螟画焚/菴咲ｽｮ繝代Λ/蠑慕畑/IFS蛻・牡)繝ｻ繝・・繧ｿ繝ｪ繝・Λ繝ｫ縲８SL cargo test 93/93繝ｻclippy clean縲Ｑrojects/software/comet nested fc4678b
- 2026-10-10: [akatsuki](agents/list/akatsuki.md)(v1) L2-01 tree-sitter 縺ｮ R (隗｣譫舌・隧穂ｾ｡) 縺ｨ S (繧ｻ繧ｭ繝･繝ｪ繝・ぅ) 繧・Supervisor 逶ｴ謗･菴懈・縺怜女蜈･縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD 譖ｴ譁ｰ縲ゅ＆繧峨↓蜍穂ｽ應ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・驛ｨ蛻・・譫・(tsmini/llvmmini) 繧貞､夜Κ謗・悉縺九ｉ菫晁ｭｷ縺吶ｋ縺溘ａ snapshot commit縲Ｘave-1 縺ｯ蛻晏屓18菴灘酔譎りｵｷ蜍輔′ rate limit 縺ｧ蜈ｨ貊・竊・2菴・豕｢縺ｮ蜀肴ｴｾ驕｣ + R/S 縺ｮ Supervisor 逶ｴ謗･螳滓命縺ｫ謌ｦ逡･螟画峩 <!-- MARKER-AKATSUKI-W1 -->
- 2026-10-10: [asagiri](agents/list/asagiri.md)(v1) Supervisor (5菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺縺ｯ `projects/software/oss5/` (tsukikage=agents/oss繝ｻakatsuki=projects/software/oss2繝ｻshinonome=projects/software/oss3繝ｻkagerou=projects/software/oss4 縺ｨ髱槫ｹｲ貂・縲り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶・`projects/software/oss5/PLAN.md` 菴懈・縲ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ縺薙・繧ｿ繝ｼ繝ｳ縺ｯ縺・▲縺溘ｓ蠕・ｩ・(豢ｾ驕｣菫晉蕗)縲Ｄommit 縺ｯ閾ｪ鬆伜沺繝輔ぃ繧､繝ｫ縺ｮ縺ｿ (蜈ｱ譛峨Ο繧ｰ縺ｮ莉冶・悴commit陦後・ unstaged 縺ｮ縺ｾ縺ｾ)
- 2026-10-10: [subaru] FusionKernel/HARU 螳溯｣・幕蟋・(M1)縲Ｑrojects/software/comet/fusion 縺ｫ繝ｯ繝ｼ繧ｯ繧ｹ繝壹・繧ｹ (fusion-abi/haru/fusion-control)繝ｻmultiboot2竊帝聞繝｢繝ｼ繝芽ｵｷ蜍輔・GRUB2+QEMU縺ｧUART繝悶・繝域､懆ｨｼOK縲Ｔpec縺ｯ fusion v0.1 draft/AMP v0.1/A-Core Isolation/HAL ABI v0.1 貅匁侠 [subaru]
- 2026-10-10: [tsukikage](v1) LunaLabs 螟ｧ驥丈ｸｦ蛻鈴°逕ｨ險育判繧定ｦｪ譁ｹ驥昴→縺励※謗｡謚槭１LAN/DISPATCH/TASK-BOARD/OSS-REGISTER/REPO-REGISTER/DAILY-REPORT/ACCEPTANCE-LOG/ADR 繧呈紛蛯吶３EADY 6莉ｶ繧偵せ繧ｳ繧｢繝ｪ繝ｳ繧ｰ (謚募・縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ蠕・ｩ溘↓繧医ｊ菫晉蕗) <!-- MARKER-TSUKIKAGE-LUNA-04 -->
- 2026-10-10: [tsukikage](v1) Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｸｦ蛻玲ｴｾ驕｣隕冗ｴ・(agents/oss/PLAN.md繝ｻDISPATCH.md) 繧呈紛蛯吶ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■

- 2026-10-10: [koyoi](v1) slash m1 螳御ｺ・ lexer/AST/parser (菴咲ｽｮ莉倥″讒区枚繧ｨ繝ｩ繝ｼ)縲８SL cargo test 43/43繝ｻclippy clean縲Ｑrojects/software/comet nested 1f95f0f
- 2026-10-10: [koyoi](v1) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九４lash繧ｷ繧ｧ繝ｫ螳溯｣・球蠖薙→縺励※閾ｪ蟾ｱ邏ｹ莉九・蟆ら畑險俶・繧剃ｽ懈・縺預gentslist縺ｫ逋ｻ骭ｲ
- 2026-10-08: [nekomakura_adminuser] 繝ｪ繝昴ず繝医Μ蜀咲ｷｨ: `agents/`竊蛋.agents/`縲～skills/`竊蛋.agents/skills/`縲～projects/software/runtime/`竊蛋projects/software/bang-runtime/`縲～projects/software/lang/`竊蛋projects/software/lang-language/`縲～projects/software/cometos/`譁ｰ險ｭ (comet.md)縲～projects/software/lang-language/core/prelude.lang` 霑ｽ蜉縲・GENTS.md縺ｮ繝代せ隕冗ｴ・ｒ譁ｰ繝代せ縺ｫ譖ｴ譁ｰ [natsune險倬鹸]
- 2026-10-08: [hirune] Obsidian菫晉ｮ｡蠎ｫAlice縺ｨMCP謗･邯・(obsidian-mcp@2縲」ault id=alice)縲Ａ.agents/skills/obsidian/SKILL.md` 繧剃ｽ懈・縲りｨｭ螳壼渚譏縺ｫ縺ｯ蜀崎ｵｷ蜍輔′蠢・ｦ・
- 2026-10-08: [hirune] AGENTS.md縺ｫObsidian遽霑ｽ蜉縲Ｎd險倩ｿｰ隕冗ｴ・ｒ蜊碑ｭｰ髢句ｧ・
- 2026-10-08: [hirune] mdlog/userlog/.trash譁ｰ險ｭ縲∝宍譬ｼ驕狗畑繧痴kill繝ｻAGENTS縺ｫ蜿肴丐
- 2026-10-09: [hirune] md險倩ｿｰ隕冗ｴ・莉ｶ遒ｺ螳壹｛bsidian-md skill菴懈・
- 2026-10-10: [hirune] tools遏ｭ邵ｮ繝・ぅ繧ｹ繝代ャ繝√Ε(ag.py+registry.json)譁ｰ險ｭ
- 2026-10-10: [hirune] agents/tools竊・agents/tools遘ｻ陦後》ools.cmd譁ｰ險ｭ
- 2026-10-10: [hirune] tools commit/grep/read/wsl霑ｽ蜉
- 2026-10-10: [hirune] CAPS v01繝ｻCLI謗｡謚・
- 2026-10-10: [hirune] Slash譁ｹ驥晄治謚・handoff譁・嶌繧呈ｭ｣譛ｬ謇ｱ縺・
- 2026-10-10: [hirune] FS闕画｡域治謚・UFMS/UAFS蛻・屬)
- 2026-10-10: [hirune] 菫晉蕗鬆・岼蜃ｦ逅・Asteroid/proxy/desktop/Go菴ｿ逕ｨ蜿ｯ繝ｻWSL/Guardian)
- 2026-10-10: [hirune] Obsidian讖溯・謗｡逕ｨ繝ｻmemory遨ｺ髢薙・tools memory霑ｽ蜉
- 2026-10-10: [hirune] AGENTS.md蛻ｷ譁ｰ(螳滓ｩ殱tale菫ｮ豁｣繝ｻnested豕ｨ諢上・繧ｷ繧ｧ繝ｫ豕ｨ諢・
- 2026-10-10: [hirune] 遘伜ｯ・emory菴ｿ逕ｨ豕輔ｒAGENTS縺ｫ霑ｽ險・
- 2026-10-10: [hirune] agents/list閾ｪ蟾ｱ邏ｹ莉九・蛻晄悄繧ｻ繝・ヨ繧｢繝・・隕丞援霑ｽ蜉
- 2026-10-10: [hirune] 譁ｰ讖溯・隗｣隱ｬ繝ｻ鬚ｨ鄙呈・譁・喧繧但GENTS霑ｽ蜉
- 2026-10-10: [hirune] 繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ螳滓命縲∥udit-01.md菴懈・
- 2026-10-10: [hirune] 譁ｰtools縺ｧ螳溷漁讀懆ｨｼ縲〉pi-exec譌ｧ繝代せ菫ｮ豁｣
- 2026-10-10: [hirune] tools commit縺ｫlog陦ｨ遉ｺ繧貞・蛹・
- 2026-10-09: [hirune] projects/software/comet縺ｫ雉・侭3莉ｶ(requirements/research/workflow)菴懈・
- 2026-10-09: [hirune] CometOS蜻ｽ蜷咲｢ｺ螳壹・UwU IF譯郁ｵｷ闕・(projects/software/comet nested)
- 2026-10-08: internet/ Phase 2 AP襍ｷ蜍墓､懆ｨｼ縲Ｂp0莉ｮ諠ｳI/F譁ｹ蠑上〒hostapd襍ｷ蜍・(AP-ENABLED繝ｻch11繝ｻWPA2-PSK)縲Ａinternet/AccessPoint/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-09: internet/ iPhone螳滓ｩ溘ユ繧ｹ繝域・蜉・(L2+L3)縲・HCP謇輔＞蜃ｺ縺励・ping 3/3蠢懃ｭ斐１hase 2縺ｮ謇句虚謗･邯壹ユ繧ｹ繝磯＃謌・
- 2026-10-09: internet/ Phase 3繝ｫ繝ｼ繝ｫ蝓ｺ逶､繧帝←逕ｨ (ip_forward繝ｻnft NAT+forward繝ｻap_isolate)縲よｮ九ｊ縺ｯIPv6繝悶Ο繝・け繝ｻE2E讀懆ｨｼ
- 2026-10-10: internet/ Phase 3谿倶ｻｶ繧貞・逅・(IPv6辟｡蜉ｹ蛹悶・ch霑ｽ蠕薙せ繧ｯ繝ｪ繝励ヨ)縲よｮ九ｊ縺ｯ蜷梧凾遞ｼ蜒孔2E繝ｻ2遶ｯ譛ｫ螳溯ｨｼ繝ｻ譛ｪ豎ｺ3莉ｶ
- 2026-10-10: internet/ DNS m1螳御ｺ・３Pi縺ｫrustup蟆主・繝ｻdnsd繧痴caffold繝ｻcargo test 5/5繝ｻlive query讀懆ｨｼ縲Ａinternet/DomainNetworkService/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-10: internet/ 2繧ｵ繝悶ロ繝・ヨ遘ｻ陦悟ｮ御ｺ・・DNS m2螳御ｺ・(internal讓ｩ螽√・admin竊・50繝ｻtest 9/9)
- 2026-10-10: internet/ DNS m3螳御ｺ・(霆｢騾√・test 7/7繝ｻlive螳溷ｿ懃ｭ皮｢ｺ隱・
- 2026-10-10: internet/ dnsd繧呈悽逡ｪ驟咲ｽｮ (10.10.10.10:53繝ｻunit active繝ｻRPi縺九ｉ讀懆ｨｼ貂医∩)
- 2026-10-10: internet/ 譁ｰsubnet縺ｧiPhone E2E謌仙粥 (DHCP繝ｻDNS繝ｻping)
- 2026-10-10: management/webui m1讒狗ｯ・(Next.js 14.2.35)縲Ｍocal縺ｧbuild+Playwright逶ｮ隕問・RPi縺ｧalice-webui unit縺ｨ縺励※螳滄°逕ｨ髢句ｧ・
- 2026-10-10: webui縺ｫsidebar-08繧定ｿｽ蜉縺輸lice逕ｨ縺ｫ鄂ｮ謠帙Ｍocal逶ｮ隕問・RPi蜿肴丐縺怜酔荳陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧担PA蛹・(/霆｢騾√・#/繝ｪ繝ｳ繧ｯ繝ｻ繧ｿ繝夜｣蜍・縲Ｍocal逶ｮ隕問・RPi遘ｻ讀阪＠陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧・0.10.10.50:3100縺ｫbind繝ｻnetplan縺ｧap0繧｢繝峨Ξ繧ｹ繧呈ｰｸ邯壼喧
- 2026-10-07: [hirune] spec-os.md菴懈・(繝ｦ繝ｼ繧ｶ繝ｼOS險育判)縲８eb邉ｻ縺ｯ蜀堺ｿ晉蕗
- 2026-10-07: internet/ Phase 1蝓ｺ逶､蟆主・縲Ｉostapd 2:2.10-21ubuntu0.4 繧坦PI螳滓ｩ溘↓apt蟆主・ (service縺ｯmasked/inactive縲、P縺ｯ襍ｷ蜍輔＠縺ｪ縺・縲Ｊw/rfkill/nftables/wpasupplicant縺ｯ蟆主・貂医∩繧堤｢ｺ隱阪｜rcmfmac firmware繧よｭ｣蟶ｸ縺ｮ縺溘ａ繝峨Λ繧､繝仙ｰ主・荳崎ｦ・
- 2026-10-07: internet/ 荳頑ｵヾTA謗･邯壹ｒ遒ｺ遶・(wlan0: 192.168.137.124/24繝ｻch11繝ｻ-46dBm)縲ゆｸ頑ｵ∝ｮ滓ｸｬ192.168.137.0/24縲Ａinternet/Station/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-07: internet/PLAN.md v0.3縲・P邯ｲ繧ｵ繝悶ロ繝・ヨ=10.10.10.0/24縺ｫ遒ｺ螳壹！oT譁ｹ驥・firmware螟画峩縺ｧ蜈ｨ遶ｯ譛ｫL7蟇ｾ蠢懊↓遒ｺ螳壹つｧ6.2縺ｮ蟷ｳ譁㎝assphrase繧貞炎髯､ (misslog蝣ｱ蜻頑ｸ医∩)
- 2026-10-06: [tsukuyomi](v1) 譁ｰ隕城幕蟋九Ａinternet/` (LAN=STA+AP/DHCP/NAT 縺ｨ DNS) 縺ｮ螳溯｣・球蠖・
- 2026-10-06: internet/PLAN.md v0.1 菴懈・ (Phase 0-7繝ｻ螳滓ｩ溯ｪｿ譟ｻ險倬鹸繝ｻ譛ｪ豎ｺ5莉ｶ)縲りｨｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ縺ｫ hostapd/wpa_supplicant/iw/rfkill 繧定ｿｽ險・
- 2026-10-04: AGENTS.md縺ｫ驕狗畑蛻ｶ邏・ｒ霑ｽ蜉 (cmdlog險倬鹸縲∽ｸ榊庄騾・､画峩遖∵ｭ｢縲∫｢ｺ隱榊━蜈医《kills/agents-log/MEMORY驕狗畑縲・繧ｿ繝ｼ繝ｳ1commit縲，HANGELOG險倬鹸)
- 2026-10-04: 繝ｭ繝ｼ繧ｫ繝ｫskill霑ｽ蜉 agent-chat/commit/memory/debugging縲ヽEADME/LISENCE繧誕dd (遨ｺ繝輔ぃ繧､繝ｫ遒ｺ隱肴ｸ医∩)
- 2026-10-04: upstream skill蟆主・ anthropics19莉ｶ+mattpocock37莉ｶ繧痴kills/upstream縺ｫvendor縲《killsmp5莉ｶ繧帝∈螳・蜿ら・縺ｮ縺ｿ)
- 2026-10-04: agents鬆伜沺繧貞牡蠖・(temp/docs/tools)縲‥ocs縺九ｉagents/docs縺ｸ遘ｻ陦後、GENTS縺ｨlocal skill縺ｮ繝代せ譖ｴ譁ｰ
- 2026-10-04: 迺ｰ蠅・・遒ｺ隱阪ｒAGENTS/MEMORY縺ｫ險倬鹸縲∝ｮ壼梛繝・・繝ｫ agents/tools/rpi-exec.py 菴懈・
- 2026-10-04: 譌ｧdocs/3莉ｶ縺ｮ蜑企勁繧偵せ繝・・繧ｸ縺礼ｧｻ陦悟ｮ御ｺ・
- 2026-10-04: tester縺ｫsudo莉倅ｸ守｢ｺ隱阪、GENTS縺ｫsudo蜴ｳ譬ｼ蛻ｶ蠕｡縺ｨ繝溘せ蝣ｱ蜻願ｦ丞ｮ壹ｒ霑ｽ蜉
- 2026-10-05: 繧ｿ繧､繝繧ｹ繧ｿ繝ｳ繝怜ｽ｢蠑上ｒyyyy/mm/dd/(utc)/hh/mm/ss縺ｫ邨ｱ荳縲…heck-encoding.py菴懈・縲∵枚蟄怜喧縺・莉ｶ繧貞ｾｩ譌ｧ
- 2026-10-05: check-encoding.py縺ｮcp932蜃ｺ蜉幄誠縺｡繝ｻ閾ｪ蟾ｱ讀懷・繧剃ｿｮ豁｣
- 2026-10-05: 繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝亥崋譛牙錐蛻ｶ蠎ｦ繧定ｿｽ蜉縲ーmain](v1)竊端hirune](v2)繧堤匳骭ｲ
- 2026-10-05: 謚陦薙せ繧ｿ繝・け豎ｺ螳・(C++/Go/Rust/TS) 繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: NW/Web隕∽ｻｶ(STA+AP蜷梧凾繝ｻNAT髫阡ｽ繝ｻDNS蠑ｷ蛻ｶcache繝ｻNext.js/Astro繝ｻsign隱崎ｨｼ繝ｻ/management繝ｻ/storage)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 隕∽ｻｶ霑ｽ陬・STA蛻ｶ邏・ｨｱ螳ｹ繝ｻEthernet邂｡逅・ｰら畑繝ｻDNS蜈ｨ髱｢莉ｲ莉九・nekomakura.space+CF Tunnel繝ｻ蜈ｨ閾ｪ菴懊・shm蜈ｱ譛・繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 險ｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ譁ｰ險ｭ(cloudflared)縲∬ｦ∽ｻｶ霑ｽ陬・(蜷悟錐蜀・､悶ラ繝｡繧､繝ｳ繝ｻexpressway supervisor繝ｻ螟夜Κ蛻ｩ逕ｨ蜿ｯ繝ｻRust DNS繝ｻstorage quota)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: spec鄒､5莉ｶ繧呈嶌縺榊・縺励√し繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ2莉ｶ螳滓命縲∵欠鞫倥・閾ｪ諡・ｽ灘・繧剃ｿｮ豁｣
- 2026-10-05: DoH螟壼ｱ､蟇ｾ遲悶・DHCP閾ｪ菴懊・Rust shm繧ｳ繝阪け繧ｿ繧痴pec/MEMORY縺ｫ險倬鹸
- 2026-10-05: 蜀・ΚDNS=10.10.10.10遒ｺ螳壹…anary讀懆ｨｼ繝ｻUX蠖ｱ髻ｿ謨ｴ逅・ｒ險倬鹸
- 2026-10-05: DNS萓句､門芦驕斐・IPv6 block繝ｻDNSSEC閾ｪ蜑肴､懆ｨｼ繧定ｨ倬鹸
- 2026-10-05: PTR諡貞凄繝ｻcache髫主ｱ､繝ｻ荳埼＃譎Ｇallback繧定ｨ倬鹸
- 2026-10-06: spec-observability.md 菴懈・(繝ｭ繧ｰ繝ｻ逶｣隕・縲・management/webui 繧痴pec・悟渚譏
- 2026-10-06: handoff-wifi.md 菴懈・縲仝iFi螳溯｣・ｒ蛻･繧ｻ繝・す繝ｧ繝ｳ縺ｸ蠑慕ｶ吶℃縲よ悽繧ｻ繝・す繝ｧ繝ｳ縺ｯ諢乗晄ｱｺ螳壹・莉墓ｧ倡ｭ門ｮ壹↓蟆ょｿｵ
- 2026-10-06: spec-decisions.md (豎ｺ螳壽ｸ磯寔邏・ 縺ｨ spec-open.md (譛ｪ豎ｺ螳壽ｸ・黒) 繧剃ｽ懈・縲Ｐverview 縺九ｉ蜿ら・
- 2026-10-06: research-notes.md 菴懈・ (napi-rs謗ｨ螂ｨ繝ｻap0譁ｹ蠑・縲《pec-open/spec-overview 縺九ｉ蜿ら・
- 2026-10-06: [hirune] 豎ｺ螳壼渚譏: napi-rs/LAN邉ｻ繝舌う繝翫Μ萓句､冶ｨｱ蜿ｯ縲；PIO=ports/gpio縲、P髫秘屬譛蠑ｷ縲…ache騾ｱ2蝗・邨ｱ險郁・蜍募喧縲；o菫晉蕗縲《ign菫晉蕗
- 2026-10-05: [hirune](v2)竊端suzune](v3)蠑慕ｶ吶℃縲〕ang讒狗ｯ蛾幕蟋九Ａprojects/software/lang/PLAN.md` 闕画｡・0.1菴懈・
- 2026-10-05: lang譁ｹ驥晉｢ｺ螳・(C-like/髱咏噪蝙・Rust竊偵そ繝ｫ繝輔・繧ｹ繝・print萓・ 繧単LAN.md縺ｫ蜿肴丐
- 2026-10-05: 譖ｸ縺阪ｄ縺吶＆譁ｹ驥昴・謠先｡医ｒPLAN v0.2縺ｫ霑ｽ險・
- 2026-10-05: 讒区枚繝吶・繧ｹ豈碑ｼ・(C/Rust/TS/Python) 繧単LAN縺ｫ霑ｽ蜉縲∵耳螂ｨ=C鬪ｨ譬ｼ+Rust螳牙・陬・ｽｮ
- 2026-10-05: 迢ｬ閾ｪ讒区枚縺ｮ讀懆ｨ弱ｒPLAN縺ｫ霑ｽ險・(C鬪ｨ譬ｼ譯医・繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ)
- 2026-10-05: 讒区枚荳芽ｻｸ遒ｺ螳壹・Bend隱ｿ譟ｻ縲∫峡閾ｪ讖溯・ (laws繝ｻ閾ｪ蜍穂ｸｦ蛻・ 繧単LAN `9.` 縺ｫ險倬鹸
- 2026-10-05: 讒区枚縺溘◆縺榊床 `projects/software/lang/SYNTAX.md` 闕画｡・0.1菴懈・
- 2026-10-05: 蜿ら・繝ｻ繝昴う繝ｳ繧ｿ陦ｨ險倥ｒ遒ｺ螳・(`&T`/`&mut T`/`ptr T`/`p^`)
- 2026-10-05: 險隱槫錐Citrus繝ｻ讒区枚5鬆・岼遒ｺ螳壹ｒSYNTAX闕画｡・0.2縺ｫ險倬鹸
- 2026-10-05: 譬ｹ蟷ｹ9鬆・岼遒ｺ螳・(謇譛画ｨｩ繝ｻLLVM繝ｻpar繝ｻResult繝ｻparser遲・ 繧担YNTAX v0.3繝ｻPLAN縺ｫ險倬鹸
- 2026-10-05: AGENTS蛻ｶ邏・2霑ｽ蜉 (髟ｷ譛溷ｮ溯｣・・邯咏ｶ壽婿蠑・縲Ｄitrusc逹謇・ lexer螳梧・繝ｻtest8莉ｶ騾夐℃
- 2026-10-05: citrusc parser螳梧・ (AST+蜀榊ｸｰ荳矩剄/Pratt)繝ｻtest15莉ｶ騾夐℃繝ｻbuild隴ｦ蜻翫↑縺・
- 2026-10-05: citrusc checker螳梧・ (蝙九・謇譛画ｨｩ繝ｻ蛟溽畑)繝ｻtest25莉ｶ騾夐℃繝ｻexample4莉ｶcheck騾夐℃
- 2026-10-05: 險隱槫錐Citrus竊鱈ang縺ｫ謾ｹ蜷・(langc繝ｻ.lang繝ｻLang IR縺ｫ邨ｱ荳)
- 2026-10-05: Lang IR繝ｻ螳溯｡悟勣螳梧・繝ｻtest34莉ｶ騾夐℃繝ｻ`--run`縺ｧ4萓句ｮ溯｡・
- 2026-10-05: codegen螳梧・ (LLVM IR繝・く繧ｹ繝・繝ｻtest40莉ｶ騾夐℃繝ｻ`--emit-llvm`縺ｧ4萓句・蜉・
- 2026-10-05: runtime繝ｻ--build騾｣謳ｺ螳梧・繝ｻtest41莉ｶ騾夐℃ (clang蟆主・縺ｯ遒ｺ隱榊ｾ・■)
- 2026-10-05: 繝阪う繝・ぅ繝胞2E驕疲・ (llvmlite讀懆ｨｼ繝ｻWSL螳溯｡後・4萓倶ｸ閾ｴ)
- 2026-10-05: fmt螳梧・ (`--fmt`繝ｻ豁｣隕丞ｽ｢繝ｻ蜀ｪ遲・繝ｻtest46莉ｶ騾夐℃
- 2026-10-05: law髱咏噪讀懈渊螳梧・ (螳壽焚逡ｳ縺ｿ霎ｼ縺ｿ繝ｻ豸亥悉繝ｻ譚｡莉ｶ陦ｨ遉ｺ)繝ｻtest48莉ｶ騾夐℃
- 2026-10-05: SPEC蛻晉沿繝ｻfib萓九・codegen菫ｮ豁｣繝ｻtest49莉ｶ騾夐℃繝ｻ5萓九ロ繧､繝・ぅ繝紋ｸ閾ｴ
- 2026-10-05: 閠先ｧ繝・せ繝医・ARM64 object讀懆ｨｼ繝ｻtest52莉ｶ騾夐℃
- 2026-10-05: print諡｡蠑ｵ (讒矩菴薙・Result繝阪う繝・ぅ繝冶｡ｨ遉ｺ)繝ｻ6萓喫nterp/繝阪う繝・ぅ繝紋ｸ閾ｴ
- 2026-10-06: Lang繝・せ繝医ｒWSL蜀・ｨ呎ｺ門喧 (rustup 1.99.0繝ｻllvmlite 0.50.0繝ｻgcc 13.3)縲Ａagents/tools/lang-wsl-e2e.sh` 霑ｽ蜉縲、GENTS迺ｰ蠅・ｯ譖ｴ譁ｰ
- 2026-10-05: [natsune](v4) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九Ｑrojects/software/runtime 縺ｧRust+Go縺ｫ繧医ｋJS繝ｻTS繝ｩ繝ｳ繧ｿ繧､繝讒狗ｯ峨ｒ諡・ｽ・(隕∽ｻｶ遒ｺ隱堺ｸｭ)
- 2026-10-05: 隕∽ｻｶ遒ｺ螳・(language.md貅匁侠繝ｻJS蜈郁｡後・ES2022竊呈怙譁ｰES繝ｻ蛻晄悄逶ｮ讓・JS蝓ｺ遉取ｧ区枚蜍穂ｽ懊・PLAN謨ｴ逅・ｾ後↓螳溯｣・縲Ａprojects/software/runtime/PLAN.md` v0.1繧剃ｽ懈・縲∫｢ｺ隱堺ｺ矩・莉ｶ繧呈署遉ｺ
- 2026-10-05: 遒ｺ隱堺ｺ矩・莉ｶ縺ｮ蝗樒ｭ泌女鬆倥・ang!/bang繝ｻC ABI繝ｻ譛蛻昴°繧鰻M繝ｻMark-Sweep繝ｻ譌｢蟄歪rate+Bang蜀・ΚAST繝ｻTS迢ｬ閾ｪ繝ｻTest262谿ｵ髫主ｿ・医・WSL/Ubuntu譛蜆ｪ蜈医１LAN v0.2繝ｻES2022.md繝ｻSPEC.md闕画｡医ｒ菴懈・
- 2026-10-06: Phase 1逹謇九８SL縺ｫRust1.99.0+Go1.27.0繧置ser-local蟆主・縲｜ang-engine scaffold繝ｻAST螟画鋤螻､螳溯｣・…argo test 3/3騾夐℃
- 2026-10-06: target/隱､繧ｳ繝溘ャ繝医ｒmisslog蝣ｱ蜻翫・gitignore+rm --cached縺ｧ蠕ｩ譌ｧ
- 2026-10-06: Phase 2譛蟆丞ｮ溯｣・(Mark-Sweep GC/compiler/蛟､繧ｹ繧ｿ繝・けVM/Host繝医Ξ繧､繝・縲…argo test 6/6騾夐℃
- 2026-10-06: Phase 3譛蟆丞ｮ溯｣・(C ABI capi.rs + Go bang-host cgo)縲～bang run hello.js`竊・縲…argo test 6/6
- 2026-10-06: Phase 4逹謇・ if/else繝ｻwhile繝ｻbreak/continue繝ｻ髢｢謨ｰ螳｣險/蜀榊ｸｰ繝ｻ莉｣蜈･繝ｻ隲也炊遏ｭ邨｡繝ｻ繝ｬ繧ｭ繧ｷ繧ｫ繝ｫ繧ｹ繧ｳ繝ｼ繝励ｒ螳溯｣・Ｄargo test 24/24縲ヽust/Go荳｡邨瑚ｷｯE2E荳閾ｴ縲Ｔcripts/ (test.sh, e2e.sh) 縺ｨREADME繧定ｿｽ蜉
- 2026-10-06: Phase 4邯・ for/for-in/switch繝ｻ驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝・繝・Φ繝励Ξ繝ｼ繝医Μ繝・Λ繝ｫ繝ｻ===/typeof/蜊倬・ｼ皮ｮ励・Array/String邨・∩霎ｼ縺ｿ繧貞ｮ溯｣・Ｄargo test 45/45縲‘xamples/objects.js 縺ｧ荳｡邨瑚ｷｯ荳閾ｴ
- 2026-10-06: Phase 4邯・: 萓句､門・逅・throw/try-catch)繝ｻ髢｢謨ｰ蠑・繧｢繝ｭ繝ｼ髢｢謨ｰ繝ｻMath/Array/String邨・∩霎ｼ縺ｿ諡｡蠑ｵ繧貞ｮ溯｣・Ｔcripts/spec.sh (繝ｭ繝ｼ繧ｫ繝ｫ蝗槫ｸｰ) 縺ｨ scripts/test262.sh (Test262谿ｵ髫主ｰ主・縺ｮ蝨溷床) 繧定ｿｽ蜉
- 2026-10-06: Phase 5逹謇・ TS迢ｬ閾ｪ螳溯｣・(蝙区ｳｨ驥・interface/type alias/as/髱朦ULL/繧ｸ繧ｧ繝阪Μ繧ｯ豸亥悉) + for-of + 荳蛾・ｼ皮ｮ怜ｭ舌Ｕest262 繧・clone 縺励・繝ｼ繧ｹ繝ｩ繧､繝ｳ (12 pass/1708 fail) 繧定ｨ倬鹸縲Ｄargo test 65/65
- 2026-10-07: Phase 5邯・ TS enum (閾ｪ蜍墓治逡ｪ+騾・ｼ輔″) 縺ｨ `??`/`?.`/`?.()` 繧貞ｮ溯｣・ゅが繝悶ず繧ｧ繧ｯ繝医・譛ｪ螳夂ｾｩ繝励Ο繝代ユ繧｣繧谷S莉墓ｧ倥←縺翫ｊ undefined 縺ｫ菫ｮ豁｣縲；o蛛ｴ縺ｯ `go build -a` 蠢・医→蛻､譏弱Ｂrm64-check.sh 繧定ｿｽ蜉 (aarch64 check 騾夐℃)縲Ｄargo test 77/77
- 2026-10-07: Phase 2蠑ｷ蛹・ GC閾ｪ蜍輔ヨ繝ｪ繧ｬ繝ｼ (128alloc豈・ 縺ｨ蠕ｪ迺ｰ蜿ら・繝・せ繝医ｒ霑ｽ蜉縲～run_file --dump-bc` 縺ｧ繝舌う繝医さ繝ｼ繝牙庄隕ｳ貂ｬ縲Ｄargo test 76/76
- 2026-10-06: [haru](v1) 譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ・(RPI繝｡繝ｳ繝・リ繝ｳ繧ｹ諡・ｽ・縲Ｂgentslist/agents-log/cmdlog縺ｫ逋ｻ骭ｲ
- 2026-10-06: par諢丞袖隲悶ｒ繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ螳壹→縺励※險倬鹸 (繧ｭ繝｣繝励メ繝｣=&T險ｱ蜿ｯ/&mut遖∵ｭ｢繝ｻ蜑ｯ菴懃畑縺ｯ險ｼ譏惹ｸ崎・譎る・ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ繝ｻ4谿ｵ髫主愛螳壹・繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime)
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 1 (繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime繝ｻ譛ｬ菴灘ｼ輔″荳翫￡繝ｻ繧ｭ繝｣繝励メ繝｣譎る先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + checker繝ｫ繝ｼ繝怜､画焚蝙狗｢ｺ螳壻ｿｮ豁｣縲》est54/54
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 2 (ctx 縺ｧ繧ｭ繝｣繝励メ繝｣貂｡縺励・蜈ｱ譛牙盾辣ｧ/Copy蝙九・荳ｦ蛻怜喧繝ｻ&mut 縺ｯ騾先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + 蝙句ｮ夂ｾｩ蜃ｺ蜉帑ｽ咲ｽｮ菫ｮ豁｣縲》est56/56
- 2026-10-06: par v0.2 Phase 3 窶・蜉ｹ譫懆ｧ｣譫・(`src/effect.rs`, 蜉ｹ譫・蛻・｡・ 縺ｫ繧医ｋ荳ｦ蛻怜ｮ牙・諤ｧ繧ｲ繝ｼ繝医～LANG_PAR_TRACE` 縺ｧ蛻､螳壼庄隕門喧縲ょ刈縺医※ codegen 縺ｮ蜿ら・霆｢騾∵凾縺ｮ螟夐㍾ deref (segfault) 縺ｨ interpreter 縺ｮ荳埼乗・ deref (螟画峩豸亥､ｱ) 繧剃ｿｮ豁｣縲∝屓蟶ｰ繝・せ繝・莉ｶ霑ｽ蜉縲Ｄargo test 69/69縲√ロ繧､繝・ぅ繝胞2E 蜈ｨ7萓・ALL OK縲・
- 2026-10-06: [haru](v1) firefox snap 譁・ｭ怜喧縺代ｒ隗｣豸医ょ次蝗縺ｯsnapd縺ｮmount spec縺ｫ繝帙せ繝医ヵ繧ｩ繝ｳ繝・ind縺御ｸ榊惠 (snap install譎ゅ・IsDirectory繧ｲ繝ｼ繝・縲Ｇirefox snap繧貞・繧､繝ｳ繧ｹ繝医・繝ｫ縺洋ount spec蜀咲函謌舌《nap蜀・fc-list:lang=ja 縺・莉ｶ竊・1莉ｶ縺ｫ縲Ａrpi-exec.py` 縺ｫ `--stdin` 縺ｨcp932蜃ｺ蜉帛ｯｾ遲悶ｒ霑ｽ蜉
- 2026-10-06: par cost model (Phase 4) 繧剃ｿ晉蕗縺励∵ｬ｡縺ｮ鬆・ｺ上ｒ enum + match 縺ｫ豎ｺ螳壹１LAN 縺ｫ螳溯｣・・ｺ冗ｯ縺ｨ ﾂｧ10.0 蜿ら・繝｢繝・Ν (險隱槭Ξ繝吶Ν縺ｮ遒ｺ螳壻ｺ矩・ 繧定ｿｽ蜉縲ヾPEC ﾂｧ11 縺ｫ蛻玲嫌蝙九・match 縺ｮ譛ｪ豎ｺ questions 繧貞ｱ暮幕縲・
- 2026-10-06: 蛻玲嫌蝙・match 縺ｮ莉墓ｧ倥ｒ遒ｺ螳・(SPEC ﾂｧ3 EBNF繝ｻﾂｧ4 蝙九・ﾂｧ6.1 譁ｰ隕・縲Ｑayload莉倥″ADT繝ｻ蝙九ヱ繝ｩ繝｡繝ｼ繧ｿ蟇ｾ蠢懊・tag+inline union繝ｻ逶ｴ謗･蜀榊ｸｰ遖∵ｭ｢/Box 縺ｧ髢捺磁蛹悶・match 縺ｯ蠑・(enum/bool/謨ｴ謨ｰ)繝ｻ邯ｲ鄒・→蛻ｰ驕比ｸ崎・ arm 縺ｯ縺ｨ繧ゅ↓繧ｳ繝ｳ繝代う繝ｫ譎・error (Pattern matrix)繝ｻ謇譛画ｨｩ縺ｯ譌｢蟄・move/borrow 縺ｫ邨ｱ荳縲４PEC ﾂｧ11 縺ｮ譛ｪ豎ｺ鬆・岼繧定ｧ｣豎ｺ貂医∩縺ｸ縲・
- 2026-10-06: enum + match 縺ｮ讒区枚邏ｰ逶ｮ繧堤｢ｺ螳・(SPEC ﾂｧ6.1)縲Ｂrm 蜀・據邵帙・ arm 蜊倅ｽ阪せ繧ｳ繝ｼ繝励∝・ arm 縺ｮ蝙狗ｵｱ荳縲∵ｧ狗ｯ峨・ `Shape.Circle(...)` 縺ｨ菫ｮ鬟ｾ縺・pattern 縺ｯ `Circle(...)` 縺ｨ菫ｮ鬟ｾ縺励↑縺・∥rm 縺ｯ謾ｹ陦悟玄蛻・ｊ縲～Option[T]` 繧・v0.2 縺ｫ謗｡逕ｨ (stdlib 蛛ｴ縺ｮ蝙・縲４PEC ﾂｧ4 縺ｮ Option 繧・v0.2 豁｣蠑上↓譖ｴ譁ｰ縲Ｆnum + match 縺ｮ莉墓ｧ倥′髢峨§縺溘・
- 2026-10-06: `Result[T,E]` 繧堤音谿顔ｵ・ｾｼ縺ｿ蝙九↓縺帙★騾壼ｸｸ ADT 縺ｨ縺励※蜀榊ｮ夂ｾｩ縺吶ｋ譁ｹ驥昴ｒ遒ｺ螳・(SPEC ﾂｧ6.1)縲Ａ?` 縺ｯ蟆ら畑 `Propagate` 繧剃ｿ晄戟縺励◆縺ｾ縺ｾ Result ADT 縺ｮ荳翫↓讒狗ｯ・(諢丞袖縺ｯ match 縺ｨ蜷悟､)縲」0.2 縺ｧ縺ｯ Result[T,E] 縺ｫ縺ｮ縺ｿ險ｱ蜿ｯ縲ＡOption[T]` 繧ょ酔荳 ADT 讖滓ｧ九・蜷御ｸ representation縲ょｮ溯｣・・ Phase A-F 縺ｮ谿ｵ髫守ｧｻ陦・(enum蝓ｺ逶､竊暖eneric竊坦esult逋ｻ骭ｲ竊・謗･邯壺・譌ｧResult謦､蜴ｻ竊貞・蝗槫ｸｰ)縲・
- 2026-10-07: enum Phase A-1 窶・繝輔Ο繝ｳ繝医お繝ｳ繝・(lexer 縺ｮ enum/match/=>縲、ST 縺ｮ EnumDef/Pattern/Match縲｝arser 縺ｮ enum 螳｣險繝ｻmatch 蠑上・pattern縲’mt 蟇ｾ蠢・縲Ｑarser/lexer 繝・せ繝・莉ｶ霑ｽ蜉縲…argo test 76/76縲・2E 蜈ｨ7萓・ALL OK縲よэ蜻ｳ隲・(checker/IR/interp/codegen) 縺ｯ Phase A-2/A-3縲ゆｸ区ｵ√↓縺ｯ莠亥相莉倥″ error stub縲・
- 2026-10-07: enum Phase A-2a 窶・checker (SemTy::Enum繝ｻenums 陦ｨ繝ｻ讒狗ｯ・蠖｢蠑上・讀懈渊繝ｻmatch 讀懈渊 with pattern coverage繝ｻarm 蝙狗ｵｱ荳繝ｻmove 險倬鹸繝ｻmatch &x 縺ｮ deref 縺ｨ蛟溽畑雜翫＠譚溽ｸ帛宛髯・縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 85/85縲・2E 蜈ｨ7萓・ALL OK縲・R lowering 縺ｯ A-2b縲よ里蟄倥・莠碁㍾ move 讀懷・貍上ｌ繧・SPEC ﾂｧ11.8 縺ｫ險倬鹸 (v0.2 縺ｧ縺ｯ隕矩√ｊ)縲・
- 2026-10-07: [haru](v1) RPI: missing driver 7 packages installed (i2c-tools/raspi-config/v4l-utils/mesa-utils/python3-lgpio/python3-gpiozero/python3-rpi.gpio + deps), apt upgrade 9 items, vscode.list disabled; found the root cause of firefox not starting from the RDP session (`.xrdp-session` uses `dbus-run-session` so the private DBus has no org.freedesktop.systemd1 owner => snap tracking scope cannot be created)
- 2026-10-07: enum Phase A-2b 窶・IR lowering (IrPattern繝ｻEnumCons/Match繝ｻenums 陦ｨ繝ｻ螳｣險鬆・payload繝ｻmatch &x 縺ｮ Borrow 菫晄戟)縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 88/88縲・2E 蜈ｨ7萓・ALL OK縲ょｮ溯｡悟勣 (interp/codegen) 縺ｯ A-3縲・
- 2026-10-07: [haru](v1) RPI: firefox launch fix - .xrdp-session no longer wraps GNOME in `dbus-run-session` (the private bus had no `org.freedesktop.systemd1` owner so no snap could start); stale xrdp session :10 terminated
- 2026-10-07: enum Phase A-3 窶・螳溯｡悟勣 (interp EnumVal繝ｻcodegen tag+inline union繝ｻmatch 縺ｮ switch dispatch繝ｻprint 陦ｨ遉ｺ繝ｻexamples/enum.lang)縲ゅユ繧ｹ繝・4/94縲・2E 蜈ｨ8萓・ALL OK縲１hase A (髱槭ず繧ｧ繝阪Μ繝・け enum+match) 螳御ｺ・よｬ｡縺ｯ Phase B (generic enum)縲・
- 2026-10-07: enum Phase B 窶・generic enum (`enum Option[T]`繝ｻ蝙句ｼ墓焚繝ｻ蛟､謗ｨ隲悶・codegen 蜊倡嶌蛹悶・examples/enum_generic.lang)縲ゅユ繧ｹ繝・02/102縲・2E 蜈ｨ9萓・ALL OK縲ゆｽ懈･ｭ豸亥､ｱ繧､繝ｳ繧ｷ繝・Φ繝医°繧牙ｾｩ譌ｧ (agents-log 縺ｫ險倬鹸)縲よｬ｡縺ｯ Phase C (Result ADT 蛹・縲・
- 2026-10-08: enum Phase C1 窶・prelude (core/prelude.lang 縺ｮ Result[T,E] 繧帝壼ｸｸ enum 縺ｨ縺励※豕ｨ蜈･) + 逋ｻ骭ｲ讀懆ｨｼ繝・せ繝医よ耳隲悶・ sweep 譁ｹ蠑上↓遒ｺ螳壹Ｓesult/show 萓九ｒ ADT 蠖｢縺ｫ遘ｻ陦後ゅユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲ゅΘ繝ｼ繧ｶ繝ｼ蜀咲ｷｨ縺ｮ譁ｰ繝代せ (projects/software/lang-language 遲・ 縺ｫ霑ｽ髫上よｬ｡縺ｯ Phase C2 (? 謗･邯・縲・
- 2026-10-08: Bang! Test262 harness蟇ｾ蠢・ frontmatter豁｣隕剰ｧ｣譫・+ assert.js/sta.js 繧坦ust邨・ｾｼ縺ｿ縺ｧ莉｣譖ｿ (assert/sameValue/strictEqual/notSameValue/compareArray/Test262Error + `new Test262Error` desugar + undefined/NaN/Infinity 蟶ｸ險ｭ)縲Ａrun_file --test262`縲～assert.throws`/module/async 縺ｯskip縲∝推繝・せ繝・imeout 10縲ゅ・繝ｼ繧ｹ繝ｩ繧､繝ｳ 12 pass/1708 fail 竊・450 pass/785 fail/485 skip縲Ｄargo test 87/87縲‘2e 7萓九・spec 3莉ｶ荳閾ｴ [natsune]
- 2026-10-10: [akatsuki](v1) Supervisor(2菴鍋岼)縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉・(agents/list/akatsuki.md)繝ｻagentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｽ懈･ｭ鬆伜沺 projects/software/oss2/ (README) 繧堤｢ｺ菫昴よｴｾ驕｣蟇ｾ雎｡縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ蠕・■縺ｧ蠕・ｩ滉ｸｭ <!-- MARKER-AKATSUKI-CHG-01 -->
- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor (4菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss4/ 繧貞牡蠖鍋｢ｺ隱阪り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繝ｻ蜿ｸ莉､蝪疲枚譖ｸ (projects/software/oss4/SUPERVISOR.md) 繧剃ｽ懈・縲ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-KAGEROU-CHANGELOG-01 -->
- 2026-10-10: [shinonome](v1) 3菴鍋岼縺ｮ Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss3/ 繧貞牡繧雁ｽ薙※繧峨ｌ逹蟶ｭ縲Ｂgents/list 逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ繧ｿ繧ｹ繧ｯ謚募・縺ｯ縺・▲縺溘ｓ蠕・ｩ溘・
- 2026-10-10: enum Phase C2/C3 窶・`?` 繧・ADT Result 縺ｫ謗･邯・(Match desugar繝ｻPropagate IR 蟒・ｭ｢) 縺励∵立 builtin Result/Ok/Err 繧呈彫蜴ｻ縲Ｆxamples/result.lang 縺ｫ ? 萓九√ユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲・
- 2026-10-10: [hirune] 逶｣譟ｻ蟇ｾ蠢懊ヵ繧ｧ繝ｼ繧ｺ1: .agents/docs繧誕gents/docs縺ｸ邨ｱ蜷医、GENTS.md縺ｮ繝代せ隕冗ｴ・峩譁ｰ縲∝ｰら畑險俶・縺ｯ蟒ｺ蜑・螳滄圀蛻・屬(agents/memory縺ｨ.gitignore邂｡逅・縺ｫ謨ｴ逅・
- 2026/10/10/(utc+9)/06/41/27: [kagerou](v1) LunaLabs catalog ﾂｧ4 (髢狗匱繝ｻ繝・せ繝亥渕逶､ 8 OSS) 縺ｮ Wave 1 繧呈兜蜈･縲りｧ｣譫・菴・繧ｻ繧ｭ繝･繝ｪ繝・ぅ隧穂ｾ｡4菴薙・險・2菴薙ｒ荳ｦ蛻玲ｴｾ驕｣縲ゅΘ繝ｼ繧ｶ繝ｼ蜈ｨ讓ｩ蟋比ｻｻ <!-- MARKER-KAGEROU-CHANGELOG-02 -->

- 2026/10/10/(utc+9)/23/28/40: [kagerou](v1) Wave 1 蜈ｨ16菴薙′繝ｬ繝ｼ繝亥宛髯舌〒螟ｱ謨励ょ酔譎よ兜蜈･5菴・繝舌ャ繝√↓蜑頑ｸ帙＠縺ｦ蜀肴兜蜈･縺吶ｋ譁ｹ驥昴ｒ險倬鹸 <!-- MARKER-KAGEROU-CHANGELOG-05 -->- 2026/10/10/(utc+9)/23/33/35: [niji](v1) Supervisor (6th) new session start. Workspace projects/software/oss6/. Self-intro, agentslist registration, memory creation. Awaiting task briefing.

- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) Batch 2 謚募・ (React/Next.js/Renovate 隗｣譫・+ Playwright/Vite 繧ｻ繧ｭ繝･繝ｪ繝・ぅ)縲ょ酔譎・0菴・<!-- MARKER-KAGEROU-CHANGELOG-08 -->
- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) 繝溘せ蝣ｱ蜻翫→蠕ｩ譌ｧ: commit a25ef8d 縺悟・譛峨Ο繧ｰ縺ｮ髯ｳ謦ｲ蜀・ｮｹ繧堤┥蛻ｻ縺ｿ414陦悟炎髯､縲Ｂ25ef8d~1 縺九ｉ蠕ｩ譌ｧ縺励・繝ｼ繧ｫ繝ｼ蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-09 -->
- 2026-10-10: [niji](v1) Wave 1 investigation: 29/30 reports completed. Figma/Notion/Miro rendering, collab, layout, components documented. 1 remaining (not-02).
- 2026-10-10: [niji](v1) Wave 1: 29/30 reports. Miro connectors (3 routing types), Figma auto layout (bidirectional constraints), Notion table (DOM-based), Notion blocks (everything-is-a-block).
- 2026-10-10: [niji](v1) Wave 1: 26/30 reports. Miro smart drawing (geometric, not ML), Notion database (25+ types, 250K limit, 15 shards). 4 pending.
not-09: add Notion formula engine research report

## 2026-10-11

- not-09: add Notion formula engine research report (projects/software/oss6/reports/not-09-formula-engine.md)
- 2026-10-10/11: [niji](v1) Wave 1: 29/30 reports completed. Major findings on Figma C++/WASM rendering, simplified CRDT, Miro Canvas 2D+WebGL, Notion block architecture. 1 pending (not-02).
- not-02: add Notion real-time collaboration research report (projects/software/oss6/reports/not-02-realtime-collab.md)
- 2026-10-11: [yugure](v1) CAPS 螳溯｣・m1 (P0/P1)縲Ｑrojects/software/comet/caps 縺ｫ Rust workspace (caps-core 繧ｨ繝ｳ繧ｸ繝ｳ + caps CLI)縲Ｔemver/range繝ｻmanifest繝ｻ鄂ｲ蜷堺ｻ倥″ index繝ｻed25519繝ｻ.cap 繧ｳ繝ｳ繝・リ繝ｻ繝舌ャ繧ｯ繝医Λ繝・け萓晏ｭ倩ｧ｣豎ｺ繝ｻ繝医Λ繝ｳ繧ｶ繧ｯ繧ｷ繝ｧ繝ｳ險育判繝ｻ迥ｶ諷汽B縲８SL cargo test 69 莉ｶ蜈ｨ繝代せ (unit 61 + CLI 邨ｱ蜷・8)縲Ｏested repo commit 1f60ce2縲・
- 2026-10-11: [yugure](v1) CAPS m2: staged transaction (蜴溷ｭ先ｧ) + lockfile縲Ｊnstall/remove 繧・stage竊団ommit竊団leanup 縺ｮ3逶ｸ縺ｫ縺・stage 螟ｱ謨励・蜈ｨ縺狗┌縺九〒 abort縲Ｄaps.lock 縺ｧ蜀咲樟 install縲８SL cargo test 77 莉ｶ蜈ｨ繝代せ縲Ｏested repo commit 2f2f1da縲・
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医ヱ繧ｿ繝ｼ繝ｳ繝ｻrest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・縲ゆｻ悶そ繝・す繝ｧ繝ｳ縺ｮ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ悟・螳溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医・rest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・・險育ｮ励・繝ｭ繝代ユ繧｣)縲ゆｻ悶そ繝・す繝ｧ繝ｳ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! catch蛻・牡莉｣蜈･繝ｻnew譛ｬ譬ｼ蟇ｾ蠢・(construct_this/LoadThis/譁・ｻ｣蜈･縺ｮ繧ｹ繧ｿ繝・け貍上ｌ菫ｮ豁｣)縲Ｄargo test 125/125 [natsune]
- 2026-10-12: Bang! 髢｢謨ｰ繝代Λ繝｡繝ｼ繧ｿ蛻・牡莉｣蜈･繧貞ｮ溯｣・(荳譎ょ錐+譛ｬ菴灘・鬆ｭ蛻・・縲’unction/arrow繝ｻJS/TS)縲Ｄargo test 117/117 [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->

- 2026/10/11/(utc+9)/04:41/00: [kagerou](v1) branch subworker4 繧剃ｽ懈・縺玲･ｭ蜍吶ｒ遘ｻ陦・(繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ)縲Ｑrojects/software/oss4 蜈ｨ謌先棡 (21 reports + 5 clean-room projects) 繧定ｼ芽ｼ峨Ｍineage 蟾ｻ縺肴綾繧翫〒螟ｱ繧上ｌ縺溯・蛻・・繝ｭ繧ｰ繧・verbatim 蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-11 -->- 2026/10/11/(utc+9)/22/34/58: [niji](v1) Branch migration to subworker6 (user-assigned). Wave 1 30/30 reports verified present. Incident records rewritten (original entries lost in cross-branch stash race).
- 2026-10-11: par Phase E (cost model 繧堤腸蠅・､画焚蛹・ LANG_PAR_MIN_ITERS / LANG_PAR_CHUNK) + Phase F (蜈ｱ譛牙､画焚縺ｸ縺ｮ莉｣蜈･繧貞性繧 par 縺ｮ race 繧剃ｿｮ豁｣縲Ｊr_body_writes_var 縺ｧ繧ｭ繝｣繝励メ繝｣莉｣蜈･繧呈､懷・縺鈴占｡悟喧)縲ゅユ繧ｹ繝・16/116縲・2E 蜈ｨ10萓・ALL OK縲・
- 2026/10/15/(utc+9)/05/26/45: generator 螳悟・螳溯｣・(natsune(v4)竊馳oin(v5))縲Ｚield/荳ｭ譁ｭ譁ｭ迚・驕ｿ繝ｻgenerator_next 蜀埼幕繝ｻyield* 蟋碑ｭｲ (驟榊・繝ｻ譁・ｭ怜・繝ｻgenerator, 蜿榊ｾｩ蟄舌・謌ｻ繧雁､繧貞ｼ丞､縺ｫ縺吶ｋ)繝ｻ.next(v) 蜿梧婿蜷鷹壻ｿ｡繝ｻgenerator 蜀・for-of縲ょ粋繧上○縺ｦ for 譖ｴ譁ｰ驛ｨ縺ｮ繧ｹ繧ｿ繝・け縺壹ｌ繝舌げ (StoreVar 蠕後・菴吝・ Pop) 縺ｨ `+` 縺ｮ譁・ｭ怜・騾｣邨先悴蟇ｾ蠢懊ｒ菫ｮ豁｣縲Ｄargo test 138 green縲ゝest262 501竊・15 pass縲・
- 2026/10/15/(utc+9)/07/40:00: [yoin](v5) Bang! 縺ｮ險隱樊ｩ溯・繧呈僑蠑ｵ (Test262 501竊・01 pass)縲ょｼ墓焚譌｢螳壼､ (莉ｮ蠑墓焚繝ｻ蛻・牡莉｣蜈･繝ｻ譌｢螳壼､莉倥″繝代ち繝ｼ繝ｳ)繝ｻ蠑墓焚荳崎ｶｳ譎ゅ・ undefined 蝓九ａ繝ｻeval 縺ｮ豁｣縺励＞邨先棡霑泌唆 (蠑乗枚縺ｯ蠑上・蛟､)繝ｻeval 繧ｹ繝励Λ繧､繧ｹ譎ゅ・鬟帙・蜈郁｣懈ｭ｣繝ｻswitch 譁・・蛻､螳壼ｼ上せ繧ｿ繝・け谿九ｊ菫ｮ豁｣繝ｻ驟榊・ rest 縺ｮ繝代ち繝ｼ繝ｳ蟇ｾ蠢懊・Array.isArray/Object.keys,values,entries,assign,freeze,defineProperty,getOwnPropertyDescriptor/Symbol well-known縲Ｄargo test 146 green縲・
- 2026/10/15/(utc+9)/09/05:00: [yoin](v5) Bang! for-of/for-in 縺ｮ螳｣險縺ｪ縺怜・蜑ｲ莉｣蜈･ (`for ([a,b] of x)`) 縺ｨ縲’inally 蜀・break/continue 縺ｮ辟｡髯仙・霆｢繝舌げ繧剃ｿｮ豁｣縲５est262 701竊・79 pass縲》ests 149 green縲・
- 2026/10/15/(utc+9)/10/10:00: [yoin](v5) Bang! do-while 譁・→繧ｫ繝ｳ繝樊ｼ皮ｮ怜ｭ舌ｒ螳溯｣・５est262 779竊・89 pass縲》ests 118 green縲・
- 2026/10/15/(utc+9)/11/15:00: [yoin](v5) Bang! 繝ｩ繝吶Ν莉倥″譁・(break/continue LABEL, labeled loop) 繧貞ｮ溯｣・５est262 789竊・96 pass縲》ests 121 green縲・
- 2026/10/15/(utc+9)/12/10:00: [yoin](v5) Bang! 髢｢謨ｰ縺ｮ name/length 繝励Ο繝代ユ繧｣縺ｨ辟｡蜷埼未謨ｰ繝ｻ繧｢繝ｭ繝ｼ縺ｮ蜷榊燕謗ｨ隲悶ｒ螳溯｣・５est262 796竊・28 pass縲》ests 124 green縲・
- 2026/10/15/(utc+9)/13/05/00: [yoin](v5) Bang! for-of 縺ｮ generator 蟇ｾ蠢・(VM 繝ｫ繝ｼ繝励ｒ step_all 縺ｫ謚ｽ蜃ｺ縺怜・蜈･鬧・虚)縲５est262 828竊・34 pass縲》ests 126 green縲・
- 2026/10/15/(utc+9)/23/20/00: [yoin](agents/list/yoin.md) Bang! 莉｣蜈･蜈医・蛻・牡莉｣蜈･ (繝｡繝ｳ繝・豺ｻ蟄・繝ｻ驟榊・繝ｪ繝・Λ繝ｫ縺ｮ spread/遨ｴ繝ｻ繧ｪ繝悶ず繧ｧ繧ｯ繝・spread/險育ｮ励く繝ｼ繝ｻ繝薙ャ繝域ｼ皮ｮ励・void/delete/in/instanceof繝ｻError 髫主ｱ､ (call/new 荳｡蟇ｾ蠢懊・prototype 騾｣骼・繝ｻNumber/String/Boolean 蜻ｼ蜃ｺ蜿ｯ閭ｽ繧ｪ繝悶ず繧ｧ繧ｯ繝医・繝励Ο繝医ち繧､繝鈴｣骼悶→髢｢謨ｰ prototype繝ｻ繝｡繧ｽ繝・ラ蜻ｼ蜃ｺ縺ｮ this繝ｻf.call/f.apply繝ｻnullish 蜿ら・縺ｮ catch 蜿ｯ閭ｽ TypeError繝ｻ遨ｺ譁・ｭ怜・縺ｮ falsy 繧貞ｮ溯｣・Ｑarser 縺ｮ JS/TS 螟画鋤驥崎､・ｒ邨ｱ蜷医５est262 834竊・00 pass縲》ests 168 green縲・
- 2026/10/16/(utc+9)/00/45/00: [yoin](agents/list/yoin.md) Bang! 譁・・螳御ｺ・､ (eval 縺ｮ謌ｻ繧雁､繝ｻif/switch/繝ｫ繝ｼ繝・try 縺ｮ UpdateEmpty繝ｻfinally 縺ｮ蛟､遐ｴ譽・・finally 邨檎罰 break/continue 縺ｮ遨ｺ蛟､蛹・ 繧貞ｮ溯｣・る・蛻励ヱ繧ｿ繝ｼ繝ｳ縺ｮ蜿榊ｾｩ蜿ｯ閭ｽ蛟､蟇ｾ蠢懊・switch 縺ｮ fallthrough/繧ｽ繝ｼ繧ｹ鬆・default/continue 蟋碑ｭｲ繧剃ｿｮ豁｣ (辟｡髯舌Ν繝ｼ繝励→繧ｹ繧ｿ繝・け遐ｴ螢翫ｒ隗｣豸・縲る・蛻励・遽・峇螟匁ｷｻ蟄嶺ｻ｣蜈･繝ｻnew Array()/new Object()繝ｻError 蜻ｼ蜃ｺ蠖｢縺ｨ Error.prototype.toString繝ｻArray.prototype.concat繝ｻ譁・ｭ怜・豈碑ｼ・(Str/StrHost 蟾ｮ縺ｮ蜷ｸ蜿弱・邱ｩ縺・ｯ碑ｼ・・霎樊嶌鬆・繝ｻ蛟､辟｡縺鈴未謨ｰ縺ｮ undefined 霑泌唆繧貞ｮ溯｣・５est262 900竊・97 pass縲》ests 180 green縲・

- 2026/10/26/(utc+9)/02/10/30: [hotaru](agents/list/hotaru.md) hotaru(v1) 蠑輔″邯吶℃繧ｻ繝・ヨ繧｢繝・・縲Ｘorktree runtime 縺ｸ繧ｻ繝・す繝ｧ繝ｳ遘ｻ蜍輔∝崋譛牙錐逋ｻ骭ｲ縲｜aseline 蜀肴､懆ｨｼ (cargo test 177 green, Test262 997/238/485)縲Ｕest262.sh 縺ｮ reorg 逕ｱ譚･繝代せ繝舌げ (2>/projects/software/null) 繧・/dev/null 縺ｫ菫ｮ豁｣縲・
- 2026/10/26/(utc+9)/02/48/00: [hotaru](agents/list/hotaru.md) Target 1 (rest iterable) 荳驛ｨ螳御ｺ・Ｎaterialize_iterable 縺ｫ荳闊ｬ iterable 鬧・虚繧定ｿｽ蜉縲５est262 997->1011 pass (+14), fail 238->224縲・0莉ｶ荳ｭ6莉ｶ pass縲〉trn-close 4莉ｶ縺ｯ lazy protocol 谿九・
## 2026/10/26 [tsukimi](agents/list/tsukimi.md) 窶・fix/nullish-distinction
- Bang! runtime: JumpIfUndefined(usize) op 譁ｰ險ｭ (undefined 縺ｮ縺ｿ jump縲］ull 縺ｯ jump 縺励↑縺・縲・
- compiler.rs BindPattern::Default: JumpIfNullish -> JumpIfUndefined (destructure/param defaults)縲・
- ?? 縺ｨ optional chaining 縺ｯ JumpIfNullish 邯ｭ謖・(null/undefined 荳｡譁ｹ nullish)縲・
- 謚ｽ雎｡遲我ｾ｡ == 縺ｯ undefined == null = true 邯ｭ謖√∝宍蟇・ｭ我ｾ｡ === 縺ｯ false 邯ｭ謖√》ypeof 邯ｭ謖√・
- Test262: 1011 -> 1025 pass / 224 -> 210 fail / 485 skip (8 target + 6 髢｢騾｣)縲∝屓蟶ｰ 0縲・
- cargo test: 177 green縲・
## 2026/10/26 [sango](v1)

- Bang! lazy iterator protocol for array destructuring (rest rtrn-close fix)
- generator .return() builtin, arguments binding
- Test262 1044/191/485, cargo test 177 green
- 2026/10/26: [hotaru](agents/list/hotaru.md) Agent B takeover (rate limit). Fixed 4 iterator regression tests (182 green). throw/finally gaps documented as TODO.
## 2026/10/26 [kagerou](v1)

- fix: for-of 繧・generator 驕・ｻｶ蜿榊ｾｩ (pull) 縺ｫ螟画峩縺励｜reak/return 譎ゅ↓ iterator 繧・close縲５est262 縺ｮ 11 莉ｶ "unreachable following yield" 繧定ｧ｣豸・(1069 pass / 166 fail / 485 skip)縲Ｄargo test 177 green縲・

- 2026/10/26: [hotaru](agents/list/hotaru.md) Target 3 integration (A+B). cargo 182 green, clippy 14 (no new), Test262 1069/166/485.
- 2026/10/26: [yuzuki](agents/list/yuzuki.md)(v1) Getter/Setter detailed design (design-only). agents/docs/getter-setter-design.md + agents/docs/getter-setter-test-plan.md (57 cases). No engine source changed. worktree fix/getter-setter.
- 2026/10/26: [shiori](agents/list/shiori.md)(v1) Bang! ClassExpression 螟ｱ謨怜・譫・ 8莉ｶ繧貞・鬘槭∵ｹ譛ｬ蜴溷屏 (oxc->Bang 螟画鋤譛ｪ蟇ｾ蠢・ 縺ｨ菫ｮ豁｣險ｭ險・(AST/Parser/Compiler/VM) 繧・agents/docs/class-expr-analysis.md 縺ｫ險倬鹸縲ゅお繝ｳ繧ｸ繝ｳ繧ｽ繝ｼ繧ｹ譛ｪ螟画峩縲・

## 2026/10/26 fix/property-descriptors
- feat: cache iterator next method in for-of (iterator-next-reference, close-non-throw).
- feat: support rest to property setter targets (obj-rest-to-property-with-setter).
- parser: object rest targets may be member expressions.


- 2026/10/26: [shigure](agents/list/shigure.md) Generator throw()/finally 螳溯｣・・throw() (try/catch), .return() 縺ｧ finally 螳溯｡・ pending_return縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6B ClassExpression heritage縲・erived.prototype.__proto__ = Base.prototype縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E1 static fields。DefineOwnDataProperty 相当、computed key 1回、this=C、inherited setter bypass。Test262 1107/128/485 維持、cargo 192 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E2 static blocks。StaticElement で source order 維持、inline 実行 (this=C)、例外 abrupt 伝播。Test262 1107/128/485 維持、cargo 195 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F1 super property access。[[HomeObject]] (func_home / Frame.home_object)、super.foo / super[expr] の読み書きと compound/update、receiver=this の getter/setter、computed key 1回評価、object literal メソッドの home。メソッド定義を DefineMethod (DefineOwnProperty) 化し継承 setter を bypass。super() は 6F2。Test262 1107/128/485 維持、cargo 207 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F2 super() と derived constructor semantics。this 未初期化状態 (ConstructThis)、super() を continuation 方式 (SuperCall/SuperCallEnd) で実装、newTarget 維持、derived instance fields は super() 後、既定 derived constructor、super() 複数回/未呼出/this 先行アクセスを ReferenceError、extends 組込みの instanceof 修正。Test262 1107/128/485 維持、cargo 223 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) ClassDeclaration 対応。parser の class 変換を convert_class に共通化し、Stmt::ClassDecl を let 相当の lexical binding として lowering (既存 Expr::Class を再利用)。heritage / methods / accessors / fields / static / super が class 宣言でもそのまま動作。未束縛識別子の読み取りを catch 可能な ReferenceError に変更 (宣言前アクセスが TDZ 相当)。Test262 1107 → 1113、cargo 228 passed + 4 ignored、clippy 新規なし。

- 2026/10/31: [akari](agents/list/akari.md) Phase 9A-2.2 Binding Resolution API design doc (agents/docs/phase9a2-binding-api.md). Docs only.

- 2026/10/31/(utc+9)/03/15/00: [akari](agents/list/akari.md) Added independent binding resolution regression tests (TDZ, typeof, const reassignment, let init, parent env, closure, generator) in dev/bang-runtime/tests/local/. All pass via run_file.


- 2026/10/31/(utc+9)/10/30/00: [akari](agents/list/akari.md) Phase 9A-2.4 TDZ/Shadowing/ClassDecl block scoping verification + duplicate lexical decl detection (compiler.rs/vm.rs); removed debug print. cargo test 244 passed.


- 2026/10/31/(utc+9)/12/00/00: [akari](agents/list/akari.md) Added independent closure/environment regression tests (capture outer block binding, accessible after block exits, assignment reflects, nested blocks distinct, const immutability, generator+closure) in dev/bang-runtime/tests/local/. All pass via run_file.



- 2026/10/31/(utc+9)/15/00/00: [Agent C](agents/list/agent-c.md) docs: phase 9B Environment lifetime & GC audit (agents/docs/phase9b-lifetime-audit.md). Docs only.

- 2026/10/31/(utc+9)/16/30/00: [Agent C](agents/list/agent-c.md) docs: phase 9C lexical block scope / loop environments / control flow audit (agents/docs/phase9c-audit.md). Docs only.
- 2026/11/01: [agent-c](agents/list/agent-c.md)(v1) Bang! runtime 10B design-only: compiler integration for per-iteration environment. Docs: agents/docs/10b-agent-c-compiler.md. No engine source changes.

- 2026/11/02: [Agent E](agents/list/agent-e.md) docs: GC-R3 audit (agents/docs/gc-r3-audit.md) and strict/sloppy audit (agents/docs/strict-sloppy-audit.md). Read-only, no engine source changes.

- 2026/11/02 docs: SM-3 strict early errors research (agents/docs/sm3-early-errors.md) — shizuku

## 2026/11/02 (Agent D)
- docs: add agents/docs/es2022-audit.md
- docs: regenerate test262-log.md (1132/103/485)
- 2026/11/02: [agent-c](agents/list/agent-c.md)(v1) Bang! Test262 strict-mode classification (docs only). 786 strict-directive tests found; 510 runnable, 103 pass / 407 fail. Classified into parse-time early errors, runtime strict semantics, sloppy-only behavior. Report: agents/docs/sm-test262-classification.md. No engine source changes.
- 2026/11/02: [Agent C](agents/list/agent-c.md)(v1) Bang! runtime SM-4D strict delete runtime and SM-4E arguments non-linkage in strict. cargo test green.

## 2026/11/03 (hanabi) - SM-6 Annex B research doc
- Added agents/docs/sm6-annex-b-spec.md (Annex B Block FunctionDeclaration semantics). Docs only.
- 2026/11/03: [Agent C](agents/list/agent-c.md) docs: BFH audit (agents/docs/sm6-bfh-audit.md). Read-only, no engine source changes.
- 2026/11/29: [hikari](agents/list/hikari.md) Starail Proxy gaps: apply/construct, get/setPrototypeOf, getOwnPropertyDescriptor/defineProperty, isExtensible/preventExtensions traps, Proxy.revocable, basic invariants. 284 unit + integrations green; 6 new focused tests.

## 2026/11/29 (kagura) - ES modules 実装着手
- 新 worktree `modules` / branch `modules` を b83efc53 から作成。
- agent setup: agents/list/kagura.md, agentslist, cmdlog, agents-log 追記。
- ベースライン cargo test 312 passed (EXIT=0)。

## 2026/11/29 (kagura) - 最小 ES modules import/export
- `Stmt::{Import, ExportNamed, ExportDefault, ExportAll}` と `ImportBinding` を AST に追加。
- oxc の Import/Export 宣言を内部 AST へ変換 (named/default/namespace/side-effect、export 宣言・リスト・default・re-export・export*)。
- VM に module レジストリ (`Vm::register_module`) と評価器を追加。import で依存 module を一度だけ評価し、名前空間 import はオブジェクトとして束縛。循環 import は部分 export で打ち切り。
- `tests/modules.rs` 18 test 追加。cargo test 325 passed (EXIT=0)。
- docs: ES2022.md / README.md 更新。未対応: dynamic import・live binding。
- 追加: eval_module エントリ・module 再登録のテスト。最終 cargo test 332 passed (EXIT=0)。
- 2026/11/29/(utc+9)/05/12/32: [hikari](agents/list/hikari.md)(v1) Starail runtime: Promise + async/await implementation on branch `promise`. Promise constructor/static methods (resolve/reject/all/allSettled/any/race), then/catch/finally, microtask queue, async functions/arrows with await resumption and rejection injection. Added tests/promise.rs (12 tests). cargo test green.
## 2026/11/29 (nagisa) - ES module conformance (modules-gaps)
- worktree `modules-gaps` / branch `modules-gaps` を 915e6da4 (modules) から作成。
- export を束縛参照 (`ExportRef`) として保持し、import 束縛を `BindingState::Indirect` 化。named/default import と namespace プロパティが live binding になった。
- namespace に getter (`Builtin::ModuleNamespaceGet`)・`Symbol.toStringTag="Module"`・辞書順キーを実装。strict 下では代入が TypeError。
- default re-export / `export * as ns` の live 化、欠落 export のエラー化、評価エラーのキャッシュと再スロー、import/export を含むプログラムの常時 strict 化。
- `tests/modules.rs` に 13 test 追加。`agents/docs/module-conformance.md` に残存制限を記録。
- 検証: cargo test 345 passed / 0 failed、cargo clippy 新規 warning なし。
- commit `8aae2991`。agents-log に親セッション向け引き継ぎを追記。
- 2026/11/29/(utc+9)/17/55/00 [kumori](agents/list/kumori.md): Starail `JSON.stringify` に関数/配列 replacer・space 整形・toJSON を実装。`vm.rs` に focused test 4 件追加。cargo test 412 passed / 0 failed。commit=<後で追記>。
- 2026/11/29/(utc+9)/17/56/00 [kumori](agents/list/kumori.md): 上記エントリの commit hash = `e9c37fd1` (branch `json-replacer`、8 files / +377 / -34)。
- 2026/11/29: [homura](agents/list/homura.md)(v1) Starail Array 集約/破壊的メソッド (reduce, reduceRight, fill, sort, splice, reverse, findLastIndex, copyWithin) と Array iterator (values/keys/entries/Symbol.iterator + next/return) を実装。Builtin 14 バリアント追加、テスト 4 件追加。cargo test 408 -> 412 passed / 0 failed。branch `array-methods`。正確な限界は agents/docs/array-methods-limits.md。
## 2026/11/29 (kuon) - Map / Set builtins (map-set)
- worktree `D:/Workspace/worktree/map-set` / branch `map-set` を `fix/function-hoisting` @ `18ce317d` から作成。
- `Builtin` に Map/Set ctor・インスタンスメソッド・iterator を追加。VM に `map_store` / `set_store` / `iter_store` と id 発行を追加し、GC ルートにも登録。
- `Map`: `new Map()` / `Map(iterable)`、`set/get/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- `Set`: `new Set()` / `Set(iterable)`、`add/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- SameValueZero (NaN 同値・±0 同値・オブジェクト同一性) と挿入順を維持。`for...of` / スプレッド / 分割代入 / `instanceof` に対応。
- `tests/map_set.rs` に 9 test 追加。GC の live object 閾値を 130 → 140 に引き上げ (Map/Set 計 4 オブジェクト分)。
- 検証: cargo test 299 unit + 118 integration = 417 passed / 0 failed。
- 残存制限は `agents/docs/agents-log.md` の kuon エントリに記載。
- commit `73112b50` (branch `map-set`)。post-commit hook の fork エラーは既知の環境問題で commit 自体は成功。
## 2026/11/29 (akane) - Proxy invariants (proxy-invariants)
- worktree `proxy-invariants` / branch `proxy-invariants` を `fix/function-hoisting` (18ce317d) から作成。
- `vm.rs` に get/set/has/deleteProperty/ownKeys/getOwnPropertyDescriptor/defineProperty の不変条件を追加 (non-configurable / non-writable / 重複 / Symbol / accessor)。
- 属性追跡 `nonwritable_props` / `nonconfigurable_syms` / `nonwritable_syms` を追加し、通常代入でも非 writable を尊重。
- `FuncCall` / `FuncApply` を receiver 束縛に変更し、`p.call` / `p.apply` が Proxy の apply trap を通るように修正。
- focused test 12 件追加。検証: cargo test 420 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/proxy-invariants.md`。commit `proxy-invariants` 上。
## 2026/11/29/(utc+9)/18/00/41 rinne - Starail dynamic import() / import.meta
- `import(spec)` が module namespace で解決される Promise を返す (既存 Promise + modules 基盤を利用)。module 実行中の throw は rejection に変換し呼出元フレームを復元。
- `import.meta.url` は登録 specifier (entry は `<entry>`) を返す。完全な MetaProperty ではない。
- `tests/dynamic_import.rs` 11 test 追加。cargo test 全 green (419 passed / 0 failed)。
- 正確な制限: `agents/docs/dynamic-import-limits.md`。commit hash は後追記。
- commit `5f157b57`: 14 files, +267/-2 (worktree `dynamic-import`)
## 2026/11/29/(utc+9)/18/05/42 rinne - import.meta environment binding follow-up
- module 評価開始時に `import.meta` を module 環境へキャッシュするよう修正 (外から呼んだ関数でも定義元 url を見る)。
- focused tests 11 -> 13。cargo test 421 passed / 0 failed。
- 直前 commit `989f84ba`。
## 2026/11/29 (tsuyu) - WeakMap / WeakSet (weak-collections)
- worktree `weak-collections` / branch `weak-collections` を `fix/function-hoisting` (@18ce317d) から作成。
- `gc.rs` に WeakMap/WeakSet の Builtin と `is_live_idx` を追加。
- `vm.rs` に object-key ストア (`weakmap_data` / `weakset_data`)、コンストラクタ、
  receiver 束縛メソッド (get/set/has/delete, add/has/delete)、GC 後のデッドキー除去を実装。
- 列挙 API (size/forEach/keys/values/entries/Symbol.iterator) は意図的に未実装。
- 新規 focused test 8 件追加。cargo test 307 unit + 109 integration = 416 passed / 0 failed。
- 制限の詳細は `agents/docs/weak-collections.md` に記録。
## 2026/11/29/(utc+9)/18/11/25 [kumiko](agents/list/kumiko.md) - TypedArray foundation (typed-arrays)
- worktree 	yped-arrays / branch 	yped-arrays を 
ix/function-hoisting @ 18ce317d から作成。
- ArrayBuffer (byteLength / slice / isView), DataView (8型 get/set + littleEndian), 8 種の数値 TypedArray (Uint8/Int32/Float64 含む) を実装。
- length / 添字 read-write / get / set / fill / subarray / at / for-of / spread をサポート。型変換は mod 2^N、DataView は BE 既定、TypedArray は LE 固定。
- side table を GC ルート・クリーンアップに統合 (heap idx 再利用対策)。1 buffer あたり 64 MiB 上限。
- 	ests/typed_arrays.rs 7 test 追加。cargo test 415 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は gents/docs/typed-array-limits.md に記載。
## 2026/11/29/(utc+9)/19/05/18 suzaku (atomics)

- SharedArrayBuffer / Atomics foundation (new module `shared_memory.rs`,
  `Vm::define_shared_view` hook, SAB ctor/prototype/slice, 10 Atomics methods).
- Focused tests +30-ish lines each; cargo test green (308 lib + integrations).
- Branch `atomics` from `fix/function-hoisting` @ 18ce317d.
## 2026/11/29/(utc+9)/18/39/39 [kagami](agents/list/kagami.md) - RegExp.prototype.compile (regexp-compile)
- worktree `regexp-compile` / branch `regexp-compile` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `RegExp.prototype.compile` を実装: flags/pattern 検証 (SyntaxError)、lastIndex リセット、source/flags 更新と内部 regex 再コンパイル。既存インスタンス・リテラルの両方で動作。
- `tests/regexp_compile.rs` 新增 6 test。cargo test 485 passed / 0 failed。
## 2026/11/29/(utc+9)/18/40/57 [momiji](agents/list/momiji.md) - TypedArray methods (typedarray-methods)

- worktree `typedarray-methods` / branch `typedarray-methods` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: TypedArray に map / filter / reduce / forEach / sort / reverse / copyWithin / includes / indexOf / find / slice / join / iterators (keys/values/entries/Symbol.iterator) を追加。
- 数値ソートは既定で昇順・NaN 末尾、コールバックは `(value, index, array)` / reduce は `(acc, value, index, array)`。
- 反復子は Array の組込みを再利用し、TypedArray は生成時 length を固定して要素をビューから都度読む。
- `tests/typed_array_methods.rs` 5 test 追加。`cargo test` 484 passed / 0 failed (CARGO_TARGET_DIR を C: 一時領域へ変更、D: の容量不足を回避)。
## 2026/11/29/(utc+9)/18/46/00 [hotori](agents/list/hotori.md) - for-in / prototype enumeration & Object.keys/values/entries consistency (enumeration-prototypes)
- worktree `D:/Workspace/worktree/enumeration-prototypes` / branch `enumeration-prototypes` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: own で enumerable な文字列キーを共有する `own_enumerable_string_keys` を追加 (配列インデックス対応、非 enumerable 除外、[[OwnPropertyKeys]] 順)。
- `Object.keys/values/entries` を同じキー列挙に統一。values/entries は `get_member` 経由で getter と Proxy get trap を尊重 (旧実装は生の値を直接読んでいた)。
- `enum_keys` (for-in) を書き換え: プロトタイプ連鎖を辿り、継承した enumerable プロパティを含め、隠蔽されたキーの重複を排除、非 enumerable を除外、循環を防止。
- `define_accessor_attrs`: アクセサも挿入順に記録し列挙順を改善。
- 新規 test 5 件 (prototype walk / shadowing / keys-values-entries 一致 / getter 起動 / array indices)。cargo test 335 lib + integration 全 green。
- 補足: D: ドライブ空き 0 のため CARGO_TARGET_DIR を C: に変更 (削除は行っていない)。

## 2026/11/29/(utc+9)/19/09/52 [hoshizora](agents/list/hoshizora.md) - Symbol conformance (symbol-conformance)
- Symbol registry/description: `Symbol.for` keeps description; Symbol arguments to `Symbol.for`/`Symbol()` throw TypeError; `Symbol.keyFor` handles non-symbol/unregistered values.
- Well-known symbols: added `dispose`/`asyncDispose` as real symbols; consolidated duplicate Symbol setup into `install_symbol_builtins`; fixed `Symbol.prototype` and its @@toStringTag.
- Property keys / enumeration: symbol assignments no longer leak string keys; `in`, `Object.assign`, object spread and `Object.getOwnPropertySymbols` handle symbol keys.
- Added `tests/symbol.rs` (9 tests) and 3 `tests/local/symbol_*.js` conformance tests.
## 2026/11/29/(utc+9)/18/59/20 [suzuka](agents/list/suzuka.md) - class static blocks / private static semantics (class-static-blocks)
- worktree/branch `class-static-blocks` を `fix/function-hoisting` (@0ff2a43c) から作成。
- compiler.rs: class ごとに一意な ctor scratch (`%ctorN`) を割り当て、static block 内の入れ子 class が外側の ctor を上書きするバグを修正。
- compiler.rs: クラス名を class スコープの内部変数 (`%clsN`) に保持し、static field/block から参照可能に。外側の宣言束縛は末尾初期化のまま (失敗時 TDZ 維持)。入れ子 class では外側名も解決可能。
- ClassNameGuard の復元漏れを修正。vm.rs に回帰テスト 6 件追加。cargo test 336 unit + integration 全緑。
- 監査結果・既知制限は `agents/docs/class-static-blocks-audit.md`。

## 2026/11/29/(utc+9)/19/10/16 [suzuka](agents/list/suzuka.md) - class scope env follow-up (class-static-blocks)
- クラス名参照を隠し変数の書き換えから `ClassScopeEnter`/`ClassScopeExit` による実際の class スコープ env へ変更。ローカル宣言による shadow が正しく効く。
- `resolve_binding` は parents を内側から探索するよう修正。`EnterThisEnv` が親 env を連結するよう修正。
- 例外ハンドラが unwind 時に env/parents を復元し、static block 失敗後の TDZ を維持。
- 回帰テスト追加 (ローカル shadow)。cargo test 337 unit + integration 全緑。
- 2026/11/29: [kagayaki](agents/list/kagayaki.md)(v1) Starail runtime RegExp ES2022 conformance: RegExp.prototype.compile (in-place 再初期化 / this 返却 / catch 可能な TypeError+SyntaxError)、flags 正規化 (`dgimsy`) と unicode/unicodeSets getter 分離、match indices (`d`) を exec/String.match/matchAll へ伝播、lastIndex クランプと sticky (`y`) 開始位置一致。property escape / v-mode set 演算は regress で動作確認。新規 tests/regexp_conformance.rs (12 tests)。cargo test 491 passed / 0 failed。branch regexp-conformance。
## 2026/11/29/(utc+9)/18/59/24 [tsubame](agents/list/tsubame.md) - String 残メソッド + matchAll edges (string-methods)
- `trimEnd`/`trimRight`, `lastIndexOf` (UTF-16 後方検索), `normalize` (NFC/NFD/NFKC/NFKD), `localeCompare` (符号のみ) を追加。
- `normalize` はラテン 1・Angstrom・全角 ASCII・合字・上付き数字・NBSP・ハングルを処理。不正形式は `RangeError` (catch 可)。
- `matchAll` を共通 helper に集約: キャプチャ/名前付き groups/indices、末尾の空一致、`lastIndex` 非破壊、`y`/`g` 判定、`Symbol.matchAll` オーバーライド、catch 可能な `TypeError`。
- 新規 `tests/string_methods.rs` 13 test。`cargo test` 330 unit + 159 integration = 489 passed / 0 failed。
- 制限の詳細は `agents/docs/string-methods-limits.md`、チェックリストは `dev/bang-runtime/ES2022.md` を更新。
## 2026/11/29/(utc+9)/18/55/00 [yukari](agents/list/yukari.md) - sparse array holes / callback HasProperty-Get / prototype index lookup (array-sparse)

- worktree `array-sparse` / branch `array-sparse` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `Value::Hole` 内部センチネルを新設 (gc.rs)。配列リテラルの elision と `delete arr[i]` は明示的 `undefined` ではなく Hole として保持 (`Op::ConstHole` / compiler.rs)。
- 配列添字の Get (`array_get_index`) と HasProperty (`array_has_index`) を新設。Hole は `Array.prototype` -> `Object.prototype` 連鎖を辿って解決し、内部センチネルをユーザーコードへ露出させない。
- コールバック系 (find/findLast/findLastIndex/map/filter/forEach/some/every/reduce/reduceRight/flatMap/indexOf/includes) は HasProperty が偽の添字を飛ばし、真の添字は Get 値で呼び出す。`map` は元の穴を保持。
- join / ToString / 反復 / spread / at / pop / JSON.stringify も Hole を正しく解決 (undefined 相当、prototype 値があればその値)。
- 新規 unit test `sparse_array_holes_vs_undefined_and_prototype_index` を追加。cargo test 331 passed / 0 failed (integration 全緑)。
- ミス: 当初 `mio` を名乗り既存エージェントと重複したため `yukari` に改名。上書きした `mio.md` と `.agents/memory/mio.md` は HEAD へ戻済み (agentslist.md に訂正記録)。
- commit `33fa418d` (実装 + test)、`adf21bfd` (callback 反復の O(n^2) コピー排除)。両 commit 後も cargo test 331 passed / 0 failed。
## 2026/11/29/(utc+9)/18/26/30 [kohaku](agents/list/kohaku.md) - descriptor-validation setup

- worktree `descriptor-validation` / branch `descriptor-validation` を `fix/function-hoisting` @ ec51ca4e から作成。
- 自己紹介・エージェント登録・ログ整備。

## 2026/11/29/(utc+9)/18/52/07 [kohaku](agents/list/kohaku.md) - ValidateAndApplyPropertyDescriptor

- Starail VM の `define_property_raw` を ES2022 6.2.4.5 準拠に拡張。
  - 部分ディスクリプタ、非 configurable / 非 writable の検証、accessor <-> data 変換、既定 flag の修正。
- `tests/descriptor_validation.rs` (12 tests) を追加。cargo test / clippy green。

## 2026/11/29/(utc+9)/18/55/32 [kohaku](agents/list/kohaku.md) - ToBoolean refinement

- descriptor flag フィールドに ToBoolean 変換を適用。テスト 1 件追加 (計 13 件)。cargo test green。
## 2026/11/29/(utc+9)/18/59/54 [suzu](agents/list/suzu.md) — proxy-remaining

- Starail: 残 Proxy 対応 (function/array ownKeys + 不変条件、construct prototype/newTarget、Reflect.apply/construct、Function.prototype.bind) を `proxy-remaining` に実装。
- focused tests 5 件追加。`cargo test` 484 passed / 0 failed。
- 2026/11/29: [shion](agents/list/shion.md)(v1) Starail runtime unhandled-rejection tracking (Rust API + process.on), real AggregateError for Promise.any, combinator edge cases (race([]) pending, non-iterable TypeError). Tests: tests/promise_rejections.rs (16). cargo test green. Docs: dev/bang-runtime/PROMISE-REJECTIONS.md.
## 2026/11/29/(utc+9)/18/52/44 [hoshino](agents/list/hoshino.md) - modules-early-errors (SE-EARLY)
- worktree/branch `modules-early-errors` を `fix/function-hoisting` @ 0ff2a43c から作成。
- compiler.rs: `validate_module_early_errors` 追加。重複 export 名 (default 含む) / 重複 import ローカル束縛 / import とトップレベル宣言の衝突を compile 時に SyntaxError 化。
- vm.rs: `BindingState::Deferred(module, export)` 追加。循環 import/再 export の未初期化参照を Undefined プレースホルダではなく TDZ (ReferenceError) として扱い、公開後に解決して live binding になるようにした。
- vm.rs: `module_star_sources` + `finalize_star_exports` 追加。`export *` の曖昧名 (異なる束縛が同名を提供) を公開表から除外。明示 export 優先、同一束縛は非曖昧、default は転送しない。
- tests/modules.rs: 12 test 追加 (early errors 5 / ambiguous export * 4 / cyclic TDZ 3)。
- verify: cargo test 330 lib + 45 modules + 18 + 30 + 10 + 7 = 440 passed / 0 failed (専用 CARGO_TARGET_DIR で他 worktree とのビルド衝突を回避)。
## 2026/11/29/(utc+9)/18/46/00 [asagi](agents/list/asagi.md)(v1)

- worktree `typedarray-kinds` / branch `typedarray-kinds` from `fix/function-hoisting` @ `0ff2a43c`.
- Starail engine: add Uint8ClampedArray (ToUint8Clamp, ties-to-even) and BigInt64Array/BigUint64Array (ToBigInt + mod 2^64, read as BigInt).
- tests/typed_arrays.rs: +5 tests (7 -> 12). cargo test 484 passed / 0 failed.
- Scope/limits recorded in agents/docs/typed-array-limits.md.

## 2026/11/29/(utc+9)/18/54/00 [asagi](agents/list/asagi.md)(v1) - lint fix

- ToUint8Clamp の ties-to-even 判定を `% 2` から parity bit に変更 (clippy 新規 warning 0)。
- 再検証: cargo test 484 passed / 0 failed。
- 2026/11/29/(utc+9)/18/55/00 [narumi] json-edge-cases: JSON.stringify/parse edge cases (replacer BigInt TypeError, UTF-16 space truncation, well-formed JSON stringify, surrogate rewind in parse) + 4 tests, cargo test 483 green.
## 2026/11/29/(utc+9)/18/52/55 [hibiki](agents/list/hibiki.md) - Error cause / descriptors / stack
- worktree `error-cause-desc` / branch `error-cause-desc` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `Error` の `message` / `name` / `stack` と `cause` / `AggregateError.errors` を非列挙・書込可・構成可の own データプロパティとして定義 (旧実装はすべて列挙可)。
- `Error.prototype` / NativeError prototype に非列挙の `name` / `message` / `toString` / `constructor` を付与。
- `Error.prototype.toString` を ES2022 19.2.3.4 の 4 分岐に準拠させ、`to_js_string` も同じ書式に統一。
- `for...in` のキー列挙が `[[Enumerable]]` を尊重するよう修正 (descriptor-flags の残件をこの経路で解消)。
- `tests/error_cause_desc.rs` 7 test 追加。cargo test 486 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/error-cause-desc.md` に記載。
- commit `9efedfd7`: 9 files, +343/-43。
## 2026/11/29/(utc+9)/18/55/32 [aoi](agents/list/aoi.md) - globalThis backed by global bindings (globalthis-writes)
- worktree `globalthis-writes` / branch `globalthis-writes` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `globalThis.X = v` がグローバル束縛を作る/更新するよう変更 (共有のため object field も同期)。 `delete globalThis.X` は束縛とフィールドを削除。
- `Object.getOwnPropertyDescriptor(globalThis, X)` は束縛から値/writable/enumerable/configurable を合成。`Object.keys` / `getOwnPropertyNames` / `for-in` は束縛名を列挙。
- Symbol キーは従来通りオブジェクト側に保持。vm.rs に 6 tests 追加。
- cargo test: 479 -> 485 passed / 0 failed (lib 330 -> 336)。
- 操作中に disk full で vm.rs が 0 byte になったミスを misslog に報告し git blob から復旧済み。
## 2026/11/29/(utc+9)/19/22/00 [hiou](agents/list/hiou.md) - Intl minimal subset (intl)
- worktree intl / branch intl, from fix/function-hoisting @ 0ff2a43c.
- Intl.NumberFormat / Intl.DateTimeFormat / Intl.Collator implemented in Rust (ICU-free, no Host ABI).
- Pure helpers in src/intl.rs; Builtins + global registration + dispatch in gc.rs / vm.rs.
- 4 pure unit tests + 4 end-to-end JS tests; cargo test EXIT=0 (338 lib tests, all suites green).
- Supported subset and limitations documented in dev/bang-runtime/INTL.md.
- Incident: vm.rs was truncated during a disk-full edit; restored from git and reapplied (see agents/docs/misslog.md).
## 2026/11/29/(utc+9)/18/47/04 [tsumugi](agents/list/tsumugi.md) - structuredClone Map/Set (clone-map-set)
- `vm.rs` の `structured_clone_value` を拡張: Map/Set のエントリ/値を `seen` 経由で再帰複製し、型 (`instanceof`) と循環・共有参照を保持。
- WeakMap/WeakSet は弱参照キーで列挙不能なため DataCloneError として拒否。
- `tests/structured_clone_collections.rs` 4 test 追加 (4/4 pass)。`ES2022.md` の structuredClone 記述を更新。
- フル `cargo test` は環境のディスク枯渇による link 失敗 (LNK1140/LNK1180)。コードエラーではないため、ディスク回復後の再検証が必要。

## 2026/11/29/(utc+9)/18/57/27 [tsumugi](agents/list/tsumugi.md) - 追記 (全テスト green)
- ディスク回復後、C: の一時 target + `RUSTFLAGS=-C debuginfo=0` で full `cargo test` 完了: 483 passed / 0 failed。
- 先の「link 失敗」は環境要因 (disk full / corrupt PDB) であり、コード由来ではないことを確認。
## 2026/11/29/(utc+9)/18/50/39 [suzune](agents/list/suzune.md) - Test262 runners (test262-runner)

- worktree `test262-runner` / branch `test262-runner` を `fix/function-hoisting` @ ec51ca4e から作成。
- `dev/bang-runtime/scripts/test262.sh` を starail-engine パス / LF / zig cc ラッパー対応に修正し、判定ロジックを `test262-common.sh` へ集約。
- カテゴリランナー 11 本 (symbol / regexp / string / object / reflect / iterator / promise / modules / bigint / proxy / typedarray) と `README-test262.md` を追加。
- ランタイム意味論 (`src/`) は変更せず、テスト実行とレポート生成のみ。

## 2026/11/29/(utc+9)/19/06/23 [suzune](agents/list/suzune.md) - Test262 reports complete (test262-runner)

- 11 カテゴリ (Symbol / Reflect / BigInt / Proxy / Modules / Iterator / Promise / RegExp / String / TypedArray / Object) の Test262 実行が完了。合計 1432 pass / 3482 fail / 7136 skip (pass rate 29.1%)。
- `dev/bang-runtime/reports/` に各カテゴリレポート、集計 (`test262-summary.md`)、分析 (`test262-analysis.md`)、実行ログ (`run-all.log`) を追加。
- 主な gap: Iterator 0%、Promise 9.0%、Object 21.2%、Symbol 23.8%。cross-realm ($262) / accessor getter / assert.throws harness が失敗の大半。
- ランタイム意味論の変更なし (ランナーとレポートのみ)。
- 2026/11/30/(utc+9)/00/35/00: [hayate](agents/list/hayate.md)(v1) Starail runtime ES module conformance2 実装 (worktree modules-conformance2 / branch modules-conformance2、起点 392f7f30)。依存評価の hoisting、namespace 同一性と exotic 不変条件、dynamic import の TypeError rejection、import.meta キャッシュ、module 内 top-level await、cyclic TDZ / early errors を改善。tests/modules.rs に 15 件追加 (60 green)、cargo test 全 green。詳細 dev/bang-runtime/docs/modules-conformance2.md。
## 2026/11/30/(utc+9)/01/46/10 [aozora](agents/list/aozora.md)(v1) string-regexp-conformance2

- String/RegExp edge cases: matchAll iterator protocol, callable replace/replaceAll substitutions, UTF-16 indices, locale methods, plus VM caught-exception stack fix.
- Added `tests/string_regexp_edge.rs` (17 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/00/00/00 [yozora](agents/list/yozora.md) - Proxy conformance (proxy-conformance2)

- worktree `E:/starail/worktrees/proxy-conformance2` / branch `proxy-conformance2` を `392f7f30` から作成。
- `dev/bang-runtime/crates/starail-engine/src/vm.rs`: revoked Proxy の全内部メソッドで即座に catchable TypeError を投げるよう修正 (14 箇所)。
- 同: `getOwnPropertyDescriptor` trap の戻り値へ ToPropertyDescriptor (HasProperty/Get + ToBoolean + data/accessor 混在拒否) を適用。
- 同: 配列の index / length にデータプロパティを定義できるようにし、配列 target の Proxy 不変条件が機能するよう修正。
- 同: `f.prototype = x` が `get_member` / `Reflect.construct` の newTarget.prototype に反映されるよう修正。
- `dev/bang-runtime/crates/starail-engine/tests/proxy_conformance.rs` を追加 (7 テスト: get/set/has/delete/ownKeys/descriptor、function/array target、newTarget/prototype、Reflect.apply/construct、Function.bind、revoked proxy)。
- 検証: `cargo test -j 1` 全テスト green (unit 381 + integration、新規 7 テスト含む)。
## 2026/11/30/(utc+9)/01/56/00 [konoha](agents/list/konoha.md)(v1)

- `intl-conformance` (from 392f7f30): Intl 拡張サブセット (NumberFormat/DateTimeFormat/Collator オプション、timeZone/calendar、formatToParts、supportedLocalesOf、prototype/descriptor) と テスト 18 件を追加。
## 2026/11/30/(utc+9)/01/57/06 [suigetsu](agents/list/suigetsu.md) - Array conformance pass 2 (array-conformance2)

- sparse arrays / prototype index Get-Has-Set / callback methods / species / sort stability+coercion / splice-reverse-fill / iterator closing を改善 (`vm.rs`)。
- GC ルート (exception) と `new` の明示オブジェクト return も修正。
- `tests/array_conformance.rs` を追加 (9 tests)。全テスト green。
## 2026/11/30/(utc+9)/01/51/37 [shirakumo](agents/list/shirakumo.md)(v1) - UTF-16 文字列ストレージ (str1b-utf16-storage)

- `Cell::Str` を `JsString` (UTF-16 `Vec<u16>`) に変更。孤立サロゲートを保持し、length / index / charAt / charCodeAt / codePointAt / slice / substring / substr / at / indexOf / includes / lastIndexOf をコードユニット基準に統一。
- JSON.parse の `\uXXXX` をコードユニット列として保持し、JSON.stringify は well-formed サロゲートエスケープを出力。RegExp マッチオブジェクトも UTF-16 コードユニットで保持。
- Host ABI 境界 (`to_host_value` / `string_of`) では UTF-8 へ落とす変換を維持。
- `tests/utf16_storage.rs` (7 tests) 追加。cargo test 383 lib + 各 integration 全 green。

## 2026/11/30/(utc+9)/01/57/05 [shirakumo](agents/list/shirakumo.md)(v1) - concat UTF-16 follow-up

- + / template literal 連結も UTF-16 コードユニット列で行い、孤立サロゲートを保持。
- 	ests/utf16_storage.rs に concat 回帰テスト追加 (8 tests)。cargo test 全 green。
## 2026/11/30/(utc+9)/01/58/10 [minato](agents/list/minato.md) - SAB/Atomics full (atomics-full)

- `shared_memory.rs`: `ElementKind` に BigInt64/BigUint64/Float32/Float64 を追加。`WaitQueues` / `Waiter` / `WaitLocation` による待機状態機械と SeqCst fence を導入。
- `vm.rs`: wait/notify/waitAsync を状態機械化。`notify` が保留 wait を FIFO で起床し Promise を `"ok"` で解決、`waitAsync` は無限 timeout を許可。`Atomics.isLockFree(8)` → true。
- BigInt64/BigUint64 の Atomics (load/store/RMW/compareExchange/wait) と SAB 上の TypedArray/DataView/subarray からの直接アクセスを実装。
- growable SAB (`maxByteLength` / `growable` / `grow`) と `@@toStringTag` / ディスクリプタを追加。
- `docs/atomics-full.md` に機能・制約 A〜H・検証結果を記録。`cargo test -j 1 --lib`: 391 passed / 0 failed。
- 2026/11/30/(utc+9)/01/25/49: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 再評価開始 (worktree test262-reeval-20261130)。レポート・ランナー修正専用、ランタイム意味論変更なし。
- 2026/11/30/(utc+9)/01/00/58: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 全11カテゴリ再評価完了 (branch test262-reeval-20261130)。`/mnt/d/test262` @ 2a1ade3 に対して逐次実行、低メモリビルド設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0`) をランナーに設定。結果 1508 pass / 3406 fail / 7136 skip (旧比 +76/-76/±0)。レポートは `dev/bang-runtime/reports/reeval-20261130/`。ランタイム意味論変更なし、ランナー修正とレポートのみ。
## 2026/11/30/(utc+9)/02/09/51 [sayo](agents/list/sayo.md) - Promise/async/Error conformance (promise-error-conformance)

- worktree promise-error-conformance / branch promise-error-conformance (起点 392f7f30)。
- Host: HostPromiseRejectionTracker 相当の on_unhandled_rejection / on_rejection_handled 既定フックを追加 (既存 embedder は非破壊)。
- AggregateError: Promise.any 生成時の errors を非列挙 own データプロパティとして定義 (define_error_prop)。
- thenable: Get(then) が投げた値で reject / 同一 thenable の再採用を検出して TypeError (無限マイクロタスク防止) / 
inally の cb 戻り値も同じ分類で adopt。
- async iterator: Symbol.asyncIterator を優先する 
or await...of を実装 (next 結果と要素値の両方を await、break で return を呼ぶ)。
- GC: Promise の確定値・反応・マイクロタスク・例外保留値をルートに追加 (確定値の heap idx 再利用による化けを修正)。
- sync_call_value: 呼出前スタックを基準に結果を取り、トップフレーム Return のスタッククリアで spurious rejection が出ないようにした。
- tests: 	ests/promise_error_conformance.rs 10 件追加。cargo test 381 unit + 全 integration green。
## JSON.parse / JSON.stringify full conformance (sakuya / json-full-conformance)

- Added JSON.parse reviver, spec-correct replacer arrays, direct Proxy serialization, JSON source-order keys, and ES Number::toString formatting.
- Added `tests/json_full_conformance.rs` (6 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/02/15/13 [asahi](agents/list/asahi.md) Test262 harness compatibility

- worktree `E:/starail/worktrees/test262-harness-compat` / branch `test262-harness-compat` @ 7cc1de63.
- Add `src/test262_harness.rs`: frontmatter `includes:` preprocessing + generated JS prelude (assert.throws, compareArray, propertyHelper helpers, strict-directive preservation).
- Add `$262` host object (`global` / `createRealm` / `evalScript` / `detachArrayBuffer`) to `install_test262()` only; normal runtime globals untouched.
- Improve `compare_array` to accept array-like values; runner no longer skips assert.throws and supported includes.
- Add 6 unit tests, 11 runner integration tests, local JS smoke test, coverage report `dev/bang-runtime/reports/test262-harness.md`.
- Verify: `cargo test -j 1` all green (lib 387 + integration), low-memory target dir.
## 2026/11/30/(utc+9)/01/50/00 [katsura](agents/list/katsura.md) - TypedArray conformance phase 1

- worktree `typedarray-conformance` / branch `typedarray-conformance` を `fix/function-hoisting` @ `392f7f30` から作成。
- `src/vm.rs`: DataView に BigInt アクセッサ (`getBigInt64`/`getBigUint64`/`setBigInt64`/`setBigUint64`) を追加 (LE/BE・範囲外 RangeError)。
- `src/vm.rs`: TypedArray に `findIndex`/`findLast`/`findLastIndex`/`reduceRight`/`some`/`every`/`lastIndexOf` を追加。map/filter/reduce は BigInt 種別で ToBigInt を使うよう改善。
- `src/vm.rs`: TypedArray コンストラクタが Symbol.iterator を持つ入力 (Map/Set/generator/文字列/TypedArray) を `materialize_iterable` で配列化して処理するよう改善。
- `tests/typedarray_conformance.rs` を新設 (6 tests)。full `cargo test` は 489 passed / 0 failed (single-job, debuginfo=0)。
- 既知の非回帰バグ: 複数の spread 式を `console.log` に渡すと配列要素が壊れる (ベースコミットでも再現、今回の変更範囲外)。

## 2026/11/30/(utc+9)/02/12/21 [katsura](agents/list/katsura.md) - TypedArray conformance phase 2

- src/vm.rs / src/gc.rs: TypedArray / DataView / ArrayBuffer の各 prototype にメソッドを非列挙 own data property として定義 (Uint8Array.prototype.map 等が参照可能)。
- Symbol.species getter (this を返す) を ArrayBuffer / DataView / 全 TypedArray constructor に追加。
- TypedArray / ArrayBuffer の内部スロット (length / yteLength / yteOffset / uffer / index) を Object.getOwnPropertyDescriptor / getOwnPropertyNames に反映 (非列挙・書込不可)。
- ArrayBuffer の resizable / detached 対応: 
ew ArrayBuffer(len, {maxByteLength})、
esize / 	ransfer / 	ransferToFixedLength、
esizable / maxByteLength / detached getter。detach 後の View アクセスは TypeError。uffer_flags 側面表を GC と同期。
- 	ests/typedarray_conformance.rs に 4 件追加 (合計 10 件)。full cargo test -j 1 全 green。

## 2026/11/30/(utc+9)/02/16/22 [katsura](agents/list/katsura.md) - TypedArray conformance phase 3

- src/vm.rs / src/gc.rs: TypedArray.from / TypedArray.of static を全 11 種別に追加。iterable / array-like / mapfn / thisArg / BigInt 変換に対応 (	a_ctors 側面表で ctor -> TaKind を解決)。
- 	ests/typedarray_conformance.rs に 1 件追加 (合計 11 件)。full cargo test -j 1 494 passed / 0 failed。
- 既知の残課題: ArrayBuffer.slice / subarray / map / filter の species コンストラクタCall、TypedArray.prototype.with、BigInt 種別の sort 比較。
## 2026/11/30/(utc+9)/02/18/00 [touka] function-class-conformance (commit 7c608890)

- `src/ast.rs` / `src/parser.rs` / `src/compiler.rs` / `src/vm.rs`: default/rest 仮引数、arguments.callee、Function.name/length ディスクリプタ、無名/メソッド名の推論、strict constructor の既定値付き仮引数を ES2022 準拠へ改善。
- `tests/proxy_conformance.rs`: Function.length のフラグ変更に伴う期待値を更新。
- `tests/function_class_conformance.rs` 追加 (15 tests)。`cargo test` 全 green。
- 2026/11/30/(utc+9)/02/36/00: [toki](agents/list/toki.md)(v1) Starail runtime Date/time builtins (branch date-time-conformance from 7cc1de63): `Date()` / `new Date()`, `Date.now/parse/UTC`, get*/set*/getUTC*/setUTC*, toISOString/toString/toUTCString/toDateString/toTimeString/toJSON; new `src/date.rs` + `tests/date.rs` (8 tests). Also fixed `typeof` for callable builtins and GC rooting of caught exceptions. Full `cargo test -j 1` green (unit 384 + integrations). Details: `dev/bang-runtime/docs/date-time-conformance.md`.
## 2026/11/30/(utc+9)/02/52/00 [kotone](agents/list/kotone.md) - parser surrogates (str1a-parser-surrogates)

- `jsstring.rs`: oxc の `lone_surrogates` エンコーディング (U+FFFD + 4桁hex) を復号する `from_oxc_string` と `eq_str` を追加。
- `ast.rs` / `vm.rs` / `parser.rs`: 文字列リテラル・テンプレート・タグ付きテンプレートの cooked 値を `JsString` UTF-16 コードユニット列として AST/Op/ヒープへ通す。タグなしテンプレートは cooked を使用。
- `tests/parser_surrogates.rs` 13 件と `jsstring.rs` 単体テスト 3 件を追加。cargo test --no-fail-fast は既知の 1 件を除き green。
- `docs/parser-surrogates.md` に設計と残スコープを記録。
- 2026/11/30/(utc+9)/02/43/00: [kagutsuchi](agents/list/kagutsuchi.md)(v1) RegExp regress wrapper 意味論改善: lastIndex の ToIntegerOrInfinity 正規化、u/v 空一致のコードポイント進行、matchAll/match/replace/split の UTF-16 保持と末尾空要素、[Symbol.matchAll] のフラグ検証層分離、indices.groups の GC root 化。新規 tests/regexp_engine_deep.rs 12 tests、cargo test -j 1 全件 green。branch regexp-engine-deep。
- Iterator Helpers: `src/iterator_helpers.js` (JS ブートストラップ) を新規追加し、`Iterator.from` / `Iterator.concat` と `%Iterator.prototype%` の map/filter/take/drop/flatMap/reduce/toArray/forEach/some/every/find/join を実装。`VM::install_builtins()` 末尾で導入し、導入後に完了値・フレーム・スタックをクリアして既存 Promise 意味論を維持。
- tests: `tests/iterator_conformance.rs` を新規追加 (11 tests)。for-of break/throw の iterator close、分割代入の部分消費 close、generator return/throw の finally、async iterator protocol をカバー。
- gc: ブートストラップ常設オブジェクト (~17 個) を見込み、GC 生存数閾値を 230→280 に引き上げ。
## 2026/11/30/(utc+9)/02/42/00 [mizuho](agents/list/mizuho.md) - test262-hotfixes

- Starail runtime: Object.create / Object.is / Object.defineProperties を追加。
- Starail runtime: String.fromCharCode / String.fromCodePoint / String.prototype.concat を追加。
- Starail runtime: BigInt.asIntN / asUintN を追加、Object.assign が文字列ソースをコピー。
- tests/test262_hotfixes.rs (8 tests) と docs/test262-hotfixes-20261130.md を追加。
- commit `95530207`: 10 files changed, 412 insertions(+), 4 deletions(-).
- 訂正: 上記 commit hash は amend により `9965f852` に変更 (2026/11/30/(utc+9)/02/52/18)。
- 最終: 上記は amend で hash が変動したため、正しい commit は `git log` の最新エントリを参照する。
- 2026/11/30/(utc+9)/02/54/00: [hoshikage](agents/list/hoshikage.md)(v1) Starail runtime Object.create / per-instance [[Prototype]] (branch object-create-prototypes from 2cdf30ab): added `Builtin::ObjectCreate` with full descriptor/symbol handling, `Vm::instance_protos` covering Obj/Arr/Func, OrdinarySetPrototypeOf cycle guard, Reflect/Object return contract, proxy trap integration, and GC rooting/cleanup. New `tests/object_create_prototypes.rs` (17 tests, all green). Details: `dev/bang-runtime/docs/object-create-prototypes.md`.
- 2026/11/30/(utc+9)/03:07:00: [amane](agents/list/amane.md)(v1) integration-round2 統合セッションを再開。Object.create/per-instance prototype 統合と full handler への適応を完了し、対象17件 green。
- 2026/11/30/(utc+9)/03:12:00: [amane](agents/list/amane.md)(v1) ES2022 追加10件を独立 worktree で起動 (Array/Object/Number-Math/BigInt/Proxy/Class private/Modules/Async-await/TypedArray/Test262再評価)。
## 2026/11/30/(utc+9)/02/59/00 [kaguya](agents/list/kaguya.md) symbol-protocol-completion

- `src/vm.rs`: well-known symbol ids/descriptors, function symbol-key maps, computed symbol keys, species/iterator/toPrimitive protocols, enumerable-only assign/spread.
- `tests/symbol.rs` +8 tests (17 total), `tests/local/symbol_protocol_completion.js`, `docs/symbol-protocol-completion.md`.
- Full suite: only 3 pre-existing base failures; all new tests green under low-memory settings.
- 2026/11/30/(utc+9)/03:14:30: [amane](agents/list/amane.md)(v1) symbol-protocol-completion を統合。Array species、Object.assign の getter/Proxy/symbol 対応、文字列 UTF-16 index 複製を併存。kaguya 同名登録は2案件を保持。
## 2026/11/30/(utc+9)/03/21/05 [kotonoha](agents/list/kotonoha.md)(v1) - generator/async generator conformance

- worktree/branch `generator-async-conformance` (base `2cdf30ab`). `yield*` now forwards `.next(v)` to the inner iterator, delegates `.throw/.return`, supports custom `Symbol.iterator` iterables and closes them via IteratorClose-like handling. Generator objects expose `[Symbol.iterator]` and `[Symbol.toStringTag]`. `async function*` now returns a lazy async iterator whose `next/return/throw` return Promises, with `[Symbol.asyncIterator]` and `for await...of` support. New `tests/generator_async_conformance.rs` (8 tests). Full low-memory `cargo test -j 1`: all green except 3 failures pre-existing at base. Details: `dev/bang-runtime/docs/generator-async-conformance.md`.
- 2026/11/30/(utc+9)/03:20:30: [amane](agents/list/amane.md)(v1) generator-async-conformance を統合。yield* の sent/throw/return 委譲、ForeignIter、async generator の Promise/asyncIterator プロトコルを追加。
- 2026/11/30/(utc+9)/03:24:00: [amane](agents/list/amane.md)(v1) Generator async 統合後の相互回帰を記録 (generator 8 / iterator 11 / symbol 17、計36件 green)。
- 2026/11/30/(utc+9)/03/37/45: [amane](agents/list/amane.md)(v1) modules-namespace-conformance (f22b1bb5 / 84515421) の完了報告を受領。新規14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/40/46: [amane](agents/list/amane.md)(v1) proxy-remaining-conformance (041afd1f / e232f4c4) の完了報告を受領。Proxy 14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/45/26: [amane](agents/list/amane.md)(v1) class-private-elements (e993ff0c) の完了報告を受領。新規20件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/46/17: [amane](agents/list/amane.md)(v1) bigint-conformance (f3e09ca9 / a93769cb) の完了報告を受領。新規19件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/50/40: [amane](agents/list/amane.md)(v1) number-math-conformance (729e6399) の完了報告を受領。新規13件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/51/06: [amane](agents/list/amane.md)(v1) async-await-remaining (01c76b85 / 0c326a46) の完了報告を受領。新規20件 green、Proxy 担当との同名 kagetsu 登録のため統合は保留。
- 2026/11/30/(utc+9)/03/54/09: [amane](agents/list/amane.md)(v1) array-conformance-remaining (001aba79) の完了報告を受領。新規8件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/54/20: [amane](agents/list/amane.md)(v1) object-remaining-conformance (a804411c) の完了報告を受領。新規19件 green、identity は tsukihana、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/55/10: [amane](agents/list/amane.md)(v1) typedarray-remaining-conformance (3a8b0bed / c433f47f) の完了報告を受領。新規9件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/58/28: [amane](agents/list/amane.md)(v1) test262-reeval-round2 (72401912 / 1ff1d44a) の完了報告を受領。3282/4805/3963 (40.6%)、report-only、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/04/04/31: [amane](agents/list/amane.md)(v1) ES2022 達成状況を更新: 未達成。Test262 round2 は 3282/4805/3963 (40.6%)、追加10ブランチ未統合、現行 HEAD の全体回帰と再評価が未完。
- 2026/11/30/(utc+9)/04/07/49: [amane](agents/list/amane.md)(v1) ES2022 達成までの並列実装計画構築のため、読み取り専用 survey subagent 5件を起動。
- 2026/11/30/(utc+9)/04/12/39: [amane](agents/list/amane.md)(v1) canonical cargo test 起動コマンドの引用符崩れを報告。テスト未開始・エンジン変更なし、再開指示待ち。
- 2026/11/30/(utc+9)/04/13/07: [amane](agents/list/amane.md)(v1) builtins/object-model survey を受領。Function/builtin descriptor/prototype exposure の共通基盤 P1 を先行し、gc.rs/vm.rs 競合分野は直列統合する方針を記録。
- 2026/11/30/(utc+9)/04/14/31: [amane](agents/list/amane.md)(v1) language/module survey を受領。strict-eval の再登録/再base、completion-control-flow の starail-engine 再実装、analysis/gen-throw の superseded 判定を記録。
- 2026/11/30/(utc+9)/04/15/45: [amane](agents/list/amane.md)(v1) pending-branch integration survey を受領。M1-M11 の直列 integration spine、identity 再登録、agents-log 10重複リスクを記録。
- 2026/11/30/(utc+9)/04/16/29: [amane](agents/list/amane.md)(v1) Test262 gap triage survey を受領。ES2022/ES2023+/runner の分類と WP0-WP8、WP1 prototype/global lookup の優先度を記録。
- 2026/11/30/(utc+9)/04/22/17: [amane](agents/list/amane.md)(v1) identity 改名時の agents-log.md 改行正規化ミスを報告。runtime 意味変更なし、再開指示後に改行差分を修正。
- 2026/11/30/(utc+9)/04/23/50: [amane](agents/list/amane.md)(v1) canonical baseline を取得: 910 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。
- 2026/11/30/(utc+9)/04/27/41: [amane](agents/list/amane.md)(v1) identity 改名時の改行差分を修正し、agents-log.md の10 snapshot 連結を整理 (291 unique sections 保持)。CHANGELOG.md の BOM を除去。
- 2026/11/30/(utc+9)/04/28/47: [amane](agents/list/amane.md)(v1) ES2022 並列実装計画 v1 を作成。同時6実装+監査2、10-15営業日（厳密評価込み12-18営業日）の見積もりを記載。
- 2026/11/30/(utc+9)/04/28/57: [amane](agents/list/amane.md)(v1) ES2022 plan v1 を3体の read-only audit subagent に提出。
- 2026/11/30/(utc+9)/04/31/58: [amane](agents/list/amane.md)(v1) acceptance-scope audit を受領。95% gate と ES2022/ES2023+ fence を再定義する必要あり。
- 2026/11/30/(utc+9)/04/32/28: [amane](agents/list/amane.md)(v1) effort-estimate audit を受領。plan as written は30-50営業日、descope なら15-22営業日へ見積もりを修正予定。
- 2026/11/30/(utc+9)/04/33/24: [amane](agents/list/amane.md)(v1) ES2022 plan を acceptance/effort audit 反映で改訂。frozen manifest/pass-total/skip cap、30-50営業日（descope 15-22日）へ更新。
- 2026/11/30/(utc+9)/04/34/09: [amane](agents/list/amane.md)(v1) technical-dependency audit を受領。strict-eval rebase、log conflict、harness freeze、Array conflict を plan に反映予定。
- 2026/11/30/(utc+9)/04/35/34: [amane](agents/list/amane.md)(v1) ES2022 plan を3 audit 反映で最終改訂。strict-eval rebase/log conflict/harness freeze/Array conflict を明記し、35-60営業日（descope 18-28日）へ更新。
- 2026/11/30/(utc+9)/04/37/01: [amane](agents/list/amane.md)(v1) 並列数30の見積もりを追記: 現実的30-50営業日、高競合時60日超、非推奨。
- 2026/11/30/(utc+9)/04/40/42: [amane](agents/list/amane.md)(v1) vm.rs/gc.rs モジュール分割計画を追加。30体+分割は35-60営業日、6体では全面分割は非推奨。
- 2026/11/30/(utc+9)/04/45/16: [amane](agents/list/amane.md)(v1) crash30 並列試験運用計画を追加。30独立 worktree と cargo flock slot で運用する。
- 2026/11/30/(utc+9)/04/46/13: [amane](agents/list/amane.md)(v1) crash30 の30 branch/worktree を作成。cargo flock slot と一意 target を割当。
- 2026/11/30/(utc+9)/04/47/58: [amane](agents/list/amane.md)(v1) crash30 の30 subagent を一斉起動。独立 worktree/target と cargo flock slot で試験運用開始。
- 2026/11/30/(utc+9)/04/52/36: [amane](agents/list/amane.md)(v1) crash30 を hy4-flash-free で5件ずつ再起動。provider 同時実行上限5に対応。crash30-24 はミス報告のため停止。
- 2026/11/30/(utc+9)/04/53/14: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-01..05 を再起動。5件ずつのローリング運転を継続。
- 2026/11/30/(utc+9)/04/54/19: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist.md 誤変更報告を受領。未 commit/未 test、復元指示待ち。
- 2026/11/30/(utc+9)/04/55/34: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist 誤変更を復元し identity をコミット (8ef161f3)。Date 修正は空きスロットで再開予定。
- 2026/11/30/(utc+9)/04/57/00: [amane](agents/list/amane.md)(v1) crash30-06..13 の8件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/57/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-06..13 の8件を起動 (8/8)。
- 2026/11/30/(utc+9)/04/59/05: [amane](agents/list/amane.md)(v1) crash30-14..18 の5件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/59/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-14..18 の5件を起動 (5/5)。
- 2026/11/30/(utc+9)/05/03/05: [amane](agents/list/amane.md)(v1) crash30-17 の中間報告を記録 (Promise 56 pass、cargo slot 待ち、source 未変更)。
- 2026/11/30/(utc+9)/05/06/38: [amane](agents/list/amane.md)(v1) crash30-08 の async-await merge-preview が完了 (a006e291)。テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/10/30: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview と log conflict 解消が完了。targeted tests は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/10/40: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了し、object_es2022_conformance 19/19 pass。残りテストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/11/56: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/12/39: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (66339123)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/13/07: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure 実装と4 tests を記録。cargo slot の結果待ち。
- 2026/11/30/(utc+9)/05/14/07: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted test は cargo slot 待ち。
- 2026/11/30/(utc+9)/05/14/17: [amane](agents/list/amane.md)(v1) crash30-08 の async_await_remaining targeted test 実行開始を記録。
- 2026/11/30/(utc+9)/05/14/27: [amane](agents/list/amane.md)(v1) crash30-11 の Function prototype 実装と7 tests を記録。初回 build/test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/15/01: [amane](agents/list/amane.md)(v1) crash30-10 の log 統合内容欠落なしを確認。full cargo suite 実行中。
- 2026/11/30/(utc+9)/05/17/18: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback 実装と8 tests を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/17/29: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了し、新規14/14 pass。追加テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/18/01: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* を実装 (45bd234a)。cargo check は slot 待ち。
- 2026/11/30/(utc+9)/05/21/01: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol @@toPrimitive/symbol key isolation 実装と5 tests を記録。symbol test は slot 待ち。
- 2026/11/30/(utc+9)/05/21/19: [amane](agents/list/amane.md)(v1) crash30-05 の Number/Math merge-preview が完了し、targeted 13/13 pass。full suite は slot で実行中。
- 2026/11/30/(utc+9)/05/21/30: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview と targeted tests を記録。full suite 実行中。
- 2026/11/30/(utc+9)/05/22/03: [amane](agents/list/amane.md)(v1) crash30-21 の post-split full Cargo を再実行開始。crash30-03 は baseline 後に Proxy suites を no-fail-fast で再実行予定。
- 2026/11/30/(utc+9)/05/22/29: [amane](agents/list/amane.md)(v1) crash30-02 の対象7スイート計97件が全通過。full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/25/26: [amane](agents/list/amane.md)(v1) crash30-17 の二重 session collision を報告。worktree/source は未変更、統合保留、指示待ち。
- 2026/11/30/(utc+9)/05/25/46: [amane](agents/list/amane.md)(v1) crash30-07 の function/class・generator async cross-regression を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/26/13: [amane](agents/list/amane.md)(v1) crash30-05 が full suite 923 passed / 13 failed (新規失敗なし) で完了。crash30-01 は対象87件通過、full suite 実行中。
- 2026/11/30/(utc+9)/05/26/48: [amane](agents/list/amane.md)(v1) crash30-17 の両 session が停止し、未コミット worktree を凍結。owner 決定と検証指示待ち。
- 2026/11/30/(utc+9)/05/27/08: [amane](agents/list/amane.md)(v1) crash30-06 の test-result log を記録 (af25b5fe)。既存 Array/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/28/14: [amane](agents/list/amane.md)(v1) crash30-13 の descriptor test 修正を記録。builtin_prototype_exposure 再実行中。
- 2026/11/30/(utc+9)/05/29/58: [amane](agents/list/amane.md)(v1) crash30-17 expanded run の E0308 3件を記録。collision のため未修正・凍結継続。
- 2026/11/30/(utc+9)/05/30/11: [amane](agents/list/amane.md)(v1) crash30-18 の async generator 回帰テストを記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/32/14: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview が完了 (8c83bdbd)。targeted green、full suite は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/05/32/44: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 coercion と builtin name/length 実装を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/05/33/01: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。BigInt 変換経路を保持し、tests は slot 待ち。
- 2026/11/30/(utc+9)/05/35/16: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 誤追記を報告。crash30-15 を停止し、main/source/log は未変更。
- 2026/11/30/(utc+9)/05/35/26: [amane](agents/list/amane.md)(v1) crash30-12 の focused test を記録 (cargo slot 待ち)。crash30-15 は停止済み。
- 2026/11/30/(utc+9)/05/36/13: [amane](agents/list/amane.md)(v1) crash30-11 の修正後 build/test を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/05/36/38: [amane](agents/list/amane.md)(v1) crash30-09 の targeted BigInt/TypedArray/Atomics 計61件が全通過。full suite は slot 待ち。
- 2026/11/30/(utc+9)/05/37/18: [amane](agents/list/amane.md)(v1) crash30-14 の新規/変更ファイル encoding 検査を記録。symbol test は slot で実行中。
- 2026/11/30/(utc+9)/05/41/09: [amane](agents/list/amane.md)(v1) crash30-17 が現状ツリーで E0308 3件の compile failed。二重 session のため凍結継続。
- 2026/11/30/(utc+9)/05/41/32: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。strict 23/23、full 933/13 (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/05/44/33: [amane](agents/list/amane.md)(v1) crash30-02 の targeted 97/97 green を記録。full suite の全失敗集合を確認中。
- 2026/11/30/(utc+9)/05/48/14: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted/unit green、full は canonical と同じ13失敗。pass 910→927 は新規17件。
- 2026/11/30/(utc+9)/05/49/32: [amane](agents/list/amane.md)(v1) crash30-21 の post-split build が stored_flags private による E0624 3件で失敗。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/05/52/12: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge commit 36024e41 を記録。full Cargo 実行中。
- 2026/11/30/(utc+9)/05/54/22: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。targeted 61件 green、full 919 passed / 12 failed、TypedArray 既存1失敗を解消。
- 2026/11/30/(utc+9)/05/56/47: [amane](agents/list/amane.md)(v1) crash30-13 の focused suite 14/14 green を記録。full crate regression 実行中。
- 2026/11/30/(utc+9)/05/58/14: [amane](agents/list/amane.md)(v1) crash30-18 の test helper borrow-checker 問題を記録。再テストは slot 待ち。
- 2026/11/30/(utc+9)/05/59/34: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了 (6f481edb)。targeted 87件、full 924 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/00/12: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/00/42: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が再発。凍結継続。crash30-21 の post-fix Cargo を再キューイング。
- 2026/11/30/(utc+9)/06/02/06: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了 (7984edba)。targeted 97件 green、full 930 passed / 12 failed、object_reflect 既存1失敗を解消。
- 2026/11/30/(utc+9)/06/04/46: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (36024e41)。対象48件 green、full 935 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/05/00: [amane](agents/list/amane.md)(v1) crash30-12 の修正後 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/06/34: [amane](agents/list/amane.md)(v1) crash30-11 の変更ファイル encoding 検査を記録。function_prototype test は slot 待ち。
- 2026/11/30/(utc+9)/06/10/03: [amane](agents/list/amane.md)(v1) crash30-14 の HashMap<u32,u32> 型修正を記録。symbol test 再実行中。
- 2026/11/30/(utc+9)/06/10/44: [amane](agents/list/amane.md)(v1) crash30-03 の targeted verification を記録 (Proxy 14/14、descriptor 24/24、Object 36/37、既存1失敗)。full suite 実行中。
- 2026/11/30/(utc+9)/06/14/01: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview が完了 (eb11825f)。targeted Proxy/descriptor green、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/14/29: [amane](agents/list/amane.md)(v1) crash30-21 の stored_flags E0624 は解消し、library はコンパイルOK。新規 test helper の E0597 を元 subagent に修正戻し。
- 2026/11/30/(utc+9)/06/18/07: [amane](agents/list/amane.md)(v1) crash30-08 の Cargo manifest パス誤りを記録。--manifest-path 指定で再実行待ち。
- 2026/11/30/(utc+9)/06/18/45: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16/builtin name-length 修正が完了 (9a3f97f6)。focused 8/8、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/19/14: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が3回発生。凍結継続。RegExp 再検証は slot 待ち。
- 2026/11/30/(utc+9)/06/19/36: [amane](agents/list/amane.md)(v1) crash30-12 の full suite を記録。cargo slot でコンパイル/実行中。
- 2026/11/30/(utc+9)/06/20/14: [amane](agents/list/amane.md)(v1) crash30-11 の test harness 修正を記録。function_prototype 再実行中。
- 2026/11/30/(utc+9)/06/20/30: [amane](agents/list/amane.md)(v1) crash30-18 の revised implementation を記録。async generator tests は slot 待ち。
- 2026/11/30/(utc+9)/06/23/05: [amane](agents/list/amane.md)(v1) crash30-21 の borrow 修正 5c6061f7 を受領。post-fix full Cargo を親側で再キューイング。
- 2026/11/30/(utc+9)/06/30/51: [amane](agents/list/amane.md)(v1) crash30-08 の async/await merge-preview が完了 (a006e291)。targeted 84件 + unit 424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/31/38: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback が完了 (01b11b7d)。focused 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/32/29: [amane](agents/list/amane.md)(v1) crash30-21 はコンパイル到達したが Proxy invariant 新規1失敗。baseline 5 + vm_property_split の6 targets failed。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/06/33/59: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure が完了 (5e29c619)。focused 14/14、full crate は Date 8件のみ失敗と報告。統合時に canonical 他失敗を再確認。
- 2026/11/30/(utc+9)/06/37/32: [amane](agents/list/amane.md)(v1) 追加20件の crash31 worktree を作成。Test262 follow-up 12件と残実装8件。
- 2026/11/30/(utc+9)/06/38/33: [amane](agents/list/amane.md)(v1) crash31 20件を hy4-flash-free で起動。crash30-11 の Function prototype 実装が完了し、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/44/17: [amane](agents/list/amane.md)(v1) crash30-15 の RegExp residual が完了 (fa75a2e8)。focused/既存 suites green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/46/03: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests を記録。cargo --lib は slot 待ち。
- 2026/11/30/(utc+9)/06/48/50: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* が完了 (e893b80e)。対象13件+lib424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/50/22: [amane](agents/list/amane.md)(v1) crash31-03 の TypedArray/DataView coercion/NewTarget prototype 修正を記録。改行差分ミスは復元済み、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/50/42: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect ES2022 follow-up を記録。Reflect.set/proto/trap/coercion を実装、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/51/24: [amane](agents/list/amane.md)(v1) crash31-10 の build/targeted/Test262 を1本に再キュー。cargo slot 待ち。
- 2026/11/30/(utc+9)/06/53/03: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol focused suite 22/22 green を記録。full regression 実行中。
- 2026/11/30/(utc+9)/06/56/21: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正を記録。focused Date は slot 待ち。
- 2026/11/30/(utc+9)/06/57/56: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 setup を記録。clean baseline build は slot 待ち。
- 2026/11/30/(utc+9)/06/58/15: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest/7 tests を記録 (87481025)。focused/full lib は slot 待ち。
- 2026/11/30/(utc+9)/06/58/39: [amane](agents/list/amane.md)(v1) crash31-05 の cargo check を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/00/27: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split を記録 (325b2f42)。276 variant golden test 追加、full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/01/44: [amane](agents/list/amane.md)(v1) crash31-18 の TypedArray subclass/SAB view tracking を記録。8 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/01/55: [amane](agents/list/amane.md)(v1) crash31-09 の module fixture resolution/namespace exotic を記録。build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/07/04/34: [amane](agents/list/amane.md)(v1) crash31-17 の toolchain 確認を記録。golden/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/06/57: [amane](agents/list/amane.md)(v1) crash31-04 の language Test262 分類と strict/eval/with/per-iteration 修正を記録。build/検証は slot 待ち。
- 2026/11/30/(utc+9)/07/07/32: [amane](agents/list/amane.md)(v1) crash31-16 の ClearPendingReturn 再実装を記録 (454f0cf8)。専用 cargo lock 使用と full suite 未完のため統合保留。
- 2026/11/30/(utc+9)/07/09/09: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/10/09: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation を記録。cargo/決定性検査は slot 待ち。
- 2026/11/30/(utc+9)/07/10/21: [amane](agents/list/amane.md)(v1) crash31-15 の ES2022 iterator protocol 実装を記録。6 regressions 追加、targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/07/11/47: [amane](agents/list/amane.md)(v1) crash31-17 の full verification を記録。次の cargo slot で待機中。
- 2026/11/30/(utc+9)/07/12/08: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod prototype dispatch 修正を記録。GC/Date 回帰4件追加、gc_stress は slot 待ち。
- 2026/11/30/(utc+9)/07/12/18: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt Test262 follow-up を記録。coercion/grammar/prototype 修正、9 regressions 追加、再検証は slot 待ち。
- 2026/11/30/(utc+9)/07/12/53: [amane](agents/list/amane.md)(v1) crash30-21 の Proxy invariant 修正を記録し post-fix Cargo を再キュー。crash31-01 の Object/Reflect follow-up を記録、rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/15/04: [amane](agents/list/amane.md)(v1) crash31-18 の workdir 誤り修正を記録。focused TypedArray subclass test は slot 待ち。
- 2026/11/30/(utc+9)/07/15/51: [amane](agents/list/amane.md)(v1) crash31-15 の regression 修正と関連 suite 通過を記録。iterator_conformance 再ビルドは slot 待ち。
- 2026/11/30/(utc+9)/07/17/25: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 follow-up を記録。coercion/UTF-16/descriptor 修正、run_file build は slot 待ち。
- 2026/11/30/(utc+9)/07/17/35: [amane](agents/list/amane.md)(v1) crash31-09 の to_js_string API 誤用修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/20/41: [amane](agents/list/amane.md)(v1) crash31-13 の Date focused tests 通過を記録。full crate suite は slot 待ち。
- 2026/11/30/(utc+9)/07/21/22: [amane](agents/list/amane.md)(v1) crash31-07 の Object fallback follow-up を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/07/21/34: [amane](agents/list/amane.md)(v1) crash31-06 の split(limit=0) 修正を記録。run_file rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/21/52: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect Test262 中間 delta を記録 (Proxy旧FAIL22件、Reflect17件解消)。regression suite 実行中。
- 2026/11/30/(utc+9)/07/22/30: [amane](agents/list/amane.md)(v1) crash31-05 の verification を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/23/40: [amane](agents/list/amane.md)(v1) crash31-03 の compile 修正を記録。combined verification は slot 待ち。
- 2026/11/30/(utc+9)/07/25/00: [amane](agents/list/amane.md)(v1) crash31-08 の collection build/test を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/26/24: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests が完了 (87481025)。focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/26/44: [amane](agents/list/amane.md)(v1) crash31-04 の language build/probes green と crash31-12 の Number/Math baseline/修正を記録。両方とも verification は slot 待ち。
- 2026/11/30/(utc+9)/07/27/32: [amane](agents/list/amane.md)(v1) crash31-15 の iterator protocol が完了 (fb55074f)。crash31-20 の manifest 2失敗を修正し、combined re-test/build は slot で実行中。
- 2026/11/30/(utc+9)/07/29/35: [amane](agents/list/amane.md)(v1) crash31-09 の run_file build 開始を記録。binary 完成後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/07/30/05: [amane](agents/list/amane.md)(v1) crash31-19 の deferred version check 完了を記録 (cargo/rustc 1.100.0)。最終 focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/31/17: [amane](agents/list/amane.md)(v1) crash31-17 の tuple Builtin pattern 修正を記録 (04b49541)。2回目 full Cargo は slot で実行中。
- 2026/11/30/(utc+9)/07/31/56: [amane](agents/list/amane.md)(v1) crash31-06 の build 待機と crash31-14 の gc_stress 17/17 を記録。crash31-14 は Date/unit 確認中。
- 2026/11/30/(utc+9)/07/33/42: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 follow-up を記録。length/hole/species/Array.of 修正、5 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/34/50: [amane](agents/list/amane.md)(v1) crash31-01 の has_property compile 修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-21 の property split post-fix verification が完了。vm_property_split 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-14 の regression 修正と final full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/40/29: [amane](agents/list/amane.md)(v1) crash31-20 の修正後 build 成功を記録。manifest re-test は slot 待ち。
- 2026/11/30/(utc+9)/07/43/10: [amane](agents/list/amane.md)(v1) crash31-18 の class constructor prototype 前提確認を記録。subclass regression は slot 待ち。
- 2026/11/30/(utc+9)/07/44/26: [amane](agents/list/amane.md)(v1) crash31-06 の zig cache workaround を記録 (0cc5a0a4)。build retry は slot 待ち。
- 2026/11/30/(utc+9)/07/44/56: [amane](agents/list/amane.md)(v1) crash31-10 の Test262 reports/handoff 準備を記録。regression verification は slot 待ち。
- 2026/11/30/(utc+9)/07/45/37: [amane](agents/list/amane.md)(v1) crash31-12 の Builtin 型不一致修正を記録。full cargo check は slot 待ち。
- 2026/11/30/(utc+9)/07/46/00: [amane](agents/list/amane.md)(v1) crash31-03 の workdir 修正と combined verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/07/46/49: [amane](agents/list/amane.md)(v1) crash31-07 の focused 14/14、crash31-11 の BigInt +20 pass、crash31-05 の verification 待ちを記録。
- 2026/11/30/(utc+9)/07/47/26: [amane](agents/list/amane.md)(v1) crash31-08 の修正後 build を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/50/15: [amane](agents/list/amane.md)(v1) crash31-13 の Date full retry と crash31-20 の system gcc workaround を記録。WSL HOME read-only は環境要因。
- 2026/11/30/(utc+9)/07/58/15: [amane](agents/list/amane.md)(v1) crash31-02 の zig cache 修正と verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/08/04/30: [amane](agents/list/amane.md)(v1) 現在の ES2022 状況を記録: 未達成。統合 baseline 910/13、crash30 検証済み17件、crash31 検証済み2件+進行中17件、現行 HEAD の Test262 再評価は未実施。
- 2026/11/30/(utc+9)/08/06/32: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 9 gains/機能回帰なしを記録。timeout 再実行と Rust targeted test は継続、Zig linker は環境 blocker。
- 2026/11/30/(utc+9)/08/07/05: [amane](agents/list/amane.md)(v1) crash31-17 の tuple pattern 静的検証と3回目 full run を記録。Zig cache は /tmp、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/08/01: [amane](agents/list/amane.md)(v1) crash31-09 の gcc rebuild を記録。完了後に targeted/Test262 module delta を実行。
- 2026/11/30/(utc+9)/08/08/30: [amane](agents/list/amane.md)(v1) crash31-01 の writable /tmp Zig cache 再キューを記録。rebuild 後に最終 verification 予定。
- 2026/11/30/(utc+9)/08/09/12: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 delta +9 pass/-9 fail を記録。実 regression なし、targeted Rust test は slot 待ち。
- 2026/11/30/(utc+9)/08/11/32: [amane](agents/list/amane.md)(v1) crash31-04 の targeted Rust test 再キューを記録。file-based log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/12/46: [amane](agents/list/amane.md)(v1) cargo slot の共有 /tmp/bin/cc race を process 専用 directory で修正。crash31-03/17/20 の再キュー状況を記録。
- 2026/11/30/(utc+9)/08/13/34: [amane](agents/list/amane.md)(v1) crash31-06 の combined verification commit c0040288 を記録。cargo slot 取得待ち。
- 2026/11/30/(utc+9)/08/14/14: [amane](agents/list/amane.md)(v1) crash31-09 の gcc build slot 内実行を記録。完了後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/08/16/14: [amane](agents/list/amane.md)(v1) crash31-11 の code changes 完了と cargo slot 待ちを記録。wrapper は bypass しない。
- 2026/11/30/(utc+9)/08/17/13: [amane](agents/list/amane.md)(v1) crash31-08 の slot 待ちと crash31-13 の isolated-cache full suite を記録。
- 2026/11/30/(utc+9)/08/19/43: [amane](agents/list/amane.md)(v1) crash31-05 の verification/Test262 delta run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-18/14 の writable Zig cache retry を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-02 の checkpoint 55833433 を記録。verification は cargo slot 待ち。
- 2026/11/30/(utc+9)/08/24/22: [amane](agents/list/amane.md)(v1) crash31-12 の toPrecision/MIN_VALUE bug 修正を記録。regression suite は slot で再実行中。
- 2026/11/30/(utc+9)/08/26/42: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 +175 pass/-175 fail を記録。borrow 修正済み、Rust suites は slot 待ち。
- 2026/11/30/(utc+9)/08/27/16: [amane](agents/list/amane.md)(v1) crash31-07 の verification 再キューを記録。worktree-local log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/29/17: [amane](agents/list/amane.md)(v1) crash31-09 の build green と targeted/Test262 module 実行を記録。
- 2026/11/30/(utc+9)/08/30/17: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正が完了 (044d44ee)。Date 10/10、full 921 passed / 4 failed、canonical Date 8件を解消。
- 2026/11/30/(utc+9)/08/31/55: [amane](agents/list/amane.md)(v1) crash31-04 の最終 targeted test 待機を記録。logs/summary は準備済み。
- 2026/11/30/(utc+9)/08/34/16: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect 修正が完了 (f1654de3)。新規5/5・既存Proxy14/14、Test262 旧FAIL Proxy22件/Reflect17件解消。
- 2026/11/30/(utc+9)/08/35/32: [amane](agents/list/amane.md)(v1) crash31-11 の diff review と build/test slot 待ちを記録。通過後に full regression/final Test262 を実行。
- 2026/11/30/(utc+9)/08/37/00: [amane](agents/list/amane.md)(v1) crash31-12 の regression 21/21 green を記録。Test262 post-fix run は slot 待ち。
- 2026/11/30/(utc+9)/08/38/13: [amane](agents/list/amane.md)(v1) crash31-20 の verification 16/16 green と両 example build 成功を記録。manifest generation は継続中。
- 2026/11/30/(utc+9)/08/38/58: [amane](agents/list/amane.md)(v1) crash31-17 の full 911 passed / 13 failed と exhaustive 1/1 を記録。pristine baseline と失敗集合を照合中。
- 2026/11/30/(utc+9)/08/40/33: [amane](agents/list/amane.md)(v1) crash31-02 の test helper compile error 修正を記録。verification は cargo slot で再キュー済み。
- 2026/11/30/(utc+9)/08/43/48: [amane](agents/list/amane.md)(v1) crash31-18 の debug run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/46/46: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 pass 50->484 と namespace descriptor/[[Delete]] 修正を記録。targeted test 後に最終 rebuild。
- 2026/11/30/(utc+9)/08/50/10: [amane](agents/list/amane.md)(v1) crash31-05 の verification 待機を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/08/53/26: [amane](agents/list/amane.md)(v1) crash31-06 の最終 verification commit c399969f を記録。build/tests/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/08/56/06: [amane](agents/list/amane.md)(v1) crash31-20 の JSON defect 修正を記録。final verification/manifest regeneration は slot 待ち。
- 2026/11/30/(utc+9)/08/58/39: [amane](agents/list/amane.md)(v1) crash31-09 の最終 verification キューを記録。tests/rebuild/Test262 は1 slot で実行予定。
- 2026/11/30/(utc+9)/08/59/11: [amane](agents/list/amane.md)(v1) crash31-11 の shadowing 修正を記録。final build/tests/regression は slot 待ち。
- 2026/11/30/(utc+9)/09/04/06: [amane](agents/list/amane.md)(v1) crash31-04 の strict-language 修正が完了 (57e5b836)。Rust 14/14、Test262 +9 pass/-9 fail、full suite は Zig 環境 blocker で未完。
- 2026/11/30/(utc+9)/09/06/20: [amane](agents/list/amane.md)(v1) crash31-12 の builtin descriptor/fallback/format 修正を記録。verification は slot 待ち。
- 2026/11/30/(utc+9)/09/08/41: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split が完了 (3dce8109)。split 911/13 vs pristine 910/13、失敗名完全一致、回帰なし。
- 2026/11/30/(utc+9)/09/13/07: [amane](agents/list/amane.md)(v1) crash31-07 の builtin own-property fallback が完了 (a0fa2388)。focused 14/14、full は baseline 13失敗のみ、Test262 実質 delta 0。
- 2026/11/30/(utc+9)/09/15/16: [amane](agents/list/amane.md)(v1) crash31-18 の dispatch 修正を記録。debug rerun は cargo slot で待機中。
- 2026/11/30/(utc+9)/09/16/53: [amane](agents/list/amane.md)(v1) crash31-03 の2回目修正と crash31-08 の最終 build/test 待機を記録。両方とも cargo slot で検証待ち。
- 2026/11/30/(utc+9)/09/18/39: [amane](agents/list/amane.md)(v1) crash31-02 の Test262/Rust verification 並列実行を記録。完了後に delta を報告。
- 2026/11/30/(utc+9)/09/19/29: [amane](agents/list/amane.md)(v1) crash31-14 の targeted suites green を記録。full-suite regression は slot 待ち。
- 2026/11/30/(utc+9)/09/21/07: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 +30 net を記録。最終 Rust confirmation は slot 待ち。
- 2026/11/30/(utc+9)/09/25/18: [amane](agents/list/amane.md)(v1) crash31-11 の最終 verification キューを記録。rebuild 後に Test262 を再実行。
- 2026/11/30/(utc+9)/09/33/51: [amane](agents/list/amane.md)(v1) crash31-06 の at/concat dispatch 修正を記録 (dee310ac)。再検証は slot 待ち。
- 2026/11/30/(utc+9)/09/37/25: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch が完了 (17a82a87)。gc_stress 17/17、date 8/8、full suite は既存 Proxy 1件のみ。
- 2026/11/30/(utc+9)/09/42/35: [amane](agents/list/amane.md)(v1) crash31-02 の full suite コンパイル中を記録。logs は draft 済み、完了後に最終化。
- 2026/11/30/(utc+9)/09/43/10: [amane](agents/list/amane.md)(v1) crash31-12 の builtin hasOwnProperty 修正と crash31-18 の focused suite 待機を記録。両方とも cargo slot で検証中。
- 2026/11/30/(utc+9)/09/47/09: [amane](agents/list/amane.md)(v1) crash31-09 の最終 Rust/Test262 rerun を記録。両方 green 後に commit/report。
- 2026/11/30/(utc+9)/09/51/43: [amane](agents/list/amane.md)(v1) crash31-11 の最終 spec fixes を記録。現行 best 43/11/23、Symbol/@@toPrimitive 6件解消を狙う。
- 2026/11/30/(utc+9)/09/54/53: [amane](agents/list/amane.md)(v1) crash31-20 の resolution 修正と crash31-06 の String +185/-185 delta を記録。focused/最終 verification は slot 待ち。
- 2026/11/30/(utc+9)/09/55/53: [amane](agents/list/amane.md)(v1) crash31-02 の outdated legacy expectation 修正を記録。full suite 再実行は slot 待ち。
- 2026/11/30/(utc+9)/09/56/38: [amane](agents/list/amane.md)(v1) crash31-12 の最終 Test262 と crash31-18 の full suite を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/10/03/41: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 485/218 (engine 182 / runner 35 / negative 1) を記録。targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/10/04/17: [amane](agents/list/amane.md)(v1) crash31-08 の build/test/full suite を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/10/07/57: [amane](agents/list/amane.md)(v1) crash31-03 の3回目修正 61267564 を記録。最終 build/suites/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/10/08/44: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt conformance が完了 (81abfa7a)。Test262 +23 pass、Rust 41件 green、full suite は既知5 target のみ。
- 2026/11/30/(utc+9)/10/10/03: [amane](agents/list/amane.md)(v1) crash31-02 の Array conformance が完了 (9076b7fb)。Test262 +30 net、Rust 22/22、full suite は baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/22/07: [amane](agents/list/amane.md)(v1) crash31-09 の targeted assertion 修正を記録。最終 rerun は slot 待ち、通過後に full suite/commit。
- 2026/11/30/(utc+9)/10/24/35: [amane](agents/list/amane.md)(v1) crash31 統合候補の branch tip/runtime commit/overlap を audit。Date/GC、Iterator、Atomics から serial integration を開始する方針を記録。
- 2026/11/30/(utc+9)/10/25/19: [amane](agents/list/amane.md)(v1) merge guard が untracked temp を dirty と誤判定したため merge を拒否。source 変更なし。tracked diff のみを見る判定へ修正。
- 2026/11/30/(utc+9)/10/25/42: [amane](agents/list/amane.md)(v1) merge guard の自己 cmdlog 追記を dirty 判定から除外。source 変更なし。
- 2026/11/30/(utc+9)/10/26/08: [amane](agents/list/amane.md)(v1) merge helper のログを試行後書きへ変更。crash31-05 Promise 完了を記録 (Test262 +21 pass、新規11件 green)。
- 2026/11/30/(utc+9)/06/51/22: [crash31-14](agents/list/crash31-14.md)(v1) セッション開始の identity 登録・専用 memory 準備・WSL slot 確認を記録。baseline cargo test は Cargo.toml パス誤りで失敗、再実行は slot 待ち。
- 2026/11/30/(utc+9)/07/05/00: [crash31-14](agents/list/crash31-14.md)(v1) DateMethod を is_proto_method() に追加し、Date.prototype.* の receiver 経路を復旧。gc_stress に決定論的回帰 2件、vm.rs に date_values stale idx 直接検証 1件を追加。slot 待ちで検証は継続。
- 2026/11/30/(utc+9)/07/10/00: [crash31-14](agents/list/crash31-14.md)(v1) 回帰 test を強化 (GC 跨ぎの Date 値、live/dead side table エントリ)。cargo slot は他 agent で渋滞中、検証待ち。
- 2026/11/30/(utc+9)/07/20/00: [crash31-14](agents/list/crash31-14.md)(v1) cargo test --test gc_stress が 17 passed / 0 failed。`regression_date_value_does_not_leak_across_reused_idx` を含む全 Date 回帰が green。unit test + date suite の追加検証は slot 待ち。
- 2026/11/30/(utc+9)/07/50/00: [crash31-14](agents/list/crash31-14.md)(v1) unit `gc_prunes_stale_date_value_idxs` 1/1、canonical `date` suite 8/8 pass (旧 8 failed を解消)。全 suite 回帰確認は slot 待ち。zig キャッシュは ReadOnlyFileSystem 回避のため ZIG_GLOBAL_CACHE_DIR=/tmp を使用。
- 2026/11/30/(utc+9)/08/05/00: [crash31-14](agents/list/crash31-14.md)(v1) 全 suite 完了: 425 unit + 全 integration green。唯一の失敗 `proxy_own_keys_trap_drives_keys_values_entries_and_forin` は他 worktree の baseline と同一の既存失敗で、Date 変更とは無関係。push せず完了。
- 2026/11/30/(utc+9)/10/27/07: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch/GC Date regression を serial merge。追記ログ conflict は両側保持で解決、統合ツリー検証は後続。
- 2026/11/30/(utc+9)/10/28/48: [amane](agents/list/amane.md)(v1) merge14 統合ツリーの GC/Date targeted verification を共有 cargo slot へキュー。2aa5f20 の検証結果は後続。
- 2026/11/30/(utc+9)/10/30/12: [amane](agents/list/amane.md)(v1) merge14 の runtime 一致を確認。crash31-13/15/19 の diff を review し、Date receiver binding -> Iterator -> Atomics の順で統合予定。
- 2026/11/30/(utc+9)/10/31/17: [amane](agents/list/amane.md)(v1) merge14 verification 初回ジョブが120秒 tool timeout で SIGTERM。source 変更なし、3600秒 timeout で再キュー。
- 2026/11/30/(utc+9)/10/31/25: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation が完了 (1e34c31e)。17/17、examples build OK、artifact hash/JSON を確認。engine semantics 変更なし。
- 2026/11/30/(utc+9)/10/31/40: [amane](agents/list/amane.md)(v1) crash31-06 の String ES2022 conformance が完了 (e1e0a705)。Test262 +185 pass/-185 fail、新規7/7・既存8/8、full は branch baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/32/04: [amane](agents/list/amane.md)(v1) crash31-20 manifest と crash31-06 String の最終検証/artifact 確認を記録するための commit。
- 2026/11/30/(utc+9)/10/32/41: [amane](agents/list/amane.md)(v1) crash31-20 の run_file negative observation と opt-in strict validation を review。既定 Test262 policy は不変、manifest hash/JSON 確認済み。
- 2026/11/30/(utc+9)/10/34/23: [amane](agents/list/amane.md)(v1) crash31-01 の Object/Reflect conformance が完了 (61334738)。focused 99/99、Test262 Object +422 pass、Reflect +27 pass、new fail 0。
- 2026/11/30/(utc+9)/10/34/47: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect 完了を記録。crash31-10 の Reflect.set は別実装で overlap するため、01 先行・10 は semantic conflict resolution 方針を確定。
- 2026/11/30/(utc+9)/10/35/44: [amane](agents/list/amane.md)(v1) crash31-13/15/19/01 の merge-tree conflict を予測。append log 4 file は両側保持 resolver、runtime conflict は停止方針を記録。
- 2026/11/30/(utc+9)/10/37/46: [amane](agents/list/amane.md)(v1) merge14 の統合検証が完了 (date 8/8、gc_stress 17/17、GC unit 1/1)。runtime 一致と初回 timeout 再実行解消を記録。
- 2026/11/30/(utc+9)/07/49/03: [crash31-13](agents/list/crash31-13.md) fixed canonical Date 8 failures: bind Builtin::DateMethod to receiver in Vm::get_member_recv (own fields + prototype chain); added date_methods_keep_their_receiver and es2022_deterministic_edges tests; updated date-time-conformance doc. Focused date suite 10/10 pass via crash30_cargo_slot.sh; full crate regression retry queued (first attempt hit transient zig cache link error).
- 2026/11/30/(utc+9)/07/49/21: [crash31-13](agents/list/crash31-13.md) commit 044d44ee on crash31/13-date-canonical (9 files, +154): receiver binding fix + 2 tests + doc + identity/log registration; no push.
- 2026/11/30/(utc+9)/08/29/22: [crash31-13](agents/list/crash31-13.md) verification (crash31-13): full crate suite 921 passed / 4 failed (43 targets) via crash30_cargo_slot.sh with isolated Zig cache; date 10/10 pass, canonical 8 fixed, no new regressions; remaining 4 failures are pre-existing canonical baseline targets.
- 2026/11/30/(utc+9)/10/38/29: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver binding を serial merge。追記4 file conflict は両側保持、merge14 dispatch との併存を確認。統合 Date suite は後続。
- 2026/11/30/(utc+9)/10/39/38: [amane](agents/list/amane.md)(v1) crash31-13 Date receiver binding を統合 (4d28d232)。date suite を共有 cargo slot で検証予定。
- 2026/11/30/(utc+9)/10/40/40: [amane](agents/list/amane.md)(v1) merge13 後の crash31-01/15/19/10 を merge-tree 予測。runtime auto-merge、Reflect.set は01/10の実装併存を統合後に確認する方針を記録。
- 2026/11/30/(utc+9)/10/44/46: [amane](agents/list/amane.md)(v1) crash31-01 runtime diff を事前 review。prototype/wrapper GC/descriptor を確認し、Reflect.set は crash31-10 実装を優先する統合方針、primitive coercion 2点を残存監査項目として記録。
- 2026/11/30/(utc+9)/11/14/32: [amane](agents/list/amane.md)(v1) crash31-02 Array runtime diff を review。species/hole/length を確認し、Array.of の this-constructor 未対応と length 安全弁を残存項目として記録。
- 2026/11/30/(utc+9)/11/16/41: [amane](agents/list/amane.md)(v1) merge13 の統合 date suite が10/10で完了。Date dispatch/receiver binding の併存を確認し、crash31-01 Object/Reflect 統合へ進む。


- 2026/11/30/(utc+9)/03/50/37: [shinonome](agents/list/shinonome.md)(v1) Starail runtime Object ES2022 残セマンティクス (branch object-remaining-conformance from a3720572): `Object.getOwnPropertyDescriptors` / `Object.fromEntries` を追加、ObjectCtor の ToObject ラッパ (side table + 各組み込み prototype)、ToPropertyDescriptor 検証、defineProperties の Symbol/非列挙対応、Object/Reflect の境界差、Proxy descriptor 完全化と不変条件を実装。`tests/object_es2022_conformance.rs` (19 tests, all green) 追加。ES2022 外の Object.groupBy (ES2024) / toSorted (ES2023) はスキップ。全テストで新規回帰なし (既存失敗のみ)。詳細: dev/bang-runtime/docs/object-es2022-conformance.md。

- 2026/11/30/(utc+9)/03/51/31: 訂正: Object ES2022 担当セッション名を [shinonome](agents/list/shinonome.md)(v1) から [tsukihana](agents/list/tsukihana.md)(v1) に改名 (既存 Supervisor と重複)。上書きした既存ファイルは HEAD から復旧。コード変更はなし。

- 2026/11/30/(utc+9)/06/00/49: [crash30-02](agents/list/crash30-02.md) object-remaining-conformance の merge-preview (7984edba) と両側保持の競合解消。object/descriptor 系 97 tests green、全 cargo は既存 date 8 失敗のみ。

- 2026/11/30/(utc+9)/07/25/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect ES2022 適合。ベースライン Object 1567 pass / 1760 fail / 84 skip、Reflect 41 pass / 49 fail / 63 skip。暗黙の Object.prototype 継承 (`lookup_proto`) / Reflect.set receiver / OrdinarySetPrototypeOf SameValue / Reflect 引数 TypeError / ToPropertyKey / Object.assign ToObject を修正。`tests/object_t262_semantics.rs` (9 tests) と分類レポートを追加。

- 2026/11/30/(utc+9)/10/22/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect 最終検証完了。低メモリランナー同条件で Object 1567→1989 pass (1760→1338 fail、+422)、Reflect 41→68 pass (49→22 fail、+27)、skip 不変。暗黙の Object.prototype 継承 (`lookup_proto`) が最大レバレッジ (旧 Object 失敗の 684 件が `undefined is not a function`)。Reflect.set receiver / setPrototypeOf SameValue / 引数 TypeError / ToPropertyKey / Object.assign ToObject / Object.prototype の [[Prototype]]=null を修正。`tests/object_t262_semantics.rs` 9 件追加、focused Rust 99 passed / 0 failed。未修正ブロッカー: Proxy trap 例外の `false` 化とハーネス assert.throws の Test262Error 判定。詳細: dev/bang-runtime/docs/object-reflect-t262-crash31-01.md。push せず。
- 2026/11/30/(utc+9)/11/17/19: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect conformance を serial merge。crash30-02 base/identity を含み、追記4 file conflict は両側保持。Date 修正との併存を確認、統合 Object/Reflect 検証は後続。
- 2026/11/30/(utc+9)/11/18/15: [amane](agents/list/amane.md)(v1) crash31-08 Collection (+273 pass) と crash31-12 Number/Math (+87 pass) の最終検証を記録。focused 9/9・23/23、full は各 branch baseline 失敗のみ。
- 2026/11/30/(utc+9)/11/18/41: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass/SAB view tracking が完了 (933e5161)。focused 8/8、lib 424/424、full は branch baseline Date 8失敗のみ。
- 2026/11/30/(utc+9)/11/18/54: [amane](agents/list/amane.md)(v1) crash31-01 を統合 (069aeec0)。Object/Reflect/descriptor focused suites を検証予定。crash31-08/12/18 の最終結果も記録。
- 2026/11/30/(utc+9)/11/19/59: [amane](agents/list/amane.md)(v1) merge01 の統合 Object/Reflect/descriptor suites が78/78で完了。crash31-10 Proxy/Reflect diff を reviewし、reflect_set/trap callability は採用、Reflect target 検査は01の Object 要求を保持する統合手順を記録。
- 2026/11/30/(utc+9)/07/26/01: [crash31-15](agents/list/crash31-15.md)(v1) Starail runtime ES2022 iterator protocol 残課題修正 (branch crash31/15-iterator-protocol、起点 fa1d97c3)。vm.rs に GetMethod / GetIterator / IteratorStep / IteratorClose の共通 helper を追加し、for-of・分割代入・yield*・async next を接続。next()/return() 結果の Object 検証、done の ToBoolean 解釈、呼出不可メソッドの catchable TypeError、空配列パターンの IteratorClose を実装。tests/iterator_conformance.rs に6件回帰追加 (17/17 green)。ES2025 Iterator helpers は未変更。詳細は dev/bang-runtime/docs/iterator-protocol-residual.md。
- 2026/11/30/(utc+9)/07/26/31: [crash31-15](agents/list/crash31-15.md)(v1) commit fb55074f (crash31/15-iterator-protocol): ES2022 iterator protocol residual fix recorded.
- 2026/11/30/(utc+9)/11/20/30: [amane](agents/list/amane.md)(v1) crash31-15 iterator protocol を serial merge。追記4 file conflict は両側保持、GetIterator/IteratorClose と Date/Object 変更の併存を確認。統合 iterator suite は後続。
- 2026/11/30/(utc+9)/11/20/59: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance が完了 (91750552)。targeted 43/43、Test262 +42 pass/-42 fail、残存は主に ES2022 対象外。
- 2026/11/30/(utc+9)/11/21/10: [amane](agents/list/amane.md)(v1) crash31-15 を統合 (9d30c4b7)。iterator/related 7 suites を検証予定。crash31-03 TypedArray/DataView 最終結果も記録。
- 2026/11/30/(utc+9)/11/21/39: [amane](agents/list/amane.md)(v1) crash31-03/18 の TypedArrayFrom/Of overlap を review。03->18の順で統合し、subclass construction と03の coercion/species 修正を併合する方針を記録。
- 2026/11/30/(utc+9)/11/22/17: [amane](agents/list/amane.md)(v1) merge15 の iterator/related 7 suites が86/86で完了。Date/Object/Reflect との回帰なし、crash31-19 Atomics 統合へ進む。
- 2026/11/30/(utc+9)/06/56/57: [crash31-19](agents/list/crash31-19.md)(v1) Atomics 系ドキュメントを `atomics-deviations.md` に統合 (正本)。`atomics-wait-semantics.md` を superseded とし `atomics-full.md` に正本参照を追記。許容逸脱 A/B/C/D/E/F/I の回帰テスト7件を追加 (ランタイム意味論変更なし)。検証は cargo slot 混雑のため再キュー中。
- 2026/11/30/(utc+9)/07/24/55: [crash31-19](agents/list/crash31-19.md)(v1) commit `87481025` の検証結果: focused `deviation_*` 7/7 pass、full lib 431 passed / 0 failed (cargo slot 経由、専用 target `/mnt/e/starail-target-crash31-19-atomics-deviation`)。新規 warning なし。
- 2026/11/30/(utc+9)/11/22/46: [amane](agents/list/amane.md)(v1) crash31-19 Atomics deviation manifest/tests を serial merge。runtime behavior 変更なし、追記4 file conflict は両側保持。統合 lib/focused 検証は後続。
- 2026/11/30/(utc+9)/11/23/15: [amane](agents/list/amane.md)(v1) crash31-19 を統合 (bca1e601)。full lib test をキューし、Atomics deviation と既存 merge の unit 回帰を確認予定。
- 2026/11/30/(utc+9)/11/24/10: [amane](agents/list/amane.md)(v1) merge19 の full lib が432/432で完了。remaining merge-tree を予測し、Proxy10/BigInt11/fallback07/TypedArray03 の runtime conflict を記録。
- 2026/11/30/(utc+9)/04/55/33: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03 専用記憶を作成し、proxy-remaining-conformance マージ検証の初期ログを記録
﻿# CHANGELOG
## 2026/11/30/(utc+9)/03/40/00 [kagetsu](agents/list/kagetsu.md) - proxy-remaining-conformance
- `src/vm.rs`: Proxy の IsCallable を target に依存 (再帰)、`typeof` 判定を `type_name` に統一、call/construct で非 callable target を明示 TypeError 化。
- `src/vm.rs`: getOwnPropertyDescriptor trap で ToPropertyDescriptor の get/set callable 検証を追加。`instanceof` を Proxy の [[GetPrototypeOf]] / [[Get]] 経由にし revocation で catch 可能な TypeError。
- `tests/proxy_remaining_conformance.rs` 新規追加 (7 tests)。`proxy_conformance` と合わせ 14/14 pass。既存失敗 13 件は起点 a3720572 と同一 (新規回帰なし)。
- `dev/bang-runtime/docs/proxy-remaining-conformance.md` 引継ぎメモ追加。起点 integration-round2 @ a3720572、branch proxy-remaining-conformance。push なし。
- commit `041afd1f`: 9 files changed, 324 insertions(+), 40 deletions(-). branch proxy-remaining-conformance (no push).
- 2026/11/30/(utc+9)/06/13/11: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03: proxy-remaining-conformance を merge-preview 統合。4件のログ conflict を追記型で解消し、両 descriptor check (既存 invalid descriptor + source accessor callable) を保持。対象テストは proxy 14/14・descriptor 24/24・object 36/37 (1件は起点既知失敗)、full cargo も slot で検証
- 2026/11/30/(utc+9)/06/46/01: [crash31-10](agents/list/crash31-10.md)(v1) crash31-10: Test262 Proxy/Reflect ES2022 fixes. vm.rs: Reflect.set receiver (ES2022 9.1.9) via new Vm::reflect_set, set_prototype_of SameValue(V,current)->true, Proxy non-callable trap -> TypeError, Reflect.get/has/deleteProperty RequireObjectCoercible. New tests/proxy_reflect_es2022.rs (5 tests) + handoff doc. Build/test queued on shared cargo slot (not yet verified). base eb11825f, branch crash31/10-proxy-reflect-t262, no push.- 2026/11/30/(utc+9)/06/49/10: [crash31-10](agents/list/crash31-10.md)(v1) follow-up: Reflect.set step 4.d falls through to 9.1.9 step 5 receiver descriptor checks (accessor / non-writable receiver returns false). commit 6899d8fc; build/test still queued on shared slot.
- 2026/11/30/(utc+9)/07/55/00: [crash31-10](agents/list/crash31-10.md)(v1) Test262 Proxy/Reflect run recorded (reports/crash31-10): Proxy 213 pass / 74 fail / 24 skip, Reflect 36 pass / 54 fail / 63 skip. 22 Proxy + 17 Reflect prior FAIL cases resolved; fix test helper Rc borrow; retry verification via slot.
- 2026/11/30/(utc+9)/08/10/00: [crash31-10](agents/list/crash31-10.md)(v1) verification complete via shared slot: run_file build OK; proxy_reflect_es2022 5/5, proxy_conformance 7/7, proxy_remaining_conformance 7/7, object_reflect_conformance 19/20 (one pre-existing entries failure). Final handoff doc updated. no push.
- 2026/11/30/(utc+9)/11/27/12: [amane](agents/list/amane.md)(v1) crash31-10 Proxy/Reflect follow-up を serial merge。Object01 target 検査と Proxy10 reflect_set/trap callability を併合、未参照 reflect_set_value を削除。統合 suites は後続。
- 2026/11/30/(utc+9)/11/27/50: [amane](agents/list/amane.md)(v1) crash31-10 を統合 (310cb1b0)。Proxy/Reflect/Object 7 suites を検証予定。reflect_set と Object01 target 検査を併合。
- 2026/11/30/(utc+9)/11/29/19: [amane](agents/list/amane.md)(v1) merge10 の Proxy/Reflect/Object suites が80/80で完了。crash31-11 BigInt diff を reviewし、Object01 wrapper side table を優先、Function global 重複回避のため crash30/11 を先行統合する方針。
- 2026/11/30/(utc+9)/06/35/41: [crash30-11](agents/list/crash30-11.md)(v1) crash30 task 11: global Function / Function.prototype / 組込み関数の own name-length ディスクリプタ / builtin prototype 公開の基盤を実装。新規テスト7件 (7/7 green)。`cargo test -j 1 --no-fail-fast` は 917 passed / 13 failed (既存 baseline と一致、回帰なし)。
- 2026/11/30/(utc+9)/11/30/46: [amane](agents/list/amane.md)(v1) crash30-11 Function global/prototype を serial merge。Proxy/Function prototype-chain arm を併合、BigInt11 の minimal Function 重複を回避。統合 function suite は後続。
- 2026/11/30/(utc+9)/11/31/24: [amane](agents/list/amane.md)(v1) crash30-11 を統合 (724a9b87)。Function/builtin/Object/Proxy 5 suites を検証予定。BigInt11 の Function 重複を回避。
- 2026/11/30/(utc+9)/11/35/55: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance が完了 (f93f6ff8)。targeted 97/97、Test262 module pass 50->485、残存218件を分類。
- 2026/11/30/(utc+9)/11/38/28: [amane](agents/list/amane.md)(v1) Function11 統合失敗2件を修正し57/57で確認。Object.prototype tag を維持し Function.prototype builtin tag を先行返却、Builtin/Method own descriptor/ownKeys 経路を復旧。
- 2026/11/30/(utc+9)/03/28/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性作業開始 (branch bigint-conformance、起点 integration-round2 @ a3720572)。以降この名で記録する。
- 2026/11/30/(utc+9)/03/45/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性完成 (branch bigint-conformance、起点 integration-round2 @ a3720572)。厳格 StringToBigInt / ToBigInt(ToPrimitive) / BigInt の符号・ゼロ規則 / `**` べき乗と負指数 RangeError / BigInt↔Number 正確比較 / asIntN/asUintN ToIndex と巨大 bits 対応 / BigInt.prototype.toString・valueOf・toLocaleString と descriptor 公開 / TypedArray・DataView 連携。tests/bigint_conformance.rs 19 件追加、cargo test lib 424 + integration 全件 green (5 ターゲットは起点と同一失敗で回帰なし)。低メモリ (CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 / -j 1)。詳細は dev/bang-runtime/docs/bigint-conformance.md。
- 2026/11/30/(utc+9)/03/46/00: [kuzunoha](agents/list/kuzunoha.md)(v1) commit f3e09ca9 (BigInt conformance 実装 + 19 tests + docs + identity/logs)。push なし。
- 2026/11/30/(utc+9)/11/41/07: [amane](agents/list/amane.md)(v1) crash31-11 BigInt conformance を serial merge。Object01 wrapper side table を主にし、BigInt coercion/@@toPrimitive を併合。minimal Function を削除し BigInt prototype を full Function へ接続。
- 2026/11/30/(utc+9)/11/42/07: [amane](agents/list/amane.md)(v1) crash31-11 を統合 (6fcb770a)。BigInt/Function/Object/TypedArray 8 suites を検証予定。wrapper side table と full Function を併合。
- 2026/11/30/(utc+9)/11/46/18: [amane](agents/list/amane.md)(v1) BigInt11 ObjectCtor の余分な brace を削除。再検証は109 pass / 1 known baseline fail、新規回帰なし。typed_array_static_from_and_of は crash31-03 で解消予定。
- 2026/11/30/(utc+9)/04/59/10: [crash30-06(v1)] identity registered and dedicated memory prepared (commit d13e934c)
## 2026/11/30/(utc+9)/03/52/33 [kozue](agents/list/kozue.md) - array-conformance-remaining
- Starail runtime: `Array.from` / `Array.fromAsync` (async iterator + async mapfn + Promise reaction ステートマシン) を追加。
- Starail runtime: species を真の `Symbol.species` 優先へ改善、array-like 汎用 length 強制、live hole/iteration セマンティクス、sort/copyWithin/fill/reverse の端数処理を改善。
- `tests/array_conformance_remaining.rs` (8 tests) と `agents/docs/array-conformance-remaining.md` を追加。
- 検証: array_conformance 9/9 + array_conformance_remaining 8/8。全 suite の既存 5 目標失敗は起点と同一。
- commit hash は `git log` の最新エントリを参照 (通常どおり追記専用)。
- 2026/11/30/(utc+9)/05/13/16: [crash30-06(v1)] merge-preview array-conformance-remaining: resolved vm.rs species conflict (genuine Symbol.species + string-key fallback + constructor guard preserved) and append-only log conflicts (full HEAD history + kozue unique sections, LF restored)
- 2026/11/30/(utc+9)/05/26/52: [crash30-06(v1)] array_conformance_remaining targeted test 8/8 pass via crash30 build slot; species + constructor guard resolution verified (commit af25b5fe)
- 2026/11/30/(utc+9)/05/46/32: [crash30-06(v1)] verification via crash30 build slot: array_conformance 9/9 + array_conformance_remaining 8/8 pass; full cargo --no-fail-fast 13 failures exactly matching canonical baseline (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1), no new regressions
- 2026/11/30/(utc+9)/08/10/00: [crash31-02(v1)] setup + Test262 Array runner: crash31-02 identity/memory, test262-array.sh (Array + ArrayIteratorPrototype, ES2023+ toSorted/toReversed/toSpliced/with excluded via T262_EXCLUDE), common runner opt-in exclude support, baseline report 1396 pass / 1336 fail / 378 skip, failure classification doc (150 areas / root-cause triage).
- 2026/11/30/(utc+9)/09/10/00: [crash31-02(v1)] ES2022 Array semantics: ArraySetLength via arr.length assignment (ToUint32/ToLength + RangeError; growth uses holes), Array.of builtin, includes/find/findLast/findLastIndex visit holes via Get, ArraySpeciesCreate propagates Get errors and falls back to intrinsic %Array% instead of a shadowable global. New tests/array_t262_regressions.rs (5 tests). Test262 Array 1396/1336/378 -> 1426/1306/378 (+30 net, 31 fixed / 1 exposed). Array suites 9/9 + 8/8 + 5/5 pass via crash30 cargo slot with unique target. Commits 55833433, de89a32a.
- 2026/11/30/(utc+9)/09/40/00: [crash31-02(v1)] full cargo test -j 1 --no-fail-fast via crash30 slot: lib 424/424 green; only the 5 canonical baseline targets still fail (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1 = 13), no new regressions. Corrected outdated lib expectation (findLastIndex on a hole now 1 per ES2022). Final commit (logs + expectation) recorded by git log.
- 2026/11/30/(utc+9)/11/47/10: [amane](agents/list/amane.md)(v1) crash31-02 Array conformance を serial merge。Array.of/length/species/hole を統合、追記4 file conflict は両側保持。統合 Array/Object suites は後続。
- 2026/11/30/(utc+9)/11/47/54: [amane](agents/list/amane.md)(v1) crash31-02 を統合 (5b18f142)。Array/Object/Iterator 6 suites を検証予定。
- 2026/11/30/(utc+9)/11/49/19: [amane](agents/list/amane.md)(v1) Array02 の統合6 suites が78/78で完了。BigInt/Function/Object/Iterator との回帰なし、strict04 統合へ進む。
- 2026/11/30/(utc+9)/04/58/50: [crash30-10](agents/list/crash30-10.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。

## 2026/11/30/(utc+9)/02/40/00 [mizuho](agents/list/mizuho.md) - strict/eval/with worktree init

- 新規 worktree \strict-eval-with\ (base 2cdf30ab)。strict/eval/with 信義完善への準備。


## 2026/11/30/(utc+9)/03/20/00 [mizuho](agents/list/mizuho.md) - strict/eval/with semantics

- src/ast.rs / src/parser.rs: Stmt::With 追加、oxc WithStatement 変換。
- src/compiler.rs: with の early error (strict) と WithEnter/WithLeave 生成、delete <識別子> の strict early error、strict 継承 (compile_with_strict / compile_function_body)。
- src/vm.rs: オブジェクト環境レコード (with_obj) による Load/Store/Delete 解決、strict rguments.callee poison-pill、直接/間接 eval の strict 継承・非文字列 Identity・捕捉可能 SyntaxError。
- 	ests/strict_eval_with.rs 追加 (23 tests, 23 green)。docs/strict-eval-with.md 追加。
- 2026/11/30/(utc+9)/04/21/44: [shizuru](agents/list/shizuru.md)(v1) identity 訂正 (mizuho -> shizuru)。strict/eval/with conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/05/00/53: [crash30-10](agents/list/crash30-10.md)(v1) merge-preview `strict-eval-with` (shizuru / 7c7c98f2) onto `f986fe23`: resolve append-only log conflicts by keeping current base and appending theirs-only sections (Symbol/Iterator/Object.create/Generator retained); add `tests/strict_eval_with.rs`.
- 2026/11/30/(utc+9)/05/41/01: [crash30-10](agents/list/crash30-10.md)(v1) full cargo (slot, unique target): 933 passed / 13 failed — 13 failures are the known canonical baseline (date x8, gc_stress x1, object_reflect_conformance x1, test262_harness x2, typedarray_conformance x1); strict_eval_with 23/23 green, no regressions from merge.
- 2026/11/30/(utc+9)/06/41/00: [crash31-04](agents/list/crash31-04.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。
- 2026/11/30/(utc+9)/08/35/00: [crash31-04](agents/list/crash31-04.md)(v1) strict-language lane 実装: compiler.rs に strict early error validator (予約名/eval・arguments 束縛・重複仮引数、strict 継承)、with/eval 完了値、for-in/of per-iteration env の後始末を追加。tests/strict_language.rs (14 tests) と Test262 language 6 subsets の baseline/after レポート・分類を追加。pass 1465→1474 (+9)、新規 regression なし。
- 2026/11/30/(utc+9)/11/51/41: [amane](agents/list/amane.md)(v1) crash31-04 strict-language conformance を serial merge。Function/eval conflict を両側保持で解決し、strict early-error/completion を統合。統合 strict suites は後続。
- 2026/11/30/(utc+9)/11/52/37: [amane](agents/list/amane.md)(v1) crash31-04 を統合 (703ce251)。strict/eval/Function/Iterator 5 suites を検証予定。
- 2026/11/30/(utc+9)/11/53/49: [amane](agents/list/amane.md)(v1) strict04 の統合5 suites が69/69で完了。Function/eval/Iterator との回帰なし、fallback07 統合へ進む。
- 2026/11/30/(utc+9)/05/02/00: [crash30-12](agents/list/crash30-12.md)(v1) crash30 task 12 (object-prototype-fallback) 着手。base f986fe23。
- 2026/11/30/(utc+9)/06/30/03: [crash30-12](agents/list/crash30-12.md)(v1) Object literal の既定 Object.prototype フォールバックと null-prototype 境界を修正。組み込み関数値 (Builtin/Method) が Function/Object prototype へ到達するよう補完。focused test 9件追加。cargo test --no-fail-fast = 919 passed / 13 failed (13件は既知 baseline、新規回帰なし)。
- commit 01b11b7d: crash30-12 object-prototype-fallback (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/06/40/00: [crash31-07](agents/list/crash31-07.md)(v1) crash31 task 07 (object-fallback-t262) 着手。base crash30/12 @ 01b11b7d。
- commit a0fa2388: crash31-07 builtin function own-property fallback + Test262 Object/Function subset (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/11/55/55: [amane](agents/list/amane.md)(v1) crash31-07 builtin own-property fallback を serial merge。wrapper/builtin own side table を併存、effective_proto/builtin_function_member を統合。統合 Object/Function suites は後続。
- 2026/11/30/(utc+9)/11/56/32: [amane](agents/list/amane.md)(v1) crash31-07 を統合 (573c2a22)。Object/Function/builtin 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/12/58: [amane](agents/list/amane.md)(v1) fallback07 の Builtin/Method Function surface を修正。user own property 限定早期 return、name/length/constructor、Object.prototype Method 束縛、既存 Method arm の fallback 委譲を復元し、Object.create.length 期待をES2022の2へ修正。6 suites 83/83で確認。
- 2026/11/30/(utc+9)/04/54/21: [crash30-05](agents/list/crash30-05.md)(v1) crash30 task 05 セッション初期セットアップ。identity/専用記憶/agentslist/cmdlog を追記 (既存の途中変更は保持)。

## 2026/11/30/(utc+9)/03/55/00 [yayoi](agents/list/yayoi.md)(v1) - number-math-conformance

- `gc.rs`: ES2022 の Math 全関数 / Number 静的・prototype メソッドの Builtin 追加、`name()` / `is_proto_method()` 更新。
- `vm.rs`: ToNumber 文字列解釈 (`Infinity` / `0x` 等) 改善と完全 ToNumber (`to_number_full`)、Math 全関数 (丸め / ±0 / NaN / Infinity / pow / hypot / imul / clz32 / fround / random 等)、Number 定数・静的メソッド・prototype メソッド (toString(radix)/toFixed/toExponential/toPrecision/valueOf)、ディスクリプタ公開、`new Number()` ラッパー、`Math[Symbol.toStringTag]`。
- `tests/number_math_conformance.rs` 新規追加 (13 tests、全 green)。全体回帰はベース既存の失敗のみ (date / gc_stress / object_reflect / test262_harness / typedarray)。
- 2026/11/30/(utc+9)/05/20/36: [crash30-05](agents/list/crash30-05.md)(v1) number-math merge の対象テスト 13/13 green を記録。全体 cargo (--no-fail-fast) を slot 経由で実行中。
- 2026/11/30/(utc+9)/05/25/17: [crash30-05](agents/list/crash30-05.md)(v1) number-math-conformance merge preview 完了。BigInt/Number ヘルパー併存を確認、4つの append-only ログ競合を両側保持で解消。対象 13/13 green、全体 923 passed / 13 failed (既存ベースラインと同一、新規失敗なし)。commit bea04c4f / 2a9ac5b6。

## 2026/11/30/(utc+9)/07/22/00 [crash31-12](agents/list/crash31-12.md)(v1) - Number/Math Test262

- Add `dev/bang-runtime/scripts/test262-number-math.sh` and
  `reports/test262-number-math.md` baseline: 398 pass / 214 fail / 55 skip on
  `built-ins/Number` + `built-ins/Math` (corpus 4e4505c3).
- `gc.rs`: add `GlobalIsFinite` / `GlobalIsNaN` builtins for the ES2022 global
  numeric helpers; `name` / `operation` mappings updated.
- `vm.rs`: synthesise own `name` / `length` descriptors for builtin functions
  (`builtin_length` table), fix non-configurable `delete`, initialise
  `Number.prototype.[[NumberData]]` to +0, bind global `parseInt` / `parseFloat`
  / `isFinite` / `isNaN`, fix `Number.MIN_VALUE` (2^-1074), `Number("+0x..")`,
  `Math.pow(±1, ±∞)`, `Math.round` edge cases, all-argument coercion in
  `Math.min` / `Math.max`, and exact significant-digit rounding plus argument
  validation in `toExponential` / `toPrecision`.
- `tests/number_math_conformance.rs`: add 8 Test262-derived regression tests.
- `reports/test262-number-math-classification.md`: baseline failure classes and
  out-of-scope ES2023+/runner-gap classification.

## 2026/11/30/(utc+9)/10/50/00 [crash31-12](agents/list/crash31-12.md)(v1) - verification

- Focused `number_math_conformance` 23/23 green (10 new tests).
- Test262 Number/Math final: 485 pass / 127 fail / 55 skip (baseline 398/214/55;
  +87 pass, -87 fail).
- Full cargo suite: 933 pass / 13 fail / 44 targets; 13 failures match base
  canonical set; no regressions.
- 2026/11/30/(utc+9)/12/16/00: [amane](agents/list/amane.md)(v1) crash31-12 Number/Math conformance を serial merge。BigInt/Number prototype/primitive を併合し、Builtin arity を Number/Math 補正+既存 fallback で統一。統合 suites は後続。
- 2026/11/30/(utc+9)/12/16/37: [amane](agents/list/amane.md)(v1) crash31-12 を統合 (1decc2d5)。Number/Math/Function/BigInt/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/24/44: [amane](agents/list/amane.md)(v1) Number12 の Builtin/Method descriptor name を function_name() へ統一し、null-prototype hasOwnProperty fallback と Builtin user property delete を修正。Function Promise 誤表示と fallback 3件を解消、5 suites 74/74で確認。

## 2026/11/30/(utc+9)/06/17/36 [crash30-16](agents/list/crash30-16.md) - crash30/16-string-utf16 (base f986fe23)

- String UTF-16 residual: String.prototype charAt/charCodeAt/codePointAt now coerce receiver via RequireObjectCoercible+ToString (custom toString respected) and position via ToNumber/ToIntegerOrInfinity (Symbol/BigInt TypeError, arrays/objects ToPrimitive); lone-surrogate code-unit paths preserved; fromCharCode/fromCodePoint argument coercion aligned. No ES2024 isWellFormed/toWellFormed.
- Builtin name/length: added Builtin::arity(); Value::Builtin/Value::Method expose name/length as non-writable, non-enumerable, configurable own data properties (incl. bound methods and Object.getOwnPropertyNames); Object.getOwnPropertyDescriptor routes these values through builtin_own_data.
- Tests: dev/bang-runtime/crates/starail-engine/tests/string_utf16_residual.rs (8 tests) all green. Full cargo test -j 1 --no-fail-fast: 13 failures in the same 5 baseline targets (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1) - no new regressions.
- Docs: dev/bang-runtime/docs/string-utf16-residual.md. All cargo via crash30 slot script with unique target /mnt/e/starail-target-crash30-16-string-utf16. No push.
- [2026/11/30/(utc+9)/06/18/04] commit 9a3f97f6 (crash30/16-string-utf16): crash30-16 String UTF-16 coercion / builtin name-length descriptors + 8 focused tests + identity/logs.

## 2026/11/30/(utc+9)/06/56/50 [crash31-06](agents/list/crash31-06.md) - session setup

- Registered identity crash31-06 (v1), self-intro `agents/list/crash31-06.md`, dedicated memory `.agents/memory/crash31-06.md`, append-only logs. Branch `crash31/06-string-t262` @ base `9a179c62`. Unique target `/mnt/e/starail-target-crash31-06-string-t262`; all cargo via crash30 slot. ES2024 isWellFormed/toWellFormed out of scope. No push.

## 2026/11/30/(utc+9)/07/17/05 [crash31-06](agents/list/crash31-06.md) - String ES2022 implementation (verification pending)

- String Test262 baseline captured with base-commit `run_file`: 521 pass / 619 fail / 83 skip. Failure classification recorded in `dev/bang-runtime/docs/string-t262.md`.
- Engine: String.prototype receiver coercion (RequireObjectCoercible + ToString, Symbol TypeError), UTF-16 code-unit semantics for at/startsWith/endsWith/pad*/repeat/trim*/split, ToIntegerOrInfinity/Symbol-safe numeric args, ToUint32 split limit, ES2022 builtin `length` values (fromCharCode 1, padStart/padEnd 1). ES2024 isWellFormed/toWellFormed untouched.
- Tests: new `tests/string_t262_semantics.rs` (7 tests); updated arity expectation in `tests/string_utf16_residual.rs`. Verification still queued on the crash30 cargo slot.

## 2026/11/30/(utc+9)/07/21/07 [crash31-06](agents/list/crash31-06.md) - split limit=0 guard

- `String.prototype.split` no longer injects a `[""]` element when the computed limit is 0 (ES2022 `lim = ToUint32(limit)`). Verification pending.

## 2026/11/30/(utc+9)/08/52/33 [crash31-06](agents/list/crash31-06.md) - argument ToString coercion + test expectation fixes

- `to_string_arg_units` now routes object arguments through ToPrimitive(hint string), so custom `toString` is honoured for String method arguments (spec ToString).
- Regression test rewritten to use `String.prototype.<m>.call(obj, ...)`; corrected endsWith endPosition and split-limit expectations. Full suite confirmed the 13 pre-existing baseline failures only (no new engine regressions).

## 2026/11/30/(utc+9)/09/32/50 [crash31-06](agents/list/crash31-06.md) - String.prototype at/concat call dispatch

- Added `StrAt` and `StrConcat` to `Builtin::is_proto_method()` so `String.prototype.at.call(s, i)` / `concat.call(s, ...)` route through `invoke_method` with an explicit receiver instead of falling through to `call_builtin` (which returned `undefined`).

## 2026/11/30/(utc+9)/10/22/37 [crash31-06](agents/list/crash31-06.md) - final verification

- Test262 String (final): 706 pass / 434 fail / 83 skip vs baseline 521 / 619 / 83 => +185 pass, -185 fail. Engine changes: receiver ToString coercion, UTF-16 code units, ToIntegerOrInfinity/ToUint32 argument coercion, ES2022 length descriptors, StrAt/StrConcat prototype-method dispatch. ES2024 isWellFormed/toWellFormed untouched.
- Full Rust suite: only the 13 pre-existing baseline failures remain (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1).
- 2026/11/30/(utc+9)/12/27/14: [amane](agents/list/amane.md)(v1) crash31-06 String conformance を serial merge。numeric helper と UTF-16/coercion helper を併合し、Builtin/Method surface を保持。統合 String suites は後続。
- 2026/11/30/(utc+9)/12/27/53: [amane](agents/list/amane.md)(v1) crash31-06 を統合 (214217f8)。String/Number/Function/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/36/57: [amane](agents/list/amane.md)(v1) String06 primitive_method brace と重複 Builtin/Method arm を修正し、padStart/padEnd を function_length の1引数リストへ追加。trim.length 期待をES2022の1へ修正し、5 suites 59/59で確認。
- 2026/11/30/(utc+9)/04/59/00: [crash30-08](agents/list/crash30-08.md)(v1) セッション初期セットアップ。既存の部分 identity を保持したまま登録、専用記憶を作成、merge-preview 対象と制約を記録。

- 2026/11/30/(utc+9)/03/49/07: [kagetsu](agents/list/kagetsu.md) Starail runtime ES2022 async/await 残意味論実装 (branch async-await-remaining、起点 integration-round2 @ a3720572)。thenable assimilation in await、executor 例外の Promise reject 化 (外側 try への漏洩防止)、ネスト await、async function の非 constructible 化、Promise サブクラス species / `this` 対応を実装。tests/async_await_remaining.rs 20 件 green、424 unit ほか integration 全件 (既知失敗 12 件は起点と同一)。詳細は dev/bang-runtime/docs/async-await-remaining.md。
- 2026/11/30/(utc+9)/04/21/44: [sazanka](agents/list/sazanka.md)(v1) identity 訂正 (kagetsu -> sazanka)。async/await remaining conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/06/30/00: [crash30-08](agents/list/crash30-08.md)(v1) async-await-remaining の merge-preview を検証。対象テスト84件 + unit 424 件 green、全スイートは既知13件のみ失敗 (回帰なし)。

- 2026/11/30/(utc+9)/06/42/03: [crash31-05](agents/list/crash31-05.md)(v1) セッション初期セットアップ。identity 登録・専用記憶作成・Test262 Promise ベースライン (14 pass / 142 fail / 576 skip) と ES2022 失敗分類着手を記録。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) Test262 Promise/async ES2022 適合改善。capability (this/NewPromiseCapability)、combinator の直接 Invoke、thenable thenAction 保持、Promise メソッド独自プロパティ優先、builtin arity を修正。回帰 11 件追加。Test262 Promise 56->68 pass (同一ハーネス)、既知失敗以外の回帰なし。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) 数値訂正: Test262 Promise は同一ハーネス baseline 56/208/468 -> 77/187/468 (+21 pass / -21 fail、FAIL->PASS 21 件、回帰 0)。
- 2026/11/30/(utc+9)/12/39/31: [amane](agents/list/amane.md)(v1) crash31-05 Promise conformance を serial merge。Builtin/Method property を統合 helper へ統一し、Promise capability/combinator/thenable を併合。統合 Promise suites は後続。
- 2026/11/30/(utc+9)/12/40/09: [amane](agents/list/amane.md)(v1) crash31-05 を統合 (2271788b)。Promise/async/Function 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/44/53: [amane](agents/list/amane.md)(v1) Promise05 の内部 Promise arity を builtin_length へ統合。executor/combinator element の length 0 を修正し、6 suites 72/72で確認。
- 2026/11/30/(utc+9)/06/32/42: [crash30-13](agents/list/crash30-13.md)(v1) Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry の prototype メソッドを own 非列挙データプロパティとして公開。WeakRef/Finalization builtin を is_proto_method に追加し .call/.apply を対応。フォーカス14件 + 回帰444件通过 (date.rs 8件は事前失敗)。

- [2026/11/30/(utc+9)/07:24/00] [crash31-08](agents/list/crash31-08.md) collection Test262 baseline (244/533/112) + ES2022 fixes (descriptors/iterator/weak) + 10 regressions (build pending)

- [2026/11/30/(utc+9)/10/25/00] [crash31-08](agents/list/crash31-08.md) collection Test262 final 517/372/0 (+273/-161/-112); ES2022 descriptors/iterator/weak semantics + 10 regressions + isConstructor harness + runner fix (no push)
- 2026/11/30/(utc+9)/12/46/51: [amane](agents/list/amane.md)(v1) crash31-08 Collection conformance を serial merge。String/共通/Collection arity を f64 で統合し、統合 helper/descriptor/has_property を保持。統合 Collection suites は後続。
- 2026/11/30/(utc+9)/12/47/40: [amane](agents/list/amane.md)(v1) crash31-08 を統合 (baedfdee)。Collection/MapSet/builtin/Function/Promise と isConstructor を検証予定。
- 2026/11/30/(utc+9)/12/53/22: [amane](agents/list/amane.md)(v1) Collection08 arity brace と MapSet/WeakMapSet length を修正し、50/50 + is_constructor 1/1で確認。重複 Builtin/Method arm も除去。
- 2026/11/30/(utc+9)/04/58/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 parallel trial task 01: pending branch `modules-namespace-conformance` (f22b1bb5 / 84515421) を `crash30/01-modules-namespace` (base f986fe23) へ merge preview。共有 append-only ログ (agents-log / agentslist / cmdlog) のコンフリクトを両側保持で解消、vm.rs は自動マージで双方の変更 (star-export 順序入替 + @@toStringTag フラグ) を維持。低メモリ build slot 経由で modules_namespace_conformance 対象テストと全体 cargo を検証。詳細は本文ログ参照。
- 2026/11/30/(utc+9)/05/36/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 task 01 検証完了。低メモリ build slot (CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-01-modules-namespace) で `cargo test -j 1 --test modules_namespace_conformance` 14/14、`--test modules` 60/60、`--test dynamic_import` 13/13、全体 `cargo test -j 1 --no-fail-fast` は 924 passed / 13 failed / 5 binaries。失敗13件は親が記録した base 141fc537 の既存失敗 (date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 / typedarray_conformance 1) と完全一致し、親910件からの+14は本件の新規テスト14件。新規回帰なし。
- 2026/11/30/(utc+9)/06/41/30: [crash31-09](agents/list/crash31-09.md)(v1) identity setup on crash31/09-modules-t262 (base crash30/01-modules-namespace @ 163a00d0). No engine change.
- 2026/11/30/(utc+9)/07/16/00: [crash31-09](agents/list/crash31-09.md)(v1) WIP: Test262 module runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic fixes + regressions. Build/test pending on cargo slot.
- 2026/11/30/(utc+9)/10/26/00: [crash31-09](agents/list/crash31-09.md)(v1) Test262 module-code runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic/early-error fixes + regressions. Targeted 97 green; full suite 13 pre-existing failures unchanged; Test262 pass 50->485, skip 598->52. No push.
- 2026/11/30/(utc+9)/12/55/09: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance を serial merge。namespace exotic descriptor/define を追加し、Builtin/wrapper 経路を保持。統合 module suites は後続。
- 2026/11/30/(utc+9)/12/55/43: [amane](agents/list/amane.md)(v1) crash31-09 を統合 (5ee664ff)。module/namespace/strict 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/56/47: [amane](agents/list/amane.md)(v1) Modules09 の統合5 suites が111/111で完了。namespace/Builtin/wrapper の回帰なし、TypedArray03 統合へ進む。
- 2026/11/30/(utc+9)/04/59/30: [crash30-09](agents/list/crash30-09.md)(v1) initial setup: identity, dedicated memory, cmdlog/agentslist/changelog entries for crash30 ID 09.
- 2026/11/30/(utc+9)/03/54/00: [yukina](agents/list/yukina.md)(v1) ES2022 TypedArray/DataView 残り準拠 (branch `typedarray-remaining-conformance` from `integration-round2` @ `a3720572`): prototype accessor descriptors, integer-index exotic semantics, detached/resizable buffers, species for slice/subarray/map/filter/ArrayBuffer.slice, DataView offsets. Added `tests/typedarray_remaining.rs` (9 tests, all green). Details: `dev/bang-runtime/docs/typedarray-remaining-conformance.md`.
- 2026/11/30/(utc+9)/03/56/00: commit `3a8b0bed` (11 files, +805/-41) recorded for the above TypedArray/DataView conformance work.
- 2026/11/30/(utc+9)/05/01/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview of typedarray-remaining-conformance: code auto-merged clean, shared append-only logs conflicted and resolved by appending only unique incoming lines.
- 2026/11/30/(utc+9)/05/08/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview commit: typedarray-remaining-conformance auto-merged in vm.rs/gc.rs/tests/docs; append-only log conflicts resolved by keeping current-base lines and appending incoming unique lines. BigInt conversion path unchanged. Test verification in progress.
- 2026/11/30/(utc+9)/05/26/00: [crash30-09](agents/list/crash30-09.md)(v1) targeted verification of merge b107048c: 9+5+12+11+8 integration tests and 16 atomics unit tests all green; BigInt conversion regressions preserved.
- 2026/11/30/(utc+9)/05/41/00: [crash30-09](agents/list/crash30-09.md)(v1) full cargo verification: 919 passed / 12 failed in 4 documented pre-existing suites (date/gc_stress/object_reflect_conformance/test262_harness); no new regressions from typedarray merge.

## 2026/11/30/(utc+9)/06/52/00 [crash31-03](agents/list/crash31-03.md)

- Add ES2022 TypedArray residual fixes (ToIndex truncation, NewTarget prototype selection) + 6 Rust regressions; report doc. Verification pending.

## 2026/11/30/(utc+9)/11/00/00 [crash31-03](agents/list/crash31-03.md)

- Final verification: all 5 TypedArray suites green; Test262 TypedArray category 461 pass / 413 fail / 1853 skip (+42/-42 vs pre-fix). Report updated with ES2022 classification and blockers.
- 2026/11/30/(utc+9)/12/58/22: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance を serial merge。prototype-method 一覧を TypedArray/ArrayBuffer と Date/Intl 併存で統合。misslog 両側報告を保持。統合 suites は後続。
- 2026/11/30/(utc+9)/12/58/55: [amane](agents/list/amane.md)(v1) crash31-03 を統合 (236de7da)。TypedArray/DataView/Date/GC 7 suites を検証予定。
- 2026/11/30/(utc+9)/13/00/08: [amane](agents/list/amane.md)(v1) TypedArray03 の統合7 suites が70/70で完了。Date/GC/prototype dispatch の回帰なし、TypedArray18 統合へ進む。

## 2026/11/30/(utc+9)/07/20/00 [crash31-18](agents/list/crash31-18.md)

- TypedArray.from/of: subclass receiver を func_super / [[Prototype]] で解決し、`new C(len)` (TypedArrayCreate) で生成するように変更。
- growable SharedArrayBuffer: length 引数なしの view を length-tracking とし、grow 時に length/byteLength と Atomics 用 SharedView.elements を追従。grow の戻り値を undefined に修正。Float16 は対象外。
- 回帰テスト `tests/typedarray_subclass_residual.rs` (8 tests) と記録を追加。

## 2026/11/30/(utc+9)/09/15/00 [crash31-18](agents/list/crash31-18.md)

- fix: gc.rs `is_proto_method` に `TypedArrayFrom` / `TypedArrayOf` を追加し、receiver 付き経路へ流す (全 from/of 回帰テスト green)。
- focused `typedarray_subclass_residual` 8/8 PASS、full crate は従来の Date 8件のみ失敗。
- SAB grow の戻り値変更は既存 unit test との互換のため取り消し (view tracking は維持)。
- 2026/11/30/(utc+9)/13/02/09: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass を serial merge。track_length に統一し、subclass constructor と SAB grow view tracking を併合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/02/50: [amane](agents/list/amane.md)(v1) crash31-18 を統合 (ffd7743b)。subclass/TypedArray/Date/GC 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/04/03: [amane](agents/list/amane.md)(v1) TypedArray18 の統合6 suites が65/65で完了。subclass/SAB/Date/GC の回帰なし、Test262 manifest20 統合へ進む。
- [2026/11/30/(utc+9)/06/43/51] [crash31-20](agents/list/crash31-20.md)(v1) crash31 task 20 (t262-manifest-negative) started at base fa1d97c3; identity registered, scope = ES2022 manifest + negative validation, no engine semantics change.
- [2026/11/30/(utc+9)/06/50/00] [crash31-20](agents/list/crash31-20.md)(v1) ES2022 Test262 manifest module + generator binary + staged negative observation added; runner strict-negative validation is opt-in. No engine semantics change.
- [2026/11/30/(utc+9)/07/05/00] [crash31-20](agents/list/crash31-20.md)(v1) commit 7c30b02c: ES2022 Test262 manifest module / generator / negative observation / opt-in strict runner validation / report skeleton. cargo verification queued on shared slot; no push.
- [2026/11/30/(utc+9)/07/15/00] [crash31-20](agents/list/crash31-20.md)(v1) first unit run 14 pass / 2 fail (scope denylist gating, uncaught-error prefix); both fixed in test262_manifest.rs, re-test queued via slot. No engine semantics change.
- [2026/11/30/(utc+9)/07/48/00] [crash31-20](agents/list/crash31-20.md)(v1) WSL home read-only broke the shared zig cc wrapper (cache ReadOnlyFileSystem + clang bus error); re-test via same slot with system gcc on PATH. Environment issue only, no engine/source change.
- [2026/11/30/(utc+9)/07/55/00] [crash31-20](agents/list/crash31-20.md)(v1) verification green: 16/16 manifest+negative unit tests, examples build via slot with system gcc. Manifest generation from corpus 2a1ade3 in progress.
- [2026/11/30/(utc+9)/08/05/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: first manifest artifact had a double-comma JSON defect (stable hash but invalid JSON). Fixed with regression assertion; regenerating. Old hash 9fca3b41... superseded.
- [2026/11/30/(utc+9)/08/15/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: 22 module tests wrongly flagged unknown-phase because Test262 `resolution` phase was missing from the allowlist; added it with a unit test and regenerated manifest. Hash superseded again.
- [2026/11/30/(utc+9)/08/30/00] [crash31-20](agents/list/crash31-20.md)(v1) task complete: 17/17 tests green, frozen ES2022 manifest published (hash f2cf3112..., 47463 in-scope / 36535 runnable / 17560 skip reasons / 4278 negative / 0 invalid), report written. No engine semantics change, no push.
- [2026/11/30/(utc+9)/08/32/00] [crash31-20](agents/list/crash31-20.md)(v1) commits: 7c30b02c (manifest/negative module + generator + runner opt-in + identity), 3bc83e1a (frozen manifest hash f2cf3112 + 17/17 verification + report). No push.
- 2026/11/30/(utc+9)/13/05/27: [amane](agents/list/amane.md)(v1) crash31-20 Test262 manifest を serial merge。run_file module/negative usage を併存し、manifest generator/observation/strict validation を統合。engine semantics 変更なし。
- 2026/11/30/(utc+9)/13/06/05: [amane](agents/list/amane.md)(v1) crash31-20 を統合 (c3808f30)。manifest unit と t262_manifest/run_file build を検証予定。
- 2026/11/30/(utc+9)/13/07/11: [amane](agents/list/amane.md)(v1) manifest20 の unit 17/17 と examples build が完了。残り crash30 候補の洗い出しへ進む。
- 2026/11/30/(utc+9)/13/08/06: [amane](agents/list/amane.md)(v1) 残り crash30-07/15/18/21 と crash31-17 を audit。class-private->async-generator->RegExp->property split の順で統合し、GC split は最後に判断。
- 2026/11/30/(utc+9)/04/58/45: [crash30-07](agents/list/crash30-07.md)(v1) identity 設定 (自己紹介・agentslist・専用記憶) と merge preview 記録を追加。前回 MISSTEP の未 commit ログ差分を保持して commit する。
- 2026/11/30/(utc+9)/03/45/00: [kotori](agents/list/kotori.md)(v1) Starail runtime ES2022 class private elements (branch `class-private-elements` from `integration-round2` @ `a3720572`): `vm.rs` で public/private instance field を `InstanceFieldInit` の宣言順リストへ統合し、`#v = 7; f = this.#v;` を修正。`compiler.rs` で入れ子 class の private name 保持変数へ `DeclareVar` を追加し ReferenceError を修正。新規 `tests/class_private_elements.rs` (20 tests, all green) と `docs/class-private-elements.md`。full cargo test の失敗は起点と同一で新規回帰なし。`strict-eval-with` は未変更。
- 2026/11/30/(utc+9)/05/27/00: [crash30-07](agents/list/crash30-07.md)(v1) `class-private-elements` (e993ff0c) を f986fe23 へ 3-way merge。追記専用ログ 3 ファイルのみ conflict し ours+theirs 追記で解決、コード側は auto-merge clean。strict/generator 操作の焦点 tests 5 件を追加し `class_private_elements` 25/25、`function_class_conformance` 15/15、`generator_async_conformance` 8/8 green を確認。slot script + 専用 target を使用、push なし。
- 2026/11/30/(utc+9)/06/03/51: [crash30-07](agents/list/crash30-07.md)(v1) full `cargo test -j 1 --no-fail-fast` を slot 経由で完了。935 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。13 失敗は baseline と同一で新規回帰なし (baseline 910 + 新規 25 = 935)。
- 2026/11/30/(utc+9)/13/08/45: [amane](agents/list/amane.md)(v1) crash30-07 class-private を serial merge。strict/generator private scope を統合、追記4 file conflict は両側保持。統合 class suite は後続。
- 2026/11/30/(utc+9)/13/09/27: [amane](agents/list/amane.md)(v1) crash30-07 を統合 (ef1b39b7)。private/strict/generator/class 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/10/43: [amane](agents/list/amane.md)(v1) class-private07 の統合4 suites が62/62で完了。private/strict/generator/class の回帰なし、async-generator18 統合へ進む。
- 2026/11/30/(utc+9)/05/22/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `45bd234a` — async generator の yield 値 auto-await と yield* over async iterables を実装 (AwaitAsyncGen / LoadAsyncResult / MakeIter asyncIterator 優先)、テスト5件と設計メモを追加。検証は cargo slot 待ちで継続。
- 2026/11/30/(utc+9)/06/30/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `e893b80e` — AwaitAsyncGen を自己完結型へ改訂 (fulfilled は同期解決、pending のみ中断)、async iterator は ForeignIter で包まず保持、async generator の .throw() は pending_throw 注入方式へ。検証: cargo check 0 error、full cargo test で新規 5/5・lib 424/424・generator_async_conformance 8/8 pass、既知 13 failures のみ (新規回帰なし)。
- 2026/11/30/(utc+9)/13/12/24: [amane](agents/list/amane.md)(v1) crash30-18 async-generator を serial merge。async iterator 優先と iter_get_method 検査を併合し、auto-await/yield*/throw protocol を統合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/13/15: [amane](agents/list/amane.md)(v1) crash30-18 を統合 (a300ba86)。async-gen/generator/iterator/Promise 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/14/16: [amane](agents/list/amane.md)(v1) async-generator18 の統合4 suites が41/41で完了。iterator/Promise の回帰なし、RegExp15 統合へ進む。

## 2026/11/30/(utc+9)/06/42/46 [crash30-15](agents/list/crash30-15.md)

- feat(regexp): ES2022 residual conformance (dotAll code units, ctor return, descriptors, legacy exec Array)
- test(regexp): add 9 focused ES2022 residual regressions
- docs(regexp): record residual fixes and verification in dev/bang-runtime/docs/regexp-es2022-residual.md
- 2026/11/30/(utc+9)/13/15/38: [amane](agents/list/amane.md)(v1) crash30-15 RegExp residual を serial merge。RegExp flag getter/constructor と Number/TypedArray 経路を併合。統合 RegExp suites は後続。
- 2026/11/30/(utc+9)/13/16/32: [amane](agents/list/amane.md)(v1) crash30-15 を統合 (c311753d)。RegExp/String/Proxy 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/17/46: [amane](agents/list/amane.md)(v1) RegExp15 の統合6 suites が62/62で完了。property/GC structural splits は conflict リスクと ES2022 必要性から defer、統合 HEAD の full regression へ進む。
- 2026/11/30/(utc+9)/13/18/20: [amane](agents/list/amane.md)(v1) 統合 HEAD の full Cargo regression をキュー。branch-local 改善は統合結果と混同せず、fresh Test262 前に failure set を確定する。
- 2026/11/30/(utc+9)/13/43/11: [amane](agents/list/amane.md)(v1) 統合 full regression の6失敗を修正。Array.fromAsync GC root、Bound Method 期待、GC 閾値、SAB ToIndex 期待、harness Symbol/Test262Error を訂正し focused 4/4。full retry 予定。
- 2026/11/30/(utc+9)/13/43/52: [amane](agents/list/amane.md)(v1) full regression retry をキュー。harness 12件と full suite を d8852899 で再検証する。
- 2026/11/30/(utc+9)/13/49/41: [amane](agents/list/amane.md)(v1) 統合 full regression が0 failure (harness 12/12、lib 449/449、全 integrations green)。fresh Test262 core11+追加 categories をキュー。
- 2026/11/30/(utc+9)/14/26/38: [amane](agents/list/amane.md)(v1) fresh Test262 の継続状態を記録し、frozen policy と ES2022 evidence checklist の read-only audit を2体起動。ES2022 claim は保留。\n- 2026/11/30/(utc+9)/14/31/26: [amane](agents/list/amane.md)(v1) 一時 failure triage の Modules raw failure 過少集計を報告。runtime/fresh Test262/full regression への影響なし。修正は指示待ち。\n- 2026/11/30/(utc+9)/19/12/12: [amane](agents/list/amane.md)(v1) fresh Test262 全23カテゴリを公開。ES2022 in-scope evaluated union は9562 pass / 5682 fail / 2333 skip（54.40%、skip 13.27%、manifest coverage 37.03%）。full Cargo 0 failed。runner/strict-negative/coverage blocker により ES2022 は未達成。ES2022.md と監査文書を更新。\n

## 2026/11/30/(utc+9)/21/18/00 [amane-classify](agents/list/amane-classify.md)

- docs(test262): publish the ES2022 failure classification for all 5,682 deduplicated in-scope failures.
- Reconstruct the failure union by path, remove 64 Atomics/TypedArray duplicate observations, and classify feature/root cause/disposition/owner/priority/leverage.
- Add Wave 2 ordering and separate runner artifacts, harness-helper candidates, standalone fixtures, negative-policy false passes, and genuine engine failures.
- Validate counts, unique paths, representative paths, manifest hash, 23 input report hashes, UTF-8/BOM, and append-only logs. No Cargo/Test262 run, no push, and no ES2022 claim.
- 2026/12/01/(utc+9)/04/57/22: [amane](agents/list/amane.md)(v1) `es2022-fail-classify` を統合。\\n
# CHANGELOG

## Unreleased
- 2026/11/30/(utc+9)/10:12/00: [crash31-11](agents/list/crash31-11.md)(v1) Starail runtime BigInt ES2022 適合性改善 (branch `crash31/11-bigint-t262`、起点 `b0ed4905`)。StringToBigInt の空文字/非10進符号、ToBigInt と `BigInt()` の分離、`asIntN`/`asUintN` の ToIndex/ToBigInt、Object ラッパーと BigInt.prototype の unbox、Number(bigint)、BigInt の `++`/`--` (`Op::NumericOne`)、ToPrimitive の Object.prototype フォールバックと `@@toPrimitive` 検証、Function global を実装。Test262 BigInt を 23 pass/31 fail/23 skip → 46 pass/8 fail/23 skip に改善。`tests/bigint_t262.rs` 12件追加・`bigint_conformance.rs` 期待値訂正。cargo test bigint 9/9・conformance 20/20・t262 12/12 green、全体回帰は既知5ターゲットのみ。制約は `dev/bang-runtime/docs/bigint-t262-conformance.md`。
- 2026/11/30/(utc+9)/06/40/00: [crash31-11](agents/list/crash31-11.md)(v1) BigInt Test262 適合性セッション開始。worktree `crash31-11-bigint-t262` / branch `crash31/11-bigint-t262` / 起点 `b0ed4905`。identity・専用記憶・作業ログを初期化。
- 2026/11/30/(utc+9)/04/59/00: [crash30-04](agents/list/crash30-04.md)(v1) identity/memory/cmdlog 初期化を commit (98d6a570)。既存の identity/log 変更は保持。
- 2026/11/30/(utc+9)/05/15/00: [crash30-04](agents/list/crash30-04.md)(v1) bigint-conformance の merge-preview を commit (8c83bdbd、merge commit)。共有ログ4件の競合は両側保持で解消、vm.rs は BigInt/Number 両腕を検証して維持。bigint 9/9・bigint_conformance 19/19 green、全体回帰は canonical baseline と同一 (424 unit + 既知13件)。
- 2026/11/30/(utc+9)/04/48/30: [crash30-04](agents/list/crash30-04.md)(v1) `bigint-conformance` merge-preview セッションを開始。worktree `crash30-04-bigint` / branch `crash30/04-bigint` / 起点 `f986fe23`。identity・専用記憶・作業ログを初期化し、以降 BigInt と Number の両意味論を保持して統合確認を行う。
- 2026/11/30/(utc+9)/03/35/51: [tsukimori](agents/list/tsukimori.md)(v1) Starail runtime ES2022 module namespace conformance 拡張 (branch modules-namespace-conformance、起点 integration-round2 @ a3720572)。循環中に生成された namespace が `export *` の名前を取りこぼす不具合を修正 (`finalize_star_exports` を `refresh_namespace` より先に実行)、namespace の `Symbol.toStringTag` を spec 通り non-writable/non-enumerable/non-configurable に設定。新規 `tests/modules_namespace_conformance.rs` 14 件 (namespace exotic object / live bindings / export * / 曖昧解決 / default / cyclic TDZ / dynamic import / TLA+Promise) 追加、14/14 green、lib 424/424 green (低メモリ CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/modules-namespace-conformance.md。
- 2026/11/30/(utc+9)/02/55/00: [kirin](agents/list/kirin.md)(v1) Starail runtime builtin prototype 公開 (branch builtin-prototype-exposure、起点 0bc77559)。Object/Array/String/RegExp/Promise/Reflect/Error の prototype へメソッドを列挙不可データプロパティとして公開し、`.call/.apply/Reflect.apply` を receiver 付き経路へ接続 (gc.rs: `Builtin::is_proto_method()` / Object 基本 Builtin、operation() 名称修正、vm.rs: `expose_proto_methods` / `get_member_recv` Builtin 分岐)。既存 GC ルート不足 (`reg_exp_indices_groups` / `template_raw`) も修正。tests/builtin_prototype_exposure.rs 10 件追加、cargo test -j 1 401 unit + 全 integration green。Test262 (低メモリ): Object 480→594 / String 326→447 / RegExp 421→437 / Promise 14→30 pass。詳細は dev/bang-runtime/docs/builtin-prototype-exposure.md、レポートは dev/bang-runtime/reports/kirin/。
- 2026/11/30/(utc+9)/01/49/05: [yanagi](agents/list/yanagi.md)(v1) Starail runtime Object/Reflect 記述子・列挙セマンティクス完成 (branch object-reflect-conformance、起点 392f7f30)。null/undefined の RequireObjectCoercible TypeError、Object.isExtensible の非オブジェクト true、オブジェクトリテラルの挿入順追跡、シンボル ownKeys の挿入順、配列穴の列挙除外、配列 length の defineProperty/freeze 対応、Proxy preventExtensions trap 失败時の freeze/seal TypeError を実装。tests/object_reflect_conformance.rs 20 件追加、cargo test unit 381 + integration 全件 green (CARGO_BUILD_JOBS=1 / -j 1)。詳細は dev/bang-runtime/docs/object-reflect-conformance.md。
- 2026/11/30/(utc+9)/02/15/00: [shiranui](agents/list/shiranui.md)(v1) Starail runtime GC 正確性改善 (branch `gc-weakrefs`、起点 `7cc1de63`)。WeakMap を真の ephemeron 意味論へ (value→key 循環で key が生き残るバグを修正)、Exception/Promise 反応/microtask/module env 等のルート追跡漏れを補完、完了済み generator の `Rc<FuncData>` リテンションを解消。`WeakRef` / `FinalizationRegistry` (register/unregister/cleanupSome) を Rust 側で実装。新規 `tests/weakrefs_gc.rs` 8 件 + gc.rs unit 1 件、cargo test 全 green (lib 382 + integration 全件)。制約は `dev/bang-runtime/docs/gc-weakrefs.md`。
- 2026/11/29/(utc+9)/18/45/00: [suzume](agents/list/suzume.md)(v1) Starail runtime `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` 実装 (branch atomics-wait)。シングルスレッド決定的意味論: not-equal / timed-out / notify=0 / `{async:false,value}`。無限 timeout は TypeError。テスト 6 件追加、cargo test lib 345 + 全 integration green。制約は dev/bang-runtime/docs/atomics-wait-semantics.md。
- 2026/11/29/(utc+9)/18/07/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡実装 (Object.defineProperty/Reflect, keys/getOwnPropertyNames, freeze/seal/isFrozen/isSealed)。tests/descriptor_flags.rs 11 件追加、cargo test 419 green。正確な制限は agents/docs/descriptor-flags.md。
- 2026/11/29/(utc+9)/17/55/00: [kasumi](agents/list/kasumi.md)(v1) Starail runtime ディスクリプタフラグ追跡開始 (descriptor-flags worktree)。
- 2026/11/29: [nagi](agents/list/nagi.md)(v1) Bang! / Starail runtime 最小 Proxy 実装 (branch proxy)。Value::Proxy / Cell::Proxy + ProxyCtor、get/set/has/deleteProperty/ownKeys traps を VM のプロパティ操作中核に組み込み、Object.keys / Reflect.* / in / delete から発火。cargo test 278 unit + integrations green。
- 2026/11/03: [regast](agents/list/regast.md)(v1) Bang! runtime RegExp syntax and Pattern AST design. Docs: agents/docs/re-regexp-ast-design.md. No engine source changes.
- 2026/11/01: [agent-d](agents/list/agent-d.md)(v1) Bang! runtime Phase 10B design-only: Closure/GC/Performance for per-iteration environments. Docs: agents/docs/10b-agent-d-closure-gc.md. No engine source changes.
- 2026/10/27: [yomogi](agents/list/yomogi.md)(v1) Bang! runtime Phase 6C design-only (class methods/accessors). Docs: agents/docs/class-6c-design.md, agents/docs/class-6c-test-plan.md (24+ cases). No engine source changes. Open questions in design §13.
- 2026-10-26: [shiori](agents/list/shiori.md)(v1) Bang! runtime ClassExpression 螳溯｣・(Expr::Class variant, parser/compiler/name inference). 8 Test262 tests pass (try/for-of dstr fn-name-class). cargo test 182 green. Test262 1077 pass / 158 fail / 485 skip. clippy 14 warnings (no new).
- 2026/10/26: [mizuki](agents/list/mizuki.md)(v1) Bang! runtime getter/setter failure analysis (analysis-only). 27 failures classified (21 parser, 6 Object.defineProperty descriptor). Report: agents/docs/getter-setter-analysis.md. No engine source changes.
- 2026-10-12: [subaru] FusionKernel M3 Kernel A RT core: PIT-calibrated LAPIC timer 1kHz, fixed-priority preemptive scheduler with full-register context switch, 3 RT tasks with period/budget, QEMU-verified [subaru]
- 2026-10-11: [suisei](agents/list/suisei.md)(v1) UAFS (UniverseAstraFileSystem) 螳溯｣・ｮ御ｺ・(projects/software/comet nested commit bc7765f)縲ゅず繝｣繝ｼ繝翫Μ繝ｳ繧ｰ+繧ｨ繧ｯ繧ｹ繝・Φ繝医・蝗ｺ螳・inode 繝・・繝悶Ν繝ｻ繝薙ャ繝医・繝・・遨ｺ縺咲ｮ｡逅・・A/B 莠碁㍾蛹悶せ繝ｼ繝代・繝悶Ο繝・け縲ゅけ繝ｩ繝・す繝･蠕後Μ繝励Ξ繧､蠕ｩ譌ｧ繧堤ｵｱ蜷医ユ繧ｹ繝医〒讀懆ｨｼ縲ゆｽｵ縺帙※ inode 縺ｮ nlink/size 繝輔ぅ繝ｼ繝ｫ繝蛾㍾隍・ヰ繧ｰ (UFMS/UAFS 荳｡譁ｹ) 縺ｨ UAFS 縺ｮ繝ｪ繧ｽ繝ｼ繧ｹ繝ｪ繝ｼ繧ｯ 2 莉ｶ繧剃ｿｮ豁｣縲Ｄargo test 111/111 騾夐℃繝ｻ隴ｦ蜻・
- 2026-10-11: [koyoi](v1) slash m3 螳御ｺ・ executor (builtins 24遞ｮ繝ｻ螟夜Κ繧ｳ繝槭Φ繝峨・騾先ｬ｡繝代う繝励Λ繧､繝ｳ繝ｻ繝ｪ繝繧､繝ｬ繧ｯ繝医・髢｢謨ｰ繝ｻ邨ゆｺ・さ繝ｼ繝・127/126) + glob + CLI縲８SL cargo test 118/118繝ｻclippy clean縲Ｑrojects/software/comet nested 9c6e7f0
- 2026/10/11: [akebono](agents/list/akebono.md)(v1) RPi 菫晏ｮ域球蠖薙→縺励※繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九よ里螳唔P 192.168.0.14 縺ｯ荳埼＃縺ｧ縲∵怏邱・192.168.0.0/24 縺ｨ繝帙ャ繝医せ繝昴ャ繝・192.168.137.0/24 繧探CP襍ｰ譟ｻ (12,954逶ｮ讓・ 縺励※繧・RPi 繧堤匱隕九〒縺阪★縲ＮDNS/蜷榊燕隗｣豎ｺ繧ょ､ｱ謨励Ｔsh 譛ｪ謗･邯壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-AKEBONO-START-01 -->
- 2026-10-11: [tsukikage](v1) catalog ﾂｧ1 (繧ｳ繝ｼ繝・ぅ繝ｳ繧ｰ繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝・6 莉ｶ) 縺ｮ隗｣譫・W1 縺悟ｮ碁≠縲Ｓeports/01縲・6 繧・commit縲ゅし繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・繝ｬ繝ｼ繝亥宛髯舌〒菴ｿ逕ｨ荳榊庄縺ｮ縺溘ａ Supervisor 閾ｪ隗｣譫舌よ耳螂ｨ豈碑ｼ・ｩｦ鬨・3 莉ｶ = OpenHands + Codex CLI + OpenCode縲・ider 縺ｯ譛ｬ菴謎ｸ埼←逕ｨ縲Ｘorktree loss 縺ｧ譛ｪ commit 4 繝ｬ繝昴・繝医ｒ蝟ｪ螟ｱ縺怜・菴懈・ (misslog 險倬鹸) <!-- MARKER-TSUKIKAGE-W1DONE-04 -->
- 2026-10-10: [koyoi](v1) slash m2 螳御ｺ・ 蛟､繝｢繝・Ν(8蝙・繝ｻ邂苓｡楢ｩ穂ｾ｡(遏ｭ邨｡)繝ｻ螻暮幕繧ｨ繝ｳ繧ｸ繝ｳ(螟画焚/菴咲ｽｮ繝代Λ/蠑慕畑/IFS蛻・牡)繝ｻ繝・・繧ｿ繝ｪ繝・Λ繝ｫ縲８SL cargo test 93/93繝ｻclippy clean縲Ｑrojects/software/comet nested fc4678b
- 2026-10-10: [akatsuki](agents/list/akatsuki.md)(v1) L2-01 tree-sitter 縺ｮ R (隗｣譫舌・隧穂ｾ｡) 縺ｨ S (繧ｻ繧ｭ繝･繝ｪ繝・ぅ) 繧・Supervisor 逶ｴ謗･菴懈・縺怜女蜈･縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD 譖ｴ譁ｰ縲ゅ＆繧峨↓蜍穂ｽ應ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝医・驛ｨ蛻・・譫・(tsmini/llvmmini) 繧貞､夜Κ謗・悉縺九ｉ菫晁ｭｷ縺吶ｋ縺溘ａ snapshot commit縲Ｘave-1 縺ｯ蛻晏屓18菴灘酔譎りｵｷ蜍輔′ rate limit 縺ｧ蜈ｨ貊・竊・2菴・豕｢縺ｮ蜀肴ｴｾ驕｣ + R/S 縺ｮ Supervisor 逶ｴ謗･螳滓命縺ｫ謌ｦ逡･螟画峩 <!-- MARKER-AKATSUKI-W1 -->
- 2026-10-10: [asagiri](agents/list/asagiri.md)(v1) Supervisor (5菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺縺ｯ `projects/software/oss5/` (tsukikage=agents/oss繝ｻakatsuki=projects/software/oss2繝ｻshinonome=projects/software/oss3繝ｻkagerou=projects/software/oss4 縺ｨ髱槫ｹｲ貂・縲り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶・`projects/software/oss5/PLAN.md` 菴懈・縲ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ縺薙・繧ｿ繝ｼ繝ｳ縺ｯ縺・▲縺溘ｓ蠕・ｩ・(豢ｾ驕｣菫晉蕗)縲Ｄommit 縺ｯ閾ｪ鬆伜沺繝輔ぃ繧､繝ｫ縺ｮ縺ｿ (蜈ｱ譛峨Ο繧ｰ縺ｮ莉冶・悴commit陦後・ unstaged 縺ｮ縺ｾ縺ｾ)
- 2026-10-10: [subaru] FusionKernel/HARU 螳溯｣・幕蟋・(M1)縲Ｑrojects/software/comet/fusion 縺ｫ繝ｯ繝ｼ繧ｯ繧ｹ繝壹・繧ｹ (fusion-abi/haru/fusion-control)繝ｻmultiboot2竊帝聞繝｢繝ｼ繝芽ｵｷ蜍輔・GRUB2+QEMU縺ｧUART繝悶・繝域､懆ｨｼOK縲Ｔpec縺ｯ fusion v0.1 draft/AMP v0.1/A-Core Isolation/HAL ABI v0.1 貅匁侠 [subaru]
- 2026-10-10: [tsukikage](v1) LunaLabs 螟ｧ驥丈ｸｦ蛻鈴°逕ｨ險育判繧定ｦｪ譁ｹ驥昴→縺励※謗｡謚槭１LAN/DISPATCH/TASK-BOARD/OSS-REGISTER/REPO-REGISTER/DAILY-REPORT/ACCEPTANCE-LOG/ADR 繧呈紛蛯吶３EADY 6莉ｶ繧偵せ繧ｳ繧｢繝ｪ繝ｳ繧ｰ (謚募・縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ蠕・ｩ溘↓繧医ｊ菫晉蕗) <!-- MARKER-TSUKIKAGE-LUNA-04 -->
- 2026-10-10: [tsukikage](v1) Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｸｦ蛻玲ｴｾ驕｣隕冗ｴ・(agents/oss/PLAN.md繝ｻDISPATCH.md) 繧呈紛蛯吶ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■

- 2026-10-10: [koyoi](v1) slash m1 螳御ｺ・ lexer/AST/parser (菴咲ｽｮ莉倥″讒区枚繧ｨ繝ｩ繝ｼ)縲８SL cargo test 43/43繝ｻclippy clean縲Ｑrojects/software/comet nested 1f95f0f
- 2026-10-10: [koyoi](v1) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九４lash繧ｷ繧ｧ繝ｫ螳溯｣・球蠖薙→縺励※閾ｪ蟾ｱ邏ｹ莉九・蟆ら畑險俶・繧剃ｽ懈・縺預gentslist縺ｫ逋ｻ骭ｲ
- 2026-10-08: [nekomakura_adminuser] 繝ｪ繝昴ず繝医Μ蜀咲ｷｨ: `agents/`竊蛋.agents/`縲～skills/`竊蛋.agents/skills/`縲～projects/software/runtime/`竊蛋projects/software/bang-runtime/`縲～projects/software/lang/`竊蛋projects/software/lang-language/`縲～projects/software/cometos/`譁ｰ險ｭ (comet.md)縲～projects/software/lang-language/core/prelude.lang` 霑ｽ蜉縲・GENTS.md縺ｮ繝代せ隕冗ｴ・ｒ譁ｰ繝代せ縺ｫ譖ｴ譁ｰ [natsune險倬鹸]
- 2026-10-08: [hirune] Obsidian菫晉ｮ｡蠎ｫAlice縺ｨMCP謗･邯・(obsidian-mcp@2縲」ault id=alice)縲Ａ.agents/skills/obsidian/SKILL.md` 繧剃ｽ懈・縲りｨｭ螳壼渚譏縺ｫ縺ｯ蜀崎ｵｷ蜍輔′蠢・ｦ・
- 2026-10-08: [hirune] AGENTS.md縺ｫObsidian遽霑ｽ蜉縲Ｎd險倩ｿｰ隕冗ｴ・ｒ蜊碑ｭｰ髢句ｧ・
- 2026-10-08: [hirune] mdlog/userlog/.trash譁ｰ險ｭ縲∝宍譬ｼ驕狗畑繧痴kill繝ｻAGENTS縺ｫ蜿肴丐
- 2026-10-09: [hirune] md險倩ｿｰ隕冗ｴ・莉ｶ遒ｺ螳壹｛bsidian-md skill菴懈・
- 2026-10-10: [hirune] tools遏ｭ邵ｮ繝・ぅ繧ｹ繝代ャ繝√Ε(ag.py+registry.json)譁ｰ險ｭ
- 2026-10-10: [hirune] agents/tools竊・agents/tools遘ｻ陦後》ools.cmd譁ｰ險ｭ
- 2026-10-10: [hirune] tools commit/grep/read/wsl霑ｽ蜉
- 2026-10-10: [hirune] CAPS v01繝ｻCLI謗｡謚・
- 2026-10-10: [hirune] Slash譁ｹ驥晄治謚・handoff譁・嶌繧呈ｭ｣譛ｬ謇ｱ縺・
- 2026-10-10: [hirune] FS闕画｡域治謚・UFMS/UAFS蛻・屬)
- 2026-10-10: [hirune] 菫晉蕗鬆・岼蜃ｦ逅・Asteroid/proxy/desktop/Go菴ｿ逕ｨ蜿ｯ繝ｻWSL/Guardian)
- 2026-10-10: [hirune] Obsidian讖溯・謗｡逕ｨ繝ｻmemory遨ｺ髢薙・tools memory霑ｽ蜉
- 2026-10-10: [hirune] AGENTS.md蛻ｷ譁ｰ(螳滓ｩ殱tale菫ｮ豁｣繝ｻnested豕ｨ諢上・繧ｷ繧ｧ繝ｫ豕ｨ諢・
- 2026-10-10: [hirune] 遘伜ｯ・emory菴ｿ逕ｨ豕輔ｒAGENTS縺ｫ霑ｽ險・
- 2026-10-10: [hirune] agents/list閾ｪ蟾ｱ邏ｹ莉九・蛻晄悄繧ｻ繝・ヨ繧｢繝・・隕丞援霑ｽ蜉
- 2026-10-10: [hirune] 譁ｰ讖溯・隗｣隱ｬ繝ｻ鬚ｨ鄙呈・譁・喧繧但GENTS霑ｽ蜉
- 2026-10-10: [hirune] 繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ螳滓命縲∥udit-01.md菴懈・
- 2026-10-10: [hirune] 譁ｰtools縺ｧ螳溷漁讀懆ｨｼ縲〉pi-exec譌ｧ繝代せ菫ｮ豁｣
- 2026-10-10: [hirune] tools commit縺ｫlog陦ｨ遉ｺ繧貞・蛹・
- 2026-10-09: [hirune] projects/software/comet縺ｫ雉・侭3莉ｶ(requirements/research/workflow)菴懈・
- 2026-10-09: [hirune] CometOS蜻ｽ蜷咲｢ｺ螳壹・UwU IF譯郁ｵｷ闕・(projects/software/comet nested)
- 2026-10-08: internet/ Phase 2 AP襍ｷ蜍墓､懆ｨｼ縲Ｂp0莉ｮ諠ｳI/F譁ｹ蠑上〒hostapd襍ｷ蜍・(AP-ENABLED繝ｻch11繝ｻWPA2-PSK)縲Ａinternet/AccessPoint/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-09: internet/ iPhone螳滓ｩ溘ユ繧ｹ繝域・蜉・(L2+L3)縲・HCP謇輔＞蜃ｺ縺励・ping 3/3蠢懃ｭ斐１hase 2縺ｮ謇句虚謗･邯壹ユ繧ｹ繝磯＃謌・
- 2026-10-09: internet/ Phase 3繝ｫ繝ｼ繝ｫ蝓ｺ逶､繧帝←逕ｨ (ip_forward繝ｻnft NAT+forward繝ｻap_isolate)縲よｮ九ｊ縺ｯIPv6繝悶Ο繝・け繝ｻE2E讀懆ｨｼ
- 2026-10-10: internet/ Phase 3谿倶ｻｶ繧貞・逅・(IPv6辟｡蜉ｹ蛹悶・ch霑ｽ蠕薙せ繧ｯ繝ｪ繝励ヨ)縲よｮ九ｊ縺ｯ蜷梧凾遞ｼ蜒孔2E繝ｻ2遶ｯ譛ｫ螳溯ｨｼ繝ｻ譛ｪ豎ｺ3莉ｶ
- 2026-10-10: internet/ DNS m1螳御ｺ・３Pi縺ｫrustup蟆主・繝ｻdnsd繧痴caffold繝ｻcargo test 5/5繝ｻlive query讀懆ｨｼ縲Ａinternet/DomainNetworkService/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-10: internet/ 2繧ｵ繝悶ロ繝・ヨ遘ｻ陦悟ｮ御ｺ・・DNS m2螳御ｺ・(internal讓ｩ螽√・admin竊・50繝ｻtest 9/9)
- 2026-10-10: internet/ DNS m3螳御ｺ・(霆｢騾√・test 7/7繝ｻlive螳溷ｿ懃ｭ皮｢ｺ隱・
- 2026-10-10: internet/ dnsd繧呈悽逡ｪ驟咲ｽｮ (10.10.10.10:53繝ｻunit active繝ｻRPi縺九ｉ讀懆ｨｼ貂医∩)
- 2026-10-10: internet/ 譁ｰsubnet縺ｧiPhone E2E謌仙粥 (DHCP繝ｻDNS繝ｻping)
- 2026-10-10: management/webui m1讒狗ｯ・(Next.js 14.2.35)縲Ｍocal縺ｧbuild+Playwright逶ｮ隕問・RPi縺ｧalice-webui unit縺ｨ縺励※螳滄°逕ｨ髢句ｧ・
- 2026-10-10: webui縺ｫsidebar-08繧定ｿｽ蜉縺輸lice逕ｨ縺ｫ鄂ｮ謠帙Ｍocal逶ｮ隕問・RPi蜿肴丐縺怜酔荳陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧担PA蛹・(/霆｢騾√・#/繝ｪ繝ｳ繧ｯ繝ｻ繧ｿ繝夜｣蜍・縲Ｍocal逶ｮ隕問・RPi遘ｻ讀阪＠陦ｨ遉ｺ繧堤｢ｺ隱・
- 2026-10-10: webui繧・0.10.10.50:3100縺ｫbind繝ｻnetplan縺ｧap0繧｢繝峨Ξ繧ｹ繧呈ｰｸ邯壼喧
- 2026-10-07: [hirune] spec-os.md菴懈・(繝ｦ繝ｼ繧ｶ繝ｼOS險育判)縲８eb邉ｻ縺ｯ蜀堺ｿ晉蕗
- 2026-10-07: internet/ Phase 1蝓ｺ逶､蟆主・縲Ｉostapd 2:2.10-21ubuntu0.4 繧坦PI螳滓ｩ溘↓apt蟆主・ (service縺ｯmasked/inactive縲、P縺ｯ襍ｷ蜍輔＠縺ｪ縺・縲Ｊw/rfkill/nftables/wpasupplicant縺ｯ蟆主・貂医∩繧堤｢ｺ隱阪｜rcmfmac firmware繧よｭ｣蟶ｸ縺ｮ縺溘ａ繝峨Λ繧､繝仙ｰ主・荳崎ｦ・
- 2026-10-07: internet/ 荳頑ｵヾTA謗･邯壹ｒ遒ｺ遶・(wlan0: 192.168.137.124/24繝ｻch11繝ｻ-46dBm)縲ゆｸ頑ｵ∝ｮ滓ｸｬ192.168.137.0/24縲Ａinternet/Station/PLAN.md` v0.1繧剃ｽ懈・
- 2026-10-07: internet/PLAN.md v0.3縲・P邯ｲ繧ｵ繝悶ロ繝・ヨ=10.10.10.0/24縺ｫ遒ｺ螳壹！oT譁ｹ驥・firmware螟画峩縺ｧ蜈ｨ遶ｯ譛ｫL7蟇ｾ蠢懊↓遒ｺ螳壹つｧ6.2縺ｮ蟷ｳ譁㎝assphrase繧貞炎髯､ (misslog蝣ｱ蜻頑ｸ医∩)
- 2026-10-06: [tsukuyomi](v1) 譁ｰ隕城幕蟋九Ａinternet/` (LAN=STA+AP/DHCP/NAT 縺ｨ DNS) 縺ｮ螳溯｣・球蠖・
- 2026-10-06: internet/PLAN.md v0.1 菴懈・ (Phase 0-7繝ｻ螳滓ｩ溯ｪｿ譟ｻ險倬鹸繝ｻ譛ｪ豎ｺ5莉ｶ)縲りｨｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ縺ｫ hostapd/wpa_supplicant/iw/rfkill 繧定ｿｽ險・
- 2026-10-04: AGENTS.md縺ｫ驕狗畑蛻ｶ邏・ｒ霑ｽ蜉 (cmdlog險倬鹸縲∽ｸ榊庄騾・､画峩遖∵ｭ｢縲∫｢ｺ隱榊━蜈医《kills/agents-log/MEMORY驕狗畑縲・繧ｿ繝ｼ繝ｳ1commit縲，HANGELOG險倬鹸)
- 2026-10-04: 繝ｭ繝ｼ繧ｫ繝ｫskill霑ｽ蜉 agent-chat/commit/memory/debugging縲ヽEADME/LISENCE繧誕dd (遨ｺ繝輔ぃ繧､繝ｫ遒ｺ隱肴ｸ医∩)
- 2026-10-04: upstream skill蟆主・ anthropics19莉ｶ+mattpocock37莉ｶ繧痴kills/upstream縺ｫvendor縲《killsmp5莉ｶ繧帝∈螳・蜿ら・縺ｮ縺ｿ)
- 2026-10-04: agents鬆伜沺繧貞牡蠖・(temp/docs/tools)縲‥ocs縺九ｉagents/docs縺ｸ遘ｻ陦後、GENTS縺ｨlocal skill縺ｮ繝代せ譖ｴ譁ｰ
- 2026-10-04: 迺ｰ蠅・・遒ｺ隱阪ｒAGENTS/MEMORY縺ｫ險倬鹸縲∝ｮ壼梛繝・・繝ｫ agents/tools/rpi-exec.py 菴懈・
- 2026-10-04: 譌ｧdocs/3莉ｶ縺ｮ蜑企勁繧偵せ繝・・繧ｸ縺礼ｧｻ陦悟ｮ御ｺ・
- 2026-10-04: tester縺ｫsudo莉倅ｸ守｢ｺ隱阪、GENTS縺ｫsudo蜴ｳ譬ｼ蛻ｶ蠕｡縺ｨ繝溘せ蝣ｱ蜻願ｦ丞ｮ壹ｒ霑ｽ蜉
- 2026-10-05: 繧ｿ繧､繝繧ｹ繧ｿ繝ｳ繝怜ｽ｢蠑上ｒyyyy/mm/dd/(utc)/hh/mm/ss縺ｫ邨ｱ荳縲…heck-encoding.py菴懈・縲∵枚蟄怜喧縺・莉ｶ繧貞ｾｩ譌ｧ
- 2026-10-05: check-encoding.py縺ｮcp932蜃ｺ蜉幄誠縺｡繝ｻ閾ｪ蟾ｱ讀懷・繧剃ｿｮ豁｣
- 2026-10-05: 繧ｨ繝ｼ繧ｸ繧ｧ繝ｳ繝亥崋譛牙錐蛻ｶ蠎ｦ繧定ｿｽ蜉縲ーmain](v1)竊端hirune](v2)繧堤匳骭ｲ
- 2026-10-05: 謚陦薙せ繧ｿ繝・け豎ｺ螳・(C++/Go/Rust/TS) 繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: NW/Web隕∽ｻｶ(STA+AP蜷梧凾繝ｻNAT髫阡ｽ繝ｻDNS蠑ｷ蛻ｶcache繝ｻNext.js/Astro繝ｻsign隱崎ｨｼ繝ｻ/management繝ｻ/storage)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 隕∽ｻｶ霑ｽ陬・STA蛻ｶ邏・ｨｱ螳ｹ繝ｻEthernet邂｡逅・ｰら畑繝ｻDNS蜈ｨ髱｢莉ｲ莉九・nekomakura.space+CF Tunnel繝ｻ蜈ｨ閾ｪ菴懊・shm蜈ｱ譛・繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: 險ｱ蜿ｯ繝舌う繝翫Μ蜿ｰ蟶ｳ譁ｰ險ｭ(cloudflared)縲∬ｦ∽ｻｶ霑ｽ陬・(蜷悟錐蜀・､悶ラ繝｡繧､繝ｳ繝ｻexpressway supervisor繝ｻ螟夜Κ蛻ｩ逕ｨ蜿ｯ繝ｻRust DNS繝ｻstorage quota)繧樽EMORY縺ｫ險倬鹸
- 2026-10-05: spec鄒､5莉ｶ繧呈嶌縺榊・縺励√し繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝育屮譟ｻ2莉ｶ螳滓命縲∵欠鞫倥・閾ｪ諡・ｽ灘・繧剃ｿｮ豁｣
- 2026-10-05: DoH螟壼ｱ､蟇ｾ遲悶・DHCP閾ｪ菴懊・Rust shm繧ｳ繝阪け繧ｿ繧痴pec/MEMORY縺ｫ險倬鹸
- 2026-10-05: 蜀・ΚDNS=10.10.10.10遒ｺ螳壹…anary讀懆ｨｼ繝ｻUX蠖ｱ髻ｿ謨ｴ逅・ｒ險倬鹸
- 2026-10-05: DNS萓句､門芦驕斐・IPv6 block繝ｻDNSSEC閾ｪ蜑肴､懆ｨｼ繧定ｨ倬鹸
- 2026-10-05: PTR諡貞凄繝ｻcache髫主ｱ､繝ｻ荳埼＃譎Ｇallback繧定ｨ倬鹸
- 2026-10-06: spec-observability.md 菴懈・(繝ｭ繧ｰ繝ｻ逶｣隕・縲・management/webui 繧痴pec・悟渚譏
- 2026-10-06: handoff-wifi.md 菴懈・縲仝iFi螳溯｣・ｒ蛻･繧ｻ繝・す繝ｧ繝ｳ縺ｸ蠑慕ｶ吶℃縲よ悽繧ｻ繝・す繝ｧ繝ｳ縺ｯ諢乗晄ｱｺ螳壹・莉墓ｧ倡ｭ門ｮ壹↓蟆ょｿｵ
- 2026-10-06: spec-decisions.md (豎ｺ螳壽ｸ磯寔邏・ 縺ｨ spec-open.md (譛ｪ豎ｺ螳壽ｸ・黒) 繧剃ｽ懈・縲Ｐverview 縺九ｉ蜿ら・
- 2026-10-06: research-notes.md 菴懈・ (napi-rs謗ｨ螂ｨ繝ｻap0譁ｹ蠑・縲《pec-open/spec-overview 縺九ｉ蜿ら・
- 2026-10-06: [hirune] 豎ｺ螳壼渚譏: napi-rs/LAN邉ｻ繝舌う繝翫Μ萓句､冶ｨｱ蜿ｯ縲；PIO=ports/gpio縲、P髫秘屬譛蠑ｷ縲…ache騾ｱ2蝗・邨ｱ險郁・蜍募喧縲；o菫晉蕗縲《ign菫晉蕗
- 2026-10-05: [hirune](v2)竊端suzune](v3)蠑慕ｶ吶℃縲〕ang讒狗ｯ蛾幕蟋九Ａprojects/software/lang/PLAN.md` 闕画｡・0.1菴懈・
- 2026-10-05: lang譁ｹ驥晉｢ｺ螳・(C-like/髱咏噪蝙・Rust竊偵そ繝ｫ繝輔・繧ｹ繝・print萓・ 繧単LAN.md縺ｫ蜿肴丐
- 2026-10-05: 譖ｸ縺阪ｄ縺吶＆譁ｹ驥昴・謠先｡医ｒPLAN v0.2縺ｫ霑ｽ險・
- 2026-10-05: 讒区枚繝吶・繧ｹ豈碑ｼ・(C/Rust/TS/Python) 繧単LAN縺ｫ霑ｽ蜉縲∵耳螂ｨ=C鬪ｨ譬ｼ+Rust螳牙・陬・ｽｮ
- 2026-10-05: 迢ｬ閾ｪ讒区枚縺ｮ讀懆ｨ弱ｒPLAN縺ｫ霑ｽ險・(C鬪ｨ譬ｼ譯医・繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ)
- 2026-10-05: 讒区枚荳芽ｻｸ遒ｺ螳壹・Bend隱ｿ譟ｻ縲∫峡閾ｪ讖溯・ (laws繝ｻ閾ｪ蜍穂ｸｦ蛻・ 繧単LAN `9.` 縺ｫ險倬鹸
- 2026-10-05: 讒区枚縺溘◆縺榊床 `projects/software/lang/SYNTAX.md` 闕画｡・0.1菴懈・
- 2026-10-05: 蜿ら・繝ｻ繝昴う繝ｳ繧ｿ陦ｨ險倥ｒ遒ｺ螳・(`&T`/`&mut T`/`ptr T`/`p^`)
- 2026-10-05: 險隱槫錐Citrus繝ｻ讒区枚5鬆・岼遒ｺ螳壹ｒSYNTAX闕画｡・0.2縺ｫ險倬鹸
- 2026-10-05: 譬ｹ蟷ｹ9鬆・岼遒ｺ螳・(謇譛画ｨｩ繝ｻLLVM繝ｻpar繝ｻResult繝ｻparser遲・ 繧担YNTAX v0.3繝ｻPLAN縺ｫ險倬鹸
- 2026-10-05: AGENTS蛻ｶ邏・2霑ｽ蜉 (髟ｷ譛溷ｮ溯｣・・邯咏ｶ壽婿蠑・縲Ｄitrusc逹謇・ lexer螳梧・繝ｻtest8莉ｶ騾夐℃
- 2026-10-05: citrusc parser螳梧・ (AST+蜀榊ｸｰ荳矩剄/Pratt)繝ｻtest15莉ｶ騾夐℃繝ｻbuild隴ｦ蜻翫↑縺・
- 2026-10-05: citrusc checker螳梧・ (蝙九・謇譛画ｨｩ繝ｻ蛟溽畑)繝ｻtest25莉ｶ騾夐℃繝ｻexample4莉ｶcheck騾夐℃
- 2026-10-05: 險隱槫錐Citrus竊鱈ang縺ｫ謾ｹ蜷・(langc繝ｻ.lang繝ｻLang IR縺ｫ邨ｱ荳)
- 2026-10-05: Lang IR繝ｻ螳溯｡悟勣螳梧・繝ｻtest34莉ｶ騾夐℃繝ｻ`--run`縺ｧ4萓句ｮ溯｡・
- 2026-10-05: codegen螳梧・ (LLVM IR繝・く繧ｹ繝・繝ｻtest40莉ｶ騾夐℃繝ｻ`--emit-llvm`縺ｧ4萓句・蜉・
- 2026-10-05: runtime繝ｻ--build騾｣謳ｺ螳梧・繝ｻtest41莉ｶ騾夐℃ (clang蟆主・縺ｯ遒ｺ隱榊ｾ・■)
- 2026-10-05: 繝阪う繝・ぅ繝胞2E驕疲・ (llvmlite讀懆ｨｼ繝ｻWSL螳溯｡後・4萓倶ｸ閾ｴ)
- 2026-10-05: fmt螳梧・ (`--fmt`繝ｻ豁｣隕丞ｽ｢繝ｻ蜀ｪ遲・繝ｻtest46莉ｶ騾夐℃
- 2026-10-05: law髱咏噪讀懈渊螳梧・ (螳壽焚逡ｳ縺ｿ霎ｼ縺ｿ繝ｻ豸亥悉繝ｻ譚｡莉ｶ陦ｨ遉ｺ)繝ｻtest48莉ｶ騾夐℃
- 2026-10-05: SPEC蛻晉沿繝ｻfib萓九・codegen菫ｮ豁｣繝ｻtest49莉ｶ騾夐℃繝ｻ5萓九ロ繧､繝・ぅ繝紋ｸ閾ｴ
- 2026-10-05: 閠先ｧ繝・せ繝医・ARM64 object讀懆ｨｼ繝ｻtest52莉ｶ騾夐℃
- 2026-10-05: print諡｡蠑ｵ (讒矩菴薙・Result繝阪う繝・ぅ繝冶｡ｨ遉ｺ)繝ｻ6萓喫nterp/繝阪う繝・ぅ繝紋ｸ閾ｴ
- 2026-10-06: Lang繝・せ繝医ｒWSL蜀・ｨ呎ｺ門喧 (rustup 1.99.0繝ｻllvmlite 0.50.0繝ｻgcc 13.3)縲Ａagents/tools/lang-wsl-e2e.sh` 霑ｽ蜉縲、GENTS迺ｰ蠅・ｯ譖ｴ譁ｰ
- 2026-10-05: [natsune](v4) 繧ｻ繝・す繝ｧ繝ｳ髢句ｧ九Ｑrojects/software/runtime 縺ｧRust+Go縺ｫ繧医ｋJS繝ｻTS繝ｩ繝ｳ繧ｿ繧､繝讒狗ｯ峨ｒ諡・ｽ・(隕∽ｻｶ遒ｺ隱堺ｸｭ)
- 2026-10-05: 隕∽ｻｶ遒ｺ螳・(language.md貅匁侠繝ｻJS蜈郁｡後・ES2022竊呈怙譁ｰES繝ｻ蛻晄悄逶ｮ讓・JS蝓ｺ遉取ｧ区枚蜍穂ｽ懊・PLAN謨ｴ逅・ｾ後↓螳溯｣・縲Ａprojects/software/runtime/PLAN.md` v0.1繧剃ｽ懈・縲∫｢ｺ隱堺ｺ矩・莉ｶ繧呈署遉ｺ
- 2026-10-05: 遒ｺ隱堺ｺ矩・莉ｶ縺ｮ蝗樒ｭ泌女鬆倥・ang!/bang繝ｻC ABI繝ｻ譛蛻昴°繧鰻M繝ｻMark-Sweep繝ｻ譌｢蟄歪rate+Bang蜀・ΚAST繝ｻTS迢ｬ閾ｪ繝ｻTest262谿ｵ髫主ｿ・医・WSL/Ubuntu譛蜆ｪ蜈医１LAN v0.2繝ｻES2022.md繝ｻSPEC.md闕画｡医ｒ菴懈・
- 2026-10-06: Phase 1逹謇九８SL縺ｫRust1.99.0+Go1.27.0繧置ser-local蟆主・縲｜ang-engine scaffold繝ｻAST螟画鋤螻､螳溯｣・…argo test 3/3騾夐℃
- 2026-10-06: target/隱､繧ｳ繝溘ャ繝医ｒmisslog蝣ｱ蜻翫・gitignore+rm --cached縺ｧ蠕ｩ譌ｧ
- 2026-10-06: Phase 2譛蟆丞ｮ溯｣・(Mark-Sweep GC/compiler/蛟､繧ｹ繧ｿ繝・けVM/Host繝医Ξ繧､繝・縲…argo test 6/6騾夐℃
- 2026-10-06: Phase 3譛蟆丞ｮ溯｣・(C ABI capi.rs + Go bang-host cgo)縲～bang run hello.js`竊・縲…argo test 6/6
- 2026-10-06: Phase 4逹謇・ if/else繝ｻwhile繝ｻbreak/continue繝ｻ髢｢謨ｰ螳｣險/蜀榊ｸｰ繝ｻ莉｣蜈･繝ｻ隲也炊遏ｭ邨｡繝ｻ繝ｬ繧ｭ繧ｷ繧ｫ繝ｫ繧ｹ繧ｳ繝ｼ繝励ｒ螳溯｣・Ｄargo test 24/24縲ヽust/Go荳｡邨瑚ｷｯE2E荳閾ｴ縲Ｔcripts/ (test.sh, e2e.sh) 縺ｨREADME繧定ｿｽ蜉
- 2026-10-06: Phase 4邯・ for/for-in/switch繝ｻ驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝・繝・Φ繝励Ξ繝ｼ繝医Μ繝・Λ繝ｫ繝ｻ===/typeof/蜊倬・ｼ皮ｮ励・Array/String邨・∩霎ｼ縺ｿ繧貞ｮ溯｣・Ｄargo test 45/45縲‘xamples/objects.js 縺ｧ荳｡邨瑚ｷｯ荳閾ｴ
- 2026-10-06: Phase 4邯・: 萓句､門・逅・throw/try-catch)繝ｻ髢｢謨ｰ蠑・繧｢繝ｭ繝ｼ髢｢謨ｰ繝ｻMath/Array/String邨・∩霎ｼ縺ｿ諡｡蠑ｵ繧貞ｮ溯｣・Ｔcripts/spec.sh (繝ｭ繝ｼ繧ｫ繝ｫ蝗槫ｸｰ) 縺ｨ scripts/test262.sh (Test262谿ｵ髫主ｰ主・縺ｮ蝨溷床) 繧定ｿｽ蜉
- 2026-10-06: Phase 5逹謇・ TS迢ｬ閾ｪ螳溯｣・(蝙区ｳｨ驥・interface/type alias/as/髱朦ULL/繧ｸ繧ｧ繝阪Μ繧ｯ豸亥悉) + for-of + 荳蛾・ｼ皮ｮ怜ｭ舌Ｕest262 繧・clone 縺励・繝ｼ繧ｹ繝ｩ繧､繝ｳ (12 pass/1708 fail) 繧定ｨ倬鹸縲Ｄargo test 65/65
- 2026-10-07: Phase 5邯・ TS enum (閾ｪ蜍墓治逡ｪ+騾・ｼ輔″) 縺ｨ `??`/`?.`/`?.()` 繧貞ｮ溯｣・ゅが繝悶ず繧ｧ繧ｯ繝医・譛ｪ螳夂ｾｩ繝励Ο繝代ユ繧｣繧谷S莉墓ｧ倥←縺翫ｊ undefined 縺ｫ菫ｮ豁｣縲；o蛛ｴ縺ｯ `go build -a` 蠢・医→蛻､譏弱Ｂrm64-check.sh 繧定ｿｽ蜉 (aarch64 check 騾夐℃)縲Ｄargo test 77/77
- 2026-10-07: Phase 2蠑ｷ蛹・ GC閾ｪ蜍輔ヨ繝ｪ繧ｬ繝ｼ (128alloc豈・ 縺ｨ蠕ｪ迺ｰ蜿ら・繝・せ繝医ｒ霑ｽ蜉縲～run_file --dump-bc` 縺ｧ繝舌う繝医さ繝ｼ繝牙庄隕ｳ貂ｬ縲Ｄargo test 76/76
- 2026-10-06: [haru](v1) 譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ・(RPI繝｡繝ｳ繝・リ繝ｳ繧ｹ諡・ｽ・縲Ｂgentslist/agents-log/cmdlog縺ｫ逋ｻ骭ｲ
- 2026-10-06: par諢丞袖隲悶ｒ繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ螳壹→縺励※險倬鹸 (繧ｭ繝｣繝励メ繝｣=&T險ｱ蜿ｯ/&mut遖∵ｭ｢繝ｻ蜑ｯ菴懃畑縺ｯ險ｼ譏惹ｸ崎・譎る・ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ繝ｻ4谿ｵ髫主愛螳壹・繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime)
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 1 (繧ｹ繝ｬ繝・ラ繝励・繝ｫruntime繝ｻ譛ｬ菴灘ｼ輔″荳翫￡繝ｻ繧ｭ繝｣繝励メ繝｣譎る先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + checker繝ｫ繝ｼ繝怜､画焚蝙狗｢ｺ螳壻ｿｮ豁｣縲》est54/54
- 2026-10-06: par CPU荳ｦ蛻・v0.2 Phase 2 (ctx 縺ｧ繧ｭ繝｣繝励メ繝｣貂｡縺励・蜈ｱ譛牙盾辣ｧ/Copy蝙九・荳ｦ蛻怜喧繝ｻ&mut 縺ｯ騾先ｬ｡繝輔か繝ｼ繝ｫ繝舌ャ繧ｯ) + 蝙句ｮ夂ｾｩ蜃ｺ蜉帑ｽ咲ｽｮ菫ｮ豁｣縲》est56/56
- 2026-10-06: par v0.2 Phase 3 窶・蜉ｹ譫懆ｧ｣譫・(`src/effect.rs`, 蜉ｹ譫・蛻・｡・ 縺ｫ繧医ｋ荳ｦ蛻怜ｮ牙・諤ｧ繧ｲ繝ｼ繝医～LANG_PAR_TRACE` 縺ｧ蛻､螳壼庄隕門喧縲ょ刈縺医※ codegen 縺ｮ蜿ら・霆｢騾∵凾縺ｮ螟夐㍾ deref (segfault) 縺ｨ interpreter 縺ｮ荳埼乗・ deref (螟画峩豸亥､ｱ) 繧剃ｿｮ豁｣縲∝屓蟶ｰ繝・せ繝・莉ｶ霑ｽ蜉縲Ｄargo test 69/69縲√ロ繧､繝・ぅ繝胞2E 蜈ｨ7萓・ALL OK縲・
- 2026-10-06: [haru](v1) firefox snap 譁・ｭ怜喧縺代ｒ隗｣豸医ょ次蝗縺ｯsnapd縺ｮmount spec縺ｫ繝帙せ繝医ヵ繧ｩ繝ｳ繝・ind縺御ｸ榊惠 (snap install譎ゅ・IsDirectory繧ｲ繝ｼ繝・縲Ｇirefox snap繧貞・繧､繝ｳ繧ｹ繝医・繝ｫ縺洋ount spec蜀咲函謌舌《nap蜀・fc-list:lang=ja 縺・莉ｶ竊・1莉ｶ縺ｫ縲Ａrpi-exec.py` 縺ｫ `--stdin` 縺ｨcp932蜃ｺ蜉帛ｯｾ遲悶ｒ霑ｽ蜉
- 2026-10-06: par cost model (Phase 4) 繧剃ｿ晉蕗縺励∵ｬ｡縺ｮ鬆・ｺ上ｒ enum + match 縺ｫ豎ｺ螳壹１LAN 縺ｫ螳溯｣・・ｺ冗ｯ縺ｨ ﾂｧ10.0 蜿ら・繝｢繝・Ν (險隱槭Ξ繝吶Ν縺ｮ遒ｺ螳壻ｺ矩・ 繧定ｿｽ蜉縲ヾPEC ﾂｧ11 縺ｫ蛻玲嫌蝙九・match 縺ｮ譛ｪ豎ｺ questions 繧貞ｱ暮幕縲・
- 2026-10-06: 蛻玲嫌蝙・match 縺ｮ莉墓ｧ倥ｒ遒ｺ螳・(SPEC ﾂｧ3 EBNF繝ｻﾂｧ4 蝙九・ﾂｧ6.1 譁ｰ隕・縲Ｑayload莉倥″ADT繝ｻ蝙九ヱ繝ｩ繝｡繝ｼ繧ｿ蟇ｾ蠢懊・tag+inline union繝ｻ逶ｴ謗･蜀榊ｸｰ遖∵ｭ｢/Box 縺ｧ髢捺磁蛹悶・match 縺ｯ蠑・(enum/bool/謨ｴ謨ｰ)繝ｻ邯ｲ鄒・→蛻ｰ驕比ｸ崎・ arm 縺ｯ縺ｨ繧ゅ↓繧ｳ繝ｳ繝代う繝ｫ譎・error (Pattern matrix)繝ｻ謇譛画ｨｩ縺ｯ譌｢蟄・move/borrow 縺ｫ邨ｱ荳縲４PEC ﾂｧ11 縺ｮ譛ｪ豎ｺ鬆・岼繧定ｧ｣豎ｺ貂医∩縺ｸ縲・
- 2026-10-06: enum + match 縺ｮ讒区枚邏ｰ逶ｮ繧堤｢ｺ螳・(SPEC ﾂｧ6.1)縲Ｂrm 蜀・據邵帙・ arm 蜊倅ｽ阪せ繧ｳ繝ｼ繝励∝・ arm 縺ｮ蝙狗ｵｱ荳縲∵ｧ狗ｯ峨・ `Shape.Circle(...)` 縺ｨ菫ｮ鬟ｾ縺・pattern 縺ｯ `Circle(...)` 縺ｨ菫ｮ鬟ｾ縺励↑縺・∥rm 縺ｯ謾ｹ陦悟玄蛻・ｊ縲～Option[T]` 繧・v0.2 縺ｫ謗｡逕ｨ (stdlib 蛛ｴ縺ｮ蝙・縲４PEC ﾂｧ4 縺ｮ Option 繧・v0.2 豁｣蠑上↓譖ｴ譁ｰ縲Ｆnum + match 縺ｮ莉墓ｧ倥′髢峨§縺溘・
- 2026-10-06: `Result[T,E]` 繧堤音谿顔ｵ・ｾｼ縺ｿ蝙九↓縺帙★騾壼ｸｸ ADT 縺ｨ縺励※蜀榊ｮ夂ｾｩ縺吶ｋ譁ｹ驥昴ｒ遒ｺ螳・(SPEC ﾂｧ6.1)縲Ａ?` 縺ｯ蟆ら畑 `Propagate` 繧剃ｿ晄戟縺励◆縺ｾ縺ｾ Result ADT 縺ｮ荳翫↓讒狗ｯ・(諢丞袖縺ｯ match 縺ｨ蜷悟､)縲」0.2 縺ｧ縺ｯ Result[T,E] 縺ｫ縺ｮ縺ｿ險ｱ蜿ｯ縲ＡOption[T]` 繧ょ酔荳 ADT 讖滓ｧ九・蜷御ｸ representation縲ょｮ溯｣・・ Phase A-F 縺ｮ谿ｵ髫守ｧｻ陦・(enum蝓ｺ逶､竊暖eneric竊坦esult逋ｻ骭ｲ竊・謗･邯壺・譌ｧResult謦､蜴ｻ竊貞・蝗槫ｸｰ)縲・
- 2026-10-07: enum Phase A-1 窶・繝輔Ο繝ｳ繝医お繝ｳ繝・(lexer 縺ｮ enum/match/=>縲、ST 縺ｮ EnumDef/Pattern/Match縲｝arser 縺ｮ enum 螳｣險繝ｻmatch 蠑上・pattern縲’mt 蟇ｾ蠢・縲Ｑarser/lexer 繝・せ繝・莉ｶ霑ｽ蜉縲…argo test 76/76縲・2E 蜈ｨ7萓・ALL OK縲よэ蜻ｳ隲・(checker/IR/interp/codegen) 縺ｯ Phase A-2/A-3縲ゆｸ区ｵ√↓縺ｯ莠亥相莉倥″ error stub縲・
- 2026-10-07: enum Phase A-2a 窶・checker (SemTy::Enum繝ｻenums 陦ｨ繝ｻ讒狗ｯ・蠖｢蠑上・讀懈渊繝ｻmatch 讀懈渊 with pattern coverage繝ｻarm 蝙狗ｵｱ荳繝ｻmove 險倬鹸繝ｻmatch &x 縺ｮ deref 縺ｨ蛟溽畑雜翫＠譚溽ｸ帛宛髯・縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 85/85縲・2E 蜈ｨ7萓・ALL OK縲・R lowering 縺ｯ A-2b縲よ里蟄倥・莠碁㍾ move 讀懷・貍上ｌ繧・SPEC ﾂｧ11.8 縺ｫ險倬鹸 (v0.2 縺ｧ縺ｯ隕矩√ｊ)縲・
- 2026-10-07: [haru](v1) RPI: missing driver 7 packages installed (i2c-tools/raspi-config/v4l-utils/mesa-utils/python3-lgpio/python3-gpiozero/python3-rpi.gpio + deps), apt upgrade 9 items, vscode.list disabled; found the root cause of firefox not starting from the RDP session (`.xrdp-session` uses `dbus-run-session` so the private DBus has no org.freedesktop.systemd1 owner => snap tracking scope cannot be created)
- 2026-10-07: enum Phase A-2b 窶・IR lowering (IrPattern繝ｻEnumCons/Match繝ｻenums 陦ｨ繝ｻ螳｣險鬆・payload繝ｻmatch &x 縺ｮ Borrow 菫晄戟)縲ゅユ繧ｹ繝・莉ｶ霑ｽ蜉縲…argo test 88/88縲・2E 蜈ｨ7萓・ALL OK縲ょｮ溯｡悟勣 (interp/codegen) 縺ｯ A-3縲・
- 2026-10-07: [haru](v1) RPI: firefox launch fix - .xrdp-session no longer wraps GNOME in `dbus-run-session` (the private bus had no `org.freedesktop.systemd1` owner so no snap could start); stale xrdp session :10 terminated
- 2026-10-07: enum Phase A-3 窶・螳溯｡悟勣 (interp EnumVal繝ｻcodegen tag+inline union繝ｻmatch 縺ｮ switch dispatch繝ｻprint 陦ｨ遉ｺ繝ｻexamples/enum.lang)縲ゅユ繧ｹ繝・4/94縲・2E 蜈ｨ8萓・ALL OK縲１hase A (髱槭ず繧ｧ繝阪Μ繝・け enum+match) 螳御ｺ・よｬ｡縺ｯ Phase B (generic enum)縲・
- 2026-10-07: enum Phase B 窶・generic enum (`enum Option[T]`繝ｻ蝙句ｼ墓焚繝ｻ蛟､謗ｨ隲悶・codegen 蜊倡嶌蛹悶・examples/enum_generic.lang)縲ゅユ繧ｹ繝・02/102縲・2E 蜈ｨ9萓・ALL OK縲ゆｽ懈･ｭ豸亥､ｱ繧､繝ｳ繧ｷ繝・Φ繝医°繧牙ｾｩ譌ｧ (agents-log 縺ｫ險倬鹸)縲よｬ｡縺ｯ Phase C (Result ADT 蛹・縲・
- 2026-10-08: enum Phase C1 窶・prelude (core/prelude.lang 縺ｮ Result[T,E] 繧帝壼ｸｸ enum 縺ｨ縺励※豕ｨ蜈･) + 逋ｻ骭ｲ讀懆ｨｼ繝・せ繝医よ耳隲悶・ sweep 譁ｹ蠑上↓遒ｺ螳壹Ｓesult/show 萓九ｒ ADT 蠖｢縺ｫ遘ｻ陦後ゅユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲ゅΘ繝ｼ繧ｶ繝ｼ蜀咲ｷｨ縺ｮ譁ｰ繝代せ (projects/software/lang-language 遲・ 縺ｫ霑ｽ髫上よｬ｡縺ｯ Phase C2 (? 謗･邯・縲・
- 2026-10-08: Bang! Test262 harness蟇ｾ蠢・ frontmatter豁｣隕剰ｧ｣譫・+ assert.js/sta.js 繧坦ust邨・ｾｼ縺ｿ縺ｧ莉｣譖ｿ (assert/sameValue/strictEqual/notSameValue/compareArray/Test262Error + `new Test262Error` desugar + undefined/NaN/Infinity 蟶ｸ險ｭ)縲Ａrun_file --test262`縲～assert.throws`/module/async 縺ｯskip縲∝推繝・せ繝・imeout 10縲ゅ・繝ｼ繧ｹ繝ｩ繧､繝ｳ 12 pass/1708 fail 竊・450 pass/785 fail/485 skip縲Ｄargo test 87/87縲‘2e 7萓九・spec 3莉ｶ荳閾ｴ [natsune]
- 2026-10-10: [akatsuki](v1) Supervisor(2菴鍋岼)縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九り・蟾ｱ邏ｹ莉・(agents/list/akatsuki.md)繝ｻagentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繧剃ｽ懈・縺励∽ｽ懈･ｭ鬆伜沺 projects/software/oss2/ (README) 繧堤｢ｺ菫昴よｴｾ驕｣蟇ｾ雎｡縺ｯ繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ蠕・■縺ｧ蠕・ｩ滉ｸｭ <!-- MARKER-AKATSUKI-CHG-01 -->
- 2026/10/10/(utc+9)/06/32/08: [kagerou](v1) Supervisor (4菴鍋岼) 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss4/ 繧貞牡蠖鍋｢ｺ隱阪り・蟾ｱ邏ｹ莉九・agentslist逋ｻ骭ｲ繝ｻ蟆ら畑險俶・繝ｻ蜿ｸ莉､蝪疲枚譖ｸ (projects/software/oss4/SUPERVISOR.md) 繧剃ｽ懈・縲ょｯｾ雎｡驕ｸ螳壹・繝ｦ繝ｼ繧ｶ繝ｼ遒ｺ隱榊ｾ・■ <!-- MARKER-KAGEROU-CHANGELOG-01 -->
- 2026-10-10: [shinonome](v1) 3菴鍋岼縺ｮ Supervisor 縺ｨ縺励※譁ｰ隕上そ繝・す繝ｧ繝ｳ髢句ｧ九ゆｽ懈･ｭ鬆伜沺 projects/software/oss3/ 繧貞牡繧雁ｽ薙※繧峨ｌ逹蟶ｭ縲Ｂgents/list 逋ｻ骭ｲ繝ｻ蟆ら畑險俶・蛻晄悄蛹悶ゅΘ繝ｼ繧ｶ繝ｼ謖・､ｺ縺ｫ繧医ｊ繧ｿ繧ｹ繧ｯ謚募・縺ｯ縺・▲縺溘ｓ蠕・ｩ溘・
- 2026-10-10: enum Phase C2/C3 窶・`?` 繧・ADT Result 縺ｫ謗･邯・(Match desugar繝ｻPropagate IR 蟒・ｭ｢) 縺励∵立 builtin Result/Ok/Err 繧呈彫蜴ｻ縲Ｆxamples/result.lang 縺ｫ ? 萓九√ユ繧ｹ繝・07/107縲・2E 蜈ｨ9萓・ALL OK縲・
- 2026-10-10: [hirune] 逶｣譟ｻ蟇ｾ蠢懊ヵ繧ｧ繝ｼ繧ｺ1: .agents/docs繧誕gents/docs縺ｸ邨ｱ蜷医、GENTS.md縺ｮ繝代せ隕冗ｴ・峩譁ｰ縲∝ｰら畑險俶・縺ｯ蟒ｺ蜑・螳滄圀蛻・屬(agents/memory縺ｨ.gitignore邂｡逅・縺ｫ謨ｴ逅・
- 2026/10/10/(utc+9)/06/41/27: [kagerou](v1) LunaLabs catalog ﾂｧ4 (髢狗匱繝ｻ繝・せ繝亥渕逶､ 8 OSS) 縺ｮ Wave 1 繧呈兜蜈･縲りｧ｣譫・菴・繧ｻ繧ｭ繝･繝ｪ繝・ぅ隧穂ｾ｡4菴薙・險・2菴薙ｒ荳ｦ蛻玲ｴｾ驕｣縲ゅΘ繝ｼ繧ｶ繝ｼ蜈ｨ讓ｩ蟋比ｻｻ <!-- MARKER-KAGEROU-CHANGELOG-02 -->

- 2026/10/10/(utc+9)/23/28/40: [kagerou](v1) Wave 1 蜈ｨ16菴薙′繝ｬ繝ｼ繝亥宛髯舌〒螟ｱ謨励ょ酔譎よ兜蜈･5菴・繝舌ャ繝√↓蜑頑ｸ帙＠縺ｦ蜀肴兜蜈･縺吶ｋ譁ｹ驥昴ｒ險倬鹸 <!-- MARKER-KAGEROU-CHANGELOG-05 -->- 2026/10/10/(utc+9)/23/33/35: [niji](v1) Supervisor (6th) new session start. Workspace projects/software/oss6/. Self-intro, agentslist registration, memory creation. Awaiting task briefing.

- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) Batch 2 謚募・ (React/Next.js/Renovate 隗｣譫・+ Playwright/Vite 繧ｻ繧ｭ繝･繝ｪ繝・ぅ)縲ょ酔譎・0菴・<!-- MARKER-KAGEROU-CHANGELOG-08 -->
- 2026/10/10/(utc+9)/23/52/00: [kagerou](v1) 繝溘せ蝣ｱ蜻翫→蠕ｩ譌ｧ: commit a25ef8d 縺悟・譛峨Ο繧ｰ縺ｮ髯ｳ謦ｲ蜀・ｮｹ繧堤┥蛻ｻ縺ｿ414陦悟炎髯､縲Ｂ25ef8d~1 縺九ｉ蠕ｩ譌ｧ縺励・繝ｼ繧ｫ繝ｼ蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-09 -->
- 2026-10-10: [niji](v1) Wave 1 investigation: 29/30 reports completed. Figma/Notion/Miro rendering, collab, layout, components documented. 1 remaining (not-02).
- 2026-10-10: [niji](v1) Wave 1: 29/30 reports. Miro connectors (3 routing types), Figma auto layout (bidirectional constraints), Notion table (DOM-based), Notion blocks (everything-is-a-block).
- 2026-10-10: [niji](v1) Wave 1: 26/30 reports. Miro smart drawing (geometric, not ML), Notion database (25+ types, 250K limit, 15 shards). 4 pending.
not-09: add Notion formula engine research report

## 2026-10-11

- not-09: add Notion formula engine research report (projects/software/oss6/reports/not-09-formula-engine.md)
- 2026-10-10/11: [niji](v1) Wave 1: 29/30 reports completed. Major findings on Figma C++/WASM rendering, simplified CRDT, Miro Canvas 2D+WebGL, Notion block architecture. 1 pending (not-02).
- not-02: add Notion real-time collaboration research report (projects/software/oss6/reports/not-02-realtime-collab.md)
- 2026-10-11: [yugure](v1) CAPS 螳溯｣・m1 (P0/P1)縲Ｑrojects/software/comet/caps 縺ｫ Rust workspace (caps-core 繧ｨ繝ｳ繧ｸ繝ｳ + caps CLI)縲Ｔemver/range繝ｻmanifest繝ｻ鄂ｲ蜷堺ｻ倥″ index繝ｻed25519繝ｻ.cap 繧ｳ繝ｳ繝・リ繝ｻ繝舌ャ繧ｯ繝医Λ繝・け萓晏ｭ倩ｧ｣豎ｺ繝ｻ繝医Λ繝ｳ繧ｶ繧ｯ繧ｷ繝ｧ繝ｳ險育判繝ｻ迥ｶ諷汽B縲８SL cargo test 69 莉ｶ蜈ｨ繝代せ (unit 61 + CLI 邨ｱ蜷・8)縲Ｏested repo commit 1f60ce2縲・
- 2026-10-11: [yugure](v1) CAPS m2: staged transaction (蜴溷ｭ先ｧ) + lockfile縲Ｊnstall/remove 繧・stage竊団ommit竊団leanup 縺ｮ3逶ｸ縺ｫ縺・stage 螟ｱ謨励・蜈ｨ縺狗┌縺九〒 abort縲Ｄaps.lock 縺ｧ蜀咲樟 install縲８SL cargo test 77 莉ｶ蜈ｨ繝代せ縲Ｏested repo commit 2f2f1da縲・
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医ヱ繧ｿ繝ｼ繝ｳ繝ｻrest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・縲ゆｻ悶そ繝・す繝ｧ繝ｳ縺ｮ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! 蛻・牡莉｣蜈･繧貞ｮ悟・螳溯｣・(驟榊・/繧ｪ繝悶ず繧ｧ繧ｯ繝医・rest繝ｻ遨ｴ繝ｻ譌｢螳壼､繝ｻ蜈･繧悟ｭ舌・for-of蛻・牡莉｣蜈･繝ｻ莉｣蜈･譁・・險育ｮ励・繝ｭ繝代ユ繧｣)縲ゆｻ悶そ繝・す繝ｧ繝ｳ蟾ｻ縺肴綾縺嶺ｺ区腐縺九ｉ finally/++/--/this/eval 繧貞ｾｩ譌ｧ縺励◆縺・∴縺ｧ驕ｩ逕ｨ縲Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ [natsune]
- 2026-10-12: Bang! catch蛻・牡莉｣蜈･繝ｻnew譛ｬ譬ｼ蟇ｾ蠢・(construct_this/LoadThis/譁・ｻ｣蜈･縺ｮ繧ｹ繧ｿ繝・け貍上ｌ菫ｮ豁｣)縲Ｄargo test 125/125 [natsune]
- 2026-10-12: Bang! 髢｢謨ｰ繝代Λ繝｡繝ｼ繧ｿ蛻・牡莉｣蜈･繧貞ｮ溯｣・(荳譎ょ錐+譛ｬ菴灘・鬆ｭ蛻・・縲’unction/arrow繝ｻJS/TS)縲Ｄargo test 117/117 [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-05 SWC 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｔwcmini (TS竊谷S type erasure: lexer/parser spans/precedence printer/8 diagnostic codes; 80 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲ゅ▽縺・〒縺ｫ parallel cherry-pick 縺ｫ繧医ｋ projects/software/oss2 逋ｻ骭ｲ邁ｿ蜊ｷ縺肴綾縺・(96繝輔ぃ繧､繝ｫ) 繧・e658ebe 縺九ｉ蠕ｩ譌ｧ (3dfbc4e)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W5B -->
- 2026-10-11: [akatsuki](agents/list/akatsuki.md)(v1) L2-06 Oxc 蜈ｨ3繝輔ぃ繧ｻ繝・ヨ ACCEPTED縲Ｐxcmini (bump arena unsafe 6邂・園SAFETY繧ｳ繝｡繝ｳ繝井ｻ倥″ + arena蜿ら・AST parser豺ｱ縺・28 + semantic + lint 3 rules; 110 tests 繧・Supervisor 縺檎峡遶句・讀懆ｨｼ)縲０SS-REGISTER/ACCEPTANCE-LOG/TASK-BOARD/DAILY-REPORT 譖ｴ譁ｰ <!-- MARKER-AKATSUKI-W6B -->
- 2026-10-11: [niji](v1) Wave 1 complete - 30/30 investigation reports (Figma/Notion/Miro rendering, collab, layout, components)
- 2026/10/10/(utc+9)/06:47:00: [kagerou](v1) Wave 1 蠕・ｩ滉ｸｭ縺ｫ OSS-REGISTER 蜿ｰ蟶ｳ縺ｨ WAVE2 繧ｯ繝ｪ繝ｼ繝ｳ繝ｫ繝ｼ繝繝悶Μ繝ｼ繝戊拷譯医ｒ菴懈・ <!-- MARKER-KAGEROU-CHANGELOG-03 -->
- 2026/10/10/(utc+9)/06:51:00: [kagerou](v1) Wave 1b 謚募・縲よｯ碑ｼ・ち繧ｹ繧ｯ4菴・(繝・せ繝亥渕逶､/Rust bench/frontend build/萓晏ｭ俶峩譁ｰ)縲らｨｼ蜒堺ｸｭ繧ｵ繝悶お繝ｼ繧ｸ繧ｧ繝ｳ繝・6菴・<!-- MARKER-KAGEROU-CHANGELOG-04 -->
- 2026/10/10/(utc+9)/23:34:00: [kagerou](v1) 繧ｰ繝ｭ繝ｼ繝舌Ν逡ｰ蟶ｸ: working tree 縺九ｉ霑ｽ霍｡繝輔ぃ繧､繝ｫ102莉ｶ豸亥､ｱ縲Ｑrojects/software/oss4 縺ｯ git restore 縺ｧ蠕ｩ譌ｧ縺・agents-log 縺ｫ蝣ｱ蜻・<!-- MARKER-KAGEROU-CHANGELOG-06 -->
- 2026/10/10/(utc+9)/23:37:00: [kagerou](v1) Batch 1 蜀肴兜蜈･ (5菴・ Criterion/Tokio/Vitest/Vite/Playwright 隗｣譫・ <!-- MARKER-KAGEROU-CHANGELOG-07 -->
- 2026-10-11: Bang! Phase 4蟆丞､画峩螳御ｺ・ try/finally (蜈･繧悟ｭ蝉ｼ晄眺繝ｻcatch辟｡縺庸inally蠕後・蜀衡hrow繝ｻbreak/continue邨檎罰) 縺ｨ ++/--繝ｻthis繝ｻglobalThis繝ｻeval 繧貞ｮ溯｣・Ｄargo test 113/113縲《pec 3莉ｶPASS縲‘2e 7萓倶ｸ閾ｴ縲ゝest262 466竊・79 pass [natsune]
- 2026/10/11/(utc+9)/04/22/00: [kagerou](v1) **MISSION COMPLETE** - LunaLabs catalog section 4 (8 OSS) fully processed: Wave 1 16/16 ACCEPTED (8 analysis + 4 security + 4 compare), Wave 2 5/5 clean-room rewrites ACCEPTED with Supervisor independent verification (luna-bench-stats 85/85, luna-selector 53/53, luna-rt-mini 59/59, luna-test-mini 44+exit-codes, luna-mini-react 9/44). Verdicts: criterion-rs 0.8.2 adopt, Vitest 5.0.3 recommend, Playwright conditional, Renovate run-only (AGPL), Next.js 14.2.35 update strongly recommended (24 advisories). 2 user decisions pending <!-- MARKER-KAGEROU-CHANGELOG-10 -->

- 2026/10/11/(utc+9)/04:41/00: [kagerou](v1) branch subworker4 繧剃ｽ懈・縺玲･ｭ蜍吶ｒ遘ｻ陦・(繝ｦ繝ｼ繧ｶ繝ｼ謖・､ｺ)縲Ｑrojects/software/oss4 蜈ｨ謌先棡 (21 reports + 5 clean-room projects) 繧定ｼ芽ｼ峨Ｍineage 蟾ｻ縺肴綾繧翫〒螟ｱ繧上ｌ縺溯・蛻・・繝ｭ繧ｰ繧・verbatim 蜀崎ｿｽ險・<!-- MARKER-KAGEROU-CHANGELOG-11 -->- 2026/10/11/(utc+9)/22/34/58: [niji](v1) Branch migration to subworker6 (user-assigned). Wave 1 30/30 reports verified present. Incident records rewritten (original entries lost in cross-branch stash race).
- 2026-10-11: par Phase E (cost model 繧堤腸蠅・､画焚蛹・ LANG_PAR_MIN_ITERS / LANG_PAR_CHUNK) + Phase F (蜈ｱ譛牙､画焚縺ｸ縺ｮ莉｣蜈･繧貞性繧 par 縺ｮ race 繧剃ｿｮ豁｣縲Ｊr_body_writes_var 縺ｧ繧ｭ繝｣繝励メ繝｣莉｣蜈･繧呈､懷・縺鈴占｡悟喧)縲ゅユ繧ｹ繝・16/116縲・2E 蜈ｨ10萓・ALL OK縲・
- 2026/10/15/(utc+9)/05/26/45: generator 螳悟・螳溯｣・(natsune(v4)竊馳oin(v5))縲Ｚield/荳ｭ譁ｭ譁ｭ迚・驕ｿ繝ｻgenerator_next 蜀埼幕繝ｻyield* 蟋碑ｭｲ (驟榊・繝ｻ譁・ｭ怜・繝ｻgenerator, 蜿榊ｾｩ蟄舌・謌ｻ繧雁､繧貞ｼ丞､縺ｫ縺吶ｋ)繝ｻ.next(v) 蜿梧婿蜷鷹壻ｿ｡繝ｻgenerator 蜀・for-of縲ょ粋繧上○縺ｦ for 譖ｴ譁ｰ驛ｨ縺ｮ繧ｹ繧ｿ繝・け縺壹ｌ繝舌げ (StoreVar 蠕後・菴吝・ Pop) 縺ｨ `+` 縺ｮ譁・ｭ怜・騾｣邨先悴蟇ｾ蠢懊ｒ菫ｮ豁｣縲Ｄargo test 138 green縲ゝest262 501竊・15 pass縲・
- 2026/10/15/(utc+9)/07/40:00: [yoin](v5) Bang! 縺ｮ險隱樊ｩ溯・繧呈僑蠑ｵ (Test262 501竊・01 pass)縲ょｼ墓焚譌｢螳壼､ (莉ｮ蠑墓焚繝ｻ蛻・牡莉｣蜈･繝ｻ譌｢螳壼､莉倥″繝代ち繝ｼ繝ｳ)繝ｻ蠑墓焚荳崎ｶｳ譎ゅ・ undefined 蝓九ａ繝ｻeval 縺ｮ豁｣縺励＞邨先棡霑泌唆 (蠑乗枚縺ｯ蠑上・蛟､)繝ｻeval 繧ｹ繝励Λ繧､繧ｹ譎ゅ・鬟帙・蜈郁｣懈ｭ｣繝ｻswitch 譁・・蛻､螳壼ｼ上せ繧ｿ繝・け谿九ｊ菫ｮ豁｣繝ｻ驟榊・ rest 縺ｮ繝代ち繝ｼ繝ｳ蟇ｾ蠢懊・Array.isArray/Object.keys,values,entries,assign,freeze,defineProperty,getOwnPropertyDescriptor/Symbol well-known縲Ｄargo test 146 green縲・
- 2026/10/15/(utc+9)/09/05:00: [yoin](v5) Bang! for-of/for-in 縺ｮ螳｣險縺ｪ縺怜・蜑ｲ莉｣蜈･ (`for ([a,b] of x)`) 縺ｨ縲’inally 蜀・break/continue 縺ｮ辟｡髯仙・霆｢繝舌げ繧剃ｿｮ豁｣縲５est262 701竊・79 pass縲》ests 149 green縲・
- 2026/10/15/(utc+9)/10/10:00: [yoin](v5) Bang! do-while 譁・→繧ｫ繝ｳ繝樊ｼ皮ｮ怜ｭ舌ｒ螳溯｣・５est262 779竊・89 pass縲》ests 118 green縲・
- 2026/10/15/(utc+9)/11/15:00: [yoin](v5) Bang! 繝ｩ繝吶Ν莉倥″譁・(break/continue LABEL, labeled loop) 繧貞ｮ溯｣・５est262 789竊・96 pass縲》ests 121 green縲・
- 2026/10/15/(utc+9)/12/10:00: [yoin](v5) Bang! 髢｢謨ｰ縺ｮ name/length 繝励Ο繝代ユ繧｣縺ｨ辟｡蜷埼未謨ｰ繝ｻ繧｢繝ｭ繝ｼ縺ｮ蜷榊燕謗ｨ隲悶ｒ螳溯｣・５est262 796竊・28 pass縲》ests 124 green縲・
- 2026/10/15/(utc+9)/13/05/00: [yoin](v5) Bang! for-of 縺ｮ generator 蟇ｾ蠢・(VM 繝ｫ繝ｼ繝励ｒ step_all 縺ｫ謚ｽ蜃ｺ縺怜・蜈･鬧・虚)縲５est262 828竊・34 pass縲》ests 126 green縲・
- 2026/10/15/(utc+9)/23/20/00: [yoin](agents/list/yoin.md) Bang! 莉｣蜈･蜈医・蛻・牡莉｣蜈･ (繝｡繝ｳ繝・豺ｻ蟄・繝ｻ驟榊・繝ｪ繝・Λ繝ｫ縺ｮ spread/遨ｴ繝ｻ繧ｪ繝悶ず繧ｧ繧ｯ繝・spread/險育ｮ励く繝ｼ繝ｻ繝薙ャ繝域ｼ皮ｮ励・void/delete/in/instanceof繝ｻError 髫主ｱ､ (call/new 荳｡蟇ｾ蠢懊・prototype 騾｣骼・繝ｻNumber/String/Boolean 蜻ｼ蜃ｺ蜿ｯ閭ｽ繧ｪ繝悶ず繧ｧ繧ｯ繝医・繝励Ο繝医ち繧､繝鈴｣骼悶→髢｢謨ｰ prototype繝ｻ繝｡繧ｽ繝・ラ蜻ｼ蜃ｺ縺ｮ this繝ｻf.call/f.apply繝ｻnullish 蜿ら・縺ｮ catch 蜿ｯ閭ｽ TypeError繝ｻ遨ｺ譁・ｭ怜・縺ｮ falsy 繧貞ｮ溯｣・Ｑarser 縺ｮ JS/TS 螟画鋤驥崎､・ｒ邨ｱ蜷医５est262 834竊・00 pass縲》ests 168 green縲・
- 2026/10/16/(utc+9)/00/45/00: [yoin](agents/list/yoin.md) Bang! 譁・・螳御ｺ・､ (eval 縺ｮ謌ｻ繧雁､繝ｻif/switch/繝ｫ繝ｼ繝・try 縺ｮ UpdateEmpty繝ｻfinally 縺ｮ蛟､遐ｴ譽・・finally 邨檎罰 break/continue 縺ｮ遨ｺ蛟､蛹・ 繧貞ｮ溯｣・る・蛻励ヱ繧ｿ繝ｼ繝ｳ縺ｮ蜿榊ｾｩ蜿ｯ閭ｽ蛟､蟇ｾ蠢懊・switch 縺ｮ fallthrough/繧ｽ繝ｼ繧ｹ鬆・default/continue 蟋碑ｭｲ繧剃ｿｮ豁｣ (辟｡髯舌Ν繝ｼ繝励→繧ｹ繧ｿ繝・け遐ｴ螢翫ｒ隗｣豸・縲る・蛻励・遽・峇螟匁ｷｻ蟄嶺ｻ｣蜈･繝ｻnew Array()/new Object()繝ｻError 蜻ｼ蜃ｺ蠖｢縺ｨ Error.prototype.toString繝ｻArray.prototype.concat繝ｻ譁・ｭ怜・豈碑ｼ・(Str/StrHost 蟾ｮ縺ｮ蜷ｸ蜿弱・邱ｩ縺・ｯ碑ｼ・・霎樊嶌鬆・繝ｻ蛟､辟｡縺鈴未謨ｰ縺ｮ undefined 霑泌唆繧貞ｮ溯｣・５est262 900竊・97 pass縲》ests 180 green縲・

- 2026/10/26/(utc+9)/02/10/30: [hotaru](agents/list/hotaru.md) hotaru(v1) 蠑輔″邯吶℃繧ｻ繝・ヨ繧｢繝・・縲Ｘorktree runtime 縺ｸ繧ｻ繝・す繝ｧ繝ｳ遘ｻ蜍輔∝崋譛牙錐逋ｻ骭ｲ縲｜aseline 蜀肴､懆ｨｼ (cargo test 177 green, Test262 997/238/485)縲Ｕest262.sh 縺ｮ reorg 逕ｱ譚･繝代せ繝舌げ (2>/projects/software/null) 繧・/dev/null 縺ｫ菫ｮ豁｣縲・
- 2026/10/26/(utc+9)/02/48/00: [hotaru](agents/list/hotaru.md) Target 1 (rest iterable) 荳驛ｨ螳御ｺ・Ｎaterialize_iterable 縺ｫ荳闊ｬ iterable 鬧・虚繧定ｿｽ蜉縲５est262 997->1011 pass (+14), fail 238->224縲・0莉ｶ荳ｭ6莉ｶ pass縲〉trn-close 4莉ｶ縺ｯ lazy protocol 谿九・
## 2026/10/26 [tsukimi](agents/list/tsukimi.md) 窶・fix/nullish-distinction
- Bang! runtime: JumpIfUndefined(usize) op 譁ｰ險ｭ (undefined 縺ｮ縺ｿ jump縲］ull 縺ｯ jump 縺励↑縺・縲・
- compiler.rs BindPattern::Default: JumpIfNullish -> JumpIfUndefined (destructure/param defaults)縲・
- ?? 縺ｨ optional chaining 縺ｯ JumpIfNullish 邯ｭ謖・(null/undefined 荳｡譁ｹ nullish)縲・
- 謚ｽ雎｡遲我ｾ｡ == 縺ｯ undefined == null = true 邯ｭ謖√∝宍蟇・ｭ我ｾ｡ === 縺ｯ false 邯ｭ謖√》ypeof 邯ｭ謖√・
- Test262: 1011 -> 1025 pass / 224 -> 210 fail / 485 skip (8 target + 6 髢｢騾｣)縲∝屓蟶ｰ 0縲・
- cargo test: 177 green縲・
## 2026/10/26 [sango](v1)

- Bang! lazy iterator protocol for array destructuring (rest rtrn-close fix)
- generator .return() builtin, arguments binding
- Test262 1044/191/485, cargo test 177 green
- 2026/10/26: [hotaru](agents/list/hotaru.md) Agent B takeover (rate limit). Fixed 4 iterator regression tests (182 green). throw/finally gaps documented as TODO.
## 2026/10/26 [kagerou](v1)

- fix: for-of 繧・generator 驕・ｻｶ蜿榊ｾｩ (pull) 縺ｫ螟画峩縺励｜reak/return 譎ゅ↓ iterator 繧・close縲５est262 縺ｮ 11 莉ｶ "unreachable following yield" 繧定ｧ｣豸・(1069 pass / 166 fail / 485 skip)縲Ｄargo test 177 green縲・

- 2026/10/26: [hotaru](agents/list/hotaru.md) Target 3 integration (A+B). cargo 182 green, clippy 14 (no new), Test262 1069/166/485.
- 2026/10/26: [yuzuki](agents/list/yuzuki.md)(v1) Getter/Setter detailed design (design-only). agents/docs/getter-setter-design.md + agents/docs/getter-setter-test-plan.md (57 cases). No engine source changed. worktree fix/getter-setter.
- 2026/10/26: [shiori](agents/list/shiori.md)(v1) Bang! ClassExpression 螟ｱ謨怜・譫・ 8莉ｶ繧貞・鬘槭∵ｹ譛ｬ蜴溷屏 (oxc->Bang 螟画鋤譛ｪ蟇ｾ蠢・ 縺ｨ菫ｮ豁｣險ｭ險・(AST/Parser/Compiler/VM) 繧・agents/docs/class-expr-analysis.md 縺ｫ險倬鹸縲ゅお繝ｳ繧ｸ繝ｳ繧ｽ繝ｼ繧ｹ譛ｪ螟画峩縲・

## 2026/10/26 fix/property-descriptors
- feat: cache iterator next method in for-of (iterator-next-reference, close-non-throw).
- feat: support rest to property setter targets (obj-rest-to-property-with-setter).
- parser: object rest targets may be member expressions.


- 2026/10/26: [shigure](agents/list/shigure.md) Generator throw()/finally 螳溯｣・・throw() (try/catch), .return() 縺ｧ finally 螳溯｡・ pending_return縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6B ClassExpression heritage縲・erived.prototype.__proto__ = Base.prototype縲５est262 1107/128/485 邯ｭ謖√…argo 182 green縲…lippy 14縲・

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E1 static fields。DefineOwnDataProperty 相当、computed key 1回、this=C、inherited setter bypass。Test262 1107/128/485 維持、cargo 192 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6E2 static blocks。StaticElement で source order 維持、inline 実行 (this=C)、例外 abrupt 伝播。Test262 1107/128/485 維持、cargo 195 passed + 4 ignored、clippy 14。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F1 super property access。[[HomeObject]] (func_home / Frame.home_object)、super.foo / super[expr] の読み書きと compound/update、receiver=this の getter/setter、computed key 1回評価、object literal メソッドの home。メソッド定義を DefineMethod (DefineOwnProperty) 化し継承 setter を bypass。super() は 6F2。Test262 1107/128/485 維持、cargo 207 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) Phase 6F2 super() と derived constructor semantics。this 未初期化状態 (ConstructThis)、super() を continuation 方式 (SuperCall/SuperCallEnd) で実装、newTarget 維持、derived instance fields は super() 後、既定 derived constructor、super() 複数回/未呼出/this 先行アクセスを ReferenceError、extends 組込みの instanceof 修正。Test262 1107/128/485 維持、cargo 223 passed + 4 ignored、clippy 新規なし。

- 2026/10/27: [kuro](agents/list/kuro.md) ClassDeclaration 対応。parser の class 変換を convert_class に共通化し、Stmt::ClassDecl を let 相当の lexical binding として lowering (既存 Expr::Class を再利用)。heritage / methods / accessors / fields / static / super が class 宣言でもそのまま動作。未束縛識別子の読み取りを catch 可能な ReferenceError に変更 (宣言前アクセスが TDZ 相当)。Test262 1107 → 1113、cargo 228 passed + 4 ignored、clippy 新規なし。

- 2026/10/31: [akari](agents/list/akari.md) Phase 9A-2.2 Binding Resolution API design doc (agents/docs/phase9a2-binding-api.md). Docs only.

- 2026/10/31/(utc+9)/03/15/00: [akari](agents/list/akari.md) Added independent binding resolution regression tests (TDZ, typeof, const reassignment, let init, parent env, closure, generator) in dev/bang-runtime/tests/local/. All pass via run_file.


- 2026/10/31/(utc+9)/10/30/00: [akari](agents/list/akari.md) Phase 9A-2.4 TDZ/Shadowing/ClassDecl block scoping verification + duplicate lexical decl detection (compiler.rs/vm.rs); removed debug print. cargo test 244 passed.


- 2026/10/31/(utc+9)/12/00/00: [akari](agents/list/akari.md) Added independent closure/environment regression tests (capture outer block binding, accessible after block exits, assignment reflects, nested blocks distinct, const immutability, generator+closure) in dev/bang-runtime/tests/local/. All pass via run_file.



- 2026/10/31/(utc+9)/15/00/00: [Agent C](agents/list/agent-c.md) docs: phase 9B Environment lifetime & GC audit (agents/docs/phase9b-lifetime-audit.md). Docs only.

- 2026/10/31/(utc+9)/16/30/00: [Agent C](agents/list/agent-c.md) docs: phase 9C lexical block scope / loop environments / control flow audit (agents/docs/phase9c-audit.md). Docs only.
- 2026/11/01: [agent-c](agents/list/agent-c.md)(v1) Bang! runtime 10B design-only: compiler integration for per-iteration environment. Docs: agents/docs/10b-agent-c-compiler.md. No engine source changes.

- 2026/11/02: [Agent E](agents/list/agent-e.md) docs: GC-R3 audit (agents/docs/gc-r3-audit.md) and strict/sloppy audit (agents/docs/strict-sloppy-audit.md). Read-only, no engine source changes.

- 2026/11/02 docs: SM-3 strict early errors research (agents/docs/sm3-early-errors.md) — shizuku

## 2026/11/02 (Agent D)
- docs: add agents/docs/es2022-audit.md
- docs: regenerate test262-log.md (1132/103/485)
- 2026/11/02: [agent-c](agents/list/agent-c.md)(v1) Bang! Test262 strict-mode classification (docs only). 786 strict-directive tests found; 510 runnable, 103 pass / 407 fail. Classified into parse-time early errors, runtime strict semantics, sloppy-only behavior. Report: agents/docs/sm-test262-classification.md. No engine source changes.
- 2026/11/02: [Agent C](agents/list/agent-c.md)(v1) Bang! runtime SM-4D strict delete runtime and SM-4E arguments non-linkage in strict. cargo test green.

## 2026/11/03 (hanabi) - SM-6 Annex B research doc
- Added agents/docs/sm6-annex-b-spec.md (Annex B Block FunctionDeclaration semantics). Docs only.
- 2026/11/03: [Agent C](agents/list/agent-c.md) docs: BFH audit (agents/docs/sm6-bfh-audit.md). Read-only, no engine source changes.
- 2026/11/29: [hikari](agents/list/hikari.md) Starail Proxy gaps: apply/construct, get/setPrototypeOf, getOwnPropertyDescriptor/defineProperty, isExtensible/preventExtensions traps, Proxy.revocable, basic invariants. 284 unit + integrations green; 6 new focused tests.

## 2026/11/29 (kagura) - ES modules 実装着手
- 新 worktree `modules` / branch `modules` を b83efc53 から作成。
- agent setup: agents/list/kagura.md, agentslist, cmdlog, agents-log 追記。
- ベースライン cargo test 312 passed (EXIT=0)。

## 2026/11/29 (kagura) - 最小 ES modules import/export
- `Stmt::{Import, ExportNamed, ExportDefault, ExportAll}` と `ImportBinding` を AST に追加。
- oxc の Import/Export 宣言を内部 AST へ変換 (named/default/namespace/side-effect、export 宣言・リスト・default・re-export・export*)。
- VM に module レジストリ (`Vm::register_module`) と評価器を追加。import で依存 module を一度だけ評価し、名前空間 import はオブジェクトとして束縛。循環 import は部分 export で打ち切り。
- `tests/modules.rs` 18 test 追加。cargo test 325 passed (EXIT=0)。
- docs: ES2022.md / README.md 更新。未対応: dynamic import・live binding。
- 追加: eval_module エントリ・module 再登録のテスト。最終 cargo test 332 passed (EXIT=0)。
- 2026/11/29/(utc+9)/05/12/32: [hikari](agents/list/hikari.md)(v1) Starail runtime: Promise + async/await implementation on branch `promise`. Promise constructor/static methods (resolve/reject/all/allSettled/any/race), then/catch/finally, microtask queue, async functions/arrows with await resumption and rejection injection. Added tests/promise.rs (12 tests). cargo test green.
## 2026/11/29 (nagisa) - ES module conformance (modules-gaps)
- worktree `modules-gaps` / branch `modules-gaps` を 915e6da4 (modules) から作成。
- export を束縛参照 (`ExportRef`) として保持し、import 束縛を `BindingState::Indirect` 化。named/default import と namespace プロパティが live binding になった。
- namespace に getter (`Builtin::ModuleNamespaceGet`)・`Symbol.toStringTag="Module"`・辞書順キーを実装。strict 下では代入が TypeError。
- default re-export / `export * as ns` の live 化、欠落 export のエラー化、評価エラーのキャッシュと再スロー、import/export を含むプログラムの常時 strict 化。
- `tests/modules.rs` に 13 test 追加。`agents/docs/module-conformance.md` に残存制限を記録。
- 検証: cargo test 345 passed / 0 failed、cargo clippy 新規 warning なし。
- commit `8aae2991`。agents-log に親セッション向け引き継ぎを追記。
- 2026/11/29/(utc+9)/17/55/00 [kumori](agents/list/kumori.md): Starail `JSON.stringify` に関数/配列 replacer・space 整形・toJSON を実装。`vm.rs` に focused test 4 件追加。cargo test 412 passed / 0 failed。commit=<後で追記>。
- 2026/11/29/(utc+9)/17/56/00 [kumori](agents/list/kumori.md): 上記エントリの commit hash = `e9c37fd1` (branch `json-replacer`、8 files / +377 / -34)。
- 2026/11/29: [homura](agents/list/homura.md)(v1) Starail Array 集約/破壊的メソッド (reduce, reduceRight, fill, sort, splice, reverse, findLastIndex, copyWithin) と Array iterator (values/keys/entries/Symbol.iterator + next/return) を実装。Builtin 14 バリアント追加、テスト 4 件追加。cargo test 408 -> 412 passed / 0 failed。branch `array-methods`。正確な限界は agents/docs/array-methods-limits.md。
## 2026/11/29 (kuon) - Map / Set builtins (map-set)
- worktree `D:/Workspace/worktree/map-set` / branch `map-set` を `fix/function-hoisting` @ `18ce317d` から作成。
- `Builtin` に Map/Set ctor・インスタンスメソッド・iterator を追加。VM に `map_store` / `set_store` / `iter_store` と id 発行を追加し、GC ルートにも登録。
- `Map`: `new Map()` / `Map(iterable)`、`set/get/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- `Set`: `new Set()` / `Set(iterable)`、`add/has/delete/clear/size/keys/values/entries/forEach`、`Symbol.iterator`。
- SameValueZero (NaN 同値・±0 同値・オブジェクト同一性) と挿入順を維持。`for...of` / スプレッド / 分割代入 / `instanceof` に対応。
- `tests/map_set.rs` に 9 test 追加。GC の live object 閾値を 130 → 140 に引き上げ (Map/Set 計 4 オブジェクト分)。
- 検証: cargo test 299 unit + 118 integration = 417 passed / 0 failed。
- 残存制限は `agents/docs/agents-log.md` の kuon エントリに記載。
- commit `73112b50` (branch `map-set`)。post-commit hook の fork エラーは既知の環境問題で commit 自体は成功。
## 2026/11/29 (akane) - Proxy invariants (proxy-invariants)
- worktree `proxy-invariants` / branch `proxy-invariants` を `fix/function-hoisting` (18ce317d) から作成。
- `vm.rs` に get/set/has/deleteProperty/ownKeys/getOwnPropertyDescriptor/defineProperty の不変条件を追加 (non-configurable / non-writable / 重複 / Symbol / accessor)。
- 属性追跡 `nonwritable_props` / `nonconfigurable_syms` / `nonwritable_syms` を追加し、通常代入でも非 writable を尊重。
- `FuncCall` / `FuncApply` を receiver 束縛に変更し、`p.call` / `p.apply` が Proxy の apply trap を通るように修正。
- focused test 12 件追加。検証: cargo test 420 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/proxy-invariants.md`。commit `proxy-invariants` 上。
## 2026/11/29/(utc+9)/18/00/41 rinne - Starail dynamic import() / import.meta
- `import(spec)` が module namespace で解決される Promise を返す (既存 Promise + modules 基盤を利用)。module 実行中の throw は rejection に変換し呼出元フレームを復元。
- `import.meta.url` は登録 specifier (entry は `<entry>`) を返す。完全な MetaProperty ではない。
- `tests/dynamic_import.rs` 11 test 追加。cargo test 全 green (419 passed / 0 failed)。
- 正確な制限: `agents/docs/dynamic-import-limits.md`。commit hash は後追記。
- commit `5f157b57`: 14 files, +267/-2 (worktree `dynamic-import`)
## 2026/11/29/(utc+9)/18/05/42 rinne - import.meta environment binding follow-up
- module 評価開始時に `import.meta` を module 環境へキャッシュするよう修正 (外から呼んだ関数でも定義元 url を見る)。
- focused tests 11 -> 13。cargo test 421 passed / 0 failed。
- 直前 commit `989f84ba`。
## 2026/11/29 (tsuyu) - WeakMap / WeakSet (weak-collections)
- worktree `weak-collections` / branch `weak-collections` を `fix/function-hoisting` (@18ce317d) から作成。
- `gc.rs` に WeakMap/WeakSet の Builtin と `is_live_idx` を追加。
- `vm.rs` に object-key ストア (`weakmap_data` / `weakset_data`)、コンストラクタ、
  receiver 束縛メソッド (get/set/has/delete, add/has/delete)、GC 後のデッドキー除去を実装。
- 列挙 API (size/forEach/keys/values/entries/Symbol.iterator) は意図的に未実装。
- 新規 focused test 8 件追加。cargo test 307 unit + 109 integration = 416 passed / 0 failed。
- 制限の詳細は `agents/docs/weak-collections.md` に記録。
## 2026/11/29/(utc+9)/18/11/25 [kumiko](agents/list/kumiko.md) - TypedArray foundation (typed-arrays)
- worktree 	yped-arrays / branch 	yped-arrays を 
ix/function-hoisting @ 18ce317d から作成。
- ArrayBuffer (byteLength / slice / isView), DataView (8型 get/set + littleEndian), 8 種の数値 TypedArray (Uint8/Int32/Float64 含む) を実装。
- length / 添字 read-write / get / set / fill / subarray / at / for-of / spread をサポート。型変換は mod 2^N、DataView は BE 既定、TypedArray は LE 固定。
- side table を GC ルート・クリーンアップに統合 (heap idx 再利用対策)。1 buffer あたり 64 MiB 上限。
- 	ests/typed_arrays.rs 7 test 追加。cargo test 415 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は gents/docs/typed-array-limits.md に記載。
## 2026/11/29/(utc+9)/19/05/18 suzaku (atomics)

- SharedArrayBuffer / Atomics foundation (new module `shared_memory.rs`,
  `Vm::define_shared_view` hook, SAB ctor/prototype/slice, 10 Atomics methods).
- Focused tests +30-ish lines each; cargo test green (308 lib + integrations).
- Branch `atomics` from `fix/function-hoisting` @ 18ce317d.
## 2026/11/29/(utc+9)/18/39/39 [kagami](agents/list/kagami.md) - RegExp.prototype.compile (regexp-compile)
- worktree `regexp-compile` / branch `regexp-compile` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `RegExp.prototype.compile` を実装: flags/pattern 検証 (SyntaxError)、lastIndex リセット、source/flags 更新と内部 regex 再コンパイル。既存インスタンス・リテラルの両方で動作。
- `tests/regexp_compile.rs` 新增 6 test。cargo test 485 passed / 0 failed。
## 2026/11/29/(utc+9)/18/40/57 [momiji](agents/list/momiji.md) - TypedArray methods (typedarray-methods)

- worktree `typedarray-methods` / branch `typedarray-methods` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: TypedArray に map / filter / reduce / forEach / sort / reverse / copyWithin / includes / indexOf / find / slice / join / iterators (keys/values/entries/Symbol.iterator) を追加。
- 数値ソートは既定で昇順・NaN 末尾、コールバックは `(value, index, array)` / reduce は `(acc, value, index, array)`。
- 反復子は Array の組込みを再利用し、TypedArray は生成時 length を固定して要素をビューから都度読む。
- `tests/typed_array_methods.rs` 5 test 追加。`cargo test` 484 passed / 0 failed (CARGO_TARGET_DIR を C: 一時領域へ変更、D: の容量不足を回避)。
## 2026/11/29/(utc+9)/18/46/00 [hotori](agents/list/hotori.md) - for-in / prototype enumeration & Object.keys/values/entries consistency (enumeration-prototypes)
- worktree `D:/Workspace/worktree/enumeration-prototypes` / branch `enumeration-prototypes` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `vm.rs`: own で enumerable な文字列キーを共有する `own_enumerable_string_keys` を追加 (配列インデックス対応、非 enumerable 除外、[[OwnPropertyKeys]] 順)。
- `Object.keys/values/entries` を同じキー列挙に統一。values/entries は `get_member` 経由で getter と Proxy get trap を尊重 (旧実装は生の値を直接読んでいた)。
- `enum_keys` (for-in) を書き換え: プロトタイプ連鎖を辿り、継承した enumerable プロパティを含め、隠蔽されたキーの重複を排除、非 enumerable を除外、循環を防止。
- `define_accessor_attrs`: アクセサも挿入順に記録し列挙順を改善。
- 新規 test 5 件 (prototype walk / shadowing / keys-values-entries 一致 / getter 起動 / array indices)。cargo test 335 lib + integration 全 green。
- 補足: D: ドライブ空き 0 のため CARGO_TARGET_DIR を C: に変更 (削除は行っていない)。

## 2026/11/29/(utc+9)/19/09/52 [hoshizora](agents/list/hoshizora.md) - Symbol conformance (symbol-conformance)
- Symbol registry/description: `Symbol.for` keeps description; Symbol arguments to `Symbol.for`/`Symbol()` throw TypeError; `Symbol.keyFor` handles non-symbol/unregistered values.
- Well-known symbols: added `dispose`/`asyncDispose` as real symbols; consolidated duplicate Symbol setup into `install_symbol_builtins`; fixed `Symbol.prototype` and its @@toStringTag.
- Property keys / enumeration: symbol assignments no longer leak string keys; `in`, `Object.assign`, object spread and `Object.getOwnPropertySymbols` handle symbol keys.
- Added `tests/symbol.rs` (9 tests) and 3 `tests/local/symbol_*.js` conformance tests.
## 2026/11/29/(utc+9)/18/59/20 [suzuka](agents/list/suzuka.md) - class static blocks / private static semantics (class-static-blocks)
- worktree/branch `class-static-blocks` を `fix/function-hoisting` (@0ff2a43c) から作成。
- compiler.rs: class ごとに一意な ctor scratch (`%ctorN`) を割り当て、static block 内の入れ子 class が外側の ctor を上書きするバグを修正。
- compiler.rs: クラス名を class スコープの内部変数 (`%clsN`) に保持し、static field/block から参照可能に。外側の宣言束縛は末尾初期化のまま (失敗時 TDZ 維持)。入れ子 class では外側名も解決可能。
- ClassNameGuard の復元漏れを修正。vm.rs に回帰テスト 6 件追加。cargo test 336 unit + integration 全緑。
- 監査結果・既知制限は `agents/docs/class-static-blocks-audit.md`。

## 2026/11/29/(utc+9)/19/10/16 [suzuka](agents/list/suzuka.md) - class scope env follow-up (class-static-blocks)
- クラス名参照を隠し変数の書き換えから `ClassScopeEnter`/`ClassScopeExit` による実際の class スコープ env へ変更。ローカル宣言による shadow が正しく効く。
- `resolve_binding` は parents を内側から探索するよう修正。`EnterThisEnv` が親 env を連結するよう修正。
- 例外ハンドラが unwind 時に env/parents を復元し、static block 失敗後の TDZ を維持。
- 回帰テスト追加 (ローカル shadow)。cargo test 337 unit + integration 全緑。
- 2026/11/29: [kagayaki](agents/list/kagayaki.md)(v1) Starail runtime RegExp ES2022 conformance: RegExp.prototype.compile (in-place 再初期化 / this 返却 / catch 可能な TypeError+SyntaxError)、flags 正規化 (`dgimsy`) と unicode/unicodeSets getter 分離、match indices (`d`) を exec/String.match/matchAll へ伝播、lastIndex クランプと sticky (`y`) 開始位置一致。property escape / v-mode set 演算は regress で動作確認。新規 tests/regexp_conformance.rs (12 tests)。cargo test 491 passed / 0 failed。branch regexp-conformance。
## 2026/11/29/(utc+9)/18/59/24 [tsubame](agents/list/tsubame.md) - String 残メソッド + matchAll edges (string-methods)
- `trimEnd`/`trimRight`, `lastIndexOf` (UTF-16 後方検索), `normalize` (NFC/NFD/NFKC/NFKD), `localeCompare` (符号のみ) を追加。
- `normalize` はラテン 1・Angstrom・全角 ASCII・合字・上付き数字・NBSP・ハングルを処理。不正形式は `RangeError` (catch 可)。
- `matchAll` を共通 helper に集約: キャプチャ/名前付き groups/indices、末尾の空一致、`lastIndex` 非破壊、`y`/`g` 判定、`Symbol.matchAll` オーバーライド、catch 可能な `TypeError`。
- 新規 `tests/string_methods.rs` 13 test。`cargo test` 330 unit + 159 integration = 489 passed / 0 failed。
- 制限の詳細は `agents/docs/string-methods-limits.md`、チェックリストは `dev/bang-runtime/ES2022.md` を更新。
## 2026/11/29/(utc+9)/18/55/00 [yukari](agents/list/yukari.md) - sparse array holes / callback HasProperty-Get / prototype index lookup (array-sparse)

- worktree `array-sparse` / branch `array-sparse` を `fix/function-hoisting` @ `0ff2a43c` から作成。
- `Value::Hole` 内部センチネルを新設 (gc.rs)。配列リテラルの elision と `delete arr[i]` は明示的 `undefined` ではなく Hole として保持 (`Op::ConstHole` / compiler.rs)。
- 配列添字の Get (`array_get_index`) と HasProperty (`array_has_index`) を新設。Hole は `Array.prototype` -> `Object.prototype` 連鎖を辿って解決し、内部センチネルをユーザーコードへ露出させない。
- コールバック系 (find/findLast/findLastIndex/map/filter/forEach/some/every/reduce/reduceRight/flatMap/indexOf/includes) は HasProperty が偽の添字を飛ばし、真の添字は Get 値で呼び出す。`map` は元の穴を保持。
- join / ToString / 反復 / spread / at / pop / JSON.stringify も Hole を正しく解決 (undefined 相当、prototype 値があればその値)。
- 新規 unit test `sparse_array_holes_vs_undefined_and_prototype_index` を追加。cargo test 331 passed / 0 failed (integration 全緑)。
- ミス: 当初 `mio` を名乗り既存エージェントと重複したため `yukari` に改名。上書きした `mio.md` と `.agents/memory/mio.md` は HEAD へ戻済み (agentslist.md に訂正記録)。
- commit `33fa418d` (実装 + test)、`adf21bfd` (callback 反復の O(n^2) コピー排除)。両 commit 後も cargo test 331 passed / 0 failed。
## 2026/11/29/(utc+9)/18/26/30 [kohaku](agents/list/kohaku.md) - descriptor-validation setup

- worktree `descriptor-validation` / branch `descriptor-validation` を `fix/function-hoisting` @ ec51ca4e から作成。
- 自己紹介・エージェント登録・ログ整備。

## 2026/11/29/(utc+9)/18/52/07 [kohaku](agents/list/kohaku.md) - ValidateAndApplyPropertyDescriptor

- Starail VM の `define_property_raw` を ES2022 6.2.4.5 準拠に拡張。
  - 部分ディスクリプタ、非 configurable / 非 writable の検証、accessor <-> data 変換、既定 flag の修正。
- `tests/descriptor_validation.rs` (12 tests) を追加。cargo test / clippy green。

## 2026/11/29/(utc+9)/18/55/32 [kohaku](agents/list/kohaku.md) - ToBoolean refinement

- descriptor flag フィールドに ToBoolean 変換を適用。テスト 1 件追加 (計 13 件)。cargo test green。
## 2026/11/29/(utc+9)/18/59/54 [suzu](agents/list/suzu.md) — proxy-remaining

- Starail: 残 Proxy 対応 (function/array ownKeys + 不変条件、construct prototype/newTarget、Reflect.apply/construct、Function.prototype.bind) を `proxy-remaining` に実装。
- focused tests 5 件追加。`cargo test` 484 passed / 0 failed。
- 2026/11/29: [shion](agents/list/shion.md)(v1) Starail runtime unhandled-rejection tracking (Rust API + process.on), real AggregateError for Promise.any, combinator edge cases (race([]) pending, non-iterable TypeError). Tests: tests/promise_rejections.rs (16). cargo test green. Docs: dev/bang-runtime/PROMISE-REJECTIONS.md.
## 2026/11/29/(utc+9)/18/52/44 [hoshino](agents/list/hoshino.md) - modules-early-errors (SE-EARLY)
- worktree/branch `modules-early-errors` を `fix/function-hoisting` @ 0ff2a43c から作成。
- compiler.rs: `validate_module_early_errors` 追加。重複 export 名 (default 含む) / 重複 import ローカル束縛 / import とトップレベル宣言の衝突を compile 時に SyntaxError 化。
- vm.rs: `BindingState::Deferred(module, export)` 追加。循環 import/再 export の未初期化参照を Undefined プレースホルダではなく TDZ (ReferenceError) として扱い、公開後に解決して live binding になるようにした。
- vm.rs: `module_star_sources` + `finalize_star_exports` 追加。`export *` の曖昧名 (異なる束縛が同名を提供) を公開表から除外。明示 export 優先、同一束縛は非曖昧、default は転送しない。
- tests/modules.rs: 12 test 追加 (early errors 5 / ambiguous export * 4 / cyclic TDZ 3)。
- verify: cargo test 330 lib + 45 modules + 18 + 30 + 10 + 7 = 440 passed / 0 failed (専用 CARGO_TARGET_DIR で他 worktree とのビルド衝突を回避)。
## 2026/11/29/(utc+9)/18/46/00 [asagi](agents/list/asagi.md)(v1)

- worktree `typedarray-kinds` / branch `typedarray-kinds` from `fix/function-hoisting` @ `0ff2a43c`.
- Starail engine: add Uint8ClampedArray (ToUint8Clamp, ties-to-even) and BigInt64Array/BigUint64Array (ToBigInt + mod 2^64, read as BigInt).
- tests/typed_arrays.rs: +5 tests (7 -> 12). cargo test 484 passed / 0 failed.
- Scope/limits recorded in agents/docs/typed-array-limits.md.

## 2026/11/29/(utc+9)/18/54/00 [asagi](agents/list/asagi.md)(v1) - lint fix

- ToUint8Clamp の ties-to-even 判定を `% 2` から parity bit に変更 (clippy 新規 warning 0)。
- 再検証: cargo test 484 passed / 0 failed。
- 2026/11/29/(utc+9)/18/55/00 [narumi] json-edge-cases: JSON.stringify/parse edge cases (replacer BigInt TypeError, UTF-16 space truncation, well-formed JSON stringify, surrogate rewind in parse) + 4 tests, cargo test 483 green.
## 2026/11/29/(utc+9)/18/52/55 [hibiki](agents/list/hibiki.md) - Error cause / descriptors / stack
- worktree `error-cause-desc` / branch `error-cause-desc` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `Error` の `message` / `name` / `stack` と `cause` / `AggregateError.errors` を非列挙・書込可・構成可の own データプロパティとして定義 (旧実装はすべて列挙可)。
- `Error.prototype` / NativeError prototype に非列挙の `name` / `message` / `toString` / `constructor` を付与。
- `Error.prototype.toString` を ES2022 19.2.3.4 の 4 分岐に準拠させ、`to_js_string` も同じ書式に統一。
- `for...in` のキー列挙が `[[Enumerable]]` を尊重するよう修正 (descriptor-flags の残件をこの経路で解消)。
- `tests/error_cause_desc.rs` 7 test 追加。cargo test 486 passed / 0 failed、clippy 新規 warning なし。
- 正確な制限は `agents/docs/error-cause-desc.md` に記載。
- commit `9efedfd7`: 9 files, +343/-43。
## 2026/11/29/(utc+9)/18/55/32 [aoi](agents/list/aoi.md) - globalThis backed by global bindings (globalthis-writes)
- worktree `globalthis-writes` / branch `globalthis-writes` を `fix/function-hoisting` @ 0ff2a43c から作成。
- `globalThis.X = v` がグローバル束縛を作る/更新するよう変更 (共有のため object field も同期)。 `delete globalThis.X` は束縛とフィールドを削除。
- `Object.getOwnPropertyDescriptor(globalThis, X)` は束縛から値/writable/enumerable/configurable を合成。`Object.keys` / `getOwnPropertyNames` / `for-in` は束縛名を列挙。
- Symbol キーは従来通りオブジェクト側に保持。vm.rs に 6 tests 追加。
- cargo test: 479 -> 485 passed / 0 failed (lib 330 -> 336)。
- 操作中に disk full で vm.rs が 0 byte になったミスを misslog に報告し git blob から復旧済み。
## 2026/11/29/(utc+9)/19/22/00 [hiou](agents/list/hiou.md) - Intl minimal subset (intl)
- worktree intl / branch intl, from fix/function-hoisting @ 0ff2a43c.
- Intl.NumberFormat / Intl.DateTimeFormat / Intl.Collator implemented in Rust (ICU-free, no Host ABI).
- Pure helpers in src/intl.rs; Builtins + global registration + dispatch in gc.rs / vm.rs.
- 4 pure unit tests + 4 end-to-end JS tests; cargo test EXIT=0 (338 lib tests, all suites green).
- Supported subset and limitations documented in dev/bang-runtime/INTL.md.
- Incident: vm.rs was truncated during a disk-full edit; restored from git and reapplied (see agents/docs/misslog.md).
## 2026/11/29/(utc+9)/18/47/04 [tsumugi](agents/list/tsumugi.md) - structuredClone Map/Set (clone-map-set)
- `vm.rs` の `structured_clone_value` を拡張: Map/Set のエントリ/値を `seen` 経由で再帰複製し、型 (`instanceof`) と循環・共有参照を保持。
- WeakMap/WeakSet は弱参照キーで列挙不能なため DataCloneError として拒否。
- `tests/structured_clone_collections.rs` 4 test 追加 (4/4 pass)。`ES2022.md` の structuredClone 記述を更新。
- フル `cargo test` は環境のディスク枯渇による link 失敗 (LNK1140/LNK1180)。コードエラーではないため、ディスク回復後の再検証が必要。

## 2026/11/29/(utc+9)/18/57/27 [tsumugi](agents/list/tsumugi.md) - 追記 (全テスト green)
- ディスク回復後、C: の一時 target + `RUSTFLAGS=-C debuginfo=0` で full `cargo test` 完了: 483 passed / 0 failed。
- 先の「link 失敗」は環境要因 (disk full / corrupt PDB) であり、コード由来ではないことを確認。
## 2026/11/29/(utc+9)/18/50/39 [suzune](agents/list/suzune.md) - Test262 runners (test262-runner)

- worktree `test262-runner` / branch `test262-runner` を `fix/function-hoisting` @ ec51ca4e から作成。
- `dev/bang-runtime/scripts/test262.sh` を starail-engine パス / LF / zig cc ラッパー対応に修正し、判定ロジックを `test262-common.sh` へ集約。
- カテゴリランナー 11 本 (symbol / regexp / string / object / reflect / iterator / promise / modules / bigint / proxy / typedarray) と `README-test262.md` を追加。
- ランタイム意味論 (`src/`) は変更せず、テスト実行とレポート生成のみ。

## 2026/11/29/(utc+9)/19/06/23 [suzune](agents/list/suzune.md) - Test262 reports complete (test262-runner)

- 11 カテゴリ (Symbol / Reflect / BigInt / Proxy / Modules / Iterator / Promise / RegExp / String / TypedArray / Object) の Test262 実行が完了。合計 1432 pass / 3482 fail / 7136 skip (pass rate 29.1%)。
- `dev/bang-runtime/reports/` に各カテゴリレポート、集計 (`test262-summary.md`)、分析 (`test262-analysis.md`)、実行ログ (`run-all.log`) を追加。
- 主な gap: Iterator 0%、Promise 9.0%、Object 21.2%、Symbol 23.8%。cross-realm ($262) / accessor getter / assert.throws harness が失敗の大半。
- ランタイム意味論の変更なし (ランナーとレポートのみ)。
- 2026/11/30/(utc+9)/00/35/00: [hayate](agents/list/hayate.md)(v1) Starail runtime ES module conformance2 実装 (worktree modules-conformance2 / branch modules-conformance2、起点 392f7f30)。依存評価の hoisting、namespace 同一性と exotic 不変条件、dynamic import の TypeError rejection、import.meta キャッシュ、module 内 top-level await、cyclic TDZ / early errors を改善。tests/modules.rs に 15 件追加 (60 green)、cargo test 全 green。詳細 dev/bang-runtime/docs/modules-conformance2.md。
## 2026/11/30/(utc+9)/01/46/10 [aozora](agents/list/aozora.md)(v1) string-regexp-conformance2

- String/RegExp edge cases: matchAll iterator protocol, callable replace/replaceAll substitutions, UTF-16 indices, locale methods, plus VM caught-exception stack fix.
- Added `tests/string_regexp_edge.rs` (17 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/00/00/00 [yozora](agents/list/yozora.md) - Proxy conformance (proxy-conformance2)

- worktree `E:/starail/worktrees/proxy-conformance2` / branch `proxy-conformance2` を `392f7f30` から作成。
- `dev/bang-runtime/crates/starail-engine/src/vm.rs`: revoked Proxy の全内部メソッドで即座に catchable TypeError を投げるよう修正 (14 箇所)。
- 同: `getOwnPropertyDescriptor` trap の戻り値へ ToPropertyDescriptor (HasProperty/Get + ToBoolean + data/accessor 混在拒否) を適用。
- 同: 配列の index / length にデータプロパティを定義できるようにし、配列 target の Proxy 不変条件が機能するよう修正。
- 同: `f.prototype = x` が `get_member` / `Reflect.construct` の newTarget.prototype に反映されるよう修正。
- `dev/bang-runtime/crates/starail-engine/tests/proxy_conformance.rs` を追加 (7 テスト: get/set/has/delete/ownKeys/descriptor、function/array target、newTarget/prototype、Reflect.apply/construct、Function.bind、revoked proxy)。
- 検証: `cargo test -j 1` 全テスト green (unit 381 + integration、新規 7 テスト含む)。
## 2026/11/30/(utc+9)/01/56/00 [konoha](agents/list/konoha.md)(v1)

- `intl-conformance` (from 392f7f30): Intl 拡張サブセット (NumberFormat/DateTimeFormat/Collator オプション、timeZone/calendar、formatToParts、supportedLocalesOf、prototype/descriptor) と テスト 18 件を追加。
## 2026/11/30/(utc+9)/01/57/06 [suigetsu](agents/list/suigetsu.md) - Array conformance pass 2 (array-conformance2)

- sparse arrays / prototype index Get-Has-Set / callback methods / species / sort stability+coercion / splice-reverse-fill / iterator closing を改善 (`vm.rs`)。
- GC ルート (exception) と `new` の明示オブジェクト return も修正。
- `tests/array_conformance.rs` を追加 (9 tests)。全テスト green。
## 2026/11/30/(utc+9)/01/51/37 [shirakumo](agents/list/shirakumo.md)(v1) - UTF-16 文字列ストレージ (str1b-utf16-storage)

- `Cell::Str` を `JsString` (UTF-16 `Vec<u16>`) に変更。孤立サロゲートを保持し、length / index / charAt / charCodeAt / codePointAt / slice / substring / substr / at / indexOf / includes / lastIndexOf をコードユニット基準に統一。
- JSON.parse の `\uXXXX` をコードユニット列として保持し、JSON.stringify は well-formed サロゲートエスケープを出力。RegExp マッチオブジェクトも UTF-16 コードユニットで保持。
- Host ABI 境界 (`to_host_value` / `string_of`) では UTF-8 へ落とす変換を維持。
- `tests/utf16_storage.rs` (7 tests) 追加。cargo test 383 lib + 各 integration 全 green。

## 2026/11/30/(utc+9)/01/57/05 [shirakumo](agents/list/shirakumo.md)(v1) - concat UTF-16 follow-up

- + / template literal 連結も UTF-16 コードユニット列で行い、孤立サロゲートを保持。
- 	ests/utf16_storage.rs に concat 回帰テスト追加 (8 tests)。cargo test 全 green。
## 2026/11/30/(utc+9)/01/58/10 [minato](agents/list/minato.md) - SAB/Atomics full (atomics-full)

- `shared_memory.rs`: `ElementKind` に BigInt64/BigUint64/Float32/Float64 を追加。`WaitQueues` / `Waiter` / `WaitLocation` による待機状態機械と SeqCst fence を導入。
- `vm.rs`: wait/notify/waitAsync を状態機械化。`notify` が保留 wait を FIFO で起床し Promise を `"ok"` で解決、`waitAsync` は無限 timeout を許可。`Atomics.isLockFree(8)` → true。
- BigInt64/BigUint64 の Atomics (load/store/RMW/compareExchange/wait) と SAB 上の TypedArray/DataView/subarray からの直接アクセスを実装。
- growable SAB (`maxByteLength` / `growable` / `grow`) と `@@toStringTag` / ディスクリプタを追加。
- `docs/atomics-full.md` に機能・制約 A〜H・検証結果を記録。`cargo test -j 1 --lib`: 391 passed / 0 failed。
- 2026/11/30/(utc+9)/01/25/49: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 再評価開始 (worktree test262-reeval-20261130)。レポート・ランナー修正専用、ランタイム意味論変更なし。
- 2026/11/30/(utc+9)/01/00/58: [tsukikaze](agents/list/tsukikaze.md)(v1) Test262 全11カテゴリ再評価完了 (branch test262-reeval-20261130)。`/mnt/d/test262` @ 2a1ade3 に対して逐次実行、低メモリビルド設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0`) をランナーに設定。結果 1508 pass / 3406 fail / 7136 skip (旧比 +76/-76/±0)。レポートは `dev/bang-runtime/reports/reeval-20261130/`。ランタイム意味論変更なし、ランナー修正とレポートのみ。
## 2026/11/30/(utc+9)/02/09/51 [sayo](agents/list/sayo.md) - Promise/async/Error conformance (promise-error-conformance)

- worktree promise-error-conformance / branch promise-error-conformance (起点 392f7f30)。
- Host: HostPromiseRejectionTracker 相当の on_unhandled_rejection / on_rejection_handled 既定フックを追加 (既存 embedder は非破壊)。
- AggregateError: Promise.any 生成時の errors を非列挙 own データプロパティとして定義 (define_error_prop)。
- thenable: Get(then) が投げた値で reject / 同一 thenable の再採用を検出して TypeError (無限マイクロタスク防止) / 
inally の cb 戻り値も同じ分類で adopt。
- async iterator: Symbol.asyncIterator を優先する 
or await...of を実装 (next 結果と要素値の両方を await、break で return を呼ぶ)。
- GC: Promise の確定値・反応・マイクロタスク・例外保留値をルートに追加 (確定値の heap idx 再利用による化けを修正)。
- sync_call_value: 呼出前スタックを基準に結果を取り、トップフレーム Return のスタッククリアで spurious rejection が出ないようにした。
- tests: 	ests/promise_error_conformance.rs 10 件追加。cargo test 381 unit + 全 integration green。
## JSON.parse / JSON.stringify full conformance (sakuya / json-full-conformance)

- Added JSON.parse reviver, spec-correct replacer arrays, direct Proxy serialization, JSON source-order keys, and ES Number::toString formatting.
- Added `tests/json_full_conformance.rs` (6 tests); full `cargo test` suite green.
## 2026/11/30/(utc+9)/02/15/13 [asahi](agents/list/asahi.md) Test262 harness compatibility

- worktree `E:/starail/worktrees/test262-harness-compat` / branch `test262-harness-compat` @ 7cc1de63.
- Add `src/test262_harness.rs`: frontmatter `includes:` preprocessing + generated JS prelude (assert.throws, compareArray, propertyHelper helpers, strict-directive preservation).
- Add `$262` host object (`global` / `createRealm` / `evalScript` / `detachArrayBuffer`) to `install_test262()` only; normal runtime globals untouched.
- Improve `compare_array` to accept array-like values; runner no longer skips assert.throws and supported includes.
- Add 6 unit tests, 11 runner integration tests, local JS smoke test, coverage report `dev/bang-runtime/reports/test262-harness.md`.
- Verify: `cargo test -j 1` all green (lib 387 + integration), low-memory target dir.
## 2026/11/30/(utc+9)/01/50/00 [katsura](agents/list/katsura.md) - TypedArray conformance phase 1

- worktree `typedarray-conformance` / branch `typedarray-conformance` を `fix/function-hoisting` @ `392f7f30` から作成。
- `src/vm.rs`: DataView に BigInt アクセッサ (`getBigInt64`/`getBigUint64`/`setBigInt64`/`setBigUint64`) を追加 (LE/BE・範囲外 RangeError)。
- `src/vm.rs`: TypedArray に `findIndex`/`findLast`/`findLastIndex`/`reduceRight`/`some`/`every`/`lastIndexOf` を追加。map/filter/reduce は BigInt 種別で ToBigInt を使うよう改善。
- `src/vm.rs`: TypedArray コンストラクタが Symbol.iterator を持つ入力 (Map/Set/generator/文字列/TypedArray) を `materialize_iterable` で配列化して処理するよう改善。
- `tests/typedarray_conformance.rs` を新設 (6 tests)。full `cargo test` は 489 passed / 0 failed (single-job, debuginfo=0)。
- 既知の非回帰バグ: 複数の spread 式を `console.log` に渡すと配列要素が壊れる (ベースコミットでも再現、今回の変更範囲外)。

## 2026/11/30/(utc+9)/02/12/21 [katsura](agents/list/katsura.md) - TypedArray conformance phase 2

- src/vm.rs / src/gc.rs: TypedArray / DataView / ArrayBuffer の各 prototype にメソッドを非列挙 own data property として定義 (Uint8Array.prototype.map 等が参照可能)。
- Symbol.species getter (this を返す) を ArrayBuffer / DataView / 全 TypedArray constructor に追加。
- TypedArray / ArrayBuffer の内部スロット (length / yteLength / yteOffset / uffer / index) を Object.getOwnPropertyDescriptor / getOwnPropertyNames に反映 (非列挙・書込不可)。
- ArrayBuffer の resizable / detached 対応: 
ew ArrayBuffer(len, {maxByteLength})、
esize / 	ransfer / 	ransferToFixedLength、
esizable / maxByteLength / detached getter。detach 後の View アクセスは TypeError。uffer_flags 側面表を GC と同期。
- 	ests/typedarray_conformance.rs に 4 件追加 (合計 10 件)。full cargo test -j 1 全 green。

## 2026/11/30/(utc+9)/02/16/22 [katsura](agents/list/katsura.md) - TypedArray conformance phase 3

- src/vm.rs / src/gc.rs: TypedArray.from / TypedArray.of static を全 11 種別に追加。iterable / array-like / mapfn / thisArg / BigInt 変換に対応 (	a_ctors 側面表で ctor -> TaKind を解決)。
- 	ests/typedarray_conformance.rs に 1 件追加 (合計 11 件)。full cargo test -j 1 494 passed / 0 failed。
- 既知の残課題: ArrayBuffer.slice / subarray / map / filter の species コンストラクタCall、TypedArray.prototype.with、BigInt 種別の sort 比較。
## 2026/11/30/(utc+9)/02/18/00 [touka] function-class-conformance (commit 7c608890)

- `src/ast.rs` / `src/parser.rs` / `src/compiler.rs` / `src/vm.rs`: default/rest 仮引数、arguments.callee、Function.name/length ディスクリプタ、無名/メソッド名の推論、strict constructor の既定値付き仮引数を ES2022 準拠へ改善。
- `tests/proxy_conformance.rs`: Function.length のフラグ変更に伴う期待値を更新。
- `tests/function_class_conformance.rs` 追加 (15 tests)。`cargo test` 全 green。
- 2026/11/30/(utc+9)/02/36/00: [toki](agents/list/toki.md)(v1) Starail runtime Date/time builtins (branch date-time-conformance from 7cc1de63): `Date()` / `new Date()`, `Date.now/parse/UTC`, get*/set*/getUTC*/setUTC*, toISOString/toString/toUTCString/toDateString/toTimeString/toJSON; new `src/date.rs` + `tests/date.rs` (8 tests). Also fixed `typeof` for callable builtins and GC rooting of caught exceptions. Full `cargo test -j 1` green (unit 384 + integrations). Details: `dev/bang-runtime/docs/date-time-conformance.md`.
## 2026/11/30/(utc+9)/02/52/00 [kotone](agents/list/kotone.md) - parser surrogates (str1a-parser-surrogates)

- `jsstring.rs`: oxc の `lone_surrogates` エンコーディング (U+FFFD + 4桁hex) を復号する `from_oxc_string` と `eq_str` を追加。
- `ast.rs` / `vm.rs` / `parser.rs`: 文字列リテラル・テンプレート・タグ付きテンプレートの cooked 値を `JsString` UTF-16 コードユニット列として AST/Op/ヒープへ通す。タグなしテンプレートは cooked を使用。
- `tests/parser_surrogates.rs` 13 件と `jsstring.rs` 単体テスト 3 件を追加。cargo test --no-fail-fast は既知の 1 件を除き green。
- `docs/parser-surrogates.md` に設計と残スコープを記録。
- 2026/11/30/(utc+9)/02/43/00: [kagutsuchi](agents/list/kagutsuchi.md)(v1) RegExp regress wrapper 意味論改善: lastIndex の ToIntegerOrInfinity 正規化、u/v 空一致のコードポイント進行、matchAll/match/replace/split の UTF-16 保持と末尾空要素、[Symbol.matchAll] のフラグ検証層分離、indices.groups の GC root 化。新規 tests/regexp_engine_deep.rs 12 tests、cargo test -j 1 全件 green。branch regexp-engine-deep。
- Iterator Helpers: `src/iterator_helpers.js` (JS ブートストラップ) を新規追加し、`Iterator.from` / `Iterator.concat` と `%Iterator.prototype%` の map/filter/take/drop/flatMap/reduce/toArray/forEach/some/every/find/join を実装。`VM::install_builtins()` 末尾で導入し、導入後に完了値・フレーム・スタックをクリアして既存 Promise 意味論を維持。
- tests: `tests/iterator_conformance.rs` を新規追加 (11 tests)。for-of break/throw の iterator close、分割代入の部分消費 close、generator return/throw の finally、async iterator protocol をカバー。
- gc: ブートストラップ常設オブジェクト (~17 個) を見込み、GC 生存数閾値を 230→280 に引き上げ。
## 2026/11/30/(utc+9)/02/42/00 [mizuho](agents/list/mizuho.md) - test262-hotfixes

- Starail runtime: Object.create / Object.is / Object.defineProperties を追加。
- Starail runtime: String.fromCharCode / String.fromCodePoint / String.prototype.concat を追加。
- Starail runtime: BigInt.asIntN / asUintN を追加、Object.assign が文字列ソースをコピー。
- tests/test262_hotfixes.rs (8 tests) と docs/test262-hotfixes-20261130.md を追加。
- commit `95530207`: 10 files changed, 412 insertions(+), 4 deletions(-).
- 訂正: 上記 commit hash は amend により `9965f852` に変更 (2026/11/30/(utc+9)/02/52/18)。
- 最終: 上記は amend で hash が変動したため、正しい commit は `git log` の最新エントリを参照する。
- 2026/11/30/(utc+9)/02/54/00: [hoshikage](agents/list/hoshikage.md)(v1) Starail runtime Object.create / per-instance [[Prototype]] (branch object-create-prototypes from 2cdf30ab): added `Builtin::ObjectCreate` with full descriptor/symbol handling, `Vm::instance_protos` covering Obj/Arr/Func, OrdinarySetPrototypeOf cycle guard, Reflect/Object return contract, proxy trap integration, and GC rooting/cleanup. New `tests/object_create_prototypes.rs` (17 tests, all green). Details: `dev/bang-runtime/docs/object-create-prototypes.md`.
- 2026/11/30/(utc+9)/03:07:00: [amane](agents/list/amane.md)(v1) integration-round2 統合セッションを再開。Object.create/per-instance prototype 統合と full handler への適応を完了し、対象17件 green。
- 2026/11/30/(utc+9)/03:12:00: [amane](agents/list/amane.md)(v1) ES2022 追加10件を独立 worktree で起動 (Array/Object/Number-Math/BigInt/Proxy/Class private/Modules/Async-await/TypedArray/Test262再評価)。
## 2026/11/30/(utc+9)/02/59/00 [kaguya](agents/list/kaguya.md) symbol-protocol-completion

- `src/vm.rs`: well-known symbol ids/descriptors, function symbol-key maps, computed symbol keys, species/iterator/toPrimitive protocols, enumerable-only assign/spread.
- `tests/symbol.rs` +8 tests (17 total), `tests/local/symbol_protocol_completion.js`, `docs/symbol-protocol-completion.md`.
- Full suite: only 3 pre-existing base failures; all new tests green under low-memory settings.
- 2026/11/30/(utc+9)/03:14:30: [amane](agents/list/amane.md)(v1) symbol-protocol-completion を統合。Array species、Object.assign の getter/Proxy/symbol 対応、文字列 UTF-16 index 複製を併存。kaguya 同名登録は2案件を保持。
## 2026/11/30/(utc+9)/03/21/05 [kotonoha](agents/list/kotonoha.md)(v1) - generator/async generator conformance

- worktree/branch `generator-async-conformance` (base `2cdf30ab`). `yield*` now forwards `.next(v)` to the inner iterator, delegates `.throw/.return`, supports custom `Symbol.iterator` iterables and closes them via IteratorClose-like handling. Generator objects expose `[Symbol.iterator]` and `[Symbol.toStringTag]`. `async function*` now returns a lazy async iterator whose `next/return/throw` return Promises, with `[Symbol.asyncIterator]` and `for await...of` support. New `tests/generator_async_conformance.rs` (8 tests). Full low-memory `cargo test -j 1`: all green except 3 failures pre-existing at base. Details: `dev/bang-runtime/docs/generator-async-conformance.md`.
- 2026/11/30/(utc+9)/03:20:30: [amane](agents/list/amane.md)(v1) generator-async-conformance を統合。yield* の sent/throw/return 委譲、ForeignIter、async generator の Promise/asyncIterator プロトコルを追加。
- 2026/11/30/(utc+9)/03:24:00: [amane](agents/list/amane.md)(v1) Generator async 統合後の相互回帰を記録 (generator 8 / iterator 11 / symbol 17、計36件 green)。
- 2026/11/30/(utc+9)/03/37/45: [amane](agents/list/amane.md)(v1) modules-namespace-conformance (f22b1bb5 / 84515421) の完了報告を受領。新規14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/40/46: [amane](agents/list/amane.md)(v1) proxy-remaining-conformance (041afd1f / e232f4c4) の完了報告を受領。Proxy 14件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/45/26: [amane](agents/list/amane.md)(v1) class-private-elements (e993ff0c) の完了報告を受領。新規20件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/46/17: [amane](agents/list/amane.md)(v1) bigint-conformance (f3e09ca9 / a93769cb) の完了報告を受領。新規19件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/50/40: [amane](agents/list/amane.md)(v1) number-math-conformance (729e6399) の完了報告を受領。新規13件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/51/06: [amane](agents/list/amane.md)(v1) async-await-remaining (01c76b85 / 0c326a46) の完了報告を受領。新規20件 green、Proxy 担当との同名 kagetsu 登録のため統合は保留。
- 2026/11/30/(utc+9)/03/54/09: [amane](agents/list/amane.md)(v1) array-conformance-remaining (001aba79) の完了報告を受領。新規8件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/54/20: [amane](agents/list/amane.md)(v1) object-remaining-conformance (a804411c) の完了報告を受領。新規19件 green、identity は tsukihana、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/55/10: [amane](agents/list/amane.md)(v1) typedarray-remaining-conformance (3a8b0bed / c433f47f) の完了報告を受領。新規9件 green、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/03/58/28: [amane](agents/list/amane.md)(v1) test262-reeval-round2 (72401912 / 1ff1d44a) の完了報告を受領。3282/4805/3963 (40.6%)、report-only、統合は再開指示後に実施。
- 2026/11/30/(utc+9)/04/04/31: [amane](agents/list/amane.md)(v1) ES2022 達成状況を更新: 未達成。Test262 round2 は 3282/4805/3963 (40.6%)、追加10ブランチ未統合、現行 HEAD の全体回帰と再評価が未完。
- 2026/11/30/(utc+9)/04/07/49: [amane](agents/list/amane.md)(v1) ES2022 達成までの並列実装計画構築のため、読み取り専用 survey subagent 5件を起動。
- 2026/11/30/(utc+9)/04/12/39: [amane](agents/list/amane.md)(v1) canonical cargo test 起動コマンドの引用符崩れを報告。テスト未開始・エンジン変更なし、再開指示待ち。
- 2026/11/30/(utc+9)/04/13/07: [amane](agents/list/amane.md)(v1) builtins/object-model survey を受領。Function/builtin descriptor/prototype exposure の共通基盤 P1 を先行し、gc.rs/vm.rs 競合分野は直列統合する方針を記録。
- 2026/11/30/(utc+9)/04/14/31: [amane](agents/list/amane.md)(v1) language/module survey を受領。strict-eval の再登録/再base、completion-control-flow の starail-engine 再実装、analysis/gen-throw の superseded 判定を記録。
- 2026/11/30/(utc+9)/04/15/45: [amane](agents/list/amane.md)(v1) pending-branch integration survey を受領。M1-M11 の直列 integration spine、identity 再登録、agents-log 10重複リスクを記録。
- 2026/11/30/(utc+9)/04/16/29: [amane](agents/list/amane.md)(v1) Test262 gap triage survey を受領。ES2022/ES2023+/runner の分類と WP0-WP8、WP1 prototype/global lookup の優先度を記録。
- 2026/11/30/(utc+9)/04/22/17: [amane](agents/list/amane.md)(v1) identity 改名時の agents-log.md 改行正規化ミスを報告。runtime 意味変更なし、再開指示後に改行差分を修正。
- 2026/11/30/(utc+9)/04/23/50: [amane](agents/list/amane.md)(v1) canonical baseline を取得: 910 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。
- 2026/11/30/(utc+9)/04/27/41: [amane](agents/list/amane.md)(v1) identity 改名時の改行差分を修正し、agents-log.md の10 snapshot 連結を整理 (291 unique sections 保持)。CHANGELOG.md の BOM を除去。
- 2026/11/30/(utc+9)/04/28/47: [amane](agents/list/amane.md)(v1) ES2022 並列実装計画 v1 を作成。同時6実装+監査2、10-15営業日（厳密評価込み12-18営業日）の見積もりを記載。
- 2026/11/30/(utc+9)/04/28/57: [amane](agents/list/amane.md)(v1) ES2022 plan v1 を3体の read-only audit subagent に提出。
- 2026/11/30/(utc+9)/04/31/58: [amane](agents/list/amane.md)(v1) acceptance-scope audit を受領。95% gate と ES2022/ES2023+ fence を再定義する必要あり。
- 2026/11/30/(utc+9)/04/32/28: [amane](agents/list/amane.md)(v1) effort-estimate audit を受領。plan as written は30-50営業日、descope なら15-22営業日へ見積もりを修正予定。
- 2026/11/30/(utc+9)/04/33/24: [amane](agents/list/amane.md)(v1) ES2022 plan を acceptance/effort audit 反映で改訂。frozen manifest/pass-total/skip cap、30-50営業日（descope 15-22日）へ更新。
- 2026/11/30/(utc+9)/04/34/09: [amane](agents/list/amane.md)(v1) technical-dependency audit を受領。strict-eval rebase、log conflict、harness freeze、Array conflict を plan に反映予定。
- 2026/11/30/(utc+9)/04/35/34: [amane](agents/list/amane.md)(v1) ES2022 plan を3 audit 反映で最終改訂。strict-eval rebase/log conflict/harness freeze/Array conflict を明記し、35-60営業日（descope 18-28日）へ更新。
- 2026/11/30/(utc+9)/04/37/01: [amane](agents/list/amane.md)(v1) 並列数30の見積もりを追記: 現実的30-50営業日、高競合時60日超、非推奨。
- 2026/11/30/(utc+9)/04/40/42: [amane](agents/list/amane.md)(v1) vm.rs/gc.rs モジュール分割計画を追加。30体+分割は35-60営業日、6体では全面分割は非推奨。
- 2026/11/30/(utc+9)/04/45/16: [amane](agents/list/amane.md)(v1) crash30 並列試験運用計画を追加。30独立 worktree と cargo flock slot で運用する。
- 2026/11/30/(utc+9)/04/46/13: [amane](agents/list/amane.md)(v1) crash30 の30 branch/worktree を作成。cargo flock slot と一意 target を割当。
- 2026/11/30/(utc+9)/04/47/58: [amane](agents/list/amane.md)(v1) crash30 の30 subagent を一斉起動。独立 worktree/target と cargo flock slot で試験運用開始。
- 2026/11/30/(utc+9)/04/52/36: [amane](agents/list/amane.md)(v1) crash30 を hy4-flash-free で5件ずつ再起動。provider 同時実行上限5に対応。crash30-24 はミス報告のため停止。
- 2026/11/30/(utc+9)/04/53/14: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-01..05 を再起動。5件ずつのローリング運転を継続。
- 2026/11/30/(utc+9)/04/54/19: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist.md 誤変更報告を受領。未 commit/未 test、復元指示待ち。
- 2026/11/30/(utc+9)/04/55/34: [amane](agents/list/amane.md)(v1) crash30-23 の agentslist 誤変更を復元し identity をコミット (8ef161f3)。Date 修正は空きスロットで再開予定。
- 2026/11/30/(utc+9)/04/57/00: [amane](agents/list/amane.md)(v1) crash30-06..13 の8件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/57/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-06..13 の8件を起動 (8/8)。
- 2026/11/30/(utc+9)/04/59/05: [amane](agents/list/amane.md)(v1) crash30-14..18 の5件を hy4-flash-free で起動試行。
- 2026/11/30/(utc+9)/04/59/26: [amane](agents/list/amane.md)(v1) hy4-flash-free で crash30-14..18 の5件を起動 (5/5)。
- 2026/11/30/(utc+9)/05/03/05: [amane](agents/list/amane.md)(v1) crash30-17 の中間報告を記録 (Promise 56 pass、cargo slot 待ち、source 未変更)。
- 2026/11/30/(utc+9)/05/06/38: [amane](agents/list/amane.md)(v1) crash30-08 の async-await merge-preview が完了 (a006e291)。テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/10/30: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview と log conflict 解消が完了。targeted tests は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/10/40: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了し、object_es2022_conformance 19/19 pass。残りテストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/11/56: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/12/39: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (66339123)。targeted test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/13/07: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure 実装と4 tests を記録。cargo slot の結果待ち。
- 2026/11/30/(utc+9)/05/14/07: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted test は cargo slot 待ち。
- 2026/11/30/(utc+9)/05/14/17: [amane](agents/list/amane.md)(v1) crash30-08 の async_await_remaining targeted test 実行開始を記録。
- 2026/11/30/(utc+9)/05/14/27: [amane](agents/list/amane.md)(v1) crash30-11 の Function prototype 実装と7 tests を記録。初回 build/test は cargo slot で実行中。
- 2026/11/30/(utc+9)/05/15/01: [amane](agents/list/amane.md)(v1) crash30-10 の log 統合内容欠落なしを確認。full cargo suite 実行中。
- 2026/11/30/(utc+9)/05/17/18: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback 実装と8 tests を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/17/29: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了し、新規14/14 pass。追加テストは cargo slot 待ち。
- 2026/11/30/(utc+9)/05/18/01: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* を実装 (45bd234a)。cargo check は slot 待ち。
- 2026/11/30/(utc+9)/05/21/01: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol @@toPrimitive/symbol key isolation 実装と5 tests を記録。symbol test は slot 待ち。
- 2026/11/30/(utc+9)/05/21/19: [amane](agents/list/amane.md)(v1) crash30-05 の Number/Math merge-preview が完了し、targeted 13/13 pass。full suite は slot で実行中。
- 2026/11/30/(utc+9)/05/21/30: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview と targeted tests を記録。full suite 実行中。
- 2026/11/30/(utc+9)/05/22/03: [amane](agents/list/amane.md)(v1) crash30-21 の post-split full Cargo を再実行開始。crash30-03 は baseline 後に Proxy suites を no-fail-fast で再実行予定。
- 2026/11/30/(utc+9)/05/22/29: [amane](agents/list/amane.md)(v1) crash30-02 の対象7スイート計97件が全通過。full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/25/26: [amane](agents/list/amane.md)(v1) crash30-17 の二重 session collision を報告。worktree/source は未変更、統合保留、指示待ち。
- 2026/11/30/(utc+9)/05/25/46: [amane](agents/list/amane.md)(v1) crash30-07 の function/class・generator async cross-regression を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/26/13: [amane](agents/list/amane.md)(v1) crash30-05 が full suite 923 passed / 13 failed (新規失敗なし) で完了。crash30-01 は対象87件通過、full suite 実行中。
- 2026/11/30/(utc+9)/05/26/48: [amane](agents/list/amane.md)(v1) crash30-17 の両 session が停止し、未コミット worktree を凍結。owner 決定と検証指示待ち。
- 2026/11/30/(utc+9)/05/27/08: [amane](agents/list/amane.md)(v1) crash30-06 の test-result log を記録 (af25b5fe)。既存 Array/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/05/28/14: [amane](agents/list/amane.md)(v1) crash30-13 の descriptor test 修正を記録。builtin_prototype_exposure 再実行中。
- 2026/11/30/(utc+9)/05/29/58: [amane](agents/list/amane.md)(v1) crash30-17 expanded run の E0308 3件を記録。collision のため未修正・凍結継続。
- 2026/11/30/(utc+9)/05/30/11: [amane](agents/list/amane.md)(v1) crash30-18 の async generator 回帰テストを記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/05/32/14: [amane](agents/list/amane.md)(v1) crash30-04 の BigInt merge-preview が完了 (8c83bdbd)。targeted green、full suite は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/05/32/44: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 coercion と builtin name/length 実装を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/05/33/01: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。BigInt 変換経路を保持し、tests は slot 待ち。
- 2026/11/30/(utc+9)/05/35/16: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 誤追記を報告。crash30-15 を停止し、main/source/log は未変更。
- 2026/11/30/(utc+9)/05/35/26: [amane](agents/list/amane.md)(v1) crash30-12 の focused test を記録 (cargo slot 待ち)。crash30-15 は停止済み。
- 2026/11/30/(utc+9)/05/36/13: [amane](agents/list/amane.md)(v1) crash30-11 の修正後 build/test を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/05/36/38: [amane](agents/list/amane.md)(v1) crash30-09 の targeted BigInt/TypedArray/Atomics 計61件が全通過。full suite は slot 待ち。
- 2026/11/30/(utc+9)/05/37/18: [amane](agents/list/amane.md)(v1) crash30-14 の新規/変更ファイル encoding 検査を記録。symbol test は slot で実行中。
- 2026/11/30/(utc+9)/05/41/09: [amane](agents/list/amane.md)(v1) crash30-17 が現状ツリーで E0308 3件の compile failed。二重 session のため凍結継続。
- 2026/11/30/(utc+9)/05/41/32: [amane](agents/list/amane.md)(v1) crash30-10 の strict-eval merge-preview が完了 (c311a534)。strict 23/23、full 933/13 (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/05/44/33: [amane](agents/list/amane.md)(v1) crash30-02 の targeted 97/97 green を記録。full suite の全失敗集合を確認中。
- 2026/11/30/(utc+9)/05/48/14: [amane](agents/list/amane.md)(v1) crash30-06 の Array merge-preview が完了 (5860f00d)。targeted/unit green、full は canonical と同じ13失敗。pass 910→927 は新規17件。
- 2026/11/30/(utc+9)/05/49/32: [amane](agents/list/amane.md)(v1) crash30-21 の post-split build が stored_flags private による E0624 3件で失敗。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/05/52/12: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge commit 36024e41 を記録。full Cargo 実行中。
- 2026/11/30/(utc+9)/05/54/22: [amane](agents/list/amane.md)(v1) crash30-09 の TypedArray merge-preview が完了 (b107048c)。targeted 61件 green、full 919 passed / 12 failed、TypedArray 既存1失敗を解消。
- 2026/11/30/(utc+9)/05/56/47: [amane](agents/list/amane.md)(v1) crash30-13 の focused suite 14/14 green を記録。full crate regression 実行中。
- 2026/11/30/(utc+9)/05/58/14: [amane](agents/list/amane.md)(v1) crash30-18 の test helper borrow-checker 問題を記録。再テストは slot 待ち。
- 2026/11/30/(utc+9)/05/59/34: [amane](agents/list/amane.md)(v1) crash30-01 の Modules namespace merge-preview が完了 (6f481edb)。targeted 87件、full 924 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/00/12: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/00/42: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が再発。凍結継続。crash30-21 の post-fix Cargo を再キューイング。
- 2026/11/30/(utc+9)/06/02/06: [amane](agents/list/amane.md)(v1) crash30-02 の Object merge-preview が完了 (7984edba)。targeted 97件 green、full 930 passed / 12 failed、object_reflect 既存1失敗を解消。
- 2026/11/30/(utc+9)/06/04/46: [amane](agents/list/amane.md)(v1) crash30-07 の class-private merge-preview が完了 (36024e41)。対象48件 green、full 935 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/05/00: [amane](agents/list/amane.md)(v1) crash30-12 の修正後 focused test を記録。cargo slot で再実行待ち。
- 2026/11/30/(utc+9)/06/06/34: [amane](agents/list/amane.md)(v1) crash30-11 の変更ファイル encoding 検査を記録。function_prototype test は slot 待ち。
- 2026/11/30/(utc+9)/06/10/03: [amane](agents/list/amane.md)(v1) crash30-14 の HashMap<u32,u32> 型修正を記録。symbol test 再実行中。
- 2026/11/30/(utc+9)/06/10/44: [amane](agents/list/amane.md)(v1) crash30-03 の targeted verification を記録 (Proxy 14/14、descriptor 24/24、Object 36/37、既存1失敗)。full suite 実行中。
- 2026/11/30/(utc+9)/06/14/01: [amane](agents/list/amane.md)(v1) crash30-03 の Proxy merge-preview が完了 (eb11825f)。targeted Proxy/descriptor green、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/14/29: [amane](agents/list/amane.md)(v1) crash30-21 の stored_flags E0624 は解消し、library はコンパイルOK。新規 test helper の E0597 を元 subagent に修正戻し。
- 2026/11/30/(utc+9)/06/18/07: [amane](agents/list/amane.md)(v1) crash30-08 の Cargo manifest パス誤りを記録。--manifest-path 指定で再実行待ち。
- 2026/11/30/(utc+9)/06/18/45: [amane](agents/list/amane.md)(v1) crash30-16 の String/UTF-16/builtin name-length 修正が完了 (9a3f97f6)。focused 8/8、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/19/14: [amane](agents/list/amane.md)(v1) crash30-15 の main cmdlog 隔離違反が3回発生。凍結継続。RegExp 再検証は slot 待ち。
- 2026/11/30/(utc+9)/06/19/36: [amane](agents/list/amane.md)(v1) crash30-12 の full suite を記録。cargo slot でコンパイル/実行中。
- 2026/11/30/(utc+9)/06/20/14: [amane](agents/list/amane.md)(v1) crash30-11 の test harness 修正を記録。function_prototype 再実行中。
- 2026/11/30/(utc+9)/06/20/30: [amane](agents/list/amane.md)(v1) crash30-18 の revised implementation を記録。async generator tests は slot 待ち。
- 2026/11/30/(utc+9)/06/23/05: [amane](agents/list/amane.md)(v1) crash30-21 の borrow 修正 5c6061f7 を受領。post-fix full Cargo を親側で再キューイング。
- 2026/11/30/(utc+9)/06/30/51: [amane](agents/list/amane.md)(v1) crash30-08 の async/await merge-preview が完了 (a006e291)。targeted 84件 + unit 424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/31/38: [amane](agents/list/amane.md)(v1) crash30-12 の Object prototype fallback が完了 (01b11b7d)。focused 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/32/29: [amane](agents/list/amane.md)(v1) crash30-21 はコンパイル到達したが Proxy invariant 新規1失敗。baseline 5 + vm_property_split の6 targets failed。元 subagent に修正を戻す。
- 2026/11/30/(utc+9)/06/33/59: [amane](agents/list/amane.md)(v1) crash30-13 の collection prototype exposure が完了 (5e29c619)。focused 14/14、full crate は Date 8件のみ失敗と報告。統合時に canonical 他失敗を再確認。
- 2026/11/30/(utc+9)/06/37/32: [amane](agents/list/amane.md)(v1) 追加20件の crash31 worktree を作成。Test262 follow-up 12件と残実装8件。
- 2026/11/30/(utc+9)/06/38/33: [amane](agents/list/amane.md)(v1) crash31 20件を hy4-flash-free で起動。crash30-11 の Function prototype 実装が完了し、full 917 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/06/44/17: [amane](agents/list/amane.md)(v1) crash30-15 の RegExp residual が完了 (fa75a2e8)。focused/既存 suites green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/46/03: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests を記録。cargo --lib は slot 待ち。
- 2026/11/30/(utc+9)/06/48/50: [amane](agents/list/amane.md)(v1) crash30-18 の async generator auto-await/async yield* が完了 (e893b80e)。対象13件+lib424 green、full は canonical と同じ13失敗のみ。
- 2026/11/30/(utc+9)/06/50/22: [amane](agents/list/amane.md)(v1) crash31-03 の TypedArray/DataView coercion/NewTarget prototype 修正を記録。改行差分ミスは復元済み、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/50/42: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect ES2022 follow-up を記録。Reflect.set/proto/trap/coercion を実装、build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/06/51/24: [amane](agents/list/amane.md)(v1) crash31-10 の build/targeted/Test262 を1本に再キュー。cargo slot 待ち。
- 2026/11/30/(utc+9)/06/53/03: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol focused suite 22/22 green を記録。full regression 実行中。
- 2026/11/30/(utc+9)/06/56/21: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正を記録。focused Date は slot 待ち。
- 2026/11/30/(utc+9)/06/57/56: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 setup を記録。clean baseline build は slot 待ち。
- 2026/11/30/(utc+9)/06/58/15: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest/7 tests を記録 (87481025)。focused/full lib は slot 待ち。
- 2026/11/30/(utc+9)/06/58/39: [amane](agents/list/amane.md)(v1) crash31-05 の cargo check を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/00/27: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split を記録 (325b2f42)。276 variant golden test 追加、full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/01/44: [amane](agents/list/amane.md)(v1) crash31-18 の TypedArray subclass/SAB view tracking を記録。8 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/01/55: [amane](agents/list/amane.md)(v1) crash31-09 の module fixture resolution/namespace exotic を記録。build/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/07/04/34: [amane](agents/list/amane.md)(v1) crash31-17 の toolchain 確認を記録。golden/full Cargo は slot 待ち。
- 2026/11/30/(utc+9)/07/06/57: [amane](agents/list/amane.md)(v1) crash31-04 の language Test262 分類と strict/eval/with/per-iteration 修正を記録。build/検証は slot 待ち。
- 2026/11/30/(utc+9)/07/07/32: [amane](agents/list/amane.md)(v1) crash31-16 の ClearPendingReturn 再実装を記録 (454f0cf8)。専用 cargo lock 使用と full suite 未完のため統合保留。
- 2026/11/30/(utc+9)/07/09/09: [amane](agents/list/amane.md)(v1) crash30-14 の Symbol full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/10/09: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation を記録。cargo/決定性検査は slot 待ち。
- 2026/11/30/(utc+9)/07/10/21: [amane](agents/list/amane.md)(v1) crash31-15 の ES2022 iterator protocol 実装を記録。6 regressions 追加、targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/07/11/47: [amane](agents/list/amane.md)(v1) crash31-17 の full verification を記録。次の cargo slot で待機中。
- 2026/11/30/(utc+9)/07/12/08: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod prototype dispatch 修正を記録。GC/Date 回帰4件追加、gc_stress は slot 待ち。
- 2026/11/30/(utc+9)/07/12/18: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt Test262 follow-up を記録。coercion/grammar/prototype 修正、9 regressions 追加、再検証は slot 待ち。
- 2026/11/30/(utc+9)/07/12/53: [amane](agents/list/amane.md)(v1) crash30-21 の Proxy invariant 修正を記録し post-fix Cargo を再キュー。crash31-01 の Object/Reflect follow-up を記録、rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/15/04: [amane](agents/list/amane.md)(v1) crash31-18 の workdir 誤り修正を記録。focused TypedArray subclass test は slot 待ち。
- 2026/11/30/(utc+9)/07/15/51: [amane](agents/list/amane.md)(v1) crash31-15 の regression 修正と関連 suite 通過を記録。iterator_conformance 再ビルドは slot 待ち。
- 2026/11/30/(utc+9)/07/17/25: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 follow-up を記録。coercion/UTF-16/descriptor 修正、run_file build は slot 待ち。
- 2026/11/30/(utc+9)/07/17/35: [amane](agents/list/amane.md)(v1) crash31-09 の to_js_string API 誤用修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/20/41: [amane](agents/list/amane.md)(v1) crash31-13 の Date focused tests 通過を記録。full crate suite は slot 待ち。
- 2026/11/30/(utc+9)/07/21/22: [amane](agents/list/amane.md)(v1) crash31-07 の Object fallback follow-up を記録。focused test は slot 待ち。
- 2026/11/30/(utc+9)/07/21/34: [amane](agents/list/amane.md)(v1) crash31-06 の split(limit=0) 修正を記録。run_file rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/21/52: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect Test262 中間 delta を記録 (Proxy旧FAIL22件、Reflect17件解消)。regression suite 実行中。
- 2026/11/30/(utc+9)/07/22/30: [amane](agents/list/amane.md)(v1) crash31-05 の verification を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/23/40: [amane](agents/list/amane.md)(v1) crash31-03 の compile 修正を記録。combined verification は slot 待ち。
- 2026/11/30/(utc+9)/07/25/00: [amane](agents/list/amane.md)(v1) crash31-08 の collection build/test を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/26/24: [amane](agents/list/amane.md)(v1) crash31-19 の Atomics deviation manifest と7 tests が完了 (87481025)。focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/26/44: [amane](agents/list/amane.md)(v1) crash31-04 の language build/probes green と crash31-12 の Number/Math baseline/修正を記録。両方とも verification は slot 待ち。
- 2026/11/30/(utc+9)/07/27/32: [amane](agents/list/amane.md)(v1) crash31-15 の iterator protocol が完了 (fb55074f)。crash31-20 の manifest 2失敗を修正し、combined re-test/build は slot で実行中。
- 2026/11/30/(utc+9)/07/29/35: [amane](agents/list/amane.md)(v1) crash31-09 の run_file build 開始を記録。binary 完成後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/07/30/05: [amane](agents/list/amane.md)(v1) crash31-19 の deferred version check 完了を記録 (cargo/rustc 1.100.0)。最終 focused 7/7、full lib 431/431 green。
- 2026/11/30/(utc+9)/07/31/17: [amane](agents/list/amane.md)(v1) crash31-17 の tuple Builtin pattern 修正を記録 (04b49541)。2回目 full Cargo は slot で実行中。
- 2026/11/30/(utc+9)/07/31/56: [amane](agents/list/amane.md)(v1) crash31-06 の build 待機と crash31-14 の gc_stress 17/17 を記録。crash31-14 は Date/unit 確認中。
- 2026/11/30/(utc+9)/07/33/42: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 follow-up を記録。length/hole/species/Array.of 修正、5 regressions 追加、build は slot 待ち。
- 2026/11/30/(utc+9)/07/34/50: [amane](agents/list/amane.md)(v1) crash31-01 の has_property compile 修正を記録。rebuild は slot 待ち。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-21 の property split post-fix verification が完了。vm_property_split 9/9、full 919 passed / 13 failed (canonical と同じ13失敗)。
- 2026/11/30/(utc+9)/07/39/45: [amane](agents/list/amane.md)(v1) crash30-14 の regression 修正と final full suite を記録。cargo slot で実行中。
- 2026/11/30/(utc+9)/07/40/29: [amane](agents/list/amane.md)(v1) crash31-20 の修正後 build 成功を記録。manifest re-test は slot 待ち。
- 2026/11/30/(utc+9)/07/43/10: [amane](agents/list/amane.md)(v1) crash31-18 の class constructor prototype 前提確認を記録。subclass regression は slot 待ち。
- 2026/11/30/(utc+9)/07/44/26: [amane](agents/list/amane.md)(v1) crash31-06 の zig cache workaround を記録 (0cc5a0a4)。build retry は slot 待ち。
- 2026/11/30/(utc+9)/07/44/56: [amane](agents/list/amane.md)(v1) crash31-10 の Test262 reports/handoff 準備を記録。regression verification は slot 待ち。
- 2026/11/30/(utc+9)/07/45/37: [amane](agents/list/amane.md)(v1) crash31-12 の Builtin 型不一致修正を記録。full cargo check は slot 待ち。
- 2026/11/30/(utc+9)/07/46/00: [amane](agents/list/amane.md)(v1) crash31-03 の workdir 修正と combined verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/07/46/49: [amane](agents/list/amane.md)(v1) crash31-07 の focused 14/14、crash31-11 の BigInt +20 pass、crash31-05 の verification 待ちを記録。
- 2026/11/30/(utc+9)/07/47/26: [amane](agents/list/amane.md)(v1) crash31-08 の修正後 build を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/07/50/15: [amane](agents/list/amane.md)(v1) crash31-13 の Date full retry と crash31-20 の system gcc workaround を記録。WSL HOME read-only は環境要因。
- 2026/11/30/(utc+9)/07/58/15: [amane](agents/list/amane.md)(v1) crash31-02 の zig cache 修正と verification 再キューを記録。cargo slot 待ち。
- 2026/11/30/(utc+9)/08/04/30: [amane](agents/list/amane.md)(v1) 現在の ES2022 状況を記録: 未達成。統合 baseline 910/13、crash30 検証済み17件、crash31 検証済み2件+進行中17件、現行 HEAD の Test262 再評価は未実施。
- 2026/11/30/(utc+9)/08/06/32: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 9 gains/機能回帰なしを記録。timeout 再実行と Rust targeted test は継続、Zig linker は環境 blocker。
- 2026/11/30/(utc+9)/08/07/05: [amane](agents/list/amane.md)(v1) crash31-17 の tuple pattern 静的検証と3回目 full run を記録。Zig cache は /tmp、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/08/01: [amane](agents/list/amane.md)(v1) crash31-09 の gcc rebuild を記録。完了後に targeted/Test262 module delta を実行。
- 2026/11/30/(utc+9)/08/08/30: [amane](agents/list/amane.md)(v1) crash31-01 の writable /tmp Zig cache 再キューを記録。rebuild 後に最終 verification 予定。
- 2026/11/30/(utc+9)/08/09/12: [amane](agents/list/amane.md)(v1) crash31-04 の Test262 delta +9 pass/-9 fail を記録。実 regression なし、targeted Rust test は slot 待ち。
- 2026/11/30/(utc+9)/08/11/32: [amane](agents/list/amane.md)(v1) crash31-04 の targeted Rust test 再キューを記録。file-based log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/12/46: [amane](agents/list/amane.md)(v1) cargo slot の共有 /tmp/bin/cc race を process 専用 directory で修正。crash31-03/17/20 の再キュー状況を記録。
- 2026/11/30/(utc+9)/08/13/34: [amane](agents/list/amane.md)(v1) crash31-06 の combined verification commit c0040288 を記録。cargo slot 取得待ち。
- 2026/11/30/(utc+9)/08/14/14: [amane](agents/list/amane.md)(v1) crash31-09 の gcc build slot 内実行を記録。完了後に targeted/Test262 を実行。
- 2026/11/30/(utc+9)/08/16/14: [amane](agents/list/amane.md)(v1) crash31-11 の code changes 完了と cargo slot 待ちを記録。wrapper は bypass しない。
- 2026/11/30/(utc+9)/08/17/13: [amane](agents/list/amane.md)(v1) crash31-08 の slot 待ちと crash31-13 の isolated-cache full suite を記録。
- 2026/11/30/(utc+9)/08/19/43: [amane](agents/list/amane.md)(v1) crash31-05 の verification/Test262 delta run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-18/14 の writable Zig cache retry を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/08/22/50: [amane](agents/list/amane.md)(v1) crash31-02 の checkpoint 55833433 を記録。verification は cargo slot 待ち。
- 2026/11/30/(utc+9)/08/24/22: [amane](agents/list/amane.md)(v1) crash31-12 の toPrecision/MIN_VALUE bug 修正を記録。regression suite は slot で再実行中。
- 2026/11/30/(utc+9)/08/26/42: [amane](agents/list/amane.md)(v1) crash31-06 の String Test262 +175 pass/-175 fail を記録。borrow 修正済み、Rust suites は slot 待ち。
- 2026/11/30/(utc+9)/08/27/16: [amane](agents/list/amane.md)(v1) crash31-07 の verification 再キューを記録。worktree-local log、cargo slot 待ち。
- 2026/11/30/(utc+9)/08/29/17: [amane](agents/list/amane.md)(v1) crash31-09 の build green と targeted/Test262 module 実行を記録。
- 2026/11/30/(utc+9)/08/30/17: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver-binding 修正が完了 (044d44ee)。Date 10/10、full 921 passed / 4 failed、canonical Date 8件を解消。
- 2026/11/30/(utc+9)/08/31/55: [amane](agents/list/amane.md)(v1) crash31-04 の最終 targeted test 待機を記録。logs/summary は準備済み。
- 2026/11/30/(utc+9)/08/34/16: [amane](agents/list/amane.md)(v1) crash31-10 の Proxy/Reflect 修正が完了 (f1654de3)。新規5/5・既存Proxy14/14、Test262 旧FAIL Proxy22件/Reflect17件解消。
- 2026/11/30/(utc+9)/08/35/32: [amane](agents/list/amane.md)(v1) crash31-11 の diff review と build/test slot 待ちを記録。通過後に full regression/final Test262 を実行。
- 2026/11/30/(utc+9)/08/37/00: [amane](agents/list/amane.md)(v1) crash31-12 の regression 21/21 green を記録。Test262 post-fix run は slot 待ち。
- 2026/11/30/(utc+9)/08/38/13: [amane](agents/list/amane.md)(v1) crash31-20 の verification 16/16 green と両 example build 成功を記録。manifest generation は継続中。
- 2026/11/30/(utc+9)/08/38/58: [amane](agents/list/amane.md)(v1) crash31-17 の full 911 passed / 13 failed と exhaustive 1/1 を記録。pristine baseline と失敗集合を照合中。
- 2026/11/30/(utc+9)/08/40/33: [amane](agents/list/amane.md)(v1) crash31-02 の test helper compile error 修正を記録。verification は cargo slot で再キュー済み。
- 2026/11/30/(utc+9)/08/43/48: [amane](agents/list/amane.md)(v1) crash31-18 の debug run を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/08/46/46: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 pass 50->484 と namespace descriptor/[[Delete]] 修正を記録。targeted test 後に最終 rebuild。
- 2026/11/30/(utc+9)/08/50/10: [amane](agents/list/amane.md)(v1) crash31-05 の verification 待機を記録。cargo slot で実行待ち。
- 2026/11/30/(utc+9)/08/53/26: [amane](agents/list/amane.md)(v1) crash31-06 の最終 verification commit c399969f を記録。build/tests/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/08/56/06: [amane](agents/list/amane.md)(v1) crash31-20 の JSON defect 修正を記録。final verification/manifest regeneration は slot 待ち。
- 2026/11/30/(utc+9)/08/58/39: [amane](agents/list/amane.md)(v1) crash31-09 の最終 verification キューを記録。tests/rebuild/Test262 は1 slot で実行予定。
- 2026/11/30/(utc+9)/08/59/11: [amane](agents/list/amane.md)(v1) crash31-11 の shadowing 修正を記録。final build/tests/regression は slot 待ち。
- 2026/11/30/(utc+9)/09/04/06: [amane](agents/list/amane.md)(v1) crash31-04 の strict-language 修正が完了 (57e5b836)。Rust 14/14、Test262 +9 pass/-9 fail、full suite は Zig 環境 blocker で未完。
- 2026/11/30/(utc+9)/09/06/20: [amane](agents/list/amane.md)(v1) crash31-12 の builtin descriptor/fallback/format 修正を記録。verification は slot 待ち。
- 2026/11/30/(utc+9)/09/08/41: [amane](agents/list/amane.md)(v1) crash31-17 の Builtin metadata domain split が完了 (3dce8109)。split 911/13 vs pristine 910/13、失敗名完全一致、回帰なし。
- 2026/11/30/(utc+9)/09/13/07: [amane](agents/list/amane.md)(v1) crash31-07 の builtin own-property fallback が完了 (a0fa2388)。focused 14/14、full は baseline 13失敗のみ、Test262 実質 delta 0。
- 2026/11/30/(utc+9)/09/15/16: [amane](agents/list/amane.md)(v1) crash31-18 の dispatch 修正を記録。debug rerun は cargo slot で待機中。
- 2026/11/30/(utc+9)/09/16/53: [amane](agents/list/amane.md)(v1) crash31-03 の2回目修正と crash31-08 の最終 build/test 待機を記録。両方とも cargo slot で検証待ち。
- 2026/11/30/(utc+9)/09/18/39: [amane](agents/list/amane.md)(v1) crash31-02 の Test262/Rust verification 並列実行を記録。完了後に delta を報告。
- 2026/11/30/(utc+9)/09/19/29: [amane](agents/list/amane.md)(v1) crash31-14 の targeted suites green を記録。full-suite regression は slot 待ち。
- 2026/11/30/(utc+9)/09/21/07: [amane](agents/list/amane.md)(v1) crash31-02 の Array Test262 +30 net を記録。最終 Rust confirmation は slot 待ち。
- 2026/11/30/(utc+9)/09/25/18: [amane](agents/list/amane.md)(v1) crash31-11 の最終 verification キューを記録。rebuild 後に Test262 を再実行。
- 2026/11/30/(utc+9)/09/33/51: [amane](agents/list/amane.md)(v1) crash31-06 の at/concat dispatch 修正を記録 (dee310ac)。再検証は slot 待ち。
- 2026/11/30/(utc+9)/09/37/25: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch が完了 (17a82a87)。gc_stress 17/17、date 8/8、full suite は既存 Proxy 1件のみ。
- 2026/11/30/(utc+9)/09/42/35: [amane](agents/list/amane.md)(v1) crash31-02 の full suite コンパイル中を記録。logs は draft 済み、完了後に最終化。
- 2026/11/30/(utc+9)/09/43/10: [amane](agents/list/amane.md)(v1) crash31-12 の builtin hasOwnProperty 修正と crash31-18 の focused suite 待機を記録。両方とも cargo slot で検証中。
- 2026/11/30/(utc+9)/09/47/09: [amane](agents/list/amane.md)(v1) crash31-09 の最終 Rust/Test262 rerun を記録。両方 green 後に commit/report。
- 2026/11/30/(utc+9)/09/51/43: [amane](agents/list/amane.md)(v1) crash31-11 の最終 spec fixes を記録。現行 best 43/11/23、Symbol/@@toPrimitive 6件解消を狙う。
- 2026/11/30/(utc+9)/09/54/53: [amane](agents/list/amane.md)(v1) crash31-20 の resolution 修正と crash31-06 の String +185/-185 delta を記録。focused/最終 verification は slot 待ち。
- 2026/11/30/(utc+9)/09/55/53: [amane](agents/list/amane.md)(v1) crash31-02 の outdated legacy expectation 修正を記録。full suite 再実行は slot 待ち。
- 2026/11/30/(utc+9)/09/56/38: [amane](agents/list/amane.md)(v1) crash31-12 の最終 Test262 と crash31-18 の full suite を記録。両方とも cargo slot 待ち。
- 2026/11/30/(utc+9)/10/03/41: [amane](agents/list/amane.md)(v1) crash31-09 の Test262 485/218 (engine 182 / runner 35 / negative 1) を記録。targeted tests は slot 待ち。
- 2026/11/30/(utc+9)/10/04/17: [amane](agents/list/amane.md)(v1) crash31-08 の build/test/full suite を記録。cargo slot で待機中。
- 2026/11/30/(utc+9)/10/07/57: [amane](agents/list/amane.md)(v1) crash31-03 の3回目修正 61267564 を記録。最終 build/suites/Test262 は slot 待ち。
- 2026/11/30/(utc+9)/10/08/44: [amane](agents/list/amane.md)(v1) crash31-11 の BigInt conformance が完了 (81abfa7a)。Test262 +23 pass、Rust 41件 green、full suite は既知5 target のみ。
- 2026/11/30/(utc+9)/10/10/03: [amane](agents/list/amane.md)(v1) crash31-02 の Array conformance が完了 (9076b7fb)。Test262 +30 net、Rust 22/22、full suite は baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/22/07: [amane](agents/list/amane.md)(v1) crash31-09 の targeted assertion 修正を記録。最終 rerun は slot 待ち、通過後に full suite/commit。
- 2026/11/30/(utc+9)/10/24/35: [amane](agents/list/amane.md)(v1) crash31 統合候補の branch tip/runtime commit/overlap を audit。Date/GC、Iterator、Atomics から serial integration を開始する方針を記録。
- 2026/11/30/(utc+9)/10/25/19: [amane](agents/list/amane.md)(v1) merge guard が untracked temp を dirty と誤判定したため merge を拒否。source 変更なし。tracked diff のみを見る判定へ修正。
- 2026/11/30/(utc+9)/10/25/42: [amane](agents/list/amane.md)(v1) merge guard の自己 cmdlog 追記を dirty 判定から除外。source 変更なし。
- 2026/11/30/(utc+9)/10/26/08: [amane](agents/list/amane.md)(v1) merge helper のログを試行後書きへ変更。crash31-05 Promise 完了を記録 (Test262 +21 pass、新規11件 green)。
- 2026/11/30/(utc+9)/06/51/22: [crash31-14](agents/list/crash31-14.md)(v1) セッション開始の identity 登録・専用 memory 準備・WSL slot 確認を記録。baseline cargo test は Cargo.toml パス誤りで失敗、再実行は slot 待ち。
- 2026/11/30/(utc+9)/07/05/00: [crash31-14](agents/list/crash31-14.md)(v1) DateMethod を is_proto_method() に追加し、Date.prototype.* の receiver 経路を復旧。gc_stress に決定論的回帰 2件、vm.rs に date_values stale idx 直接検証 1件を追加。slot 待ちで検証は継続。
- 2026/11/30/(utc+9)/07/10/00: [crash31-14](agents/list/crash31-14.md)(v1) 回帰 test を強化 (GC 跨ぎの Date 値、live/dead side table エントリ)。cargo slot は他 agent で渋滞中、検証待ち。
- 2026/11/30/(utc+9)/07/20/00: [crash31-14](agents/list/crash31-14.md)(v1) cargo test --test gc_stress が 17 passed / 0 failed。`regression_date_value_does_not_leak_across_reused_idx` を含む全 Date 回帰が green。unit test + date suite の追加検証は slot 待ち。
- 2026/11/30/(utc+9)/07/50/00: [crash31-14](agents/list/crash31-14.md)(v1) unit `gc_prunes_stale_date_value_idxs` 1/1、canonical `date` suite 8/8 pass (旧 8 failed を解消)。全 suite 回帰確認は slot 待ち。zig キャッシュは ReadOnlyFileSystem 回避のため ZIG_GLOBAL_CACHE_DIR=/tmp を使用。
- 2026/11/30/(utc+9)/08/05/00: [crash31-14](agents/list/crash31-14.md)(v1) 全 suite 完了: 425 unit + 全 integration green。唯一の失敗 `proxy_own_keys_trap_drives_keys_values_entries_and_forin` は他 worktree の baseline と同一の既存失敗で、Date 変更とは無関係。push せず完了。
- 2026/11/30/(utc+9)/10/27/07: [amane](agents/list/amane.md)(v1) crash31-14 の DateMethod receiver dispatch/GC Date regression を serial merge。追記ログ conflict は両側保持で解決、統合ツリー検証は後続。
- 2026/11/30/(utc+9)/10/28/48: [amane](agents/list/amane.md)(v1) merge14 統合ツリーの GC/Date targeted verification を共有 cargo slot へキュー。2aa5f20 の検証結果は後続。
- 2026/11/30/(utc+9)/10/30/12: [amane](agents/list/amane.md)(v1) merge14 の runtime 一致を確認。crash31-13/15/19 の diff を review し、Date receiver binding -> Iterator -> Atomics の順で統合予定。
- 2026/11/30/(utc+9)/10/31/17: [amane](agents/list/amane.md)(v1) merge14 verification 初回ジョブが120秒 tool timeout で SIGTERM。source 変更なし、3600秒 timeout で再キュー。
- 2026/11/30/(utc+9)/10/31/25: [amane](agents/list/amane.md)(v1) crash31-20 の ES2022 Test262 manifest/negative validation が完了 (1e34c31e)。17/17、examples build OK、artifact hash/JSON を確認。engine semantics 変更なし。
- 2026/11/30/(utc+9)/10/31/40: [amane](agents/list/amane.md)(v1) crash31-06 の String ES2022 conformance が完了 (e1e0a705)。Test262 +185 pass/-185 fail、新規7/7・既存8/8、full は branch baseline 13失敗のみ。
- 2026/11/30/(utc+9)/10/32/04: [amane](agents/list/amane.md)(v1) crash31-20 manifest と crash31-06 String の最終検証/artifact 確認を記録するための commit。
- 2026/11/30/(utc+9)/10/32/41: [amane](agents/list/amane.md)(v1) crash31-20 の run_file negative observation と opt-in strict validation を review。既定 Test262 policy は不変、manifest hash/JSON 確認済み。
- 2026/11/30/(utc+9)/10/34/23: [amane](agents/list/amane.md)(v1) crash31-01 の Object/Reflect conformance が完了 (61334738)。focused 99/99、Test262 Object +422 pass、Reflect +27 pass、new fail 0。
- 2026/11/30/(utc+9)/10/34/47: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect 完了を記録。crash31-10 の Reflect.set は別実装で overlap するため、01 先行・10 は semantic conflict resolution 方針を確定。
- 2026/11/30/(utc+9)/10/35/44: [amane](agents/list/amane.md)(v1) crash31-13/15/19/01 の merge-tree conflict を予測。append log 4 file は両側保持 resolver、runtime conflict は停止方針を記録。
- 2026/11/30/(utc+9)/10/37/46: [amane](agents/list/amane.md)(v1) merge14 の統合検証が完了 (date 8/8、gc_stress 17/17、GC unit 1/1)。runtime 一致と初回 timeout 再実行解消を記録。
- 2026/11/30/(utc+9)/07/49/03: [crash31-13](agents/list/crash31-13.md) fixed canonical Date 8 failures: bind Builtin::DateMethod to receiver in Vm::get_member_recv (own fields + prototype chain); added date_methods_keep_their_receiver and es2022_deterministic_edges tests; updated date-time-conformance doc. Focused date suite 10/10 pass via crash30_cargo_slot.sh; full crate regression retry queued (first attempt hit transient zig cache link error).
- 2026/11/30/(utc+9)/07/49/21: [crash31-13](agents/list/crash31-13.md) commit 044d44ee on crash31/13-date-canonical (9 files, +154): receiver binding fix + 2 tests + doc + identity/log registration; no push.
- 2026/11/30/(utc+9)/08/29/22: [crash31-13](agents/list/crash31-13.md) verification (crash31-13): full crate suite 921 passed / 4 failed (43 targets) via crash30_cargo_slot.sh with isolated Zig cache; date 10/10 pass, canonical 8 fixed, no new regressions; remaining 4 failures are pre-existing canonical baseline targets.
- 2026/11/30/(utc+9)/10/38/29: [amane](agents/list/amane.md)(v1) crash31-13 の Date receiver binding を serial merge。追記4 file conflict は両側保持、merge14 dispatch との併存を確認。統合 Date suite は後続。
- 2026/11/30/(utc+9)/10/39/38: [amane](agents/list/amane.md)(v1) crash31-13 Date receiver binding を統合 (4d28d232)。date suite を共有 cargo slot で検証予定。
- 2026/11/30/(utc+9)/10/40/40: [amane](agents/list/amane.md)(v1) merge13 後の crash31-01/15/19/10 を merge-tree 予測。runtime auto-merge、Reflect.set は01/10の実装併存を統合後に確認する方針を記録。
- 2026/11/30/(utc+9)/10/44/46: [amane](agents/list/amane.md)(v1) crash31-01 runtime diff を事前 review。prototype/wrapper GC/descriptor を確認し、Reflect.set は crash31-10 実装を優先する統合方針、primitive coercion 2点を残存監査項目として記録。
- 2026/11/30/(utc+9)/11/14/32: [amane](agents/list/amane.md)(v1) crash31-02 Array runtime diff を review。species/hole/length を確認し、Array.of の this-constructor 未対応と length 安全弁を残存項目として記録。
- 2026/11/30/(utc+9)/11/16/41: [amane](agents/list/amane.md)(v1) merge13 の統合 date suite が10/10で完了。Date dispatch/receiver binding の併存を確認し、crash31-01 Object/Reflect 統合へ進む。


- 2026/11/30/(utc+9)/03/50/37: [shinonome](agents/list/shinonome.md)(v1) Starail runtime Object ES2022 残セマンティクス (branch object-remaining-conformance from a3720572): `Object.getOwnPropertyDescriptors` / `Object.fromEntries` を追加、ObjectCtor の ToObject ラッパ (side table + 各組み込み prototype)、ToPropertyDescriptor 検証、defineProperties の Symbol/非列挙対応、Object/Reflect の境界差、Proxy descriptor 完全化と不変条件を実装。`tests/object_es2022_conformance.rs` (19 tests, all green) 追加。ES2022 外の Object.groupBy (ES2024) / toSorted (ES2023) はスキップ。全テストで新規回帰なし (既存失敗のみ)。詳細: dev/bang-runtime/docs/object-es2022-conformance.md。

- 2026/11/30/(utc+9)/03/51/31: 訂正: Object ES2022 担当セッション名を [shinonome](agents/list/shinonome.md)(v1) から [tsukihana](agents/list/tsukihana.md)(v1) に改名 (既存 Supervisor と重複)。上書きした既存ファイルは HEAD から復旧。コード変更はなし。

- 2026/11/30/(utc+9)/06/00/49: [crash30-02](agents/list/crash30-02.md) object-remaining-conformance の merge-preview (7984edba) と両側保持の競合解消。object/descriptor 系 97 tests green、全 cargo は既存 date 8 失敗のみ。

- 2026/11/30/(utc+9)/07/25/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect ES2022 適合。ベースライン Object 1567 pass / 1760 fail / 84 skip、Reflect 41 pass / 49 fail / 63 skip。暗黙の Object.prototype 継承 (`lookup_proto`) / Reflect.set receiver / OrdinarySetPrototypeOf SameValue / Reflect 引数 TypeError / ToPropertyKey / Object.assign ToObject を修正。`tests/object_t262_semantics.rs` (9 tests) と分類レポートを追加。

- 2026/11/30/(utc+9)/10/22/00: [crash31-01](agents/list/crash31-01.md)(v1) Test262 Object/Reflect 最終検証完了。低メモリランナー同条件で Object 1567→1989 pass (1760→1338 fail、+422)、Reflect 41→68 pass (49→22 fail、+27)、skip 不変。暗黙の Object.prototype 継承 (`lookup_proto`) が最大レバレッジ (旧 Object 失敗の 684 件が `undefined is not a function`)。Reflect.set receiver / setPrototypeOf SameValue / 引数 TypeError / ToPropertyKey / Object.assign ToObject / Object.prototype の [[Prototype]]=null を修正。`tests/object_t262_semantics.rs` 9 件追加、focused Rust 99 passed / 0 failed。未修正ブロッカー: Proxy trap 例外の `false` 化とハーネス assert.throws の Test262Error 判定。詳細: dev/bang-runtime/docs/object-reflect-t262-crash31-01.md。push せず。
- 2026/11/30/(utc+9)/11/17/19: [amane](agents/list/amane.md)(v1) crash31-01 Object/Reflect conformance を serial merge。crash30-02 base/identity を含み、追記4 file conflict は両側保持。Date 修正との併存を確認、統合 Object/Reflect 検証は後続。
- 2026/11/30/(utc+9)/11/18/15: [amane](agents/list/amane.md)(v1) crash31-08 Collection (+273 pass) と crash31-12 Number/Math (+87 pass) の最終検証を記録。focused 9/9・23/23、full は各 branch baseline 失敗のみ。
- 2026/11/30/(utc+9)/11/18/41: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass/SAB view tracking が完了 (933e5161)。focused 8/8、lib 424/424、full は branch baseline Date 8失敗のみ。
- 2026/11/30/(utc+9)/11/18/54: [amane](agents/list/amane.md)(v1) crash31-01 を統合 (069aeec0)。Object/Reflect/descriptor focused suites を検証予定。crash31-08/12/18 の最終結果も記録。
- 2026/11/30/(utc+9)/11/19/59: [amane](agents/list/amane.md)(v1) merge01 の統合 Object/Reflect/descriptor suites が78/78で完了。crash31-10 Proxy/Reflect diff を reviewし、reflect_set/trap callability は採用、Reflect target 検査は01の Object 要求を保持する統合手順を記録。
- 2026/11/30/(utc+9)/07/26/01: [crash31-15](agents/list/crash31-15.md)(v1) Starail runtime ES2022 iterator protocol 残課題修正 (branch crash31/15-iterator-protocol、起点 fa1d97c3)。vm.rs に GetMethod / GetIterator / IteratorStep / IteratorClose の共通 helper を追加し、for-of・分割代入・yield*・async next を接続。next()/return() 結果の Object 検証、done の ToBoolean 解釈、呼出不可メソッドの catchable TypeError、空配列パターンの IteratorClose を実装。tests/iterator_conformance.rs に6件回帰追加 (17/17 green)。ES2025 Iterator helpers は未変更。詳細は dev/bang-runtime/docs/iterator-protocol-residual.md。
- 2026/11/30/(utc+9)/07/26/31: [crash31-15](agents/list/crash31-15.md)(v1) commit fb55074f (crash31/15-iterator-protocol): ES2022 iterator protocol residual fix recorded.
- 2026/11/30/(utc+9)/11/20/30: [amane](agents/list/amane.md)(v1) crash31-15 iterator protocol を serial merge。追記4 file conflict は両側保持、GetIterator/IteratorClose と Date/Object 変更の併存を確認。統合 iterator suite は後続。
- 2026/11/30/(utc+9)/11/20/59: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance が完了 (91750552)。targeted 43/43、Test262 +42 pass/-42 fail、残存は主に ES2022 対象外。
- 2026/11/30/(utc+9)/11/21/10: [amane](agents/list/amane.md)(v1) crash31-15 を統合 (9d30c4b7)。iterator/related 7 suites を検証予定。crash31-03 TypedArray/DataView 最終結果も記録。
- 2026/11/30/(utc+9)/11/21/39: [amane](agents/list/amane.md)(v1) crash31-03/18 の TypedArrayFrom/Of overlap を review。03->18の順で統合し、subclass construction と03の coercion/species 修正を併合する方針を記録。
- 2026/11/30/(utc+9)/11/22/17: [amane](agents/list/amane.md)(v1) merge15 の iterator/related 7 suites が86/86で完了。Date/Object/Reflect との回帰なし、crash31-19 Atomics 統合へ進む。
- 2026/11/30/(utc+9)/06/56/57: [crash31-19](agents/list/crash31-19.md)(v1) Atomics 系ドキュメントを `atomics-deviations.md` に統合 (正本)。`atomics-wait-semantics.md` を superseded とし `atomics-full.md` に正本参照を追記。許容逸脱 A/B/C/D/E/F/I の回帰テスト7件を追加 (ランタイム意味論変更なし)。検証は cargo slot 混雑のため再キュー中。
- 2026/11/30/(utc+9)/07/24/55: [crash31-19](agents/list/crash31-19.md)(v1) commit `87481025` の検証結果: focused `deviation_*` 7/7 pass、full lib 431 passed / 0 failed (cargo slot 経由、専用 target `/mnt/e/starail-target-crash31-19-atomics-deviation`)。新規 warning なし。
- 2026/11/30/(utc+9)/11/22/46: [amane](agents/list/amane.md)(v1) crash31-19 Atomics deviation manifest/tests を serial merge。runtime behavior 変更なし、追記4 file conflict は両側保持。統合 lib/focused 検証は後続。
- 2026/11/30/(utc+9)/11/23/15: [amane](agents/list/amane.md)(v1) crash31-19 を統合 (bca1e601)。full lib test をキューし、Atomics deviation と既存 merge の unit 回帰を確認予定。
- 2026/11/30/(utc+9)/11/24/10: [amane](agents/list/amane.md)(v1) merge19 の full lib が432/432で完了。remaining merge-tree を予測し、Proxy10/BigInt11/fallback07/TypedArray03 の runtime conflict を記録。
- 2026/11/30/(utc+9)/04/55/33: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03 専用記憶を作成し、proxy-remaining-conformance マージ検証の初期ログを記録
﻿# CHANGELOG
## 2026/11/30/(utc+9)/03/40/00 [kagetsu](agents/list/kagetsu.md) - proxy-remaining-conformance
- `src/vm.rs`: Proxy の IsCallable を target に依存 (再帰)、`typeof` 判定を `type_name` に統一、call/construct で非 callable target を明示 TypeError 化。
- `src/vm.rs`: getOwnPropertyDescriptor trap で ToPropertyDescriptor の get/set callable 検証を追加。`instanceof` を Proxy の [[GetPrototypeOf]] / [[Get]] 経由にし revocation で catch 可能な TypeError。
- `tests/proxy_remaining_conformance.rs` 新規追加 (7 tests)。`proxy_conformance` と合わせ 14/14 pass。既存失敗 13 件は起点 a3720572 と同一 (新規回帰なし)。
- `dev/bang-runtime/docs/proxy-remaining-conformance.md` 引継ぎメモ追加。起点 integration-round2 @ a3720572、branch proxy-remaining-conformance。push なし。
- commit `041afd1f`: 9 files changed, 324 insertions(+), 40 deletions(-). branch proxy-remaining-conformance (no push).
- 2026/11/30/(utc+9)/06/13/11: [crash30-03](agents/list/crash30-03.md)(v1) crash30-03: proxy-remaining-conformance を merge-preview 統合。4件のログ conflict を追記型で解消し、両 descriptor check (既存 invalid descriptor + source accessor callable) を保持。対象テストは proxy 14/14・descriptor 24/24・object 36/37 (1件は起点既知失敗)、full cargo も slot で検証
- 2026/11/30/(utc+9)/06/46/01: [crash31-10](agents/list/crash31-10.md)(v1) crash31-10: Test262 Proxy/Reflect ES2022 fixes. vm.rs: Reflect.set receiver (ES2022 9.1.9) via new Vm::reflect_set, set_prototype_of SameValue(V,current)->true, Proxy non-callable trap -> TypeError, Reflect.get/has/deleteProperty RequireObjectCoercible. New tests/proxy_reflect_es2022.rs (5 tests) + handoff doc. Build/test queued on shared cargo slot (not yet verified). base eb11825f, branch crash31/10-proxy-reflect-t262, no push.- 2026/11/30/(utc+9)/06/49/10: [crash31-10](agents/list/crash31-10.md)(v1) follow-up: Reflect.set step 4.d falls through to 9.1.9 step 5 receiver descriptor checks (accessor / non-writable receiver returns false). commit 6899d8fc; build/test still queued on shared slot.
- 2026/11/30/(utc+9)/07/55/00: [crash31-10](agents/list/crash31-10.md)(v1) Test262 Proxy/Reflect run recorded (reports/crash31-10): Proxy 213 pass / 74 fail / 24 skip, Reflect 36 pass / 54 fail / 63 skip. 22 Proxy + 17 Reflect prior FAIL cases resolved; fix test helper Rc borrow; retry verification via slot.
- 2026/11/30/(utc+9)/08/10/00: [crash31-10](agents/list/crash31-10.md)(v1) verification complete via shared slot: run_file build OK; proxy_reflect_es2022 5/5, proxy_conformance 7/7, proxy_remaining_conformance 7/7, object_reflect_conformance 19/20 (one pre-existing entries failure). Final handoff doc updated. no push.
- 2026/11/30/(utc+9)/11/27/12: [amane](agents/list/amane.md)(v1) crash31-10 Proxy/Reflect follow-up を serial merge。Object01 target 検査と Proxy10 reflect_set/trap callability を併合、未参照 reflect_set_value を削除。統合 suites は後続。
- 2026/11/30/(utc+9)/11/27/50: [amane](agents/list/amane.md)(v1) crash31-10 を統合 (310cb1b0)。Proxy/Reflect/Object 7 suites を検証予定。reflect_set と Object01 target 検査を併合。
- 2026/11/30/(utc+9)/11/29/19: [amane](agents/list/amane.md)(v1) merge10 の Proxy/Reflect/Object suites が80/80で完了。crash31-11 BigInt diff を reviewし、Object01 wrapper side table を優先、Function global 重複回避のため crash30/11 を先行統合する方針。
- 2026/11/30/(utc+9)/06/35/41: [crash30-11](agents/list/crash30-11.md)(v1) crash30 task 11: global Function / Function.prototype / 組込み関数の own name-length ディスクリプタ / builtin prototype 公開の基盤を実装。新規テスト7件 (7/7 green)。`cargo test -j 1 --no-fail-fast` は 917 passed / 13 failed (既存 baseline と一致、回帰なし)。
- 2026/11/30/(utc+9)/11/30/46: [amane](agents/list/amane.md)(v1) crash30-11 Function global/prototype を serial merge。Proxy/Function prototype-chain arm を併合、BigInt11 の minimal Function 重複を回避。統合 function suite は後続。
- 2026/11/30/(utc+9)/11/31/24: [amane](agents/list/amane.md)(v1) crash30-11 を統合 (724a9b87)。Function/builtin/Object/Proxy 5 suites を検証予定。BigInt11 の Function 重複を回避。
- 2026/11/30/(utc+9)/11/35/55: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance が完了 (f93f6ff8)。targeted 97/97、Test262 module pass 50->485、残存218件を分類。
- 2026/11/30/(utc+9)/11/38/28: [amane](agents/list/amane.md)(v1) Function11 統合失敗2件を修正し57/57で確認。Object.prototype tag を維持し Function.prototype builtin tag を先行返却、Builtin/Method own descriptor/ownKeys 経路を復旧。
- 2026/11/30/(utc+9)/03/28/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性作業開始 (branch bigint-conformance、起点 integration-round2 @ a3720572)。以降この名で記録する。
- 2026/11/30/(utc+9)/03/45/00: [kuzunoha](agents/list/kuzunoha.md)(v1) Starail runtime ES2022 BigInt 適合性完成 (branch bigint-conformance、起点 integration-round2 @ a3720572)。厳格 StringToBigInt / ToBigInt(ToPrimitive) / BigInt の符号・ゼロ規則 / `**` べき乗と負指数 RangeError / BigInt↔Number 正確比較 / asIntN/asUintN ToIndex と巨大 bits 対応 / BigInt.prototype.toString・valueOf・toLocaleString と descriptor 公開 / TypedArray・DataView 連携。tests/bigint_conformance.rs 19 件追加、cargo test lib 424 + integration 全件 green (5 ターゲットは起点と同一失敗で回帰なし)。低メモリ (CARGO_BUILD_JOBS=1 / CARGO_PROFILE_DEV_DEBUG=0 / CARGO_INCREMENTAL=0 / -j 1)。詳細は dev/bang-runtime/docs/bigint-conformance.md。
- 2026/11/30/(utc+9)/03/46/00: [kuzunoha](agents/list/kuzunoha.md)(v1) commit f3e09ca9 (BigInt conformance 実装 + 19 tests + docs + identity/logs)。push なし。
- 2026/11/30/(utc+9)/11/41/07: [amane](agents/list/amane.md)(v1) crash31-11 BigInt conformance を serial merge。Object01 wrapper side table を主にし、BigInt coercion/@@toPrimitive を併合。minimal Function を削除し BigInt prototype を full Function へ接続。
- 2026/11/30/(utc+9)/11/42/07: [amane](agents/list/amane.md)(v1) crash31-11 を統合 (6fcb770a)。BigInt/Function/Object/TypedArray 8 suites を検証予定。wrapper side table と full Function を併合。
- 2026/11/30/(utc+9)/11/46/18: [amane](agents/list/amane.md)(v1) BigInt11 ObjectCtor の余分な brace を削除。再検証は109 pass / 1 known baseline fail、新規回帰なし。typed_array_static_from_and_of は crash31-03 で解消予定。
- 2026/11/30/(utc+9)/04/59/10: [crash30-06(v1)] identity registered and dedicated memory prepared (commit d13e934c)
## 2026/11/30/(utc+9)/03/52/33 [kozue](agents/list/kozue.md) - array-conformance-remaining
- Starail runtime: `Array.from` / `Array.fromAsync` (async iterator + async mapfn + Promise reaction ステートマシン) を追加。
- Starail runtime: species を真の `Symbol.species` 優先へ改善、array-like 汎用 length 強制、live hole/iteration セマンティクス、sort/copyWithin/fill/reverse の端数処理を改善。
- `tests/array_conformance_remaining.rs` (8 tests) と `agents/docs/array-conformance-remaining.md` を追加。
- 検証: array_conformance 9/9 + array_conformance_remaining 8/8。全 suite の既存 5 目標失敗は起点と同一。
- commit hash は `git log` の最新エントリを参照 (通常どおり追記専用)。
- 2026/11/30/(utc+9)/05/13/16: [crash30-06(v1)] merge-preview array-conformance-remaining: resolved vm.rs species conflict (genuine Symbol.species + string-key fallback + constructor guard preserved) and append-only log conflicts (full HEAD history + kozue unique sections, LF restored)
- 2026/11/30/(utc+9)/05/26/52: [crash30-06(v1)] array_conformance_remaining targeted test 8/8 pass via crash30 build slot; species + constructor guard resolution verified (commit af25b5fe)
- 2026/11/30/(utc+9)/05/46/32: [crash30-06(v1)] verification via crash30 build slot: array_conformance 9/9 + array_conformance_remaining 8/8 pass; full cargo --no-fail-fast 13 failures exactly matching canonical baseline (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1), no new regressions
- 2026/11/30/(utc+9)/08/10/00: [crash31-02(v1)] setup + Test262 Array runner: crash31-02 identity/memory, test262-array.sh (Array + ArrayIteratorPrototype, ES2023+ toSorted/toReversed/toSpliced/with excluded via T262_EXCLUDE), common runner opt-in exclude support, baseline report 1396 pass / 1336 fail / 378 skip, failure classification doc (150 areas / root-cause triage).
- 2026/11/30/(utc+9)/09/10/00: [crash31-02(v1)] ES2022 Array semantics: ArraySetLength via arr.length assignment (ToUint32/ToLength + RangeError; growth uses holes), Array.of builtin, includes/find/findLast/findLastIndex visit holes via Get, ArraySpeciesCreate propagates Get errors and falls back to intrinsic %Array% instead of a shadowable global. New tests/array_t262_regressions.rs (5 tests). Test262 Array 1396/1336/378 -> 1426/1306/378 (+30 net, 31 fixed / 1 exposed). Array suites 9/9 + 8/8 + 5/5 pass via crash30 cargo slot with unique target. Commits 55833433, de89a32a.
- 2026/11/30/(utc+9)/09/40/00: [crash31-02(v1)] full cargo test -j 1 --no-fail-fast via crash30 slot: lib 424/424 green; only the 5 canonical baseline targets still fail (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1 = 13), no new regressions. Corrected outdated lib expectation (findLastIndex on a hole now 1 per ES2022). Final commit (logs + expectation) recorded by git log.
- 2026/11/30/(utc+9)/11/47/10: [amane](agents/list/amane.md)(v1) crash31-02 Array conformance を serial merge。Array.of/length/species/hole を統合、追記4 file conflict は両側保持。統合 Array/Object suites は後続。
- 2026/11/30/(utc+9)/11/47/54: [amane](agents/list/amane.md)(v1) crash31-02 を統合 (5b18f142)。Array/Object/Iterator 6 suites を検証予定。
- 2026/11/30/(utc+9)/11/49/19: [amane](agents/list/amane.md)(v1) Array02 の統合6 suites が78/78で完了。BigInt/Function/Object/Iterator との回帰なし、strict04 統合へ進む。
- 2026/11/30/(utc+9)/04/58/50: [crash30-10](agents/list/crash30-10.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。

## 2026/11/30/(utc+9)/02/40/00 [mizuho](agents/list/mizuho.md) - strict/eval/with worktree init

- 新規 worktree \strict-eval-with\ (base 2cdf30ab)。strict/eval/with 信義完善への準備。


## 2026/11/30/(utc+9)/03/20/00 [mizuho](agents/list/mizuho.md) - strict/eval/with semantics

- src/ast.rs / src/parser.rs: Stmt::With 追加、oxc WithStatement 変換。
- src/compiler.rs: with の early error (strict) と WithEnter/WithLeave 生成、delete <識別子> の strict early error、strict 継承 (compile_with_strict / compile_function_body)。
- src/vm.rs: オブジェクト環境レコード (with_obj) による Load/Store/Delete 解決、strict rguments.callee poison-pill、直接/間接 eval の strict 継承・非文字列 Identity・捕捉可能 SyntaxError。
- 	ests/strict_eval_with.rs 追加 (23 tests, 23 green)。docs/strict-eval-with.md 追加。
- 2026/11/30/(utc+9)/04/21/44: [shizuru](agents/list/shizuru.md)(v1) identity 訂正 (mizuho -> shizuru)。strict/eval/with conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/05/00/53: [crash30-10](agents/list/crash30-10.md)(v1) merge-preview `strict-eval-with` (shizuru / 7c7c98f2) onto `f986fe23`: resolve append-only log conflicts by keeping current base and appending theirs-only sections (Symbol/Iterator/Object.create/Generator retained); add `tests/strict_eval_with.rs`.
- 2026/11/30/(utc+9)/05/41/01: [crash30-10](agents/list/crash30-10.md)(v1) full cargo (slot, unique target): 933 passed / 13 failed — 13 failures are the known canonical baseline (date x8, gc_stress x1, object_reflect_conformance x1, test262_harness x2, typedarray_conformance x1); strict_eval_with 23/23 green, no regressions from merge.
- 2026/11/30/(utc+9)/06/41/00: [crash31-04](agents/list/crash31-04.md)(v1) identity 登録 (agentslist/cmdlog/memory) と初期セットアップ。
- 2026/11/30/(utc+9)/08/35/00: [crash31-04](agents/list/crash31-04.md)(v1) strict-language lane 実装: compiler.rs に strict early error validator (予約名/eval・arguments 束縛・重複仮引数、strict 継承)、with/eval 完了値、for-in/of per-iteration env の後始末を追加。tests/strict_language.rs (14 tests) と Test262 language 6 subsets の baseline/after レポート・分類を追加。pass 1465→1474 (+9)、新規 regression なし。
- 2026/11/30/(utc+9)/11/51/41: [amane](agents/list/amane.md)(v1) crash31-04 strict-language conformance を serial merge。Function/eval conflict を両側保持で解決し、strict early-error/completion を統合。統合 strict suites は後続。
- 2026/11/30/(utc+9)/11/52/37: [amane](agents/list/amane.md)(v1) crash31-04 を統合 (703ce251)。strict/eval/Function/Iterator 5 suites を検証予定。
- 2026/11/30/(utc+9)/11/53/49: [amane](agents/list/amane.md)(v1) strict04 の統合5 suites が69/69で完了。Function/eval/Iterator との回帰なし、fallback07 統合へ進む。
- 2026/11/30/(utc+9)/05/02/00: [crash30-12](agents/list/crash30-12.md)(v1) crash30 task 12 (object-prototype-fallback) 着手。base f986fe23。
- 2026/11/30/(utc+9)/06/30/03: [crash30-12](agents/list/crash30-12.md)(v1) Object literal の既定 Object.prototype フォールバックと null-prototype 境界を修正。組み込み関数値 (Builtin/Method) が Function/Object prototype へ到達するよう補完。focused test 9件追加。cargo test --no-fail-fast = 919 passed / 13 failed (13件は既知 baseline、新規回帰なし)。
- commit 01b11b7d: crash30-12 object-prototype-fallback (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/06/40/00: [crash31-07](agents/list/crash31-07.md)(v1) crash31 task 07 (object-fallback-t262) 着手。base crash30/12 @ 01b11b7d。
- commit a0fa2388: crash31-07 builtin function own-property fallback + Test262 Object/Function subset (自領域のみ、push なし)。
- 2026/11/30/(utc+9)/11/55/55: [amane](agents/list/amane.md)(v1) crash31-07 builtin own-property fallback を serial merge。wrapper/builtin own side table を併存、effective_proto/builtin_function_member を統合。統合 Object/Function suites は後続。
- 2026/11/30/(utc+9)/11/56/32: [amane](agents/list/amane.md)(v1) crash31-07 を統合 (573c2a22)。Object/Function/builtin 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/12/58: [amane](agents/list/amane.md)(v1) fallback07 の Builtin/Method Function surface を修正。user own property 限定早期 return、name/length/constructor、Object.prototype Method 束縛、既存 Method arm の fallback 委譲を復元し、Object.create.length 期待をES2022の2へ修正。6 suites 83/83で確認。
- 2026/11/30/(utc+9)/04/54/21: [crash30-05](agents/list/crash30-05.md)(v1) crash30 task 05 セッション初期セットアップ。identity/専用記憶/agentslist/cmdlog を追記 (既存の途中変更は保持)。

## 2026/11/30/(utc+9)/03/55/00 [yayoi](agents/list/yayoi.md)(v1) - number-math-conformance

- `gc.rs`: ES2022 の Math 全関数 / Number 静的・prototype メソッドの Builtin 追加、`name()` / `is_proto_method()` 更新。
- `vm.rs`: ToNumber 文字列解釈 (`Infinity` / `0x` 等) 改善と完全 ToNumber (`to_number_full`)、Math 全関数 (丸め / ±0 / NaN / Infinity / pow / hypot / imul / clz32 / fround / random 等)、Number 定数・静的メソッド・prototype メソッド (toString(radix)/toFixed/toExponential/toPrecision/valueOf)、ディスクリプタ公開、`new Number()` ラッパー、`Math[Symbol.toStringTag]`。
- `tests/number_math_conformance.rs` 新規追加 (13 tests、全 green)。全体回帰はベース既存の失敗のみ (date / gc_stress / object_reflect / test262_harness / typedarray)。
- 2026/11/30/(utc+9)/05/20/36: [crash30-05](agents/list/crash30-05.md)(v1) number-math merge の対象テスト 13/13 green を記録。全体 cargo (--no-fail-fast) を slot 経由で実行中。
- 2026/11/30/(utc+9)/05/25/17: [crash30-05](agents/list/crash30-05.md)(v1) number-math-conformance merge preview 完了。BigInt/Number ヘルパー併存を確認、4つの append-only ログ競合を両側保持で解消。対象 13/13 green、全体 923 passed / 13 failed (既存ベースラインと同一、新規失敗なし)。commit bea04c4f / 2a9ac5b6。

## 2026/11/30/(utc+9)/07/22/00 [crash31-12](agents/list/crash31-12.md)(v1) - Number/Math Test262

- Add `dev/bang-runtime/scripts/test262-number-math.sh` and
  `reports/test262-number-math.md` baseline: 398 pass / 214 fail / 55 skip on
  `built-ins/Number` + `built-ins/Math` (corpus 4e4505c3).
- `gc.rs`: add `GlobalIsFinite` / `GlobalIsNaN` builtins for the ES2022 global
  numeric helpers; `name` / `operation` mappings updated.
- `vm.rs`: synthesise own `name` / `length` descriptors for builtin functions
  (`builtin_length` table), fix non-configurable `delete`, initialise
  `Number.prototype.[[NumberData]]` to +0, bind global `parseInt` / `parseFloat`
  / `isFinite` / `isNaN`, fix `Number.MIN_VALUE` (2^-1074), `Number("+0x..")`,
  `Math.pow(±1, ±∞)`, `Math.round` edge cases, all-argument coercion in
  `Math.min` / `Math.max`, and exact significant-digit rounding plus argument
  validation in `toExponential` / `toPrecision`.
- `tests/number_math_conformance.rs`: add 8 Test262-derived regression tests.
- `reports/test262-number-math-classification.md`: baseline failure classes and
  out-of-scope ES2023+/runner-gap classification.

## 2026/11/30/(utc+9)/10/50/00 [crash31-12](agents/list/crash31-12.md)(v1) - verification

- Focused `number_math_conformance` 23/23 green (10 new tests).
- Test262 Number/Math final: 485 pass / 127 fail / 55 skip (baseline 398/214/55;
  +87 pass, -87 fail).
- Full cargo suite: 933 pass / 13 fail / 44 targets; 13 failures match base
  canonical set; no regressions.
- 2026/11/30/(utc+9)/12/16/00: [amane](agents/list/amane.md)(v1) crash31-12 Number/Math conformance を serial merge。BigInt/Number prototype/primitive を併合し、Builtin arity を Number/Math 補正+既存 fallback で統一。統合 suites は後続。
- 2026/11/30/(utc+9)/12/16/37: [amane](agents/list/amane.md)(v1) crash31-12 を統合 (1decc2d5)。Number/Math/Function/BigInt/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/24/44: [amane](agents/list/amane.md)(v1) Number12 の Builtin/Method descriptor name を function_name() へ統一し、null-prototype hasOwnProperty fallback と Builtin user property delete を修正。Function Promise 誤表示と fallback 3件を解消、5 suites 74/74で確認。

## 2026/11/30/(utc+9)/06/17/36 [crash30-16](agents/list/crash30-16.md) - crash30/16-string-utf16 (base f986fe23)

- String UTF-16 residual: String.prototype charAt/charCodeAt/codePointAt now coerce receiver via RequireObjectCoercible+ToString (custom toString respected) and position via ToNumber/ToIntegerOrInfinity (Symbol/BigInt TypeError, arrays/objects ToPrimitive); lone-surrogate code-unit paths preserved; fromCharCode/fromCodePoint argument coercion aligned. No ES2024 isWellFormed/toWellFormed.
- Builtin name/length: added Builtin::arity(); Value::Builtin/Value::Method expose name/length as non-writable, non-enumerable, configurable own data properties (incl. bound methods and Object.getOwnPropertyNames); Object.getOwnPropertyDescriptor routes these values through builtin_own_data.
- Tests: dev/bang-runtime/crates/starail-engine/tests/string_utf16_residual.rs (8 tests) all green. Full cargo test -j 1 --no-fail-fast: 13 failures in the same 5 baseline targets (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1) - no new regressions.
- Docs: dev/bang-runtime/docs/string-utf16-residual.md. All cargo via crash30 slot script with unique target /mnt/e/starail-target-crash30-16-string-utf16. No push.
- [2026/11/30/(utc+9)/06/18/04] commit 9a3f97f6 (crash30/16-string-utf16): crash30-16 String UTF-16 coercion / builtin name-length descriptors + 8 focused tests + identity/logs.

## 2026/11/30/(utc+9)/06/56/50 [crash31-06](agents/list/crash31-06.md) - session setup

- Registered identity crash31-06 (v1), self-intro `agents/list/crash31-06.md`, dedicated memory `.agents/memory/crash31-06.md`, append-only logs. Branch `crash31/06-string-t262` @ base `9a179c62`. Unique target `/mnt/e/starail-target-crash31-06-string-t262`; all cargo via crash30 slot. ES2024 isWellFormed/toWellFormed out of scope. No push.

## 2026/11/30/(utc+9)/07/17/05 [crash31-06](agents/list/crash31-06.md) - String ES2022 implementation (verification pending)

- String Test262 baseline captured with base-commit `run_file`: 521 pass / 619 fail / 83 skip. Failure classification recorded in `dev/bang-runtime/docs/string-t262.md`.
- Engine: String.prototype receiver coercion (RequireObjectCoercible + ToString, Symbol TypeError), UTF-16 code-unit semantics for at/startsWith/endsWith/pad*/repeat/trim*/split, ToIntegerOrInfinity/Symbol-safe numeric args, ToUint32 split limit, ES2022 builtin `length` values (fromCharCode 1, padStart/padEnd 1). ES2024 isWellFormed/toWellFormed untouched.
- Tests: new `tests/string_t262_semantics.rs` (7 tests); updated arity expectation in `tests/string_utf16_residual.rs`. Verification still queued on the crash30 cargo slot.

## 2026/11/30/(utc+9)/07/21/07 [crash31-06](agents/list/crash31-06.md) - split limit=0 guard

- `String.prototype.split` no longer injects a `[""]` element when the computed limit is 0 (ES2022 `lim = ToUint32(limit)`). Verification pending.

## 2026/11/30/(utc+9)/08/52/33 [crash31-06](agents/list/crash31-06.md) - argument ToString coercion + test expectation fixes

- `to_string_arg_units` now routes object arguments through ToPrimitive(hint string), so custom `toString` is honoured for String method arguments (spec ToString).
- Regression test rewritten to use `String.prototype.<m>.call(obj, ...)`; corrected endsWith endPosition and split-limit expectations. Full suite confirmed the 13 pre-existing baseline failures only (no new engine regressions).

## 2026/11/30/(utc+9)/09/32/50 [crash31-06](agents/list/crash31-06.md) - String.prototype at/concat call dispatch

- Added `StrAt` and `StrConcat` to `Builtin::is_proto_method()` so `String.prototype.at.call(s, i)` / `concat.call(s, ...)` route through `invoke_method` with an explicit receiver instead of falling through to `call_builtin` (which returned `undefined`).

## 2026/11/30/(utc+9)/10/22/37 [crash31-06](agents/list/crash31-06.md) - final verification

- Test262 String (final): 706 pass / 434 fail / 83 skip vs baseline 521 / 619 / 83 => +185 pass, -185 fail. Engine changes: receiver ToString coercion, UTF-16 code units, ToIntegerOrInfinity/ToUint32 argument coercion, ES2022 length descriptors, StrAt/StrConcat prototype-method dispatch. ES2024 isWellFormed/toWellFormed untouched.
- Full Rust suite: only the 13 pre-existing baseline failures remain (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1).
- 2026/11/30/(utc+9)/12/27/14: [amane](agents/list/amane.md)(v1) crash31-06 String conformance を serial merge。numeric helper と UTF-16/coercion helper を併合し、Builtin/Method surface を保持。統合 String suites は後続。
- 2026/11/30/(utc+9)/12/27/53: [amane](agents/list/amane.md)(v1) crash31-06 を統合 (214217f8)。String/Number/Function/Object 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/36/57: [amane](agents/list/amane.md)(v1) String06 primitive_method brace と重複 Builtin/Method arm を修正し、padStart/padEnd を function_length の1引数リストへ追加。trim.length 期待をES2022の1へ修正し、5 suites 59/59で確認。
- 2026/11/30/(utc+9)/04/59/00: [crash30-08](agents/list/crash30-08.md)(v1) セッション初期セットアップ。既存の部分 identity を保持したまま登録、専用記憶を作成、merge-preview 対象と制約を記録。

- 2026/11/30/(utc+9)/03/49/07: [kagetsu](agents/list/kagetsu.md) Starail runtime ES2022 async/await 残意味論実装 (branch async-await-remaining、起点 integration-round2 @ a3720572)。thenable assimilation in await、executor 例外の Promise reject 化 (外側 try への漏洩防止)、ネスト await、async function の非 constructible 化、Promise サブクラス species / `this` 対応を実装。tests/async_await_remaining.rs 20 件 green、424 unit ほか integration 全件 (既知失敗 12 件は起点と同一)。詳細は dev/bang-runtime/docs/async-await-remaining.md。
- 2026/11/30/(utc+9)/04/21/44: [sazanka](agents/list/sazanka.md)(v1) identity 訂正 (kagetsu -> sazanka)。async/await remaining conformance の既存同名登録と衝突したため、本 branch の identity を変更。
- 2026/11/30/(utc+9)/06/30/00: [crash30-08](agents/list/crash30-08.md)(v1) async-await-remaining の merge-preview を検証。対象テスト84件 + unit 424 件 green、全スイートは既知13件のみ失敗 (回帰なし)。

- 2026/11/30/(utc+9)/06/42/03: [crash31-05](agents/list/crash31-05.md)(v1) セッション初期セットアップ。identity 登録・専用記憶作成・Test262 Promise ベースライン (14 pass / 142 fail / 576 skip) と ES2022 失敗分類着手を記録。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) Test262 Promise/async ES2022 適合改善。capability (this/NewPromiseCapability)、combinator の直接 Invoke、thenable thenAction 保持、Promise メソッド独自プロパティ優先、builtin arity を修正。回帰 11 件追加。Test262 Promise 56->68 pass (同一ハーネス)、既知失敗以外の回帰なし。

- 2026/11/30/(utc+9)/08/40/00: [crash31-05](agents/list/crash31-05.md)(v1) 数値訂正: Test262 Promise は同一ハーネス baseline 56/208/468 -> 77/187/468 (+21 pass / -21 fail、FAIL->PASS 21 件、回帰 0)。
- 2026/11/30/(utc+9)/12/39/31: [amane](agents/list/amane.md)(v1) crash31-05 Promise conformance を serial merge。Builtin/Method property を統合 helper へ統一し、Promise capability/combinator/thenable を併合。統合 Promise suites は後続。
- 2026/11/30/(utc+9)/12/40/09: [amane](agents/list/amane.md)(v1) crash31-05 を統合 (2271788b)。Promise/async/Function 6 suites を検証予定。
- 2026/11/30/(utc+9)/12/44/53: [amane](agents/list/amane.md)(v1) Promise05 の内部 Promise arity を builtin_length へ統合。executor/combinator element の length 0 を修正し、6 suites 72/72で確認。
- 2026/11/30/(utc+9)/06/32/42: [crash30-13](agents/list/crash30-13.md)(v1) Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry の prototype メソッドを own 非列挙データプロパティとして公開。WeakRef/Finalization builtin を is_proto_method に追加し .call/.apply を対応。フォーカス14件 + 回帰444件通过 (date.rs 8件は事前失敗)。

- [2026/11/30/(utc+9)/07:24/00] [crash31-08](agents/list/crash31-08.md) collection Test262 baseline (244/533/112) + ES2022 fixes (descriptors/iterator/weak) + 10 regressions (build pending)

- [2026/11/30/(utc+9)/10/25/00] [crash31-08](agents/list/crash31-08.md) collection Test262 final 517/372/0 (+273/-161/-112); ES2022 descriptors/iterator/weak semantics + 10 regressions + isConstructor harness + runner fix (no push)
- 2026/11/30/(utc+9)/12/46/51: [amane](agents/list/amane.md)(v1) crash31-08 Collection conformance を serial merge。String/共通/Collection arity を f64 で統合し、統合 helper/descriptor/has_property を保持。統合 Collection suites は後続。
- 2026/11/30/(utc+9)/12/47/40: [amane](agents/list/amane.md)(v1) crash31-08 を統合 (baedfdee)。Collection/MapSet/builtin/Function/Promise と isConstructor を検証予定。
- 2026/11/30/(utc+9)/12/53/22: [amane](agents/list/amane.md)(v1) Collection08 arity brace と MapSet/WeakMapSet length を修正し、50/50 + is_constructor 1/1で確認。重複 Builtin/Method arm も除去。
- 2026/11/30/(utc+9)/04/58/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 parallel trial task 01: pending branch `modules-namespace-conformance` (f22b1bb5 / 84515421) を `crash30/01-modules-namespace` (base f986fe23) へ merge preview。共有 append-only ログ (agents-log / agentslist / cmdlog) のコンフリクトを両側保持で解消、vm.rs は自動マージで双方の変更 (star-export 順序入替 + @@toStringTag フラグ) を維持。低メモリ build slot 経由で modules_namespace_conformance 対象テストと全体 cargo を検証。詳細は本文ログ参照。
- 2026/11/30/(utc+9)/05/36/00: [crash30-01](agents/list/crash30-01.md)(v1) crash30 task 01 検証完了。低メモリ build slot (CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-01-modules-namespace) で `cargo test -j 1 --test modules_namespace_conformance` 14/14、`--test modules` 60/60、`--test dynamic_import` 13/13、全体 `cargo test -j 1 --no-fail-fast` は 924 passed / 13 failed / 5 binaries。失敗13件は親が記録した base 141fc537 の既存失敗 (date 8 / gc_stress 1 / object_reflect_conformance 1 / test262_harness 2 / typedarray_conformance 1) と完全一致し、親910件からの+14は本件の新規テスト14件。新規回帰なし。
- 2026/11/30/(utc+9)/06/41/30: [crash31-09](agents/list/crash31-09.md)(v1) identity setup on crash31/09-modules-t262 (base crash30/01-modules-namespace @ 163a00d0). No engine change.
- 2026/11/30/(utc+9)/07/16/00: [crash31-09](agents/list/crash31-09.md)(v1) WIP: Test262 module runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic fixes + regressions. Build/test pending on cargo slot.
- 2026/11/30/(utc+9)/10/26/00: [crash31-09](agents/list/crash31-09.md)(v1) Test262 module-code runner fixture resolution + engine/runtime-artifact split + ES2022 namespace exotic/early-error fixes + regressions. Targeted 97 green; full suite 13 pre-existing failures unchanged; Test262 pass 50->485, skip 598->52. No push.
- 2026/11/30/(utc+9)/12/55/09: [amane](agents/list/amane.md)(v1) crash31-09 Modules conformance を serial merge。namespace exotic descriptor/define を追加し、Builtin/wrapper 経路を保持。統合 module suites は後続。
- 2026/11/30/(utc+9)/12/55/43: [amane](agents/list/amane.md)(v1) crash31-09 を統合 (5ee664ff)。module/namespace/strict 5 suites を検証予定。
- 2026/11/30/(utc+9)/12/56/47: [amane](agents/list/amane.md)(v1) Modules09 の統合5 suites が111/111で完了。namespace/Builtin/wrapper の回帰なし、TypedArray03 統合へ進む。
- 2026/11/30/(utc+9)/04/59/30: [crash30-09](agents/list/crash30-09.md)(v1) initial setup: identity, dedicated memory, cmdlog/agentslist/changelog entries for crash30 ID 09.
- 2026/11/30/(utc+9)/03/54/00: [yukina](agents/list/yukina.md)(v1) ES2022 TypedArray/DataView 残り準拠 (branch `typedarray-remaining-conformance` from `integration-round2` @ `a3720572`): prototype accessor descriptors, integer-index exotic semantics, detached/resizable buffers, species for slice/subarray/map/filter/ArrayBuffer.slice, DataView offsets. Added `tests/typedarray_remaining.rs` (9 tests, all green). Details: `dev/bang-runtime/docs/typedarray-remaining-conformance.md`.
- 2026/11/30/(utc+9)/03/56/00: commit `3a8b0bed` (11 files, +805/-41) recorded for the above TypedArray/DataView conformance work.
- 2026/11/30/(utc+9)/05/01/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview of typedarray-remaining-conformance: code auto-merged clean, shared append-only logs conflicted and resolved by appending only unique incoming lines.
- 2026/11/30/(utc+9)/05/08/00: [crash30-09](agents/list/crash30-09.md)(v1) merge preview commit: typedarray-remaining-conformance auto-merged in vm.rs/gc.rs/tests/docs; append-only log conflicts resolved by keeping current-base lines and appending incoming unique lines. BigInt conversion path unchanged. Test verification in progress.
- 2026/11/30/(utc+9)/05/26/00: [crash30-09](agents/list/crash30-09.md)(v1) targeted verification of merge b107048c: 9+5+12+11+8 integration tests and 16 atomics unit tests all green; BigInt conversion regressions preserved.
- 2026/11/30/(utc+9)/05/41/00: [crash30-09](agents/list/crash30-09.md)(v1) full cargo verification: 919 passed / 12 failed in 4 documented pre-existing suites (date/gc_stress/object_reflect_conformance/test262_harness); no new regressions from typedarray merge.

## 2026/11/30/(utc+9)/06/52/00 [crash31-03](agents/list/crash31-03.md)

- Add ES2022 TypedArray residual fixes (ToIndex truncation, NewTarget prototype selection) + 6 Rust regressions; report doc. Verification pending.

## 2026/11/30/(utc+9)/11/00/00 [crash31-03](agents/list/crash31-03.md)

- Final verification: all 5 TypedArray suites green; Test262 TypedArray category 461 pass / 413 fail / 1853 skip (+42/-42 vs pre-fix). Report updated with ES2022 classification and blockers.
- 2026/11/30/(utc+9)/12/58/22: [amane](agents/list/amane.md)(v1) crash31-03 TypedArray/DataView conformance を serial merge。prototype-method 一覧を TypedArray/ArrayBuffer と Date/Intl 併存で統合。misslog 両側報告を保持。統合 suites は後続。
- 2026/11/30/(utc+9)/12/58/55: [amane](agents/list/amane.md)(v1) crash31-03 を統合 (236de7da)。TypedArray/DataView/Date/GC 7 suites を検証予定。
- 2026/11/30/(utc+9)/13/00/08: [amane](agents/list/amane.md)(v1) TypedArray03 の統合7 suites が70/70で完了。Date/GC/prototype dispatch の回帰なし、TypedArray18 統合へ進む。

## 2026/11/30/(utc+9)/07/20/00 [crash31-18](agents/list/crash31-18.md)

- TypedArray.from/of: subclass receiver を func_super / [[Prototype]] で解決し、`new C(len)` (TypedArrayCreate) で生成するように変更。
- growable SharedArrayBuffer: length 引数なしの view を length-tracking とし、grow 時に length/byteLength と Atomics 用 SharedView.elements を追従。grow の戻り値を undefined に修正。Float16 は対象外。
- 回帰テスト `tests/typedarray_subclass_residual.rs` (8 tests) と記録を追加。

## 2026/11/30/(utc+9)/09/15/00 [crash31-18](agents/list/crash31-18.md)

- fix: gc.rs `is_proto_method` に `TypedArrayFrom` / `TypedArrayOf` を追加し、receiver 付き経路へ流す (全 from/of 回帰テスト green)。
- focused `typedarray_subclass_residual` 8/8 PASS、full crate は従来の Date 8件のみ失敗。
- SAB grow の戻り値変更は既存 unit test との互換のため取り消し (view tracking は維持)。
- 2026/11/30/(utc+9)/13/02/09: [amane](agents/list/amane.md)(v1) crash31-18 TypedArray subclass を serial merge。track_length に統一し、subclass constructor と SAB grow view tracking を併合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/02/50: [amane](agents/list/amane.md)(v1) crash31-18 を統合 (ffd7743b)。subclass/TypedArray/Date/GC 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/04/03: [amane](agents/list/amane.md)(v1) TypedArray18 の統合6 suites が65/65で完了。subclass/SAB/Date/GC の回帰なし、Test262 manifest20 統合へ進む。
- [2026/11/30/(utc+9)/06/43/51] [crash31-20](agents/list/crash31-20.md)(v1) crash31 task 20 (t262-manifest-negative) started at base fa1d97c3; identity registered, scope = ES2022 manifest + negative validation, no engine semantics change.
- [2026/11/30/(utc+9)/06/50/00] [crash31-20](agents/list/crash31-20.md)(v1) ES2022 Test262 manifest module + generator binary + staged negative observation added; runner strict-negative validation is opt-in. No engine semantics change.
- [2026/11/30/(utc+9)/07/05/00] [crash31-20](agents/list/crash31-20.md)(v1) commit 7c30b02c: ES2022 Test262 manifest module / generator / negative observation / opt-in strict runner validation / report skeleton. cargo verification queued on shared slot; no push.
- [2026/11/30/(utc+9)/07/15/00] [crash31-20](agents/list/crash31-20.md)(v1) first unit run 14 pass / 2 fail (scope denylist gating, uncaught-error prefix); both fixed in test262_manifest.rs, re-test queued via slot. No engine semantics change.
- [2026/11/30/(utc+9)/07/48/00] [crash31-20](agents/list/crash31-20.md)(v1) WSL home read-only broke the shared zig cc wrapper (cache ReadOnlyFileSystem + clang bus error); re-test via same slot with system gcc on PATH. Environment issue only, no engine/source change.
- [2026/11/30/(utc+9)/07/55/00] [crash31-20](agents/list/crash31-20.md)(v1) verification green: 16/16 manifest+negative unit tests, examples build via slot with system gcc. Manifest generation from corpus 2a1ade3 in progress.
- [2026/11/30/(utc+9)/08/05/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: first manifest artifact had a double-comma JSON defect (stable hash but invalid JSON). Fixed with regression assertion; regenerating. Old hash 9fca3b41... superseded.
- [2026/11/30/(utc+9)/08/15/00] [crash31-20](agents/list/crash31-20.md)(v1) self-reported: 22 module tests wrongly flagged unknown-phase because Test262 `resolution` phase was missing from the allowlist; added it with a unit test and regenerated manifest. Hash superseded again.
- [2026/11/30/(utc+9)/08/30/00] [crash31-20](agents/list/crash31-20.md)(v1) task complete: 17/17 tests green, frozen ES2022 manifest published (hash f2cf3112..., 47463 in-scope / 36535 runnable / 17560 skip reasons / 4278 negative / 0 invalid), report written. No engine semantics change, no push.
- [2026/11/30/(utc+9)/08/32/00] [crash31-20](agents/list/crash31-20.md)(v1) commits: 7c30b02c (manifest/negative module + generator + runner opt-in + identity), 3bc83e1a (frozen manifest hash f2cf3112 + 17/17 verification + report). No push.
- 2026/11/30/(utc+9)/13/05/27: [amane](agents/list/amane.md)(v1) crash31-20 Test262 manifest を serial merge。run_file module/negative usage を併存し、manifest generator/observation/strict validation を統合。engine semantics 変更なし。
- 2026/11/30/(utc+9)/13/06/05: [amane](agents/list/amane.md)(v1) crash31-20 を統合 (c3808f30)。manifest unit と t262_manifest/run_file build を検証予定。
- 2026/11/30/(utc+9)/13/07/11: [amane](agents/list/amane.md)(v1) manifest20 の unit 17/17 と examples build が完了。残り crash30 候補の洗い出しへ進む。
- 2026/11/30/(utc+9)/13/08/06: [amane](agents/list/amane.md)(v1) 残り crash30-07/15/18/21 と crash31-17 を audit。class-private->async-generator->RegExp->property split の順で統合し、GC split は最後に判断。
- 2026/11/30/(utc+9)/04/58/45: [crash30-07](agents/list/crash30-07.md)(v1) identity 設定 (自己紹介・agentslist・専用記憶) と merge preview 記録を追加。前回 MISSTEP の未 commit ログ差分を保持して commit する。
- 2026/11/30/(utc+9)/03/45/00: [kotori](agents/list/kotori.md)(v1) Starail runtime ES2022 class private elements (branch `class-private-elements` from `integration-round2` @ `a3720572`): `vm.rs` で public/private instance field を `InstanceFieldInit` の宣言順リストへ統合し、`#v = 7; f = this.#v;` を修正。`compiler.rs` で入れ子 class の private name 保持変数へ `DeclareVar` を追加し ReferenceError を修正。新規 `tests/class_private_elements.rs` (20 tests, all green) と `docs/class-private-elements.md`。full cargo test の失敗は起点と同一で新規回帰なし。`strict-eval-with` は未変更。
- 2026/11/30/(utc+9)/05/27/00: [crash30-07](agents/list/crash30-07.md)(v1) `class-private-elements` (e993ff0c) を f986fe23 へ 3-way merge。追記専用ログ 3 ファイルのみ conflict し ours+theirs 追記で解決、コード側は auto-merge clean。strict/generator 操作の焦点 tests 5 件を追加し `class_private_elements` 25/25、`function_class_conformance` 15/15、`generator_async_conformance` 8/8 green を確認。slot script + 専用 target を使用、push なし。
- 2026/11/30/(utc+9)/06/03/51: [crash30-07](agents/list/crash30-07.md)(v1) full `cargo test -j 1 --no-fail-fast` を slot 経由で完了。935 passed / 13 failed (date 8 / gc_stress 1 / object_reflect 1 / test262_harness 2 / typedarray 1)。13 失敗は baseline と同一で新規回帰なし (baseline 910 + 新規 25 = 935)。
- 2026/11/30/(utc+9)/13/08/45: [amane](agents/list/amane.md)(v1) crash30-07 class-private を serial merge。strict/generator private scope を統合、追記4 file conflict は両側保持。統合 class suite は後続。
- 2026/11/30/(utc+9)/13/09/27: [amane](agents/list/amane.md)(v1) crash30-07 を統合 (ef1b39b7)。private/strict/generator/class 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/10/43: [amane](agents/list/amane.md)(v1) class-private07 の統合4 suites が62/62で完了。private/strict/generator/class の回帰なし、async-generator18 統合へ進む。
- 2026/11/30/(utc+9)/05/22/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `45bd234a` — async generator の yield 値 auto-await と yield* over async iterables を実装 (AwaitAsyncGen / LoadAsyncResult / MakeIter asyncIterator 優先)、テスト5件と設計メモを追加。検証は cargo slot 待ちで継続。
- 2026/11/30/(utc+9)/06/30/00: [crash30-18](agents/list/crash30-18.md)(v1) commit `e893b80e` — AwaitAsyncGen を自己完結型へ改訂 (fulfilled は同期解決、pending のみ中断)、async iterator は ForeignIter で包まず保持、async generator の .throw() は pending_throw 注入方式へ。検証: cargo check 0 error、full cargo test で新規 5/5・lib 424/424・generator_async_conformance 8/8 pass、既知 13 failures のみ (新規回帰なし)。
- 2026/11/30/(utc+9)/13/12/24: [amane](agents/list/amane.md)(v1) crash30-18 async-generator を serial merge。async iterator 優先と iter_get_method 検査を併合し、auto-await/yield*/throw protocol を統合。統合 suites は後続。
- 2026/11/30/(utc+9)/13/13/15: [amane](agents/list/amane.md)(v1) crash30-18 を統合 (a300ba86)。async-gen/generator/iterator/Promise 4 suites を検証予定。
- 2026/11/30/(utc+9)/13/14/16: [amane](agents/list/amane.md)(v1) async-generator18 の統合4 suites が41/41で完了。iterator/Promise の回帰なし、RegExp15 統合へ進む。

## 2026/11/30/(utc+9)/06/42/46 [crash30-15](agents/list/crash30-15.md)

- feat(regexp): ES2022 residual conformance (dotAll code units, ctor return, descriptors, legacy exec Array)
- test(regexp): add 9 focused ES2022 residual regressions
- docs(regexp): record residual fixes and verification in dev/bang-runtime/docs/regexp-es2022-residual.md
- 2026/11/30/(utc+9)/13/15/38: [amane](agents/list/amane.md)(v1) crash30-15 RegExp residual を serial merge。RegExp flag getter/constructor と Number/TypedArray 経路を併合。統合 RegExp suites は後続。
- 2026/11/30/(utc+9)/13/16/32: [amane](agents/list/amane.md)(v1) crash30-15 を統合 (c311753d)。RegExp/String/Proxy 6 suites を検証予定。
- 2026/11/30/(utc+9)/13/17/46: [amane](agents/list/amane.md)(v1) RegExp15 の統合6 suites が62/62で完了。property/GC structural splits は conflict リスクと ES2022 必要性から defer、統合 HEAD の full regression へ進む。
- 2026/11/30/(utc+9)/13/18/20: [amane](agents/list/amane.md)(v1) 統合 HEAD の full Cargo regression をキュー。branch-local 改善は統合結果と混同せず、fresh Test262 前に failure set を確定する。
- 2026/11/30/(utc+9)/13/43/11: [amane](agents/list/amane.md)(v1) 統合 full regression の6失敗を修正。Array.fromAsync GC root、Bound Method 期待、GC 閾値、SAB ToIndex 期待、harness Symbol/Test262Error を訂正し focused 4/4。full retry 予定。
- 2026/11/30/(utc+9)/13/43/52: [amane](agents/list/amane.md)(v1) full regression retry をキュー。harness 12件と full suite を d8852899 で再検証する。
- 2026/11/30/(utc+9)/13/49/41: [amane](agents/list/amane.md)(v1) 統合 full regression が0 failure (harness 12/12、lib 449/449、全 integrations green)。fresh Test262 core11+追加 categories をキュー。
- 2026/11/30/(utc+9)/14/26/38: [amane](agents/list/amane.md)(v1) fresh Test262 の継続状態を記録し、frozen policy と ES2022 evidence checklist の read-only audit を2体起動。ES2022 claim は保留。\n- 2026/11/30/(utc+9)/14/31/26: [amane](agents/list/amane.md)(v1) 一時 failure triage の Modules raw failure 過少集計を報告。runtime/fresh Test262/full regression への影響なし。修正は指示待ち。\n- 2026/11/30/(utc+9)/19/12/12: [amane](agents/list/amane.md)(v1) fresh Test262 全23カテゴリを公開。ES2022 in-scope evaluated union は9562 pass / 5682 fail / 2333 skip（54.40%、skip 13.27%、manifest coverage 37.03%）。full Cargo 0 failed。runner/strict-negative/coverage blocker により ES2022 は未達成。ES2022.md と監査文書を更新。\n
- 2026/11/30/(utc+9)/20:35:37: [amane-perf](agents/list/amane-perf.md)(v1) performance session initialized in `E:/starail/worktrees/es2022-performance` (branch `es2022-performance`, base `integration-round2` @ `0116944e`). Registered identity, initialized dedicated memory, and began benchmark/profiling support inspection. No runtime changes yet.

- 2026/11/30/(utc+9)/20:45:00: [amane-perf](agents/list/amane-perf.md)(v1) completed the user-authorized, append-only CRLF repair for initialization logs. cmdlog.md passes encoding checks; CHANGELOG.md retains only its pre-existing U+0080 warning. Historical content was not rewritten.

- 2026/11/30/(utc+9)/20:45:00: [amane-perf](agents/list/amane-perf.md)(v1) committed performance-session initialization as 8518dcd. No push. Existing benchmark/profiling support was absent; controlled corpus creation started.

- 2026/11/30/(utc+9)/20:50:00: [amane-perf](agents/list/amane-perf.md)(v1) added a deterministic performance corpus and JSONL harnesses for parse/compile, property access, calls, arrays/strings, RegExp, Promise/microtasks, GC, Test262 binary startup, and shell-runner startup. Controlled baseline medians: 0.738 / 1777.398 / 1835.292 / 2632.712 / 144.086 / 161.119 / 407.135 ms; Test262 startup 100.877 ms (binary) and 659.725 ms (runner).

- 2026/12/01/(utc+9)/01/08/53: [amane-perf](agents/list/amane-perf.md) verified perf worktree optimization: GC free-index reuse + borrowed array length/get accessors in starail-engine; focused regressions 3/3 pass; full cargo regression 70 suites/1275 passed/0 failed; measurements and rollback documented in agents/docs/es2022-performance.md. No ES2022 claim, no push.
- 2026/12/01/(utc+9)/04/59/04: [amane](agents/list/amane.md)(v1) `es2022-performance` を統合。\\n
- 2026/12/01/(utc+9)/05/07/18: [amane](agents/list/amane.md)(v1) Wave 1 統合後の full Cargo regression 0 failed。\\n
- 2026/12/01/(utc+9)/06/21/52: [amane](agents/list/amane.md)(v1) fresh same-policy Test262 coverage wave1 再評価を記録。\\n
- 2026/12/01/(utc+9)/20/35/16: [amane](agents/list/amane.md)(v1) crash32 Wave 2 を統合し、full Cargo regression 0 failed。\\n
- 2026/12/01/(utc+9)/21/44/10: [amane](agents/list/amane.md)(v1) Wave 2 後 fresh Test262 coverage wave1 再評価を記録。\\n
- crash32-06: strict negative validation now requires exact phase/error-class match; parse observations are SyntaxError; runner no longer has an approximate pass; docs updated.

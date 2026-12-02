# agentslist

エージェント固有名の登録場。追記のみ。重複禁止。
新規作成は新エージェントが[name](v1)を追記する。
引継ぎは新エージェントが `[旧名](v旧) → [新名](v新)` を追記する。
## 2026/10/05/(utc)/03/45/00 [main](v1) → [hirune](v2)
- [hirune](v2): 環境構築・記録担当。以降この名で記録する。
## 2026/10/05/(utc)/11/24/00 [hirune](v2) → [suzune](v3)
- [suzune](v3): 独自言語lang構築担当。作業領域は `projects/software/lang/`。以降この名で記録する。
## 2026/10/05/(utc)/17/21/00 [natsune](v1)
- [natsune](v1): RustとGoを使用したJS・TSランタイム構築担当。作業領域は `projects/software/runtime/`。以降この名で記録する。
## 2026/10/06/(utc)/01/01/38 [haru](v1) 新規
- [haru](v1): RPIメンテナンス担当。natsune(v4)とは別セッションで作業。以降この名で記録する。
## 2026/10/06/(utc)/01/40/00 [tsukuyomi](v1) 新規
- [tsukuyomi](v1): `internet/` 実装担当 (LAN=STA+AP/DHCP/NAT と DNS=DomainNetworkService)。haru(v1)とは別セッションで作業。以降この名で記録する。
## 2026/10/07/(utc)/03/22/01 [suzune](v3) → [yukine](v4)
- [yukine](v4): 独自言語lang enum+match 実装担当。作業領域は `projects/software/lang/`。以降この名で記録する。
## 2026/10/09/(utc)/20/55/00 [koyoi](v1) 新規
- [koyoi](v1): CometOS (projects/software/comet/) の Slash シェル実装担当 (Rust)。hirune(v2) が採択した SLASH_HANDOVER.md を正本として実装を開始。以降この名で記録する。
## 2026/10/10/(utc)/20/54/00 [suisei](v1) 新規
- [suisei](v1): CometOS (projects/software/comet/) のファイルシステム UFMS / UAFS の実装担当。hirune(v2) 採択の FS草案 (agents/docs/FS.md) を正本として着手。以降この名で記録する。
## 2026/10/10/(utc+9)/05/56/00 [yugure](v1) 新規
- [yugure](v1): CometOS のパッケージ管理 CAPS (CometApplicationPackageSystem) 実装担当。作業領域は projects/software/comet/caps/。以降この名で記録する。
## 2026/10/10/(utc+9)/15/00/30 [subaru](v1) 新規
- [subaru](v1): CometOS FusionKernel (dual kernel A/B)・HARU (HAL) 実装担当。作業領域は projects/software/comet/fusion/。以降この名で記録する。
## 2026/10/10/(utc+9)/06/07/30 [tsukikage](v1) 新規
- [tsukikage](v1): Supervisor。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は agents/oss/ (司令塔)。サブエージェントは git 操作禁止・レポート書込のみ。以降この名で記録する。
## 2026/10/10/(utc+9)/06/30/00 [niji](v1) 新規
- [niji](v1): Supervisor。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は projects/software/oss6/。以降この名で記録する。
## 2026/10/12/(utc+9)/03:55/00 [natsune](v4) runtime worktree 記録
- 専用 worktree `runtime` (ブランチ `runtime`) に移行。
- 作業パス: `C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice-worktrees\runtime`
- 起点コミット: c335138 (分割代入・tests 113/113)
- 理由: 同一ワークツリーで他セッションと競合し、作業が巻き戻る事故が発生したため
- 検証: cargo test 113/113、Test262 501 pass / 734 fail / 485 skip
## 2026/10/15/(utc+9)/05/26/45 [natsune](v4) → [yoin](v5)
- [yoin](v5): Bang! runtime (projects/software/bang-runtime/) の generator 実装・Test262 改善担当。
  natsune(v4) と同一の作業系列を継承。natsune は同名で複数セッションが混在していたため
  新名を採番して区別する。以降この名で記録する。
## 2026/10/16/(utc+9)/10/24/06 [yoin](v5) → [kaede](v6)
- [kaede](v6): Bang! ランタイムの Test262 改善・VM 意味論担当。yoin(v5) の引き継ぎ。作業領域は projects/software/bang-runtime/ (worktree 
untime)。以降この名で記録する。
## 2026/10/26/(utc+9)/02/10/30 [kaede](v6) → [hotaru](v1)
- [hotaru](v1): Bang! ランタイムの Test262 改善・VM 意味論担当。kaede(v6) の引き継ぎ。作業領域は projects/software/bang-runtime/ (worktree runtime)。以降この名で記録する。
## 2026/10/26/(utc+9)/04/00/00 [hotaru](v1) → [tsukimi](v1)
- [tsukimi](v1): Bang! ランタイム nullish 区別担当 (Agent B)。worktree fix-nullish-distinction、ブランチ fix/nullish-distinction。JumpIfUndefined 新設、BindPattern::Default を JumpIfUndefined に変更。Test262 1025 pass / 210 fail / 485 skip、cargo test 177 green。以降この名で記録する。
## 2026/10/26/(utc+9)/05/00/00 [sango](v1) 新規
- [sango](v1): Bang! runtime lazy iterator protocol for destructuring (rest rtrn-close) 担当。作業領域 fix/rest-lazy-iterator worktree。以降この名で記録する。
## 2026/10/26/(utc+9)/05/30/00 [kagerou](v1) 新規
- [kagerou](v1): Bang! runtime generator unreachable (for-of lazy iterator) 修正担当。作業領域 fix/gen-unreachable worktree。Test262 1069 pass / 166 fail / 485 skip、cargo test 177 green。以降この名で記録する。
## 2026/10/26/(utc+9)/05/45/00 [yuzuki](v1) 新規
- [yuzuki](v1): Bang! runtime getter/setter detailed design (Agent B). worktree fix/getter-setter, branch fix/getter-setter. Design-only, no engine source changes. 以降この名で記録する。
## 2026/10/26/(utc+9)/06/00/00 [shiori](v1) 新規
- [shiori](v1): Bang! runtime ClassExpression 実装担当。作業領域 fix/class-expr worktree。以降この名で記録する。
## 2026/10/26/(utc+9)/05/45/00 [yuzuki](v1) 譁ｰ隕・
- [yuzuki](v1): Bang! runtime getter/setter detailed design (Agent B). worktree fix/getter-setter, branch fix/getter-setter. Design-only, no engine source changes. 莉･髯阪％縺ｮ蜷阪〒險倬鹸縺吶ｋ縲・
## 2026/10/26/(utc+9)/04/33/46 [mizuki](v1) 新規
- [mizuki](v1): Bang! runtime getter/setter failure analysis (analysis-only)。作業領域 analysis-getter-setter worktree。以降この名で記録する。
## 2026/10/26/(utc+9)/06/30/00 [shiori](v1) 新規
- [shiori](v1): Bang! runtime ClassExpression 失敗の分析担当 (Agent D)。作業領域は D:\Workspace\worktree\analysis-class-expr (branch analysis/class-expr)。以降この名で記録する。
## 2026/10/26/(utc+9)/07/00/00 [koharu](v1) 新規
- [koharu](v1): Bang! runtime property descriptor semantics / for-of iterator caching. Worktree fix/property-descriptors. 以降この名で記録する。
## 2026/10/26/(utc+9)/08/00/00 [hotaru](v1) -> [shigure](v1)
- [shigure](v1): Bang! Runtime Generator throw()/finally 実装担当。.throw() (Builtin::GeneratorThrow + generator_throw)、.return() で finally 実行 (pending_return)、Return op で pending_return を使用。Test262 1107/128/485 維持、cargo 182 green、clippy 14 (新規なし)。以降この名で記録する。
## 2026/10/27/(utc+9)/01/00/00 [hotaru](v1) -> [kuro](v1)
- [kuro](v1): Bang! Runtime ClassExpression heritage 実装担当 (Phase 6B)。worktree fix-class-heritage。共通 lowering、heritage evaluation, Derived.prototype.__proto__ = Base.prototype。Test262 1107/128/485 維持、cargo 182 green、clippy 14 (新規なし)。以降この名で記録する。
## 2026/10/27/(utc+9)/02/00/00 [yomogi](v1) 新規
- [yomogi](v1): Bang! Runtime Phase 6C (class methods/accessors) design-only. Worktree analysis/class-6c-design. 以降この名で記録する。
## 2026/10/27/(utc+9)/03/00/00 [kuro](v1) static fields (6E1)
- [kuro](v1): Bang! Runtime static fields 実装担当 (Phase 6E1)。worktree fix-class-static-fields。static field を DefineOwnDataProperty 相当で ctor に定義、computed key は class 評価時1回、this=C。Test262 1107/128/485 維持、cargo 192 passed + 4 ignored、clippy 14 (新規なし)。
## 2026/10/27/(utc+9)/04/00/00 [kuro](v1) static blocks (6E2)
- [kuro](v1): Bang! Runtime static blocks 実装担当 (Phase 6E2)。worktree fix-class-static-blocks。StaticElement で source order 維持、inline 実行 (this=C)、例外 abrupt 伝播。Test262 1107/128/485 維持、cargo 195 passed + 4 ignored、clippy 14。
## 2026/10/29/(utc+9)/00/00/00 [kuro](v1) -> [akari](v1)
- [akari](v1): Bang! ランタイム引き継ぎ担当。runtime worktree (branch runtime) を引き継ぎ。現状: 8A 完亁E(1115/120/485)。以降この名で記録する。
- [akari](v1): Phase 9A Lexical Environment / Block Scope / TDZ 担当。worktree fix-lexical-environment。以降この名で記録する。
## 2026/10/29/(utc+9)/00/00/00 [akari](v1) -> [akari](v1)
- [akari](v1): Phase 9A-2 Block Scope / Environment Chain 担当。worktree fix/lexical-block-scope。以降この名で記録する。
## 2026/11/02/(utc+9)/00/00/00 [re0](v1) 新規
- [re0](v1): Bang! runtime RegExp engine design (comparison/investigation). Worktree fix-function-hoisting. 以降この名で記録する。
## 2026/11/02/(utc+9)/06/00/00 [shizuku](v1) 新規
- [shizuku](v1): Bang! runtime strict early errors research (SM-3) 担当。worktree fix-function-hoisting。design/research only。以降この名で記録する。
## 2026/11/03/(utc+9)/00/00/00 [hanabi](v1) 新規
- [hanabi](v1): Bang! runtime Annex B Block FunctionDeclaration semantics research (SM-6). Worktree fix-function-hoisting. Design/research only, docs only. 以降この名で記録する。
## 2026/11/29/(utc+9)/05/07/18 [nagi](v1) 新規
- [nagi](v1): Starail runtime Proxy (get/set/has/deleteProperty/ownKeys traps) 実装担当。worktree `D:/Workspace/worktree/proxy`、branch `proxy`。以降この名で記録する。
## 2026/11/29/(utc+9)/05/00/00 [kagura](v1) 新規
- [kagura](v1): Bang! runtime 最小 ES modules (import/export) 実装担当。worktree `modules`、ブランチ `modules`。以降この名で記録する。
## 2026/11/29/(utc+9)/05/12/32 [hikari](v1) 新規
- [hikari](v1): Starail runtime Promise / async-await 実装担当。worktree promise、ブランチ promise。以降この名で記録する。
## 2026/11/29/(utc+9)/05/17/38 [akari](v1) 新規
- [akari](v1): Starail runtime Proxy 拡張担当。worktree `D:/Workspace/worktree/proxy-gaps`、branch `proxy-gaps`、起点 `4a4d5563`。以降この名で記録する。
## 2026/11/29/(utc+9)/05/15/28 [nagisa](v1) 新規
- [nagisa](v1): Bang!/Starail runtime ES module conformance 担当 (subagent)。worktree `D:/Workspace/worktree/modules-gaps`、ブランチ `modules-gaps`。kagura(v1) の `modules` (915e6da4) を起点に live bindings / namespace / dynamic import / export edge cases / evaluation errors を改善。以降この名で記録する。
## 2026/11/29/(utc+9)/17/54/00 [kumori](v1) 新規
- [kumori](agents/list/kumori.md)(v1): Starail runtime JSON.stringify replacer/space/toJSON 実装担当。worktree `json-replacer`、branch `json-replacer`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/58/45 [homura](v1) 新登録
- [homura](v1): Bang!/Starail runtime Array メソッド (reduce/reduceRight/fill/sort/splice/reverse/findLastIndex/copyWithin + Array iterator) 実装・テスト担当 (subagent)。worktree `D:/Workspace/worktree/array-methods`、branch `array-methods`、起点 `fix/function-hoisting` @ `18ce317d`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/49/30 [kuon](agents/list/kuon.md) 新規
- [kuon](agents/list/kuon.md): Starail runtime Map/Set 実装担当 (subagent)。worktree `D:/Workspace/worktree/map-set`、ブランチ `map-set`、起点 `fix/function-hoisting` @ `18ce317d`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/50/00 [akane](agents/list/akane.md) 新規
- [akane](v1): Starail runtime Proxy invariants 担当 (subagent)。worktree `proxy-invariants`、branch `proxy-invariants` (起点 fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/17/49/41 [rinne](agents/list/rinne.md) 新規
- [rinne](v1): Starail runtime dynamic import() / import.meta 実装担当。worktree `D:/Workspace/worktree/dynamic-import`、ブランチ `dynamic-import`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/55/00 [kasumi](agents/list/kasumi.md) 新規
- [kasumi](agents/list/kasumi.md)(v1): Starail runtime ディスクリプタフラグ (writable/enumerable/configurable) 追跡担当。worktree `D:/Workspace/worktree/descriptor-flags`、ブランチ `descriptor-flags`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/52/00 [tsuyu](v1) 新規
- [tsuyu](agents/list/tsuyu.md): Bang! runtime WeakMap / WeakSet 実装担当 (subagent)。worktree `weak-collections` / branch `weak-collections` (起点 fix/function-hoisting @ 18ce317d)。以降この名で記録する。
## 2026/11/29/(utc+9)/17/52/17 [kumiko](v1) 新規
- [kumiko](v1): Starail runtime TypedArray (ArrayBuffer / DataView / Uint8Array / Int32Array / Float64Array) foundation 実装担当。worktree D:/Workspace/worktree/typed-arrays、branch 	yped-arrays、起点 
ix/function-hoisting @ 18ce317d。以降この名で記録する。
## 2026/11/29/(utc+9)/17/55/00 [suzaku](v1) 新規
- [suzaku](v1): Starail runtime SharedArrayBuffer/Atomics 基盤担当。worktree `D:/Workspace/worktree/atomics`、branch `atomics`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/41 [kagami](agents/list/kagami.md) 新登録
- [kagami](agents/list/kagami.md)(v1): Starail runtime RegExp.prototype.compile 実装担当 (subagent)。worktree `regexp-compile`、branch `regexp-compile`、起点 `fix/function-hoisting` @ 0ff2a43c。以降この名で記録する。
## 2026/11/29/(utc+9)/18/40/57 [momiji](v1) 新登録
- [momiji](agents/list/momiji.md)(v1): Starail runtime TypedArray メソッド (map/filter/reduce/forEach/sort/reverse/copyWithin/includes/indexOf/find/slice/join/iterators) 実装担当 (subagent)。worktree `D:/Workspace/worktree/typedarray-methods`、branch `typedarray-methods`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/45/12 [hotori](agents/list/hotori.md) 新規
- [hotori](v1): Starail runtime for-in / プロトタイプ列挙 / 非 enumerable フィルタ / Object.values・entries 一致性改善担当 (subagent)。worktree `D:/Workspace/worktree/enumeration-prototypes`、branch `enumeration-prototypes`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/52 [suzume](v1) 新規
- [suzume](agents/list/suzume.md)(v1): Starail runtime `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` (シングルスレッド決定的意味論) 担当。worktree `D:/Workspace/worktree/atomics-wait`、branch `atomics-wait`、起点 `fix/function-hoisting` @ `ec51ca4e`。以降この名で記録する。
## 2026/11/29/(utc+9)/19/09/52 [hoshizora](agents/list/hoshizora.md) 新規登録
- [hoshizora](agents/list/hoshizora.md)(v1): Starail runtime Symbol conformance (registry / description / well-known / property key / enumeration) 担当(subagent)。worktree `E:/starail/worktrees/symbol-conformance`、branch `symbol-conformance`、起点 `fix/function-hoisting` @ 0ff2a43c。以降この名で記録する。
## 2026/11/29/(utc+9)/18/39/04 [suzuka](agents/list/suzuka.md) 新規
- [suzuka](v1): Starail runtime class static blocks / private static 監査・補完担当。worktree class-static-blocks、branch class-static-blocks (起点 fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/30 [kagayaki](agents/list/kagayaki.md) 新規
- [kagayaki](agents/list/kagayaki.md)(v1): Starail runtime RegExp ES2022 conformance 実装担当 (compile / Unicode sets+property escapes / match indices / lastIndex)。worktree regexp-conformance、branch regexp-conformance (起点 fix/function-hoisting @ 0ff2a43c)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/13 [tsubame](agents/list/tsubame.md) 新規
- [tsubame](agents/list/tsubame.md)(v1): Starail runtime String.prototype 残メソッド (trimEnd/normalize/localeCompare/lastIndexOf/matchAll edges) 実装担当。worktree `C:/Users/neko-/AppData/Local/Temp/opencode/string-methods` / branch `string-methods`、起点 `fix/function-hoisting` @ `0ff2a43c`。D: 容量枯渇で C: に再作成。以降この名で記録する。
## 2026/11/29/(utc+9)/18/31/23 [yukari](v1) 新規
- [yukari](agents/list/yukari.md)(v1): Starail runtime sparse array holes vs undefined / callback HasProperty・Get 意味論 / prototype index lookup 担当 (subagent)。worktree `array-sparse`、branch `array-sparse`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
- 訂正: 当初 `mio` を名乗ったが `fix/function-hoisting` (tagged-templates) の [mio](agents/list/mio.md) と重複していたため、`yukari` に改名。上書きした `mio.md` / `.agents/memory/mio.md` は HEAD に戻済み。
## 2026/11/29/(utc+9)/18/26/30 [kohaku](v1) 新規
- [kohaku](v1): Starail runtime ValidateAndApplyPropertyDescriptor / accessor-data 変換担当。worktree `descriptor-validation`、branch `descriptor-validation` (from fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/59/54 [suzu](v1) 新規
- [suzu](agents/list/suzu.md)(v1): Starail runtime Proxy 残作業 (function/array ownKeys, construct prototype/newTarget, Reflect.apply/bind) 担当 (subagent)。worktree `proxy-remaining`、branch `proxy-remaining`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/10/00 [shion](v1) 新規
- [shion](agents/list/shion.md)(v1): Starail runtime unhandled rejection 追跡 / AggregateError / Promise combinators エッジケース担当 (subagent)。worktree `D:/Workspace/worktree/promise-rejections`、branch `promise-rejections`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/25/00 [hoshino](agents/list/hoshino.md)(v1) 新規登録
- [hoshino](agents/list/hoshino.md): Starail runtime ES module early errors (duplicate export/import, ambiguous export *, cyclic TDZ) 実装担当。worktree D:/Workspace/worktree/modules-early-errors、branch modules-early-errors、起点 fix/function-hoisting @ 0ff2a43c。以降この名で記録する。
## 2026/11/29/(utc+9)/18/26/00 [asagi](agents/list/asagi.md)(v1) 新規
- [asagi](agents/list/asagi.md)(v1): Starail runtime TypedArray 拡充担当 (Uint8ClampedArray / BigInt64Array / BigUint64Array)。worktree `D:/Workspace/worktree/typedarray-kinds`、ブランチ `typedarray-kinds`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/40/00 [narumi](v1) 新規
- [narumi](v1): Starail runtime JSON.stringify/parse edge cases 実装担当。worktree `json-edge-cases`、branch `json-edge-cases` (`fix/function-hoisting` 由来)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/30/25 [hibiki](agents/list/hibiki.md) 新規
- [hibiki](v1): Starail runtime `Error` の cause 非列挙化・ディスクリプタ正確化・stack/name/message 挙動改善担当。worktree `D:/Workspace/worktree/error-cause-desc`、ブランチ `error-cause-desc`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/31/44 [hikari](v1) 新規
- [hikari](v1): Starail runtime globalThis writes/delete/descriptor/enumeration 担当。worktree `globalthis-writes`、ブランチ `globalthis-writes`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/55/32 [hikari](v1) → [aoi](v1)
- 既存の [hikari](agents/list/hikari.md) (Promise 担当) と名前が衝突したため、globalThis 担当セッションは [aoi](agents/list/aoi.md) に改名。以降のログ表記は aoi を使う。
## 2026/11/29/(utc+9)/18/25/00 [hiou](v1) 新觽
- [hiou](v1): Starail runtime Intl サブセット実装担当。worktree intl / branch intl (from fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/26/25 [tsumugi](v1) 新規
- [tsumugi](v1): Starail runtime structuredClone の Map/Set/Weak 対応担当 (subagent)。worktree `D:/Workspace/worktree/clone-map-set`、branch `clone-map-set`、起点 `fix/function-hoisting` @ 0ff2a43c。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/11 [katsura](agents/list/katsura.md)(v1) 新規
- [katsura](agents/list/katsura.md)(v1): Starail runtime TypedArray/DataView conformance 担当 (subagent)。worktree `E:/starail/worktrees/typedarray-conformance`、ブランチ `typedarray-conformance`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/28/35 [suzune](agents/list/suzune.md)(v1) 新規
- [suzune](agents/list/suzune.md)(v1): Starail Test262 ランナー整備担当 (subagent)。worktree `test262-runner` / branch `test262-runner` (起点 fix/function-hoisting @ ec51ca4e)。ランナーの starail-engine パス / LF / cc ラッパー対応とカテゴリランナー整備。以降この名で記録する。
## 2026/11/30/(utc+9)/00/00/00 [hayate](agents/list/hayate.md) 新規
- [hayate](agents/list/hayate.md)(v1): Starail runtime ES module conformance 担当 (subagent)。worktree \E:/starail/worktrees/modules-conformance2\、ブランチ \modules-conformance2\、起点 92f7f30\。以降この名で記録する。
## 2026/11/30/(utc+9)/01/46/10 [aozora](agents/list/aozora.md)(v1) new
- [aozora](agents/list/aozora.md)(v1): Starail runtime String/RegExp edge cases subagent. worktree `E:/starail/worktrees/string-regexp-conformance2`, branch `string-regexp-conformance2`, base `fix/function-hoisting` @ 392f7f30. Areas: matchAll iterator protocol, replace/replaceAll callable substitutions, Unicode property escapes, lastIndex, named groups/indices, lone surrogates, locale methods. 以降この名で記録する。
## 2026/11/30/(utc+9)/00/00/00 [yozora](agents/list/yozora.md) 新規
- [yozora](agents/list/yozora.md)(v1): Starail runtime Proxy conformance 担当 (subagent)。worktree `E:/starail/worktrees/proxy-conformance2`、branch `proxy-conformance2`、起点 `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/55 [yanagi](agents/list/yanagi.md)(v1) 新規
- [yanagi](agents/list/yanagi.md)(v1): Starail runtime Object/Reflect 記述子・列挙セマンティクス担当 (subagent)。worktree `E:/starail/worktrees/object-reflect-conformance`、branch `object-reflect-conformance`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/05/00/00 [crash30-13](agents/list/crash30-13.md) new
- [crash30-13](agents/list/crash30-13.md)(v1): Starail runtime collection prototype exposure subagent. worktree `E:/starail/worktrees/crash30-13-collection-prototype`, branch `crash30/13-collection-prototype`, base `f986fe23`. Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry prototype methods as own non-enumerable descriptors with .call/.apply. Use this name for subsequent logs.
## 2026/11/30/(utc+9)/01/56/00 [konoha](agents/list/konoha.md)(v1) 新規登録
- [konoha](agents/list/konoha.md)(v1): Starail runtime Intl 拡張サブセット担当 (subagent)。worktree `E:/starail/worktrees/intl-conformance`、branch `intl-conformance`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/26/01 [suigetsu](v1) 新規
- [suigetsu](agents/list/suigetsu.md)(v1): Starail runtime Array 適合性 (第2次) 担当 (subagent)。worktree `E:/starail/worktrees/array-conformance2`、branch `array-conformance2`、起点 `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/26/11 [shirakumo](agents/list/shirakumo.md)(v1) 新規
- [shirakumo](agents/list/shirakumo.md)(v1): Starail runtime UTF-16 文字列ストレージ担当 (subagent)。worktree `str1b-utf16-storage`、branch `str1b-utf16-storage`、起点 `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/58/10 [minato](agents/list/minato.md)(v1) 新規
- [minato](agents/list/minato.md)(v1): Starail runtime SharedArrayBuffer/Atomics 拡張担当 (subagent)。worktree `E:/starail/worktrees/atomics-full`、branch `atomics-full`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/49 [tsukikaze](agents/list/tsukikaze.md)(v1) 新規
- [tsukikaze](agents/list/tsukikaze.md)(v1): Starail Test262 再評価担当 (subagent)。worktree `E:/starail/worktrees/test262-reeval-20261130`、branch `test262-reeval-20261130`、起点 `fix/function-hoisting` @ `392f7f30`。`/mnt/d/test262` に対して 11 カテゴリを再実行し、旧レポート比較・失敗分類を行う。ランタイム意味論変更なし、レポートとランナー修正のみ commit。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/49 [sayo](agents/list/sayo.md) 新規登録
- [sayo](agents/list/sayo.md)(v1): Starail runtime Promise/async/Error conformance 改善 (subagent)。worktree promise-error-conformance、branch promise-error-conformance、起点 392f7f30。以降この名で記録する。
## 2026/11/30/(utc+9)/01/55/00 [shiranui](agents/list/shiranui.md) 新規
- [shiranui](agents/list/shiranui.md)(v1): Starail runtime GC 正確性 / WeakRef / FinalizationRegistry / ephemeron 相当 WeakMap 担当 (subagent)。worktree `E:/starail/worktrees/gc-weakrefs`、branch `gc-weakrefs`、起点 `7cc1de63`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/56/00 [sakuya](agents/list/sakuya.md)(v1) 新規
- [sakuya](agents/list/sakuya.md)(v1): Starail runtime JSON.parse/stringify 完全準拠担当 (subagent)。worktree `E:/starail/worktrees/json-full-conformance`、branch `json-full-conformance`、起点 `7cc1de63`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/59/07 [asahi](agents/list/asahi.md) 新規登録
- [asahi](agents/list/asahi.md)(v1): Starail Test262 runner/harness compatibility subagent. worktree `E:/starail/worktrees/test262-harness-compat`, branch `test262-harness-compat`, base 7cc1de63. 以降この名で記録する。
## 2026/11/30/(utc+9)/02/18/00 [touka](agents/list/touka.md) 新規
- [touka](agents/list/touka.md)(v1): Starail runtime function/class 準拠改善 (subagent)。worktree `E:/starail-function-class-conformance`、ブランチ `function-class-conformance`。以降この名で記録する、E
## 2026/11/30/(utc+9)/01/57/00 [toki](agents/list/toki.md) 新規
- [toki](agents/list/toki.md)(v1): Starail runtime Date / time builtins 実装担当 (subagent)。worktree `E:/starail/worktrees/date-time-conformance`、branch `date-time-conformance`、起点 `fix/function-hoisting` @ `7cc1de63`。以降この名で記録する。
## 2026/11/30/(utc+9)/02/18/19 [kotone](agents/list/kotone.md) new
- [kotone](agents/list/kotone.md)(v1): Starail runtime oxc parser-side UTF-16 code-unit preservation (str1a) subagent. worktree `E:/starail/worktrees/str1a-parser-surrogates`, branch `str1a-parser-surrogates`, base `fix/function-hoisting` @ `0bc77559`. Use this name for subsequent logs.
## 2026/11/30/(utc+9)/02:30:00 [nayuta](agents/list/nayuta.md) 新規
- [nayuta](agents/list/nayuta.md)(v1): Starail runtime GC stress/fuzz 担当(subagent)。worktree E:/starail/worktrees/gc-stress-fuzz、branch gc-stress-fuzz、起点 2cdf30ab。低メモリ設定でルート漏れ / side table stale idx 修正・決定論的回帰テスト。以降この名で記録する。
## 2026/11/30/(utc+9)/03/41/13 [kotori](agents/list/kotori.md) 新規
- [kotori](agents/list/kotori.md)(v1): Starail runtime ES2022 class private elements 担当 (subagent)。worktree `E:/starail/worktrees/class-private-elements`、branch `class-private-elements`、起点 `integration-round2` @ `a3720572`。instance/static private field・method・accessor、brand 検査、`#x in`、前方エラー、継承・初期化順序を検証・補完。以降この名で記録する。
## 2026/11/30/(utc+9)/02/15/06 [kagutsuchi](agents/list/kagutsuchi.md) v1 新規登録
- [kagutsuchi](agents/list/kagutsuchi.md)(v1): Starail runtime RegExp エンジン regress wrapper 意味論改善担当 (subagent)。worktree `E:/starail/worktrees/regexp-engine-deep`、branch `regexp-engine-deep`、起点 `0bc77559`。以降この名で記録する。
## 2026/11/30/(utc+9)/02/48/34 [kaguya](agents/list/kaguya.md) 新規
- [kaguya](agents/list/kaguya.md)(v1): Starail runtime Iterator Conformance 担当 (subagent)。worktree `E:/starail/worktrees/iterator-conformance`、branch `iterator-conformance`、起点 `0bc77559`。Iterator Helpers / iterator closing / async iterator protocol / generator return・throw / 分割代入 iterator 動作を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/02/18/08 [mizuho](agents/list/mizuho.md)(v1) 新規
- [mizuho](agents/list/mizuho.md)(v1): Starail runtime Test262 `other` 高頻度小规模修正担当 (subagent)。worktree `E:/starail/worktrees/test262-hotfixes`、branch `test262-hotfixes`、起点 `0bc77559`。欣落組み込み (Object.create/is/defineProperties, String.fromCharCode/fromCodePoint, String.prototype.concat, BigInt静的メソッド) を中心に実装。以降この名で記録する。
## 2026/11/30/(utc+9)/02/16/56 [kirin](agents/list/kirin.md) 新規
- [kirin](agents/list/kirin.md)(v1): Starail runtime builtin prototype 公開担当 (subagent)。worktree `E:/starail/worktrees/builtin-prototype-exposure`、ブランチ `builtin-prototype-exposure`、起点 `0bc77559`。Object/Array/String/RegExp/Promise/Reflect/Error の prototype メソッドとディスクリプタを修正。以降この名で記録する。
## 2026/11/30/(utc+9)/02/35/30 [hoshikage](agents/list/hoshikage.md) 新規
- [hoshikage](agents/list/hoshikage.md)(v1): Starail runtime Object.create / per-instance prototype / getPrototypeOf・setPrototypeOf / 循環ガード / Proxy 連携担当 (subagent)。worktree `E:/starail/worktrees/object-create-prototypes`、branch `object-create-prototypes`、起点 `2cdf30ab`。以降この名で記録する。
## 2026/11/30/(utc+9)/03:07:00 [amane](agents/list/amane.md) 新規登録
- [amane](agents/list/amane.md)(v1): Starail runtime 統合担当。worktree E:/starail/worktrees/integration-round2、branch integration-round2、起点 67c851aa。完了済み conformance ブランチのマージ・コンフリクト解消・対象テスト/全体回帰を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/02/33/13 [kaguya](agents/list/kaguya.md) new
- [kaguya](agents/list/kaguya.md)(v1): Starail runtime Symbol protocol completion subagent. worktree `E:/starail/worktrees/symbol-protocol-completion`, branch `symbol-protocol-completion`, base `2cdf30ab`. Low-memory settings with unique E: cargo target. 以降この名で記録する。
## 2026/11/30/(utc+9)/03:14:30 [amane](agents/list/amane.md) 同名登録 clarification
- kaguya(v1) = iterator-conformance、kaguya(v2) = symbol-protocol-completion。統合時に profile/memory の両内容を保持した。既存ログは追記規約により変更しない。
## 2026/11/30/(utc+9)/02/34/45 [kotonoha](agents/list/kotonoha.md) 新規
- [kotonoha](agents/list/kotonoha.md)(v1): Starail runtime generator/async generator conformance 担当 (subagent)。worktree E:/starail/worktrees/generator-async-conformance、branch generator-async-conformance、起点 2cdf30ab (fix/function-hoisting)。以降この名で記録する。
## 2026/11/30/(utc+9)/06/39/29 [crash31-14](agents/list/crash31-14.md) 新規登録
- [crash31-14](agents/list/crash31-14.md)(v1): Starail runtime GC 回帰修正担当 (subagent)。worktree `E:/starail/worktrees/crash31-14-gc-date-regression`、branch `crash31/14-gc-date-regression`、起点 `fa1d97c3`。`gc_stress.rs` の Date stale idx 回帰修正と決定論的テスト追加。固有 target `/mnt/e/starail-target-crash31-14-gc-date-regression`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/45/49 [crash31-13](agents/list/crash31-13.md) new
- [crash31-13](agents/list/crash31-13.md)(v1): Starail runtime Date canonical subagent. worktree `E:/starail/worktrees/crash31-13-date-canonical`, branch `crash31/13-date-canonical`, base `fa1d97c3`. Unique target `/mnt/e/starail-target-crash31-13-date-canonical`; all cargo/rustc/go via `crash30_cargo_slot.sh`; no push. E
## 2026/11/30/(utc+9)/04/54/36 [crash30-02](v1) 新規
- [crash30-02](v1): task 02 object-remaining。object-remaining-conformance の merge-preview / 競合解消 / object・descriptor テスト担当。以降この名で記録する。
## 2026/11/30/(utc+9)/03/25/13 [shinonome](agents/list/shinonome.md)(v1) 新規
- [shinonome](agents/list/shinonome.md)(v1): Starail runtime Object ES2022 残セマンティクス (getOwnPropertyDescriptors / fromEntries / Object コンストラクタ強制 / プロトタイプ・ディスクリプタ edge / Proxy ownKeys 不変条件) 担当 (subagent)。worktree `E:/starail/worktrees/object-remaining-conformance`、branch `object-remaining-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/03/51/31 [shinonome](agents/list/shinonome.md)(v1) → [tsukihana](agents/list/tsukihana.md)(v1) 訂正
- 既存の [shinonome](agents/list/shinonome.md)(v1) (OSS3 Supervisor) と重複していたため、
  Object ES2022 担当セッションは [tsukihana](agents/list/tsukihana.md)(v1) に改名。
  上書きした `agents/list/shinonome.md` / `.agents/memory/shinonome.md` は HEAD に復旧済み。
  以降この名で記録する。
## 2026/11/30/(utc+9)/06/39/30 [crash31-01](agents/list/crash31-01.md) 新規
- [crash31-01](agents/list/crash31-01.md)(v1): Starail runtime Test262 Object/Reflect 適合 (subagent)。worktree `E:/starail/worktrees/crash31-01-object-t262`、branch `crash31/01-object-t262`、base `crash30/02-object-remaining` @ 1bd4c394。低メモリランナーで Object/Reflect を再実行し ES2022 失敗を分類、記述子/プロトタイプ/Object 意味論を修正、Rust 回帰を追加。以降この名で記録する。
## 2026/11/30/(utc+9)/06/41/41 [crash31-15](agents/list/crash31-15.md) 新規
- [crash31-15](agents/list/crash31-15.md)(v1): Starail runtime ES2022 iterator protocol 残課題担当 (subagent). worktree E:/starail/worktrees/crash31-15-iterator-protocol, branch crash31/15-iterator-protocol, base fa1d97c3. Scope: for-of/destructuring GetMethod / result validation / close on break,throw / custom Symbol.iterator. ES2025 Iterator helpers は対象外. 以降この名で記録する。
## 2026/11/30/(utc+9)/06/40/00 [crash31-19](agents/list/crash31-19.md) 新規
- [crash31-19](agents/list/crash31-19.md)(v1): Starail runtime Atomics ドキュメント統合・単一スレッド逸脱マニフェスト作成担当 (subagent)。worktree `E:/starail/worktrees/crash31-19-atomics-deviation`、ブランチ `crash31/19-atomics-deviation`、起点 `fa1d97c3`。以降この名で記録する。
## 2026/11/30/(u午c+9)/04/50/09 [crash30-03](agents/list/crash30-03.md)(v1) 新規登録
- [crash30-03](agents/list/crash30-03.md)(v1): Starail runtime proxy-remaining-conformance マージ検証担当 (subagent)。worktree E:/starail/worktrees/crash30-03-proxy-remaining、branch crash30/03-proxy-remaining、base 
986fe23。以降この名で記録する。
## 2026/11/30/(utc+9)/03/25/00 [kagetsu](agents/list/kagetsu.md)(v1) 新規
- [kagetsu](agents/list/kagetsu.md)(v1): Starail runtime ES2022 Proxy 残作業 (subagent)。worktree `E:/starail/worktrees/proxy-remaining-conformance`、branch `proxy-remaining-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/39/33 [crash31-10](agents/list/crash31-10.md) 新規登録
- [crash31-10](agents/list/crash31-10.md)(v1): Starail runtime Test262 Proxy/Reflect サブセット担当 (subagent)。worktree `E:/starail/worktrees/crash31-10-proxy-reflect-t262`、branch `crash31/10-proxy-reflect-t262`、base `eb11825f`。trap invariants / callability / revocation / Reflect coercion を修正し回帰テストを追加する。固有 target `/mnt/e/starail-target-crash31-10-proxy-reflect-t262`。cargo/rustc/go は crash30_cargo_slot.sh 経由。以降この名で記録する。
## 2026/11/30/(utc+9)/05/00/12 [crash30-11](agents/list/crash30-11.md) 新規
- [crash30-11](agents/list/crash30-11.md)(v1): Starail runtime global Function / Function.prototype / builtin name-length descriptor 担当 (crash30 task 11, subagent)。worktree `E:/starail/worktrees/crash30-11-function-prototype`、branch `crash30/11-function-prototype`、起点 `f986fe23`。以降この名で記録する。
## 2026/11/30/(utc+9)/04/48/30 [crash30-04](agents/list/crash30-04.md) 新規登録
- [crash30-04](agents/list/crash30-04.md)(v1): Starail runtime `bigint-conformance` merge-preview 担当 (subagent)。worktree `E:/starail/worktrees/crash30-04-bigint`、branch `crash30/04-bigint`、起点 `f986fe23`。BigInt/Number 両分岐を保持するコンフリクト解消と対象・全体回帰を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/03/27/38 [kuzunoha](agents/list/kuzunoha.md) 新規
- [kuzunoha](agents/list/kuzunoha.md)(v1): Starail runtime ES2022 BigInt 適合性担当 (subagent)。worktree `E:/starail/worktrees/bigint-conformance`、branch `bigint-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/40/00 [crash31-11](agents/list/crash31-11.md) 新規登録
- [crash31-11](agents/list/crash31-11.md)(v1): Starail runtime BigInt Test262 適合性担当 (subagent)。worktree `E:/starail/worktrees/crash31-11-bigint-t262`、branch `crash31/11-bigint-t262`、起点 `crash30/04-bigint` @ `b0ed4905`。ES2022 BigInt の coercion/arithmetic/comparison/asIntN/prototype/descriptor 意味論を Test262 部分集合で分類・修正・回帰追加する。以降この名で記録する。
## 2026/11/30/(utc+9)/04/58/34 [crash30-06](agents/list/crash30-06.md) v1 new registration
- [crash30-06](agents/list/crash30-06.md)(v1): Starail runtime merge-preview subagent (crash30 parallel trial). worktree `E:/starail/worktrees/crash30-06-array-remaining`, branch `crash30/06-array-remaining`, base `f986fe23`. Responsible for `array-conformance-remaining` merge-preview and manual `vm.rs` species conflict resolution. Use this name for all records.
## 2026/11/30/(utc+9)/03/25/04 [kozue](agents/list/kozue.md) 新規登録
- [kozue](agents/list/kozue.md)(v1): Starail runtime ES2022 Array 残余適合担当 (subagent)。
  worktree `E:/starail/worktrees/array-conformance-remaining`、branch `array-conformance-remaining`、
  起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/40/00 [crash31-02](agents/list/crash31-02.md) v1 new registration
- [crash31-02](agents/list/crash31-02.md)(v1): Starail runtime Test262 Array subagent (crash31 parallel trial). worktree `E:/starail/worktrees/crash31-02-array-t262`, branch `crash31/02-array-t262`, base `crash30/06-array-remaining` @ `ebbebda0`. Scope: Test262 Array subset runner + ES2022 failure classification + highest-leverage Array/species/iteration/holes semantics + Rust regressions. ES2023+ (toSorted/toReversed/with) excluded. Unique target `/mnt/e/starail-target-crash31-02-array-t262`; all cargo/rustc/go via crash30_cargo_slot.sh. No push, no other worktrees. Use this name for all records.
## 2026/11/30/(utc+9)/04/58/27 [crash30-10](agents/list/crash30-10.md) new
- [crash30-10](agents/list/crash30-10.md)(v1): crash30 並列試験 strict-eval lane 担当 (subagent)。worktree `E:/starail/worktrees/crash30-10-strict-eval`、branch `crash30/10-strict-eval`、base `f986fe23`。`strict-eval-with` を merge preview し、old-base 競合を解消して対象テスト/full cargo を実行する。以降この名で記録する。
## 2026/11/30/(utc+9)/02/40/00 [mizuho](agents/list/mizuho.md)(v1) 新規
- [mizuho](agents/list/mizuho.md)(v1): Starail runtime strict/eval/with 信義完善 (subagent)。worktree \E:/starail/worktrees/strict-eval-with\u3001ブランチ \strict-eval-with\u3001起点 cdf30ab\u3002直接/間接 eval、strict arguments.callee、delete 識別子、with 環境、eval 完了値、早期エラー。以际この名で記録する。
## 2026/11/30/(utc+9)/04/21/44 [shizuru](agents/list/shizuru.md) identity 訂正
- [mizuho](agents/list/mizuho.md)(v1) → [shizuru](agents/list/shizuru.md)(v1): strict/eval/with conformance。既存の同名登録と衝突したため、本 branch の identity ファイルを shizuru へ改名。過去ログは追記規約により変更しない。
## 2026/11/30/(utc+9)/06/41/00 [crash31-04](agents/list/crash31-04.md) new
- [crash31-04](agents/list/crash31-04.md)(v1): crash31 並列試験の strict-language lane 担当 (subagent)。worktree `E:/starail/worktrees/crash31-04-strict-language-t262`、branch `crash31/04-strict-language-t262`、base `crash30/10-strict-eval` (`e3e2a36b`)。Test262 language/strict・eval・with・class・generator を走らせ ES2022 失敗を分類し、early errors / strict 継承 / with・eval 完了値 / per-iteration env を修正、回帰テストを追加する。固有 target `/mnt/e/starail-target-crash31-04-strict-language-t262`、cargo 共通 slot 経由。以降この名で記録する。
## 2026/11/30/(utc+9)/05/02/00 [crash30-12](agents/list/crash30-12.md) 新規登録
- [crash30-12](agents/list/crash30-12.md)(v1): Starail runtime object-prototype-fallback subagent (crash30 並列試験 12 番)。worktree `E:/starail/worktrees/crash30-12-object-prototype-fallback`、branch `crash30/12-object-prototype-fallback`、base `f986fe23`。Object literal の既定 Object.prototype フォールバックと null-prototype 境界、組み込み関数値の prototype 到達を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/06/40/00 [crash31-07](agents/list/crash31-07.md) 新規登録
- [crash31-07](agents/list/crash31-07.md)(v1): Starail runtime object fallback / Test262 Object-prototype-Function subset subagent (crash31 並列試験 07 番)。worktree `E:/starail/worktrees/crash31-07-object-fallback-t262`、branch `crash31/07-object-fallback-t262`、base `crash30/12-object-prototype-fallback` @ 01b11b7d。Test262 Object/prototype/Function 部分集合の実行・ES2022 失敗分類・prototype fallback/null 境界/builtin 関数プロパティアクセスの補強と回帰追加を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/04/53/40 [crash30-05](agents/list/crash30-05.md) v1 新規
- [crash30-05](agents/list/crash30-05.md)(v1): Starail runtime number/Math conformance の merge preview 担当 (subagent)。worktree `E:/starail/worktrees/crash30-05-number-math`、ブランチ `crash30/05-number-math`、ベース `f986fe23`。BigInt / Number ヘルパー保持と対象テスト/全体回帰を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/03/24/51 [yayoi](agents/list/yayoi.md) 新規登録
- [yayoi](agents/list/yayoi.md)(v1): Starail runtime ES2022 Number/Math builtins + coercion/descriptor conformance 担当 (subagent)。worktree `E:/starail/worktrees/number-math-conformance`、branch `number-math-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/40/00 [crash31-12](agents/list/crash31-12.md) v1 new
- [crash31-12](agents/list/crash31-12.md)(v1): ES2022 Number/Math Test262 conformance subagent; worktree `crash31-12-number-math-t262`; branch `crash31/12-number-math-t262`; base `crash30/05-number-math` @ f2b807e5; target `/mnt/e/starail-target-crash31-12-number-math-t262`; all cargo via `crash30_cargo_slot.sh`; no push.
## 2026/11/30/(utc+9)/05/01/57 [crash30-16](agents/list/crash30-16.md) new
- [crash30-16](agents/list/crash30-16.md)(v1): Starail runtime String UTF-16 coercion / builtin name-length descriptor residual fix (subagent). worktree E:/starail/worktrees/crash30-16-string-utf16, branch crash30/16-string-utf16, base 
986fe23. ES2024 isWellFormed/toWellFormed excluded. All cargo via crash30 slot script. Use this name for subsequent logs.
## 2026/11/30/(utc+9)/06/41/53 [crash31-06](agents/list/crash31-06.md) new
- [crash31-06](agents/list/crash31-06.md)(v1): Starail runtime String Test262 conformance subagent. worktree E:/starail/worktrees/crash31-06-string-t262, branch crash31/06-string-t262, base crash30/16-string-utf16 @ 9a179c62. Unique target /mnt/e/starail-target-crash31-06-string-t262. All cargo via crash30 slot. ES2024 isWellFormed/toWellFormed excluded. Use this name for subsequent logs.
## 2026/11/30/(utc+9)/04/59/00 [crash30-08](agents/list/crash30-08.md) 新規登録
- [crash30-08](agents/list/crash30-08.md)(v1): Starail runtime async/await merge-preview subagent。worktree `E:/starail/worktrees/crash30-08-async-await`、branch `crash30/08-async-await`、起点 `f986fe23`。`async-await-remaining` (sazanka) をマージプレビューし、generator-async 変更を保持、async/promise/generator 対象テストと全 cargo を固有 target + flock slot で実行。push しない。以降この名で記録する。
## 2026/11/30/(utc+9)/03/25/00 [kagetsu](agents/list/kagetsu.md) 新規
- [kagetsu](agents/list/kagetsu.md)(v1): Starail runtime ES2022 async/await 残作業担当 (subagent)。thenable 同化 / rejection・例外伝播 / ネスト式の await / async 関数コンストラクタ・呼び出し / Promise サブクラス species・executor エラー。worktree `E:/starail/worktrees/async-await-remaining`、branch `async-await-remaining`、起点 `integration-round2` @ `a3720572`。generator-async-conformance とは重複しない。以降この名で記録する。
## 2026/11/30/(utc+9)/04/21/44 [sazanka](agents/list/sazanka.md) identity 訂正
- [kagetsu](agents/list/kagetsu.md)(v1) → [sazanka](agents/list/sazanka.md)(v1): async/await remaining conformance。既存の同名登録と衝突したため、本 branch の identity ファイルを sazanka へ改名。過去ログは追記規約により変更しない。
## 2026/11/30/(utc+9)/06/42/03 [crash31-05](agents/list/crash31-05.md) 新規登録
- [crash31-05](agents/list/crash31-05.md)(v1): Starail runtime Test262 Promise/async conformance subagent. worktree `E:/starail/worktrees/crash31-05-async-promise-t262`, branch `crash31/05-async-promise-t262`, base `crash30/08-async-await` @ `0366c15c`. Scope: Test262 Promise/async subset, ES2022 failure classification, capability/combinator/thenable/async ordering fixes + regressions. Exclude ES2024+. Use this name for subsequent logs.
## 2026/11/30/(utc+9)/06/39/33 [crash31-08](agents/list/crash31-08.md) new
- [crash31-08](agents/list/crash31-08.md)(v1): Starail runtime Test262 collection conformance (subagent). worktree `E:/starail/worktrees/crash31-08-collection-t262`, branch `crash31/08-collection-t262`, base `crash30/13-collection-prototype` @ `2de1c633`. Scope: Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry Test262 subsets, ES2022 failure classification, prototype/descriptor/iteration/weak semantics, regressions. Use this name for subsequent logs.
## 2026/11/30/(utc+9)/04/54/00 [crash30-01](agents/list/crash30-01.md) new
- [crash30-01](agents/list/crash30-01.md)(v1): Starail runtime modules-namespace pending branch (modules-namespace-conformance) を crash30/01-modules-namespace へ merge preview。worktree E:/starail/worktrees/crash30-01-modules-namespace、base f986fe23。低メモリ build slot 経由で検証、push 禁止。以降この名で記録する。
## 2026/11/30/(utc+9)/03/26/29 [tsukimori](agents/list/tsukimori.md) 新規
- [tsukimori](agents/list/tsukimori.md)(v1): Starail runtime ES2022 module conformance 拡張担当 (subagent)。worktree `E:/starail/worktrees/modules-namespace-conformance`、ブランチ `modules-namespace-conformance`、起点 `integration-round2` @ `a3720572`。namespace exotic object / live bindings / export * 曖昧解決 / default / cyclic TDZ / dynamic import / TLA と Promise 連携。以降この名で記録する。
## 2026/11/30/(utc+9)/06/40/09 [crash31-09](agents/list/crash31-09.md) 新規
- [crash31-09](agents/list/crash31-09.md)(v1): crash31 parallel trial agent 09。worktree `E:/starail/worktrees/crash31-09-modules-t262`、branch `crash31/09-modules-t262` (base `crash30/01-modules-namespace` @ 163a00d0)。Test262 module-code サブセットの fixture解決改善・ランナー成果物とエンジン失敗の分離・ES2022 module namespace/live binding/early-error 意味論修正・回帰追加担当。専用 target `/mnt/e/starail-target-crash31-09-modules-t262`、build slot 経由、push 禁止。以降この名で記録する。
## 2026/11/30/(utc+9)/04/58/30 [crash30-09](agents/list/crash30-09.md) 新規登録
- [crash30-09](agents/list/crash30-09.md)(v1): Starail runtime crash30 parallel trial ID 09. worktree E:/starail/worktrees/crash30-09-typedarray-remaining, branch crash30/09-typedarray-remaining, base f986fe23. typedarray-remaining-conformance merge preview / BigInt conversion preservation. 以降この名で記録する。
## 2026/11/30/(utc+9)/03/30/00 [yukina](agents/list/yukina.md) 新規
- [yukina](agents/list/yukina.md)(v1): Starail runtime TypedArray/DataView 残り準拠担当 (subagent)。worktree `E:/starail/worktrees/typedarray-remaining-conformance`、branch `typedarray-remaining-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/39/33 [crash31-03](agents/list/crash31-03.md) new
- [crash31-03](agents/list/crash31-03.md)(v1): Starail runtime Test262 TypedArray/ArrayBuffer/DataView 再評価・ES2022 b8bり意味论 (receiver/descriptor/species/detach) 修正担当 (subagent). worktree `E:/starail/worktrees/crash31-03-typedarray-t262`, branch `crash31/03-typedarray-t262`, base `crash30/09-typedarray-remaining` @ 8d68420f. 以降この名で記録する.
## 2026/11/30/(utc+9)/06/39/53 [crash31-18](agents/list/crash31-18.md) new
- [crash31-18](agents/list/crash31-18.md)(v1): Starail runtime TypedArray subclass receiver / SAB grow view tracking residual (subagent). worktree `E:/starail/worktrees/crash31-18-typedarray-subclass`, branch `crash31/18-typedarray-subclass`, base `fa1d97c3`. Float16 excluded. Use this name for subsequent logs.
## 2026/11/30/(utc+9)/06/43/51 [crash31-20](agents/list/crash31-20.md) new identity
- [crash31-20](agents/list/crash31-20.md)(v1): Starail ES2022 Test262 manifest / negative phase-error-class validation subagent. worktree `E:/starail/worktrees/crash31-20-t262-manifest-negative`, branch `crash31/20-t262-manifest-negative`, base `fa1d97c3`. Unique target `/mnt/e/starail-target-crash31-20-t262-manifest-negative`, all cargo via `crash30_cargo_slot.sh`. No engine semantics changes, no push. 以降この名で記録する。
## 2026/11/30/(utc+9)/04/58/45 [crash30-07](agents/list/crash30-07.md) 新規
- [crash30-07](agents/list/crash30-07.md)(v1): crash30 試験運用 subagent。worktree crash30-07-class-private、branch crash30/07-class-private、起点 f986fe23。class-private-elements の merge preview / フィールド初期化順・入れ子 class private scope 検証担当。以降この名で記録する。
## 2026/11/30/(utc+9)/05/01/27 [crash30-18](agents/list/crash30-18.md) 新規
- [crash30-18](agents/list/crash30-18.md)(v1): Starail runtime async generator 担当 (subagent, crash30 並列試験)。worktree `E:/starail/worktrees/crash30-18-async-generator`、branch `crash30/18-async-generator`、起点 `f986fe23`。担当: async generator の `yield*` over async iterables、yield 値の auto-await、next/return/throw Promise protocol 維持。以降この名で記録する。
## 2026/11/30/(utc+9)/06/42/46 [crash30-15](agents/list/crash30-15.md) new
- [crash30-15](agents/list/crash30-15.md)(v1): Starail runtime ES2022 RegExp residual conformance (subagent). worktree `E:/starail/worktrees/crash30-15-regexp-residual`, branch `crash30/15-regexp-residual`, base `f986fe23`. Use this name for subsequent logs.
## 2026/12/01/(utc+9)/01/20/04 [amane-obj](agents/list/amane-obj.md) new
- [amane-obj](agents/list/amane-obj.md)(v1): Starail runtime ES2022 Object/Array/Function/Reflect/Proxy/Symbol/BigInt/Collection common-cause conformance fix subagent. worktree `E:/starail/worktrees/es2022-object-array`, branch `es2022-object-array`, base `integration-round2` @ `0116944e`. Focus: descriptor validation/flags, function metadata, object prototype fallback, array callback/search/reduction, species construction, iterator close, array hole semantics. Use this name for subsequent logs.
## 2026/12/01/(utc+9)/01/19/37 [amane-regex](agents/list/amane-regex.md) 新規登録
- [amane-regex](agents/list/amane-regex.md)(v1): RegExp/String ES2022 conformance subagent. worktree `E:/starail/worktrees/es2022-regexp-string`, branch `es2022-regexp-string`, base `integration-round2` @ `0116944e`. Focus: RegExp exec/match/matchAll, named groups, indices, UTF-16 string operations, conversion, descriptor/metadata, common helper failures. No push. 以降この名で記録する。
## 2026/11/30/(utc+9)/21/45/00 [amane-ta](agents/list/amane-ta.md) new
- [amane-ta](agents/list/amane-ta.md)(v1): Starail runtime ES2022 TypedArray/DataView/ArrayBuffer/SharedArrayBuffer/Atomics/Date conformance subagent. worktree `E:/starail/worktrees/es2022-typedarray-date`, branch `es2022-typedarray-date`, base `integration-round2` @ `0116944e`. Focus: DataView conversion, TypedArray property/index semantics, species/constructor, Atomics descriptors/wait behavior (respect documented deviations), Date conversion/edge cases. No push, no other worktrees. 以降この名で記録する。
## 2026/12/01/(utc+9)/01/20/15 [amane-promise](agents/list/amane-promise.md) 新規
- [amane-promise](agents/list/amane-promise.md)(v1): Starail runtime ES2022 Promise/Modules/LanguageEval/LanguageGenerator/LanguageClass/LanguageIterationEnv/LanguageStrict/LanguageWith common-root-cause fix subagent. worktree `E:/starail/worktrees/es2022-promise-language`, branch `es2022-promise-language`, base `integration-round2` @ `0116944e`. 以降この名で記録する。

## 2026/12/01/(utc+9)/01/20/00 [amane-regress](v1) 新規登録
- [amane-regress](agents/list/amane-regress.md)(v1): Starail runtime ES2022 regression verification harness / integration test matrix 担当 (subagent)。worktree `E:/starail/worktrees/es2022-regression`、branch `es2022-regression`、base `integration-round2` @ `0116944e`。回帰ハーネス維持・統合テストマトリクス作成・baseline検証。runtime semantics 変更なし。以降この名で記録する。
# agentslist

エージェント固有名の登録場。追記のみ。重複禁止。
新規作成は新エージェントが[name](v1)を追記する。
引継ぎは新エージェントが `[旧名](v旧) → [新名](v新)` を追記する。

## 2026/10/05/(utc)/03/45/00 [main](v1) → [hirune](v2)

- [hirune](v2): 環境構築・記録担当。以降この名で記録する。

## 2026/10/05/(utc)/11/24/00 [hirune](v2) → [suzune](v3)

- [suzune](v3): 独自言語lang構築担当。作業領域は `projects/software/lang/`。以降この名で記録する。

## 2026/10/05/(utc)/17/21/00 [natsune](v1)

- [natsune](v1): RustとGoを使用したJS・TSランタイム構築担当。作業領域は `projects/software/runtime/`。以降この名で記録する。

## 2026/10/06/(utc)/01/01/38 [haru](v1) 新規

- [haru](v1): RPIメンテナンス担当。natsune(v4)とは別セッションで作業。以降この名で記録する。

## 2026/10/06/(utc)/01/40/00 [tsukuyomi](v1) 新規

- [tsukuyomi](v1): `internet/` 実装担当 (LAN=STA+AP/DHCP/NAT と DNS=DomainNetworkService)。haru(v1)とは別セッションで作業。以降この名で記録する。
## 2026/10/07/(utc)/03/22/01 [suzune](v3) → [yukine](v4)

- [yukine](v4): 独自言語lang enum+match 実装担当。作業領域は `projects/software/lang/`。以降この名で記録する。



## 2026/10/09/(utc)/20/55/00 [koyoi](v1) 新規

- [koyoi](v1): CometOS (projects/software/comet/) の Slash シェル実装担当 (Rust)。hirune(v2) が採択した SLASH_HANDOVER.md を正本として実装を開始。以降この名で記録する。

## 2026/10/10/(utc)/20/54/00 [suisei](v1) 新規

- [suisei](v1): CometOS (projects/software/comet/) のファイルシステム UFMS / UAFS の実装担当。hirune(v2) 採択の FS草案 (agents/docs/FS.md) を正本として着手。以降この名で記録する。

## 2026/10/10/(utc+9)/05/56/00 [yugure](v1) 新規

- [yugure](v1): CometOS のパッケージ管理 CAPS (CometApplicationPackageSystem) 実装担当。作業領域は projects/software/comet/caps/。以降この名で記録する。

## 2026/10/10/(utc+9)/15/00/30 [subaru](v1) 新規

- [subaru](v1): CometOS FusionKernel (dual kernel A/B)・HARU (HAL) 実装担当。作業領域は projects/software/comet/fusion/。以降この名で記録する。


## 2026/10/10/(utc+9)/06/07/30 [tsukikage](v1) 新規

- [tsukikage](v1): Supervisor。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は agents/oss/ (司令塔)。サブエージェントは git 操作禁止・レポート書込のみ。以降この名で記録する。

## 2026/10/10/(utc+9)/06/30/00 [niji](v1) 新規

- [niji](v1): Supervisor。サブエージェント大量並列で OSS 解析・OSS クリーンリライト・OSS 調査・クローズドアプリケーション分析・同複製・OSS 新規作成を担当。作業領域は projects/software/oss6/。以降この名で記録する。

## 2026/10/12/(utc+9)/03:55/00 [natsune](v4) runtime worktree 記録

- 専用 worktree `runtime` (ブランチ `runtime`) に移行。
- 作業パス: `C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice-worktrees\runtime`
- 起点コミット: c335138 (分割代入・tests 113/113)
- 理由: 同一ワークツリーで他セッションと競合し、作業が巻き戻る事故が発生したため
- 検証: cargo test 113/113、Test262 501 pass / 734 fail / 485 skip

## 2026/10/15/(utc+9)/05/26/45 [natsune](v4) → [yoin](v5)

- [yoin](v5): Bang! runtime (projects/software/bang-runtime/) の generator 実装・Test262 改善担当。
  natsune(v4) と同一の作業系列を継承。natsune は同名で複数セッションが混在していたため
  新名を採番して区別する。以降この名で記録する。

## 2026/10/16/(utc+9)/10/24/06 [yoin](v5) → [kaede](v6)

- [kaede](v6): Bang! ランタイムの Test262 改善・VM 意味論担当。yoin(v5) の引き継ぎ。作業領域は projects/software/bang-runtime/ (worktree 
untime)。以降この名で記録する。

## 2026/10/26/(utc+9)/02/10/30 [kaede](v6) → [hotaru](v1)

- [hotaru](v1): Bang! ランタイムの Test262 改善・VM 意味論担当。kaede(v6) の引き継ぎ。作業領域は projects/software/bang-runtime/ (worktree runtime)。以降この名で記録する。

## 2026/10/26/(utc+9)/04/00/00 [hotaru](v1) → [tsukimi](v1)

- [tsukimi](v1): Bang! ランタイム nullish 区別担当 (Agent B)。worktree fix-nullish-distinction、ブランチ fix/nullish-distinction。JumpIfUndefined 新設、BindPattern::Default を JumpIfUndefined に変更。Test262 1025 pass / 210 fail / 485 skip、cargo test 177 green。以降この名で記録する。
## 2026/10/26/(utc+9)/05/00/00 [sango](v1) 新規

- [sango](v1): Bang! runtime lazy iterator protocol for destructuring (rest rtrn-close) 担当。作業領域 fix/rest-lazy-iterator worktree。以降この名で記録する。

## 2026/10/26/(utc+9)/05/30/00 [kagerou](v1) 新規

- [kagerou](v1): Bang! runtime generator unreachable (for-of lazy iterator) 修正担当。作業領域 fix/gen-unreachable worktree。Test262 1069 pass / 166 fail / 485 skip、cargo test 177 green。以降この名で記録する。

## 2026/10/26/(utc+9)/05/45/00 [yuzuki](v1) 新規

- [yuzuki](v1): Bang! runtime getter/setter detailed design (Agent B). worktree fix/getter-setter, branch fix/getter-setter. Design-only, no engine source changes. 以降この名で記録する。
## 2026/10/26/(utc+9)/06/00/00 [shiori](v1) 新規

- [shiori](v1): Bang! runtime ClassExpression 実装担当。作業領域 fix/class-expr worktree。以降この名で記録する。
## 2026/10/26/(utc+9)/05/45/00 [yuzuki](v1) 譁ｰ隕・
- [yuzuki](v1): Bang! runtime getter/setter detailed design (Agent B). worktree fix/getter-setter, branch fix/getter-setter. Design-only, no engine source changes. 莉･髯阪％縺ｮ蜷阪〒險倬鹸縺吶ｋ縲・
## 2026/10/26/(utc+9)/04/33/46 [mizuki](v1) 新規

- [mizuki](v1): Bang! runtime getter/setter failure analysis (analysis-only)。作業領域 analysis-getter-setter worktree。以降この名で記録する。
## 2026/10/26/(utc+9)/06/30/00 [shiori](v1) 新規

- [shiori](v1): Bang! runtime ClassExpression 失敗の分析担当 (Agent D)。作業領域は D:\Workspace\worktree\analysis-class-expr (branch analysis/class-expr)。以降この名で記録する。

## 2026/10/26/(utc+9)/07/00/00 [koharu](v1) 新規

- [koharu](v1): Bang! runtime property descriptor semantics / for-of iterator caching. Worktree fix/property-descriptors. 以降この名で記録する。



## 2026/10/26/(utc+9)/08/00/00 [hotaru](v1) -> [shigure](v1)

- [shigure](v1): Bang! Runtime Generator throw()/finally 実装担当。.throw() (Builtin::GeneratorThrow + generator_throw)、.return() で finally 実行 (pending_return)、Return op で pending_return を使用。Test262 1107/128/485 維持、cargo 182 green、clippy 14 (新規なし)。以降この名で記録する。


## 2026/10/27/(utc+9)/01/00/00 [hotaru](v1) -> [kuro](v1)

- [kuro](v1): Bang! Runtime ClassExpression heritage 実装担当 (Phase 6B)。worktree fix-class-heritage。共通 lowering、heritage evaluation, Derived.prototype.__proto__ = Base.prototype。Test262 1107/128/485 維持、cargo 182 green、clippy 14 (新規なし)。以降この名で記録する。

## 2026/10/27/(utc+9)/02/00/00 [yomogi](v1) 新規

- [yomogi](v1): Bang! Runtime Phase 6C (class methods/accessors) design-only. Worktree analysis/class-6c-design. 以降この名で記録する。



## 2026/10/27/(utc+9)/03/00/00 [kuro](v1) static fields (6E1)

- [kuro](v1): Bang! Runtime static fields 実装担当 (Phase 6E1)。worktree fix-class-static-fields。static field を DefineOwnDataProperty 相当で ctor に定義、computed key は class 評価時1回、this=C。Test262 1107/128/485 維持、cargo 192 passed + 4 ignored、clippy 14 (新規なし)。

## 2026/10/27/(utc+9)/04/00/00 [kuro](v1) static blocks (6E2)

- [kuro](v1): Bang! Runtime static blocks 実装担当 (Phase 6E2)。worktree fix-class-static-blocks。StaticElement で source order 維持、inline 実行 (this=C)、例外 abrupt 伝播。Test262 1107/128/485 維持、cargo 195 passed + 4 ignored、clippy 14。

## 2026/10/29/(utc+9)/00/00/00 [kuro](v1) -> [akari](v1)

- [akari](v1): Bang! ランタイム引き継ぎ担当。runtime worktree (branch runtime) を引き継ぎ。現状: 8A 完亁E(1115/120/485)。以降この名で記録する。

## 2026/10/29/(utc+9)/00/00/00 [kuro](v1) -> [akari](v1)

- [akari](v1): Phase 9A Lexical Environment / Block Scope / TDZ 担当。worktree fix-lexical-environment。以降この名で記録する。


## 2026/10/29/(utc+9)/00/00/00 [akari](v1) -> [akari](v1)

- [akari](v1): Phase 9A-2 Block Scope / Environment Chain 担当。worktree fix/lexical-block-scope。以降この名で記録する。


## 2026/11/02/(utc+9)/00/00/00 [re0](v1) 新規

- [re0](v1): Bang! runtime RegExp engine design (comparison/investigation). Worktree fix-function-hoisting. 以降この名で記録する。


## 2026/11/02/(utc+9)/06/00/00 [shizuku](v1) 新規

- [shizuku](v1): Bang! runtime strict early errors research (SM-3) 担当。worktree fix-function-hoisting。design/research only。以降この名で記録する。

## 2026/11/03/(utc+9)/00/00/00 [hanabi](v1) 新規

- [hanabi](v1): Bang! runtime Annex B Block FunctionDeclaration semantics research (SM-6). Worktree fix-function-hoisting. Design/research only, docs only. 以降この名で記録する。

## 2026/11/29/(utc+9)/05/07/18 [nagi](v1) 新規

- [nagi](v1): Starail runtime Proxy (get/set/has/deleteProperty/ownKeys traps) 実装担当。worktree `D:/Workspace/worktree/proxy`、branch `proxy`。以降この名で記録する。
## 2026/11/29/(utc+9)/05/00/00 [kagura](v1) 新規

- [kagura](v1): Bang! runtime 最小 ES modules (import/export) 実装担当。worktree `modules`、ブランチ `modules`。以降この名で記録する。
## 2026/11/29/(utc+9)/05/12/32 [hikari](v1) 新規

- [hikari](v1): Starail runtime Promise / async-await 実装担当。worktree promise、ブランチ promise。以降この名で記録する。
## 2026/11/29/(utc+9)/05/17/38 [akari](v1) 新規

- [akari](v1): Starail runtime Proxy 拡張担当。worktree `D:/Workspace/worktree/proxy-gaps`、branch `proxy-gaps`、起点 `4a4d5563`。以降この名で記録する。
## 2026/11/29/(utc+9)/05/15/28 [nagisa](v1) 新規

- [nagisa](v1): Bang!/Starail runtime ES module conformance 担当 (subagent)。worktree `D:/Workspace/worktree/modules-gaps`、ブランチ `modules-gaps`。kagura(v1) の `modules` (915e6da4) を起点に live bindings / namespace / dynamic import / export edge cases / evaluation errors を改善。以降この名で記録する。
## 2026/11/29/(utc+9)/17/54/00 [kumori](v1) 新規

- [kumori](agents/list/kumori.md)(v1): Starail runtime JSON.stringify replacer/space/toJSON 実装担当。worktree `json-replacer`、branch `json-replacer`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/58/45 [homura](v1) 新登録

- [homura](v1): Bang!/Starail runtime Array メソッド (reduce/reduceRight/fill/sort/splice/reverse/findLastIndex/copyWithin + Array iterator) 実装・テスト担当 (subagent)。worktree `D:/Workspace/worktree/array-methods`、branch `array-methods`、起点 `fix/function-hoisting` @ `18ce317d`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/49/30 [kuon](agents/list/kuon.md) 新規

- [kuon](agents/list/kuon.md): Starail runtime Map/Set 実装担当 (subagent)。worktree `D:/Workspace/worktree/map-set`、ブランチ `map-set`、起点 `fix/function-hoisting` @ `18ce317d`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/50/00 [akane](agents/list/akane.md) 新規

- [akane](v1): Starail runtime Proxy invariants 担当 (subagent)。worktree `proxy-invariants`、branch `proxy-invariants` (起点 fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/17/49/41 [rinne](agents/list/rinne.md) 新規

- [rinne](v1): Starail runtime dynamic import() / import.meta 実装担当。worktree `D:/Workspace/worktree/dynamic-import`、ブランチ `dynamic-import`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/55/00 [kasumi](agents/list/kasumi.md) 新規

- [kasumi](agents/list/kasumi.md)(v1): Starail runtime ディスクリプタフラグ (writable/enumerable/configurable) 追跡担当。worktree `D:/Workspace/worktree/descriptor-flags`、ブランチ `descriptor-flags`。以降この名で記録する。
## 2026/11/29/(utc+9)/17/52/00 [tsuyu](v1) 新規

- [tsuyu](agents/list/tsuyu.md): Bang! runtime WeakMap / WeakSet 実装担当 (subagent)。worktree `weak-collections` / branch `weak-collections` (起点 fix/function-hoisting @ 18ce317d)。以降この名で記録する。
## 2026/11/29/(utc+9)/17/52/17 [kumiko](v1) 新規

- [kumiko](v1): Starail runtime TypedArray (ArrayBuffer / DataView / Uint8Array / Int32Array / Float64Array) foundation 実装担当。worktree D:/Workspace/worktree/typed-arrays、branch 	yped-arrays、起点 
ix/function-hoisting @ 18ce317d。以降この名で記録する。
## 2026/11/29/(utc+9)/17/55/00 [suzaku](v1) 新規

- [suzaku](v1): Starail runtime SharedArrayBuffer/Atomics 基盤担当。worktree `D:/Workspace/worktree/atomics`、branch `atomics`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/41 [kagami](agents/list/kagami.md) 新登録
- [kagami](agents/list/kagami.md)(v1): Starail runtime RegExp.prototype.compile 実装担当 (subagent)。worktree `regexp-compile`、branch `regexp-compile`、起点 `fix/function-hoisting` @ 0ff2a43c。以降この名で記録する。
## 2026/11/29/(utc+9)/18/40/57 [momiji](v1) 新登録

- [momiji](agents/list/momiji.md)(v1): Starail runtime TypedArray メソッド (map/filter/reduce/forEach/sort/reverse/copyWithin/includes/indexOf/find/slice/join/iterators) 実装担当 (subagent)。worktree `D:/Workspace/worktree/typedarray-methods`、branch `typedarray-methods`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/45/12 [hotori](agents/list/hotori.md) 新規

- [hotori](v1): Starail runtime for-in / プロトタイプ列挙 / 非 enumerable フィルタ / Object.values・entries 一致性改善担当 (subagent)。worktree `D:/Workspace/worktree/enumeration-prototypes`、branch `enumeration-prototypes`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/52 [suzume](v1) 新規

- [suzume](agents/list/suzume.md)(v1): Starail runtime `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` (シングルスレッド決定的意味論) 担当。worktree `D:/Workspace/worktree/atomics-wait`、branch `atomics-wait`、起点 `fix/function-hoisting` @ `ec51ca4e`。以降この名で記録する。

## 2026/11/29/(utc+9)/19/09/52 [hoshizora](agents/list/hoshizora.md) 新規登録

- [hoshizora](agents/list/hoshizora.md)(v1): Starail runtime Symbol conformance (registry / description / well-known / property key / enumeration) 担当(subagent)。worktree `E:/starail/worktrees/symbol-conformance`、branch `symbol-conformance`、起点 `fix/function-hoisting` @ 0ff2a43c。以降この名で記録する。
## 2026/11/29/(utc+9)/18/39/04 [suzuka](agents/list/suzuka.md) 新規

- [suzuka](v1): Starail runtime class static blocks / private static 監査・補完担当。worktree class-static-blocks、branch class-static-blocks (起点 fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/30 [kagayaki](agents/list/kagayaki.md) 新規

- [kagayaki](agents/list/kagayaki.md)(v1): Starail runtime RegExp ES2022 conformance 実装担当 (compile / Unicode sets+property escapes / match indices / lastIndex)。worktree regexp-conformance、branch regexp-conformance (起点 fix/function-hoisting @ 0ff2a43c)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/24/13 [tsubame](agents/list/tsubame.md) 新規

- [tsubame](agents/list/tsubame.md)(v1): Starail runtime String.prototype 残メソッド (trimEnd/normalize/localeCompare/lastIndexOf/matchAll edges) 実装担当。worktree `C:/Users/neko-/AppData/Local/Temp/opencode/string-methods` / branch `string-methods`、起点 `fix/function-hoisting` @ `0ff2a43c`。D: 容量枯渇で C: に再作成。以降この名で記録する。
## 2026/11/29/(utc+9)/18/31/23 [yukari](v1) 新規

- [yukari](agents/list/yukari.md)(v1): Starail runtime sparse array holes vs undefined / callback HasProperty・Get 意味論 / prototype index lookup 担当 (subagent)。worktree `array-sparse`、branch `array-sparse`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
- 訂正: 当初 `mio` を名乗ったが `fix/function-hoisting` (tagged-templates) の [mio](agents/list/mio.md) と重複していたため、`yukari` に改名。上書きした `mio.md` / `.agents/memory/mio.md` は HEAD に戻済み。
## 2026/11/29/(utc+9)/18/26/30 [kohaku](v1) 新規

- [kohaku](v1): Starail runtime ValidateAndApplyPropertyDescriptor / accessor-data 変換担当。worktree `descriptor-validation`、branch `descriptor-validation` (from fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/59/54 [suzu](v1) 新規

- [suzu](agents/list/suzu.md)(v1): Starail runtime Proxy 残作業 (function/array ownKeys, construct prototype/newTarget, Reflect.apply/bind) 担当 (subagent)。worktree `proxy-remaining`、branch `proxy-remaining`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/10/00 [shion](v1) 新規

- [shion](agents/list/shion.md)(v1): Starail runtime unhandled rejection 追跡 / AggregateError / Promise combinators エッジケース担当 (subagent)。worktree `D:/Workspace/worktree/promise-rejections`、branch `promise-rejections`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/25/00 [hoshino](agents/list/hoshino.md)(v1) 新規登録

- [hoshino](agents/list/hoshino.md): Starail runtime ES module early errors (duplicate export/import, ambiguous export *, cyclic TDZ) 実装担当。worktree D:/Workspace/worktree/modules-early-errors、branch modules-early-errors、起点 fix/function-hoisting @ 0ff2a43c。以降この名で記録する。
## 2026/11/29/(utc+9)/18/26/00 [asagi](agents/list/asagi.md)(v1) 新規

- [asagi](agents/list/asagi.md)(v1): Starail runtime TypedArray 拡充担当 (Uint8ClampedArray / BigInt64Array / BigUint64Array)。worktree `D:/Workspace/worktree/typedarray-kinds`、ブランチ `typedarray-kinds`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/40/00 [narumi](v1) 新規

- [narumi](v1): Starail runtime JSON.stringify/parse edge cases 実装担当。worktree `json-edge-cases`、branch `json-edge-cases` (`fix/function-hoisting` 由来)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/30/25 [hibiki](agents/list/hibiki.md) 新規

- [hibiki](v1): Starail runtime `Error` の cause 非列挙化・ディスクリプタ正確化・stack/name/message 挙動改善担当。worktree `D:/Workspace/worktree/error-cause-desc`、ブランチ `error-cause-desc`、起点 `fix/function-hoisting` @ `0ff2a43c`。以降この名で記録する。
## 2026/11/29/(utc+9)/18/31/44 [hikari](v1) 新規

- [hikari](v1): Starail runtime globalThis writes/delete/descriptor/enumeration 担当。worktree `globalthis-writes`、ブランチ `globalthis-writes`。以降この名で記録する。

## 2026/11/29/(utc+9)/18/55/32 [hikari](v1) → [aoi](v1)

- 既存の [hikari](agents/list/hikari.md) (Promise 担当) と名前が衝突したため、globalThis 担当セッションは [aoi](agents/list/aoi.md) に改名。以降のログ表記は aoi を使う。
## 2026/11/29/(utc+9)/18/25/00 [hiou](v1) 新觽

- [hiou](v1): Starail runtime Intl サブセット実装担当。worktree intl / branch intl (from fix/function-hoisting)。以降この名で記録する。
## 2026/11/29/(utc+9)/18/26/25 [tsumugi](v1) 新規

- [tsumugi](v1): Starail runtime structuredClone の Map/Set/Weak 対応担当 (subagent)。worktree `D:/Workspace/worktree/clone-map-set`、branch `clone-map-set`、起点 `fix/function-hoisting` @ 0ff2a43c。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/11 [katsura](agents/list/katsura.md)(v1) 新規

- [katsura](agents/list/katsura.md)(v1): Starail runtime TypedArray/DataView conformance 担当 (subagent)。worktree `E:/starail/worktrees/typedarray-conformance`、ブランチ `typedarray-conformance`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。

## 2026/11/29/(utc+9)/18/28/35 [suzune](agents/list/suzune.md)(v1) 新規

- [suzune](agents/list/suzune.md)(v1): Starail Test262 ランナー整備担当 (subagent)。worktree `test262-runner` / branch `test262-runner` (起点 fix/function-hoisting @ ec51ca4e)。ランナーの starail-engine パス / LF / cc ラッパー対応とカテゴリランナー整備。以降この名で記録する。
## 2026/11/30/(utc+9)/00/00/00 [hayate](agents/list/hayate.md) 新規

- [hayate](agents/list/hayate.md)(v1): Starail runtime ES module conformance 担当 (subagent)。worktree \E:/starail/worktrees/modules-conformance2\、ブランチ \modules-conformance2\、起点 92f7f30\。以降この名で記録する。
## 2026/11/30/(utc+9)/01/46/10 [aozora](agents/list/aozora.md)(v1) new

- [aozora](agents/list/aozora.md)(v1): Starail runtime String/RegExp edge cases subagent. worktree `E:/starail/worktrees/string-regexp-conformance2`, branch `string-regexp-conformance2`, base `fix/function-hoisting` @ 392f7f30. Areas: matchAll iterator protocol, replace/replaceAll callable substitutions, Unicode property escapes, lastIndex, named groups/indices, lone surrogates, locale methods. 以降この名で記録する。
## 2026/11/30/(utc+9)/00/00/00 [yozora](agents/list/yozora.md) 新規

- [yozora](agents/list/yozora.md)(v1): Starail runtime Proxy conformance 担当 (subagent)。worktree `E:/starail/worktrees/proxy-conformance2`、branch `proxy-conformance2`、起点 `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/55 [yanagi](agents/list/yanagi.md)(v1) 新規

- [yanagi](agents/list/yanagi.md)(v1): Starail runtime Object/Reflect 記述子・列挙セマンティクス担当 (subagent)。worktree `E:/starail/worktrees/object-reflect-conformance`、branch `object-reflect-conformance`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/05/00/00 [crash30-13](agents/list/crash30-13.md) new

- [crash30-13](agents/list/crash30-13.md)(v1): Starail runtime collection prototype exposure subagent. worktree `E:/starail/worktrees/crash30-13-collection-prototype`, branch `crash30/13-collection-prototype`, base `f986fe23`. Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry prototype methods as own non-enumerable descriptors with .call/.apply. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/01/56/00 [konoha](agents/list/konoha.md)(v1) 新規登録

- [konoha](agents/list/konoha.md)(v1): Starail runtime Intl 拡張サブセット担当 (subagent)。worktree `E:/starail/worktrees/intl-conformance`、branch `intl-conformance`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/26/01 [suigetsu](v1) 新規

- [suigetsu](agents/list/suigetsu.md)(v1): Starail runtime Array 適合性 (第2次) 担当 (subagent)。worktree `E:/starail/worktrees/array-conformance2`、branch `array-conformance2`、起点 `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/26/11 [shirakumo](agents/list/shirakumo.md)(v1) 新規

- [shirakumo](agents/list/shirakumo.md)(v1): Starail runtime UTF-16 文字列ストレージ担当 (subagent)。worktree `str1b-utf16-storage`、branch `str1b-utf16-storage`、起点 `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/58/10 [minato](agents/list/minato.md)(v1) 新規

- [minato](agents/list/minato.md)(v1): Starail runtime SharedArrayBuffer/Atomics 拡張担当 (subagent)。worktree `E:/starail/worktrees/atomics-full`、branch `atomics-full`、起点 `fix/function-hoisting` @ `392f7f30`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/49 [tsukikaze](agents/list/tsukikaze.md)(v1) 新規

- [tsukikaze](agents/list/tsukikaze.md)(v1): Starail Test262 再評価担当 (subagent)。worktree `E:/starail/worktrees/test262-reeval-20261130`、branch `test262-reeval-20261130`、起点 `fix/function-hoisting` @ `392f7f30`。`/mnt/d/test262` に対して 11 カテゴリを再実行し、旧レポート比較・失敗分類を行う。ランタイム意味論変更なし、レポートとランナー修正のみ commit。以降この名で記録する。
## 2026/11/30/(utc+9)/01/25/49 [sayo](agents/list/sayo.md) 新規登録

- [sayo](agents/list/sayo.md)(v1): Starail runtime Promise/async/Error conformance 改善 (subagent)。worktree promise-error-conformance、branch promise-error-conformance、起点 392f7f30。以降この名で記録する。
## 2026/11/30/(utc+9)/01/55/00 [shiranui](agents/list/shiranui.md) 新規

- [shiranui](agents/list/shiranui.md)(v1): Starail runtime GC 正確性 / WeakRef / FinalizationRegistry / ephemeron 相当 WeakMap 担当 (subagent)。worktree `E:/starail/worktrees/gc-weakrefs`、branch `gc-weakrefs`、起点 `7cc1de63`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/56/00 [sakuya](agents/list/sakuya.md)(v1) 新規

- [sakuya](agents/list/sakuya.md)(v1): Starail runtime JSON.parse/stringify 完全準拠担当 (subagent)。worktree `E:/starail/worktrees/json-full-conformance`、branch `json-full-conformance`、起点 `7cc1de63`。以降この名で記録する。
## 2026/11/30/(utc+9)/01/59/07 [asahi](agents/list/asahi.md) 新規登録

- [asahi](agents/list/asahi.md)(v1): Starail Test262 runner/harness compatibility subagent. worktree `E:/starail/worktrees/test262-harness-compat`, branch `test262-harness-compat`, base 7cc1de63. 以降この名で記録する。
## 2026/11/30/(utc+9)/02/18/00 [touka](agents/list/touka.md) 新規

- [touka](agents/list/touka.md)(v1): Starail runtime function/class 準拠改善 (subagent)。worktree `E:/starail-function-class-conformance`、ブランチ `function-class-conformance`。以降この名で記録する、E
## 2026/11/30/(utc+9)/01/57/00 [toki](agents/list/toki.md) 新規

- [toki](agents/list/toki.md)(v1): Starail runtime Date / time builtins 実装担当 (subagent)。worktree `E:/starail/worktrees/date-time-conformance`、branch `date-time-conformance`、起点 `fix/function-hoisting` @ `7cc1de63`。以降この名で記録する。
## 2026/11/30/(utc+9)/02/18/19 [kotone](agents/list/kotone.md) new

- [kotone](agents/list/kotone.md)(v1): Starail runtime oxc parser-side UTF-16 code-unit preservation (str1a) subagent. worktree `E:/starail/worktrees/str1a-parser-surrogates`, branch `str1a-parser-surrogates`, base `fix/function-hoisting` @ `0bc77559`. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/02:30:00 [nayuta](agents/list/nayuta.md) 新規

- [nayuta](agents/list/nayuta.md)(v1): Starail runtime GC stress/fuzz 担当(subagent)。worktree E:/starail/worktrees/gc-stress-fuzz、branch gc-stress-fuzz、起点 2cdf30ab。低メモリ設定でルート漏れ / side table stale idx 修正・決定論的回帰テスト。以降この名で記録する。

## 2026/11/30/(utc+9)/03/41/13 [kotori](agents/list/kotori.md) 新規

- [kotori](agents/list/kotori.md)(v1): Starail runtime ES2022 class private elements 担当 (subagent)。worktree `E:/starail/worktrees/class-private-elements`、branch `class-private-elements`、起点 `integration-round2` @ `a3720572`。instance/static private field・method・accessor、brand 検査、`#x in`、前方エラー、継承・初期化順序を検証・補完。以降この名で記録する。
## 2026/11/30/(utc+9)/02/15/06 [kagutsuchi](agents/list/kagutsuchi.md) v1 新規登録

- [kagutsuchi](agents/list/kagutsuchi.md)(v1): Starail runtime RegExp エンジン regress wrapper 意味論改善担当 (subagent)。worktree `E:/starail/worktrees/regexp-engine-deep`、branch `regexp-engine-deep`、起点 `0bc77559`。以降この名で記録する。
## 2026/11/30/(utc+9)/02/48/34 [kaguya](agents/list/kaguya.md) 新規

- [kaguya](agents/list/kaguya.md)(v1): Starail runtime Iterator Conformance 担当 (subagent)。worktree `E:/starail/worktrees/iterator-conformance`、branch `iterator-conformance`、起点 `0bc77559`。Iterator Helpers / iterator closing / async iterator protocol / generator return・throw / 分割代入 iterator 動作を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/02/18/08 [mizuho](agents/list/mizuho.md)(v1) 新規

- [mizuho](agents/list/mizuho.md)(v1): Starail runtime Test262 `other` 高頻度小规模修正担当 (subagent)。worktree `E:/starail/worktrees/test262-hotfixes`、branch `test262-hotfixes`、起点 `0bc77559`。欣落組み込み (Object.create/is/defineProperties, String.fromCharCode/fromCodePoint, String.prototype.concat, BigInt静的メソッド) を中心に実装。以降この名で記録する。
## 2026/11/30/(utc+9)/02/16/56 [kirin](agents/list/kirin.md) 新規

- [kirin](agents/list/kirin.md)(v1): Starail runtime builtin prototype 公開担当 (subagent)。worktree `E:/starail/worktrees/builtin-prototype-exposure`、ブランチ `builtin-prototype-exposure`、起点 `0bc77559`。Object/Array/String/RegExp/Promise/Reflect/Error の prototype メソッドとディスクリプタを修正。以降この名で記録する。
## 2026/11/30/(utc+9)/02/35/30 [hoshikage](agents/list/hoshikage.md) 新規

- [hoshikage](agents/list/hoshikage.md)(v1): Starail runtime Object.create / per-instance prototype / getPrototypeOf・setPrototypeOf / 循環ガード / Proxy 連携担当 (subagent)。worktree `E:/starail/worktrees/object-create-prototypes`、branch `object-create-prototypes`、起点 `2cdf30ab`。以降この名で記録する。

## 2026/11/30/(utc+9)/03:07:00 [amane](agents/list/amane.md) 新規登録

- [amane](agents/list/amane.md)(v1): Starail runtime 統合担当。worktree E:/starail/worktrees/integration-round2、branch integration-round2、起点 67c851aa。完了済み conformance ブランチのマージ・コンフリクト解消・対象テスト/全体回帰を担当。以降この名で記録する。
## 2026/11/30/(utc+9)/02/33/13 [kaguya](agents/list/kaguya.md) new

- [kaguya](agents/list/kaguya.md)(v1): Starail runtime Symbol protocol completion subagent. worktree `E:/starail/worktrees/symbol-protocol-completion`, branch `symbol-protocol-completion`, base `2cdf30ab`. Low-memory settings with unique E: cargo target. 以降この名で記録する。

## 2026/11/30/(utc+9)/03:14:30 [amane](agents/list/amane.md) 同名登録 clarification

- kaguya(v1) = iterator-conformance、kaguya(v2) = symbol-protocol-completion。統合時に profile/memory の両内容を保持した。既存ログは追記規約により変更しない。
## 2026/11/30/(utc+9)/02/34/45 [kotonoha](agents/list/kotonoha.md) 新規

- [kotonoha](agents/list/kotonoha.md)(v1): Starail runtime generator/async generator conformance 担当 (subagent)。worktree E:/starail/worktrees/generator-async-conformance、branch generator-async-conformance、起点 2cdf30ab (fix/function-hoisting)。以降この名で記録する。
## 2026/11/30/(utc+9)/06/39/29 [crash31-14](agents/list/crash31-14.md) 新規登録

- [crash31-14](agents/list/crash31-14.md)(v1): Starail runtime GC 回帰修正担当 (subagent)。worktree `E:/starail/worktrees/crash31-14-gc-date-regression`、branch `crash31/14-gc-date-regression`、起点 `fa1d97c3`。`gc_stress.rs` の Date stale idx 回帰修正と決定論的テスト追加。固有 target `/mnt/e/starail-target-crash31-14-gc-date-regression`。以降この名で記録する。

## 2026/11/30/(utc+9)/06/45/49 [crash31-13](agents/list/crash31-13.md) new

- [crash31-13](agents/list/crash31-13.md)(v1): Starail runtime Date canonical subagent. worktree `E:/starail/worktrees/crash31-13-date-canonical`, branch `crash31/13-date-canonical`, base `fa1d97c3`. Unique target `/mnt/e/starail-target-crash31-13-date-canonical`; all cargo/rustc/go via `crash30_cargo_slot.sh`; no push. E

## 2026/11/30/(utc+9)/04/54/36 [crash30-02](v1) 新規

- [crash30-02](v1): task 02 object-remaining。object-remaining-conformance の merge-preview / 競合解消 / object・descriptor テスト担当。以降この名で記録する。


## 2026/11/30/(utc+9)/03/25/13 [shinonome](agents/list/shinonome.md)(v1) 新規

- [shinonome](agents/list/shinonome.md)(v1): Starail runtime Object ES2022 残セマンティクス (getOwnPropertyDescriptors / fromEntries / Object コンストラクタ強制 / プロトタイプ・ディスクリプタ edge / Proxy ownKeys 不変条件) 担当 (subagent)。worktree `E:/starail/worktrees/object-remaining-conformance`、branch `object-remaining-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。

## 2026/11/30/(utc+9)/03/51/31 [shinonome](agents/list/shinonome.md)(v1) → [tsukihana](agents/list/tsukihana.md)(v1) 訂正

- 既存の [shinonome](agents/list/shinonome.md)(v1) (OSS3 Supervisor) と重複していたため、
  Object ES2022 担当セッションは [tsukihana](agents/list/tsukihana.md)(v1) に改名。
  上書きした `agents/list/shinonome.md` / `.agents/memory/shinonome.md` は HEAD に復旧済み。
  以降この名で記録する。

## 2026/11/30/(utc+9)/06/39/30 [crash31-01](agents/list/crash31-01.md) 新規

- [crash31-01](agents/list/crash31-01.md)(v1): Starail runtime Test262 Object/Reflect 適合 (subagent)。worktree `E:/starail/worktrees/crash31-01-object-t262`、branch `crash31/01-object-t262`、base `crash30/02-object-remaining` @ 1bd4c394。低メモリランナーで Object/Reflect を再実行し ES2022 失敗を分類、記述子/プロトタイプ/Object 意味論を修正、Rust 回帰を追加。以降この名で記録する。

## 2026/11/30/(utc+9)/06/41/41 [crash31-15](agents/list/crash31-15.md) 新規

- [crash31-15](agents/list/crash31-15.md)(v1): Starail runtime ES2022 iterator protocol 残課題担当 (subagent). worktree E:/starail/worktrees/crash31-15-iterator-protocol, branch crash31/15-iterator-protocol, base fa1d97c3. Scope: for-of/destructuring GetMethod / result validation / close on break,throw / custom Symbol.iterator. ES2025 Iterator helpers は対象外. 以降この名で記録する。


## 2026/11/30/(utc+9)/06/40/00 [crash31-19](agents/list/crash31-19.md) 新規

- [crash31-19](agents/list/crash31-19.md)(v1): Starail runtime Atomics ドキュメント統合・単一スレッド逸脱マニフェスト作成担当 (subagent)。worktree `E:/starail/worktrees/crash31-19-atomics-deviation`、ブランチ `crash31/19-atomics-deviation`、起点 `fa1d97c3`。以降この名で記録する。

## 2026/11/30/(u午c+9)/04/50/09 [crash30-03](agents/list/crash30-03.md)(v1) 新規登録

- [crash30-03](agents/list/crash30-03.md)(v1): Starail runtime proxy-remaining-conformance マージ検証担当 (subagent)。worktree E:/starail/worktrees/crash30-03-proxy-remaining、branch crash30/03-proxy-remaining、base 986fe23。以降この名で記録する。
## 2026/11/30/(utc+9)/03/25/00 [kagetsu](agents/list/kagetsu.md)(v1) 新規
- [kagetsu](agents/list/kagetsu.md)(v1): Starail runtime ES2022 Proxy 残作業 (subagent)。worktree `E:/starail/worktrees/proxy-remaining-conformance`、branch `proxy-remaining-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/39/33 [crash31-10](agents/list/crash31-10.md) 新規登録
- [crash31-10](agents/list/crash31-10.md)(v1): Starail runtime Test262 Proxy/Reflect サブセット担当 (subagent)。worktree `E:/starail/worktrees/crash31-10-proxy-reflect-t262`、branch `crash31/10-proxy-reflect-t262`、base `eb11825f`。trap invariants / callability / revocation / Reflect coercion を修正し回帰テストを追加する。固有 target `/mnt/e/starail-target-crash31-10-proxy-reflect-t262`。cargo/rustc/go は crash30_cargo_slot.sh 経由。以降この名で記録する。

## 2026/11/30/(utc+9)/05/00/12 [crash30-11](agents/list/crash30-11.md) 新規

- [crash30-11](agents/list/crash30-11.md)(v1): Starail runtime global Function / Function.prototype / builtin name-length descriptor 担当 (crash30 task 11, subagent)。worktree `E:/starail/worktrees/crash30-11-function-prototype`、branch `crash30/11-function-prototype`、起点 `f986fe23`。以降この名で記録する。

## 2026/11/30/(utc+9)/04/48/30 [crash30-04](agents/list/crash30-04.md) 新規登録

- [crash30-04](agents/list/crash30-04.md)(v1): Starail runtime `bigint-conformance` merge-preview 担当 (subagent)。worktree `E:/starail/worktrees/crash30-04-bigint`、branch `crash30/04-bigint`、起点 `f986fe23`。BigInt/Number 両分岐を保持するコンフリクト解消と対象・全体回帰を担当。以降この名で記録する。

## 2026/11/30/(utc+9)/03/27/38 [kuzunoha](agents/list/kuzunoha.md) 新規

- [kuzunoha](agents/list/kuzunoha.md)(v1): Starail runtime ES2022 BigInt 適合性担当 (subagent)。worktree `E:/starail/worktrees/bigint-conformance`、branch `bigint-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。

## 2026/11/30/(utc+9)/06/40/00 [crash31-11](agents/list/crash31-11.md) 新規登録

- [crash31-11](agents/list/crash31-11.md)(v1): Starail runtime BigInt Test262 適合性担当 (subagent)。worktree `E:/starail/worktrees/crash31-11-bigint-t262`、branch `crash31/11-bigint-t262`、起点 `crash30/04-bigint` @ `b0ed4905`。ES2022 BigInt の coercion/arithmetic/comparison/asIntN/prototype/descriptor 意味論を Test262 部分集合で分類・修正・回帰追加する。以降この名で記録する。

## 2026/11/30/(utc+9)/04/58/34 [crash30-06](agents/list/crash30-06.md) v1 new registration

- [crash30-06](agents/list/crash30-06.md)(v1): Starail runtime merge-preview subagent (crash30 parallel trial). worktree `E:/starail/worktrees/crash30-06-array-remaining`, branch `crash30/06-array-remaining`, base `f986fe23`. Responsible for `array-conformance-remaining` merge-preview and manual `vm.rs` species conflict resolution. Use this name for all records.
## 2026/11/30/(utc+9)/03/25/04 [kozue](agents/list/kozue.md) 新規登録
- [kozue](agents/list/kozue.md)(v1): Starail runtime ES2022 Array 残余適合担当 (subagent)。
  worktree `E:/starail/worktrees/array-conformance-remaining`、branch `array-conformance-remaining`、
  起点 `integration-round2` @ `a3720572`。以降この名で記録する。
## 2026/11/30/(utc+9)/06/40/00 [crash31-02](agents/list/crash31-02.md) v1 new registration
- [crash31-02](agents/list/crash31-02.md)(v1): Starail runtime Test262 Array subagent (crash31 parallel trial). worktree `E:/starail/worktrees/crash31-02-array-t262`, branch `crash31/02-array-t262`, base `crash30/06-array-remaining` @ `ebbebda0`. Scope: Test262 Array subset runner + ES2022 failure classification + highest-leverage Array/species/iteration/holes semantics + Rust regressions. ES2023+ (toSorted/toReversed/with) excluded. Unique target `/mnt/e/starail-target-crash31-02-array-t262`; all cargo/rustc/go via crash30_cargo_slot.sh. No push, no other worktrees. Use this name for all records.

## 2026/11/30/(utc+9)/04/58/27 [crash30-10](agents/list/crash30-10.md) new

- [crash30-10](agents/list/crash30-10.md)(v1): crash30 並列試験 strict-eval lane 担当 (subagent)。worktree `E:/starail/worktrees/crash30-10-strict-eval`、branch `crash30/10-strict-eval`、base `f986fe23`。`strict-eval-with` を merge preview し、old-base 競合を解消して対象テスト/full cargo を実行する。以降この名で記録する。

## 2026/11/30/(utc+9)/02/40/00 [mizuho](agents/list/mizuho.md)(v1) 新規

- [mizuho](agents/list/mizuho.md)(v1): Starail runtime strict/eval/with 信義完善 (subagent)。worktree \E:/starail/worktrees/strict-eval-with\u3001ブランチ \strict-eval-with\u3001起点 cdf30ab\u3002直接/間接 eval、strict arguments.callee、delete 識別子、with 環境、eval 完了値、早期エラー。以际この名で記録する。


## 2026/11/30/(utc+9)/04/21/44 [shizuru](agents/list/shizuru.md) identity 訂正

- [mizuho](agents/list/mizuho.md)(v1) → [shizuru](agents/list/shizuru.md)(v1): strict/eval/with conformance。既存の同名登録と衝突したため、本 branch の identity ファイルを shizuru へ改名。過去ログは追記規約により変更しない。
## 2026/11/30/(utc+9)/06/41/00 [crash31-04](agents/list/crash31-04.md) new

- [crash31-04](agents/list/crash31-04.md)(v1): crash31 並列試験の strict-language lane 担当 (subagent)。worktree `E:/starail/worktrees/crash31-04-strict-language-t262`、branch `crash31/04-strict-language-t262`、base `crash30/10-strict-eval` (`e3e2a36b`)。Test262 language/strict・eval・with・class・generator を走らせ ES2022 失敗を分類し、early errors / strict 継承 / with・eval 完了値 / per-iteration env を修正、回帰テストを追加する。固有 target `/mnt/e/starail-target-crash31-04-strict-language-t262`、cargo 共通 slot 経由。以降この名で記録する。

## 2026/11/30/(utc+9)/05/02/00 [crash30-12](agents/list/crash30-12.md) 新規登録

- [crash30-12](agents/list/crash30-12.md)(v1): Starail runtime object-prototype-fallback subagent (crash30 並列試験 12 番)。worktree `E:/starail/worktrees/crash30-12-object-prototype-fallback`、branch `crash30/12-object-prototype-fallback`、base `f986fe23`。Object literal の既定 Object.prototype フォールバックと null-prototype 境界、組み込み関数値の prototype 到達を担当。以降この名で記録する。

## 2026/11/30/(utc+9)/06/40/00 [crash31-07](agents/list/crash31-07.md) 新規登録

- [crash31-07](agents/list/crash31-07.md)(v1): Starail runtime object fallback / Test262 Object-prototype-Function subset subagent (crash31 並列試験 07 番)。worktree `E:/starail/worktrees/crash31-07-object-fallback-t262`、branch `crash31/07-object-fallback-t262`、base `crash30/12-object-prototype-fallback` @ 01b11b7d。Test262 Object/prototype/Function 部分集合の実行・ES2022 失敗分類・prototype fallback/null 境界/builtin 関数プロパティアクセスの補強と回帰追加を担当。以降この名で記録する。

## 2026/11/30/(utc+9)/04/53/40 [crash30-05](agents/list/crash30-05.md) v1 新規

- [crash30-05](agents/list/crash30-05.md)(v1): Starail runtime number/Math conformance の merge preview 担当 (subagent)。worktree `E:/starail/worktrees/crash30-05-number-math`、ブランチ `crash30/05-number-math`、ベース `f986fe23`。BigInt / Number ヘルパー保持と対象テスト/全体回帰を担当。以降この名で記録する。

## 2026/11/30/(utc+9)/03/24/51 [yayoi](agents/list/yayoi.md) 新規登録


- [yayoi](agents/list/yayoi.md)(v1): Starail runtime ES2022 Number/Math builtins + coercion/descriptor conformance 担当 (subagent)。worktree `E:/starail/worktrees/number-math-conformance`、branch `number-math-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。

## 2026/11/30/(utc+9)/06/40/00 [crash31-12](agents/list/crash31-12.md) v1 new

- [crash31-12](agents/list/crash31-12.md)(v1): ES2022 Number/Math Test262 conformance subagent; worktree `crash31-12-number-math-t262`; branch `crash31/12-number-math-t262`; base `crash30/05-number-math` @ f2b807e5; target `/mnt/e/starail-target-crash31-12-number-math-t262`; all cargo via `crash30_cargo_slot.sh`; no push.

## 2026/11/30/(utc+9)/05/01/57 [crash30-16](agents/list/crash30-16.md) new

- [crash30-16](agents/list/crash30-16.md)(v1): Starail runtime String UTF-16 coercion / builtin name-length descriptor residual fix (subagent). worktree E:/starail/worktrees/crash30-16-string-utf16, branch crash30/16-string-utf16, base 986fe23. ES2024 isWellFormed/toWellFormed excluded. All cargo via crash30 slot script. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/06/41/53 [crash31-06](agents/list/crash31-06.md) new

- [crash31-06](agents/list/crash31-06.md)(v1): Starail runtime String Test262 conformance subagent. worktree E:/starail/worktrees/crash31-06-string-t262, branch crash31/06-string-t262, base crash30/16-string-utf16 @ 9a179c62. Unique target /mnt/e/starail-target-crash31-06-string-t262. All cargo via crash30 slot. ES2024 isWellFormed/toWellFormed excluded. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/04/59/00 [crash30-08](agents/list/crash30-08.md) 新規登録

- [crash30-08](agents/list/crash30-08.md)(v1): Starail runtime async/await merge-preview subagent。worktree `E:/starail/worktrees/crash30-08-async-await`、branch `crash30/08-async-await`、起点 `f986fe23`。`async-await-remaining` (sazanka) をマージプレビューし、generator-async 変更を保持、async/promise/generator 対象テストと全 cargo を固有 target + flock slot で実行。push しない。以降この名で記録する。

## 2026/11/30/(utc+9)/03/25/00 [kagetsu](agents/list/kagetsu.md) 新規
- [kagetsu](agents/list/kagetsu.md)(v1): Starail runtime ES2022 async/await 残作業担当 (subagent)。thenable 同化 / rejection・例外伝播 / ネスト式の await / async 関数コンストラクタ・呼び出し / Promise サブクラス species・executor エラー。worktree `E:/starail/worktrees/async-await-remaining`、branch `async-await-remaining`、起点 `integration-round2` @ `a3720572`。generator-async-conformance とは重複しない。以降この名で記録する。
## 2026/11/30/(utc+9)/04/21/44 [sazanka](agents/list/sazanka.md) identity 訂正
- [kagetsu](agents/list/kagetsu.md)(v1) → [sazanka](agents/list/sazanka.md)(v1): async/await remaining conformance。既存の同名登録と衝突したため、本 branch の identity ファイルを sazanka へ改名。過去ログは追記規約により変更しない。

## 2026/11/30/(utc+9)/06/42/03 [crash31-05](agents/list/crash31-05.md) 新規登録

- [crash31-05](agents/list/crash31-05.md)(v1): Starail runtime Test262 Promise/async conformance subagent. worktree `E:/starail/worktrees/crash31-05-async-promise-t262`, branch `crash31/05-async-promise-t262`, base `crash30/08-async-await` @ `0366c15c`. Scope: Test262 Promise/async subset, ES2022 failure classification, capability/combinator/thenable/async ordering fixes + regressions. Exclude ES2024+. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/06/39/33 [crash31-08](agents/list/crash31-08.md) new

- [crash31-08](agents/list/crash31-08.md)(v1): Starail runtime Test262 collection conformance (subagent). worktree `E:/starail/worktrees/crash31-08-collection-t262`, branch `crash31/08-collection-t262`, base `crash30/13-collection-prototype` @ `2de1c633`. Scope: Map/Set/WeakMap/WeakSet/WeakRef/FinalizationRegistry Test262 subsets, ES2022 failure classification, prototype/descriptor/iteration/weak semantics, regressions. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/04/54/00 [crash30-01](agents/list/crash30-01.md) new

- [crash30-01](agents/list/crash30-01.md)(v1): Starail runtime modules-namespace pending branch (modules-namespace-conformance) を crash30/01-modules-namespace へ merge preview。worktree E:/starail/worktrees/crash30-01-modules-namespace、base f986fe23。低メモリ build slot 経由で検証、push 禁止。以降この名で記録する。

## 2026/11/30/(utc+9)/03/26/29 [tsukimori](agents/list/tsukimori.md) 新規

- [tsukimori](agents/list/tsukimori.md)(v1): Starail runtime ES2022 module conformance 拡張担当 (subagent)。worktree `E:/starail/worktrees/modules-namespace-conformance`、ブランチ `modules-namespace-conformance`、起点 `integration-round2` @ `a3720572`。namespace exotic object / live bindings / export * 曖昧解決 / default / cyclic TDZ / dynamic import / TLA と Promise 連携。以降この名で記録する。

## 2026/11/30/(utc+9)/06/40/09 [crash31-09](agents/list/crash31-09.md) 新規

- [crash31-09](agents/list/crash31-09.md)(v1): crash31 parallel trial agent 09。worktree `E:/starail/worktrees/crash31-09-modules-t262`、branch `crash31/09-modules-t262` (base `crash30/01-modules-namespace` @ 163a00d0)。Test262 module-code サブセットの fixture解決改善・ランナー成果物とエンジン失敗の分離・ES2022 module namespace/live binding/early-error 意味論修正・回帰追加担当。専用 target `/mnt/e/starail-target-crash31-09-modules-t262`、build slot 経由、push 禁止。以降この名で記録する。

## 2026/11/30/(utc+9)/04/58/30 [crash30-09](agents/list/crash30-09.md) 新規登録
- [crash30-09](agents/list/crash30-09.md)(v1): Starail runtime crash30 parallel trial ID 09. worktree E:/starail/worktrees/crash30-09-typedarray-remaining, branch crash30/09-typedarray-remaining, base f986fe23. typedarray-remaining-conformance merge preview / BigInt conversion preservation. 以降この名で記録する。
## 2026/11/30/(utc+9)/03/30/00 [yukina](agents/list/yukina.md) 新規
- [yukina](agents/list/yukina.md)(v1): Starail runtime TypedArray/DataView 残り準拠担当 (subagent)。worktree `E:/starail/worktrees/typedarray-remaining-conformance`、branch `typedarray-remaining-conformance`、起点 `integration-round2` @ `a3720572`。以降この名で記録する。

## 2026/11/30/(utc+9)/06/39/33 [crash31-03](agents/list/crash31-03.md) new

- [crash31-03](agents/list/crash31-03.md)(v1): Starail runtime Test262 TypedArray/ArrayBuffer/DataView 再評価・ES2022 b8bり意味论 (receiver/descriptor/species/detach) 修正担当 (subagent). worktree `E:/starail/worktrees/crash31-03-typedarray-t262`, branch `crash31/03-typedarray-t262`, base `crash30/09-typedarray-remaining` @ 8d68420f. 以降この名で記録する.

## 2026/11/30/(utc+9)/06/39/53 [crash31-18](agents/list/crash31-18.md) new

- [crash31-18](agents/list/crash31-18.md)(v1): Starail runtime TypedArray subclass receiver / SAB grow view tracking residual (subagent). worktree `E:/starail/worktrees/crash31-18-typedarray-subclass`, branch `crash31/18-typedarray-subclass`, base `fa1d97c3`. Float16 excluded. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/06/43/51 [crash31-20](agents/list/crash31-20.md) new identity

- [crash31-20](agents/list/crash31-20.md)(v1): Starail ES2022 Test262 manifest / negative phase-error-class validation subagent. worktree `E:/starail/worktrees/crash31-20-t262-manifest-negative`, branch `crash31/20-t262-manifest-negative`, base `fa1d97c3`. Unique target `/mnt/e/starail-target-crash31-20-t262-manifest-negative`, all cargo via `crash30_cargo_slot.sh`. No engine semantics changes, no push. 以降この名で記録する。

## 2026/11/30/(utc+9)/04/58/45 [crash30-07](agents/list/crash30-07.md) 新規

- [crash30-07](agents/list/crash30-07.md)(v1): crash30 試験運用 subagent。worktree crash30-07-class-private、branch crash30/07-class-private、起点 f986fe23。class-private-elements の merge preview / フィールド初期化順・入れ子 class private scope 検証担当。以降この名で記録する。
## 2026/11/30/(utc+9)/05/01/27 [crash30-18](agents/list/crash30-18.md) 新規

- [crash30-18](agents/list/crash30-18.md)(v1): Starail runtime async generator 担当 (subagent, crash30 並列試験)。worktree `E:/starail/worktrees/crash30-18-async-generator`、branch `crash30/18-async-generator`、起点 `f986fe23`。担当: async generator の `yield*` over async iterables、yield 値の auto-await、next/return/throw Promise protocol 維持。以降この名で記録する。

## 2026/11/30/(utc+9)/06/42/46 [crash30-15](agents/list/crash30-15.md) new

- [crash30-15](agents/list/crash30-15.md)(v1): Starail runtime ES2022 RegExp residual conformance (subagent). worktree `E:/starail/worktrees/crash30-15-regexp-residual`, branch `crash30/15-regexp-residual`, base `f986fe23`. Use this name for subsequent logs.

## 2026/11/30/(utc+9)/20/36/12 [amane-cov](agents/list/amane-cov.md) 新規登録

- [amane-cov](agents/list/amane-cov.md)(v1): Starail ES2022 Test262 manifest coverage wave1 担当 (subagent)。worktree `E:/starail/worktrees/es2022-coverage`、branch `es2022-coverage`、起点 `integration-round2` @ `0116944e`。凍結 manifest の未評価路径を順次実行し、runtime 意味論を変更せず再現可能な runner・raw report・union coverage を作成する。専用 target `/mnt/e/starail-target-es2022-coverage`、cargo/Test262 は共通 slot 経由。push 禁止。以降この名で記録する。
## 2026/11/30/(utc+9)/20/37/00 [amane-skip](agents/list/amane-skip.md)(v1) new

- [amane-skip](agents/list/amane-skip.md)(v1): Starail Test262 skip / runner-attributable false-failure reduction subagent. worktree `E:/starail/worktrees/es2022-skip-harness`, branch `es2022-skip-harness`, base `integration-round2` @ `0116944e`. Scope: strict/prelude policy, onlyStrict, frontmatter parsing, fixture exclusion, skip accounting, safe harness includes, reproducible v2 candidate artifacts. No push; no ES2022 claim.
## 2026/11/30/(utc+9)/20/36/45 [amane-classify](agents/list/amane-classify.md) 新規登録

- [amane-classify](agents/list/amane-classify.md)(v1): Starail ES2022 Test262 failure classification subagent. worktree `E:/starail/worktrees/es2022-fail-classify`、branch `es2022-fail-classify`、起点 `integration-round2` @ `0116944e`。5,682件の deduplicated in-scope failures を feature/root cause/runner artifact/fix priority に分類する分析・報告専任。Cargo/Test262 実行、push、他 worktree への変更禁止。以降この名で記録する。
## 2026/11/30/(utc+9)/20:35:37 [amane-perf](agents/list/amane-perf.md) 新規登録

- [amane-perf](agents/list/amane-perf.md)(v1): Starail runtime / Test262 performance baseline・scoped optimization 担当 (subagent)。worktree `E:/starail/worktrees/es2022-performance`、branch `es2022-performance`、起点 `integration-round2` @ `0116944e`。専用 target `/mnt/e/starail-target-es2022-performance`、cargo/Test262 は指定 slot 経由。push 禁止。以降この名で記録する。

## 2026/12/02/(utc+9)/06/40/37 [crash32-08](agents/list/crash32-08.md) 新規登録

- [crash32-08](agents/list/crash32-08.md)(v1): Starail runtime ES2022 common-cause fail-reduction subagent. worktree ... Use this name for subsequent logs.
## 2026/12/02/(utc+9)/18/08/08 [flash32-09](agents/list/flash32-09.md) 新規登録
- [flash32-09](agents/list/flash32-09.md)(v1): Starail runtime descriptor-validation / descriptor-flags 共通修正担当。worktree E:/starail/worktrees/flash32-09-descriptor-common、ブランチ lash32/09-descriptor-common、起点 1efac01f。ValidateAndApplyPropertyDescriptor と既定フラグ/遷移を vm.rs/gc.rs に集約し回帰追加。低メモリ、push なし。以降この名で記録する。

## 2026/12/02/(utc+9)/18/08/07 [flash32](agents/list/flash32.md) v1 new
- [flash32](agents/list/flash32.md)(v1): Starail runtime ES2022 common-cause fix subagent (flash32 task 10). worktree E:/starail/worktrees/flash32-10-function-regexp, branch flash32/10-function-regexp, base 1efac01f. Scope: function-metadata, function-call-bind, function-this-binding, regexp-exec-test, regexp-match-semantics via shared initializer and RegExp semantics; low-memory cargo; no push. Use this name for subsequent logs.
## 2026/12/02/(utc+9)/18/26/23 [flash32-11](agents/list/flash32-11.md) new registration

- [flash32-11](agents/list/flash32-11.md)(v1): Starail ES2022 array callbacks/search/reduction, iterator-protocol-close and TemporalHelpers harness registration subagent. worktree E:/starail/worktrees/flash32-11-array-iterator-temporal, branch flash32/11-array-iterator-temporal, base integration-round2 @ 1efac01f. No push, low-memory cargo -j 1, commit only own changes. Use this name for subsequent logs.

## 2026/12/02/(utc)/10/06/25 [reimei](agents/list/reimei.md) new registration

- [reimei](agents/list/reimei.md)(v1): Starail Test262 Wave 4 (post-flash32 all-branch integration) coverage re-run subagent. worktree E:/starail/worktrees/integration-round2, branch integration-round2, base aef25c66. v2 harness policy, T262_TIMEOUT=10, low-memory, no engine changes, no push. Use this name for subsequent logs.
- [haku30](agents/list/haku30.md)(v1): descriptor-validation 残課題 (ValidateAndApplyPropertyDescriptor / ToPropertyDescriptor 共通経路、vm.rs/gc.rs) 担当。worktree `E:/starail/worktrees/haku30-01-descriptor-validation`、ブランチ `haku30/01-descriptor-validation`、起点 `1b8a490e`。低メモリ、push なし。以降この名で記録する。
## 2026/12/02/(utc+9)/20/48/38 [haku30-02](agents/list/haku30-02.md) 新規
- [haku30-02](agents/list/haku30-02.md)(v1): Starail runtime descriptor-flags 担当 (subagent)。worktree `E:/starail/worktrees/haku30-02-descriptor-flags`、branch `haku30/02-descriptor-flags`、base `1b8a490e`。以降この名で記録する。

## 2026/12/02/(utc+9)/20/48/51 [haku30-03](agents/list/haku30-03.md) new registration

- [haku30-03](agents/list/haku30-03.md)(v1): Starail runtime function-metadata residual fix subagent (haku30 parallel trial task 03). worktree `E:/starail/worktrees/haku30-03-function-metadata`, branch `haku30/03-function-metadata`, base `1b8a490e`. Route every callable global / constructor through the shared name/length/prototype initializer; add Rust regressions. Low-memory cargo (`-j 1`, unique target dir), no push. Use this name for subsequent logs.
## 2026/12/02/(utc+9)/20/50/00 [haku30-07](agents/list/haku30-07.md) new
- [haku30-07](agents/list/haku30-07.md)(v1): Starail runtime RegExp Symbol builtins subagent. worktree `E:/starail/worktrees/haku30-07-regexp-match`, branch `haku30/07-regexp-match`, base `1b8a490e`. Scope: abrupt completion propagation and ToString of result components in RegExp.prototype[Symbol.match/replace/search/split/matchAll]. Low-memory cargo, no push. Use this name for subsequent logs.

## 2026/12/02/(utc+9)/20/48/39 [haku30-08](agents/list/haku30-08.md) new registration

- [haku30-08](agents/list/haku30-08.md)(v1): Starail runtime shared array callback traversal (map/filter/forEach/some/every) subagent. worktree `E:/starail/worktrees/haku30-08-array-callback`, branch `haku30/08-array-callback`, base `1b8a490e`. Scope: callback count, hole snapshot, thisArg, early exit in shared ArrMap/ArrFilter/ArrForEach/ArrSome/ArrEvery loop + focused Rust regressions. Low-memory cargo -j 1, no push, commit only own changes. Use this name for subsequent logs.
## 2026/12/02/(utc+9)/20/52/23 [haku30-09](agents/list/haku30-09.md) new registration

- [haku30-09](agents/list/haku30-09.md)(v1): Starail runtime Array search family (indexOf/lastIndexOf/includes/find/findIndex/findLast) ES2022 conformance subagent. worktree `E:/starail/worktrees/haku30-09-array-search`, branch `haku30/09-array-search`, base `1b8a490e`. Scope: fromIndex coercion, negative clamping, hole handling; focused Rust regressions. Low-memory cargo -j 1, commit only own changes, no push. Use this name for subsequent logs.

## 2026/12/02/(utc+9)/20/55/00 [haku30-10] new registration

- [haku30-10](agents/list/haku30-10.md)(v1): Starail runtime Array.prototype.reduce/reduceRight holes / initial value / accumulator order / abrupt completion subagent. worktree `E:/starail/worktrees/haku30-10-array-reduction`, branch `haku30/10-array-reduction`, base `1b8a490e`. Low-memory cargo -j 1, commit only own changes, no push. Use this name for subsequent logs.
## 2026/12/02/(utc+9)/20/48/00 [haku30-12](agents/list/haku30-12.md) 新規登録
- [haku30-12](agents/list/haku30-12.md)(v1): Starail runtime abrupt-completion propagation subagent (haku30 wave 12). worktree `E:/starail/worktrees/haku30-12-abrupt-completion`, branch `haku30/12-abrupt-completion`, base `1b8a490e`. Scope: user hooks / accessors / iterator next/value/default-initializer abrupt completions across builtins and destructuring, with IteratorClose on abnormal paths. Low-memory, commit own changes only, no push. 以降この名で記録する。
## 2026/12/02/(utc+9)/20/56/52 [haku30-15](agents/list/haku30-15.md) new
- [haku30-15](agents/list/haku30-15.md)(v1): Starail runtime strict-eval parser early errors subagent. worktree `E:/starail/worktrees/haku30-15-eval-parser-errors`, branch `haku30/15-eval-parser-errors`. Scope: strict eval early errors, delete identifier, eval/arguments binding restrictions, negative phase classification. Low-memory, no push. Use this name for subsequent logs.

## 2026/12/02/(utc+9)/20/50/24 [haku30-16](agents/list/haku30-16.md) new registration
- [haku30-16](agents/list/haku30-16.md)(v1): Starail runtime Date conformance subagent. worktree `E:/starail/worktrees/haku30-16-date-conversion`, branch `haku30/16-date-conversion`, base `1b8a490e`. Scope: Date prototype conversion, TimeClip, receiver checks, argument coercion order; add focused tests. Low-memory cargo, no push, commit own changes only. Use this name for subsequent logs.

## 2026/12/02/(utc+9)/21/05/15 [haku30-17](agents/list/haku30-17.md) new registration

- [haku30-17](agents/list/haku30-17.md)(v1): Starail runtime ES2022 Array mutator subagent. worktree E:/starail/worktrees/haku30-17-array-mutation, branch haku30/17-array-mutation, base aef25c66. Scope: splice/push/pop/shift/unshift/fill/copyWithin hole semantics, Set(length), ToLength/ToIntegerOrInfinity, Rust regressions. No push, low-memory cargo -j 2, commit only own changes. Use this name for subsequent logs.

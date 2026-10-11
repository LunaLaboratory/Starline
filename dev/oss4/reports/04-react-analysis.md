# 04-react-analysis

- カテゴリ: A
- 対象: react@19.3.0 / https://github.com/facebook/react
- 実施日: 2026/10/10
- 実行者: kagerou-sub-A04

## 要約 (3行以内)

React 19.3.0 (MIT, Meta) を静的解析。reconciler の fiber 基盤・hooks・scheduler・RSC 境界を一次資料で確認した。
LunaLabs では Next.js 経由で React を既に使用中=単独採用。StellaShip 内臓ブラウザ基盤との統合は DOM host config 互換の可否が鍵。
再実装候補は hooks サブセットを提案する。

## 詳細

### 1. 解析対象の特定 (事実)

| 項目 | 値 | 出典 |
|---|---|---|
| バージョン | react 19.3.0 | `ReactVersions.js:21` (`const ReactVersion = '19.3.0';`)、`packages/react/package.json` (`"version": "19.3.0"`) |
| リリース日 | 2026-09-09 | `CHANGELOG.md:1` |
| 取得コミット | b618bbb4422693bbb8d387180687b3f510300f42 (shallow clone) | 既存ローカル shallow clone の `.git/HEAD`・`.git/shallow` を直接閲覧 (git コマンド不使用) |
| ライセンス | MIT / Copyright (c) Meta Platforms, Inc. and affiliates. | `LICENSE` 全文 (21行) |
| 各パッケージ版 | react-reconciler 0.34.0 / scheduler 0.28.0 / react-refresh 0.19.0 / eslint-plugin-react-hooks 7.1.1 / jest-react 0.18.0 | `ReactVersions.js:35-51` (`stablePackages`) |

補足: `ReactVersions.js` 行 8-19 のコメントによれば npm `@latest` は "19.3.0" 形式、`@canary` は "19.3.0-canary-a1c2d3e4" 形式。

### 2. モノレポ構成 (事実)

root `package.json` は `"private": true`・`"workspaces": ["packages/*"]`。主要ワークスペース:

- コア: `react` / `react-dom` / `react-dom-bindings` / `react-reconciler` / `scheduler` / `shared`
- サーバ系: `react-server` (Fizz+Flight) / `react-server-dom-webpack` / `react-server-dom-turbopack` / `react-server-dom-parcel` / `react-server-dom-unbundled` / `react-client` / `react-markup`
- 他レンダラー: `react-art` / `react-test-renderer` / `react-noop-renderer` / `react-native-renderer`
- 周辺: `react-is` / `react-cache` / `use-subscription` / `use-sync-external-store` / `react-refresh` / `eslint-plugin-react-hooks` / `react-devtools-*`

reconciler の公開面は `packages/react-reconciler/src/ReactFiberReconciler.js`。host config は `ReactFiberConfig.js` がプレースホルダ ("This module must be shimmed by a specific renderer." 先頭20行) で、各レンダラー実体 (`ReactFiberConfigDOM.js` 等) にビルド時に差し替わる設計。

### 3. reconciler / fiber アーキテクチャ (事実+解釈)

#### 3.1 Fiber ノード構造

`packages/react-reconciler/src/ReactFiber.js` の `FiberNode` コンストラクタ (行 134-207) のフィールド群:

- Instance: `tag` / `key` / `elementType` / `type` / `stateNode`
- ツリー: `return` (親) / `child` (第一子) / `sibling` (兄弟) / `index`
- 状態: `pendingProps` / `memoizedProps` / `updateQueue` / `memoizedState` / `dependencies` / `mode` / `ref` / `refCleanup`
- 副作用: `flags` / `subtreeFlags` / `deletions`
- 優先度: `lanes` / `childLanes`
- 二重バッファ: `alternate`

行 209-221 の設計コメントが重要: 「コンストラクタ関数 (POJO ではない)。instanceof に頼らない」「C 構造体への移植を見据えた設計」。DEV では `Object.preventExtensions` (行 203-205) でシェイプ固定。`enableObjectFiber` (行 299-301) でクラス版とオブジェクトリテラル版を切り替え可能。

`stateNode` はホスト要素 (DOM ノード等) への参照で、host config の `createInstance` 等の戻り値を格納する (事実: `ReactFiberCompleteWork.js:1346` に `workInProgress.stateNode = instance`。class component は `ReactFiberClassComponent.js:606`、ViewTransition は `ReactFiber.js:884`)

#### 3.2 ダブルバッファリング

`ReactFiber.js` の `createWorkInProgress` (行 322-437) が実装。コメント (行 325-331) に "double buffering pooling technique ... only ever need at most two versions of a tree" と明記:

1. `current.alternate` があればそれを workInProgress として再利用 (プール)
2. 無ければ `createFiber` で新規生成し `current.alternate = wip` の相互リンク
3. `wip.flags = current.flags & StaticMask` (非 static なフラグはリセット)
4. `child` / `memoizedProps` / `memoizedState` / `updateQueue` を current からクローン
5. `dependencies` は render 中に破壊されるため浅いクローンを毎回作る (行 392-407)

`resetWorkInProgress` (行 439-527) は中断・再開時の 2nd pass 用リセット。

#### 3.3 ワークループ (work loop)

`packages/react-reconciler/src/ReactFiberWorkLoop.js`:

- 入口 `performWorkOnRoot` (行 1136) → `prepareFreshStack` (2032) → `renderRootSync` (2632) / `renderRootConcurrent` (2788)
- Sync パス `workLoopSync` (2781-2786) は yield 判定なしで wip が尽きるまで回す (コメント: "Perform work without checking if we need to yield between fiber.")
  concurrent パスは 2 系統:
  - `workLoopConcurrent(nonIdle)` (3065-3079): `yieldAfter = now() + (nonIdle ? 25 : 5)` で自前スライス
  - `workLoopConcurrentByScheduler` (3082-3088): `while (workInProgress !== null && !shouldYield()) performUnitOfWork(...)` と scheduler 協調
- `performUnitOfWork` (3090-3132): `beginWork(current, wip, lanes)` の戻り `next` が null なら `completeUnitOfWork` (親方向へ完了処理・subtreeFlags 集約) へ、あれば `workInProgress = next` と降りる
- 条件分岐は `replaySuspendedUnitOfWork` (3134) で suspend/replay 対応

#### 3.4 effect list

React 19 では旧来の Linked-list 形式の effect list ではなく、各 fiber の `flags` / `subtreeFlags` ビットマスクで表現される (事実: `ReactFiber.js` に `subtreeFlags`・`deletions` があり、`ReactFiberFlags.js` に `NoFlags`/`Placement`/`StaticMask` がある)。commit 側では:

- `flushMutationEffects` (`ReactFiberWorkLoop.js:4018`): `subtreeFlags & MutationMask` と `flags & MutationMask` を見て DOM 変更を適用
- `flushLayoutEffects` (4064): `subtreeFlags & LayoutMask` でレイアウトフェーズを実行
- 順序は mutation → (mutation 後に `root.current = finishedWork` を切替、行 4056-4060) → layout → passive

つまり effect list は二重バッファリングと直交する「差分の伝票」フラグであり、tree traversal は commit 時に treeFlags のマスクを見ながら走る。

### 4. hooks の実装方式 (事実)

`packages/react-reconciler/src/ReactFiberHooks.js` を解析:

- 構造体定義:
  - `Update<S,A>` (行 167-175): `lane`, `revertLane`, `action`, `hasEagerState`, `eagerState`, `next` (リング状キュー)
  - `UpdateQueue<S,A>` (行 177-183): `pending`, `lanes`, `dispatch`, `lastRenderedReducer`, `lastRenderedState`
  - `Hook` (行 197-203): `memoizedState`, `baseState`, `baseQueue`, `queue`, `next` (リンクドリスト!)
  - `Effect` (行 223-229): `tag`, `inst`, `create`, `deps`, `next` (EffectInstance は "Rust terms, a RefCell" とコメント)
- hooks のリンクドリストは `fiber.memoizedState` が先頭、各 hook が `next` で連結 (事実: `mountWorkInProgressHook` 行 983-1002 で `currentlyRenderingFiber.memoizedState = workInProgressHook = hook` / `workInProgressHook = workInProgressHook.next = hook` と明記)
- dispatcher 差し替え: `renderWithHooks` (行 505-567) が `ReactSharedInternals.H` を mount/更新・DEV/PROD で切替 (`HooksDispatcherOnMount` / `HooksDispatcherOnUpdate` / DEV 版)。つまりフック関数は fiber-local なグローバル `H` に委譲する動的ディスパッチ
- `mountWorkInProgressHook` (983) と `updateWorkInProgressHook` (1004) が毎レンダーで呼ばれ、hook 順序が固定なら update は current の hook をクローン再利用
- 配列インデックスではなく「hook の呼び出し順 = リスト順」で Hook は識別される (順序依存は React の Rules-of-hooks として周知。実装上の根拠がこの current/wip の平行走査)
- class 側は `ReactFiberClassUpdateQueue.js` に `Update` キュー構造が同様に存在 (別実装だが同型)
- effect の flush: `mountEffectImpl` (2640) / `updateEffectImpl` (2657)、flush は `packages/react-reconciler/src/ReactFiberCommitEffects.js` の `commitHookEffectListMount` (行 106 付近) で fiber の effect 環状リストを巡る

### 5. scheduler (lanes/priority・time slicing・MessageChannel) (事実)

- 優先度は `packages/scheduler/src/SchedulerPriorities.js` に 6 段階: NoPriority=0, ImmediatePriority=1, UserBlockingPriority=2, NormalPriority=3, LowPriority=4, IdlePriority=5
- lanes は `packages/react-reconciler/src/ReactFiberLane.js`: `TotalLanes = 31` (行 40)、`NoLanes`=0 (42)、`SyncLane`=2 (46)、`SyncLaneIndex`=1 (47)、`InputContinuousLane`=8 (50)、`DefaultLane`=16 (53)、`IdleLane` (106)、`OffscreenLane` (108)。ビットマスクで最大 31 lanes
- time slicing:
  - `frameYieldMs = 5` (`packages/scheduler/src/SchedulerFeatureFlags.js:11`)
  - `shouldYieldToHost()` (`Scheduler.js:459-472`): `timeElapsed < frameInterval` なら続行、超えたら true
  - `forceFrameRate(fps)` (481-496): 0<fps<=125 で間隔調整
  - `workLoop` (193-266): callback が continuation を返したら即 yield、`MarkTaskYield`
- スケジューリング機構 (`Scheduler.js:530-560`): `localSetImmediate` 優先 → `MessageChannel` (postMessage、4ms setTimeout clamp 回避のため port2.postMessage を使って次のマクロタスクで実行) → `setTimeout` フォールバック
- キューは min-heap (`packages/scheduler/src/SchedulerMinHeap.js`) の timerQueue + taskQueue
- reconciler と scheduler の橋渡しは `ReactFiberRootScheduler.js` (root コンテナ管理、`scheduler/src/SchedulerPriorities` の型を import 行 12)。実際の schedule 呼び出しは `ReactFiberWorkLoop.js` / 各 root scheduler から

### 6. react-dom の renderers (DOM・test・art) (事実)

- エントリ (`packages/react-dom/` 直下): `index.js` / `client.js` / `server.js` / `server.node.js` / `server.edge.js` / `static.js` / `profiling.js` / `test-utils.js` など。`react-server-dom-*` 条件付き export も `package.json` に定義
- クライアント実装: `src/client/ReactDOMRoot.js` (createRoot) / `ReactDOMFlushSync.js` / `src/shared/ReactDOM.js`
- DOM バインディング (host config): `packages/react-dom-bindings/src/client/ReactFiberConfigDOM.js` に `createInstance` (行 531) / `supportsMutation = true` (885) / `appendChild` (1028) / `appendChildToContainer` (1078)
- 属性/URL/イベント: `ReactDOMComponent.js` (sanitizeURL を URL 属性に適用、行 538/605/708/2424) / `ReactDOMInput.js` / `ReactDOMSelect.js` / `ReactDOMComponentTree.js` (instance handle 管理) / `src/events/` (イベント委譲システム)
- テストレンダラー: `packages/react-test-renderer/src/ReactFiberConfigTestHost.js` (`createInstance` 行 158 / `appendChild` 90 / `supportsMutation` 278)
- ART (Canvas 描画): `packages/react-art/src/ReactFiberConfigART.js` (`createInstance` 269 / `supportsMutation` 415 / `appendChild` 417)
- ネイティブ系: `packages/react-native-renderer/src/ReactFiberConfigFabric.js` (`createInstance` 180 / `appendChildToContainerChildSet` 566)
- noop レンダラー: `packages/react-noop-renderer/src/ReactFiberConfigNoopNoMutation.js` (supportsMutation=false、テスト・stepping 用)

まとめ: **レンダラーは host config モジュール 1 ファイルを差し替えるだけで入る設計**。DOM に依存するコードは ReactDOM* に閉じ、reconciler 側は `Container`/`Instance`/`TextInstance` の形に一般化されている。

### 7. Server Components の境界 (事実)

- 境界は「ビルド/バンドラー条件」+「Flight シリアライズ」の 2 層:
  - `packages/react/package.json` の exports: `"react-server": "./react.react-server.js"` (行 24-27)、`"jsx-runtime"` も `react-server` 条件 (31)、`"compiler-runtime"` は共通 (39)
  - `packages/react-server-dom-unbundled/src/ReactFlightUnbundledNodeRegister.js` 行 33・57: `use client` ディレクティブを検出 (`node.directive === 'use client'`)
  - `packages/react-client/src/ReactFlightClient.js` 行 1353-1367: client reference に `'"use client"'` 文字列を付与して境界マーク
- サーバ側レンダリング: `packages/react-server/src/ReactFizzServer.js` (SSR ストリーミング、Fizz) と `ReactFlightServer.js` (Flight シリアライズ) が同居。config は環境別 fork (`src/forks/ReactFizzConfig.dom-node.js`, `.dom-edge.js`, `.markup.js` 等)
- クライアント結合層: `react-server-dom-webpack` (client/ + server/ + `ReactFlightWebpackPlugin.js` / `ReactFlightWebpackNodeLoader.js` / `Register`)、turbopack / parcel / unbundled / esm 版も同型
- 返信 (server action) は `ReactFlightReplyServer.js` / `ReactFlightReplyBackingFormData.js` がプロトコル受信側
- stream は `ReactServerStreamConfigNode.js` (Node) / `.dom-edge.js` / `.dom-browser.js` 等

### 8. リバースエンジニアリング: fiber・update queue・commit・例外伝播

#### 8.1 fiber ノード構造の再構成 (結論)

```
Fiber {
  tag, key, elementType, type, stateNode,
  return(親), child, sibling, index,
  pendingProps, memoizedProps, updateQueue, memoizedState, dependencies, mode, ref, refCleanup,
  flags, subtreeFlags, deletions,
  lanes, childLanes, alternate
}
```

- Tree は left-child right-sibling (`return`/`child`/`sibling`)、index は兄弟内位置
- `alternate` で ping-pong する双方向相互リンクがダブルバッファリングの実体
- `stateNode`: function component = その fiber 自身 or null、class = クラスインスタンス、Host = ホストノード、HostRoot = FiberRoot (`ReactFiberUnwindWork.js:95-98` で `workInProgress.stateNode` が FiberRoot として使われる)
- 更新は `updateQueue` (hook なら Update 環状キュー、class なら同型) と `lanes` の組合せで管理

#### 8.2 update queue の流れ (事実+推測)

- `Update` は `pending.next` を繋いだ環状リスト (`Hooks.js:167-175` の型定義)。`dispatchSetState` が action をキューに入れる
- `UpdateQueue.pending` に加え、`lastRenderedReducer` / `lastRenderedState` を持ち、bailout 判定と「どこまで適用済みか」の追跡に使う (型定義 177-183 から推測)
- `Hook.baseState` / `Hook.baseQueue` は、前回 render 時に適用しきれなかった queue を引き継ぐ基数管理フィールド (197-203 から推測)
- `Update.hasEagerState` / `eagerState`: dispatch 時点で即座に state を計算できる場合は no-op 伝播を打ち切る最適化 (推測、最適化意図は命名とフィールド存在から)
- 適用タイミング: `useReducer`/`useState` は render 中に reducer 適用 (`updateReducer`、Hooks.js 内)、`setState` は lane を立てて次の render pass をスケジュール
- class 側の `Update` キューは `ReactFiberClassUpdateQueue.js` に独立実装 (同型の環状リスト)

#### 8.3 commit フェーズの流程 (事実)

`ReactFiberWorkLoop.js`:

1. `commitRoot` (行 3734) がエントリ。`markRootFinished` で lanes のクローズ処理
2. passive effect があれば早い時点でコールバックをスケジュール (コメント 3780-3784)
3. mutation フェーズ (`flushMutationEffects`, 4018-4062): `MutationMask` を見て DOM 変更を適用。**`root.current = finishedWork` の切替は mutation 後・layout 前** (行 4056-4060) で、こうしないと `componentWillUnmount` 中に新 tree が見えてしまうため
4. layout フェーズ (`flushLayoutEffects`, 4064-): `LayoutMask` で `componentDidMount`/`componentDidUpdate`・`useLayoutEffect`
5. passive フェーズ (`flushPendingEffects`, 4670): `useEffect` は非同期フラッシュ
6. 切替後に `resetAfterCommit(root.containerInfo)` (4047)

**design takeaway**: commit は「stage 分離 (mutation→layout→passive)」+「二重バッファリングによる current 切替タイミング制御」が中核。

#### 8.4 Error Boundary と Suspense の伝播 (事実+推測)

`ReactFiberThrow.js` の `throwException` (行 364-) が両方の入口:

- `value.then` があれば wakeable = **suspend**。`resetSuspendedComponent` 後に `getSuspenseHandler()` で「スタック上で最も近い」Suspense か `Activity` か `SuspenseList` を取得し、`markSuspenseBoundaryShouldCapture` でその境界の fiber に `ShouldCapture` フラグを立てる (行 396-445)
- shell boundary 内 (最上位の Suspense) での suspend は `renderDidSuspendDelayIfPossible()` を呼び、**fallback 確定前に commit を遅らせる** (行 413-418)
- それ以外の throw は親方向へ遡って Error Boundary (class で `componentDidCatch` または `getDerivedStateFromError` を持つ fiber) を探す (推測: 近傍探索の走査は `ReactFiberThrow.js` 内の boundary 判定。行 187 付近に `componentDidCatch` の言及)

実際の巻き戻しは `ReactFiberUnwindWork.js` の `unwindWork` (行 66-):

- `ClassComponent` で `flags & ShouldCapture` なら `~ShouldCapture | DidCapture` に倒して「capture したので子を捨てて render し直せ」と上位へ返す (行 77-93)
- `HostRoot` で capture されずに root まで来たら、ルートを capture 扱いにして子を unmount (行 95-118)
- tree context の pop を各 tag で対処 (`popTreeContext`, `popHostContext` 等)

**結論**: Error Boundary / Suspense は「flg マーク (`ShouldCapture`→`DidCapture`) + unwind パス」で実現されており、例外は render フェーズ内の同期 throw として扱われる。suspend (thenable) は「境界に fallback を焼く」+ retry リスナー (`wakeable` を boundary fiber にスタッシュして commit phase で attach、行 452 以降) で復帰する。

### 9. 評価

#### 9.1 LICENSE (事実)

`LICENSE` 実物を確認: **MIT License / Copyright (c) Meta Platforms, Inc. and affiliates.** (21行の標準 MIT テキスト)。各ソースファイル先頭にも "This source code is licensed under the MIT license found in the LICENSE file in the root directory" と記載。派生物への notice 同梱のみで配布・改変・商用利用すべて可。LunaLabs での内部利用・再頒布・ラップはライセンス上問題なし。

#### 9.2 保守状況 (事実+推測)

- CHANGELOG は活発 (19.3.0 / 2026-09-09、PR 番号が 3 万台台後半まで進行 = 高頻度開発の痕跡。1 エントリだけで ViewTransition に PR #31975〜#37457 が 60 件以上)
- 19.3 の notable changes: ViewTransition / Fragment Refs / `browser()` / Trusted Types 有効化 / Transitions 独立レンダリング化 (行 13-17)
- Security policy: `SECURITY.md` は facebook.com/whitehat (Meta bug bounty) へのリンク (専用窓口は repo 内に非公開)
- 推測: Meta の自社製品 (Facebook/Instagram 等) が依存するため短期間での放棄リスクは低い
- 未検証: shallow clone のため commit 履歴・contributor 分布は未確認

#### 9.3 LunaLabs 用途適性 (提案)

現状 (MEMORY.md の記憶より): Web スタックは React TSX + Next.js + Tailwind + Node.js。management/webui は Next.js 14.2.35 + React 18 で実運用中。

- **用途1: /management WebUI (Next.js)** — React は Next.js の依存として既に使用中。React 19.3 への更新は Next.js 側の対応待ち。(推測: Next.js 15+ 系が React 19 対応。未検証)
- **用途2: StellaShip OS 内臓ブラウザ基盤** — StellaShip が DOM/WebAPI を提供し、Bang が JS 核。React は DOM にべったりではない (`ReactFiberConfigDOM.js` が隔離層) ので、**StellaShip が DOM API 相当を実装すれば React をその host config で動かせる可能性がある**。ただし `events/` (イベント委譲)、`inputValueTracking`、hydration などは DOM セマンティクスに依存するため、実装範囲は広め (推測)
- **用途3: 小さな内臓 UI** — OS 側の軽量 UI に React 全量は重い。hooks サブセット再実装 (後述) か、テンプレート的レンダリングで十分な可能性が高い (提案)

#### 9.4 採用形態の分類 (提案)

| 用途 | 分類 | 根拠 |
|---|---|---|
| /management WebUI | **そのまま採用 (単独採用)** | Next.js が内包。ライセンス MIT で問題なし |
| StellaShip 内臓 UI (DOM 互換実装) | **ラップ採用 (host config 設定)** | `ReactFiberConfigDOM.js` 差し替えで入る設計。DOM API 互換層の実装工数が主 |
| StellaShip 軽量 UI / Bang連携 | **再実装 (クリーンルーム)** | フル reconciler は過剰。hooks サブセット (後述 10 章) |
| RSC (Flight) | **不採用 (除外)** | Next.js 外で使う利点が小さい。バンドラー条件 + 独自 protocol |

#### 9.5 統合工数 (推測・根拠なしの概算)

- Next.js + React 19 への更新: Next.js 側マイグレーションが主で React 単体のコストは小 (1〜2 人日)
- StellaShip DOM 互換 + React 組込: DOM 相当 host config 実装 10〜30 人日 (events/input/hydration をどこまでやるかで変動)
- hooks サブセット再実装: 2〜4 人日 (WAVE2-BRIEFS の B-05 記載どおり)

#### 9.6 代替案 (提案)

- Preact (3KB 互換): API 互換で軽量、ただし reconciler も hooks も互換実装なので「互換性」は保証されない範囲がある (未検証)
- htm + tagged templates: JSX なしで view 関数のみ。ステート管理を自前
- SolidJS: リアクティビティが細粒度で reconciler が不要。ただし React 非互換で学習コスト
- 自前テンプレレンダ: StellaShip の UI が宣言的で小さいなら最小

判断材料として重要なのは、**WebUI は Next.js を使う以上 React を外せない**ので、採用議論の対象は StellaShip 側のみ。

### 10. クリーンルームリライト可能モジュール (提案)

**提案モジュール: mini-hooks (hooks サブセット + ミニ差分レンダリング)**

- スコープ (採用観点で現実的な範囲に割り切る):
  - `useState` / `useEffect` / `useMemo` / `useRef` の 4 フック (useContext/useReducer は派生で実装可)
  - hook リンクドリスト (fiber 相当の node に `memoizedState` で hook を連結)
  - dispatcher 差し替え機構 (mount/update 2 モード) は **実装する必要なし**: 自前なら単純な「現在 render 中の node へのポインタ + 呼び出しインデックス」で足りる
  - 状態更新時は「そのノードを dirty として親方向に上げ、render を再実行」する簡易 reconciler (WIP クローンなしでも可: 状態再計算+最小更新。ただしパフォーマンスは落とす)
  - effect は mount時/deps 変更時/ unmount時 の 3 イベントのみ
- 非目標 (明記):
  - time slicing, lanes, Suspense, concurrent rendering, hydration, error boundary, SSR, class component, context, event delegation
  - DOM 生成 (Bang/StellaShip 側の view 生成と接続点だけ決める)
- 受け入れ条件案:
  - hook 順序固定 (Rules of hooks 相当) の検出: mount と update でフック数・型が合わなければエラー
  - effect の依存配列が同値なら再実行しないこと / unmount 時に cleanup が走ること (順序は mount 逆順)
  - StrictMode 二重実行相当の動作試験
  - 既知ベクトル (カウンタ 3 関数) の描画/イベント後の DOM (または view 出力) 一致
  - WAVE2-BRIEFS B-05 の受け入れ条件案と整合
- 言語: TypeScript (Bang 実行) または Rust (StellaShip 側から呼ぶ場合)

**次点候補: mini-scheduler** — min-heap + `frameYieldMs` 5ms + MessageChannel/setTimeout 移植 + priority 6 段階。単独で完結し検証もしやすい。

### 11. 既知の脆弱性パターン (一次資料で確認できた範囲)

= 注意: 以下は「既知の脆弱性そのもの」ではなく、一次資料で確認できた防御設計・注意点の範囲。

| パターン | 内容 | 出典 |
|---|---|---|
| XSS (URL) | `href`/`src` 等の URL 属性は `sanitizeURL()` を通し、`javascript:` 等を除去。DEV では `javascript:throw new Error(...)` という検出用 URL を入れて警告 | `packages/react-dom-bindings/src/client/ReactDOMComponent.js` 行 456 コメント, 538, 552-560, 2424 |
| XSS (innerHTML) | `dangerouslySetInnerHTML` は明示 opt-in。19.3 で Trusted Types と統合し、値が TrustedHTML なら stringify せず DOM sink に渡す (CSP の trusted-types と噛む) | `CHANGELOG.md:15` ("Enable Trusted Types API integration"), `packages/react-dom/src/client/__tests__/trustedTypes-test.internal.js` 行 12-98 |
| XSS (属性値) | Trusted Types 時は未知/既知属性どちらも stringify せず sink にそのまま渡す | 同上 行 100-168, 170-205 |
| script 注入 | JSX 内 `<script>` はクライアント render 時に実行されず DEV 警告を 1 回だけ出す | `trustedTypes-test.internal.js` 行 207-224 |
| CVE 一覧 | repo 内に CVE 番号の一覧や SECURITY.md 内の脆弱性詳細は記載なし。報告窓口は Meta whitehat 外部サイト | `SECURITY.md` (全文 7 行) |
| 旧来警告 | React 18 で全廃された `javascript:` URL の警告は 19 系では sanitize 前提 | `ReactDOMComponent.js` コメント (456) |

未検証: GHSA / NVD での Advisories 一覧は未確認 (ネットワーク取得は clone/ダウンロードのみ許可範囲での確認をしたが GHSA 個別 CVE は本作業スコープ外)。

## 出典 (URL・commit・ファイルパス)

URL:
- https://github.com/facebook/react

commit: `b618bbb4422693bbb8d387180687b3f510300f42` (shallow clone, HEAD=refs/heads/main, react 19.3.0)

ファイルパス (clone root = `C:\Users\neko-\AppData\Local\Temp\opencode\react`):
1. `LICENSE` — MIT / Copyright (c) Meta Platforms, Inc. and affiliates.
2. `SECURITY.md` — 脆弱性報告ポリシー (facebook.com/whitehat)
3. `ReactVersions.js:21,35-51` — バージョン定義 (19.3.0, scheduler 0.28.0, react-reconciler 0.34.0)
4. `CHANGELOG.md:1,13-17` — 19.3.0 のリリース日・notable changes (Trusted Types 統合 #35816)
5. `packages/react-reconciler/src/ReactFiber.js:134-207,322-437,439-527` — FiberNode 構造・ダブルバッファリング
6. `packages/react-reconciler/src/ReactFiberWorkLoop.js:1136,2032,2632,2781-2849,3065-3132,3734,4018-4117,4670` — work loop・commitRoot・mutation/layout/passive
7. `packages/react-reconciler/src/ReactFiberHooks.js:167-183,197-229,505-567,983-1026,2640,2657` — Update/Hook/Effect・dispatcher 差し替え・mount/update hook
8. `packages/react-reconciler/src/ReactFiberLane.js:40,42,46-53,106,108` — lanes 定数
9. `packages/react-reconciler/src/ReactFiberThrow.js:187,364-453` — throwException・Suspense capture
10. `packages/react-reconciler/src/ReactFiberUnwindWork.js:66-118` — unwindWork・ShouldCapture/DidCapture
11. `packages/react-reconciler/src/ReactFiberCommitEffects.js:106` — commitHookEffectListMount
12. `packages/react-reconciler/src/ReactFiberConfig.js:10-20` — host config shim プレースホルダ
13. `packages/scheduler/src/SchedulerPriorities.js:10-18` — 優先度 6 段階
14. `packages/scheduler/src/SchedulerFeatureFlags.js:11,18` — frameYieldMs=5
15. `packages/scheduler/src/forks/Scheduler.js:193-266,459-472,481-496,530-560` — workLoop・shouldYieldToHost・MessageChannel
16. `packages/react-dom-bindings/src/client/ReactFiberConfigDOM.js:531,885,1028,1078` — DOM host config
17. `packages/react-dom-bindings/src/client/ReactDOMComponent.js:456,538,552-560,605,708,2424` — sanitizeURL
18. `packages/react-dom/src/client/__tests__/trustedTypes-test.internal.js:12-98,207-224` — Trusted Types・script 警告
19. `packages/react-dom/src/client/ReactDOMRoot.js`, `src/shared/ReactDOMFlushSync.js`
20. `packages/react-art/src/ReactFiberConfigART.js:269,415-424` — ART host config
21. `packages/react-test-renderer/src/ReactFiberConfigTestHost.js:90,158,278` — test host config
22. `packages/react-server/src/ReactFizzServer.js`, `ReactFlightServer.js`, `ReactFlightReplyServer.js`
23. `packages/react-server-dom-unbundled/src/ReactFlightUnbundledNodeRegister.js:33,57` — `use client` 検出
24. `packages/react-client/src/ReactFlightClient.js:1353-1367` — client boundary マーキング
25. `packages/react/package.json:24-42` — `react-server` 条件付き export
26. `packages/react/index.js` — react パッケージの公開面 (createElement, hooks, `__COMPILER_RUNTIME__` 等)

## 確信度 (high/medium/low) と未検証事項

| 観点 | 確信度 | 備考 |
|---|---|---|
| バージョン・commit・LICENSE | high | 実ファイルを直接閲覧 |
| fiber / hooks / scheduler / commit 構造 | high | 実装とコメントを直接閲覧 (行番号付き) |
| RSC 境界の所在 | high | package.json exports とレンダー実装を確認 |
| Error Boundary/Suspense 走査 | medium | throwException と unwindWork は確認したが、boundary 探索ループ全体は未通読 |
| update queue の適用順序・最適化 | medium | 型定義とフィールド名からの推測を含む |
| Trusted Types 実装の全体像 | medium | CHANGELOG 記載 + テストで存在確認。実装本体 (dom-bindings) は未確認 |
| LunaLabs 適性判断 | low〜medium | MEMORY.md ベースの推定。StellaShip 側 DOM API 詳細は未確認 |
| 統合工数目安 | low | 根拠なしの概算 |
| CVE 一覧 | - | 未検証 (repo 内に一覧なし) |

主な未検証事項:
1. GHSA/NVD での React 19.x advisories 個別 CVE (参照 node を作るべき)
2. Next.js 14.2.35 の React 19 対応要件 (バージョン上限/下限)
3. `ReactFiberConfigDOM.js` が必要とする DOM API 一覧 (まだ列挙していない)
4. react-server 内の Flight protocol の詳細 (`ReactFlightServer.js` は存在確認のみで通読していない)
5. commit 履歴 (shallow clone のため)・テスト (`__tests__`) による実挙動未確認 (静的解析のみ)
6. Bang (JS ランタイム) での hooks サブセット実装時に必要となる ES 機能 (class/generator 等) の有無

## 次アクション

1. 本レポートを Supervisor [kagerou] がレビュー、W1-04 を REVIEW → ACCEPTED へ
2. mini-hooks の実装判断: StellaShip / Bang 側の view 接続点の仕様が要る (ユーザー確認)
3. (任意) ReactFiberConfigDOM が必要とする DOM API を列挙し、StellaShip との差分表を作る (3 人日程度の先行調査)
4. CVE 確認を別枠で: GHSA 情報はネットワーク取得可の範囲で (clone/ダウンロード; アップロード不可)。ただし対象は React 19.x stable に限る
5. Next.js 14 から 16 へのアップグレード要否は 05-nextjs-analysis.md と併せて確定すべき


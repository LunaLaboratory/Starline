# 18-b04-vitest-mini-runner

- カテゴリ: B (クリーンルームリライト)
- 対象: vitest ミニマムテストランナー (`luna-test-mini` v0.1.0)
- 実施日: 2026/10/11
- 実行者: kagerou 配下サブエージェント (B-04, 仕様来自立実装)
- 仕様の正本: `projects/software/oss4/reports/02-vitest-analysis.md` (のみ参照)
- 成果物: `projects/software/oss4/luna-test-mini/`

## 要約 (3行以内)

- Node.js 標準モジュールのみ・依存ゼロ・TypeScript 型剥ぎ (追加フラグなし) で動く最小テストランナー `luna-test-mini` を実装した。`npm install` 不要。
- `describe`/`test`(`it`)/`beforeEach`/`afterEach` (+ `beforeAll`/`afterAll`)、主要マッチャー 20 種、失敗時の `file:line` と expected/actual 差分、終了コード 0/1/2 を満たす。
- 自分自身のテスト 44 件が全パス。さらに成功・失敗・収集エラーの 3 フィクスチャで終了コード 0 / 1 / 2 を実演し、証拠を下記に転記した。

## 実装内容

```
projects/software/oss4/luna-test-mini/
├── package.json         name: luna-test-mini / license: MIT / type: module / scripts.test / dependencies: {} (空)
├── README.md            目的・用法・仕様の出典・非目標・既知制限
├── CHANGELOG.md         0.1.0 初期
├── src/
│   ├── cli.ts           (430行) ファイル収集・実行・レポート・終了コード
│   ├── runner.ts        (544行) describe/test/hooks のツリー実行・順序制御
│   └── expect.ts        (718行) 主要マッチャー・deepEqual・差分表示
└── tests/
    ├── cli.test.ts      (176行) 19 tests - 終了コード・glob・runner 内部
    ├── expect.test.ts   (195行) 25 tests - マッチャー・deepEqual・diff
    └── fixtures/                  成功/失敗/収集エラーの実演用
        ├── pass-suite.ts    (160行)
        ├── fail-suite.ts    ( 44行)
        └── broken-suite.ts  (  6行)
```

### 制御フロー (仕様 §5 / §15-1 の具体化)

1. **spec 収集**: `collectSpecs()` が glob (`**` 対応) を相対パス正規表現に変換し、`node_modules` / `.git` / `dist` を除外して走査。リテラルパス (ファイルまたはディレクトリ) も受ける。
2. **collect**: `collectFile()` が `await import(fileURL)` でテストファイルを読み込む。モジュール評価中にトップレベルの `test()` / `describe()` がモジュールグローバルの collector に登録される。`currentCollector` は `await import()` を跨いで生き続けるようにしている (同期 boundary で戻すと兄弟 `describe` のスコープが壊れる)。
3. **run**: `runSuite()` が suite ツリーを深さ優先・宣言順に実行。`beforeAll` → 各 `test` (外側から内側の `beforeEach` → test → 内側から外側の `afterEach`) → 子 suite → `afterAll`。`beforeEach` が失敗した場合は「入った hook まで」の `afterEach` だけを実行する。
4. **report**: 既定はファイル単位の集約行 + 失敗詳細。`--verbose` で全テストを 1 行ずつ表示。
5. **exit**: 全成功 0 / 失敗 1 / 収集エラー (import 時例外またはマッチなし) 2。

### expect エンジン (仕様 §7 / §15-2 の具体化)

- `toBe` (`Object.is`), `toEqual` (構造比較), `toThrow` (文字列部分一致 / 正規表現 / Error クラス), `toBeTruthy`, `toBeFalsy`, `toHaveLength`, `not` 修飾 — 必須要件をすべて実装。
- 追加: `toBeNull`, `toBeUndefined`, `toBeDefined`, `toBeNaN`, `toBeGreaterThan(OrEqual)`, `toBeLessThan(OrEqual)`, `toBeCloseTo`, `toContain`, `toMatch`, `toHaveProperty`, `toBeInstanceOf`, `resolves`, `rejects`, `expect.any(Class)`, `expect.anything()`。
- `toEqual` は `Array` / `Map` / `Set` / `Date` / `RegExp` / `Error` を構造比較し、**循環参照を検出して打ち切り**、深さ 100 で打ち切り。非対称マッチャーは `WeakSet` で識別するため、`Object.keys()` 相当のキー比較を汚染しない。
- 差分表示: 値を行指向の多段 pretty-print に変換し、LCS で unified diff (`-` / `+` / コンテキスト) を生成。`AssertionError` が `diff` を持つので reporter がそのまま表示できる (仕様 §10 の `ErrorWithDiff` に相当)。

### ランタイム (依存ゼロ)

Node 24.19.0 の `import ... from "./runner.ts"` をそのまま解決。`--experimental-strip-types` 相当が既定有効なので、`tsx` / `ts-node` / `esbuild` は不要。`package.json` の `dependencies` と `devDependencies` は空。

## 実行結果 (コンソール転記)

### (A) 自分自身のテスト — 44/44 パス

```
PS> node src/cli.ts --no-color "tests/**/*.test.ts"

tests/cli.test.ts
  ok 19 passed
tests/expect.test.ts
  ok 25 passed

Summary: 44 passed
Files:  2

EXIT=0
```

```
PS> npm.cmd test --silent

tests/cli.test.ts
  ok 19 passed
tests/expect.test.ts
  ok 25 passed

Summary: 44 passed
Files:  2

EXIT=0
```

(注: PowerShell では `npm.ps1` / `npx.ps1` が実行ポリシーで拒否されるため `npm.cmd` を使用。これは AGENTS.md の「Windowsシェルの注意 (検証済み)」どおりの挙動。)

### (B) 成功実演 — 終了コード 0

```
PS> node src/cli.ts --no-color tests/fixtures/pass-suite.ts

tests/fixtures/pass-suite.ts
  ok 20 passed, 2 skipped, 2 todo

Summary: 20 passed, 2 skipped, 2 todo
Files:  1

EXIT=0
```

`--verbose` の先頭部分:

```
tests/fixtures/pass-suite.ts
  ok  PASS  arithmetic and identity > toBe uses Object.is (0.4ms)
  ok  PASS  arithmetic and identity > toEqual does structural comparison (0.3ms)
  ok  PASS  arithmetic and identity > truthiness (0.1ms)
  ok  PASS  arithmetic and identity > collections (0.1ms)
  ok  PASS  arithmetic and identity > numbers (0.1ms)
  ok  PASS  arithmetic and identity > objects (0.1ms)
  ok  PASS  arithmetic and identity > strings and regex (0.1ms)
  ok  PASS  arithmetic and identity > not modifier inverts (0.1ms)
  ok  PASS  arithmetic and identity > skip and todo are not failures (0.0ms)
  ok  SKIP  skip and only options > explicit skip
```

### (C) 失敗実演 — 終了コード 1 (差分・file:line の報告)

```
PS> node src/cli.ts --no-color tests/fixtures/fail-suite.ts

tests/fixtures/fail-suite.ts
  ok 1 passed, 6 failed
      AssertionError: expected 4 to be (Object.is)
      at tests/fixtures/fail-suite.ts:11:3
      thrown at Object.fn (file:///.../tests/fixtures/fail-suite.ts:12:19)
      diff:
        - 4
        + 5
      AssertionError: expected { name: "luna", version: 1, tags: [ "a", "b" ] } to deeply equal { name: "luna", version: 2, tags: [ "a", "c" ] }
      at tests/fixtures/fail-suite.ts:15:3
      thrown at Object.fn (file:///.../tests/fixtures/fail-suite.ts:16:60)
      diff:
          {
            name: "luna",
        -   version: 1,
        -   tags: [ "a", "b" ],
        +   version: 2,
        +   tags: [ "a", "c" ],
          }
      AssertionError: expected function to throw "should not happen" but it did not throw
      at tests/fixtures/fail-suite.ts:23:3
      thrown at Object.fn (file:///.../tests/fixtures/fail-suite.ts:24:25)
      diff:
        - [Function anonymous]
        + "should not happen"
      AssertionError: expected [ 1, 2, 3 ] to have length 4 (got 3)
      at tests/fixtures/fail-suite.ts:27:3
      thrown at Object.fn (file:///.../tests/fixtures/fail-suite.ts:28:23)
      diff:
        - [ 1, 2, 3 ]
        + 4
      AssertionError: expected [ 1, 2 ] not to deeply equal [ 1, 2 ]
      at tests/fixtures/fail-suite.ts:31:3
      thrown at Object.fn (file:///.../tests/fixtures/fail-suite.ts:32:24)
      diff:
          [ 1, 2 ]
      Error: this test throws before any assertion
      at tests/fixtures/fail-suite.ts:35:3
      thrown at Object.fn (file:///.../tests/fixtures/fail-suite.ts:36:11)

Summary: 1 passed, 6 failed
Files:  1

EXIT=1
```

 assertion 失敗 (`toBe` / `toEqual` / `toThrow` / `toHaveLength` / `not.toEqual`)、**および assert なしで throw された test** の両方が終了コード 1 になることを確認。

### (D) 収集エラー実演 — 終了コード 2

```
PS> node src/cli.ts --no-color tests/fixtures/broken-suite.ts

tests/fixtures/broken-suite.ts
  ok 0 passed, 1 failed
      Error: boom: this fixture fails at import time
      thrown at file:///.../tests/fixtures/broken-suite.ts:6:7

Summary: 0 passed, 1 failed
Files:  1

EXIT=2
```

マッチするファイルが無い場合も 2 (stderr に `no test files matched: <pattern>`)。

```
PS> node src/cli.ts --no-color "tests/nope/**/*.test.ts"
no test files matched: tests/nope/**/*.test.ts
EXIT=2
```

## 受け入れ条件の達成表

| # | 条件 | 達成 | 証拠 |
| --- | --- | --- | --- |
| 1 | 成果物の配置が指定どおり (package.json / README.md / CHANGELOG.md / src/cli.ts / src/runner.ts / src/expect.ts / tests/) | 達成 | 「実装内容」のツリー |
| 2 | Node.js 標準モジュールのみ・dependencies 空・npm install 不要 | 達成 | `package.json` の `dependencies: {}`。使用 import は全て `node:fs/promises`, `node:path`, `node:url`, `node:child_process`, `node:util` |
| 3 | TypeScript が Node 24 の型剥ぎで動く (tsx/トランスパイラなし) | 達成 | `node src/cli.ts ...` を追加フラグなしで実行成功 |
| 4 | `describe` / `test` (`it`) / `beforeEach` / `afterEach` | 達成 | `src/runner.ts`。`tests/fixtures/pass-suite.ts` にフック順序のテストあり |
| 5 | expect: `toBe`・`toEqual`・`toThrow` ・`toBeTruthy`・`toHaveLength`・`not` | 達成 | `src/expect.ts`。全種を `tests/expect.test.ts` でテスト (正常系・異常系) |
| 6 | 失敗時の差分表示 (expected/actual) | 達成 | 結果 (C)。`toEqual` 失敗で multi-line unified diff、`toBe` 失敗で単純 diff |
| 7 | 失敗時の `ファイル:行` 報告 | 達成 | 結果 (C) の `at tests/fixtures/fail-suite.ts:11:3`。test 宣言位置 (`Error().stack` 解析) を outcomes に載せて reporter が表示 |
| 8 | 終了コード 0 / 1 / 2 | 達成 | 結果 (A)(B)=0、 (C)=1、 (D)=2 |
| 9 | 自分自身のテストを実行し成功と失敗の両方を実演してレポートに転記 | 達成 | (A) 成功 44 件、 (B) 成功フィクスチャ、 (C) 失敗フィクスチャ |
| 10 | 失敗ケース (assertion 失敗・throw) で終了コード 1 | 達成 | (C)。assertion 失敗 5 件 + throw 1 件で `EXIT=1` |
| 11 | クリーンルーム: vitest ソースを読んでいない | 達成 | レポート `02-vitest-analysis.md` のみ参照。clone なし・参照なし |
| 12 | git コマンド未実行 (read-only 含む) | 達成 | 本タスクで git コマンドは 0 回 |
| 13 | コンソール出力は ASCII | 達成 | 全転記で ASCII のみ (stack frame の `file://` URL は Node がパーセントエンコードするため ASCII) |
| 14 | レポートを指定パスに出力 | 達成 | 本ファイル |

## 既知制限

1. **逐次実行のみ**。ファイル単位・テスト単位の並列化、worker / fork 分離は未実装 (仕様 §15-1 でも「最初は逐次実行でよい」とされている)。
2. **snapshot / mock / coverage / watch / UI は非目標** (README「非目標」参照)。
3. `expect` の戻り値は `Record<string, unknown>`。型剥ぎモードで動かす都合上、マッチャーの厳密な型付けは行っていない (補完は効かない)。
4. 差分は行指向の LCS。**同一行内の差分** (例: 差が 1 文字だけの長い 1 行文字列) は行全体を `-` / `+` で出す。文字単位のハイライトは未実装。
5. 深い入れ子は 1 段だけ multi-line 展開し、それより深い子は 1 行に畳む (jest-diff のような完全展開ではない)。
6. `test.each` / `test.concurrent` / `--shard` / retry / `only` の部分指定 (CLI の `-t` 名前フィルタ) は未実装。`--only` はファイル内の `only` マーカー検出のみ。
7. スタック位置は `new Error().stack` を文字列解析している。ソースマップ未適用の変換コードでは実際の行とずれうる。
8. TypeScript の型剥ぎモードの制約上、`enum` / parameter property / namespace / デコレータは本プロジェクトのソース内で使用不可。
9. タイムアウトは実装済み (`--timeout`, `test(name, {timeout}, fn)`) だが、テスト自身が `setTimeout` を握っている場合は強制停止できない。

## ミス・修正履歴 (透明性のため記録)

1. `AnyMatcher` を parameter property (`constructor(private sample: unknown)`) で書いた → 型剥ぎモードは TS パラメータプロパティ非対応で `ERR_UNSUPPORTED_TYPESCRIPT_SYNTAX`。フィールド宣言に修正。
2. `withCollector` を同期のまま `await import()` に使ったため、`finally` が import 完了前に collector を戻し、「`describe()` must be called during test collection」になった。非同期版に分離して修正。
3. `describe` を `async` にしようとして `: Promise<void>` だけ付け、型剥ぎ後に `await` が非 async 関数に残り `ERR_INVALID_TYPESCRIPT_SYNTAX`。`describe` は同期のままにし、非同期 collector は `collectFile` 側で保持する方式に変更。
4. `isMatcher` を `typeof value.matches === "function" && typeof value.toString === "function"` で判定 → 全オブジェクトがマッチャー判定され `toEqual` が全滅。`WeakSet` レジストリ + プライベートフィールド (`#sample`) 方式に修正。
5. `rejects` を `isNot` の流用で実装したため `expect(p).rejects.toThrow("x")` が `not.toThrow` として評価され誤って失敗した。mode (`"resolves"` / `"rejects"`) と `isNot` を分離。
6. `equals` に循環参照トラッキングがなく、循環する 2 つの同形オブジェクトを比較すると depth 100 で `false` になっていた。pair トラッキング (`seen: Array<[object, object]>`) を追加。
7. `tests/expect.test.ts` にうっかり `}` が 1 つ多く残り `SyntaxError: Expression expected`。削除。
8. テスト期待値側の誤り (`anything()` は `0` を通す、shallow な `toEqual` diff は 1 行、CLI の非 verbose 出力に `not ok` は出ない、diff 行の字下げ量) を実挙動に合わせて修正。実装側のバグではなくテスト側の誤りだったもの。

破壊的操作・git 操作・実機接続・sudo は行っていない。上記はすべて `projects/software/oss4/luna-test-mini/` 内の自己修正。

## 次アクション

1. [提案] `package.json` を親リポジトリの管理方針に合わせるか確認 (現状 `private` は明示 false。workspace に入れるなら `private: true` に戻す)。
2. [提案] LunaLabs のツール群の smoke テストにそのまま組み込めるか、実際の TS ツール 1 本に対して試行する (仕様 §15-1 の提案と同じ位置づけ)。
3. [提案] 次の深化候補 (優先度順): (a) 行指向 diff の文字レベルハイライト、 (b) `test.each` / CLI の `-t` 名前フィルタ、 (c) ファイル単位の並列 (worker_threads)、 (d) TAP/JSON reporter 出力。
4. [提案] 非同期テストで Promise を return せず assertion を後付けするパターン (浮遊 Promise) の検出は未実装。必要なら `afterEach` で「未 resolve の assertion」を検出する仕組みを追加する。
5. [提案] 本ランナーと vitest 5 の API 等価性を Fixture テストで確認する (仕様 §15-1 次アクション 3)。ただし vitest は clone しない方針を維持する。

## 出典

1. `projects/software/oss4/reports/02-vitest-analysis.md` — §5 (制御フロー)、 §7 (expect API)、 §10 (エラー出力フォーマット)、 §15-1 (クリーンルーム候補: 最小テストランナー)。本実装が参照した唯一の資料。
2. Node.js v24.19.0 の実行結果 (本レポートのコンソール転記)。
3. describe/test/hook のスコープと実行順序の一般仕様 (テストフレームワークの公開仕様)。

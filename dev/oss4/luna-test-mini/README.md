# luna-test-mini

Vitest のようなテストランナーの**最小構成**を TypeScript / Node.js で
クリーンルーム実装したもの。**依存ゼロ** (Node.js 標準モジュールのみ)。
`npm install` は不要で、`package.json` の `dependencies` は空。

## 目的

`describe` / `test` / `hook` の**収集 → 実行 → レポート**という制御フローと、
Jest/Vitest 互換の主要マッチャーを、外部ライブラリなしで最小限に実装する。
Node 24 の TypeScript 型剥ぎ (`--experimental-strip-types` 相当、
実際には追加フラグなしで動作) を使うため、トランスパイラも不要。

## 使い方

```bash
# 自分自身のテストを実行
node src/cli.ts "tests/**/*.test.ts"

# 個別ファイル
node src/cli.ts tests/expect.test.ts

# 詳細表示・色の強制指定
node src/cli.ts --verbose tests/expect.test.ts
node src/cli.ts --no-color tests/cli.test.ts

# 規定のテストスクリプト (package.json)
npm test
```

### テストファイルの書き方

```typescript
import { describe, test, it, beforeEach, afterEach } from "../src/runner.ts";
import { expect } from "../src/expect.ts";

describe("arithmetic", () => {
  beforeEach(() => {
    /* 各 test の前に実行 (外側から内側へ) */
  });

  afterEach(() => {
    /* 各 test の後に実行 (内側から外側へ) */
  });

  test("adds numbers", () => {
    expect(1 + 1).toBe(2);
  });

  it("compares deeply", () => {
    expect({ a: [1, 2] }).toEqual({ a: [1, 2] });
  });

  test("throws", () => {
    expect(() => {
      throw new Error("boom");
    }).toThrow("boom");
  });

  test("async", async () => {
    await expect(Promise.resolve(42)).resolves.toBe(42);
  });
});

test("top-level test", () => {
  expect([1, 2, 3]).toHaveLength(3);
});

test("skipped", { skip: true }, () => {
  /* 実行されない */
});

test("todo");
```

### 主なマッチャー

| マッチャー | 意味 |
| --- | --- |
| `toBe(x)` | `Object.is` による同一性 |
| `toEqual(x)` | 構造的等価 (循環参照対応) |
| `toThrow(...)` | 例外が発生すること (文字列 / 正規表現 / Error クラス) |
| `toBeTruthy()` / `toBeFalsy()` | 真偽値性 |
| `toHaveLength(n)` | `length` が `n` |
| `not` | 全てのマッチャーを反転 |
| `toBeGreaterThan` 等 | 数値比較 |
| `toContain` / `toMatch` / `toHaveProperty` / `toBeInstanceOf` | 補助 |
| `resolves` / `rejects` | Promise の解決・拒否に対するアサーション |
| `expect.any(C)` / `expect.anything()` | `toEqual` 内で使える非対称マッチャー |

### 終了コード

| コード | 意味 |
| --- | --- |
| `0` | 全て成功 |
| `1` | 1 つ以上のテスト失敗 |
| `2` | 収集エラー (import 時例外・マッチするファイル無し) |

## 仕様の出典 (spec provenance)

本実装は **クリーンルームリライト**である。参照したのは
`projects/software/oss4/reports/02-vitest-analysis.md` のみで、vitest のソースコードは
一切読んでいない (clone も行っていない)。

具体化した要件は以下の通り。

1. **制御フロー (§5, §15-1)**: テストファイルを `await import()` で読み込み、
   トップレベルの `test()` / `describe()` 登録を収集 (`collect`) する。
   その後 suite ツリーを深さ優先で宣言順に実行 (`run`) し、最後に
   テキストでレポートする。vitest のように「isolate と fileParallelism の
   分離」「差分更新 (result pack)」は参考にしたが、本実装は逐次実行とする。
2. **マッチャー要件 (§7, §15-2)**: Jest 互換の API サーフェス
   (`toBe` / `toEqual` / `toThrow` / `toMatchSnapshot` 等) のサブセット。
   `toEqual` の構造比較と `toThrow` の条件判定が核。差分表示は §10 の
   "diff + code frame + nearest frame" という考え方を最小限に再現。
3. **失敗時診断と終了コード (§10, §9)**: `ErrorWithDiff` に相当する情報
   (メッセージ・期待値差分・スタック) を表示し、未捕捉エラーも失敗として
   数え、終了コードに反映する。

それ以外の意味論 (describe/test/hook のスコープと実行順序) は
テストフレームワークの公開仕様・一般常識に基づく。

## 非目標

以下は**実装しない**。

- watch モード / 再実行フィルタ / キー入力 UI
- 並列実行 (pool / worker / fork / vm)
- snapshot (`toMatchSnapshot`)
- モック (`vi.fn` / `vi.mock` / モジュール差し替え)
- coverage (V8 / istanbul)
- reporter の多様化 (json / junit / html / TAP 出力)
- `test.each` / `test.concurrent` / `--shard` / retry / timeout の部分指定
- browser モード・DOM 環境
- 型検査 (`--typecheck`)

## 既知の制限

- **逐次実行のみ**。ファイル単位・テスト単位の並列化は行わない。
- `expect` の戻り値は `Record<string, unknown>` なので、補完の型安全性は
  ない (型剥ぎモードなので自作の厳密な型定義も入れていない)。
- 差分表示は行指向の単純な LCS diff。同一行内の差分 (例: 長い 1 行文字列) は
  行全体を `-` / `+` で表示する。
- スタック位置の記録は `new Error().stack` を解析しており、ミニファイ/
  ソースマップ未適用のコードでは実際の行とずれる場合がある。
- `only` は `--only` 相当の省略であり、`describe.only` / `test.only` は
  ファイル内の `only` マーカー検出として実装 (完全な vitest 互換ではない)。
- TypeScript の**型剥ぎのみ**を使うため、`enum` や parameter property、
  名前空間、デコレータなどのTS固有構文はソース内で使用不可 (Node の制限)。

## ディレクトリ構成

```
luna-test-mini/
├── package.json          name / license / type=module / scripts.test
├── README.md             (本ファイル)
├── CHANGELOG.md
├── src/
│   ├── cli.ts            ファイル収集・実行オーケストレーション・レポート・終了コード
│   ├── runner.ts         describe/test/hooks のツリー構築と実行・順序制御
│   └── expect.ts         主要マッチャー・deepEqual・差分表示
└── tests/
    ├── cli.test.ts       終了コード・glob・runner 内部のセルフテスト
    ├── expect.test.ts    マッチャー・deepEqual・差分の単体テスト
    └── fixtures/         成功・失敗・収集エラーの実演用フィクスチャ
```

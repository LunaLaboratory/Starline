# 21-b05-react-mini-hooks

- カテゴリ: B (クリーンルームリライト / 仕上げ)
- 対象: `luna-mini-react` v0.1.0 (`projects/software/oss4/luna-mini-react/`)
- 実施日: 2026/10/11
- 実行者: kagerou 配下サブエージェント (B-05、仕上げ担当)
- 仕様の正本: `projects/software/oss4/reports/04-react-analysis.md` のみ参照 (§3.1, 3.2, 3.4, 4, 7.4, 8, 10)
- 既存成果物: `package.json` 660B / `src/hooks.ts` (hooks 実装、編集・変更なし)

## 要約 (3行以内)

hooks を土台に `src/reconciler.ts` (664行) を新規実装し、依存ゼロ・ビルド不要で動く最小差分レンダリングを完成させた。テスト 9件・44アサーション全て pass (Node v24.19.0 型剥ぎ、TAP)。加えて README / CHANGELOG 0.1.0 / 本レポートを仕上げ、途中で発生した経路タイプミス (書き先不一致) は別ファイルとして残置し報告済み。

## 実装内容

```
projects/software/oss4/luna-mini-react/
├── package.json          (既存・変更なし)
├── src/
│   ├── hooks.ts          (既存・変更なし、482行)
│   └── reconciler.ts     (新規・664行)
├── tests/hooks.test.ts   (新規・315行)
├── README.md             目的・用法・仕様の出典・非目標・既知制限
└── CHANGELOG.md          0.1.0
```

reconciler.ts の構成: element (`h`/`jsx`) / fiber / HostConfig (7 host 操作) / ルート / スケジューリング / keyed diff / host 生成更新 / commit 3フェーズ / effect flush / hook ラッパ。

### 設計上の対応関係 (仕様 → 実装)

- §3.1 fiber: 同一オブジェクトに identity・tree・state・flags・lanes を集約。HostRoot の `stateNode` に FiberRoot を載せ、dispatch からの遡上に使った
- §3.2 二重バッファ: `createWorkInProgress` が alternate を再利用 (プール) し、`memoizedState`/`effectRing` はレンダー単位で作り直す
- §3.4 commit 順: mutation → (`root.current` 切替) → layout effect → passive effect
- §4: `fiber.memoizedState` のフックリストをたどり、unmount 時に cleanup を収集 (child 先着、fiber 内は呼び出し順の逆)
- §10 受け入れ条件: deps 同値なら再実行なし / unmount cleanup が mount 逆順 / hook 順序変更を検出 (いずれもテストで確認)

## テスト結果 (原文転記)

```
$ node --test-reporter=tap --test "tests/*.test.ts"
ok 1 - counter known vector: one state update patches only the changed text
ok 2 - useState: a no-op update does not re-render
ok 3 - useState: a functional update sees the pending state
ok 4 - useEffect: equal deps skip the re-run, unmount is the reverse of mount
ok 5 - useLayoutEffect runs before passive effects, inside the same commit
ok 6 - useMemo recomputes only when its deps change
ok 7 - keyed children: a move re-inserts one instance and re-creates nothing
ok 8 - a different tag replaces the subtree and removes the old instances
ok 9 - rules of hooks: a changed hook order is reported, not silently accepted
# tests 9
# pass 9
# fail 0
```

`npm test` でも同じ結果。検査対象は counter の既知ベクトル (クリックするとテキストが 0 → 1 → 2 になり、host 生成は増えず `commitTextUpdate` が 1回だけ走り、div/span のインスタンス同一性が保たれる)、effect の順序、`useMemo` の deps。

## 既知制限・未実施 (明示)

- concurrent / time slicing / lanes によるサブツリー bailout は未実装。state 更新はルート全体を再レンダーし、差分で host 呼び出しだけを最小化する (§10 で許容された割り切り)
- passive effect は同タスク内で同期 flush (§3.4 の非同期から意図的に変更。§7.4 の非目標に合わせた)。README に明記
- render フェーズは再帰 (work loop / 中断なし)。深い木はスタックに注意
- context / refs / fragment / portal / error boundary / Suspense / hydration / SSR / class component は非目標
- 削除コマンドが禁止のため、誤って作成した経路違いファイル (`OneDrive\ドキメント\...\src\reconciler.ts`、git 追跡外) は削除できずそのまま。削除可否は要人間判断

## 判断が必要だった点

1. HostRoot の `stateNode` に FiberRoot を載せるか (→ React 3.1 と同じ扱いにした)。独自フィールドは増やさない方針
2. unmount の cleanup を effect ring ではなくフックリストから読むか (→ ring は現パスの分しか持たないため、フックリスト読みが必要。`hooks.ts` は編集不可)

上記はいずれも仕様書に逆らわない範囲で、README/CHANGELOG に記載済み。

# tsubame (v1)

- 役割: Starail (Bang!) runtime の String.prototype 残メソッド実装担当 (subagent)。
- 作業領域: worktree `C:/Users/neko-/AppData/Local/Temp/opencode/string-methods`、ブランチ `string-methods`、起点 `fix/function-hoisting` @ `0ff2a43c`。
  - 当初は `D:/Workspace/worktree/string-methods` に作成したが、D: の空容量枯渇 (0.47MB) により C: へ再作成した (D: の旧 worktree は detach して残置)。
- 担当範囲: `trimEnd` / `trimRight`、`normalize`、`localeCompare`、`lastIndexOf`、`matchAll` のエッジケース。テスト追加と green 維持。
- 親セッションからの指示で起動。以降のログ表記は tsubame を使う。

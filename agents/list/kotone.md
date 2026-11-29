# kotone (v1)

- 担当: Starail runtime (bang-runtime / starail-engine) の oxc パーサ側 UTF-16 コードユニット保持 (str1a)。
- 対象: JS 文字列リテラル / テンプレートリテラル / タグ付きテンプレートの孤立サロゲートを oxc の `lone_surrogates` エンコーディングから復号し、`JsString` UTF-16 ストレージへ届ける。
- worktree: `E:/starail/worktrees/str1a-parser-surrogates`、branch `str1a-parser-surrogates`、起点 `fix/function-hoisting` @ `0bc77559`。
- 親セッションから割り当てられたタスクを継続する。以降この名で記録する。

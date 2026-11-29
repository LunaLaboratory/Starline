# yozora (v1)

- 役割: Starail runtime の真の UTF-16 文字列ストレージ実装担当 (subagent)。
- 作業領域: worktree `str1b-utf16-storage` / branch `str1b-utf16-storage` (起点 392f7f30)。
- 担当範囲: `Cell::Str` を UTF-16 (Vec<u16>) へ変更し、length/index/slice をコードユニット基準に統一。Host ABI 変換と RegExp UTF-16 連携を維持する。

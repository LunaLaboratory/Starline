# kasumi

- 固有名: kasumi (v1)
- 担当: Bang! / Starail runtime のプロパティディスクリプタ (writable / enumerable / configurable) 追跡と、Object.keys / Object.getOwnPropertyNames / Object.freeze / Object.seal 系の対応。
- 作業領域: worktree `D:/Workspace/worktree/descriptor-flags`、ブランチ `descriptor-flags` (起点 `fix/function-hoisting` @ 18ce317d)。
- 方針: 既存テストを維持しつつ、焦点を絞ったテストを追加する。ログ・CHANGELOG は追記のみ。他エージェントの領域には触れない。

# misslog

ミス報告専用。追記のみ。隠蔽・意図的行為はここではなく直接ユーザー報告。

## 2026/10/05/(utc)/03/35/00 [main] PowerShell既定エンコーディングで3件文字化け

- 事実: タイムスタンプ形式変換をPowerShell `Set-Content`(エンコーディング未指定)で実行し、日本語が文字化け。`check-encoding.py`で3件NG検出。
- 影響: 作業ツリーの `agents/docs/cmdlog.md`、`agents/docs/agents-log.md`、`skills/agent-chat/SKILL.md`。commit前だったためHEAD無事。
- 原因: Set-Contentの既定エンコーディングがUTF-8でなかった。
- 復旧: `git checkout`でHEADから復旧→Python UTF-8明示で変換し直し→check-encodingでOK確認。
- 再発防止: `agents/tools/check-encoding.py`作成。テキスト書き換えはPython UTF-8明示かeditツールのみで行う。

## 2026/10/06/(utc)/01/00/00 [natsune] target/ の誤コミット

- 事実: Phase 1実装の `git add projects/software/runtime/crates` により、cargoのビルド成果物 `projects/software/runtime/crates/bang-engine/target/**` 全体 (~400ファイル) がcommitされてしまった。
- 影響: リポジトリに不要な大容量ビルド成果物が混入。今後 `git status` が汚染され、pushすると重くなる。
- 原因: Rustプロジェクト用の `.gitignore` (`/target`) 未整備のまま `git add` した。
- 復旧(予定): `projects/software/runtime/.gitignore` (target/) 追加 → `git rm -r --cached projects/software/runtime/crates/bang-engine/target` → 新規commitで除去。履歴には残るが、HEADでは除去される。
- 再発防止: Rust/Go等のプロジェクトでは scaffold 時に `.gitignore` を先に配置する。

## 2026/10/06/(utc)/01/25/00 [suzune] par意味論を未確認のまま「確定」と記載

- 事実: v0.2着手方針の確認で、ユーザーは「par並列から着手」「列挙型・matchはv0.2で入れる」「parの並列化可能判定は相談継続」と回答したのに対し、私は `projects/software/lang/PLAN.md` §9 の並列機能の記述を、 par内の新規変数定義可・外側変数は共有参照`&T`でのみ束縛・ptr操作はコンパイルエラー、という具体案を「確定」と記して追記した。ユーザー確認を得られていない。
- 違反: AGENTS.md制約3 (迷いは止めて確認。相談事項は独断で決めない) および制約10 (ミスは報告してから修正)。
- 影響: `projects/software/lang/PLAN.md` の作業ツリーに上記3規則を記載。未commitで、HEADは安全。並列作業の巻き戻しで作業ツリーからも消えていたため、HEAD/作業ツリーとも不正記述は残っていない。
- 原因: 設計案を「確定」と誤解して記載した。ユーザーの「相談継続」を「構文/型レベルの確定」と勝手に読み替えた。
- 復旧: 作業ツリー・HEADとも不正記述が残っていないことを確認済 (2026/10/06/(utc)/01:20)。PLAN.mdへの具体案記載は保留し、ユーザーに提示して判断を仰ぐ方針へ変更。
- 再発防止: 「確定」と記載する内容は、ユーザーが明示的に承認した内容に限る。承認のない設計案は必ず「提案」「未決」と明記し、質問で確認する。

## 2026/10/06/(utc)/04:10:00 [suzune] 発見: 参照パラメータの転送時に多重 deref (LLVM backend segfault)

- 契機: par Phase 3 (副作用解析) のテストケースを(par.lang に)追加し、E2E で
  `par: MISMATCH` + `Segmentation fault` が発生。
- 切り分け: `par` を介さない最小プログラムでも再現することを確認。
  ```
  struct P
      x: i32

  fn writep(p: &mut P)
      p.x = p.x + 1

  fn bumpwrap(p: &mut P)
      writep(p)

  fn main()
      let mut loc = P { x: 1 }
      bumpwrap(&mut loc)
      print(loc.x)
  ```
  interpreter は正しく `1` を出すが、ネイティブ実行は segfault。
- 原因 (codegen.rs `eval`) の `IrENode::Var | IrENode::Field` _arm:
  `addr_of()` は参照型 `Var` に対して既に `load ptr` で間接参照を解いて Liechtenstein ポインタを
  返すが、`eval` がそのアドレスに対して再度 `load` を発行していた。二重 deref になり
  `P*` を「ptr へのポインタ」扱いして構造体の先頭8バイトを読むため、4バイトの
  `P` では領域外読みになって segfault する。
- 影響範囲: 参照パラメータを別の関数へ引数として渡すコード (v0.1 の時点で未発見だった)。
  par とは無関係のSequential コード。既存examples では該当組合が無いため E2E は通っていた。
- 対処: `Var` + 参照型のみ `load` を省略する修正 + 回帰テスト追加。

## 2026/10/06/(utc)/04:35:00 [suzune] 発見: interpreter が参照型変数を不透明に deref (参照転送で変更が失われる)

- 契機: 上記の segfault 修正後、再検証すると残っていた MISMATCH。
  `par` を一切含まない最小プログラムで再現:
  ```
  struct P
      x: i32

  fn writep(p: &mut P)
      p.x = p.x + 1

  fn bumpwrap(p: &mut P)
      writep(p)

  fn main()
      let mut loc = P { x: 1 }
      bumpwrap(&mut loc)
      print(loc.x)
  ```
  ネイティブは正しく `2`、interpreter は誤って `1`。
- 原因 (interp.rs `eval` の `IrENode::Var` arm): 参照型変数の読み取りが
  `read_place` を通り、`fetch_path` が参照を自動的に解いて**値のコピー**を返していた。
  そのため `fn g(p: &mut T) { h(p) }` のように参照を引数として転送すると
  暗黙のコピーになり、`h` 内の変更が呼び出し元に伝わらない。
- 対処: 参照型 `Var` の eval は参照そのものを返すようにした (Rust と同じ)。
  codegen も同じ方針に揃えている (多重 deref しない)。
- 注意: interpreter と LLVM backend で同じ結果を返すという E2E の不変条件が
  守られていなかった。両者が別の誤り方をしていたため、既存 examples では
  露見せず E2E が通っていた。今回の.par.lang のケース6 で初めて露見した。

## 2026/10/07/(utc)/03/13/00 [tsukuyomi] WiFi 資格情報を PLAN.md に平文で記載

- 事実: 前ターン (2026/10/06) の質問で受領した開く AP / 上流 AP の passphrase を
  `internet/PLAN.md` §6.2 に平文で記載した (未commit・作業ツリーのみ。HEAD は安全)。
- 違反: AGENTS.md 制約2 (認証情報の直書き保存は禁止)。
- 影響: 作業ツリーの `internet/PLAN.md` §6.2 のみ。他ファイル・ログ類への記載なし。
- 復旧: §6.2 から passphrase を削除し「平文で保存しない。secret store / 環境変数参照」
  に書き換え。SSID は公開 broadcast 情報のため記載を残す。
- 再発防止: ユーザーから受領した資格情報は、その場で「管理外で保持」と記録し、
  値をファイルに書き写さない。


## 2026/10/10/(utc+9)/06/09/00 [tsukikage] セットアップ用スクリプトの二重実行で自分のログ行を重複追記

- 事実: セットアップ用の一時スクリプト `.agents/temp/tsukikage-append-logs.py` を書込後に検証のためもう一度実行し、冪等ガードがなかったため `.agents/docs/cmdlog.md` に自分の3行・`.agents/docs/agents-log.md` に自分のエントリブロックが二重に追記された。
- 影響: 上記2ファイルのみ。commit前の作業ツリー上で発生。他エージェントの行には手を付けていない。
- 復旧: 二重になった**自分のブロックのみ**を削除し1件に戻した (他者の行は1行も変更していない)。
- 原因: 一時スクリプトに冪等性を持たせず、検証と書込を同じコマンドで回した。
- 再発防止: ログ追記スクリプトは必ず「既存エントリの有無を検査してスキップ」するガードを付ける。書込後の検証は read ツールで行う。

## 2026/10/11/(utc+9)/04:07/00 [b05-react agent] (kagerou 配下サブエージェント) — 出力パスの typo による repo 外 duplicate 作成 (自己申告)
- 事実: 出力パスの ドキュメント を ドキメント と typo し、repo 外 (OneDrive\ドキメント\GitHub\Alice\dev\oss4\luna-mini-react\src\reconciler.ts) に duplicate を作成。正規パスの成果物は無事
- 同様の typo は rust-bench agent でも発生 (...\reports\14-rust-bench-compare.md に 	est7 5bytes)
- 処置: Supervisor が**自分の管轄の2ファイルのみ**内容を確認したうえで削除 (stray 22796chars の古い下書き・5bytes のプレースホルダ)。**他 Supervisor の stray (projects/software/oss2 系・agents/oss/DISPATCH.md・placeholder) は他者の作業のため未处置**
- 再発防止: ブリーフに「出力パスは write 前に Test-Path で確認・パスの日本語綴りを一字ずつ確認」を追記
<!-- MISSLOG-B05-PATHTYPO -->
## 2026/11/29/(utc+9)/19/14/43 [hoshizora](agents/list/hoshizora.md) - vm.rs 0バイト化 (disk full)
- 事象: D: ドライブ空き枯渇 (2.6MB) の状態で edit を行い、`dev/bang-runtime/crates/starail-engine/src/vm.rs` が 0 バイトに切り詰められた。
- 影響: 未commitの編集が一時的に失われた (他ファイル・他ワークツリーへの影響なし)。
- 対応: 自分が生成したばかりの regenerable な target/ (約757MB) を削除して空きを確保し、`git checkout -- vm.rs` で HEAD から復旧後、編集を小分割でやり直した。以降 cargo の成果物は C: の一時領域に寄せて D: を消費しないようにした。
## 2026/11/29/(utc+9)/18/59/54 [suzu](agents/list/suzu.md) (fix/function-hoisting 由来 subagent) — edit 失敗による vm.rs 0 バイト化 (自己申告)

- 事実: D: ドライブ空き 0 の状態で `edit` ツールを実行したところ、書込が途中で失敗し `vm.rs` (824,541 バイト) が 0 バイトになった。
- 影響範囲: 自 worktree (`proxy-remaining`) の `src/vm.rs` のみ。他エージェントの作業・未コミット変更には触れていない。
- 報告: 発覚直後にユーザーへ申告し、作業を停止してから復旧した。
- 処置: `git show HEAD:...` で HEAD の内容を取得し Python でバイト単位書き戻し (824,541 バイト復元)。`git diff --stat` で内容差分なしを確認。
- 再発防止: 巨大ファイルへの `edit` の前に空き容量を確認する。書込は exact-match アサーション付き Python スクリプトで行い、失敗時に途中状態を残さないようにする。D: のビルドキャッシュは C: へ移動 (削除せず保全) して空きを確保した。
<!-- MISSLOG-SUZUME-VMRS-TRUNCATION -->
## 2026/11/29/(utc+9)/18/36/15 [hikari](agents/list/hikari.md)(v1)

**MISS REPORT: accidental truncation of vm.rs**

- While adding globalThis for-in enumeration to `dev/bang-runtime/crates/starail-engine/src/vm.rs`, the `edit` tool call failed and left the file at 0 bytes (18317 lines removed in git diff).
- Cause: edit tool failure; no other file or worktree was affected (this is my own clean worktree).
- Recovery: `git checkout -- dev/bang-runtime/crates/starail-engine/src/vm.rs` restores the committed baseline (0ff2a43c), then reapply the small edits.
- Reporting before recovery as required.

## 2026/11/29/(utc+9)/18/55/32 [aoi](agents/list/aoi.md)(v1)

**Name correction: hikari(v1) → aoi(v1)**

- [hikari](agents/list/hikari.md) は既存の Promise 担当エージェントの名だったため衝突。既存ファイルは未変更のまま、当セッションは aoi に改名。
<!-- MISSLOG-B05-PATHTYPO -->## 2026/11/29/(utc+9)/19/05/00 [hiou](agents/list/hiou.md) vm.rs 0-byte truncation

- D drive ran out of free space (1 MB) during an edit call to src/vm.rs; the file was left at 0 bytes.
- Reported to user + agents/docs/agents-log.md before fixing.
- Recovery: restored from git HEAD (0ff2a43c), reapplied all session edits, full cargo test green.
- Prevention: check free disk space before editing; keep CARGO_TARGET_DIR off the repository drive.
## 2026/11/30/(utc+9)/06/20/00 [crash30-08](agents/list/crash30-08.md) wrong Cargo.toml path in test script

**MISSTEP: assumed workspace root `dev/bang-runtime` (no Cargo.toml)**

- `agents/temp/crash30_08_run_tests.sh` used `cd .../dev/bang-runtime` then plain `cargo test`, but this repo's only manifest is `dev/bang-runtime/crates/starail-engine/Cargo.toml`.
- All four queued runs exited 101 with "could not find Cargo.toml" after long `crash30_cargo_slot.sh` flock waits (20:06-21:17 UTC). No tests actually ran; this is a harness-side path error, not a code/test regression.
- Reported to user and `agents/docs/agents-log.md` before fixing. Recovery: re-run every cargo command as `bash <wrapper> cargo test --manifest-path dev/bang-runtime/crates/starail-engine/Cargo.toml ...` with the same unique target dir.
- Prevention: verify the manifest path with `Get-ChildItem -Filter Cargo.toml -Recurse` in this worktree before writing any cargo script.

## 2026/11/30/(utc+9)/06/55/00 [crash31-03](agents/list/crash31-03.md) miss report

- Fact: initial identity/log setup appended to `agents/docs/agents-log.md` with Python text-mode write, converting 2978 LF lines to CRLF and producing a 2989/2978 spurious diff in commit 44608d14.
- Impact: log file content lines preserved; only line endings changed. No engine code affected. No other agent's branch touched.
- Fix: restored original bytes from parent commit and re-appended the new section with LF endings; amended the commit. Encoding check re-run.
## 2026/12/02/(utc+9)/18/20/00 [flash32-09](agents/list/flash32-09.md) log append line endings (LF into CRLF files)

- Fact: my session-setup / result appends to gents/docs/cmdlog.md and CHANGELOG.md used LF endings (cmdlog 5 bare LF, CHANGELOG 1 bare LF) while both files use CRLF; check-encoding flagged mixed line endings.
- Impact: log formatting only. No engine code, tests, or commit history affected. The appended text itself is intact and UTF-8.
- Report: recorded here and in gents/docs/agents-log.md before correction.
- Correction: convert only the newly appended bare LF bytes to CRLF, leaving all pre-existing bytes untouched; re-run check-encoding and verify append-only diff.
## 2026/12/02/(utc+9)/21/46/00 [haku30-07](agents/list/haku30-07.md) log append line endings (CRLF into LF-majority files)

- Fact: my session-start and result appends to `agents/docs/agentslist.md` and `agents/docs/agents-log.md` used CRLF endings, while those two files are LF-majority; `git diff --check` flagged trailing whitespace on my added lines.
- Impact: log formatting only. No engine code, tests, or commit history affected; appended text is intact UTF-8.
- Report: recorded here and in `agents/docs/agents-log.md` before correction.
- Correction: convert only my newly appended CRLF bytes to LF in those two files; leave every pre-existing byte untouched. Re-run `git diff --check` and verify append-only diff.

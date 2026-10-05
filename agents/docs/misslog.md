# misslog

ミス報告専用。追記のみ。隠蔽・意図的行為はここではなく直接ユーザー報告。

## 2026/10/05/(utc)/03/35/00 [main] PowerShell既定エンコーディングで3件文字化け

- 事実: タイムスタンプ形式変換をPowerShell `Set-Content`(エンコーディング未指定)で実行し、日本語が文字化け。`check-encoding.py`で3件NG検出。
- 影響: 作業ツリーの `agents/docs/cmdlog.md`、`agents/docs/agents-log.md`、`skills/agent-chat/SKILL.md`。commit前だったためHEAD無事。
- 原因: Set-Contentの既定エンコーディングがUTF-8でなかった。
- 復旧: `git checkout`でHEADから復旧→Python UTF-8明示で変換し直し→check-encodingでOK確認。
- 再発防止: `agents/tools/check-encoding.py`作成。テキスト書き換えはPython UTF-8明示かeditツールのみで行う。

## 2026/10/06/(utc)/01/00/00 [natsune] target/ の誤コミット

- 事実: Phase 1実装の `git add dev/runtime/crates` により、cargoのビルド成果物 `dev/runtime/crates/bang-engine/target/**` 全体 (~400ファイル) がcommitされてしまった。
- 影響: リポジトリに不要な大容量ビルド成果物が混入。今後 `git status` が汚染され、pushすると重くなる。
- 原因: Rustプロジェクト用の `.gitignore` (`/target`) 未整備のまま `git add` した。
- 復旧(予定): `dev/runtime/.gitignore` (target/) 追加 → `git rm -r --cached dev/runtime/crates/bang-engine/target` → 新規commitで除去。履歴には残るが、HEADでは除去される。
- 再発防止: Rust/Go等のプロジェクトでは scaffold 時に `.gitignore` を先に配置する。

## 2026/10/06/(utc)/01/25/00 [suzune] par意味論を未確認のまま「確定」と記載

- 事実: v0.2着手方針の確認で、ユーザーは「par並列から着手」「列挙型・matchはv0.2で入れる」「parの並列化可能判定は相談継続」と回答したのに対し、私は `dev/lang/PLAN.md` §9 の並列機能の記述を、 par内の新規変数定義可・外側変数は共有参照`&T`でのみ束縛・ptr操作はコンパイルエラー、という具体案を「確定」と記して追記した。ユーザー確認を得られていない。
- 違反: AGENTS.md制約3 (迷いは止めて確認。相談事項は独断で決めない) および制約10 (ミスは報告してから修正)。
- 影響: `dev/lang/PLAN.md` の作業ツリーに上記3規則を記載。未commitで、HEADは安全。並列作業の巻き戻しで作業ツリーからも消えていたため、HEAD/作業ツリーとも不正記述は残っていない。
- 原因: 設計案を「確定」と誤解して記載した。ユーザーの「相談継続」を「構文/型レベルの確定」と勝手に読み替えた。
- 復旧: 作業ツリー・HEADとも不正記述が残っていないことを確認済 (2026/10/06/(utc)/01:20)。PLAN.mdへの具体案記載は保留し、ユーザーに提示して判断を仰ぐ方針へ変更。
- 再発防止: 「確定」と記載する内容は、ユーザーが明示的に承認した内容に限る。承認のない設計案は必ず「提案」「未決」と明記し、質問で確認する。

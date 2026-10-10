# Slash 実装おさらい・引き継ぎメモ

作成日: 2026-10-10  
対象: LunaLabs / Slash

> **注意:** これは現在の会話と確認できるレビュー資料から再構成したメモです。消失したエージェントの作業ツリー、コミット、実装済み機能、テスト結果は確認できていません。これらは推測せず、リポジトリから回収してください。

## 1. 目的と位置付け

- Slash は Luna OS の標準・最終シェルを目指す。
- `nsh` は移行・bootstrap・recovery 用の最小シェルとして維持する。
- `nsh` は C / nlibc、Slash は Rust。
- Bash/ash 利用者が移行しやすい構文を採用する。ただし Bash 完全互換を目的にせず、独自の型・構造化パイプライン・OS操作機能を持つ。
- 既存の `docs/slash-spec.md` は直接書き換えず、決定事項は補足仕様・追補文書に記録する方針だった。

## 2. 参照資料と既存レビューの論点

確認できる資料:
- `slash-review-01.md` — 2026-10-03 のレビュー。対象は `docs/slash-spec.md`（レビュー時点で1553行、Draft）。
- `slash-spec-continuation.md` — 既存仕様を凍結し、決定事項を追補する文書。

レビューで指摘された主な問題:
1. Slash と `nsh` の役割重複。
2. Slash の `.lap` 案と CAPS の `.cap` の二重化。
3. Bash/ash 互換を掲げながら、代入・関数・条件分岐などの構文が独自形式。
4. 環境変数記法が不統一。
5. Slash の OS 管理コマンドと CAPS の責務境界が不明瞭。
6. Executor/OS 側の権限検証について、権限モデルと検査箇所が未定義。
7. テストの合否基準・データ形式、Slash/CAPS/OS のバージョン関係が不足。

## 3. 会話で決めた方針

以下は会話内で確認できる判断です。元の仕様書との矛盾があれば、黙って上書きせず差分を記録してください。

### 3.1 nsh、パッケージ、構文

| 項目 | 方針 |
|---|---|
| Slash と nsh | Slash が後継・最終標準シェル。nsh は移行/bootstrap/recovery 用 |
| 実装言語 | Slash は Rust、nsh は C / nlibc |
| パッケージ | `.cap` を維持し、`.lap` は採用しない |
| パッケージ管理 | CAPS が担当。Slash は CAPS を操作する |
| `pkg` | `caps` の短縮・互換名 |
| 構文 | Bash/ash-like を基本にする |

例:
```sh
name="Luna"

greet() {
    echo "Hello, $1"
}

if command; then
    echo "ok"
fi

for file in *.txt; do
    echo "$file"
done
```

### 3.2 データ型とリテラル

ユーザーから、`os-spec v0.3 §8-4` は Phase 0 で8型すべてを実装すると決めている、との指摘があった。これは `slash-spec-continuation.md` にある「Phase 0 は String / Integer / Boolean を中心とする」という記述と衝突する。**最新の指摘を反映候補としつつ、実装前に os-spec v0.3 §8-4 の原文を照合し、正本を確定すること。**

対象の8型:
`String`, `Integer`, `Float`, `Boolean`, `Null`, `List`, `Map`, `Object`

リテラル記法の方針:
- List: `[1, 2, 3]`
- Map: `map("name": "Luna", "version": 1)`
- Object: `object("name": "Luna", "enabled": true)`
- `{}` はブロック構文専用。Map/Object のリテラルには使わない。
- Map と Object の意味論（キー制約、フィールド可変性、型・メソッドの有無）は未確定。

### 3.3 算術、関数、位置パラメータ、コマンド置換

算術:
- 算術展開は `$((...))` を採用する方針。
- 基本演算子候補は `+ - * / %`。
- 整数除算、ゼロ除算、オーバーフロー、演算子優先順位は明文化が必要。

位置パラメータ:
- `$1`〜`$N`: 引数。
- `$#`: 引数個数。
- `$@`: 全引数。
- 10番目以降は `${10}` のように波括弧で囲む。
- 引数個数は固定4個にしない。任意個数を許容し、超過分を黙って捨てない。
- `<function>_arg1`〜`_arg4` に束縛する案は採用しない方針。

コマンド置換:
- `$(command)` を採用する。
- 標準出力を取得し、Phase 0 では結果を String として扱う。
- ネストを許容する方針だが、クォート・末尾改行・終了ステータスの詳細は未確定。

例:
```sh
add() {
    echo "$(( $1 + $2 ))"
}
result=$(add 10 20)
```

`return` は Shell 互換の意味に寄せるなら終了ステータスであり、任意の値を返す構文ではない。値を渡すには標準出力と `$(...)` を使う。ただし、元の仕様書が別の意味を定義している場合は仕様間の不一致として解決する。

### 3.4 起動プロファイル

会話で決めた方針:
- システムプロファイル: `/etc/slash/profile`
- ユーザープロファイル: `~/.slash/profile`
- システムプロファイルは対話・非対話の両方で読み込む。
- ユーザープロファイルは対話シェルでのみ読み込む。
- `--no-profile` で全プロファイルの読み込みを無効化する。
- 標準環境で `pkg → caps` の command alias を提供する。

例:
```sh
# /etc/slash/profile
alias pkg=caps
```

未確定: alias 展開タイミング、プロファイル読込失敗時の挙動、非対話時にシステムプロファイルを読むことによる再現性・セキュリティ上の扱い。

### 3.5 コマンド解決と責務境界

候補となる解決対象:
- Builtin
- Luna Command
- Alias
- Function
- External command

会話内で提示された解決順は一貫していないため、**順序は未確定**として Parser/Executor 仕様に明記する。

責務:
- CAPS: パッケージの構築・追加・削除・検証など。
- Slash: コマンド実行、関数・変数・パイプライン、OS操作の統合インターフェース。
- Executor / OS: 権限の最終検証。Shell 自身が root であることを前提にしない。
- `service`, `process`, `user`, `group`, `perm`, `storage`, `network`, `system` などの機能を builtin / OS サービス / 外部コマンドのどこに配置するか定義する。

構造化パイプラインは Slash の主要機能として維持するが、段階的に導入する。

### 3.6 CMD、Docker Compose、PID 1

想定する Compose 設定:
```yaml
command: ["/bin/slash"]
stdin_open: true
tty: true
```

起動判定の方針:
- 引数なし + TTY 接続あり: 対話モード。
- スクリプト引数あり: 非対話実行。
- TTY なしで stdin から入力: stdin をスクリプト入力として扱う案。詳細は要確定。
- `docker exec -it <container> /bin/slash`: 新しい対話シェル。
- `docker exec <container> /bin/slash script.sh`: 非対話実行。
- `docker exec` 専用の分岐は設けず、TTY と引数で判定する。
- PID 1 で動作する場合は SIGTERM/SIGINT 等を適切に扱う。子プロセスへのシグナル転送、終了処理、ゾンビ回収も仕様化する。

## 4. 実装再開時のリカバリー手順

消失したエージェントの実装状態は不明。まずリポジトリから事実を回収する。

1. 作業ツリー・ブランチ・コミットを確認:
   ```sh
   git status --short --branch
   git log --oneline --decorate -20
   git branch -a
   git stash list
   git reflog --date=iso -30
   ```
2. Slash 関連ファイルと履歴を検索:
   ```sh
   find . \( -iname '*slash*' -o -path '*/slash/*' \)
   git log --all --oneline -- '*slash*'
   git diff
   git diff --cached
   ```
3. Rust workspace、`Cargo.toml`、エントリポイント、Lexer/Parser/Executor、builtins、テスト、CI を確認する。
4. 既存テストを変更せず実行し、現在のビルド・テスト結果を記録する。
5. 実装済み / 部分実装 / 未実装 / 仕様不一致を一覧化する。コミットハッシュやテスト結果は実際の出力からのみ記録する。
6. 仕様の衝突を解決し、小さな単位で実装を再開する。

## 5. 推奨実装順

これは推奨案であり、実際のリポジトリ状況に合わせて変更する。

1. Lexer / token 定義 / エラー位置。
2. Parser / AST / 構文エラー。
3. 値モデル（8型の範囲を確認してから）。
4. 変数・クォート・展開（`$name`, `$1`, `$#`, `$@`, `${10}`）。
5. 算術式と `$((...))`。
6. コマンド実行、stdout/stderr、終了ステータス。
7. 関数・位置パラメータ・`return`。
8. `$(...)` コマンド置換。
9. List/Map/Object の構築とアクセス。
10. alias とプロファイル。
11. パイプラインと構造化データ経路。
12. CAPS / Luna OS コマンド連携。
13. Executor / OS 権限チェック。
14. PID 1 のシグナル処理と子プロセス管理。
15. `nsh` からの移行・互換性テスト。

## 6. 最低限の回帰テスト

- 変数: 代入、参照、空文字、クォート、未定義変数。
- 算術: 優先順位、括弧、負数、除算、剰余、ゼロ除算、オーバーフロー。
- 引数: 0/1/4/5/10/11 個、`${10}`、`$#`、`$@`、空白・空引数。
- 関数: ネスト、再帰、終了ステータス、stdout を介した値受け渡し。
- コマンド置換: 空出力、複数行、末尾改行、非ゼロ終了、ネスト。
- データ型: 空/非空 List・Map・Object、入れ子、重複キー、型不一致、`{}` のブロック判定。
- プロファイル: 対話/非対話の差、`--no-profile`、欠落・構文エラー、`pkg` alias。
- Docker: TTY あり/なし、スクリプト引数、stdin 入力、PID 1 への SIGTERM、子プロセス終了。
- セキュリティ: 権限不足操作の拒否、alias/function/PATH による意図しないコマンド解決を防止。
- Golden tests: 入力スクリプト、期待 stdout、期待 stderr、期待終了ステータスを比較する。

## 7. 早期に確定すべき未解決事項

1. `os-spec v0.3 §8-4` と補足仕様の優先順位、および Phase 0 の8型実装範囲。
2. `return` は終了ステータスのみか、独自の値返却も導入するか。
3. 算術式の型規則、整数除算、Float との関係。
4. `$@` の引用時/非引用時の展開。
5. `$(...)` の末尾改行処理と終了ステータスの取得方法。
6. Alias 展開タイミングとコマンド解決優先順位。
7. 非対話実行での `/etc/slash/profile` 読込の失敗時挙動。
8. stdin が EOF になった場合の起動・終了挙動。
9. PID 1 のシグナル転送と子プロセス回収。
10. 構造化パイプラインの最小実装範囲。

## 8. 関連ファイル

- `docs/slash-spec.md` — 元の Slash 仕様書（レビュー時点では Draft）。
- `slash-review-01.md` — 仕様レビュー。
- `slash-spec-continuation.md` — 決定事項の補足仕様。

実際のリポジトリにこれらのファイルが存在するか、最新であるかは、再開時に確認すること。

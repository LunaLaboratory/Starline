# Remote origin と push の制約

最終更新: 2026/12/03

## 対象 remote

- name: `origin`
- URL: `https://github.com/LunaLaboratory/Starline`

## 基本方針

- push はユーザーから明示的に指示されたときのみ行う。エージェントが独断で push しない。
- push 前に `git status` と `git check-ignore -v <path>` で公開対象を確認する。
- monorepo 管理用のファイル・ディレクトリは公開しない。

## 公開禁止パス（`.gitignore`  AUTHENTIC）

以下は `.gitignore` に登録し、追跡対象から外す。

- `AGENTS.md`
- `CHANGELOG.md`
- `MEMORY.md`
- `agents/`
- `.agents/`
- `*.log.md`

既に追跡されている場合は `git rm --cached -r --ignore-unmatch <path>` でインデックスから除外し、
コミットに含めないようにする。ファイル自体はローカルに残す。

## 過去の事案

2026/12/02 にユーザー指示で `integration-round2` を `origin` へ push した。
その後、monorepo 管理用ファイルが含まれていたため、ユーザーが GitHub 側のブランチを削除する方針とした。
エージェントは remote 側のブランチを独断で削除しない。

## push 前チェックリスト

1. `git remote -v` で URL を確認
2. `git status --short` で不要な追跡ファイルがないことを確認
3. `git check-ignore -v AGENTS.md CHANGELOG.md MEMORY.md agents .agents` が有効であることを確認
4. ユーザーから push 指示があることを確認
5. push 後も large-file warning（`CHANGELOG.md`, `agents/docs/cmdlog.md` 等）が出た場合は、次のコミットで追跡対象を整理する

## 補足

- GitHub 側の large-file warning は、公開禁止ログを誤って追跡している兆候。ignore 設定を見直す。
- remote の削除・撤回はユーザーが行う。エージェントはローカルの origin 設定変更以外は行わない。

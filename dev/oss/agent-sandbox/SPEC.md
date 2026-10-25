# SPEC — agent-sandbox

## 1. 目的

Supervisor が複数の作業エージェントを同時に走らせるとき、各エージェントが
触れるファイルシステムとネットワークを**宣言的に制限**する。

## 2. 用語

| 用語 | 意味 |
|---|---|
| writable root | 書き込みを許可するディレクトリ (allowlist) |
| read-only root | 読み取りだけを許可するルート (既定は `/`) |
| unreadable glob | 読み取りも禁止するパスの glob |
| protected create target | 書き込み root 内でも作成を禁めるパス |
| network mode | `isolated` (netns 分離) / `full_access` |

## 3. 判定順序 (fail-closed)

```
1. full disk write かつ unreadable glob が空 の場合:
     full_access ネットワーク → 包まない (素通し)
     それ以外                    → ネットワークだけ隔離
2. それ以外:
     ファイルシステム + ネットワークを隔離
```

## 4. 生成される argv の構造

```
bwrap --dev /dev --proc /proc
       --ro-bind / /
       --bind <writable root> <writable root>   (allowlist の数だけ)
       --tmpfs <protected create target>
       --ro-bind /projects/software/null <unreadable file>    または --tmpfs <unreadable dir>
       --ro-bind /proc /proc
       [--tmpfs /run]
       [--unshare-net]
       --chdir <cwd>
       -- <command...>
```

## 5. 非目標

- macOS seatbelt / Windows sandbox (本 SPEC は Linux/bubblewrap のみ)
- プロセス監視・タイムアウト (別コンポーネント `procwrap` の責務)
- ネットワークフィルタの細粒度制御 (netns 分離のみ)

## 6. 受け入れ条件

- [x] 16 件のユニットテストが通る (うち 1 件は POSIX 専用で skip)
- [x] full write + full network で素通しになる
- [x] 書き込み allowlist 外のパスを拒否できる
- [x] glob を実パスに展開して mask する
- [ ] bubblewrap 結合テスト (Linux CI)
- [ ] symlink 脱出の実機検証 (POSIX)

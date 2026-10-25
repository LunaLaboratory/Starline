# tools

効率化ツール置き場。追加時は使い方をここに残す。登録は各ツールの所有者が `registry.json` に追記する。

## 使い方 (短縮コマンド)

リポジトリルートで (PowerShellは `.\tools`、cmdは `tools`):

```
.\tools.cmd --list
.\tools.cmd check <file...>
```

## commit.py

案内付きcommit。paths指定必須、事前にstatus/diff表示。

```
.\tools.cmd commit -m MSG -- <paths...> [--dry-run]
```

## grep.py

純Pythonの全文検索 (rg不要)。

```
.\tools.cmd grep PATTERN [PATH] [--include GLOB] [--max N]
```

## read.py

行番号付き表示。

```
.\tools.cmd read PATH [OFFSET] [LIMIT]
```

## wsl.py

WSL Ubuntu-24.04で実行。

```
.\tools.cmd wsl -- <cmd...>
```

## memory.py

エージェント専用の非公開記録 (`.agents/memory/<name>.md`)。所有者以外は読まない約束 (git管理下のため技術的不可視性なし)。

```
.\tools.cmd memory <name> write <text...>
.\tools.cmd memory <name> read
```

## rpi-exec.py

RPi定型SSH実行。パスワードは `RPI_PASS` 環境変数で渡す (ファイル保存禁止)。

```powershell
$env:RPI_PASS='<password>'
.\tools.cmd rpi --cmd "uname -a"
```

## check-encoding.py

文字化け検査。仕様書等のcommit前に通す。

```
tools check <file...>   (cmd) / .\tools.cmd check <file...>   (PowerShell)
```

NG(非UTF-8・代替文字・改行混在)を検出したらcommitしない。PowerShellでの書き込みは既定エンコーディングに注意し、テキスト変換はPython UTF-8明示で行う。

## lang-llvm-check.py / lang-wsl-check.py

LangのLLVM IR検証+オブジェクト化 (要llvmlite)。

```
tools lang-llvm [outdir] [--triple <triple>]
```
(cmdでは `tools`、PowerShellでは `.\tools.cmd`)

`projects/software/lang-language/langc/examples/*.ll` をparse+verifyする。outdir指定時はobjectを出す (既定x86-64 Linux。WSLのgccで `lang_rt.c` とlink可能)。`--triple aarch64-unknown-linux-gnu` でARM64向けを確認できる。

## lang-wsl-e2e.sh (Lang検証の標準手順)
**2026/10/06以降、LangのテストはWSLのUbuntu内で実行する。** Windows側のllvmliteは旧版のため使わない。

```
tools lang-e2e
```
(cmdでは `tools`、PowerShellでは `.\tools.cmd`)

内容: `cargo test` → `--emit-llvm` → `lang-wsl-check.py` でverify+object → gcc link → interp出力と一致確認。最後に `ALL OK` が出れば合格。

前提 (初回のみ, WSL内):
- rustup (ユーザー空間): `curl https://sh.rustup.rs -sSf | sh -s -- -y --no-modify-path`
- llvmlite: `python3 get-pip.py --user --break-system-packages` → `~/.local/bin/pip install --user --break-system-packages llvmlite` (0.50.0で検証済み。distro版0.42+LLVM14はopaque pointer非対応で不可)

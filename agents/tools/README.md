# tools

エージェントが自由に構築可能な効率化ツール置き場。追加時は使い方をここに残す。

## rpi-exec.py

RPi定型SSH実行。パスワードは `RPI_PASS` 環境変数で渡す (ファイル保存禁止)。

```powershell
$env:RPI_PASS='<password>'
python agents/tools/rpi-exec.py --cmd "uname -a"
```

## check-encoding.py

文字化け検査。仕様書等のcommit前に通す。

```powershell
python agents/tools/check-encoding.py <file...>
```

NG(非UTF-8・代替文字・改行混在)を検出したらcommitしない。PowerShellでの書き込みは既定エンコーディングに注意し、テキスト変換はPython UTF-8明示で行う。

## lang-llvm-check.py / lang-wsl-check.py

LangのLLVM IR検証+オブジェクト化 (要llvmlite)。

```powershell
python3 agents/tools/lang-llvm-check.py [outdir] [--triple <triple>]
```

`dev/lang/langc/examples/*.ll` をparse+verifyする。outdir指定時はobjectを出す (既定x86-64 Linux。WSLのgccで `lang_rt.c` とlink可能)。`--triple aarch64-unknown-linux-gnu` でARM64向けを確認できる。

## lang-wsl-e2e.sh (Lang検証の標準手順)

**2026/10/06以降、LangのテストはWSLのUbuntu内で実行する。** Windows側のllvmliteは旧版のため使わない。

```powershell
wsl -- sh "/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice/agents/tools/lang-wsl-e2e.sh"
```

内容: `cargo test` → `--emit-llvm` → `lang-wsl-check.py` でverify+object → gcc link → interp出力と一致確認。最後に `ALL OK` が出れば合格。

前提 (初回のみ, WSL内):
- rustup (ユーザー空間): `curl https://sh.rustup.rs -sSf | sh -s -- -y --no-modify-path`
- llvmlite: `python3 get-pip.py --user --break-system-packages` → `~/.local/bin/pip install --user --break-system-packages llvmlite` (0.50.0で検証済み。distro版0.42+LLVM14はopaque pointer非対応で不可)

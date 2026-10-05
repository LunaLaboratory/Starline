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

## lang-llvm-check.py

LangのLLVM IR検証+オブジェクト化 (要llvmlite)。

```powershell
python3 agents/tools/lang-llvm-check.py [outdir] [--triple <triple>]
```

`dev/lang/langc/examples/*.ll` をparse+verifyする。outdir指定時はobjectを出す (既定x86-64 Linux。WSLのgccで `lang_rt.c` とlink可能)。`--triple aarch64-unknown-linux-gnu` でARM64向けを確認できる。

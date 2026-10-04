# tools

エージェントが自由に構築可能な効率化ツール置き場。追加時は使い方をここに残す。

## rpi-exec.py

RPi定型SSH実行。パスワードは `RPI_PASS` 環境変数で渡す (ファイル保存禁止)。

```powershell
$env:RPI_PASS='<password>'
python agents/tools/rpi-exec.py --cmd "uname -a"
```

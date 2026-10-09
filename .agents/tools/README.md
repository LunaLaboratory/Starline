# tools

効率化ツール置き場。追加時は使い方をここに残す。

## ag.py (toolsコマンド群)

短縮ディスパッチャ。`registry.json` の対応表で解決する。

```powershell
python .agents/tools/ag.py --list
python .agents/tools/ag.py check <file...>
$env:RPI_PASS='<password>'; python .agents/tools/ag.py rpi --cmd "uname -a"
```

登録は各ツールの所有者が `registry.json` に追記する。

# agent-sandbox

LunaLabs の作業エージェントを**安全に並列稼働**させるための隔離ポリシーエンジン。
コマンドを bubblewrap で包む argv を組み立て、ファイルシステムは既定で読み専益、
書き込みは allowlist、見せたくないパスは glob で宣言して mask する。

- ステータス: **prototype** (実験。破壊的変更を許容)
- 言語: Python 3.11+ (本番は Rust/C++ への移植を想定。ADR `docs/design.md` 参照)
- ライセンス: Apache-2.0

## 使い方

```python
from sandbox import FileSystemPolicy, NetworkMode, build_bwrap_argv

policy = FileSystemPolicy(
    writable_roots=("/home/agent/work",),
    unreadable_globs=("*.pem", ".ssh/*"),
    protected_create_targets=(".git",),
)
result = build_bwrap_argv(
    ["./run_task.sh"], policy, "/home/agent/work",
    NetworkMode(full_access=False, isolated=True),
)
print(result.argv)   # bwrap に渡す引数
print(result.wrapped, result.network_isolated, result.masked_paths)
```

## 設計の要点

1. **fail-closed**: full disk write + full network のときだけ素通し。それ以外は常に包む
2. **既定で読み専益**: 書き込みは allowlist 形式
3. **glob は実パスに展開してから mask** (bwrap は glob を bind できない)
4. **mask の使い分け**: ファイルは `/projects/software/null` への ro-bind、ディレクトリは tmpfs
5. **symlink 脱出を検出** (`escapes_via_symlink`)
6. **保護対象** (`.git` 等) は書き込み root 内でも作成禁止

## テスト

```sh
python tests/test_policy.py        # 16 件 (1 件は POSIX のみ)
```

bubblewrap 自体を使う結合テストは Linux 専用 (`.github/workflows/ci.yml`)。

## 参照

- 仕様: `SPEC.md`
- 設計と観測元: `docs/design.md` (上流コードはコピーしていない)

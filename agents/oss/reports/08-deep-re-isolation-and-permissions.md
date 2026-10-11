# 08-deep-re-isolation-and-permissions

- カテゴリ: B (リバースエンジニアリング仕様化) — W1 の 6 解析レポートに続く W-RE
- 対象: 4 実装 (Codex CLI / Goose / OpenCode / Aider)
- 確認日: 2026/10/11
- 実行者: tsukikage

## 要約 (3行以内)

LunaLabs が 10〜30 の作業エージェントを安全に並列稼働させるために必要な
**「隔離」と「権限」と「コンテキスト圧縮」の 3 主題**について、4 実装の設計を仕様化した。
Codex CLI の bubblewrap 設計は**fail-closed かつ allowlist 駆動**で最も完成度が高く、
Goose の権限判定は**LLM を審判として使い失敗時は承認寄り**に倒す。
OpenCode は action/resource ルールで**既定 deny**、Aider は tree-sitter + ランキングで
トークン予算内のコード地図を作る。**4 案を合成した LunaLaws 仕様を §4 に提案**する。

## 0. 独立レビュー (report 07) による訂正 (2026-10-11)

この仕様は 6 件の解析 (report 01〜06) を材料にしている。独立レビュー後、
以下の点を訂正した上で仕様化している。

- OpenCode の `packages/containers` は **CI 用ビルドイメージ**であり実行時隔離ではない。
  OpenCode 自身の隔離はなく、`SECURITY.md` は Docker/VM を推奨する
- OpenHands の `app-backend-sandbox.spec.ts` は **iframe/origin 隔離の E2E** であり
  エージェント実行の隔離とは別物
- Goose 自身にも**隔離実装はない** (`container-use-mcp.md` は外部 MCP の導入手順書)
- したがって **隔離の仕様は Codex CLI のみを正本**とし、他 3 件は権限/連携の参考にする
- ログとキャンセルは「6 件共通の弱点」ではない。Cline (`cancelTask.ts`・`logging/`) と
  Codex (`rollout`・`otel`・TurnInterrupt) には存在する

## 1. 隔離 — Codex CLI `linux-sandbox/src/bwrap.rs` (125KB, commit 806d973)

### 1.1 入口と構造

```rust
pub(crate) fn create_bwrap_command_args(
    command: Vec<String>,
    file_system_sandbox_policy: &FileSystemSandboxPolicy,
    sandbox_policy_cwd: &Path,
    command_cwd: &Path,
    options: BwrapOptions,
) -> Result<BwrapArgs>
```

`BwrapArgs { args, preserved_files, synthetic_mount_targets, protected_create_targets }` を返す。
設計意図 (ソースコメント訳): 「bubblewrap でコマンドを包み、ファイルシステムは
**既定読み専用**とし、**明示的な書き込み可能 root** と、その後に重ねる**読み専用サブパス**を設ける」。

### 1.2 判断の順序 (fail-closed)

1. `get_unreadable_globs_with_cwd(cwd)` で「読ませたくない」glob を解決する
2. `has_full_disk_write_access()` が真で、かつ unreadable glob が空なら
   **bwrap を張らない** (オーバーヘッド回避)。ただし network mode が FullAccess でなければ
   `create_bwrap_flags_full_filesystem()` で**ネットワーク名前空間だけ制限**する
3. それ以外は `create_bwrap_flags()` → `create_filesystem_args()` で
   読み専用 root の bind mount と書き込み allowlist を構築する

**重要**: 「full write + full network のときだけ素通し」。それ以外は常に包む。
これは**既定で隔離あり**の方向設計。

### 1.3 主要な機構

| 機構 | 関数 | 役割 |
|---|---|---|
| 読み専用 root | `LINUX_PLATFORM_DEFAULT_READ_ROOTS` (const) | 既定で読み専用になる root 一覧 |
| glob 展開 | `expand_unreadable_globs_in_environment` / `expand_unreadable_globs_with_ripgrep` / `ripgrep_files` / `glob_files` | **ripgrep (`rg`) で glob を実パスに展開**して bwrap のマスクにする。`MAX_UNREADABLE_GLOB_MATCHES = 8192` で上限 |
| 書込み判定 | `is_within_allowed_write_paths(path, allowed_write_paths)` | allowlist 方式 |
| 保護対象 | `append_protected_create_targets_for_writable_root` | 書き込み root 内でも作成を禁める対象 |
| メタデータ隠蔽 | `append_metadata_path_masks_for_writable_root` / `transient_empty_metadata_path` | `/proc` 等のメタデータを空ファイル/空ディレクトリで bind して見せない |
| daemon 隔絶 | `append_daemon_socket_masks` | daemon ソケットを隠す |
| 存在しないパス | `append_missing_read_only_subpath_args` / `find_first_non_existent_component` | まだ無いパスも読み専用として張る |
| symlink | `canonical_target_if_symlinked_path` / `remap_paths_for_symlink_target` / `first_writable_symlink_component_in_path` | symlink による脱出を潰す |
| 既存ファイル保持 | `FileIdentity::from_metadata` + `preserved_files` | bind 前に実体を保持 |

### 1.4 LunaLabs への示唆

- **読み専益が既定、書き込みは allowlist** — 作業エージェントごとに
  「自分のワークツリーだけ書き込み可」を明示する方式はそのまま使える
- **glob で「見せないパス」を宣言し、ripgrep で実パス化してマスクする**仕組みは、
  LunaLabs の Credentials（パスワード・鍵）を隠す要件に直接的に対応する
- symlink・存在しないパス・daemon socket・メタデータまで潰す前提の網羅性が高い

## 2. 権限 (a) LLM 審判型 — Goose `crates/goose/src/permission/`

### 2.1 3 層構成

| ファイル | 主な要素 |
|---|---|
| `permission_inspector.rs` | `PermissionInspector` (ToolInspector 実装)・`cache_non_readonly_decision` |
| `permission_judge.rs` | `resolve_model_config`・`create_read_only_tool`・`create_check_messages`・`extract_read_only_request_ids`・`detect_read_only_requests`・`PermissionCheckResult` |
| `permission_store.rs` | `ToolPermissionRecord`・`ToolPermissionStore` (Default 実装) |

### 2.2 判定フロー

`detect_read_only_requests(provider, session_manager, session_id, tool_requests) -> Vec<String>`

1. 対象 tool_requests を `create_check_messages` で会話形式にする
2. `render_template("permission_judge.md")` をシステムプロンプトに使う
3. `resolve_model_config` でモデル設定を得る。**失敗したら warn して空配列を返す**
4. `provider.complete(...)` を 1 つの合成ツール付きで呼ぶ
5. `extract_read_only_request_ids(&message)` で読み専用と判定された request id を抽出

結果は `PermissionCheckResult { approved, needs_approval, denied }` に分類される。

### 2.3 重要な性質 (fail-closed)

- 審判が**失敗しても空配列**を返す = 「読み専用と認めない」= **approval が必要側に倒す**
- 非読み専用の判定結果はキャッシュする (`cache_non_readonly_decision`)

### 2.4 LunaLabs への示唆

- **LLM を権限の一次審判に使う**方式は、作業エージェントごとに人権限プロンプトを出すコストを下げる
- ただし審判は**一次判定**にとどめ、最終決定は ruleset (下記) と人の確認で行う二段構えが安全

## 3. 権限 (b) ルール駆動型 — OpenCode `packages/core/src/permission.ts` (12KB)

### 3.1 構造

```ts
const missingAgentPermissions: Permission.Ruleset =
  [{ action: "*", resource: "*", effect: "deny" }]   // ← 既定は全拒否

export function evaluate(action, resource, ...rulesets: Permission.Ruleset[]): Permission.Rule
export function merge(...rulesets: Permission.Ruleset[]): Permission.Ruleset
```

- 型: `ID` / `Source` / `Request` / `Reply` / `AssertInput` / `ReplyInput` / `AskResult` / `Event`
- エラー: `DeclinedError` / `CorrectedError` / `BlockedError` / `NotFoundError` (tagged error)
- `class Service extends Context.Service<Service, Interface>()` (Effect の Service パターン) +
  `Pending` インターフェース + `Layer.effect`

### 3.2 重要な性質

- **action / resource の 2 軸で effect (allow/deny/ask) を決める ruleset 方式**
- agent に許可が何も無い場合は `missingAgentPermissions` = **全 deny**
- `merge()` で複数 ruleset を合成し、`evaluate()` で単一判定に落とす
- `CorrectedError` がある = **ユーザーが指示を修正できる**経路を持つ

### 3.3 LunaLabs への示唆

- ruleset は「Supervisor が全エージェント共通に持つ基底 + エージェントごとの差分」という
  二層構造にできる。`merge()` と `evaluate()` の分離はそのまま取り入れるべき
- 既定 deny + 明示 allow の方向は Codex の bubblewrap 設計と一致する

## 4. コンテキスト圧縮 — Aider `aider/repomap.py` (28KB)

### 4.1 構造

```
class RepoMap:
  token_count(text)                       # トークン予算の計算
  get_repo_map(...)                       # 入口
  get_tags(fname, rel_fname)              # tree-sitter でタグ抽出
  _run_captures(query, node)              # tree-sitter query の capture 実行
  get_ranked_tags(...)                    # タグのランキング
  get_ranked_tags_map[_uncached](...)     # ランキング結果の地図化 (cache あり)
  render_tree(abs_fname, rel_fname, lois) # 木のレンダリング
  to_tree(tags, chat_rel_fnames)          # 木構造への変換
  load_tags_cache / save_tags_cache       # ディスクキャッシュ
```

### 4.2 アルゴリズム (読み取れた範囲)

1. `find_src_files(directory)` で対象ファイルを集める
2. tree-sitter で各ファイルのタグ (定義・識別子の参照) を取る
3. `get_ranked_tags` でタグをランク付けする (PageRank 類似と推定・**推定である**)
4. `token_count` で予算を見ながら `render_tree` / `to_tree` で
   現在のチャット対象ファイルに近いものほど詳しい木を出力する
5. タグはディスクキャッシュし、`get_mtime` で無効化する

### 4.3 LunaLabs への示唆

- **「全体を入れるのではなく、予算内で関連度の高いコード地図を渡す」**方式は
  作業エージェントのコンテキスト設計にそのまま使える
- tree-sitter (catalog §2 の候補) と組み合わせれば、Lang のエディター連携と共有できる

## 5. 提案: LunaLabs の隔離・権限の合成仕様 (ADR 候補)

**コードは流用しない。上記は設計の観測結果であり、LunaLabs は独自実装する (クリーンルーム)。**
隔離は Codex CLI のみが実装を持つ。OpenCode / OpenHands / Goose は隔離を持たない。

### 5.1 隔離 (agent sandbox)

1. 既定: ファイルシステムは**読み専益**。書き込みは allowlist (作業ディレクトリ + 明示された temp)
2. 書き込み allowlist 内でも「作成禁止パス」(保護対象) を別途定義する
3. 「見せないパス」は glob で宣言し、**実パスに展開してから空ファイル/空ディレクトリで mask** する
4. 隠す対象に Credentials (パスワード・鍵・トークンのファイル) を含める
5. symlink・存在しないパス・daemon socket・`/proc` メタデータも mask する
6. ネットワークも名前空間で分離し、LunaLabs の DNS 仲介 (10.10.10.10) を強制する
7. full write + full network のときだけ Sally 通過を許す (特別な互換モード)

### 5.2 権限 (二段構え)

- **第1段 (静的 ruleset)**: action / resource で allow / deny / ask を決める。
  複数 ruleset を `merge` し、`evaluate` で単一判定に落とす。**既定 deny**
- **第2段 (動的審判)**: 第1段で ask になったものに対し、LLM に「これは読み専用か」を
  判定させる。**審判が失敗したら ask のまま** (fail-closed)
- 人の確認: ask は必ず Supervisor または人に上がる。修正指示の経路も持つ

### 5.3 コンテキスト (作業エージェントへの情報)

- tree-sitter でタグを抽出 → ランキング → トークン予算内のコード地図を生成
- キャッシュは mtime で無効化

## 6. 未確認・次アクション

- Codex の `sandboxing/` (macOS seatbelt) と `windows-sandbox-rs` は未精読。
  LunaLabs は amd64 (Windows) と aarch64 (RPi) が主なので、
  **RPi/aarch64 Linux の bubblewrap が主経路**、Windows は sandboxing の設計のみ参考
- Codex の `protocol/src/permissions.rs` (184KB) は権限プロトコルの詳細。未精読
- OpenCode の `layer` (109〜304 行) の実装と UI 側のフローは未精読
- Goose の `config/permission.rs` (22.7KB) は未精読 (ルールの記述形式)
- Aider の `get_ranked_tags` (365〜576 行) のランキング式は未検証 (上記は推定)

## 出典

- `codex-rs/linux-sandbox/src/bwrap.rs` (commit 806d973)
- `crates/goose/src/permission/{permission_inspector,permission_judge,permission_store}.rs` (commit 3bd8520)
- `packages/core/src/permission.ts` (commit 055d95b)
- `aider/repomap.py` (commit 5dc9490)
- 一次資料はいずれも repo 外 clone: `C:\Users\neko-\AppData\Local\Temp\opencode\`

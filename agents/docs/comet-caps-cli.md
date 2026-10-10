# CometOS `caps` CLI Specification

- **Command:** `caps`
- **Status:** Draft
- **Version:** 0.1
- **Compatibility:** CometOS native, `apk`-style aliases, `apt`-style aliases

## 1. Basic Commands

| Operation | CometOS Native | `apk`-style | `apt`-style |
|---|---|---|---|
| Install | `caps install PKG` | `caps add PKG` | `caps install PKG` |
| Remove | `caps remove PKG` | `caps del PKG` | `caps remove PKG` |
| List installed | `caps list` | `caps info` | `caps list --installed` |
| Search | `caps search QUERY` | `caps search QUERY` | `caps search QUERY` |
| Package details | `caps info PKG` | `caps info PKG` | `caps show PKG` |
| Refresh repositories | `caps update` | `caps update` | `caps update` |
| Upgrade packages | `caps upgrade` | `caps upgrade` | `caps upgrade` |
| Verify integrity | `caps verify` | — | — |
| Preview changes | `caps install --dry-run PKG` | — | — |

> Compatibility note: Similar command names do not guarantee identical output or behavior. Compatibility aliases must be explicitly implemented and tested.

## 2. Repository Management

| Command | Description |
|---|---|
| `caps repo list` | List configured repositories |
| `caps repo add URL` | Add a repository |
| `caps repo remove NAME` | Remove a repository |
| `caps repo enable NAME` | Enable a repository |
| `caps repo disable NAME` | Disable a repository |
| `caps repo info NAME` | Show repository details |
| `caps repo refresh` | Refresh repository metadata |

## 3. Versions and Dependencies

| Command | Description |
|---|---|
| `caps versions PKG` | List available package versions |
| `caps pin PKG VERSION` | Pin a package version |
| `caps unpin PKG` | Remove a version pin |
| `caps depends PKG` | Show direct dependencies |
| `caps rdepends PKG` | Show reverse dependencies |
| `caps conflicts PKG` | Show package conflicts |
| `caps plan install PKG` | Preview an installation plan |
| `caps plan upgrade` | Preview an upgrade plan |

## 4. Security and Integrity

| Command | Description |
|---|---|
| `caps verify` | Verify installed packages |
| `caps verify PKG` | Verify a specific package |
| `caps trust list` | List trusted signing keys |
| `caps trust add KEY` | Add a trusted key |
| `caps trust remove KEY` | Remove a trusted key |
| `caps trust info KEY` | Show key details |
| `caps audit` | Audit package state and dependencies |

Security requirements:

- Official repository packages require valid signatures.
- Invalid or untrusted signatures are rejected in normal operation.
- Trust-key operations require appropriate privileges.
- `--yes` must not bypass signature or dependency validation.
- Signing-key rotation and revocation must be supported.

## 5. Transactions, History, and Cache

| Command | Description |
|---|---|
| `caps history` | List past package operations |
| `caps history show ID` | Show transaction details |
| `caps cache list` | List cached package files |
| `caps cache clean` | Remove unnecessary cached files |
| `caps download PKG` | Download without installing |
| `caps rollback ID` | Restore a supported previous state |

> Rollback requires retained package versions or snapshots. Transaction history alone is insufficient.

## 6. Global Options

| Option | Description |
|---|---|
| `--help` | Show help |
| `--version` | Show CLI version |
| `--dry-run` | Preview without applying changes |
| `--yes` | Skip ordinary confirmation prompts |
| `--verbose` | Enable detailed output |
| `--quiet` | Reduce output |
| `--json` | Emit machine-readable JSON |
| `--repo NAME` | Select a repository |
| `--config PATH` | Specify a configuration file |

## 7. Compatibility Examples

### `apk`-style

```sh
caps add nginx
caps del nginx
caps info nginx
caps update
caps upgrade
```

### `apt`-style

```sh
caps install nginx
caps remove nginx
caps show nginx
caps list --installed
caps update
caps upgrade
```

### CometOS native

```sh
caps install nginx --dry-run
caps plan upgrade
caps verify
caps repo list
caps trust list
```

## 8. Architecture Requirements

1. CLI aliases and argument translation belong to the compatibility layer.
2. All command variants use one shared package-management engine.
3. Dependency resolution, signature verification, and installation are implemented centrally.
4. Unsupported options must produce an explicit error rather than being silently ignored.
5. Package versioning follows SemVer 2.0.0; ABI and package-format compatibility are tracked separately.
6. Installation should use transactional staging and safe commit semantics where supported.
7. Repository metadata must be authenticated and validated.
8. `.apk` and `.deb` package-format compatibility is separate from CLI compatibility.

## 9. Initial Implementation Priority

| Priority | Feature |
|---|---|
| P0 | `install`, `remove`, `list`, `search`, `info` |
| P0 | `update`, `upgrade`, `--dry-run` |
| P0 | Dependency resolution and signature verification |
| P1 | Repository management and JSON output |
| P1 | `verify`, `depends`, `rdepends`, `versions` |
| P2 | History, cache management, rollback |
| P2 | Broader `apk`/`apt` option and output compatibility |

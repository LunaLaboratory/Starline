### CometOS Package Management — Initial Decisions

1. **Versioning**
   - Adopt Semantic Versioning 2.0.0.
   - Package version, OS compatibility, package-format version, and ABI compatibility are tracked separately.
   - Dependency constraints support version ranges.

2. **Dependency Resolution**
   - Resolve dependencies automatically by default.
   - Abort on unresolved conflicts rather than silently breaking the installed environment.
   - Preview planned changes before applying them.
   - Design for future lockfile support and reproducible installations.

3. **Package Signing and Trust**
   - Require signature verification for official repository packages.
   - Maintain trusted signing keys and support key rotation and revocation.
   - Reject invalid or untrusted signatures in normal operation.
   - Keep official release signing keys separate from ordinary development and repository infrastructure.

4. **CLI**
   - Command name: `caps`.
   - Core commands: `install`, `remove`, `list`, `search`, `info`, `update`, `upgrade`, and `verify`.
   - Repository management uses the `caps repo` subcommand.
   - Support dry-run previews for package operations.
   

| 内部操作                | APK互換   | APT互換                 |
| ------------------- | ------- | --------------------- |
| install             | add     | install               |
| remove              | del     | remove                |
| ListInstalled       | info    | caps list --installed |
| RefreshRepositories | update  | update                |
| Upgrade             | upgrade | upgrade               |
|                     |         |                       |

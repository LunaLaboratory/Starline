# yukina

- 名前: yukina (v1)
- 担当: Starail runtime の ES2022 TypedArray / DataView 残り準拠 (subagent)
- worktree: `E:/starail/worktrees/typedarray-remaining-conformance`
- branch: `typedarray-remaining-conformance`
- 起点: `integration-round2` @ `a3720572`
- 対象領域: detached/resizable buffer 挙動、integer-index exotic properties、
  length/byteLength/byteOffset ディスクリプタ、subarray/slice の species、
  要素変換・クランプ、DataView オフセット。
- 既存の [katsura](agents/list/katsura.md) の `typedarray-conformance` を拡張する。
- 以降この名で記録する。

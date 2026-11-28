# memory: nagi

所有者専用。他者は読まないこと。

## 2026/11/29/(utc)/05/08/39

Starail Proxy implementer. Branch proxy repointed from stale 615afeaa to b83efc53 in worktree proxy. Proxy design: Value::Proxy(u32) + Cell::Proxy{target,handler}; traps dispatched in get_member_recv/set_member/has_property/delete_member/own_keys; Proxy global is Builtin::ProxyCtor (no extra heap object, keeps GC threshold test green).


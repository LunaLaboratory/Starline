from pathlib import Path
from datetime import datetime, timezone, timedelta

root = Path(r"E:\starail\worktrees\es2022-promise-language")
jst = timezone(timedelta(hours=9))
ts = datetime.now(jst).strftime("%Y/%m/%d/(utc+9)/%H/%M/%S")
agent = "[amane-promise](agents/list/amane-promise.md)"

# agentslist
p = root / "agents/docs/agentslist.md"
text = p.read_text(encoding="utf-8")
entry = f"""

## {ts} {agent} 新規

- {agent}(v1): Starail runtime ES2022 Promise/Modules/LanguageEval/LanguageGenerator/LanguageClass/LanguageIterationEnv/LanguageStrict/LanguageWith common-root-cause fix subagent. worktree `E:/starail/worktrees/es2022-promise-language`, branch `es2022-promise-language`, base `integration-round2` @ `0116944e`. 以降この名で記録する。
"""
if "amane-promise" not in text:
    p.write_text(text.rstrip() + entry, encoding="utf-8")
    print("agentslist appended")
else:
    print("agentslist already present")

# profile
ap = root / "agents/list/amane-promise.md"
if not ap.exists():
    ap.write_text(f"""# amane-promise

- name: amane-promise
- version: v1
- role: Starail runtime ES2022 common root-cause fixer (subagent)
- worktree: `E:/starail/worktrees/es2022-promise-language`
- branch: `es2022-promise-language`
- base: `integration-round2` @ `0116944e`
- scope: Promise, Modules, LanguageEval, LanguageGenerator, LanguageClass, LanguageIterationEnv, LanguageStrict, LanguageWith
- constraints: no push; no other worktrees; shared verify slot for Test262; unique target `/mnt/e/starail-target-es2022-promise-language`; cargo -j 1; low-memory settings
- registered: {ts}
""", encoding="utf-8")
    print("profile created")
else:
    print("profile exists")

# cmdlog
cmdlog = root / "agents/docs/cmdlog.md"
line = f"- [{ts}] {agent} register session (agentslist/profile/memory init planned) -> OK\n"
with cmdlog.open("a", encoding="utf-8") as f:
    f.write(line)
print("cmdlog appended")

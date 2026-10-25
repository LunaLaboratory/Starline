import io

# ---- gc.rs: Builtin に Array/Object 系を追加 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/gc.rs"
s = io.open(p, encoding="utf-8").read()
old = """    MathAbs,"""
new = """    /// Array / Object など Rust 側で実装する静的メソッド。
    ArrayIsArray,
    ObjectKeys,
    ObjectValues,
    ObjectEntries,
    ObjectAssign,
    ObjectFreeze,
    ObjectGetOwnPropertyNames,
    ObjectDefineProperty,
    ObjectGetOwnPropertyDescriptor,
    MathAbs,"""
assert s.count(old) == 1, ("enum", s.count(old))
s = s.replace(old, new, 1)

old = """            Builtin::Test262ErrorFn => "Test262Error","""
new = """            Builtin::Test262ErrorFn => "Test262Error",
            Builtin::ArrayIsArray => "array",
            Builtin::ObjectKeys
            | Builtin::ObjectValues
            | Builtin::ObjectEntries
            | Builtin::ObjectAssign
            | Builtin::ObjectFreeze
            | Builtin::ObjectGetOwnPropertyNames
            | Builtin::ObjectDefineProperty
            | Builtin::ObjectGetOwnPropertyDescriptor => "object","""
assert s.count(old) == 1, ("module", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("gc builtins added")

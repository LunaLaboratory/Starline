import io

p = "projects/software/bang-runtime/crates/bang-engine/src/gc.rs"
s = io.open(p, encoding="utf-8").read()

# enum に追加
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

# module(): operation() 側と区別するため直後の `_ => "math"` まで含める
old = """            Builtin::Test262ErrorFn => "Test262Error",
            _ => "math","""
new = """            Builtin::Test262ErrorFn => "Test262Error",
            Builtin::ArrayIsArray => "array",
            Builtin::ObjectKeys
            | Builtin::ObjectValues
            | Builtin::ObjectEntries
            | Builtin::ObjectAssign
            | Builtin::ObjectFreeze
            | Builtin::ObjectGetOwnPropertyNames
            | Builtin::ObjectDefineProperty
            | Builtin::ObjectGetOwnPropertyDescriptor => "object",
            _ => "math","""
assert s.count(old) == 1, ("module", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("gc enum + module added")

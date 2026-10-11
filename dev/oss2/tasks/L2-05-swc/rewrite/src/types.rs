//! TypeScript type representation.
//!
//! Types are parsed only so they can be *erased*: the parser accepts them,
//! records spans where useful, and the transform throws them away. The
//! representation is intentionally shallow — no type checking, no inference,
//! no resolution of imported names.

use crate::ast::PropName;

/// A `<T, U extends V = W>` type-parameter list entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeParam {
    pub name: String,
    pub constraint: Option<Box<Type>>,
    pub default: Option<Box<Type>>,
}

/// One parameter in a function type or a type-level call/construct signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnParam {
    pub name: Option<String>,
    pub ty: Box<Type>,
    pub rest: bool,
    pub optional: bool,
}

/// A call/construct signature shared by interfaces, object types and function
/// types: `<T>(a: T): R`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnSig {
    pub type_params: Vec<TypeParam>,
    pub params: Vec<FnParam>,
    pub ret: Option<Box<Type>>,
}

/// A member of an `interface` body or an inline object type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeMember {
    /// `readonly name?: T`
    Prop {
        name: PropName,
        optional: bool,
        readonly: bool,
        ty: Option<Box<Type>>,
    },
    /// `name?<T>(a: T): R`
    Method {
        name: PropName,
        optional: bool,
        sig: FnSig,
    },
    /// `[key: string]: T`
    Index {
        key: String,
        key_ty: Box<Type>,
        ty: Box<Type>,
    },
    /// `(a: T): R`
    Call { sig: FnSig },
    /// `new (a: T): R`
    Construct { sig: FnSig },
}

/// A type expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    /// `Foo`, `Foo<T, U>`, `Array<T>`
    Ref { name: String, args: Vec<Type> },
    /// `T[]` (and `T[][]`)
    Array(Box<Type>),
    /// `[A, B]`
    Tuple(Vec<Type>),
    /// `(a: A, b?: B) => R`
    Fn {
        params: Vec<FnParam>,
        ret: Box<Type>,
    },
    /// `{ a: 1; b(): void }`
    Object { members: Vec<TypeMember> },
    /// `A | B`
    Union(Vec<Type>),
    /// `A & B`
    Intersection(Vec<Type>),
    /// `(A)`
    Paren(Box<Type>),
    /// `"lit"`, `12`, `true`, `null`
    Literal(TypeLit),
    /// `keyof T`
    Keyof(Box<Type>),
    /// `T[K]`
    Indexed {
        obj: Box<Type>,
        index: Box<Type>,
    },
    /// `typeof x`
    Typeof(TypeRef),
    /// The `const` modifier in `as const`.
    Const,
}

/// A literal type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeLit {
    Num(String),
    Str(String),
    Bool(bool),
    Null,
}

/// A dotted reference used by `typeof a.b.c`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeRef {
    pub path: Vec<String>,
}

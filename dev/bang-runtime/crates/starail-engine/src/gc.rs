//! Mark-Sweep GC ヒープと JS値表現。
//! JSValue のうち文字列・オブジェクト・関数はヒープ上に管理し、ルート (VMスタック・
/// フレーム環境・グローバル環境) から到達性で回収する。

use std::collections::BTreeMap;
use std::rc::Rc;

use num_bigint::BigInt;

use crate::jsstring::JsString;
use crate::vm::{BindingState, Env, Environment, Op};

/// GC管理下のJS値。Str/Obj/Func はヒープインデックス。
/// StrHost は Host ABI 境界専用 (GC管理外) のRust側文字列。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Undefined,
    /// 配列の elision (`[,,x]`) / `delete arr[i]` が作る「穴」。
    /// 明示的な `undefined` と区別するために内部表現としてのみ使う。
    /// ユーザーコードへは決して露出せず、Get/HasProperty では
    /// プロトタイプ連鎖を辿って解決する (仕様の HasProperty/Get 意味論)。
    Hole,
    Null,
    Bool(bool),
    Number(f64),
    Str(u32),
    Obj(u32),
    Arr(u32),
    Func(u32),
    Builtin(Builtin),
    /// レシーバ付きメソッド (this 相当)。配列/文字列の組み込みが使う。
    Method(Builtin, Box<Value>),
    StrHost(String),
    Symbol(u32),
    /// private name (Phase 6G1)。class 評価ごとに一意な id。
    /// 通常の値としては使えず、private element のキーとしてのみ用いる。
    PrivateName(u32),
    /// 任意精度整数 (BigInt)。クローンを軽くするため Rc で包む。
    BigInt(Rc<BigInt>),
    /// Proxy (ES6)。target と handler はヒープ上の同じ cell に保持する。
    Proxy(u32),
}

impl Value {
    /// JS の `+` 判定で使う: 数値として扱える型か。
    pub fn is_number_or_bool(&self) -> bool {
        matches!(self, Value::Number(_) | Value::Bool(_))
    }

    /// 数値化 (Bool: true=1/false=0)。
    pub fn to_number_value(&self) -> Result<f64, String> {
        match self {
            Value::Number(n) => Ok(*n),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            other => Err(format!("数値変換できません: {other:?}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Builtin {
    ConsoleLog,
    ArrayPush,
    StrMatch,
    StrMatchAll,
    StrSearch,
    StrReplace,
    StrReplaceAll,
    /// `String.raw` (タグ付きテンプレート用の生文字列連結)。
    StringRaw,
    ArrAt,
    ArrFlat,
    ArrFlatMap,
    SymbolFor,
    SymbolKeyFor,
    RegExpCtor,
    /// `RegExp.prototype.compile` (Annex B) — 既存インスタンスを再コンパイルする。
    RegExpCompile,
    RegExpTest,
    RegExpExec,
    RegExpToString,
    RegExpSymbolMatch,
    RegExpSymbolSearch,
    RegExpSymbolReplace,
    RegExpSymbolSplit,
    RegExpSymbolMatchAll,
    SymbolCtor,
    SymbolToString,
    SymbolValueOf,
    SymbolGetDescription,
    RegExpGetSource,
    RegExpGetFlags,
    /// RegExp.prototype の真偽値フラグ getter (文字は 'g','i','m','s','u','y','d','v')。
    RegExpFlagGetter(u8),
    /// `RegExp.prototype.compile` (pattern/flags を検証して再初期化する)。
    ArrayPop,
    /// `Array.prototype.shift` (ES5; collection Test262 の harness が使用)。
    ArrayShift,
    /// `Array.prototype.unshift` (ES5; collection Test262 の harness が使用)。
    ArrayUnshift,
    ArrayJoin,
    ArrayIndexOf,
    ArrayIncludes,
    StrToUpper,
    StrToLower,
    StrIndexOf,
    StrSlice,
    StrCharAt,
    /// `String.prototype.charCodeAt` (UTF-16 コードユニット値)。
    StrCharCodeAt,
    /// `String.prototype.codePointAt` (Unicode コードポイント値)。
    StrCodePointAt,
    /// `String.prototype.substring` (UTF-16 インデックス)。
    StrSubstring,
    /// `String.prototype.substr` (UTF-16 インデックス)。
    StrSubstr,
    StrIncludes,
    StrTrim,
    /// `String.prototype.trimEnd` / `trimRight`。
    StrTrimEnd,
    /// `String.prototype.lastIndexOf` (UTF-16 インデックス、後方検索)。
    StrLastIndexOf,
    /// `String.prototype.normalize` (NFC/NFD/NFKC/NFKD)。
    StrNormalize,
    /// `String.prototype.localeCompare` (符号のみ保証)。
    StrLocaleCompare,
    StrSplit,
    FsReadFile,
    FsWriteFile,
    ProcessExit,
    /// `process.on(event, listener)` (unhandledRejection / rejectionHandled)。
    ProcessOn,
    Eval,
    /// Global isFinite(number): ToNumber して有限か判定する。
    GlobalIsFinite,
    /// Global isNaN(number): ToNumber して NaN か判定する。
    GlobalIsNaN,
    /// generator の `.next()`。
    GeneratorNext,
    /// generator の `.return()`。
    GeneratorReturn,
    /// generator の `.throw()`。
    GeneratorThrow,
    /// Test262用: `assert` オブジェクトのメソッド。
    AssertCall,
    AssertSameValue,
    AssertStrictEqual,
    AssertNotSameValue,
    AssertCompareArray,
    /// Test262用: `Test262Error(msg)` 呼出 (new は呼出に desugar される)。
    Test262ErrorFn,
    /// Test262用: `$262.createRealm()` (浅い realm global を返す)。
    T262CreateRealm,
    /// Test262用: `$262.evalScript(code)`。`eval` と同じく現在フレームに連結する。
    T262EvalScript,
    /// Test262用: `$262.detachArrayBuffer(buffer)` (detach 印を付ける)。
    T262DetachArrayBuffer,
    /// Array / Object など Rust 側で実装する静的メソッド。
    ArrayIsArray,
    /// Array.from / Array.fromAsync (array-conformance-remaining)。
    ArrayFrom,
    /// Array.of(...items) (ES2022 Array static).
    ArrayOf,
    ArrayFromAsync,
    /// Array.fromAsync の非同期反復ステートマシン (内部メソッド)。
    ArrayFromAsyncStep,
    ArrayFromAsyncReject,
    ObjectKeys,
    ObjectValues,
    ObjectEntries,
    ObjectAssign,
    ObjectFreeze,
    ObjectSeal,
    ObjectIsFrozen,
    ObjectIsSealed,
    ObjectGetOwnPropertyNames,
    ObjectGetOwnPropertySymbols,
    ReflectGet,
    ReflectSet,
    ReflectDeleteProperty,
    ReflectHas,
    ReflectOwnKeys,
    ReflectDefineProperty,
    ReflectGetOwnPropertyDescriptor,
    ObjectDefineProperty,
    ObjectGetOwnPropertyDescriptor,
    /// `Object.getPrototypeOf` / `Reflect.getPrototypeOf`。
    ObjectGetPrototypeOf,
    ReflectGetPrototypeOf,
    /// `Object.setPrototypeOf` / `Reflect.setPrototypeOf`。
    ObjectSetPrototypeOf,
    ReflectSetPrototypeOf,
    /// `Object.isExtensible` / `Reflect.isExtensible`。
    ObjectIsExtensible,
    ReflectIsExtensible,
    /// `Object.preventExtensions` / `Reflect.preventExtensions`。
    ObjectPreventExtensions,
    ReflectPreventExtensions,
    /// `Reflect.apply(target, thisArg, args)` (Proxy の apply trap を経由)。
    ReflectApply,
    /// `Reflect.construct(target, args, newTarget)` (Proxy の construct trap を経由)。
    ReflectConstruct,
    MathAbs,
    MathFloor,
    MathCeil,
    MathRound,
    MathSqrt,
    MathMin,
    MathMax,
    MathPow,
    // ES2022 Math 関数 (残り)
    MathAcos,
    MathAcosh,
    MathAsin,
    MathAsinh,
    MathAtan,
    MathAtanh,
    MathAtan2,
    MathCbrt,
    MathClz32,
    MathCos,
    MathCosh,
    MathExp,
    MathExpm1,
    MathFround,
    MathHypot,
    MathImul,
    MathLog,
    MathLog1p,
    MathLog2,
    MathLog10,
    MathRandom,
    MathSign,
    MathSin,
    MathSinh,
    MathTan,
    MathTanh,
    MathTrunc,
    // Number 静的メソッド
    NumberIsFinite,
    NumberIsInteger,
    NumberIsNaN,
    NumberIsSafeInteger,
    NumberParseFloat,
    NumberParseInt,
    // Number.prototype メソッド
    NumberToString,
    NumberValueOf,
    NumberToLocaleString,
    NumberToFixed,
    NumberToExponential,
    NumberToPrecision,
    /// `Error` 系コンストラクタ。種別名は Value::Method の第2要素で渡す。
    ErrorCtor,
    /// グローバル関数 `Number(x)` / `String(x)` / `Boolean(x)`。
    NumberCtor,
    StringCtor,
    BooleanCtor,
    /// `Array(...)` / `new Array(...)` と `Object(...)` / `new Object(...)`。
    ArrayCtor,
    ObjectCtor,
    /// `Object.create(proto, propertiesObject)` — [[Prototype]] 付きオブジェクト生成。
    ObjectCreate,
    /// `Array.prototype.concat` (1段だけ平坦化する)。
    ArrayConcat,
    /// `Array.prototype.at`。
    ArrayAt,
    /// `String.prototype.at`。
    StrAt,
    /// `Object.hasOwn`。
    ObjectHasOwn,
    /// `Object.create(O, properties)` (O を [[Prototype]] に持つ新規オブジェクト)。
    /// `Object.is(a, b)` (SameValue 比較)。
    ObjectIs,
    /// `Object.defineProperties(O, descriptors)`。
    ObjectDefineProperties,
    /// `Object.getOwnPropertyDescriptors(O)` (全 own key の完全なディスクリプタ)。
    ObjectGetOwnPropertyDescriptors,
    /// `Object.fromEntries(iterable)` (key/value ペアから通常オブジェクトを生成)。
    ObjectFromEntries,
    /// `Object(primitive)` が作ったラッパの valueOf / toString。
    WrapperValueOf,
    WrapperToString,
    /// `String.fromCharCode(...codes)` (各引数を ToUint16)。
    StringFromCharCode,
    /// `String.fromCodePoint(...cps)` (各引数を Unicode コードポイント)。
    StringFromCodePoint,
    /// `String.prototype.concat(...pieces)`。
    StrConcat,
    /// `BigInt.asIntN(bits, value)` / `BigInt.asUintN(bits, value)`。
    BigIntAsIntN,
    BigIntAsUintN,
    /// `BigInt.prototype.toString([radix])` / `toLocaleString()` / `valueOf()`。
    BigIntToString,
    BigIntToLocaleString,
    BigIntValueOf,
    // ---- Object.prototype (receiver 必須の基本メソッド) ----
    /// `Object.prototype.hasOwnProperty`。
    ObjectHasOwnProperty,
    /// `Object.prototype.isPrototypeOf`。
    ObjectIsPrototypeOf,
    /// `Object.prototype.propertyIsEnumerable`。
    ObjectPropertyIsEnumerable,
    /// `Object.prototype.toString` (`[object Tag]` を返す)。
    ObjectToString,
    /// `Object.prototype.valueOf`。
    ObjectValueOf,
    /// `Object.prototype.toLocaleString` (this.toString() へ委譲)。
    ObjectToLocaleString,
    // ---- Array / String.prototype の基本メソッド ----
    /// `Array.prototype.toString` / `Array.prototype.toLocaleString` (join 相当)。
    ArrayToString,
    ArrayToLocaleString,
    /// `String.prototype.toString` / `String.prototype.valueOf`。
    StringToString,
    StringValueOf,
    /// `String.prototype.toLocaleString`。
    StringToLocaleString,
    /// `Error.prototype.toString`。
    ErrorToString,
    /// `f.call(thisArg, ...)` / `f.apply(thisArg, argsArray)`。
    FuncCall,
    FuncApply,
    /// `f.bind(thisArg, ...args)`。束縛関数を生成する。
    FuncBind,
    /// 束縛関数内部の呼出 (receiver に束縛情報を保持する)。
    FuncBoundCall,
    /// グローバル `Function` (`new Function(params..., body)`)。
    FunctionCtor,
    /// `Function.prototype` 自身の [[Call]] (undefined を返す)。
    FunctionPrototypeCall,
    /// `Function.prototype.call` (呼出対象は第1引数)。
    FunctionProtoCall,
    /// `Function.prototype.apply` (呼出対象は第1引数)。
    FunctionProtoApply,
    /// `Function.prototype.bind` (束縛対象は第1引数)。
    FunctionProtoBind,
    /// `Proxy(target, handler)` / `new Proxy(target, handler)`。
    ProxyCtor,
    /// `Proxy.revocable(target, handler)`。
    ProxyRevocable,
    /// revocable が返す revoke() (receiver は Proxy 値)。
    ProxyRevoke,
    ThrowTypeError,
    /// グローバル関数 `BigInt(x)`。
    BigIntCtor,
    // ---- Promise / async-await ----
    /// グローバル `Promise` コンストラクタ。
    PromiseCtor,
    /// `Promise.resolve` / `Promise.reject` / `Promise.all` / `Promise.race`。
    PromiseResolve,
    PromiseReject,
    PromiseAll,
    PromiseRace,
    PromiseAllSettled,
    PromiseAny,
    /// `Promise.prototype.then` / `catch` / `finally` (Value::Method 経由)。
    PromiseThen,
    PromiseCatch,
    PromiseFinally,
    /// executor へ渡す resolve/reject。receiver に promise id を格納する。
    PromiseResolveFn,
    PromiseRejectFn,
    /// Promise.all / race の要素反応。receiver に状態ホルダを格納する。
    PromiseCombinator,
    /// NewPromiseCapability 用の内部 executor。呼ばれると receiver の
    /// `__resolve` / `__reject` に引数を保存する (ES2022 species 対応)。
    PromiseCapabilityExecutor,
    /// ES module namespace オブジェクトの export getter。
    /// receiver (`Value::Method` の第2要素) に "module\0export" を保持する。
    ModuleNamespaceGet,
    /// `JSON.parse(text)` / `JSON.stringify(value, replacer, space)`。
    JsonParse,
    JsonStringify,
    /// グローバル `structuredClone(value)` (JSON互換値の最小ディープクローン)。
    StructuredClone,
    /// Array のコールバック系メソッド (ES2022 で頻出するもの)。
    ArrFind,
    ArrFindLast,
    ArrMap,
    ArrFilter,
    ArrForEach,
    ArrSlice,
    ArrSome,
    ArrEvery,
    /// Array の破壊的 / 集約系メソッド。
    ArrReduce,
    ArrReduceRight,
    ArrFill,
    ArrSort,
    ArrSplice,
    ArrReverse,
    ArrFindLastIndex,
    /// Array search family: findIndex (callback) and lastIndexOf (reverse search).
    ArrFindIndex,
    ArrLastIndexOf,
    ArrCopyWithin,
    /// Array iterator (`entries` / `keys` / `values` / `Symbol.iterator`) とその next/return。
    ArrIterValues,
    ArrIterKeys,
    ArrIterEntries,
    ArrIterNext,
    ArrIterReturn,
    /// iterator の `Symbol.iterator` (自身を返す)。
    IterSelf,
    /// String の頻出メソッド。
    StrStartsWith,
    StrEndsWith,
    StrPadStart,
    StrPadEnd,
    StrRepeat,
    StrTrimStart,
    // ---- Map / Set ----
    /// グローバル `Map(...)` / `new Map(...)`。
    MapCtor,
    /// グローバル `Set(...)` / `new Set(...)`。
    SetCtor,
    /// `Map.prototype.*` (receiver は Value::Method で保持)。
    MapSet,
    MapGet,
    MapHas,
    MapDelete,
    MapClear,
    MapKeys,
    MapValues,
    MapEntries,
    MapForEach,
    /// `Map.prototype.size` getter (ES2022 accessor descriptor).
    MapSize,
    /// `Set.prototype.*` (receiver は Value::Method で保持)。
    SetAdd,
    SetHas,
    SetDelete,
    SetClear,
    SetKeys,
    SetValues,
    SetEntries,
    SetForEach,
    /// `Set.prototype.size` getter (ES2022 accessor descriptor).
    SetSize,
    /// Map/Set iterator の `next()` と `Symbol.iterator` (自分を返す)。
    IterNext,
    // ---- WeakMap / WeakSet (object keys only, no enumeration) ----
    /// グローバル `WeakMap(...)` / `new WeakMap(...)`。
    WeakMapCtor,
    /// `WeakMap.prototype.get/set/has/delete` (Value::Method 経由)。
    WeakMapGet,
    WeakMapSet,
    WeakMapHas,
    WeakMapDelete,
    /// グローバル `WeakSet(...)` / `new WeakSet(...)`。
    WeakSetCtor,
    /// `WeakSet.prototype.add/has/delete` (Value::Method 経由)。
    WeakSetAdd,
    WeakSetHas,
    WeakSetDelete,
    // ---- WeakRef / FinalizationRegistry (ES2021, Rust 側で完結) ----
    /// `WeakRef(target)` / `new WeakRef(target)`。
    WeakRefCtor,
    /// `WeakRef.prototype.deref()` (Value::Method が receiver を保持)。
    WeakRefDeref,
    /// `FinalizationRegistry(cleanup)` / `new FinalizationRegistry(cleanup)`。
    FinalizationRegistryCtor,
    /// `FinalizationRegistry.prototype.register(target, holdings, token)`。
    FinalizationRegister,
    /// `FinalizationRegistry.prototype.unregister(token)`。
    FinalizationUnregister,
    /// `FinalizationRegistry.prototype.cleanupSome()`。
    FinalizationCleanupSome,
    // ---- Typed Arrays / ArrayBuffer / DataView ----
    /// `new ArrayBuffer(length)` / `ArrayBuffer(length)`。
    ArrayBufferCtor,
    /// `ArrayBuffer.isView(arg)`。
    ArrayBufferIsView,
    /// `ArrayBuffer.prototype.slice(start, end)` (receiver = buffer)。
    ArrayBufferSlice,
    /// `ArrayBuffer.prototype.resize(newLength)`。
    ArrayBufferResize,
    /// `ArrayBuffer.prototype.transfer()`。
    ArrayBufferTransfer,
    /// `ArrayBuffer.prototype.transferToFixedLength()`。
    ArrayBufferTransferFixed,
    /// `new DataView(buffer, byteOffset, byteLength)`。
    DataViewCtor,
    /// DataView の accessor。receiver = view、u8 = メソッド種別コード。
    DataViewMethod(u8),
    /// TypedArray のメソッド。receiver = view、u8 = メソッド種別コード。
    TypedArrayMethod(u8),
    /// `TypedArray.from(source[, mapfn[, thisArg]])` (receiver = constructor)。
    TypedArrayFrom,
    /// `TypedArray.of(...items)` (receiver = constructor)。
    TypedArrayOf,
    /// TypedArray コンストラクタ。u8 = 要素種別コード (TaKind::from_code)。
    TypedArrayCtor(u8),
    /// TypedArray / DataView / ArrayBuffer の prototype accessor getter。
    /// receiver = view/buffer、u8 = フィールドコード (`vm::VIEW_GET_*`)。
    TaViewGetter(u8),
    // ---- SharedArrayBuffer / Atomics (基盤) ----
    /// `SharedArrayBuffer(length)` / `new SharedArrayBuffer(length)`。
    SharedArrayBufferCtor,
    /// `SharedArrayBuffer.prototype.byteLength` の getter (receiver 必須)。
    SharedArrayBufferByteLength,
    /// `SharedArrayBuffer.prototype.slice(start, end)` (receiver 必須)。
    SharedArrayBufferSlice,
    /// `SharedArrayBuffer.isView(value)`。
    SharedArrayBufferIsView,
    /// `SharedArrayBuffer.prototype.grow(newLength)` (receiver 必須、growable SAB のみ)。
    SharedArrayBufferGrow,
    /// `SharedArrayBuffer.prototype.growable` の getter (receiver 必須)。
    SharedArrayBufferGrowable,
    /// `SharedArrayBuffer.prototype.maxByteLength` の getter (receiver 必須)。
    SharedArrayBufferMaxByteLength,
    /// `SharedArrayBuffer.prototype[Symbol.toStringTag]` の getter (receiver 必須)。
    SharedArrayBufferToStringTag,
    /// `Atomics.load / store / add / sub / and / or / xor / exchange / compareExchange / isLockFree`。
    AtomicsLoad,
    AtomicsStore,
    AtomicsAdd,
    AtomicsSub,
    AtomicsAnd,
    AtomicsOr,
    AtomicsXor,
    AtomicsExchange,
    AtomicsCompareExchange,
    AtomicsIsLockFree,
    /// `Atomics.wait` (同期待機)。シングルスレッド VM では決定的に not-equal / timed-out を返す。
    AtomicsWait,
    /// `Atomics.notify` (待機スレッド起床)。他エージェントが居ないため常に 0。
    AtomicsNotify,
    /// `Atomics.waitAsync` (非同期待機)。同期結果オブジェクトのみを返す。
    AtomicsWaitAsync,
    // ---- Intl (最小サブセット / ICU 非依存、Rust 側で完結) ----
    /// `new Intl.NumberFormat(locales, options)`。
    IntlNumberFormatCtor,
    /// `Intl.NumberFormat.prototype.format(value)`。
    IntlNumberFormatFormat,
    /// `Intl.NumberFormat.prototype.resolvedOptions()`。
    IntlNumberFormatResolvedOptions,
    /// `Intl.NumberFormat.prototype.formatToParts(value)`。
    IntlNumberFormatFormatToParts,
    /// `Intl.NumberFormat.prototype.format` getter (束縛関数を返す)。
    IntlNumberFormatGetFormat,
    /// `new Intl.DateTimeFormat(locales, options)`。
    IntlDateTimeFormatCtor,
    /// `Intl.DateTimeFormat.prototype.format(date)`。
    IntlDateTimeFormatFormat,
    /// `Intl.DateTimeFormat.prototype.resolvedOptions()`。
    IntlDateTimeFormatResolvedOptions,
    /// `Intl.DateTimeFormat.prototype.formatToParts(date)`。
    IntlDateTimeFormatFormatToParts,
    /// `Intl.DateTimeFormat.prototype.format` getter (束縛関数を返す)。
    IntlDateTimeFormatGetFormat,
    /// `new Intl.Collator(locales, options)`。
    IntlCollatorCtor,
    /// `Intl.Collator.prototype.compare(a, b)`。
    IntlCollatorCompare,
    /// `Intl.Collator.prototype.resolvedOptions()`。
    IntlCollatorResolvedOptions,
    /// `Intl.Collator.prototype.compare` getter (束縛関数を返す)。
    IntlCollatorGetCompare,
    /// `Intl.{NumberFormat,DateTimeFormat,Collator}.supportedLocalesOf(list)`。
    IntlSupportedLocalesOf,
    // ---- Date / time (Rust 側で完結、ICU / tz DB 非依存) ----
    /// `Date(...)` (呼出は現在時刻文字列、`new` は Date オブジェクト)。
    DateCtor,
    /// `Date.now()` / `Date.parse(s)` / `Date.UTC(...)`。
    DateNow,
    DateParse,
    DateUTC,
    /// `Date.prototype.*` メソッド。u8 = メソッドコード (`vm::DATE_*`)。
    DateMethod(u8),
}

impl Builtin {
    /// ES2022 `Function.length` for String, common, and Collection builtins.
    pub fn arity(&self) -> f64 {
        use Builtin::*;
        match self {
            // String コンストラクタと静的メソッド
            StringCtor | StringFromCodePoint | StringFromCharCode | StringRaw => 1.0,
            // String.prototype
            StringToString | StringValueOf | StringToLocaleString
            | StrToUpper | StrToLower | StrTrim | StrTrimStart | StrTrimEnd
            | StrNormalize => 0.0,
            StrCharAt | StrCharCodeAt | StrCodePointAt | StrAt
            | StrIndexOf | StrLastIndexOf | StrIncludes | StrStartsWith
            | StrEndsWith | StrLocaleCompare | StrMatch | StrMatchAll
            | StrSearch | StrRepeat | StrConcat | StrPadStart | StrPadEnd => 1.0,
            StrSlice | StrSubstring | StrSubstr | StrSplit | StrReplace | StrReplaceAll => 2.0,
            // 共通の基本メソッド (name/length ディスクリプタの整合性のため)
            ObjectKeys | ObjectValues | ObjectEntries | ObjectGetOwnPropertyNames
            | ObjectGetOwnPropertySymbols | ObjectFreeze | ObjectSeal
            | ObjectIsFrozen | ObjectIsSealed | ObjectGetPrototypeOf
            | ObjectIsExtensible | ObjectPreventExtensions | ArrayIndexOf
            | ArrayIncludes | ArrayJoin | ArrayPush | ArrayUnshift | ArrayAt | ArrAt
            | ArrFind | ArrFindLast | ArrFindLastIndex | ArrFindIndex | ArrLastIndexOf
            | ArrMap | ArrFilter
            | ArrForEach | ArrSlice | ArrSome | ArrEvery | ArrReduce
            | ArrReduceRight | ArrFill | ArrSort | FuncCall | FuncBind
            | ReflectGet | ReflectHas | ReflectDeleteProperty | ReflectOwnKeys
            | ReflectGetPrototypeOf | ReflectIsExtensible | ReflectPreventExtensions
            | RegExpTest | RegExpExec | SymbolKeyFor => 1.0,
            ObjectAssign | ObjectCreate | ObjectIs | ObjectSetPrototypeOf
            | ObjectGetOwnPropertyDescriptor | ObjectHasOwn | ObjectDefineProperties
            | ArrFlatMap | ArrSplice | ArrCopyWithin
            | FuncApply | ReflectSet | ReflectGetOwnPropertyDescriptor
            | ReflectSetPrototypeOf | RegExpCtor => 2.0,
            ObjectDefineProperty | ReflectDefineProperty | ReflectApply
            | ReflectConstruct => 3.0,
            MapCtor | SetCtor | WeakMapCtor | WeakSetCtor | MapClear | MapKeys
            | MapValues | MapEntries | MapSize | SetClear | SetKeys | SetValues
            | SetEntries | SetSize | WeakRefDeref | FinalizationCleanupSome
            | IterNext | IterSelf => 0.0,
            WeakRefCtor | FinalizationRegistryCtor | MapGet | MapHas | MapDelete
            | MapForEach | SetAdd | SetHas | SetDelete | SetForEach
            | WeakMapGet | WeakMapHas | WeakMapDelete | WeakSetAdd | WeakSetHas
            | WeakSetDelete | FinalizationUnregister => 1.0,
            MapSet | WeakMapSet => 2.0,
            FinalizationRegister => 3.0,
            _ => 0.0,
        }
    }

    /// メソッド位置で呼ばれたときに receiver を `this` として必要とするか。
    /// (これらは `object_builtin` 等の receiver 無し経路ではなく
    ///  `call_method` の腕で処理する)
    pub fn needs_receiver(&self) -> bool {
        matches!(self, Builtin::ErrorToString | Builtin::RegExpGetSource | Builtin::RegExpGetFlags | Builtin::RegExpFlagGetter(_) | Builtin::RegExpCompile | Builtin::SymbolToString | Builtin::SymbolValueOf | Builtin::SymbolGetDescription | Builtin::RegExpSymbolMatch | Builtin::RegExpSymbolSearch | Builtin::RegExpSymbolReplace | Builtin::RegExpSymbolSplit | Builtin::RegExpSymbolMatchAll | Builtin::SharedArrayBufferByteLength | Builtin::SharedArrayBufferSlice | Builtin::IterSelf | Builtin::ArrayBufferSlice | Builtin::ArrayBufferResize | Builtin::ArrayBufferTransfer | Builtin::ArrayBufferTransferFixed | Builtin::TypedArrayMethod(_) | Builtin::TaViewGetter(_) | Builtin::TypedArrayFrom | Builtin::TypedArrayOf | Builtin::DataViewMethod(_) | Builtin::ArrIterKeys | Builtin::ArrIterValues | Builtin::ArrIterEntries | Builtin::SharedArrayBufferGrow | Builtin::SharedArrayBufferGrowable | Builtin::SharedArrayBufferMaxByteLength | Builtin::SharedArrayBufferToStringTag | Builtin::IntlNumberFormatFormat | Builtin::IntlNumberFormatResolvedOptions | Builtin::IntlNumberFormatFormatToParts | Builtin::IntlNumberFormatGetFormat | Builtin::IntlDateTimeFormatFormat | Builtin::IntlDateTimeFormatResolvedOptions | Builtin::IntlDateTimeFormatFormatToParts | Builtin::IntlDateTimeFormatGetFormat | Builtin::IntlCollatorCompare | Builtin::IntlCollatorResolvedOptions | Builtin::IntlCollatorGetCompare | Builtin::DateMethod(_))
    }

    /// プロトタイプ上に公開され、`this` を receiver として必要とするメソッドか。
    ///
    /// このエンジンはインスタンスのプロパティアクセスで `Value::Method(b, recv)` を
    /// 返すため、通常の `obj.method()` は `needs_receiver()` に頼らず動く。しかし
    /// `Array.prototype.map.call(arr, f)` や `Reflect.apply(...)` のように
    /// プロトタイプから取り出した関数を明示的な `this` で呼ぶ場合、
    /// `Value::Builtin(b)` を `invoke_method(b, this, args)` へ送る必要がある。
    /// `needs_receiver()` の対象も包含する (Intl / RegExp / SAB の getter 等)。
    pub fn is_proto_method(&self) -> bool {
        use Builtin::*;
        matches!(
            self,
            // Object / Array / String の基本メソッド
            ObjectHasOwnProperty
                | ObjectIsPrototypeOf
                | ObjectPropertyIsEnumerable
                | ObjectToString
                | ObjectValueOf
                | ObjectToLocaleString
                | ArrayToString
                | ArrayToLocaleString
                | StringToString
                | StringValueOf
                | StringToLocaleString
                | BigIntToString
                | BigIntToLocaleString
                | BigIntValueOf
                // Number.prototype
                | NumberToString
                | NumberValueOf
                | NumberToLocaleString
                | NumberToFixed
                | NumberToExponential
                | NumberToPrecision
                // Array.prototype
                | ArrayPush
                | ArrayPop
                | ArrayShift
                | ArrayUnshift
                | ArrayJoin
                | ArrayIndexOf
                | ArrayIncludes
                | ArrayConcat
                | ArrayAt
                | ArrAt
                | ArrFlat
                | ArrFlatMap
                | ArrFind
                | ArrFindLast
                | ArrFindLastIndex
                | ArrFindIndex
                | ArrLastIndexOf
                | ArrMap
                | ArrFilter
                | ArrForEach
                | ArrSlice
                | ArrSome
                | ArrEvery
                | ArrReduce
                | ArrReduceRight
                | ArrFill
                | ArrSort
                | ArrSplice
                | ArrReverse
                | ArrCopyWithin
                | ArrIterValues
                | ArrIterKeys
                | ArrIterEntries
                | ArrIterNext
                | ArrIterReturn
                | ArrayFromAsyncStep
                | ArrayFromAsyncReject
                // String.prototype
                | StrToUpper
                | StrToLower
                | StrIndexOf
                | StrSlice
                | StrCharAt
                | StrCharCodeAt
                | StrCodePointAt
                | StrAt
                | StrConcat
                | StrSubstring
                | StrSubstr
                | StrIncludes
                | StrTrim
                | StrTrimEnd
                | StrTrimStart
                | StrLastIndexOf
                | StrNormalize
                | StrLocaleCompare
                | StrSplit
                | StrMatch
                | StrMatchAll
                | StrSearch
                | StrReplace
                | StrReplaceAll
                | StrStartsWith
                | StrEndsWith
                | StrPadStart
                | StrPadEnd
                | StrRepeat
                // RegExp / Symbol / Error / Promise
                | RegExpTest
                | RegExpExec
                | RegExpToString
                | RegExpCompile
                | RegExpGetSource
                | RegExpGetFlags
                | RegExpFlagGetter(_)
                | RegExpSymbolMatch
                | RegExpSymbolMatchAll
                | RegExpSymbolReplace
                | RegExpSymbolSearch
                | RegExpSymbolSplit
                | SymbolToString
                | SymbolValueOf
                | SymbolGetDescription
                | ErrorToString
                | PromiseThen
                | PromiseCatch
                | PromiseFinally
                // 関数 / iterator / collection
                | FuncCall
                | FuncApply
                | FuncBind
                | FuncBoundCall
                | IterNext
                | IterSelf
                | GeneratorNext
                | GeneratorReturn
                | GeneratorThrow
                | ModuleNamespaceGet
                | MapSet
                | MapGet
                | MapHas
                | MapDelete
                | MapClear
                | MapKeys
                | MapValues
                | MapEntries
                | MapForEach
                | MapSize
                | SetAdd
                | SetHas
                | SetDelete
                | SetClear
                | SetKeys
                | SetValues
                | SetEntries
                | SetForEach
                | SetSize
                // TypedArray.from / of は this をコンストラクタとして使う。
                | TypedArrayFrom
                | TypedArrayOf
                | WeakMapGet
                | WeakMapSet
                | WeakMapHas
                | WeakMapDelete
                | WeakSetAdd
                | WeakSetHas
                | WeakSetDelete
                | WeakRefDeref
                | FinalizationRegister
                | FinalizationUnregister
                | FinalizationCleanupSome
                | ProxyRevoke
                // TypedArray / DataView / ArrayBuffer (prototype から .call 可能にする)
                | ArrayBufferSlice
                | ArrayBufferResize
                | ArrayBufferTransfer
                | ArrayBufferTransferFixed
                | DataViewMethod(_)
                | TypedArrayMethod(_)
                | TaViewGetter(_)
                | TypedArrayFrom
                | TypedArrayOf
                // SharedArrayBuffer / Intl / Date (needs_receiver() 由来)
                | SharedArrayBufferByteLength
                | SharedArrayBufferSlice
                | SharedArrayBufferGrow
                | SharedArrayBufferGrowable
                | SharedArrayBufferMaxByteLength
                | SharedArrayBufferToStringTag
                | IntlNumberFormatFormat
                | IntlNumberFormatResolvedOptions
                | IntlNumberFormatFormatToParts
                | IntlNumberFormatGetFormat
                | IntlDateTimeFormatFormat
                | IntlDateTimeFormatResolvedOptions
                | IntlDateTimeFormatFormatToParts
                | IntlDateTimeFormatGetFormat
                | IntlCollatorCompare
                | IntlCollatorResolvedOptions
                | IntlCollatorGetCompare
                // Date.prototype.* は date_values side table を参照するため、
                // receiver なしの Host 呼出しへ落とすと不正な値を返してしまう。
                | DateMethod(_)
        )
    }

    /// `Builtin` が `new` 可能なコンストラクタかどうか。
    /// `Reflect.construct` の newTarget 検証などで、単なるオブジェクトではなく
    /// constructor であることを判定する。メソッドや静的関数は constructor ではない。
    pub fn is_constructor(&self) -> bool {
        use Builtin::*;
        matches!(
            self,
            RegExpCtor | SymbolCtor | ErrorCtor | NumberCtor | StringCtor | BooleanCtor | ArrayCtor | ObjectCtor | FunctionCtor | ProxyCtor | BigIntCtor | PromiseCtor | MapCtor | SetCtor | WeakMapCtor | WeakSetCtor | WeakRefCtor | FinalizationRegistryCtor | ArrayBufferCtor | DataViewCtor | SharedArrayBufferCtor | IntlNumberFormatCtor | IntlDateTimeFormatCtor | IntlCollatorCtor | DateCtor | TypedArrayCtor(_)
        )
    }

    /// `Builtin` が `new` 可能なコンストラクタかどうか。
    /// `Reflect.construct` の newTarget 検証などで、単なるオブジェクトではなく
    /// constructor であることを判定する。メソッドや静的関数は constructor ではない。
    pub fn module(&self) -> &'static str {
        match self {
            Builtin::ConsoleLog => "console",
            Builtin::ArrayPush
            | Builtin::ArrayPop
            | Builtin::ArrayShift
            | Builtin::ArrayUnshift
            | Builtin::ArrayJoin
            | Builtin::ArrayIndexOf
            | Builtin::ArrayIncludes => "array",
            Builtin::StrToUpper
            | Builtin::StrToLower
            | Builtin::StrIndexOf
            | Builtin::StrSlice
            | Builtin::StrCharAt
            | Builtin::StrCharCodeAt
            | Builtin::StrCodePointAt
            | Builtin::StrSubstring
            | Builtin::StrSubstr
            | Builtin::StrIncludes
            | Builtin::StrTrim
            | Builtin::StrTrimEnd
            | Builtin::StrLastIndexOf
            | Builtin::StrNormalize
            | Builtin::StrLocaleCompare
            | Builtin::StrSplit
            | Builtin::StrMatch
            | Builtin::StrMatchAll
            | Builtin::StrSearch
            | Builtin::StrReplace => "string",
            Builtin::FsReadFile | Builtin::FsWriteFile => "fs",
            Builtin::ProcessExit => "process",
            Builtin::GeneratorNext | Builtin::GeneratorReturn | Builtin::GeneratorThrow => "generator",
            Builtin::Eval => "eval",
            Builtin::GlobalIsFinite | Builtin::GlobalIsNaN => "global",
            Builtin::AssertCall
            | Builtin::AssertSameValue
            | Builtin::AssertStrictEqual
            | Builtin::AssertNotSameValue
            | Builtin::AssertCompareArray
            | Builtin::T262CreateRealm
            | Builtin::T262EvalScript
            | Builtin::T262DetachArrayBuffer => "assert",
            Builtin::Test262ErrorFn => "Test262Error",
            Builtin::ArrayIsArray
            | Builtin::ArrayFrom
            | Builtin::ArrayOf
            | Builtin::ArrayFromAsync
            | Builtin::ArrayFromAsyncStep
            | Builtin::ArrayFromAsyncReject => "array",
            Builtin::ObjectKeys
            | Builtin::ObjectValues
            | Builtin::ObjectEntries
            | Builtin::ObjectAssign
            | Builtin::ObjectFreeze
            | Builtin::ObjectSeal
            | Builtin::ObjectIsFrozen
            | Builtin::ObjectIsSealed
            | Builtin::ObjectGetOwnPropertyNames
            | Builtin::ObjectDefineProperty
            | Builtin::ObjectGetOwnPropertyDescriptor
            | Builtin::ObjectHasOwn
            | Builtin::ObjectCreate
            | Builtin::ObjectIs
            | Builtin::ObjectDefineProperties
            | Builtin::ObjectGetOwnPropertyDescriptors
            | Builtin::ObjectFromEntries
            | Builtin::WrapperValueOf
            | Builtin::WrapperToString => "object",
            Builtin::ErrorCtor => "error",
            Builtin::NumberCtor
            | Builtin::StringCtor
            | Builtin::BooleanCtor
            | Builtin::BigIntCtor
            | Builtin::StringRaw
            | Builtin::StringFromCharCode
            | Builtin::StringFromCodePoint
            | Builtin::BigIntAsIntN
            | Builtin::BigIntAsUintN => "global",
            Builtin::FuncCall | Builtin::FuncApply => "function",
            Builtin::FuncBind | Builtin::FuncBoundCall => "function",
            Builtin::ReflectApply | Builtin::ReflectConstruct => "Reflect",
            Builtin::ThrowTypeError => "function",
            Builtin::RegExpCtor => "RegExp",
            Builtin::RegExpCompile => "compile",
            Builtin::SymbolCtor => "Symbol",
            Builtin::SymbolToString => "toString",
            Builtin::SymbolValueOf => "valueOf",
            Builtin::SymbolGetDescription => "get description",
            Builtin::RegExpTest => "test",
            Builtin::RegExpExec => "exec",
            Builtin::RegExpToString => "toString",
    Builtin::RegExpSymbolMatch => "Symbol.match",
    Builtin::RegExpSymbolSearch => "Symbol.search",
    Builtin::RegExpSymbolReplace => "Symbol.replace",
    Builtin::RegExpSymbolSplit => "Symbol.split",
    Builtin::RegExpSymbolMatchAll => "Symbol.matchAll",
            Builtin::RegExpGetSource => "get source",
            Builtin::RegExpGetFlags => "get flags",
            Builtin::JsonParse | Builtin::JsonStringify => "json",
            Builtin::StructuredClone => "global",
            Builtin::ArrFind
            | Builtin::ArrFindLast
            | Builtin::ArrMap
            | Builtin::ArrFilter
            | Builtin::ArrForEach
            | Builtin::ArrSlice
            | Builtin::ArrSome
            | Builtin::ArrEvery
            | Builtin::ArrReduce
            | Builtin::ArrReduceRight
            | Builtin::ArrFill
            | Builtin::ArrSort
            | Builtin::ArrSplice
            | Builtin::ArrReverse
            | Builtin::ArrFindLastIndex
            | Builtin::ArrFindIndex
            | Builtin::ArrLastIndexOf
            | Builtin::ArrCopyWithin
            | Builtin::ArrIterValues
            | Builtin::ArrIterKeys
            | Builtin::ArrIterEntries
            | Builtin::ArrIterNext
            | Builtin::ArrIterReturn
            | Builtin::IterSelf => "array",
            Builtin::StrStartsWith
            | Builtin::StrEndsWith
            | Builtin::StrPadStart
            | Builtin::StrPadEnd
            | Builtin::StrRepeat
            | Builtin::StrTrimStart
            | Builtin::StrConcat => "string",
            Builtin::MapCtor
            | Builtin::MapSet
            | Builtin::MapGet
            | Builtin::MapHas
            | Builtin::MapDelete
            | Builtin::MapClear
            | Builtin::MapKeys
            | Builtin::MapValues
            | Builtin::MapEntries
            | Builtin::MapForEach => "map",
            Builtin::SetCtor
            | Builtin::SetAdd
            | Builtin::SetHas
            | Builtin::SetDelete
            | Builtin::SetClear
            | Builtin::SetKeys
            | Builtin::SetValues
            | Builtin::SetEntries
            | Builtin::SetForEach => "set",
            Builtin::IterNext | Builtin::IterSelf => "iterator",
            Builtin::WeakMapCtor
            | Builtin::WeakMapGet
            | Builtin::WeakMapSet
            | Builtin::WeakMapHas
            | Builtin::WeakMapDelete
            | Builtin::WeakSetCtor
            | Builtin::WeakSetAdd
            | Builtin::WeakSetHas
            | Builtin::WeakSetDelete => "WeakCollection",
            Builtin::WeakRefCtor | Builtin::WeakRefDeref => "WeakRef",
            Builtin::FinalizationRegistryCtor
            | Builtin::FinalizationRegister
            | Builtin::FinalizationUnregister
            | Builtin::FinalizationCleanupSome => "FinalizationRegistry",
            Builtin::ArrayBufferCtor
            | Builtin::ArrayBufferIsView
            | Builtin::ArrayBufferSlice
            | Builtin::ArrayBufferResize
            | Builtin::ArrayBufferTransfer
            | Builtin::ArrayBufferTransferFixed
            | Builtin::DataViewCtor
            | Builtin::DataViewMethod(_)
            | Builtin::TypedArrayMethod(_)
            | Builtin::TaViewGetter(_)
            | Builtin::TypedArrayFrom
            | Builtin::TypedArrayOf
            | Builtin::TypedArrayCtor(_) => "typedarray",
            Builtin::SharedArrayBufferCtor
            | Builtin::SharedArrayBufferByteLength
            | Builtin::SharedArrayBufferSlice
            | Builtin::SharedArrayBufferIsView
            | Builtin::SharedArrayBufferGrow
            | Builtin::SharedArrayBufferGrowable
            | Builtin::SharedArrayBufferMaxByteLength
            | Builtin::SharedArrayBufferToStringTag => "SharedArrayBuffer",
            Builtin::AtomicsLoad
            | Builtin::AtomicsStore
            | Builtin::AtomicsAdd
            | Builtin::AtomicsSub
            | Builtin::AtomicsAnd
            | Builtin::AtomicsOr
            | Builtin::AtomicsXor
            | Builtin::AtomicsExchange
            | Builtin::AtomicsCompareExchange
            | Builtin::AtomicsIsLockFree
            | Builtin::AtomicsWait
            | Builtin::AtomicsNotify
            | Builtin::AtomicsWaitAsync => "Atomics",
            Builtin::IntlNumberFormatCtor
            | Builtin::IntlNumberFormatFormat
            | Builtin::IntlNumberFormatResolvedOptions
            | Builtin::IntlNumberFormatFormatToParts
            | Builtin::IntlNumberFormatGetFormat
            | Builtin::IntlDateTimeFormatCtor
            | Builtin::IntlDateTimeFormatFormat
            | Builtin::IntlDateTimeFormatResolvedOptions
            | Builtin::IntlDateTimeFormatFormatToParts
            | Builtin::IntlDateTimeFormatGetFormat
            | Builtin::IntlCollatorCtor
            | Builtin::IntlCollatorCompare
            | Builtin::IntlCollatorResolvedOptions
            | Builtin::IntlCollatorGetCompare
            | Builtin::IntlSupportedLocalesOf => "intl",
            Builtin::DateCtor
            | Builtin::DateNow
            | Builtin::DateParse
            | Builtin::DateUTC
            | Builtin::DateMethod(_) => "Date",
            _ => "math",
        }
    }

    pub fn operation(&self) -> &'static str {
        match self {
            Builtin::ConsoleLog => "log",
            Builtin::ArrayPush => "push",
            Builtin::ArrayPop => "pop",
            Builtin::ArrayShift => "shift",
            Builtin::ArrayUnshift => "unshift",
            Builtin::ArrayJoin => "join",
            Builtin::ArrayIndexOf => "indexOf",
            Builtin::ArrayIncludes => "includes",
            Builtin::StrToUpper => "toUpperCase",
            Builtin::StrToLower => "toLowerCase",
            Builtin::StrIndexOf => "indexOf",
            Builtin::StrSlice => "slice",
            Builtin::StrCharAt => "charAt",
            Builtin::StrCharCodeAt => "charCodeAt",
            Builtin::StrCodePointAt => "codePointAt",
            Builtin::StrSubstring => "substring",
            Builtin::StrSubstr => "substr",
            Builtin::StrIncludes => "includes",
            Builtin::StrTrim => "trim",
            Builtin::StrTrimEnd => "trimEnd",
            Builtin::StrLastIndexOf => "lastIndexOf",
            Builtin::StrNormalize => "normalize",
            Builtin::StrLocaleCompare => "localeCompare",
            Builtin::StrSplit => "split",
            Builtin::StrMatch => "match",
            Builtin::StrMatchAll => "matchAll",
            Builtin::StrSearch => "search",
            Builtin::StrReplace => "replace",
    Builtin::StrReplaceAll => "replaceAll",
    Builtin::StringRaw => "raw",
    Builtin::StringFromCharCode => "fromCharCode",
    Builtin::StringFromCodePoint => "fromCodePoint",
    Builtin::StrConcat => "concat",
    Builtin::ArrAt => "at",
    Builtin::ArrFlat => "flat",
    Builtin::ArrFlatMap => "flatMap",
    Builtin::SymbolFor => "for",
    Builtin::SymbolKeyFor => "keyFor",
            Builtin::StrReplace => "replace",
            Builtin::FsReadFile => "readFile",
            Builtin::FsWriteFile => "writeFile",
            Builtin::ProcessExit => "exit",
            Builtin::GeneratorNext => "next",
            Builtin::GeneratorReturn => "return",
            Builtin::GeneratorThrow => "throw",
            Builtin::Eval => "eval",
            Builtin::GlobalIsFinite => "isFinite",
            Builtin::GlobalIsNaN => "isNaN",
            Builtin::AssertCall => "__call",
            Builtin::AssertSameValue => "sameValue",
            Builtin::AssertStrictEqual => "strictEqual",
            Builtin::AssertNotSameValue => "notSameValue",
            Builtin::AssertCompareArray => "compareArray",
            Builtin::Test262ErrorFn => "Test262Error",
            Builtin::T262CreateRealm => "createRealm",
            Builtin::T262EvalScript => "evalScript",
            Builtin::T262DetachArrayBuffer => "detachArrayBuffer",
            Builtin::ArrayIsArray => "isArray",
            Builtin::ArrayFrom => "from",
            Builtin::ArrayOf => "of",
            Builtin::ArrayFromAsync => "fromAsync",
            Builtin::ArrayFromAsyncStep => "fromAsyncStep",
            Builtin::ArrayFromAsyncReject => "fromAsyncReject",
            Builtin::ObjectKeys => "keys",
            Builtin::ObjectValues => "values",
            Builtin::ObjectEntries => "entries",
            Builtin::ObjectAssign => "assign",
            Builtin::ObjectFreeze => "freeze",
            Builtin::ObjectSeal => "seal",
            Builtin::ObjectIsFrozen => "isFrozen",
            Builtin::ObjectIsSealed => "isSealed",
            Builtin::ObjectGetOwnPropertyNames => "getOwnPropertyNames",
            Builtin::ObjectDefineProperty => "defineProperty",
            Builtin::ObjectGetOwnPropertyDescriptor => "getOwnPropertyDescriptor",
            Builtin::ObjectGetOwnPropertyDescriptors => "getOwnPropertyDescriptors",
            Builtin::ObjectGetOwnPropertySymbols => "getOwnPropertySymbols",
            Builtin::ObjectFromEntries => "fromEntries",
            Builtin::WrapperValueOf => "valueOf",
            Builtin::WrapperToString => "toString",
    Builtin::ReflectGet => "get",
    Builtin::ReflectSet => "set",
    Builtin::ReflectDeleteProperty => "deleteProperty",
    Builtin::ReflectHas => "has",
    Builtin::ReflectOwnKeys => "ownKeys",
    Builtin::ReflectDefineProperty => "defineProperty",
    Builtin::ReflectGetOwnPropertyDescriptor => "getOwnPropertyDescriptor",
            Builtin::ObjectGetPrototypeOf => "getPrototypeOf",
            Builtin::ReflectGetPrototypeOf => "getPrototypeOf",
            Builtin::ObjectSetPrototypeOf => "setPrototypeOf",
            Builtin::ReflectSetPrototypeOf => "setPrototypeOf",
            Builtin::ObjectIsExtensible => "isExtensible",
            Builtin::ReflectIsExtensible => "isExtensible",
            Builtin::ObjectPreventExtensions => "preventExtensions",
            Builtin::ReflectPreventExtensions => "preventExtensions",
    Builtin::ReflectApply => "apply",
    Builtin::ReflectConstruct => "construct",
    Builtin::FuncBind => "bind",
    Builtin::FuncBoundCall => "__boundCall",
            Builtin::MathAbs => "abs",
            Builtin::MathFloor => "floor",
            Builtin::MathCeil => "ceil",
            Builtin::MathRound => "round",
            Builtin::MathSqrt => "sqrt",
            Builtin::MathMin => "min",
            Builtin::MathMax => "max",
            Builtin::MathPow => "pow",
            Builtin::MathAcos => "acos",
            Builtin::MathAcosh => "acosh",
            Builtin::MathAsin => "asin",
            Builtin::MathAsinh => "asinh",
            Builtin::MathAtan => "atan",
            Builtin::MathAtanh => "atanh",
            Builtin::MathAtan2 => "atan2",
            Builtin::MathCbrt => "cbrt",
            Builtin::MathClz32 => "clz32",
            Builtin::MathCos => "cos",
            Builtin::MathCosh => "cosh",
            Builtin::MathExp => "exp",
            Builtin::MathExpm1 => "expm1",
            Builtin::MathFround => "fround",
            Builtin::MathHypot => "hypot",
            Builtin::MathImul => "imul",
            Builtin::MathLog => "log",
            Builtin::MathLog1p => "log1p",
            Builtin::MathLog2 => "log2",
            Builtin::MathLog10 => "log10",
            Builtin::MathRandom => "random",
            Builtin::MathSign => "sign",
            Builtin::MathSin => "sin",
            Builtin::MathSinh => "sinh",
            Builtin::MathTan => "tan",
            Builtin::MathTanh => "tanh",
            Builtin::MathTrunc => "trunc",
            Builtin::NumberIsFinite => "isFinite",
            Builtin::NumberIsInteger => "isInteger",
            Builtin::NumberIsNaN => "isNaN",
            Builtin::NumberIsSafeInteger => "isSafeInteger",
            Builtin::NumberParseFloat => "parseFloat",
            Builtin::NumberParseInt => "parseInt",
            Builtin::NumberToString => "toString",
            Builtin::NumberValueOf => "valueOf",
            Builtin::NumberToLocaleString => "toLocaleString",
            Builtin::NumberToFixed => "toFixed",
            Builtin::NumberToExponential => "toExponential",
            Builtin::NumberToPrecision => "toPrecision",
            Builtin::ErrorCtor => "Error",
            Builtin::NumberCtor => "Number",
            Builtin::StringCtor => "String",
            Builtin::BooleanCtor => "Boolean",
            Builtin::BigIntCtor => "BigInt",
            Builtin::BigIntAsIntN => "asIntN",
            Builtin::BigIntAsUintN => "asUintN",
            Builtin::BigIntToString | Builtin::BigIntToLocaleString => "toString",
            Builtin::BigIntValueOf => "valueOf",
            Builtin::FuncCall => "call",
            Builtin::FuncApply => "apply",
            Builtin::ArrayCtor => "Array",
            Builtin::ObjectCtor => "Object",
            Builtin::ObjectCreate => "create",
            Builtin::ArrayConcat => "concat",
            Builtin::ArrayAt => "at",
            Builtin::StrAt => "at",
            Builtin::MapCtor => "Map",
            Builtin::MapSet => "set",
            Builtin::MapGet => "get",
            Builtin::MapHas => "has",
            Builtin::MapDelete => "delete",
            Builtin::MapClear => "clear",
            Builtin::MapKeys => "keys",
            Builtin::MapValues => "values",
            Builtin::MapEntries => "entries",
            Builtin::MapForEach => "forEach",
            Builtin::MapSize => "get size",
            Builtin::SetCtor => "Set",
            Builtin::SetAdd => "add",
            Builtin::SetHas => "has",
            Builtin::SetDelete => "delete",
            Builtin::SetClear => "clear",
            Builtin::SetKeys => "keys",
            Builtin::SetValues => "values",
            Builtin::SetEntries => "entries",
            Builtin::SetForEach => "forEach",
            Builtin::SetSize => "get size",
            Builtin::IterNext => "next",
            Builtin::IterSelf => "Symbol.iterator",
            Builtin::ObjectHasOwn => "hasOwn",
            Builtin::ErrorToString => "toString",
            Builtin::ProxyCtor => "Proxy",
            Builtin::ProxyRevocable => "revocable",
            Builtin::ProxyRevoke => "revoke",
            Builtin::ThrowTypeError => "ThrowTypeError",
            Builtin::RegExpTest => "test",
            Builtin::RegExpExec => "exec",
            Builtin::RegExpToString => "toString",
    Builtin::RegExpSymbolMatch => "Symbol.match",
    Builtin::RegExpSymbolSearch => "Symbol.search",
    Builtin::RegExpSymbolReplace => "Symbol.replace",
    Builtin::RegExpSymbolSplit => "Symbol.split",
    Builtin::RegExpSymbolMatchAll => "Symbol.matchAll",
            Builtin::RegExpGetSource => "get source",
            Builtin::RegExpGetFlags => "get flags",
            Builtin::RegExpCtor => "RegExp",
            Builtin::SymbolCtor => "Symbol",
            Builtin::SymbolToString => "toString",
            Builtin::SymbolValueOf => "valueOf",
            Builtin::SymbolGetDescription => "get description",
            Builtin::ModuleNamespaceGet => "get",
            // WeakMap / WeakSet はすべて Rust 側で完結する (Host へ渡さない)。
            Builtin::WeakMapCtor => "WeakMap",
            Builtin::WeakMapGet => "get",
            Builtin::WeakMapSet => "set",
            Builtin::WeakMapHas => "has",
            Builtin::WeakMapDelete => "delete",
            Builtin::WeakSetCtor => "WeakSet",
            Builtin::WeakSetAdd => "add",
            Builtin::WeakSetHas => "has",
            Builtin::WeakSetDelete => "delete",
            Builtin::WeakRefCtor => "WeakRef",
            Builtin::WeakRefDeref => "deref",
            Builtin::FinalizationRegistryCtor => "FinalizationRegistry",
            Builtin::FinalizationRegister => "register",
            Builtin::FinalizationUnregister => "unregister",
            Builtin::FinalizationCleanupSome => "cleanupSome",
            Builtin::ArrayBufferCtor => "ArrayBuffer",
            Builtin::ArrayBufferIsView => "isView",
            Builtin::ArrayBufferSlice => "slice",
            Builtin::ArrayBufferResize => "resize",
            Builtin::ArrayBufferTransfer => "transfer",
            Builtin::ArrayBufferTransferFixed => "transferToFixedLength",
            Builtin::DataViewCtor => "DataView",
            Builtin::DataViewMethod(_) | Builtin::TypedArrayMethod(_) => "method",
            Builtin::TaViewGetter(_) => "get field",
            Builtin::TypedArrayFrom => "from",
            Builtin::TypedArrayOf => "of",
            Builtin::TypedArrayCtor(_) => "TypedArray",
            // Promise 系は Rust 側で完結するため Host の operation 名は使わない。
            Builtin::SharedArrayBufferCtor => "SharedArrayBuffer",
            Builtin::SharedArrayBufferByteLength => "get byteLength",
            Builtin::SharedArrayBufferSlice => "slice",
            Builtin::SharedArrayBufferIsView => "isView",
            Builtin::SharedArrayBufferGrow => "grow",
            Builtin::SharedArrayBufferGrowable => "get growable",
            Builtin::SharedArrayBufferMaxByteLength => "get maxByteLength",
            Builtin::SharedArrayBufferToStringTag => "get [Symbol.toStringTag]",
            Builtin::AtomicsLoad => "load",
            Builtin::AtomicsStore => "store",
            Builtin::AtomicsAdd => "add",
            Builtin::AtomicsSub => "sub",
            Builtin::AtomicsAnd => "and",
            Builtin::AtomicsOr => "or",
            Builtin::AtomicsXor => "xor",
            Builtin::AtomicsExchange => "exchange",
            Builtin::AtomicsCompareExchange => "compareExchange",
            Builtin::AtomicsIsLockFree => "isLockFree",
            Builtin::AtomicsWait => "wait",
            Builtin::AtomicsNotify => "notify",
            Builtin::AtomicsWaitAsync => "waitAsync",
            Builtin::IntlNumberFormatCtor => "NumberFormat",
            Builtin::IntlNumberFormatFormat | Builtin::IntlDateTimeFormatFormat => "format",
            Builtin::IntlNumberFormatResolvedOptions
            | Builtin::IntlDateTimeFormatResolvedOptions
            | Builtin::IntlCollatorResolvedOptions => "resolvedOptions",
            Builtin::IntlNumberFormatFormatToParts | Builtin::IntlDateTimeFormatFormatToParts => "formatToParts",
            Builtin::IntlNumberFormatGetFormat | Builtin::IntlDateTimeFormatGetFormat => "get format",
            Builtin::IntlDateTimeFormatCtor => "DateTimeFormat",
            Builtin::IntlCollatorCtor => "Collator",
            Builtin::IntlCollatorCompare => "compare",
            Builtin::IntlCollatorGetCompare => "get compare",
            Builtin::IntlSupportedLocalesOf => "supportedLocalesOf",
            Builtin::PromiseThen => "then",
            Builtin::PromiseCatch => "catch",
            Builtin::PromiseFinally => "finally",
            Builtin::ObjectHasOwnProperty => "hasOwnProperty",
            Builtin::ObjectIsPrototypeOf => "isPrototypeOf",
            Builtin::ObjectPropertyIsEnumerable => "propertyIsEnumerable",
            Builtin::ObjectToString => "toString",
            Builtin::ObjectValueOf => "valueOf",
            Builtin::ObjectToLocaleString => "toLocaleString",
            Builtin::ArrayToString => "toString",
            Builtin::ArrayToLocaleString => "toLocaleString",
            Builtin::StringToString => "toString",
            Builtin::StringValueOf => "valueOf",
            Builtin::StringToLocaleString => "toLocaleString",
            Builtin::DateCtor => "Date",
            Builtin::DateNow => "now",
            Builtin::DateParse => "parse",
            Builtin::DateUTC => "UTC",
            Builtin::DateMethod(code) => Self::date_method_name(*code),
            Builtin::JsonParse => "parse",
            Builtin::JsonStringify => "stringify",
            Builtin::StructuredClone => "structuredClone",
            Builtin::ArrFind => "find",
            Builtin::ArrFindLast => "findLast",
            Builtin::ArrMap => "map",
            Builtin::ArrFilter => "filter",
            Builtin::ArrForEach => "forEach",
            Builtin::ArrSlice => "slice",
            Builtin::ArrSome => "some",
            Builtin::ArrEvery => "every",
            Builtin::ArrReduce => "reduce",
            Builtin::ArrReduceRight => "reduceRight",
            Builtin::ArrFill => "fill",
            Builtin::ArrSort => "sort",
            Builtin::ArrSplice => "splice",
            Builtin::ArrReverse => "reverse",
            Builtin::ArrFindLastIndex => "findLastIndex",
            Builtin::ArrFindIndex => "findIndex",
            Builtin::ArrLastIndexOf => "lastIndexOf",
            Builtin::ArrCopyWithin => "copyWithin",
            Builtin::ArrIterValues => "values",
            Builtin::ArrIterKeys => "keys",
            Builtin::ArrIterEntries => "entries",
            Builtin::ArrIterNext => "next",
            Builtin::ArrIterReturn => "return",
            Builtin::IterSelf => "Symbol.iterator",
            Builtin::StrStartsWith => "startsWith",
            Builtin::StrEndsWith => "endsWith",
            Builtin::StrPadStart => "padStart",
            Builtin::StrPadEnd => "padEnd",
            Builtin::StrRepeat => "repeat",
            Builtin::StrTrimStart => "trimStart",
            Builtin::StrTrimEnd => "trimEnd",
            Builtin::StrLastIndexOf => "lastIndexOf",
            Builtin::StrNormalize => "normalize",
            Builtin::StrLocaleCompare => "localeCompare",
            // Promise ファミリ等、個別名を持たない組込みの既定。
            _ => "Promise",
        }
    }

    fn date_method_name(code: u8) -> &'static str {
        match code {
            0 => "getTime",
            1 => "getFullYear",
            2 => "getMonth",
            3 => "getDate",
            4 => "getDay",
            5 => "getHours",
            6 => "getMinutes",
            7 => "getSeconds",
            8 => "getMilliseconds",
            9 => "getTimezoneOffset",
            10 => "getUTCFullYear",
            11 => "getUTCMonth",
            12 => "getUTCDate",
            13 => "getUTCDay",
            14 => "getUTCHours",
            15 => "getUTCMinutes",
            16 => "getUTCSeconds",
            17 => "getUTCMilliseconds",
            18 => "setTime",
            19 => "setFullYear",
            20 => "setMonth",
            21 => "setDate",
            22 => "setHours",
            23 => "setMinutes",
            24 => "setSeconds",
            25 => "setMilliseconds",
            26 => "setUTCFullYear",
            27 => "setUTCMonth",
            28 => "setUTCDate",
            29 => "setUTCHours",
            30 => "setUTCMinutes",
            31 => "setUTCSeconds",
            32 => "setUTCMilliseconds",
            33 => "toISOString",
            34 => "toString",
            35 => "toUTCString",
            36 => "toDateString",
            37 => "toTimeString",
            38 => "toLocaleString",
            39 => "toLocaleDateString",
            40 => "toLocaleTimeString",
            41 => "toJSON",
            42 => "valueOf",
            _ => "Date method",
        }
    }

    fn date_method_length(code: u8) -> f64 {
        match code {
            18 => 1.0, // setTime
            19 | 26 => 3.0, // setFullYear, setUTCFullYear
            20 | 27 => 2.0, // setMonth, setUTCMonth
            21 | 28 => 1.0, // setDate, setUTCDate
            22 | 29 => 4.0, // setHours, setUTCHours
            23 | 30 => 3.0, // setMinutes, setUTCMinutes
            24 | 31 => 2.0, // setSeconds, setUTCSeconds
            25 | 32 => 1.0, // setMilliseconds, setUTCMilliseconds
            41 => 1.0, // toJSON
            _ => 0.0,
        }
    }

    /// 観測される `Function.name`。組込みは operation 名を基本とし、
    /// Function ファミリのみ仕様名を明示する。
    pub fn function_name(&self) -> &'static str {
        match self {
            Builtin::FunctionCtor => "Function",
            Builtin::FunctionPrototypeCall => "",
            Builtin::FunctionProtoCall => "call",
            Builtin::FunctionProtoApply => "apply",
            Builtin::FunctionProtoBind => "bind",
            // Promise static methods are real built-in functions with their own
            // names. Without explicit mappings `operation()`'s catch-all returns
            // "Promise" for every member, which breaks their `name` descriptors.
            Builtin::PromiseResolve => "resolve",
            Builtin::PromiseReject => "reject",
            Builtin::PromiseAll => "all",
            Builtin::PromiseRace => "race",
            Builtin::PromiseAllSettled => "allSettled",
            Builtin::PromiseAny => "any",
            _ => self.operation(),
        }
    }

    /// 観測される `Function.length` (ES2022)。主要 builtin を明示し、
    /// 未列挙のものは 0 とする (段階的な foundation)。
    pub fn function_length(&self) -> f64 {
        if let Builtin::DateMethod(code) = self {
            return Self::date_method_length(*code);
        }
        // 1: 主要な 1 引数 builtin。
        if matches!(
            self,
            Builtin::Eval
                | Builtin::FunctionCtor
                | Builtin::FunctionProtoCall
                | Builtin::FunctionProtoBind
                | Builtin::FuncCall
                | Builtin::FuncBind
                | Builtin::ArrayIsArray
                | Builtin::ObjectKeys
                | Builtin::ObjectValues
                | Builtin::ObjectEntries
                | Builtin::ObjectFreeze
                | Builtin::ObjectSeal
                | Builtin::ObjectIsFrozen
                | Builtin::ObjectIsSealed
                | Builtin::ObjectGetOwnPropertyNames
                | Builtin::ObjectGetOwnPropertySymbols
                | Builtin::ObjectGetPrototypeOf
                | Builtin::ReflectGetPrototypeOf
                | Builtin::ReflectOwnKeys
                | Builtin::ReflectIsExtensible
                | Builtin::ReflectPreventExtensions
                | Builtin::ArrayCtor
                | Builtin::ObjectCtor
                | Builtin::StringCtor
                | Builtin::NumberCtor
                | Builtin::BooleanCtor
                | Builtin::BigIntCtor
                | Builtin::DateCtor
                | Builtin::PromiseCtor
                | Builtin::PromiseResolve
                | Builtin::PromiseReject
                | Builtin::PromiseAll
                | Builtin::PromiseRace
                | Builtin::PromiseAllSettled
                | Builtin::PromiseAny
                | Builtin::PromiseCatch
                | Builtin::PromiseFinally
                | Builtin::ArrayBufferCtor
                | Builtin::DataViewCtor
                | Builtin::SharedArrayBufferCtor
                | Builtin::WeakRefCtor
                | Builtin::FinalizationRegistryCtor
                | Builtin::StringRaw
                | Builtin::StringFromCharCode
                | Builtin::StringFromCodePoint
                | Builtin::TypedArrayFrom
                | Builtin::SymbolFor
                | Builtin::SymbolKeyFor
                | Builtin::JsonParse
                | Builtin::StructuredClone
                | Builtin::ErrorCtor
                | Builtin::StrCharAt
                | Builtin::StrCharCodeAt
                | Builtin::StrCodePointAt
                | Builtin::StrToUpper
                | Builtin::StrToLower
                | Builtin::StrTrim
                | Builtin::StrTrimStart
                | Builtin::StrTrimEnd
                | Builtin::StrRepeat
                | Builtin::ArrayFrom
                | Builtin::ArrayOf
                | Builtin::DateParse
                | Builtin::StrStartsWith
                | Builtin::StrEndsWith
                | Builtin::StrIncludes
                | Builtin::StrIndexOf
                | Builtin::StrLastIndexOf
                | Builtin::StrNormalize
                | Builtin::StrLocaleCompare
                | Builtin::StrAt
                | Builtin::StrPadStart
                | Builtin::StrPadEnd
                | Builtin::ArrayPush
                | Builtin::ArrayUnshift
                | Builtin::ArrayJoin
                | Builtin::ArrayIndexOf
                | Builtin::ArrayIncludes
                | Builtin::ArrayAt
                | Builtin::ArrMap
                | Builtin::ArrFilter
                | Builtin::ArrForEach
                | Builtin::ArrFind
                | Builtin::ArrFindLast
                | Builtin::ArrFindLastIndex
                | Builtin::ArrFindIndex
                | Builtin::ArrLastIndexOf
                | Builtin::ArrReduce
                | Builtin::ArrReduceRight
                | Builtin::ArrSome
                | Builtin::ArrEvery
                | Builtin::ArrFill
                | Builtin::ArrSort
                | Builtin::ArrFlat
                | Builtin::ArrFlatMap
                | Builtin::RegExpTest
                | Builtin::RegExpExec
                | Builtin::MapHas
                | Builtin::MapGet
                | Builtin::SetHas
                | Builtin::SetAdd
                | Builtin::AtomicsIsLockFree
        ) {
            return 1.0;
        }
        // 2: 主要な 2 引数 builtin。
        if matches!(
            self,
            Builtin::FunctionProtoApply
                | Builtin::FuncApply
                | Builtin::MapSet
                | Builtin::WeakMapSet
                | Builtin::ObjectAssign
                | Builtin::ObjectCreate
                | Builtin::ObjectDefineProperties
                | Builtin::ObjectGetOwnPropertyDescriptor
                | Builtin::ObjectSetPrototypeOf
                | Builtin::ReflectGet
                | Builtin::ReflectHas
                | Builtin::ReflectDeleteProperty
                | Builtin::ReflectGetOwnPropertyDescriptor
                | Builtin::ReflectSetPrototypeOf
                | Builtin::ReflectConstruct
                | Builtin::MathMin
                | Builtin::MathMax
                | Builtin::MathPow
                | Builtin::BigIntAsIntN
                | Builtin::BigIntAsUintN
                | Builtin::ArrSlice
                | Builtin::ArrSplice
                | Builtin::ArrCopyWithin
                | Builtin::StrSlice
                | Builtin::StrSubstring
                | Builtin::StrSubstr
                | Builtin::StrSplit
                | Builtin::StrReplace
                | Builtin::StrReplaceAll
                | Builtin::RegExpCtor
                | Builtin::RegExpCompile
                | Builtin::PromiseThen
                | Builtin::ProxyCtor
                | Builtin::AtomicsLoad
        ) {
            return 2.0;
        }
        // 3: 主要な 3 引数 builtin。
        if matches!(
            self,
            Builtin::ReflectApply
                | Builtin::ReflectSet
                | Builtin::ReflectDefineProperty
                | Builtin::ObjectDefineProperty
                | Builtin::JsonStringify
                | Builtin::AtomicsStore
                | Builtin::AtomicsAdd
                | Builtin::AtomicsSub
                | Builtin::AtomicsAnd
                | Builtin::AtomicsOr
                | Builtin::AtomicsXor
                | Builtin::AtomicsExchange
                | Builtin::AtomicsNotify
        ) {
            return 3.0;
        }
        if matches!(
            self,
            Builtin::AtomicsCompareExchange
                | Builtin::AtomicsWait
                | Builtin::AtomicsWaitAsync
        ) {
            return 4.0;
        }
        if matches!(self, Builtin::DateUTC) {
            return 7.0;
        }
        0.0
    }
}

/// JS の配列/オブジェクト添字のキー表現 (整数はそのまま、それ以外は文字列)。
pub fn number_to_index_key(n: f64) -> String {
    if n.fract() == 0.0 && n.is_finite() {
        format!("{}", n as i64)
    } else {
        number_to_js_string(n)
    }
}

/// JS の Number::toString (ES 仕様の桁数しきい値に従う)。
/// 10^-6 未満または 10^21 以上は指数表記 (`e+21` / `e-7`) を使う。
pub fn number_to_js_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if n == 0.0 {
        return "0".into(); // -0 も "0"
    }
    let abs = n.abs();
    if abs.fract() == 0.0 && abs < 1e21 {
        return format!("{}", n);
    }
    if abs >= 1e21 || abs < 1e-6 {
        let s = format!("{:e}", n);
        if let Some((mant, exp)) = s.split_once('e') {
            let e: i32 = exp.parse().unwrap_or(0);
            return format!("{}e{}{}", mant, if e >= 0 { "+" } else { "-" }, e.abs());
        }
        return s;
    }
    format!("{}", n)
}

/// ユーザー関数。クロージャは生成時のスコープ連鎖 (innermost → globals) を保持する。
#[derive(Debug)]
pub struct FuncData {
    pub name: String,
    pub params: Vec<String>,
    pub code: Rc<Vec<Op>>,
    pub env: Vec<Env>,
    /// `function*` か。真の場合は呼出で generator オブジェクトを返す。
    pub is_generator: bool,
    /// `async function` か。真の場合は呼出で Promise を返す。
    /// 本体は generator と同じ中断機構 (Op::Await / Op::LoadSent) で動く。
    pub is_async: bool,
    /// arrow function か。真の場合は lexical `this` / `arguments` / `super` を持つ。
    pub is_arrow: bool,
    /// arrow function の lexical `new.target` (MakeFunction 時に捕捉)。
    pub new_target: Option<Value>,
    /// arrow / 非 arrow 共通の [[HomeObject]] (MakeFunction 時に外側フレームから捕捉)。
    /// 非 arrow のメソッド以外では通常 None。
    pub home_object: Option<Value>,
    pub is_strict: bool,
}

/// アクセサプロパティ (getter/setter)。
#[derive(Clone)]
pub struct Accessor {
    pub get: Option<Value>,
    pub set: Option<Value>,
    pub enumerable: bool,
    pub configurable: bool,
}

/// データプロパティのディスクリプタフラグ。
/// 明示的に指定されないプロパティは DEFAULT (すべて true) として扱う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataFlags {
    pub writable: bool,
    pub enumerable: bool,
    pub configurable: bool,
}

impl DataFlags {
    pub const DEFAULT: Self = Self {
        writable: true,
        enumerable: true,
        configurable: true,
    };

    /// 組み込み own data property が宣言するフラグを DataFlags へ変換する。
    /// ディスクリプタの既定値/判定を VM 側の単一経路に集約するため、
    /// フラグが明示記録されていない場合の既定値としても使う。
    pub const fn from_builtin(writable: bool, enumerable: bool, configurable: bool) -> Self {
        Self {
            writable,
            enumerable,
            configurable,
        }
    }
}

#[derive(Clone, Debug)]
pub enum ObjKey {
    Str(String),
    Sym(u32),
}

enum Cell {
    /// JS 文字列は UTF-16 コードユニット列で保持する (孤立サロゲートを保持するため)。
    Str(JsString),
    Obj {
        fields: BTreeMap<String, Value>,
        accessors: BTreeMap<String, Accessor>,
        symbol_fields: BTreeMap<u32, Value>,
        symbol_accessors: BTreeMap<u32, Accessor>,
        order: Vec<ObjKey>,
    },
    Arr(Vec<Value>),
    Func(Rc<FuncData>),
    Proxy {
        target: Value,
        handler: Value,
        /// Proxy.revocable の revoke() で true になる。
        revoked: bool,
    },
}

struct GcCell {
    marked: bool,
    val: Cell,
}

#[derive(Clone, Debug)]
pub struct SymbolData {
    pub description: Option<String>,
    pub is_well_known: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PropertyKey {
    String(String),
    Symbol(u32),
}

/// Walk an Environment chain, marking all Initialized binding values.
pub fn mark_env(heap: &mut Heap, env: &Env) {
    let mut cur = Some(env.clone());
    while let Some(e) = cur {
        let vals: Vec<Value> = e
            .borrow()
            .bindings
            .values()
            .filter_map(|b| match &b.state {
                BindingState::Initialized(v) => Some(v.clone()),
                _ => None,
            })
            .collect();
        for v in vals {
            heap.mark_value(&v);
        }
        cur = e.borrow().parent.clone();
    }
}

pub struct Heap {
    cells: Vec<Option<GcCell>>,
    /// 解放済みセルの LIFO スタック。sweep は降順で積むため pop は従来の
    /// 「最も小さい空き idx」を再利用する順序を保つ。
    free_indices: Vec<u32>,
    /// アロケーション回数 (GC自動トリガーの判定に使う)。
    alloc_count: usize,
    /// GC 自動トリガーのしきい値。低メモリ設定 / ストレステストでは小さくする。
    gc_threshold: usize,
    pending_env_marks: Vec<crate::vm::Env>,
}

impl Heap {
    pub fn new() -> Self {
        Self {
            cells: Vec::new(),
            free_indices: Vec::new(),
            alloc_count: 0,
            gc_threshold: 128,
            pending_env_marks: Vec::new(),
        }
    }

    /// 低メモリ設定: アロケーションが `threshold` 回に達するたびに GC を走らせる。
    /// ストレス / ファズテストで GC を高頻度に発生させるために使う (最小 1)。
    pub fn set_gc_threshold(&mut self, threshold: usize) {
        self.gc_threshold = threshold.max(1);
    }

    /// 現在の GC しきい値。
    pub fn gc_threshold(&self) -> usize {
        self.gc_threshold
    }

    /// アロケーション回数のしきい値 (超えたらGCの合図)。
    pub fn should_collect(&self) -> bool {
        self.alloc_count >= self.gc_threshold
    }

    pub fn reset_alloc_count(&mut self) {
        self.alloc_count = 0;
    }

    /// Host ABI 境界から受け取った UTF-8 文字列を確保する。
    pub fn alloc_str(&mut self, s: &str) -> Value {
        self.alloc(Cell::Str(JsString::from_str(s)))
    }

    /// UTF-16 コードユニット列から文字列を確保する。
    /// 孤立サロゲートを含むコードユニットをそのまま保持できる。
    pub fn alloc_str_units(&mut self, units: &[u16]) -> Value {
        self.alloc(Cell::Str(JsString::from_slice(units)))
    }

    /// 組み立て済みの [`JsString`] を確保する。
    pub fn alloc_jsstring(&mut self, s: JsString) -> Value {
        self.alloc(Cell::Str(s))
    }

    pub fn alloc_obj(&mut self, fields: BTreeMap<String, Value>) -> Value {
        self.alloc(Cell::Obj {
            fields,
            accessors: BTreeMap::new(),
            order: Vec::new(),
            symbol_fields: BTreeMap::new(),
            symbol_accessors: BTreeMap::new(),
        })
    }

    pub fn alloc_arr(&mut self, items: Vec<Value>) -> Value {
        self.alloc(Cell::Arr(items))
    }

    /// Proxy を確保する。target / handler の実体は cell 内に保持する。
    pub fn alloc_proxy(&mut self, target: Value, handler: Value) -> Value {
        self.alloc(Cell::Proxy { target, handler, revoked: false })
    }

    /// Proxy の (target, handler) を取得する。
    pub fn get_proxy(&self, v: &Value) -> Option<(Value, Value)> {
        let i = match v {
            Value::Proxy(i) => *i,
            _ => return None,
        };
        match &self.cells[i as usize] {
            Some(GcCell { val: Cell::Proxy { target, handler, .. }, .. }) => {
                Some((target.clone(), handler.clone()))
            }
            _ => None,
        }
    }

    /// revoke() 済みなら true。
    pub fn is_proxy_revoked(&self, v: &Value) -> bool {
        let i = match v {
            Value::Proxy(i) => *i,
            _ => return false,
        };
        matches!(
            &self.cells[i as usize],
            Some(GcCell { val: Cell::Proxy { revoked: true, .. }, .. })
        )
    }

    /// Proxy を revoked にする (2回目以降は何もしない)。
    pub fn revoke_proxy(&mut self, v: &Value) {
        let i = match v {
            Value::Proxy(i) => *i,
            _ => return,
        };
        if let Some(Some(GcCell { val: Cell::Proxy { revoked, .. }, .. })) =
            self.cells.get_mut(i as usize)
        {
            *revoked = true;
        }
    }

    /// 配列の内容を取り出す可変参照 (pop などの破壊的更新用)。
    pub fn cell_mut_arr(&mut self, idx: u32) -> Option<&mut Vec<Value>> {
        match &mut self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Arr(items),
                ..
            }) => Some(items),
            _ => None,
        }
    }

    /// オブジェクトのフィールドを破壊的に更新するための可変参照を取り出す。
    pub fn cell_mut_obj(&mut self, idx: u32) -> Option<&mut BTreeMap<String, Value>> {
        match &mut self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Obj { fields, .. }, ..
            }) => Some(fields),
            _ => None,
        }
    }

pub fn cell_mut_symbol_fields(&mut self, idx: u32) -> Option<&mut BTreeMap<u32, Value>> {
        match &mut self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Obj { symbol_fields, .. }, ..
            }) => Some(symbol_fields),
            _ => None,
        }
    }

    pub fn cell_order(&self, idx: u32) -> Option<&Vec<ObjKey>> {
        match &self.cells[idx as usize] {
            Some(GcCell { val: Cell::Obj { order, .. }, .. }) => Some(order),
            _ => None,
        }
    }

    pub fn cell_mut_order(&mut self, idx: u32) -> Option<&mut Vec<ObjKey>> {
        match &mut self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Obj { order, .. }, ..
            }) => Some(order),
            _ => None,
        }
    }


    pub fn cell_mut_symbol_accessors(&mut self, idx: u32) -> Option<&mut BTreeMap<u32, Accessor>> {
        match &mut self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Obj { symbol_accessors, .. }, ..
            }) => Some(symbol_accessors),
            _ => None,
        }
    }

    pub fn get_symbol_fields(&self, idx: u32) -> Option<&BTreeMap<u32, Value>> {
        match &self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Obj { symbol_fields, .. }, ..
            }) => Some(symbol_fields),
            _ => None,
        }
    }

    pub fn get_symbol_accessors(&self, idx: u32) -> Option<&BTreeMap<u32, Accessor>> {
        match &self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Obj { symbol_accessors, .. }, ..
            }) => Some(symbol_accessors),
            _ => None,
        }
    }

    pub fn cell_mut_accessors(&mut self, idx: u32) -> Option<&mut BTreeMap<String, Accessor>> {
        match &mut self.cells[idx as usize] {
            Some(GcCell {
                val: Cell::Obj { accessors, .. }, ..
            }) => Some(accessors),
            _ => None,
        }
    }

    /// 配列の要素を破壊的に更新する (index が範囲外なら undefined で埋めて拡張する)。
    pub fn arr_set(&mut self, v: &Value, index: usize, item: Value) -> bool {
        match v {
            Value::Arr(i) => match &mut self.cells[*i as usize] {
                Some(GcCell {
                    val: Cell::Arr(items),
                    ..
                }) => {
                    if index < items.len() {
                        items[index] = item;
                        true
                    } else if index <= 1_000_000 {
                        // 範囲外への代入は途中を「穴」として残す (ES [[Set]] 準拠)。
                        items.resize(index + 1, Value::Hole);
                        items[index] = item;
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub fn arr_push(&mut self, v: &Value, item: Value) -> bool {
        match v {
            Value::Arr(i) => match &mut self.cells[*i as usize] {
                Some(GcCell {
                    val: Cell::Arr(items),
                    ..
                }) => {
                    items.push(item);
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub fn as_array(&self, v: &Value) -> Option<Vec<Value>> {
        match v {
            Value::Arr(i) => match &self.cells[*i as usize] {
                Some(GcCell {
                    val: Cell::Arr(items),
                    ..
                }) => Some(items.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    /// 配列長を借用で取得する。length 参照ごとに全要素を clone しない。
    pub fn array_len(&self, v: &Value) -> Option<usize> {
        match v {
            Value::Arr(i) => match &self.cells[*i as usize] {
                Some(GcCell { val: Cell::Arr(items), .. }) => Some(items.len()),
                _ => None,
            },
            _ => None,
        }
    }

    /// 指定要素だけを clone する。Hole は内部センチネルのまま呼出側へ返す。
    pub fn array_get(&self, v: &Value, index: usize) -> Option<Value> {
        match v {
            Value::Arr(i) => match &self.cells[*i as usize] {
                Some(GcCell { val: Cell::Arr(items), .. }) => items.get(index).cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn alloc_func(&mut self, f: Rc<FuncData>) -> Value {
        self.alloc(Cell::Func(f))
    }

    fn alloc(&mut self, val: Cell) -> Value {
        self.alloc_count += 1;
        let idx = if let Some(idx) = self.free_indices.pop() {
            idx as usize
        } else {
            self.cells.push(None);
            self.cells.len() - 1
        };
        let v = match &val {
            Cell::Str(_) => Value::Str(idx as u32),
            Cell::Obj { .. } => Value::Obj(idx as u32),
            Cell::Arr(_) => Value::Arr(idx as u32),
            Cell::Func(_) => Value::Func(idx as u32),
            Cell::Proxy { .. } => Value::Proxy(idx as u32),
        };
        self.cells[idx] = Some(GcCell { marked: false, val });
        v
    }

    /// 文字列値の UTF-16 表現への参照。
    /// VM 内部のコードユニット基準の操作はこちらを使う。
    pub fn get_jsstring(&self, v: &Value) -> Option<&JsString> {
        match v {
            Value::Str(i) => match &self.cells[*i as usize] {
                Some(GcCell { val: Cell::Str(s), .. }) => Some(s),
                _ => None,
            },
            _ => None,
        }
    }

    /// 文字列値を Host ABI 向けの UTF-8 `String` として取り出す。
    /// 孤立サロゲートは U+FFFD に置き換わる (境界変換)。
    pub fn get_str(&self, v: &Value) -> Option<String> {
        self.get_jsstring(v).map(|s| s.to_lossy_string())
    }

    pub fn get_obj(&self, v: &Value) -> Option<&BTreeMap<String, Value>> {
        match v {
            Value::Obj(i) => match &self.cells[*i as usize] {
                Some(GcCell { val: Cell::Obj { fields, .. }, .. }) => Some(fields),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn get_accessors(&self, v: &Value) -> Option<&BTreeMap<String, Accessor>> {
        match v {
            Value::Obj(i) => match &self.cells[*i as usize] {
                Some(GcCell { val: Cell::Obj { accessors, .. }, .. }) => Some(accessors),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn get_func(&self, v: &Value) -> Option<Rc<FuncData>> {
        match v {
            Value::Func(i) => match &self.cells[*i as usize] {
                Some(GcCell {
                    val: Cell::Func(f),
                    ..
                }) => Some(f.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn mark_value(&mut self, v: &Value) {
        if let Value::Method(_, recv) = v {
            let recv = (**recv).clone();
            self.mark_value(&recv);
            return;
        }
        match v {
            Value::Str(i) | Value::Obj(i) | Value::Arr(i) | Value::Func(i) | Value::Proxy(i) => {
                let func_envs = if let Some(cell) = &self.cells[*i as usize] {
                    if cell.marked {
                        return;
                    }
                    match &cell.val {
                        Cell::Func(f) => Some(f.env.clone()),
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some(cell) = &mut self.cells[*i as usize] {
                    if !cell.marked {
                        cell.marked = true;
                        match &cell.val {
                            Cell::Obj {
                                fields,
                                accessors,
                                symbol_fields,
                                symbol_accessors,
                                ..
                            } => {
                                let mut refs: Vec<Value> = Vec::new();
                                for v in fields.values() {
                                    refs.push(v.clone());
                                }
                                for a in accessors.values() {
                                    if let Some(g) = &a.get {
                                        refs.push(g.clone());
                                    }
                                    if let Some(s) = &a.set {
                                        refs.push(s.clone());
                                    }
                                }
                                // Symbol キーのプロパティも通常のフィールドと同じく
                                // 強参照。ここを辿らないと、Symbol 経由でしか参照
                                // されていない値が回収され、dangling idx になる。
                                for v in symbol_fields.values() {
                                    refs.push(v.clone());
                                }
                                for a in symbol_accessors.values() {
                                    if let Some(g) = &a.get {
                                        refs.push(g.clone());
                                    }
                                    if let Some(s) = &a.set {
                                        refs.push(s.clone());
                                    }
                                }
                                for r in refs {
                                    self.mark_value(&r);
                                }
                            }
                            Cell::Arr(items) => {
                                let refs: Vec<Value> = items.clone();
                                for r in refs {
                                    self.mark_value(&r);
                                }
                            }
                            Cell::Str(_) => {}
                            Cell::Func(_) => {}
                            Cell::Proxy { target, handler, .. } => {
                                let refs = vec![target.clone(), handler.clone()];
                                for r in refs {
                                    self.mark_value(&r);
                                }
                            }
                        }
                    }
                }
                if let Some(envs) = func_envs {
                    for env in &envs {
                        mark_env(self, env);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn sweep(&mut self) {
        // 降順で free list へ積むと alloc の pop が昇順の最小 idx を返す。
        // 旧実装の position(None) と同じ再利用順を保ち、セル番号の差分を避ける。
        for idx in (0..self.cells.len()).rev() {
            let free = self.cells[idx].as_ref().is_some_and(|cell| !cell.marked);
            if free {
                self.cells[idx] = None;
                self.free_indices.push(idx as u32);
            } else if let Some(cell) = &mut self.cells[idx] {
                cell.marked = false;
            }
        }
    }

    pub fn live_count(&self) -> usize {
        self.cells.iter().filter(|c| c.is_some()).count()
    }

    /// 指定 idx が現在もオブジェクトとして生きているか (GC 後の後始末用)。
    pub fn is_live_obj(&self, idx: u32) -> bool {
        matches!(
            self.cells.get(idx as usize),
            Some(Some(GcCell {
                val: Cell::Obj { .. },
                ..
            }))
        )
    }

    /// 指定 idx が現在も関数として生きているか。
    pub fn is_live_func(&self, idx: u32) -> bool {
        matches!(
            self.cells.get(idx as usize),
            Some(Some(GcCell {
                val: Cell::Func(_),
                ..
            }))
        )
    }

    /// 指定 idx のセルが現在も生きているか (種別を問わない)。
    /// WeakMap / WeakSet のキー後始末に使う (キーは GC ルートに含めない)。
    pub fn is_live_idx(&self, idx: u32) -> bool {
        self.cells.get(idx as usize).map_or(false, |c| c.is_some())
    }

    /// マークフェーズ中に idx が到達済みか。
    /// ephemeron (WeakMap / FinalizationRegistry) の固定点計算で使う。
    pub fn is_marked(&self, idx: u32) -> bool {
        self.cells
            .get(idx as usize)
            .map_or(false, |c| c.as_ref().map_or(false, |c| c.marked))
    }

    /// idx から元の Value を復元する (WeakRef::deref 用)。
    /// セルが回収済みなら None。
    pub fn value_at_idx(&self, idx: u32) -> Option<Value> {
        let cell = self.cells.get(idx as usize)?.as_ref()?;
        Some(match &cell.val {
            Cell::Str(_) => Value::Str(idx),
            Cell::Obj { .. } => Value::Obj(idx),
            Cell::Arr(_) => Value::Arr(idx),
            Cell::Func(_) => Value::Func(idx),
            Cell::Proxy { .. } => Value::Proxy(idx),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_sweep_keeps_reachable() {
        let mut heap = Heap::new();
        let keep = heap.alloc_str("keep");
        let _drop = heap.alloc_str("drop");
        heap.mark_value(&keep);
        heap.sweep();
        assert_eq!(heap.live_count(), 1);
        assert_eq!(heap.get_str(&keep).as_deref(), Some("keep"));
    }

    #[test]
    fn allocation_reuses_lowest_freed_indices_once() {
        let mut heap = Heap::new();
        let values: Vec<Value> = (0..6).map(|i| heap.alloc_str(&i.to_string())).collect();
        heap.mark_value(&values[0]);
        heap.mark_value(&values[2]);
        heap.mark_value(&values[4]);
        heap.sweep();

        let first = heap.alloc_str("first");
        let second = heap.alloc_str("second");
        let third = heap.alloc_str("third");
        assert_eq!(first, Value::Str(1));
        assert_eq!(second, Value::Str(3));
        assert_eq!(third, Value::Str(5));
        assert_eq!(heap.live_count(), 6);

        heap.mark_value(&values[0]);
        heap.mark_value(&values[2]);
        heap.mark_value(&values[4]);
        heap.mark_value(&first);
        heap.mark_value(&second);
        heap.mark_value(&third);
        heap.sweep();
        let fourth = heap.alloc_str("fourth");
        assert_eq!(fourth, Value::Str(6), "free slots must not be duplicated");
        assert_eq!(heap.live_count(), 7);
    }

    #[test]
    fn mark_follows_reference_chain_and_cycles() {
        let mut heap = Heap::new();
        let mut a = std::collections::BTreeMap::new();
        let mut b = std::collections::BTreeMap::new();
        let b_ref = heap.alloc_obj(b.clone());
        let a_ref = heap.alloc_obj(a);
        // a → b → a の循環参照にする (marking が無限ループしないことを確認)。
        // a → b → a の循環参照にする (marking が無限ループしないことを確認)。
        let a_idx = match &a_ref {
            Value::Obj(i) => *i,
            _ => panic!("expected obj"),
        };
        let b_idx = match &b_ref {
            Value::Obj(i) => *i,
            _ => panic!("expected obj"),
        };
        if let Some(GcCell {
            val: Cell::Obj { fields: m, .. }, ..
        }) = &mut heap.cells[a_idx as usize]
        {
            m.insert("b".to_string(), b_ref);
        }
        if let Some(GcCell {
            val: Cell::Obj { fields: m, .. }, ..
        }) = &mut heap.cells[b_idx as usize]
        {
            m.insert("a".to_string(), a_ref.clone());
        }
        heap.mark_value(&a_ref);
        heap.sweep();
        // a と b は循環経由で到達可能 → 両方残る。
        assert_eq!(heap.live_count(), 2);
    }

    #[test]
    fn mark_follows_symbol_fields_and_accessors() {
        let mut heap = Heap::new();
        let target = heap.alloc_obj(BTreeMap::new());
        let getter = heap.alloc_func(std::rc::Rc::new(FuncData {
            name: "get".into(),
            params: Vec::new(),
            code: std::rc::Rc::new(Vec::new()),
            env: Vec::new(),
            is_generator: false,
            is_async: false,
            is_arrow: false,
            new_target: None,
            home_object: None,
            is_strict: false,
        }));
        let target_idx = match target { Value::Obj(i) => i, _ => unreachable!() };
        let getter_idx = match getter { Value::Func(i) => i, _ => unreachable!() };
        let mut obj = BTreeMap::new();
        obj.insert("plain".to_string(), Value::Number(1.0));
        let owner = heap.alloc_obj(obj);
        let owner_idx = match owner { Value::Obj(i) => i, _ => unreachable!() };
        if let Some(fields) = heap.cell_mut_symbol_fields(owner_idx) {
            fields.insert(7, target.clone());
        }
        if let Some(accs) = heap.cell_mut_symbol_accessors(owner_idx) {
            accs.insert(8, Accessor { get: Some(getter), set: None, enumerable: false, configurable: true });
        }
        heap.mark_value(&owner);
        heap.sweep();
        assert!(heap.is_live_idx(owner_idx));
        assert!(heap.is_live_idx(target_idx), "Symbol キーの値が回収された");
        assert!(heap.is_live_idx(getter_idx), "Symbol キーの accessor が回収された");
    }

    #[test]
    fn low_memory_threshold_forces_collection() {
        let mut heap = Heap::new();
        assert_eq!(heap.gc_threshold(), 128);
        let a = heap.alloc_str("a");
        assert!(!heap.should_collect());
        heap.set_gc_threshold(1);
        assert_eq!(heap.gc_threshold(), 1);
        assert!(heap.should_collect());
        heap.mark_value(&a);
        heap.sweep();
        heap.reset_alloc_count();
        assert!(!heap.should_collect());
        assert_eq!(heap.get_str(&a).as_deref(), Some("a"));
    }

    #[test]
    fn marked_state_and_value_restore() {
        let mut heap = Heap::new();
        let obj = heap.alloc_obj(std::collections::BTreeMap::new());
        let idx = match obj {
            Value::Obj(i) => i,
            _ => unreachable!(),
        };
        assert!(!heap.is_marked(idx));
        heap.mark_value(&obj);
        assert!(heap.is_marked(idx));
        assert_eq!(heap.value_at_idx(idx), Some(obj.clone()));
        heap.sweep();
        assert!(heap.is_live_idx(idx));
        assert!(!heap.is_marked(idx));
        let dead = idx + 1;
        assert_eq!(heap.value_at_idx(dead), None);
    }
}

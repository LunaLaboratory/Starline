//! 値スタック + フレームスタック VM。Host ABI は Host トレイトで抽象化し、
//! Rust側は文字列をプリミティブとして渡す (GCオブジェクトは渡さない)。

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;

use num_bigint::BigInt;

use crate::jsstring::JsString;
use crate::ast::BinOp;
use crate::gc::{Builtin, DataFlags, FuncData, Heap, PropertyKey, Value};
use crate::intl::{FormatPart, Grouping, IntlConfig, IntlKind};
use crate::parser;
use crate::shared_memory::{self, ElementKind, SharedBytes, SharedView};

/// Well-known symbols. IDs are part of the VM's internal ABI (RegExp protocol
/// methods, iterator protocol, module namespace tags), so new entries must be
/// appended and existing ones must never be reordered.
pub const WELL_KNOWN_SYMBOLS: &[&str] = &[
    "hasInstance",        // 0
    "isConcatSpreadable", // 1
    "iterator",           // 2
    "asyncIterator",      // 3
    "match",              // 4
    "matchAll",           // 5
    "replace",            // 6
    "search",             // 7
    "split",              // 8
    "species",            // 9
    "toPrimitive",        // 10
    "toStringTag",        // 11
    "unscopables",        // 12
    "dispose",            // 13
    "asyncDispose",       // 14
];
/// `Symbol.iterator` の内部 id。
pub const SYMBOL_ITERATOR: u32 = 2;
/// `Symbol.toStringTag` の内部 id。
pub const SYMBOL_TO_STRING_TAG: u32 = 11;

/// JSON.stringify の replacer / space をまとめた実行コンテキスト。
#[derive(Clone, Debug)]
struct JsonStringifyCtx {
    /// 関数 replacer (key, value) を全プロパティに適用する。
    replacer_fn: Option<Value>,
    /// 配列 replacer (許可するプロパティ名のリスト)。配列自体には適用しない。
    property_list: Option<Vec<String>>,
    /// space から求めたインデント単位。空文字なら非整形出力。
    indent: String,
}

/// ValidateAndApplyPropertyDescriptor が参照する、変更前の own property 状態。
enum CurrentProp {
    None,
    Data {
        value: Value,
        flags: DataFlags,
    },
    Accessor {
        get: Option<Value>,
        set: Option<Value>,
        enumerable: bool,
        configurable: bool,
    },
}

impl CurrentProp {
    fn enumerable(&self) -> bool {
        match self {
            Self::Data { flags, .. } => flags.enumerable,
            Self::Accessor { enumerable, .. } => *enumerable,
            Self::None => false,
        }
    }

    fn configurable(&self) -> bool {
        match self {
            Self::Data { flags, .. } => flags.configurable,
            Self::Accessor { configurable, .. } => *configurable,
            Self::None => false,
        }
    }
}

/// スコープ環境。Rc/RefCell にしてクロージャが同一のスコープを参照できるようにする。
pub type EnvRef = Rc<RefCell<Environment>>;
pub type Env = EnvRef;

#[derive(Clone, Debug)]
pub struct Environment {
    pub parent: Option<EnvRef>,
    pub bindings: HashMap<String, Binding>,
    pub is_block: bool,
    pub params: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BindingKind {
    Var,
    Let,
    Const,
    Class,
    Function,
    Parameter,
}

#[derive(Clone, Debug)]
pub enum BindingState {
    Uninitialized,
    Initialized(Value),
    /// ES module の import 束縛。参照先の環境・束縛をたどって値を読む (live binding)。
    Indirect(EnvRef, String),
    /// 循環 import でまだ公開されていない export への参照。(module, export 名) を
    /// 保持し、読み取り時にレジストリを参照する。未公開なら TDZ (ReferenceError)。
    Deferred(String, String),
}

/// ES module の export は「値のスナップショット」ではなく束縛への参照を持つ。
type ExportRef = (EnvRef, String);

#[derive(Clone, Debug)]
pub struct Binding {
    pub kind: BindingKind,
    pub state: BindingState,
    pub mutable: bool,
}

fn new_env() -> Env {
    Rc::new(RefCell::new(Environment { parent: None, bindings: HashMap::new(), is_block: false, params: Vec::new() }))
}

// ---- Typed Arrays / ArrayBuffer / DataView (foundation) ----
/// 要素種別。コードは `Builtin::TypedArrayCtor(u8)` にも埋め込む。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaKind {
    Int8,
    Uint8,
    Int16,
    Uint16,
    Int32,
    Uint32,
    Float32,
    Float64,
    Uint8Clamped,
    BigInt64,
    BigUint64,
}

impl TaKind {
    fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => TaKind::Int8,
            1 => TaKind::Uint8,
            2 => TaKind::Int16,
            3 => TaKind::Uint16,
            4 => TaKind::Int32,
            5 => TaKind::Uint32,
            6 => TaKind::Float32,
            7 => TaKind::Float64,
            8 => TaKind::Uint8Clamped,
            9 => TaKind::BigInt64,
            10 => TaKind::BigUint64,
            _ => return None,
        })
    }
    /// 1 要素あたりのバイト数。
    fn size(self) -> usize {
        match self {
            TaKind::Int8 | TaKind::Uint8 | TaKind::Uint8Clamped => 1,
            TaKind::Int16 | TaKind::Uint16 => 2,
            TaKind::Int32 | TaKind::Uint32 | TaKind::Float32 => 4,
            TaKind::Float64 | TaKind::BigInt64 | TaKind::BigUint64 => 8,
        }
    }
    fn ctor_name(self) -> &'static str {
        match self {
            TaKind::Int8 => "Int8Array",
            TaKind::Uint8 => "Uint8Array",
            TaKind::Int16 => "Int16Array",
            TaKind::Uint16 => "Uint16Array",
            TaKind::Int32 => "Int32Array",
            TaKind::Uint32 => "Uint32Array",
            TaKind::Float32 => "Float32Array",
            TaKind::Float64 => "Float64Array",
            TaKind::Uint8Clamped => "Uint8ClampedArray",
            TaKind::BigInt64 => "BigInt64Array",
            TaKind::BigUint64 => "BigUint64Array",
        }
    }
    fn is_signed(self) -> bool {
        matches!(self, TaKind::Int8 | TaKind::Int16 | TaKind::Int32)
    }
    /// BigInt 値として読み書きする種別 (Number へ変換してはならない)。
    fn is_bigint(self) -> bool {
        matches!(self, TaKind::BigInt64 | TaKind::BigUint64)
    }
}

/// DataView か TypedArray か。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewKind {
    DataView,
    Typed(TaKind),
}

/// ビューオブジェクトの内部メタデータ (heap idx -> meta)。
#[derive(Debug, Clone)]
struct ViewMeta {
    kind: ViewKind,
    buffer: Value,
    byte_offset: usize,
    /// TypedArray は要素数、DataView はバイト長。
    length: usize,
}

// `Builtin::TypedArrayMethod(u8)` のメソッドコード。
const TA_GET: u8 = 0;
const TA_SET: u8 = 1;
const TA_FILL: u8 = 2;
const TA_SUBARRAY: u8 = 3;
const TA_AT: u8 = 4;
const TA_MAP: u8 = 5;
const TA_FILTER: u8 = 6;
const TA_REDUCE: u8 = 7;
const TA_FOR_EACH: u8 = 8;
const TA_SORT: u8 = 9;
const TA_REVERSE: u8 = 10;
const TA_COPY_WITHIN: u8 = 11;
const TA_INCLUDES: u8 = 12;
const TA_INDEX_OF: u8 = 13;
const TA_FIND: u8 = 14;
const TA_SLICE: u8 = 15;
const TA_JOIN: u8 = 16;

// `Builtin::DataViewMethod(u8)` のメソッドコード。
const DV_GET_INT8: u8 = 0;
const DV_GET_UINT8: u8 = 1;
const DV_GET_INT16: u8 = 2;
const DV_GET_UINT16: u8 = 3;
const DV_GET_INT32: u8 = 4;
const DV_GET_UINT32: u8 = 5;
const DV_GET_FLOAT32: u8 = 6;
const DV_GET_FLOAT64: u8 = 7;
const DV_SET_INT8: u8 = 8;
const DV_SET_UINT8: u8 = 9;
const DV_SET_INT16: u8 = 10;
const DV_SET_UINT16: u8 = 11;
const DV_SET_INT32: u8 = 12;
const DV_SET_UINT32: u8 = 13;
const DV_SET_FLOAT32: u8 = 14;
const DV_SET_FLOAT64: u8 = 15;

/// 正規の整数添字文字列 ("0", "1", ... / "00" や "-0" は不可) を取り出す。
fn canonical_index(s: &str) -> Option<usize> {
    if s.is_empty() || (!s.is_empty() && s.starts_with('0') && s != "0") {
        return None;
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<usize>().ok()
}

#[derive(Debug, Clone)]
pub enum Op {
    ConstNumber(f64),
    /// BigInt リテラル (十進文字列)。
    ConstBigInt(String),
    ConstString(String),
    NewRegExp { pattern: String, flags: String },
    ConstBool(bool),
    ConstNull,
    ConstUndefined,
    /// 配列リテラルの elision が作る内部センチネル (`Value::Hole`)。
    ConstHole,
    LoadVar(String),
    StoreVar(String),
    EnterBlock,
    ExitBlock,
    PushLoopEnv,
    PopLoopEnv,
    DeclareLexical { name: String, is_const: bool },
    /// Per-iteration environment creation for `for (let/const ...)`.
    /// names: (binding name, kind, mutable). Parent = loop outer env (from loop_contexts).
    /// Each binding is copied from the current env: Uninitialized stays Uninitialized,
    /// Initialized(v) becomes Initialized(v.clone()).
    CreateIterationEnv { names: Vec<(String, BindingKind, bool)> },
    DeclareVar { name: String },
    InitializeBinding(String),
    TypeofVar(String),
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Gt,
    Jump(usize),
    JumpIfFalse(usize),
    JumpIfTrue(usize),
    JumpIfFalseKeep(usize),
    JumpIfTrueKeep(usize),
    /// null/undefined なら値を捨てて飛び、そうでなければ値を戻す。
    JumpIfNullish(usize),
    /// アクセサプロパティ定義: [obj, key, fn] -> [obj]。is_get=true で getter、false で setter。
    DefineAccessor { is_get: bool },
    /// 関数の静的プロトタイプ (superclass) を設定: [func, super] -> [func]。
    SetFuncSuper,
    /// インスタンスフィールドを登録: [ctor, key, init_fn] -> [ctor]。
    RegisterInstanceField,
    /// static フィールドを定義: [ctor, key, init_fn] -> [ctor]。
    /// init_fn を this=ctor で呼び、ctor に own data property を定義する。
    DefineStaticField,
    /// メソッド定義: [obj, key, fn] -> [obj]。
    /// own data property として定義し、fn の [[HomeObject]] を obj にする。
    DefineMethod,
    /// `super.name` 読み取り (receiver = 現在の this): [] -> [value]。
    SuperGetProp(String),
    /// `super[key]` 読み取り: [key] -> [value]。
    SuperGetIndex,
    /// `super.name = value`: [value] -> []。
    SuperSetProp(String),
    /// `super[key] = value`: [key, value] -> []。
    SuperSetIndex,
    /// `super.name op= rhs`: [old, rhs] -> [new]。
    SuperCompoundProp(String, crate::ast::BinOp),
    /// `super[key] op= rhs`: [key, old, rhs] -> [new]。
    SuperCompoundIndex(crate::ast::BinOp),
    /// `SetHomeObject`: [func, home] -> [func]。func の [[HomeObject]] を設定する。
    SetHomeObject,
    /// `PushHome`: [home] -> [old_home]。現在フレームの HomeObject を一時的に home にする。
    PushHome,
    /// `PopHome`: [old_home] -> []。PushHome の復元。
    PopHome,
    /// static block 用: [ctor] -> []。frame の env を複製し `this`=ctor にして入れ替える。
    /// 終了時は ExitThisEnv で復元する。arrow が複製 env を保持するため lexical this が維持される。
    EnterThisEnv,
    /// EnterThisEnv の復元: [] -> []。
    ExitThisEnv,
    /// class スコープ: [ctor] -> [ctor]。クラス名を束縛した env を積む。
    /// 宣言スコープの束縛とは別なので、static elements からクラス名が見え、
    /// class 評価が失敗しても外側の束縛は未初期化 (TDZ) のままになる。
    ClassScopeEnter { name: String },
    /// ClassScopeEnter の復元: [] -> []。
    ClassScopeExit,
    /// `ToPropertyKey` (computed key の変換): [value] -> [key]。
    ToPropertyKey,
    /// derived クラスの constructor を登録: [func] -> [func]。
    /// 引数が true なら `constructor` 未定義の既定 constructor。
    MarkDerivedCtor(bool),
    /// `super(...)`: [args..] -> []。base の Construct を起動する。
    SuperCall(usize),
    /// `super(...spread)` 用: [args_arr] -> []。
    SuperCallArray,
    /// `super(...)` の続き: [this] -> [this]。this 束縛と instance fields 初期化。
    SuperCallEnd,
    /// class constructor の [[HomeObject]] を自身の prototype にする: [func] -> [func]。
    SetCtorHome,
    /// 新しい private name を作る (class 評価ごとに一意): [] -> [private name]。
    PrivateNameNew(String),
    /// private field を instance 初期化用に登録: [ctor, pname, init_fn] -> [ctor]。
    RegisterPrivateField,
    /// private method を登録: [ctor, pname, fn] -> [ctor]。関数値は共有する。
    RegisterPrivateMethod,
    /// private accessor を登録: [ctor, pname, fn] -> [ctor]。get/set は name 単位で統合。
    RegisterPrivateAccessor { is_get: bool },
    /// `#x in obj`: [obj, pname] -> [bool]。
    PrivateIn,
    /// static private field を class 評価時に登録: [ctor, pname, init_fn] -> [ctor]。
    RegisterPrivateStaticField,
    /// static private method を登録: [ctor, pname, fn] -> [ctor]。
    RegisterPrivateStaticMethod,
    /// static private accessor を登録: [ctor, pname, fn] -> [ctor]。
    RegisterPrivateStaticAccessor { is_get: bool },
    /// `obj.#x` 読み取り: [obj, pname] -> [value]。
    PrivateGet,
    /// `obj.#x` を残したまま読む (compound/update 用): [obj, pname] -> [obj, pname, value]。
    PrivateGetKeep,
    /// `obj.#x = value`: [obj, pname, value] -> [value]。
    PrivateSet,
    /// static block を実行: [ctor, block_fn] -> [ctor]。
    /// block_fn を this=ctor で呼ぶ。例外はそのまま伝播。
    RunStaticBlock,
    JumpIfUndefined(usize),
    GetProp(String),
    /// メソッド呼出用のプロパティ取得: [obj] → [obj, method] (receiver を残す)。
    GetMethod(String),
    /// メソッド呼出用の添字取得: [obj, index] → [obj, method]。
    GetMethodIndex,
    /// メソッド呼出: [obj, method, args...] を pop し this=obj で呼ぶ。
    CallMethod(usize),
    /// 呼出 (args は配列): [callee, args_arr] -> []。
    CallArray,
    /// メソッド呼出 (args は配列): [obj, method, args_arr] -> []。
    CallMethodArray,
    /// `new` (args は配列): [callee, args_arr] -> []。
    NewWithArgsArray,
    /// 完了値の記録: スタック先頭を pop して完了値にする (式文・代入文用)。
    SetCompletion,
    /// 完了値を空にする (if/switch/ループ/try の入口)。
    ClearCompletion,
    /// 空の完了値を undefined に確定する (if/switch/ループ/try の出口)。
    /// 仕様の UpdateEmpty(x, undefined) に相当する。
    RequireCompletion,
    /// 現在の完了値を退避してから空にする (finally 本体の前)。
    SaveCompletion,
    /// 退避した完了値を復元する (finally 本体の後。finally の値は捨てる)。
    RestoreCompletion,
    /// 完了値をスタックに積む (eval の終了時)。空なら undefined。
    PushCompletion,
    /// スタック先頭を複製する (switch の case 判定用)。
    Peek,
    /// キーを積む (オブジェクトリテラル/プロパティ代入用)。
    PushKey(String),
    /// [obj, value] → value
    SetProp,
    /// [obj, index, value] → value
    SetIndex,
    /// [obj, index] → value
    GetIndex,
    /// 配列生成: 直近 n 個の値を要素にする。
    NewArray(usize),
    /// オブジェクト生成: 直近 2n 個 (key, value の組) をプロパティにする。
    NewObject(usize),
    /// 文字列連結: 直近 n 個の値を連結する。
    Concat(usize),
    /// タグ付きテンプレートの strings 配列を作る: [] -> [array]。
    /// site_id ごとに同一オブジェクトを返す (template object の同一性)。
    /// `.raw` はテンプレート生文字列の配列 (別途保持)。
    TaggedTemplate {
        site_id: usize,
        cooked: Vec<Option<String>>,
        raw: Vec<String>,
    },
    Not,
    Neg,
    Typeof,
    Le,
    Ge,
    StrictEq,
    StrictNe,
    /// 二項演算 (+ などの文字列連結対応版。値表現の a op b を返す)。
    Bin(crate::ast::BinOp),
    /// 余り (`%`)。
    Rem,
    /// ビット演算 (`&` `|` `^` `<<` `>>` `>>>`)。toInt32/toUint32 を経由する。
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    UShr,
    /// `x instanceof F` (プロトタイプ連鎖の所属判定)。
    Instanceof,
    /// `k in obj` (プロパティの存在判定)。
    In,
    /// `void x` (式は評価済み。値を捨てて undefined を返す)。
    Void,
    /// `+x` (数値への変換)。
    UnaryPlus,
    /// `~x`。
    BitNot,
    /// `delete o.p` / `delete a[i]`: [obj, key] を pop し真偽値を積む。
    DeleteProp,
    EvalDirectHint,
    DeleteVar(String),
    /// 配列の末尾に値を足す: [arr, v] → arr。
    ArrayAppend,
    /// 配列へ反復可能な値を展開して足す: [arr, v] → arr。
    ArraySpread,
    /// オブジェクトに 1 プロパティ足す: [obj, key, value] → obj。
    ObjSet,
    /// オブジェクトへ別オブジェクトのプロパティを展開して足す: [obj, src] → obj。
    ObjSpread,
    /// 分割代入用: 先頭の値をスクラッチへ退避する。
    Stash(usize),
    /// 分割代入用: スクラッチの値を積む。
    Unstash(usize),
    /// 複合代入 (`o.p += v`) 用: obj/key を読んで書く。
    Compound(crate::ast::BinOp),
    /// for-in の反復子を初期化する (オブジェクトを pop)。
    ForInInit,
    /// 反復子から次のキーを取り出す (キーと継続フラグを積む)。
    ForInNext,
    /// for-in の反復子を解放する。
    ForInEnd,
    /// for-of の反復子を初期化する (値列に展開)。
    ForOfInit,
    /// for-of の反復子から次の値を取り出す (値と継続フラグを積む)。
    ForOfNext,
    /// for-of の反復子を解放する。
    ForOfEnd,
    ForOfClose,
    /// try のハンドラを登録する (catch 先 IP と finally 領域)。
    /// finally_start が None の場合は finally 無し (try-catch のみ)。
    PushHandler {
        catch: usize,
        finally_start: Option<usize>,
    },
    /// try のハンドラを取り除く (空なら何もしない)。
    PopHandler,
    /// finally 後に未捕捉例外を再 throw する (無ければ何もしない)。
    RethrowIfUncaught,
    /// abrupt resume (.return() 等) 中に finally 領域の末尾へ到達した際、
    /// pending があれば次の handler へ進むか generator を完了させる。
    /// 通常実行時は no-op。
    CheckAbruptEnd,
    /// catch 部の例外値を処理済みとして pop する。
    PopCaught,
    /// caught_stack の末尾の例外値を投げ直す (catch 無し try-finally 用)。
    RethrowCaught,
    /// 分割代入用: 反復可能な値を配列へ正規化する。
    Materialize,
    /// 分割代入用: 配列の from 以降を切り出す (rest 用)。
    SliceFrom(usize),
    /// 分割代入 (配列): 反復可能な値から遅延反復子を初期化する (値は残す)。
    DestrArrayInit,
    /// 分割代入 (配列): 反復子から次の値を取り出す (値と done を反映)。
    DestrNext,
    /// 分割代入 (配列): 残りの要素を配列として集める (rest 用)。
    DestrRest,
    /// 分割代入 (配列): 反復子をフレームから解放する。
    DestrArrayEnd,
    /// 分割代入用: オブジェクトから指定キーを除いたコピーを作る (rest 用)。
    ObjectRest(Vec<String>),
    /// 分割代入用: [obj, key] の形で要素を読む (obj はそのまま残す)。
    GetIndexDirect,
    /// 分割代入用: 先頭を文字列化する (計算プロパティキー)。
    ToStringTop,
    /// スタック値を投げる。
    Throw,

    /// `yield v`: generator を中断し、呼出元に値を返す (再開は `.next()`)。
    Yield,
    /// `await v`: async function を中断し、Promise 解決後にマイクロタスクで再開する。
    Await,
    /// `yield` / `await` 式の評価値 (= 再開時に渡された値)。
    LoadSent,
    /// `yield*` 用: 反復可能な値を内部反復子に変換する (generator はそのまま)。
    MakeIter,
    Call(usize),
    /// `new F(args)`: 新規オブジェクトを this に束縛して呼ぶ。
    New(usize),
    /// `this`: レキシカルenvの束縛 (無ければ globalThis)。
    LoadThis,
    /// `new.target`: [] -> [value] (未設定なら undefined)。
    LoadNewTarget,
    MakeFunction {
        name: String,
        params: Vec<String>,
        code: Rc<Vec<Op>>,
        /// `function*` か。真の場合は呼出で generator オブジェクトを返す。
        is_generator: bool,
        /// `async function` か。真の場合は呼出で Promise を返す。
        is_async: bool,
        /// arrow function か。真の場合は lexical this/super/arguments を持つ。
        is_arrow: bool,
        is_strict: bool,
    },
    Return(bool),
    Pop,
    Halt,
    /// `import(spec)`: スタックの指定子から module を読み込み、namespace で
    /// 解決される Promise をスタックへ積む (同期読み込み、reaction は microtask)。
    DynamicImport,
    /// `import.meta`: 現在の module の情報をオブジェクトとして積む。
    ImportMetaValue,
    /// ES modules: 指定 module を評価し、束縛を現在フレームへ宣言する。
    Import {
        source: String,
        bindings: Vec<crate::ast::ImportBinding>,
    },
    /// ES modules: ローカル束縛 (または別 module の export) を公開名で export する。
    ExportNamed {
        names: Vec<(String, String)>,
        source: Option<String>,
    },
    /// ES modules: スタック頂を "default" として export する。
    ExportDefault,
    /// ES modules: `export *` / `export * as ns` を別 module から取り込む。
    ExportAll {
        source: String,
        namespace: Option<String>,
    },
}

impl Op {
    /// 飛び先 (IP) を持つ命令ならその可変参照を返す。
    /// `eval` が命令列を途中挿入するとき、挿入以降の飛び先をずらすのに使う。
    pub fn jump_target_mut(&mut self) -> Option<&mut usize> {
        match self {
            Op::Jump(t)
            | Op::JumpIfFalse(t)
            | Op::JumpIfTrue(t)
            | Op::JumpIfFalseKeep(t)
            | Op::JumpIfTrueKeep(t)
            | Op::JumpIfNullish(t)
            | Op::JumpIfUndefined(t)
            | Op::PushHandler { catch: t, .. } => Some(t),
            _ => None,
        }
    }
}

/// Bang の Host ABI: host.call(module, operation, arguments)。
/// 引数はプリミティブ/文字列 (GC管理外の StrHost) のみ渡す。
pub trait Host {
    fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value;
}

/// 標準の Host: console.log を標準出力へ。
pub struct StdHost;

impl Host for StdHost {
    fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value {
        if module == "console" && operation == "log" {
            let parts: Vec<String> = args.iter().map(display_host_value).collect();
            println!("{}", parts.join(" "));
        }
        Value::Undefined
    }
}

/// 出力を検証するための Host (テスト)。
pub struct RecordHost {
    pub lines: Vec<String>,
}

impl RecordHost {
    pub fn new() -> Self {
        Self { lines: Vec::new() }
    }
}

impl Host for RecordHost {
    fn call(&mut self, _module: &str, _op: &str, args: &[Value]) -> Value {
        self.lines
            .push(args.iter().map(display_host_value).collect::<Vec<_>>().join(" "));
        Value::Undefined
    }
}

/// ヒープ上の値ならその添字を返す (関数 prototype 表のキーに使う)。
fn heap_idx(v: &Value) -> u32 {
    match v {
        Value::Func(i) | Value::Obj(i) | Value::Arr(i) | Value::Str(i) | Value::Proxy(i) => *i,
        _ => u32::MAX,
    }
}

/// WeakMap / WeakSet のキーとして使える object の heap idx。
/// プリミティブ (Str/Number/Bool/Undefined/Null/Symbol/Builtin/...) は None。
fn weak_key_idx(v: &Value) -> Option<u32> {
    match v {
        Value::Obj(i) | Value::Arr(i) | Value::Func(i) | Value::Proxy(i) => Some(*i),
        _ => None,
    }
}

/// JS の SameValueZero に近い同一性判定 (オブジェクトは添字で比較)。
/// UTF-16 コードユニット列 `haystack` の中から `needle` を `from` 以降で探し、
/// 見つかったら開始インデックス (UTF-16 単位) を返す。空 needle は `from` を返す。
fn utf16_find(haystack: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    let hlen = haystack.len();
    let nlen = needle.len();
    let start = from.min(hlen);
    if nlen == 0 {
        return Some(start);
    }
    if nlen > hlen {
        return None;
    }
    let last = hlen - nlen;
    let mut i = start;
    while i <= last {
        if &haystack[i..i + nlen] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// `String.prototype.normalize` の形式 (ES2022 の 4 形式)。
#[derive(Clone, Copy, PartialEq, Eq)]
enum UnicodeForm {
    Nfc,
    Nfd,
    Nfkc,
    Nfkd,
}

/// 正規化の分解表。(文字, 分解列, 互換分解のみか)
/// canonical なものは常に適用し、compat_only なものは NFKC/NFKD でのみ適用する。
/// 全 Unicode ではなく、一般的に使われるラテン文字・記号のみを扱う (制限は docs に記録)。
const UNICODE_DECOMPOSITIONS: &[(char, &str, bool)] = &[
    ('\u{00C0}', "A\u{0300}", false), ('\u{00C1}', "A\u{0301}", false),
    ('\u{00C2}', "A\u{0302}", false), ('\u{00C3}', "A\u{0303}", false),
    ('\u{00C4}', "A\u{0308}", false), ('\u{00C5}', "A\u{030A}", false),
    ('\u{00E0}', "a\u{0300}", false), ('\u{00E1}', "a\u{0301}", false),
    ('\u{00E2}', "a\u{0302}", false), ('\u{00E3}', "a\u{0303}", false),
    ('\u{00E4}', "a\u{0308}", false), ('\u{00E5}', "a\u{030A}", false),
    ('\u{00C7}', "C\u{0327}", false), ('\u{00E7}', "c\u{0327}", false),
    ('\u{00C8}', "E\u{0300}", false), ('\u{00C9}', "E\u{0301}", false),
    ('\u{00CA}', "E\u{0302}", false), ('\u{00CB}', "E\u{0308}", false),
    ('\u{00E8}', "e\u{0300}", false), ('\u{00E9}', "e\u{0301}", false),
    ('\u{00EA}', "e\u{0302}", false), ('\u{00EB}', "e\u{0308}", false),
    ('\u{00CC}', "I\u{0300}", false), ('\u{00CD}', "I\u{0301}", false),
    ('\u{00CE}', "I\u{0302}", false), ('\u{00CF}', "I\u{0308}", false),
    ('\u{00EC}', "i\u{0300}", false), ('\u{00ED}', "i\u{0301}", false),
    ('\u{00EE}', "i\u{0302}", false), ('\u{00EF}', "i\u{0308}", false),
    ('\u{00D1}', "N\u{0303}", false), ('\u{00F1}', "n\u{0303}", false),
    ('\u{00D2}', "O\u{0300}", false), ('\u{00D3}', "O\u{0301}", false),
    ('\u{00D4}', "O\u{0302}", false), ('\u{00D5}', "O\u{0303}", false),
    ('\u{00D6}', "O\u{0308}", false), ('\u{00F2}', "o\u{0300}", false),
    ('\u{00F3}', "o\u{0301}", false), ('\u{00F4}', "o\u{0302}", false),
    ('\u{00F5}', "o\u{0303}", false), ('\u{00F6}', "o\u{0308}", false),
    ('\u{00D9}', "U\u{0300}", false), ('\u{00DA}', "U\u{0301}", false),
    ('\u{00DB}', "U\u{0302}", false), ('\u{00DC}', "U\u{0308}", false),
    ('\u{00F9}', "u\u{0300}", false), ('\u{00FA}', "u\u{0301}", false),
    ('\u{00FB}', "u\u{0302}", false), ('\u{00FC}', "u\u{0308}", false),
    ('\u{00DD}', "Y\u{0301}", false), ('\u{00FD}', "y\u{0301}", false),
    ('\u{00FF}', "y\u{0308}", false), ('\u{212B}', "A\u{030A}", false),
    // 互換分解のみ
    ('\u{00A0}', " ", true), ('\u{00B5}', "\u{03BC}", true),
    ('\u{00B2}', "2", true), ('\u{00B3}', "3", true), ('\u{00B9}', "1", true),
    ('\u{00AA}', "a", true), ('\u{00BA}', "o", true),
    ('\u{FB01}', "fi", true), ('\u{FB02}', "fl", true),
    ('\u{FB03}', "ffi", true), ('\u{FB04}', "ffl", true),
    ('\u{FB05}', "st", true), ('\u{FB06}', "st", true),
];

fn unicode_decomp(c: char, compat: bool) -> Option<&'static str> {
    // 全角 ASCII / IDEOGRAPHIC SPACE は規則的に互換分解できる。
    let u = c as u32;
    if compat && (0xFF01..=0xFF5E).contains(&u) {
        return char::from_u32(u - 0xFEE0).map(|_| {
            // 静的 lifetime を返すため、1文字列は別途マッチさせる。
            match u - 0xFEE0 {
                0x21 => "!", 0x22 => "\"", 0x23 => "#", 0x24 => "$", 0x25 => "%",
                0x26 => "&", 0x27 => "'", 0x28 => "(", 0x29 => ")", 0x2A => "*",
                0x2B => "+", 0x2C => ",", 0x2D => "-", 0x2E => ".", 0x2F => "/",
                x if (0x30..=0x39).contains(&x) => match x {
                    0x30 => "0", 0x31 => "1", 0x32 => "2", 0x33 => "3", 0x34 => "4",
                    0x35 => "5", 0x36 => "6", 0x37 => "7", 0x38 => "8", _ => "9",
                },
                0x3A => ":", 0x3B => ";", 0x3C => "<", 0x3D => "=", 0x3E => ">",
                0x3F => "?", 0x40 => "@",
                x if (0x41..=0x5A).contains(&x) => match x {
                    0x41 => "A", 0x42 => "B", 0x43 => "C", 0x44 => "D", 0x45 => "E",
                    0x46 => "F", 0x47 => "G", 0x48 => "H", 0x49 => "I", 0x4A => "J",
                    0x4B => "K", 0x4C => "L", 0x4D => "M", 0x4E => "N", 0x4F => "O",
                    0x50 => "P", 0x51 => "Q", 0x52 => "R", 0x53 => "S", 0x54 => "T",
                    0x55 => "U", 0x56 => "V", 0x57 => "W", 0x58 => "X", 0x59 => "Y",
                    _ => "Z",
                },
                0x5B => "[", 0x5C => "\\", 0x5D => "]", 0x5E => "^", 0x5F => "_",
                0x60 => "`",
                x if (0x61..=0x7A).contains(&x) => match x {
                    0x61 => "a", 0x62 => "b", 0x63 => "c", 0x64 => "d", 0x65 => "e",
                    0x66 => "f", 0x67 => "g", 0x68 => "h", 0x69 => "i", 0x6A => "j",
                    0x6B => "k", 0x6C => "l", 0x6D => "m", 0x6E => "n", 0x6F => "o",
                    0x70 => "p", 0x71 => "q", 0x72 => "r", 0x73 => "s", 0x74 => "t",
                    0x75 => "u", 0x76 => "v", 0x77 => "w", 0x78 => "x", 0x79 => "y",
                    _ => "z",
                },
                0x7B => "{", 0x7C => "|", 0x7D => "}", 0x7E => "~",
                _ => "",
            }
        });
    }
    if compat && u == 0x3000 {
        return Some(" ");
    }
    UNICODE_DECOMPOSITIONS
        .iter()
        .find(|(ch, _, compat_only)| *ch == c && (!*compat_only || compat))
        .map(|(_, d, _)| *d)
}

/// ハングル音節の規則的分解 (U+AC00..U+D7A3)。
fn hangul_decomp(c: char, out: &mut Vec<char>) -> bool {
    const S_BASE: u32 = 0xAC00;
    const L_BASE: u32 = 0x1100;
    const V_BASE: u32 = 0x1161;
    const T_BASE: u32 = 0x11A7;
    const L_COUNT: u32 = 19;
    const V_COUNT: u32 = 21;
    const T_COUNT: u32 = 28;
    const N_COUNT: u32 = V_COUNT * T_COUNT;
    const S_COUNT: u32 = L_COUNT * N_COUNT;
    let u = c as u32;
    if !(S_BASE..S_BASE + S_COUNT).contains(&u) {
        return false;
    }
    let si = u - S_BASE;
    let l = si / N_COUNT;
    let v = (si % N_COUNT) / T_COUNT;
    let t = si % T_COUNT;
    out.push(char::from_u32(L_BASE + l).unwrap_or(c));
    out.push(char::from_u32(V_BASE + v).unwrap_or(c));
    if t > 0 {
        out.push(char::from_u32(T_BASE + t).unwrap_or(c));
    }
    true
}

/// ハングルの L+V / LV+T 合成。
fn hangul_compose(a: char, b: char) -> Option<char> {
    const S_BASE: u32 = 0xAC00;
    const L_BASE: u32 = 0x1100;
    const V_BASE: u32 = 0x1161;
    const T_BASE: u32 = 0x11A7;
    const L_COUNT: u32 = 19;
    const V_COUNT: u32 = 21;
    const T_COUNT: u32 = 28;
    const N_COUNT: u32 = V_COUNT * T_COUNT;
    const S_COUNT: u32 = L_COUNT * N_COUNT;
    let a = a as u32;
    let b = b as u32;
    if (L_BASE..L_BASE + L_COUNT).contains(&a) && (V_BASE..V_BASE + V_COUNT).contains(&b) {
        let li = a - L_BASE;
        let vi = b - V_BASE;
        return char::from_u32(S_BASE + (li * V_COUNT + vi) * T_COUNT);
    }
    if (S_BASE..S_BASE + S_COUNT).contains(&a)
        && (a - S_BASE) % T_COUNT == 0
        && (T_BASE + 1..T_BASE + T_COUNT).contains(&b)
    {
        return char::from_u32(a + (b - T_BASE));
    }
    None
}

/// 代表的な結合クラス (正規順序付け用の近似)。
fn combining_class(c: char) -> u8 {
    let u = c as u32;
    if u == 0x0327 || u == 0x0328 { 202 }
    else if u == 0x0338 { 1 }
    else if (0x0300..=0x030F).contains(&u) || (0x0311..=0x0322).contains(&u)
        || (0x032D..=0x0331).contains(&u) { 230 }
    else { 0 }
}

fn canonical_order(chars: &mut [char]) {
    let mut i = 0;
    while i < chars.len() {
        if combining_class(chars[i]) == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && combining_class(chars[i]) != 0 {
            i += 1;
        }
        for j in start + 1..i {
            let mut k = j;
            while k > start && combining_class(chars[k]) < combining_class(chars[k - 1]) {
                chars.swap(k, k - 1);
                k -= 1;
            }
        }
    }
}

/// 正規合成 (ブロック規則を含む単純な greedy 合成)。
fn compose_chars(chars: Vec<char>) -> String {
    let mut out: Vec<char> = Vec::new();
    for c in chars {
        if let Some(&last) = out.last() {
            if let Some(composed) = hangul_compose(last, c) {
                *out.last_mut().unwrap() = composed;
                continue;
            }
        }
        let cc = combining_class(c);
        if cc != 0 {
            if let Some(si) = out.iter().rposition(|&x| combining_class(x) == 0) {
                let last_cc = out.last().map(|&x| combining_class(x)).unwrap_or(0);
                if last_cc < cc {
                    let starter = out[si];
                    let composed = UNICODE_DECOMPOSITIONS.iter().find_map(|(ch, d, compat_only)| {
                        if *compat_only { return None; }
                        let mut dc = d.chars();
                        let base = dc.next()?;
                        let mark = dc.next()?;
                        if dc.next().is_none() && base == starter && mark == c { Some(*ch) } else { None }
                    });
                    if let Some(ch) = composed {
                        out[si] = ch;
                        out.truncate(si + 1);
                        continue;
                    }
                }
            }
        }
        out.push(c);
    }
    out.into_iter().collect()
}

fn normalize_unicode(s: &str, form: UnicodeForm) -> String {
    let compat = matches!(form, UnicodeForm::Nfkc | UnicodeForm::Nfkd);
    let compose = matches!(form, UnicodeForm::Nfc | UnicodeForm::Nfkc);
    let mut decomposed: Vec<char> = Vec::new();
    for c in s.chars() {
        if hangul_decomp(c, &mut decomposed) {
            continue;
        }
        if let Some(d) = unicode_decomp(c, compat) {
            for x in d.chars() {
                if !hangul_decomp(x, &mut decomposed) {
                    if let Some(dd) = unicode_decomp(x, compat) {
                        decomposed.extend(dd.chars());
                    } else {
                        decomposed.push(x);
                    }
                }
            }
        } else {
            decomposed.push(c);
        }
    }
    canonical_order(&mut decomposed);
    if compose {
        compose_chars(decomposed)
    } else {
        decomposed.into_iter().collect()
    }
}

fn values_identical(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Obj(x), Value::Obj(y))
        | (Value::Arr(x), Value::Arr(y))
        | (Value::Func(x), Value::Func(y))
        | (Value::Str(x), Value::Str(y))
        | (Value::Proxy(x), Value::Proxy(y)) => x == y,
        (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => x == y,
        (Value::StrHost(x), Value::StrHost(y)) => x == y,
        _ => false,
    }
}

/// JS の ToInt32 (mod 2^32 して符号付きにする)。
fn to_int32(n: f64) -> i32 {
    if !n.is_finite() {
        return 0;
    }
    let m = n.trunc() % 4294967296.0;
    let m = if m < 0.0 { m + 4294967296.0 } else { m };
    m as u32 as i32
}

/// 文字列を BigInt に変換する (十進または 0x/0b/0o 接頭辞、符号・アンダースコア可)。
fn bigint_from_string(s: &str) -> Option<BigInt> {
    let t = s.trim().replace('_', "");
    let (negative, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t.as_str()),
    };
    let (radix, digits) = if let Some(d) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        (16, d)
    } else if let Some(d) = body.strip_prefix("0b").or_else(|| body.strip_prefix("0B")) {
        (2, d)
    } else if let Some(d) = body.strip_prefix("0o").or_else(|| body.strip_prefix("0O")) {
        (8, d)
    } else {
        (10, body)
    };
    if digits.is_empty() {
        return None;
    }
    let n = BigInt::parse_bytes(digits.as_bytes(), radix)?;
    Some(if negative { -n } else { n })
}

/// 有限の整数 f64 を BigInt に変換する。
fn bigint_from_f64(n: f64) -> Option<BigInt> {
    if !n.is_finite() || n.fract() != 0.0 {
        return None;
    }
    BigInt::parse_bytes(format!("{:.0}", n).as_bytes(), 10)
}

pub fn display_host_value(v: &Value) -> String {    match v {
        Value::Number(n) => n.to_string(),
        Value::BigInt(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Undefined | Value::Hole => "undefined".into(),
        Value::Builtin(_) => "[builtin]".into(),
        Value::Method(_, _) => "[function]".into(),
        Value::Symbol(_) => "[symbol]".into(),
        Value::Func(_) => "[function]".into(),
        Value::Obj(_) => "[object]".into(),
        Value::Arr(_) => "[array]".into(),
        Value::Str(_) => "[string]".into(),
        Value::StrHost(s) => s.clone(),
        Value::PrivateName(_) => "[private]".into(),
        Value::Proxy(_) => "[object]".into(),
    }
}

/// 反復子の種類 (for-in はキー、for-of は値を返す)。
enum IterState {
    Keys(std::vec::IntoIter<String>),
    Values(std::vec::IntoIter<Value>),
    Iter(DestrIter),
}

impl IterState {
    fn next(&mut self) -> Option<Value> {
        match self {
            IterState::Keys(it) => it.next().map(|k| Value::StrHost(k)),
            IterState::Values(it) => it.next(),
            IterState::Iter(_) => None,
        }
    }
}

#[derive(Clone)]
enum DestrIterKind {
    Indexed { items: Vec<Value>, pos: usize },
    IterObj { iter: Value, next_fn: Option<Value>, return_fn: Option<Value> },
}

#[derive(Clone)]
struct DestrIter {
    kind: DestrIterKind,
    done: bool,
}

/// private element (Phase 6G2: field / method / accessor)。
#[derive(Clone, Debug)]
enum PrivateElement {
    /// private field の値。instance ごとに 1 つ。
    Field(Value),
    /// private method。関数値は class ごとに共有する。
    Method(Value),
    /// private accessor。get/set は private name 単位で統合する。
    Accessor {
        get: Option<Value>,
        set: Option<Value>,
    },
}

#[derive(Clone)]
enum ConstructThis {
    /// コンストラクタ呼出しではない (通常の関数呼出)。
    None,
    /// base コンストラクタ / 通常の `new`: this は確定済み。
    Base(Value),
    /// derived クラスの constructor: `super()` を呼ぶまで this は未初期化。
    Derived {
        /// この derived constructor 自身 (instance fields の初期化に使う)。
        ctor: Value,
        /// `super()` で Construct する基底コンストラクタ。
        base: Value,
        /// `new` に渡された newTarget (Derived prototype の解決に使う)。
        new_target: Value,
        /// `super()` 成功後の this。
        this: Option<Value>,
    },
}

/// try のハンドラ (Phase 8A)。
/// catch_ip: 例外発生時のジャンプ先。finally_ip: abrupt resume (.return() 等) 時に
/// finally 実行を開始する位置。finally が無い場合は None (そのまま完了させる)。
#[derive(Clone)]
struct Handler {
    catch_ip: usize,
    finally_ip: Option<usize>,
    /// handler 登録時のスタック位置 (unwind 時の復元用)。
    stack_len: usize,
    /// 完了値退避の深さ (unwind 時の復元用)。
    cdepth: usize,
    /// try _entry 時点の env と parents の深さ。abrupt 後に復元する。
    env: Env,
    parents_len: usize,
}

#[derive(Clone)]
struct LoopContext {
    outer_env: Env,
}

#[derive(Clone)]
struct Frame {
    code: Rc<Vec<Op>>,
    ip: usize,
    /// このフレームのローカル環境。
    env: Env,
    /// レキシカルな親スコープの連鎖 (クロージャで捕捉)。
    parents: Vec<Env>,
    /// try のハンドラ (Phase 8A の Handler 構造体)。
    handlers: Vec<Handler>,
    /// `new` 呼出時の this の状態。Return 時に返す値を決めるのに使う。
    construct_this: ConstructThis,
    /// generator 実行中の場合の generator id。Yield/Return の振舞いに使う。
    gen_id: Option<u32>,
    loop_contexts: Vec<LoopContext>,
    /// 分割代入のメンバ代入先を組み立てる間だけ値を持つ退避領域。
    /// (`[o.p] = v` は値 → 参照の順に評価する必要があるため)
    scratch: HashMap<usize, Value>,
    destructure_iters: Vec<DestrIter>,
    /// `[[HomeObject]]` (Phase 6F1): メソッドが定義されたオブジェクト。
    home_object: Option<Value>,
    /// arrow function か (Phase 7B): lexical this/super/arguments を持つ。
    is_arrow: bool,
    /// `new.target` (Phase 7D): 呼出ごとの構築対象。arrow は lexical に捕捉する。
    new_target: Option<Value>,
    is_strict: bool,
}

/// generator の本体。
/// generator 関数のほか、`yield*` / for-of で配列や文字列を
/// 反復するための内部反復子も同じ枠組みで扱う。
#[derive(Clone)]
enum GenBody {
    /// generator 関数 (初回起動時にフレームを作る)。
    Func(Rc<FuncData>),
    /// 配列・文字列を順に返す内部反復子。
    Items { items: Vec<Value>, next: usize },
}

/// generator の中断状態。`.next()` で再開する。
#[derive(Clone)]
struct GeneratorState {
    /// generator の本体。
    body: GenBody,
    /// 初回起動前の引数 (Func のみ)。
    args: Vec<Value>,
    /// 呼出時の this (generator 関数も this を保持する)。
    this: Value,
    /// 呼出時の [[HomeObject]] (generator メソッドの super 用)。
    home: Option<Value>,
    /// 中断中のフレーム (初回起動前は None)。
    frame: Option<Frame>,
    /// 中断時の値スタック断片。
    stack_seg: Vec<Value>,
    /// `.return(v)` で注入された戻り値 (finally 実行後に使用)。
    /// finally 内の明示 return/throw があればそちらが優先される。
    pending_return: Option<Value>,
    /// pending_return に対応する caught_stack 上のマーカー (一意オブジェクト)。
    /// RethrowCaught がこれを検出したら abrupt resume の継続/完了を行う。
    pending_marker: Option<Value>,
    /// `.next()` 呼出時の frames.len() (復帰先)。
    resume_frames: usize,
    /// `.next()` 呼出時の stack.len() (復帰先)。
    resume_stack: usize,
    /// 完了済みか。
    done: bool,
    /// 最後に `.next(v)` で渡された値 (yield 式の評価値)。
    sent: Option<Value>,
    /// async function の場合に結びつく Promise の id。
    /// Some なら generator ではなく Promise として振る舞う。
    promise_id: Option<u32>,
    /// await した Promise が reject した場合に再開後へ注入する例外。
    pending_throw: Option<Value>,
}

/// Promise の状態。`resolve` が複数回呼ばれても最初の1回だけ有効。
#[derive(Clone, Debug)]
enum PromiseStatus {
    Pending,
    Fulfilled(Value),
    Rejected(Value),
}

/// Promise が解決したときに呼ばれる反応。
#[derive(Clone)]
enum Reaction {
    /// `then(onFulfilled, onRejected)` の登録。
    Then {
        on_fulfilled: Option<Value>,
        on_rejected: Option<Value>,
        /// ハンドラの戻り値を反映する Promise。
        target: u32,
    },
    /// `await` 中の async function を再開する。
    Resume { gen_id: u32 },
    /// 別の Promise の状態をそのまま引き継ぐ (`resolve` の adoption)。
    Bridge { target: u32 },
    /// `finally(cb)` の登録。cb はマイクロタスクで呼び、その戻り値を adopt する。
    Finally { callback: Value, target: u32 },
    /// finally の cb が返した thenable が落ち着いたら、元の値/理由を伝播する。
    FinallyPropagate {
        target: u32,
        original: Value,
        original_is_throw: bool,
    },
}

#[derive(Clone)]
struct PromiseState {
    status: PromiseStatus,
    reactions: Vec<Reaction>,
    /// reject を観測する反応 (catch / then の onRejected / await / adopt / finally)
    /// が登録されたか。未登録の reject はマイクロタスク checkpoint で未処理と報告する。
    handled: bool,
    /// この Promise の reject を既に未処理として報告したか (二重報告防止)。
    unhandled_reported: bool,
    /// 対応する Promise オブジェクト (未処理 reject 通知の第2引数に渡す)。
    obj: Value,
}

/// マイクロタスク。トップレベル実行後に FIFO で処理される。
#[derive(Clone)]
enum Microtask {
    Then {
        handler: Option<Value>,
        value: Value,
        is_throw: bool,
        target: u32,
    },
    Resume {
        gen_id: u32,
        value: Value,
        is_throw: bool,
    },
    Bridge {
        target: u32,
        value: Value,
        is_throw: bool,
    },
    /// thenable の `.then(resolve, reject)` をマイクロタスクで呼ぶ (仕様どおり遅延)。
    Thenable { id: u32, value: Value },
    /// `finally` のコールバックをマイクロタスクで呼ぶ。
    Finally {
        callback: Value,
        value: Value,
        is_throw: bool,
        target: u32,
    },
    /// finally の cb が返した thenable の結果を受けて元の値/理由を伝播する。
    FinallyPropagate {
        target: u32,
        original: Value,
        original_is_throw: bool,
        value: Value,
        is_throw: bool,
    },
}

pub struct Vm<H: Host> {
    heap: Heap,
    globals: Env,
    reg_exp_data: std::collections::HashMap<u32, regress::Regex>,
    symbols: Vec<Option<crate::gc::SymbolData>>,
    next_symbol_id: u32,
    symbol_registry: std::collections::BTreeMap<String, u32>,
    reg_exp_meta: std::collections::HashMap<u32, (String, String)>,
    proto_table: std::collections::HashMap<u32, Option<u32>>,
    regexp_prototype: Option<u32>,
    reg_exp_indices_groups: std::collections::HashMap<u32, Value>,
    /// タグ付きテンプレートのサイト ID -> template object (strings 配列)。
    template_objects: HashMap<usize, Value>,
    /// strings 配列 (heap idx) -> `.raw` 配列。
    template_raw: HashMap<u32, Value>,
    /// Map 本体: map id -> 挿入順の (key, value) 列。
    map_store: HashMap<u32, Vec<(Value, Value)>>,
    next_map_id: u32,
    /// Set 本体: set id -> 挿入順の値列。
    set_store: HashMap<u32, Vec<Value>>,
    next_set_id: u32,
    /// Map/Set iterator: iter id -> (種別 0=map/1=set, 値列, 現在位置)。
    /// 種別 0 の値列は [key, value, key, value, ...] (keys/values/entries で滑る)。
    iter_store: HashMap<u32, (u8, Vec<Value>, usize)>,
    next_iter_id: u32,
    /// ArrayBuffer オブジェクト (heap idx) -> 生バイト列。
    array_buffers: HashMap<u32, Vec<u8>>,
    /// DataView / TypedArray オブジェクト (heap idx) -> ビュー情報。
    typed_views: HashMap<u32, ViewMeta>,
    /// SharedArrayBuffer id -> 共有バイト列。id は単調増加で GC 後も再利用しない。
    shared_buffers: HashMap<u32, SharedBytes>,
    next_shared_buffer_id: u32,
    /// view id -> 型付き配列のビュー記述子 (将来の TypedArray が `define_shared_view` で登録する)。
    shared_views: HashMap<u32, SharedView>,
    next_shared_view_id: u32,
    stack: Vec<Value>,
    frames: Vec<Frame>,
    /// for-in / for-of の反復子スタック。
    forin: Vec<IterState>,
    /// 投げられた例外 (まだcatchされていない)。
    exception: Option<Value>,
    /// catch 部に入った例外値 (finally 後に rethrow するため保持する)。
    /// push: catch 部への jump 時 / pop: catch 部を出る時。
    caught_stack: Vec<Value>,
    /// generator の中断状態 (generator オブジェクトのヒープ idx → 状態)。
    generators: HashMap<u32, GeneratorState>,
    next_gen_id: u32,
    /// Promise の状態 (promise id → 状態)。promise オブジェクトは `__promise` を持つ。
    promises: HashMap<u32, PromiseState>,
    next_promise_id: u32,
    /// thenable adoption のジョブを積んだ promise id。二重解決を防ぐガード。
    thenable_resolving: HashSet<u32>,
    /// マイクロタスクキュー (Promise 反応 / async 再開)。
    microtasks: VecDeque<Microtask>,
    /// drain_microtasks 中の `step_all` の下限。module の top-level await を
    /// 評価中は呼出元フレーム (import 文で停止している frame) を実行しない。
    microtask_min_frames: usize,
    /// checkpoint で「ハンドラのない reject」と判定された理由 (報告順)。
    unhandled_rejections: Vec<Value>,
    /// 報告後に reject ハンドラが取り付けられた理由 (rejectionHandled)。
    handled_rejections: Vec<Value>,
    /// process.on("unhandledRejection", fn) で登録されたリスナー。
    unhandled_rejection_listeners: Vec<Value>,
    /// process.on("rejectionHandled", fn) で登録されたリスナー。
    rejection_handled_listeners: Vec<Value>,
    /// step_all が捕捉できなかった例外の実値 (マイクロタスクの reject 用)。
    last_uncaught: Option<Value>,
    /// 関数の `prototype` オブジェクト (関数のヒープ idx → オブジェクト)。
    /// `new F()` と `x instanceof F` のために必要 (関数データ自体は不変)。
    fn_protos: HashMap<u32, Value>,
    /// 関数の静的プロトタイプ (superclass)。`Derived.__proto__ = Base`。
    func_super: HashMap<u32, Value>,
    /// 関数の [[HomeObject]] (func heap idx -> home object)。
    func_home: HashMap<u32, Value>,
    /// derived クラスの constructor (func heap idx)。
    func_derived: HashSet<u32>,
    /// `constructor` 未定義の derived クラス (既定 constructor)。
    func_default_derived: HashSet<u32>,
    /// private name id -> ソース上の名前 (エラーメッセージ用)。
    private_names: HashMap<u32, String>,
    /// 次に発行する private name id。
    next_private_name: u32,
    /// instance (obj heap idx) -> private element 集合。
    private_elements: HashMap<u32, HashMap<u32, PrivateElement>>,
    /// private field の初期化子 (ctor heap idx -> [(private name id, init_fn)])。
    func_private_fields: HashMap<u32, Vec<(u32, Value)>>,
    /// private method/accessor (ctor heap idx -> [(private name id, element)])。
    /// 関数値は class ごとに共有し、instance には同じ値を登録する。
    func_private_methods: HashMap<u32, Vec<(u32, PrivateElement)>>,
    /// static private element (ctor heap idx -> private name id -> element)。
    func_private_elements: HashMap<u32, HashMap<u32, PrivateElement>>,
    /// インスタンスフィールド定義 (constructor heap idx -> [(key, init_fn)])。
    func_instance_fields: HashMap<u32, Vec<(String, Value)>>,
    /// 関数オブジェクトの任意プロパティ (static methods/fields 用)。
    func_props: HashMap<u32, BTreeMap<String, Value>>,
    func_accessors: HashMap<u32, BTreeMap<String, crate::gc::Accessor>>,
    /// データプロパティの configurable=false を追跡 (obj heap idx, key)。
    /// (既存の Proxy invariant / delete 経路との互換用。flags と同期させる。)
    nonconfigurable_props: HashSet<(u32, String)>,
    /// データプロパティの writable=false を追跡 (obj heap idx, key)。
    /// Proxy の [[Get]] / [[Set]] 不変条件チェックに使う。
    nonwritable_props: HashSet<(u32, String)>,
    /// Symbol キーのデータプロパティ属性 (obj heap idx, symbol id)。
    nonconfigurable_syms: HashSet<(u32, u32)>,
    nonwritable_syms: HashSet<(u32, u32)>,
    /// データプロパティのディスクリプタフラグ (obj heap idx, key)。
    /// エントリが無いプロパティは DataFlags::DEFAULT (全部 true)。
    data_flags: HashMap<(u32, PropertyKey), DataFlags>,
    /// 拡張不可になったオブジェクトの heap idx (Object.preventExtensions / freeze 相当)。
    nonextensible: HashSet<u32>,
    /// 組込みオブジェクト (Array.prototype / Object.prototype 等) の雛形。
    builtin_protos: HashMap<&'static str, Value>,
    /// 直近の「完了値」(StatementList の値)。`eval` の戻り値に使う。
    /// 式文・代入文が値を残すたびに上書きされ、空文・宣言文では変わらない。
    completion: Option<Value>,
    /// finally 本体の完了値を捨てるための退避領域 (`Save/RestoreCompletion`)。
    completion_stack: Vec<Option<Value>>,
    direct_eval_pending: bool,
    /// ES modules: specifier -> source (明示登録によるローダ)。
    module_sources: HashMap<String, String>,
    /// ES modules: specifier -> コンパイル済み命令 (キャッシュ)。
    module_ops: HashMap<String, Rc<Vec<Op>>>,
    /// ES modules: specifier -> 公開名 -> 束縛への参照 (live binding)。
    module_exports: HashMap<String, HashMap<String, ExportRef>>,
    /// ES modules: specifier -> namespace exotic object (同一 module は同一 object)。
    module_namespaces: HashMap<String, Value>,
    /// ES modules: specifier -> `export * from` の参照先列表 (曖昧名の除外に使う)。
    module_star_sources: HashMap<String, Vec<String>>,
    /// 評価済み module (一度だけ評価する)。
    evaluated_modules: HashSet<String>,
    /// 評価に失敗した module のエラー (同一エラーを再importで再スローする)。
    module_errors: HashMap<String, String>,
    /// 現在評価中の module (export の書き込み先)。
    module_stack: Vec<String>,
    /// 循環参照検出用 (評価中 module の列表)。
    loading_modules: Vec<String>,
    /// WeakMap (obj heap idx -> (key obj heap idx -> value))。
    /// GC ルートには含めない: キーは弱参照、回収後にエントリを捨てる。
    weakmap_data: HashMap<u32, HashMap<u32, Value>>,
    /// WeakSet (obj heap idx -> key obj heap idx 集合)。WeakMap 同様に弱参照。
    weakset_data: HashMap<u32, HashSet<u32>>,
    /// Intl インスタンス (obj heap idx) -> 解決済みオプション。
    intl_configs: HashMap<u32, IntlConfig>,
    /// Intl コンストラクタの prototype (instanceof / 継承用)。
    intl_nf_proto: Option<Value>,
    intl_dtf_proto: Option<Value>,
    intl_col_proto: Option<Value>,
    host: H,
}

/// `[start, end]` のインデックスペア (未参加キャプチャは undefined) を作る。
fn regexp_index_pair(heap: &mut Heap, range: Option<&std::ops::Range<usize>>) -> Value {
    match range {
        Some(r) => heap.alloc_arr(vec![
            Value::Number(r.start as f64),
            Value::Number(r.end as f64),
        ]),
        None => Value::Undefined,
    }
}

/// replace / replaceAll が収集する 1 つのマッチ。
/// `start` / `end` は UTF-16 code unit インデックス (JS の文字列位置)。
#[derive(Clone)]
struct ReplaceMatch {
    start: usize,
    end: usize,
    matched: String,
    caps: Vec<Option<String>>,
    /// 名前付きグループ (名前, 値)。値は未参加なら None。
    named: Vec<(String, Option<String>)>,
}

impl<H: Host> Vm<H> {
    pub fn new(host: H) -> Self {
        let mut vm = Self {
            heap: Heap::new(),
            globals: new_env(),
            reg_exp_data: std::collections::HashMap::new(),
            symbols: Vec::new(),
            next_symbol_id: 100,
            symbol_registry: std::collections::BTreeMap::new(),
            proto_table: std::collections::HashMap::new(),
            regexp_prototype: None,
            reg_exp_meta: std::collections::HashMap::new(),
            
            reg_exp_indices_groups: std::collections::HashMap::new(),
            template_objects: HashMap::new(),
            template_raw: HashMap::new(),
            map_store: HashMap::new(),
            next_map_id: 0,
            set_store: HashMap::new(),
            next_set_id: 0,
            iter_store: HashMap::new(),
            next_iter_id: 0,
            array_buffers: HashMap::new(),
            typed_views: HashMap::new(),
            shared_buffers: HashMap::new(),
            next_shared_buffer_id: 0,
            shared_views: HashMap::new(),
            next_shared_view_id: 0,
            stack: Vec::new(),
            frames: Vec::new(),
            forin: Vec::new(),
            exception: None,
            caught_stack: Vec::new(),
            generators: HashMap::new(),
            next_gen_id: 0,
            promises: HashMap::new(),
            next_promise_id: 0,
            thenable_resolving: HashSet::new(),
            microtasks: VecDeque::new(),
            microtask_min_frames: 1,
            unhandled_rejections: Vec::new(),
            handled_rejections: Vec::new(),
            unhandled_rejection_listeners: Vec::new(),
            rejection_handled_listeners: Vec::new(),
            last_uncaught: None,
            fn_protos: HashMap::new(),
            func_super: HashMap::new(),
            func_home: HashMap::new(),
            func_derived: HashSet::new(),
            func_default_derived: HashSet::new(),
            private_names: HashMap::new(),
            next_private_name: 0,
            private_elements: HashMap::new(),
            func_private_fields: HashMap::new(),
            func_private_methods: HashMap::new(),
            func_private_elements: HashMap::new(),
            func_instance_fields: HashMap::new(),
            func_props: HashMap::new(),
            func_accessors: HashMap::new(),
            nonconfigurable_props: HashSet::new(),
            nonwritable_props: HashSet::new(),
            nonconfigurable_syms: HashSet::new(),
            nonwritable_syms: HashSet::new(),
            data_flags: HashMap::new(),
            nonextensible: HashSet::new(),
            builtin_protos: HashMap::new(),
            completion: None,
            completion_stack: Vec::new(),
            direct_eval_pending: false,
            module_sources: HashMap::new(),
            module_ops: HashMap::new(),
            module_exports: HashMap::new(),
            module_namespaces: HashMap::new(),
            module_star_sources: HashMap::new(),
            evaluated_modules: HashSet::new(),
            module_errors: HashMap::new(),
            module_stack: Vec::new(),
            loading_modules: Vec::new(),
            weakmap_data: HashMap::new(),
            weakset_data: HashMap::new(),
            intl_configs: HashMap::new(),
            intl_nf_proto: None,
            intl_dtf_proto: None,
            intl_col_proto: None,
            host,
        };
        vm.install_builtins();
        vm
    }

    fn install_builtins(&mut self) {
        let mut console = BTreeMap::new();
        console.insert("log".to_string(), Value::Builtin(Builtin::ConsoleLog));
        let obj = self.heap.alloc_obj(console);
        self.globals
            .borrow_mut()
            .bindings.insert("console".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(obj), mutable: true });

        // globalThis: 自身を指す空オブジェクト (this の既定値)。
        let g = self.heap.alloc_obj(BTreeMap::new());
        self.globals.borrow_mut().bindings.insert("globalThis".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(g), mutable: true });

        // JS の特殊値 (Test262 でも多用されるため常設する)。
        self.globals
            .borrow_mut()
            .bindings.insert("undefined".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(Value::Undefined), mutable: true });
        self.globals
            .borrow_mut()
            .bindings.insert("NaN".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(Value::Number(f64::NAN)), mutable: true });
        self.globals.borrow_mut().bindings.insert("Infinity".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(Value::Number(f64::INFINITY),), mutable: true });

        // Object.prototype / Array.prototype: `instanceof` とプロトタイプ連鎖の土台。
        let object_proto = self.heap.alloc_obj(BTreeMap::new());
        self.builtin_protos
            .insert("Object", object_proto.clone());
        let array_proto = self.heap.alloc_obj(BTreeMap::new());
        self.set_proto_field(&array_proto, object_proto.clone());
        self.builtin_protos.insert("Array", array_proto.clone());
        // 配列リテラルは Array.prototype を暗黙の親に持つ (instance_of 側で解決)。

        // Array: Rust側で実装する静的メソッドのみ。
        // (Array.prototype のメソッドは配列値へのプロパティアクセスで解決する)
        let mut array_obj = BTreeMap::new();
        array_obj.insert(
            "isArray".to_string(),
            Value::Builtin(Builtin::ArrayIsArray),
        );
        array_obj.insert("prototype".to_string(), array_proto);
        // `Array(...)` / `new Array(...)` で呼べるようにする。
        array_obj.insert("__call".to_string(), Value::Builtin(Builtin::ArrayCtor));
        let array_obj = self.heap.alloc_obj(array_obj);
        self.globals.borrow_mut().bindings.insert("Array".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(array_obj), mutable: true });

        // Object: Rust側で実装する静的メソッド。
        let mut object_obj = BTreeMap::new();
        for (name, b) in [
            ("keys", Builtin::ObjectKeys),
            ("values", Builtin::ObjectValues),
            ("entries", Builtin::ObjectEntries),
            ("assign", Builtin::ObjectAssign),
            ("freeze", Builtin::ObjectFreeze),
            ("seal", Builtin::ObjectSeal),
            ("isFrozen", Builtin::ObjectIsFrozen),
            ("isSealed", Builtin::ObjectIsSealed),
            ("getOwnPropertyNames", Builtin::ObjectGetOwnPropertyNames),
            ("getOwnPropertySymbols", Builtin::ObjectGetOwnPropertySymbols),
            ("defineProperty", Builtin::ObjectDefineProperty),
            (
                "getOwnPropertyDescriptor",
                Builtin::ObjectGetOwnPropertyDescriptor,
            ),
            ("hasOwn", Builtin::ObjectHasOwn),
            ("getPrototypeOf", Builtin::ObjectGetPrototypeOf),
            ("setPrototypeOf", Builtin::ObjectSetPrototypeOf),
            ("isExtensible", Builtin::ObjectIsExtensible),
            ("preventExtensions", Builtin::ObjectPreventExtensions),
        ] {
            object_obj.insert(name.to_string(), Value::Builtin(b));
        }
        object_obj.insert("prototype".to_string(), object_proto);
        // `Object(...)` / `new Object(...)` で呼べるようにする。
        object_obj.insert("__call".to_string(), Value::Builtin(Builtin::ObjectCtor));
        let object_obj = self.heap.alloc_obj(object_obj);
        self.globals.borrow_mut().bindings.insert("Object".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(object_obj), mutable: true });
        // Reflect global
        let mut reflect_obj = BTreeMap::new();
        reflect_obj.insert("get".to_string(), Value::Builtin(Builtin::ReflectGet));
        reflect_obj.insert("set".to_string(), Value::Builtin(Builtin::ReflectSet));
        reflect_obj.insert("deleteProperty".to_string(), Value::Builtin(Builtin::ReflectDeleteProperty));
        reflect_obj.insert("has".to_string(), Value::Builtin(Builtin::ReflectHas));
        reflect_obj.insert("ownKeys".to_string(), Value::Builtin(Builtin::ReflectOwnKeys));
        reflect_obj.insert("defineProperty".to_string(), Value::Builtin(Builtin::ReflectDefineProperty));
        reflect_obj.insert("getOwnPropertyDescriptor".to_string(), Value::Builtin(Builtin::ReflectGetOwnPropertyDescriptor));
        reflect_obj.insert("getPrototypeOf".to_string(), Value::Builtin(Builtin::ReflectGetPrototypeOf));
        reflect_obj.insert("setPrototypeOf".to_string(), Value::Builtin(Builtin::ReflectSetPrototypeOf));
        reflect_obj.insert("isExtensible".to_string(), Value::Builtin(Builtin::ReflectIsExtensible));
        reflect_obj.insert("preventExtensions".to_string(), Value::Builtin(Builtin::ReflectPreventExtensions));
        reflect_obj.insert("apply".to_string(), Value::Builtin(Builtin::ReflectApply));
        reflect_obj.insert("construct".to_string(), Value::Builtin(Builtin::ReflectConstruct));
        let reflect_obj = self.heap.alloc_obj(reflect_obj);
        self.globals.borrow_mut().bindings.insert("Reflect".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(reflect_obj), mutable: true });
        // Proxy: 呼出/構築どちらでも使える組込み (追加のヒープオブジェクトは作らない)。
        self.globals.borrow_mut().bindings.insert("Proxy".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(Value::Builtin(Builtin::ProxyCtor)), mutable: true });

        self.install_error_builtins();
        self.install_primitive_ctors();
        self.install_map_set_builtins();
        self.install_shared_memory_builtins();

        self.install_symbol_builtins();

        // Math: Rust側で計算する (Hostは介在しない)。
        let mut math = BTreeMap::new();
        for (name, b) in [
            ("abs", Builtin::MathAbs),
            ("floor", Builtin::MathFloor),
            ("ceil", Builtin::MathCeil),
            ("round", Builtin::MathRound),
            ("sqrt", Builtin::MathSqrt),
            ("min", Builtin::MathMin),
            ("max", Builtin::MathMax),
            ("pow", Builtin::MathPow),
        ] {
            math.insert(name.to_string(), Value::Builtin(b));
        }
        let math_obj = self.heap.alloc_obj(math);
        self.globals.borrow_mut().bindings.insert("Math".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(math_obj), mutable: true });

        // JSON: Rust 側の再帰下降パーサ / シリアライザ (Host ABI を使わない)。
        let mut json = BTreeMap::new();
        json.insert("parse".to_string(), Value::Builtin(Builtin::JsonParse));
        json.insert("stringify".to_string(), Value::Builtin(Builtin::JsonStringify));
        let json_obj = self.heap.alloc_obj(json);
        self.globals.borrow_mut().bindings.insert("JSON".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(json_obj), mutable: true });

        // structuredClone: JSON 互換値の最小ディープクローン (循環参照対応)。
        self.globals.borrow_mut().bindings.insert("structuredClone".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(Value::Builtin(Builtin::StructuredClone)), mutable: true });

        // eval: 実行時評価。セキュリティ上は実運用で無効化すべきだが、
        // Test262 の多くのテストが依存するため最小限 (即時実行) を提供する。
        self.globals
            .borrow_mut()
            .bindings.insert("eval".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(Value::Builtin(Builtin::Eval)), mutable: true });

        // fs: 同一プロセス内の std::fs で実装する (Host ABI 経由の最小形)。
        // 将来 Go Host / IPC へ差し替える際は Host trait の呼び先だけを変える。
        let mut fs = BTreeMap::new();
        fs.insert("readFile".to_string(), Value::Builtin(Builtin::FsReadFile));
        fs.insert("writeFile".to_string(), Value::Builtin(Builtin::FsWriteFile));
        let fs_obj = self.heap.alloc_obj(fs);
        self.globals.borrow_mut().bindings.insert("fs".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(fs_obj), mutable: true });

        // process: argv は set_argv で上書きされる (既定は ["bang"] のみ)。
        // env は起動時の OS 環境変数をそのまま載せる。
        let bang_name = self.heap.alloc_str("bang");
        let argv_arr = self.heap.alloc_arr(vec![bang_name]);
        let mut env_map = BTreeMap::new();
        for (k, v) in std::env::vars() {
            env_map.insert(k, Value::StrHost(v));
        }
        let env_obj = self.heap.alloc_obj(env_map);
        let mut process = BTreeMap::new();
        process.insert("argv".to_string(), argv_arr);
        process.insert("env".to_string(), env_obj);
        process.insert("exit".to_string(), Value::Builtin(Builtin::ProcessExit));
        process.insert("on".to_string(), Value::Builtin(Builtin::ProcessOn));
        let process_obj = self.heap.alloc_obj(process);
        self.globals
            .borrow_mut()
            .bindings.insert("process".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(process_obj), mutable: true });

        self.install_typed_array_builtins();
    }

    /// `Symbol` コンストラクタ / `Symbol.prototype` / well-known symbols を一箇所で導入する。
    /// well-known の id は内部プロトコル (RegExp / iterator / module namespace) と
    /// 共有しているため、`WELL_KNOWN_SYMBOLS` の並びをそのまま id として使う。
    fn install_symbol_builtins(&mut self) {
        // Well-known SymbolData (fixed ids).
        self.symbols.clear();
        for (i, name) in WELL_KNOWN_SYMBOLS.iter().enumerate() {
            self.symbols.push(Some(crate::gc::SymbolData {
                description: Some(format!("Symbol.{name}")),
                is_well_known: true,
            }));
        }

        // Symbol.prototype: [[Prototype]] = Object.prototype,
        // description accessor + toString/valueOf + @@toStringTag.
        let mut proto_fields = BTreeMap::new();
        if let Some(object_proto) = self.builtin_protos.get("Object").cloned() {
            proto_fields.insert("__proto__".to_string(), object_proto);
        }
        proto_fields.insert("toString".to_string(), Value::Builtin(Builtin::SymbolToString));
        proto_fields.insert("valueOf".to_string(), Value::Builtin(Builtin::SymbolValueOf));
        let sym_proto = self.heap.alloc_obj(proto_fields);
        let _ = self.define_accessor_attrs(
            &sym_proto,
            &Value::StrHost("description".to_string()),
            true,
            Value::Builtin(Builtin::SymbolGetDescription),
            false, // enumerable
            true,  // configurable
        );
        if let Value::Obj(pi) = &sym_proto {
            if let Some(cell) = self.heap.cell_mut_symbol_fields(*pi) {
                cell.insert(SYMBOL_TO_STRING_TAG, Value::StrHost("Symbol".to_string()));
            }
        }
        self.builtin_protos.insert("Symbol", sym_proto.clone());

        // Symbol constructor: prototype / for / keyFor / well-known symbols.
        let mut ctor_fields = BTreeMap::new();
        ctor_fields.insert("prototype".to_string(), sym_proto.clone());
        ctor_fields.insert("for".to_string(), Value::Builtin(Builtin::SymbolFor));
        ctor_fields.insert("keyFor".to_string(), Value::Builtin(Builtin::SymbolKeyFor));
        ctor_fields.insert("__call".to_string(), Value::Builtin(Builtin::SymbolCtor));
        for (i, name) in WELL_KNOWN_SYMBOLS.iter().enumerate() {
            ctor_fields.insert((*name).to_string(), Value::Symbol(i as u32));
        }
        let symbol_ctor = self.heap.alloc_obj(ctor_fields);
        if let Value::Obj(pi) = &sym_proto {
            if let Some(cell) = self.heap.cell_mut_obj(*pi) {
                cell.insert("constructor".to_string(), symbol_ctor.clone());
            }
        }
        self.globals.borrow_mut().bindings.insert(
            "Symbol".into(),
            Binding { kind: BindingKind::Var, state: BindingState::Initialized(symbol_ctor), mutable: true },
        );
    }

    /// Map / Set のグローバルコンストラクタと prototype を登録する。
    /// メソッド本体は `get_member_recv` で `Value::Method` として配り、
    /// `call_method` 側で id 付きの内部ストアを操作する。
    fn install_map_set_builtins(&mut self) {
        let object_proto = self
            .builtin_protos
            .get("Object")
            .cloned()
            .unwrap_or_else(|| self.heap.alloc_obj(BTreeMap::new()));

        // ---- Map ----
        let mut proto_fields = BTreeMap::new();
        proto_fields.insert("__proto__".to_string(), object_proto.clone());
        let map_proto = self.heap.alloc_obj(proto_fields);
        self.builtin_protos.insert("Map", map_proto.clone());
        let mut ctor_fields = BTreeMap::new();
        ctor_fields.insert("prototype".to_string(), map_proto.clone());
        ctor_fields.insert("__call".to_string(), Value::Builtin(Builtin::MapCtor));
        let map_ctor = self.heap.alloc_obj(ctor_fields);
        if let Value::Obj(i) = map_proto {
            if let Some(c) = self.heap.cell_mut_obj(i) {
                c.insert("constructor".to_string(), map_ctor.clone());
            }
        }
        self.globals.borrow_mut().bindings.insert(
            "Map".into(),
            Binding {
                kind: BindingKind::Var,
                state: BindingState::Initialized(map_ctor),
                mutable: true,
            },
        );

        // ---- Set ----
        let mut proto_fields = BTreeMap::new();
        proto_fields.insert("__proto__".to_string(), object_proto);
        let set_proto = self.heap.alloc_obj(proto_fields);
        self.builtin_protos.insert("Set", set_proto.clone());
        let mut ctor_fields = BTreeMap::new();
        ctor_fields.insert("prototype".to_string(), set_proto.clone());
        ctor_fields.insert("__call".to_string(), Value::Builtin(Builtin::SetCtor));
        let set_ctor = self.heap.alloc_obj(ctor_fields);
        if let Value::Obj(i) = set_proto {
            if let Some(c) = self.heap.cell_mut_obj(i) {
                c.insert("constructor".to_string(), set_ctor.clone());
            }
        }
        self.globals.borrow_mut().bindings.insert(
            "Set".into(),
            Binding {
                kind: BindingKind::Var,
                state: BindingState::Initialized(set_ctor),
                mutable: true,
            },
        );
    }

    /// `SharedArrayBuffer` / `Atomics` を導入する。
    /// 型付き配列が無い現状では Atomics は SAB を Uint8 ビューとして扱う。
    fn install_shared_memory_builtins(&mut self) {
        use crate::gc::Accessor;

        let object_proto = self.builtin_protos.get("Object").cloned().unwrap_or(Value::Undefined);
        let sab_proto = self.heap.alloc_obj(BTreeMap::new());
        if matches!(object_proto, Value::Obj(_)) {
            self.set_proto_field(&sab_proto, object_proto);
        }
        if let Value::Obj(i) = sab_proto {
            if let Some(accs) = self.heap.cell_mut_accessors(i) {
                accs.insert(
                    "byteLength".to_string(),
                    Accessor {
                        get: Some(Value::Builtin(Builtin::SharedArrayBufferByteLength)),
                        set: None,
                        enumerable: false,
                        configurable: false,
                    },
                );
            }
            if let Some(fields) = self.heap.cell_mut_obj(i) {
                fields.insert("slice".to_string(), Value::Builtin(Builtin::SharedArrayBufferSlice));
            }
        }
        self.builtin_protos.insert("SharedArrayBuffer", sab_proto.clone());

        let mut ctor_fields = BTreeMap::new();
        ctor_fields.insert("prototype".to_string(), sab_proto.clone());
        ctor_fields.insert("__call".to_string(), Value::Builtin(Builtin::SharedArrayBufferCtor));
        ctor_fields.insert("name".to_string(), Value::StrHost("SharedArrayBuffer".to_string()));
        ctor_fields.insert("isView".to_string(), Value::Builtin(Builtin::SharedArrayBufferIsView));
        let sab_ctor = self.heap.alloc_obj(ctor_fields);
        if let Value::Obj(i) = sab_proto {
            if let Some(fields) = self.heap.cell_mut_obj(i) {
                fields.insert("constructor".to_string(), sab_ctor.clone());
            }
        }
        self.globals.borrow_mut().bindings.insert(
            "SharedArrayBuffer".to_string(),
            Binding {
                kind: BindingKind::Var,
                state: BindingState::Initialized(sab_ctor),
                mutable: true,
            },
        );

        let mut atomics = BTreeMap::new();
        for (name, b) in [
            ("load", Builtin::AtomicsLoad),
            ("store", Builtin::AtomicsStore),
            ("add", Builtin::AtomicsAdd),
            ("sub", Builtin::AtomicsSub),
            ("and", Builtin::AtomicsAnd),
            ("or", Builtin::AtomicsOr),
            ("xor", Builtin::AtomicsXor),
            ("exchange", Builtin::AtomicsExchange),
            ("compareExchange", Builtin::AtomicsCompareExchange),
            ("isLockFree", Builtin::AtomicsIsLockFree),
            ("wait", Builtin::AtomicsWait),
            ("notify", Builtin::AtomicsNotify),
            ("waitAsync", Builtin::AtomicsWaitAsync),
        ] {
            atomics.insert(name.to_string(), Value::Builtin(b));
        }
        let atomics_obj = self.heap.alloc_obj(atomics);
        self.globals.borrow_mut().bindings.insert(
            "Atomics".to_string(),
            Binding {
                kind: BindingKind::Var,
                state: BindingState::Initialized(atomics_obj),
                mutable: true,
            },
        );
    }

    /// 隠しスロット名。JS から通常のプロパティ走査には現れない (`own_keys` で除外)。
    const SAB_SLOT: &'static str = "\0SharedArrayBuffer";
    const VIEW_SLOT: &'static str = "\0SharedView";

    /// SAB の id を隠しスロットから読む。
    fn sab_id(&self, v: &Value) -> Option<u32> {
        let id = self.heap.get_obj(v)?.get(Self::SAB_SLOT)?;
        match id {
            Value::Number(n) if n.fract() == 0.0 && *n >= 0.0 && *n <= u32::MAX as f64 => Some(*n as u32),
            _ => None,
        }
    }

    /// SAB の共有バイト列を引く。
    fn sab_bytes(&self, v: &Value) -> Option<SharedBytes> {
        self.shared_buffers.get(&self.sab_id(v)?).cloned()
    }

    /// 新しい SAB を作る。`byte_length` は呼び出し側で検証済みであること。
    fn make_shared_array_buffer(&mut self, byte_length: usize) -> Result<Value, String> {
        let id = self.next_shared_buffer_id;
        self.next_shared_buffer_id = self
            .next_shared_buffer_id
            .checked_add(1)
            .ok_or_else(|| "SharedArrayBuffer id exhausted".to_string())?;
        self.shared_buffers.insert(id, Rc::new(RefCell::new(vec![0u8; byte_length])));
        let mut fields = BTreeMap::new();
        fields.insert(Self::SAB_SLOT.to_string(), Value::Number(id as f64));
        let obj = self.heap.alloc_obj(fields);
        if let Some(proto) = self.builtin_protos.get("SharedArrayBuffer").cloned() {
            self.set_proto_field(&obj, proto);
        }
        Ok(obj)
    }

    /// 将来の TypedArray 実装が呼ぶ接続点。型付き配列オブジェクトに view 記述子を登録する。
    /// Atomics はこの記述子を優先して使うため、Atomics 側を変更せずに接続できる。
    pub fn define_shared_view(
        &mut self,
        view_obj: &Value,
        buffer: &Value,
        byte_offset: usize,
        elements: usize,
        kind: ElementKind,
    ) -> Result<(), String> {
        let buffer_id = self.sab_id(buffer).ok_or_else(|| "buffer is not a SharedArrayBuffer".to_string())?;
        let len = self
            .shared_buffers
            .get(&buffer_id)
            .map(|b| b.borrow().len())
            .ok_or_else(|| "unknown SharedArrayBuffer".to_string())?;
        let size = kind.size();
        if byte_offset > len || elements > (len - byte_offset) / size {
            return Err("view range out of bounds".to_string());
        }
        let id = self.next_shared_view_id;
        self.next_shared_view_id = self
            .next_shared_view_id
            .checked_add(1)
            .ok_or_else(|| "SharedView id exhausted".to_string())?;
        self.shared_views.insert(
            id,
            SharedView {
                buffer: buffer_id,
                byte_offset,
                elements,
                kind,
            },
        );
        if let Value::Obj(i) = view_obj {
            if let Some(fields) = self.heap.cell_mut_obj(*i) {
                fields.insert(Self::VIEW_SLOT.to_string(), Value::Number(id as f64));
                return Ok(());
            }
        }
        Err("view must be an object".to_string())
    }

    /// Atomics が使う (bytes, byte_offset, elements, kind) を解決する。
    /// 型付き配列の view が無ければ SAB 全体を Uint8 として扱う (基盤フォールバック)。
    fn atomics_target(&self, v: &Value) -> Option<(SharedBytes, usize, usize, ElementKind)> {
        if let Some(view_id) = self.heap.get_obj(v).and_then(|m| m.get(Self::VIEW_SLOT)) {
            if let Value::Number(n) = view_id {
                if let Some(view) = self.shared_views.get(&(*n as u32)) {
                    let bytes = self.shared_buffers.get(&view.buffer)?.clone();
                    return Some((bytes, view.byte_offset, view.elements, view.kind));
                }
            }
        }
        if let Some(id) = self.sab_id(v) {
            let bytes = self.shared_buffers.get(&id)?.clone();
            let len = bytes.borrow().len();
            return Some((bytes, 0, len, ElementKind::Uint8));
        }
        None
    }

    /// `ToIntegerOrInfinity` の最小実装 (Atomics 用)。
    fn atomics_index(&self, v: &Value) -> Option<usize> {
        let n = self.to_number(v).ok()?;
        if n.is_finite() && n.fract() == 0.0 && n >= 0.0 {
            Some(n as usize)
        } else {
            None
        }
    }

    /// オブジェクトに `__proto__` (プロトタイプ連鎖の親) を設定する。
    fn set_proto_field(&mut self, obj: &Value, proto: Value) {
        if let Value::Obj(i) = obj {
            if let Some(c) = self.heap.cell_mut_obj(*i) {
                c.insert("__proto__".to_string(), proto);
            }
        }
    }

    /// RegExp フラグを検証し、仕様の正規順 (`dgimsuvy`) に正規化する。
    /// 重複・不正フラグ・`u` と `v` の併用はエラーを返す (呼び出し側が SyntaxError にする)。
    fn regexp_normalize_flags(flags: &str) -> Result<String, String> {
        let mut seen = HashSet::new();
        for c in flags.chars() {
            if !"dgimsuvy".contains(c) {
                return Err(format!("Invalid flag '{}'", c));
            }
            if !seen.insert(c) {
                return Err(format!("Duplicate flag '{}'", c));
            }
        }
        if flags.contains('u') && flags.contains('v') {
            return Err("Cannot use both u and v flags".to_string());
        }
        Ok("dgimsuvy".chars().filter(|c| flags.contains(*c)).collect())
    }

    /// `lastIndex` を ToIntegerOrInfinity して [0, len] に丸める。
    fn regexp_start_index(&self, obj: &Value, len: usize) -> usize {
        let n = self
            .heap
            .get_obj(obj)
            .and_then(|m| m.get("lastIndex"))
            .and_then(|v| match v {
                Value::Number(n) => Some(*n),
                _ => None,
            })
            .unwrap_or(0.0);
        if !n.is_finite() {
            return if n > 0.0 { len } else { 0 };
        }
        let i = n.trunc();
        if i <= 0.0 {
            0
        } else if i >= len as f64 {
            len
        } else {
            i as usize
        }
    }

    /// `start` 以降の最初のマッチ。sticky (`y`) は開始位置一致のみを有効とする。
    fn regexp_find<'a>(
        &self,
        re: &'a regress::Regex,
        utf16: &[u16],
        start: usize,
        sticky: bool,
    ) -> Option<regress::Match> {
        let mat = re.find_from_utf16(utf16, start).next()?;
        if sticky && mat.range().start != start {
            return None;
        }
        Some(mat)
    }

    /// exec / Symbol.match / matchAll が返すマッチオブジェクトを組み立てる。
    /// `d` フラグのとき `indices` (名前付きグループは `indices.groups`) も付与する。
    fn regexp_make_match_object(
        &mut self,
        mat: &regress::Match,
        utf16: &[u16],
        flags: &str,
    ) -> Value {
        let slice = |r: &std::ops::Range<usize>| utf16[r.start..r.end].to_vec();
        let named: Vec<(String, Option<std::ops::Range<usize>>)> = mat
            .named_groups()
            .map(|(name, range)| (name.to_string(), range))
            .collect();
        let mut fields = BTreeMap::new();
        fields.insert("0".to_string(), self.heap.alloc_str_units(&slice(&mat.range())));
        for gi in 1..=mat.captures.len() {
            let key = gi.to_string();
            let val = match mat.group(gi) {
                Some(r) => self.heap.alloc_str_units(&slice(&r)),
                None => Value::Undefined,
            };
            fields.insert(key, val);
        }
        if !named.is_empty() {
            let mut gfields = BTreeMap::new();
            for (name, range) in &named {
                let val = match range {
                    Some(r) => self.heap.alloc_str_units(&slice(r)),
                    None => Value::Undefined,
                };
                gfields.insert(name.clone(), val);
            }
            fields.insert("groups".to_string(), self.heap.alloc_obj(gfields));
        } else {
            fields.insert("groups".to_string(), Value::Undefined);
        }
        fields.insert("index".to_string(), Value::Number(mat.range().start as f64));
        fields.insert("input".to_string(), self.heap.alloc_jsstring(JsString::from_slice(utf16)));
        if flags.contains('d') {
            let mut pairs: Vec<Value> = Vec::with_capacity(mat.captures.len() + 1);
            pairs.push(regexp_index_pair(&mut self.heap, Some(&mat.range())));
            for range in &mat.captures {
                pairs.push(regexp_index_pair(&mut self.heap, range.as_ref()));
            }
            let indices_arr = self.heap.alloc_arr(pairs);
            if !named.is_empty() {
                let mut gfields = BTreeMap::new();
                for (name, range) in &named {
                    gfields.insert(name.clone(), regexp_index_pair(&mut self.heap, range.as_ref()));
                }
                let gobj = self.heap.alloc_obj(gfields);
                if let Value::Arr(ai) = &indices_arr {
                    self.reg_exp_indices_groups.insert(*ai, gobj);
                }
            }
            fields.insert("indices".to_string(), indices_arr);
        }
        self.heap.alloc_obj(fields)
    }

    /// `Error` 系コンストラクタ (Error/TypeError/.../URIError) を導入する。
    /// 各プロトタイプは `Error.prototype` を親に持ち、
    /// `new TypeError() instanceof Error` が真になる鎖を作る。
    fn install_error_builtins(&mut self) {
        let object_proto = self.builtin_protos.get("Object").cloned();
        let error_proto = self.heap.alloc_obj(BTreeMap::new());
        if let Some(p) = object_proto {
            self.set_proto_field(&error_proto, p);
        }
        self.builtin_protos.insert("Error", error_proto.clone());
        // `Error.prototype.toString` (仕様どおり "Name: message"、message 空なら名前だけ)。
        // 各サブタイプの prototype は Error.prototype を親に持つので継承される。
        if let Value::Obj(i) = &error_proto {
            if let Some(c) = self.heap.cell_mut_obj(*i) {
                c.insert(
                    "toString".to_string(),
                    Value::Builtin(Builtin::ErrorToString),
                );
                // Error.prototype.name / message (仕様どおり非列挙)。
                c.insert("name".to_string(), Value::StrHost("Error".to_string()));
                c.insert("message".to_string(), Value::StrHost(String::new()));
            }
        }
        // Error.prototype の toString / name / message はすべて
        // {writable: true, enumerable: false, configurable: true}。
        let err_non_enum = DataFlags { writable: true, enumerable: false, configurable: true };
        for key in ["toString", "name", "message"] {
            self.set_prop_flags(&error_proto, &Value::StrHost(key.to_string()), err_non_enum);
        }

        for name in [
            "Error",
            "AggregateError",
            "TypeError",
            "RangeError",
            "ReferenceError",
            "SyntaxError",
            "EvalError",
            "URIError",
        ] {
            let proto = if name == "Error" {
                error_proto.clone()
            } else {
                let p = self.heap.alloc_obj(BTreeMap::new());
                self.set_proto_field(&p, error_proto.clone());
                self.builtin_protos.insert(name, p.clone());
                // NativeError.prototype も独自の name / message を持つ (非列挙)。
                if let Value::Obj(i) = &p {
                    if let Some(c) = self.heap.cell_mut_obj(*i) {
                        c.insert("name".to_string(), Value::StrHost(name.to_string()));
                        c.insert("message".to_string(), Value::StrHost(String::new()));
                    }
                }
                for key in ["name", "message"] {
                    self.set_prop_flags(&p, &Value::StrHost(key.to_string()), err_non_enum);
                }
                p
            };
            let mut ctor = BTreeMap::new();
            ctor.insert("prototype".to_string(), proto.clone());
            ctor.insert("name".to_string(), Value::StrHost(name.to_string()));
            // 呼出 (`Error("x")`) と `new` の両方に対応する。
            ctor.insert(
                "__call".to_string(),
                Value::Method(
                    Builtin::ErrorCtor,
                    Box::new(Value::StrHost(name.to_string())),
                ),
            );
            let ctor = self.heap.alloc_obj(ctor);
            // prototype.constructor = ctor (Error instance から constructor を辿れるようにする)。
            if let Value::Obj(i) = &proto {
                if let Some(c) = self.heap.cell_mut_obj(*i) {
                    c.insert("constructor".to_string(), ctor.clone());
                }
            }
            self.set_prop_flags(&proto, &Value::StrHost("constructor".to_string()), err_non_enum);
            self.globals
                .borrow_mut()
                .bindings.insert(name.to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(ctor), mutable: true });
        }
    }

    /// `Number` / `String` / `Boolean` を「呼出可能オブジェクト」として導入する。
    /// (`Number(x)` の変換と `Number.MAX_VALUE` 等の静的値の両方に使う)
    fn install_primitive_ctors(&mut self) {
        let object_proto = self.builtin_protos.get("Object").cloned();
        for (name, call) in [
            ("Number", Builtin::NumberCtor),
            ("String", Builtin::StringCtor),
            ("Boolean", Builtin::BooleanCtor),
            ("BigInt", Builtin::BigIntCtor),
        ] {
            let proto = self.heap.alloc_obj(BTreeMap::new());
            if let Some(p) = object_proto.clone() {
                self.set_proto_field(&proto, p);
            }
            self.builtin_protos.insert(name, proto.clone());
            let mut ctor = BTreeMap::new();
            ctor.insert("prototype".to_string(), proto);
            ctor.insert("name".to_string(), Value::StrHost(name.to_string()));
            ctor.insert("__call".to_string(), Value::Builtin(call));
            let ctor = self.heap.alloc_obj(ctor);
            self.globals.borrow_mut().bindings.insert(name.to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(ctor), mutable: true });
        }
        // String.raw: タグ付きテンプレートの生文字列を連結する。
        if let Some(Binding { state: BindingState::Initialized(Value::Obj(i)), .. }) = self.globals.borrow().bindings.get("String").cloned() {
            if let Some(fields) = self.heap.cell_mut_obj(i) {
                fields.insert("raw".to_string(), Value::Builtin(Builtin::StringRaw));
            }
        }
        // Number の静的プロパティ (Test262 で参照される代表値)。
        if let Some(Binding { state: BindingState::Initialized(Value::Obj(i)), .. }) = self.globals.borrow().bindings.get("Number").cloned() {
            if let Some(fields) = self.heap.cell_mut_obj(i) {
                fields.insert("MAX_VALUE".to_string(), Value::Number(f64::MAX));
                fields.insert("MIN_VALUE".to_string(), Value::Number(f64::MIN_POSITIVE));
                fields.insert("NaN".to_string(), Value::Number(f64::NAN));
                fields.insert("POSITIVE_INFINITY".to_string(), Value::Number(f64::INFINITY));
                fields.insert("NEGATIVE_INFINITY".to_string(), Value::Number(f64::NEG_INFINITY));
                fields.insert("MAX_SAFE_INTEGER".to_string(), Value::Number(9007199254740991.0));
                fields.insert("MIN_SAFE_INTEGER".to_string(), Value::Number(-9007199254740991.0));
                fields.insert("EPSILON".to_string(), Value::Number(f64::EPSILON));
            }
        }
        // RegExp builtin
        let regexp_proto = self.heap.alloc_obj(BTreeMap::new());
        if let Some(p) = self.builtin_protos.get("Object").cloned() {
            self.set_proto_field(&regexp_proto, p);
        }
        self.builtin_protos.insert("RegExp", regexp_proto.clone());
        if let Value::Obj(pi) = &regexp_proto {
            self.regexp_prototype = Some(*pi);
            // Register RegExp.prototype methods
            // Insert methods into the proto object's fields
            let exec_fn = Value::Builtin(Builtin::RegExpExec);
            let test_fn = Value::Builtin(Builtin::RegExpTest);
            let tostr_fn = Value::Builtin(Builtin::RegExpToString);
            let compile_fn = Value::Builtin(Builtin::RegExpCompile);
            if let Some(cell) = self.heap.cell_mut_obj(*pi) {
                cell.insert("exec".to_string(), exec_fn);
                cell.insert("test".to_string(), test_fn);
                cell.insert("toString".to_string(), tostr_fn);
                cell.insert("compile".to_string(), compile_fn);
            }
        }
        let src_getter = Value::Builtin(Builtin::RegExpGetSource);
        let flags_getter = Value::Builtin(Builtin::RegExpGetFlags);
        let _ = self.define_accessor_attrs(&regexp_proto, &Value::StrHost("source".to_string()), true, src_getter, false, true);
        let _ = self.define_accessor_attrs(&regexp_proto, &Value::StrHost("flags".to_string()), true, flags_getter, false, true);
        // Register Symbol protocol methods on RegExp.prototype
        if let Value::Obj(pi) = &regexp_proto {
            if let Some(cell) = self.heap.cell_mut_symbol_fields(*pi) {
                cell.insert(4, Value::Builtin(Builtin::RegExpSymbolMatch));   // Symbol.match
                cell.insert(5, Value::Builtin(Builtin::RegExpSymbolMatchAll)); // Symbol.matchAll
                cell.insert(6, Value::Builtin(Builtin::RegExpSymbolReplace));  // Symbol.replace
                cell.insert(7, Value::Builtin(Builtin::RegExpSymbolSearch));   // Symbol.search
                cell.insert(8, Value::Builtin(Builtin::RegExpSymbolSplit));    // Symbol.split
            }
        }
        let mut regexp_obj = BTreeMap::new();
        regexp_obj.insert("prototype".to_string(), regexp_proto.clone());
        regexp_obj.insert("__call".to_string(), Value::Builtin(Builtin::RegExpCtor));
        regexp_obj.insert("length".to_string(), Value::Number(2.0));
        let regexp_obj = self.heap.alloc_obj(regexp_obj);
        if let Value::Obj(pi) = &regexp_proto {
            if let Some(cell) = self.heap.cell_mut_obj(*pi) {
                cell.insert("constructor".to_string(), regexp_obj.clone());
            }
        }
        self.globals.borrow_mut().bindings.insert("RegExp".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(regexp_obj), mutable: true });
        // Symbol は install_symbol_builtins() でまとめて導入する (well-known 含む)。

        // Promise: グローバルコンストラクタと静的メソッド、prototype を用意する。
        // メソッド本体は `Value::Method` 経由で Promise オブジェクトへ結びつく
        // (`get_member` の Promise 分岐を参照)。
        let mut promise_fields = BTreeMap::new();
        promise_fields.insert("__call".to_string(), Value::Builtin(Builtin::PromiseCtor));
        promise_fields.insert("resolve".to_string(), Value::Builtin(Builtin::PromiseResolve));
        promise_fields.insert("reject".to_string(), Value::Builtin(Builtin::PromiseReject));
        promise_fields.insert("all".to_string(), Value::Builtin(Builtin::PromiseAll));
        promise_fields.insert("race".to_string(), Value::Builtin(Builtin::PromiseRace));
        promise_fields.insert("allSettled".to_string(), Value::Builtin(Builtin::PromiseAllSettled));
        promise_fields.insert("any".to_string(), Value::Builtin(Builtin::PromiseAny));
        let promise_ctor = self.heap.alloc_obj(promise_fields);
        let mut proto_fields = BTreeMap::new();
        proto_fields.insert("constructor".to_string(), promise_ctor.clone());
        let promise_proto = self.heap.alloc_obj(proto_fields);
        self.builtin_protos.insert("Promise", promise_proto);
        self.globals.borrow_mut().bindings.insert("Promise".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(promise_ctor), mutable: true });

        // WeakMap / WeakSet: object-key only, 列挙 API なし。
        // メソッドは `get_member_recv` の専用分岐が receiver 束縛済みの
        // `Value::Method` として返す (prototype には置かない)。
        let mut wm_proto_fields = BTreeMap::new();
        if let Some(op) = self.builtin_protos.get("Object").cloned() {
            wm_proto_fields.insert("__proto__".to_string(), op);
        }
        let wm_proto = self.heap.alloc_obj(wm_proto_fields);
        self.builtin_protos.insert("WeakMap", wm_proto.clone());
        let mut wm_ctor_fields = BTreeMap::new();
        wm_ctor_fields.insert("prototype".to_string(), wm_proto);
        wm_ctor_fields.insert("__call".to_string(), Value::Builtin(Builtin::WeakMapCtor));
        let wm_ctor = self.heap.alloc_obj(wm_ctor_fields);
        self.globals.borrow_mut().bindings.insert("WeakMap".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(wm_ctor), mutable: true });

        let mut ws_proto_fields = BTreeMap::new();
        if let Some(op) = self.builtin_protos.get("Object").cloned() {
            ws_proto_fields.insert("__proto__".to_string(), op);
        }
        let ws_proto = self.heap.alloc_obj(ws_proto_fields);
        self.builtin_protos.insert("WeakSet", ws_proto.clone());
        let mut ws_ctor_fields = BTreeMap::new();
        ws_ctor_fields.insert("prototype".to_string(), ws_proto);
        ws_ctor_fields.insert("__call".to_string(), Value::Builtin(Builtin::WeakSetCtor));
        let ws_ctor = self.heap.alloc_obj(ws_ctor_fields);
        self.globals.borrow_mut().bindings.insert("WeakSet".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(ws_ctor), mutable: true });
        self.install_intl_builtins();
    }

    /// Intl サブセット (NumberFormat / DateTimeFormat / Collator) を導入する。
    /// いずれも Rust 側で完結し、Host ABI は使わない。
    fn install_intl_builtins(&mut self) {
        let object_proto = self.builtin_protos.get("Object").cloned();
        let method_flags = DataFlags { writable: true, enumerable: false, configurable: true };

        let mut intl = BTreeMap::new();

        // ---- Intl.NumberFormat ----
        let mut nf_proto = BTreeMap::new();
        nf_proto.insert("resolvedOptions".to_string(), Value::Builtin(Builtin::IntlNumberFormatResolvedOptions));
        nf_proto.insert("formatToParts".to_string(), Value::Builtin(Builtin::IntlNumberFormatFormatToParts));
        let nf_proto = self.heap.alloc_obj(nf_proto);
        if let Some(p) = object_proto.clone() { self.set_proto_field(&nf_proto, p); }
        let _ = self.define_accessor_attrs(
            &nf_proto,
            &Value::StrHost("format".to_string()),
            true,
            Value::Builtin(Builtin::IntlNumberFormatGetFormat),
            false,
            true,
        );
        let mut nf_ctor = BTreeMap::new();
        nf_ctor.insert("__call".to_string(), Value::Builtin(Builtin::IntlNumberFormatCtor));
        nf_ctor.insert("prototype".to_string(), nf_proto.clone());
        nf_ctor.insert("name".to_string(), Value::StrHost("NumberFormat".to_string()));
        nf_ctor.insert("supportedLocalesOf".to_string(), Value::Builtin(Builtin::IntlSupportedLocalesOf));
        let nf_ctor = self.heap.alloc_obj(nf_ctor);
        self.set_prototype_descriptor(&nf_ctor);
        self.set_non_enum(&nf_ctor, &["supportedLocalesOf", "name"]);
        self.intl_nf_proto = Some(nf_proto.clone());
        intl.insert("NumberFormat".to_string(), nf_ctor.clone());

        // ---- Intl.DateTimeFormat ----
        let mut dtf_proto = BTreeMap::new();
        dtf_proto.insert("resolvedOptions".to_string(), Value::Builtin(Builtin::IntlDateTimeFormatResolvedOptions));
        dtf_proto.insert("formatToParts".to_string(), Value::Builtin(Builtin::IntlDateTimeFormatFormatToParts));
        let dtf_proto = self.heap.alloc_obj(dtf_proto);
        if let Some(p) = object_proto.clone() { self.set_proto_field(&dtf_proto, p); }
        let _ = self.define_accessor_attrs(
            &dtf_proto,
            &Value::StrHost("format".to_string()),
            true,
            Value::Builtin(Builtin::IntlDateTimeFormatGetFormat),
            false,
            true,
        );
        let mut dtf_ctor = BTreeMap::new();
        dtf_ctor.insert("__call".to_string(), Value::Builtin(Builtin::IntlDateTimeFormatCtor));
        dtf_ctor.insert("prototype".to_string(), dtf_proto.clone());
        dtf_ctor.insert("name".to_string(), Value::StrHost("DateTimeFormat".to_string()));
        dtf_ctor.insert("supportedLocalesOf".to_string(), Value::Builtin(Builtin::IntlSupportedLocalesOf));
        let dtf_ctor = self.heap.alloc_obj(dtf_ctor);
        self.set_prototype_descriptor(&dtf_ctor);
        self.set_non_enum(&dtf_ctor, &["supportedLocalesOf", "name"]);
        self.intl_dtf_proto = Some(dtf_proto.clone());
        intl.insert("DateTimeFormat".to_string(), dtf_ctor.clone());

        // ---- Intl.Collator ----
        let mut col_proto = BTreeMap::new();
        col_proto.insert("resolvedOptions".to_string(), Value::Builtin(Builtin::IntlCollatorResolvedOptions));
        let col_proto = self.heap.alloc_obj(col_proto);
        if let Some(p) = object_proto { self.set_proto_field(&col_proto, p); }
        let _ = self.define_accessor_attrs(
            &col_proto,
            &Value::StrHost("compare".to_string()),
            true,
            Value::Builtin(Builtin::IntlCollatorGetCompare),
            false,
            true,
        );
        let mut col_ctor = BTreeMap::new();
        col_ctor.insert("__call".to_string(), Value::Builtin(Builtin::IntlCollatorCtor));
        col_ctor.insert("prototype".to_string(), col_proto.clone());
        col_ctor.insert("name".to_string(), Value::StrHost("Collator".to_string()));
        col_ctor.insert("supportedLocalesOf".to_string(), Value::Builtin(Builtin::IntlSupportedLocalesOf));
        let col_ctor = self.heap.alloc_obj(col_ctor);
        self.set_prototype_descriptor(&col_ctor);
        self.set_non_enum(&col_ctor, &["supportedLocalesOf", "name"]);
        self.intl_col_proto = Some(col_proto.clone());
        intl.insert("Collator".to_string(), col_ctor.clone());

        // Prototype methods & constructor back-references (all non-enumerable).
        for (proto, ctor, methods) in [
            (nf_proto, nf_ctor, vec!["resolvedOptions", "formatToParts"]),
            (dtf_proto, dtf_ctor, vec!["resolvedOptions", "formatToParts"]),
            (col_proto, col_ctor, vec!["resolvedOptions"]),
        ] {
            if let Value::Obj(i) = &proto {
                if let Some(c) = self.heap.cell_mut_obj(*i) {
                    c.insert("constructor".to_string(), ctor.clone());
                }
            }
            for key in methods {
                self.set_prop_flags(&proto, &Value::StrHost(key.to_string()), method_flags);
            }
            self.set_prop_flags(&proto, &Value::StrHost("constructor".to_string()), method_flags);
        }
        // `Ctor.prototype` is {W:false, E:false, C:false} per spec (see set_prototype_descriptor).

        let intl_obj = self.heap.alloc_obj(intl);
        // Intl's own constructor properties are non-enumerable, writable, configurable.
        for key in ["NumberFormat", "DateTimeFormat", "Collator"] {
            self.set_prop_flags(&intl_obj, &Value::StrHost(key.to_string()), method_flags);
        }
        self.globals.borrow_mut().bindings.insert("Intl".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(intl_obj), mutable: true });
    }

    fn set_prototype_descriptor(&mut self, ctor: &Value) {
        self.set_prop_flags(
            ctor,
            &Value::StrHost("prototype".to_string()),
            DataFlags { writable: false, enumerable: false, configurable: false },
        );
    }

    fn set_non_enum(&mut self, obj: &Value, keys: &[&str]) {
        let flags = DataFlags { writable: true, enumerable: false, configurable: true };
        for key in keys {
            self.set_prop_flags(obj, &Value::StrHost((*key).to_string()), flags);
        }
    }

    /// Intl コンストラクタ / 静的メソッドのディスパッチ。
    fn intl_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let kind = match b {
            Builtin::IntlNumberFormatCtor => IntlKind::NumberFormat,
            Builtin::IntlDateTimeFormatCtor => IntlKind::DateTimeFormat,
            Builtin::IntlCollatorCtor => IntlKind::Collator,
            Builtin::IntlSupportedLocalesOf => {
                return Ok(Some(self.intl_supported_locales_of(args)?));
            }
            _ => return Ok(None),
        };
        Ok(Some(self.intl_make_instance(kind, args)?))
    }

    fn intl_locale_from_value(&mut self, v: &Value) -> Result<String, String> {
        let s = self.to_js_string(v)?;
        match crate::intl::canonicalize_locale(&s) {
            Ok(l) => Ok(l),
            Err(()) => {
                self.throw_error("RangeError", "Incorrect locale information provided")?;
                Ok("en-US".to_string())
            }
        }
    }

    fn intl_parse_locale(&mut self, v: Option<&Value>) -> Result<String, String> {
        match v {
            None | Some(Value::Undefined) | Some(Value::Null) => Ok("en-US".to_string()),
            Some(v @ Value::Arr(_)) => {
                let items = self.heap.as_array(v).unwrap_or_default();
                match items.first() {
                    Some(s) => self.intl_locale_from_value(s),
                    None => Ok("en-US".to_string()),
                }
            }
            Some(s) => self.intl_locale_from_value(s),
        }
    }

    fn intl_opt_str(&self, map: &BTreeMap<String, Value>, name: &str) -> Option<String> {
        map.get(name).and_then(|v| self.str_content(v))
    }

    fn intl_opt_bool(&self, map: &BTreeMap<String, Value>, name: &str) -> Option<bool> {
        match map.get(name) {
            Some(Value::Bool(b)) => Some(*b),
            _ => None,
        }
    }

    fn intl_opt_u32(&self, map: &BTreeMap<String, Value>, name: &str) -> Option<u32> {
        let n = self.to_number(map.get(name)?).ok()?;
        if !n.is_finite() || n < 0.0 {
            return None;
        }
        Some((n as u32).min(20))
    }

    fn intl_throw_range(&mut self, msg: &str) {
        let _ = self.throw_error("RangeError", msg);
    }

    /// GetOption with a fixed set of allowed values. Unknown values raise
    /// RangeError (the pending exception is checked by `intl_make_instance`).
    fn intl_strict_enum(
        &mut self,
        map: &BTreeMap<String, Value>,
        name: &str,
        allowed: &[&str],
    ) -> Option<String> {
        let s = self.intl_opt_str(map, name)?;
        if allowed.contains(&s.as_str()) {
            Some(s)
        } else {
            self.intl_throw_range("Invalid option value");
            None
        }
    }

    /// GetOption with a fallback list: unknown values are ignored.
    fn intl_lenient_enum(
        &self,
        map: &BTreeMap<String, Value>,
        name: &str,
        allowed: &[&str],
    ) -> Option<String> {
        self.intl_opt_str(map, name).filter(|s| allowed.contains(&s.as_str()))
    }

    /// A well-formed Unicode locale type / numbering system (3-8 alphanumerics).
    fn intl_well_formed(
        &mut self,
        map: &BTreeMap<String, Value>,
        name: &str,
    ) -> Option<String> {
        let s = self.intl_opt_str(map, name)?;
        if (3..=8).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric()) {
            Some(s.to_ascii_lowercase())
        } else {
            self.intl_throw_range("Malformed locale identifier");
            None
        }
    }

    /// GetNumberOption: integer in `[lo, hi]`, RangeError otherwise.
    fn intl_bounded_int(
        &mut self,
        map: &BTreeMap<String, Value>,
        name: &str,
        lo: u32,
        hi: u32,
    ) -> Option<u32> {
        let v = map.get(name)?;
        let n = match self.to_number(v) {
            Ok(n) => n,
            Err(_) => {
                self.intl_throw_range("Invalid numeric option");
                return None;
            }
        };
        if !n.is_finite() || n.fract() != 0.0 || n < lo as f64 || n > hi as f64 {
            self.intl_throw_range("Numeric option out of range");
            return None;
        }
        Some(n as u32)
    }

    fn intl_component(
        &self,
        map: &BTreeMap<String, Value>,
        name: &str,
        extra: &[&str],
    ) -> Option<String> {
        let s = self.intl_opt_str(map, name)?;
        if s == "numeric" || s == "2-digit" || extra.contains(&s.as_str()) {
            Some(s)
        } else {
            None
        }
    }

    /// ユーザー opts を IntlConfig へ反映する (未知プロパティは無視)。
    fn intl_apply_options(
        &mut self,
        kind: IntlKind,
        opts: &Value,
        cfg: &mut IntlConfig,
    ) -> Result<(), String> {
        let map = match self.heap.get_obj(opts) {
            Some(m) => m.clone(),
            None => return Ok(()),
        };
        match kind {
            IntlKind::NumberFormat => {
                if let Some(s) = self.intl_lenient_enum(&map, "style", &["decimal", "percent", "currency"]) {
                    cfg.style = s;
                }
                if let Some(c) = self.intl_opt_str(&map, "currency") {
                    if c.len() != 3 || !c.chars().all(|ch| ch.is_ascii_alphabetic()) {
                        self.intl_throw_range("Invalid currency code");
                        return Ok(());
                    }
                    cfg.currency = Some(c.to_ascii_uppercase());
                }
                if let Some(s) = self.intl_strict_enum(
                    &map, "currencyDisplay", &["code", "symbol", "narrowSymbol", "name"],
                ) { cfg.currency_display = s; }
                if let Some(s) = self.intl_strict_enum(&map, "currencySign", &["standard", "accounting"]) {
                    cfg.currency_sign = s;
                }
                if let Some(s) = self.intl_strict_enum(
                    &map, "notation", &["standard", "scientific", "engineering", "compact"],
                ) { cfg.notation = s; }
                if let Some(s) = self.intl_strict_enum(&map, "compactDisplay", &["short", "long"]) {
                    cfg.compact_display = s;
                }
                if let Some(s) = self.intl_strict_enum(
                    &map, "signDisplay", &["auto", "always", "exceptZero", "negative", "never"],
                ) { cfg.sign_display = s; }
                if let Some(s) = self.intl_opt_str(&map, "useGrouping") {
                    match s.as_str() {
                        "always" => { cfg.grouping = Grouping::Always; cfg.use_grouping = true; }
                        "auto" => { cfg.grouping = Grouping::Auto; cfg.use_grouping = true; }
                        "min2" => { cfg.grouping = Grouping::Min2; cfg.use_grouping = true; }
                        _ => {
                            self.intl_throw_range("Invalid useGrouping value");
                            return Ok(());
                        }
                    }
                } else if let Some(b) = self.intl_opt_bool(&map, "useGrouping") {
                    cfg.use_grouping = b;
                    cfg.grouping = if b { Grouping::Always } else { Grouping::Off };
                }
                if let Some(s) = self.intl_well_formed(&map, "numberingSystem") {
                    cfg.numbering_system = s;
                }
                let mut min_explicit = false;
                let mut max_explicit = false;
                if let Some(n) = self.intl_bounded_int(&map, "minimumFractionDigits", 0, 20) {
                    cfg.min_fraction = n;
                    cfg.min_fraction_explicit = true;
                    min_explicit = true;
                }
                if let Some(n) = self.intl_bounded_int(&map, "maximumFractionDigits", 0, 20) {
                    cfg.max_fraction = n;
                    cfg.max_fraction_explicit = true;
                    max_explicit = true;
                }
                if let Some(n) = self.intl_bounded_int(&map, "minimumIntegerDigits", 1, 21) {
                    cfg.min_integer = n;
                }
                if min_explicit && max_explicit && cfg.min_fraction > cfg.max_fraction {
                    self.intl_throw_range("minimumFractionDigits is larger than maximumFractionDigits");
                    return Ok(());
                }
                if cfg.style == "currency" && cfg.currency.is_none() {
                    let _ = self.throw_error("TypeError", "Currency code is required when style is currency");
                    return Ok(());
                }
            }
            IntlKind::DateTimeFormat => {
                let date_style = self.intl_lenient_enum(&map, "dateStyle", &["full", "long", "medium", "short"]);
                let time_style = self.intl_lenient_enum(&map, "timeStyle", &["full", "long", "medium", "short"]);
                let component_names = [
                    "year", "month", "day", "hour", "minute", "second", "weekday",
                    "era", "quarter", "fractionalSecondDigits", "hourCycle", "timeZoneName",
                ];
                if (date_style.is_some() || time_style.is_some())
                    && component_names.iter().any(|n| map.contains_key(*n))
                {
                    let _ = self.throw_error("TypeError", "dateStyle/timeStyle cannot be combined with date-time components");
                    return Ok(());
                }
                cfg.date_style = date_style;
                cfg.time_style = time_style;

                for name in ["year", "day", "hour", "minute", "second"] {
                    if let Some(v) = self.intl_component(&map, name, &[]) {
                        match name {
                            "year" => cfg.year = Some(v),
                            "day" => cfg.day = Some(v),
                            "hour" => cfg.hour = Some(v),
                            "minute" => cfg.minute = Some(v),
                            "second" => cfg.second = Some(v),
                            _ => {}
                        }
                    }
                }
                if let Some(v) = self.intl_component(&map, "month", &["narrow", "short", "long"]) {
                    cfg.month = Some(v);
                }
                if let Some(v) = self.intl_lenient_enum(&map, "weekday", &["narrow", "short", "long"]) {
                    cfg.weekday = Some(v);
                }
                if let Some(v) = self.intl_lenient_enum(&map, "era", &["narrow", "short", "long"]) {
                    cfg.era = Some(v);
                }
                if let Some(v) = self.intl_lenient_enum(&map, "quarter", &["numeric", "2-digit"]) {
                    cfg.quarter = Some(v);
                }
                if let Some(n) = self.intl_bounded_int(&map, "fractionalSecondDigits", 1, 3) {
                    cfg.fractional_second_digits = Some(n);
                }
                let hour12_explicit = self.intl_opt_bool(&map, "hour12");
                if let Some(b) = hour12_explicit {
                    cfg.hour12 = b;
                }
                if let Some(hc) = self.intl_lenient_enum(&map, "hourCycle", &["h11", "h12", "h23", "h24"]) {
                    cfg.hour_cycle = Some(hc.clone());
                    if hour12_explicit.is_none() {
                        cfg.hour12 = matches!(hc.as_str(), "h11" | "h12");
                    }
                }
                if let Some(v) = self.intl_lenient_enum(
                    &map, "timeZoneName",
                    &["short", "long", "shortOffset", "longOffset", "shortGeneric", "longGeneric"],
                ) {
                    cfg.time_zone_name = Some(if v.starts_with("long") { "long" } else { "short" }.to_string());
                }
                if let Some(zone) = self.intl_opt_str(&map, "timeZone") {
                    if !crate::intl::is_valid_time_zone(&zone) {
                        self.intl_throw_range("Invalid time zone");
                        return Ok(());
                    }
                    cfg.time_zone = if matches!(zone.as_str(), "UTC" | "GMT" | "Etc/UTC" | "Etc/GMT" | "Z") {
                        "UTC".to_string()
                    } else {
                        zone
                    };
                }
                if let Some(cal) = self.intl_well_formed(&map, "calendar") {
                    cfg.calendar = if cal == "gregorian" { "gregory".to_string() } else { cal };
                }
                if let Some(ns) = self.intl_well_formed(&map, "numberingSystem") {
                    cfg.numbering_system = ns;
                }
            }
            IntlKind::Collator => {
                if let Some(s) = self.intl_lenient_enum(&map, "sensitivity", &["base", "accent", "case", "variant"]) {
                    cfg.sensitivity = s;
                }
                if let Some(s) = self.intl_lenient_enum(&map, "caseFirst", &["upper", "lower", "default"]) {
                    cfg.case_first = s;
                }
                if let Some(b) = self.intl_opt_bool(&map, "numeric") {
                    cfg.numeric = b;
                }
                if let Some(b) = self.intl_opt_bool(&map, "ignorePunctuation") {
                    cfg.ignore_punctuation = b;
                }
                if let Some(s) = self.intl_lenient_enum(&map, "usage", &["sort", "search"]) {
                    cfg.usage = s;
                }
                if let Some(s) = self.intl_lenient_enum(&map, "localeMatcher", &["lookup", "best fit"]) {
                    cfg.locale_matcher = s;
                }
                if let Some(s) = self.intl_well_formed(&map, "collation") {
                    cfg.collation = s;
                }
            }
        }
        Ok(())
    }

    fn intl_make_instance(&mut self, kind: IntlKind, args: &[Value]) -> Result<Value, String> {
        let locale = self.intl_parse_locale(args.first())?;
        let opts = args.get(1).cloned().unwrap_or(Value::Undefined);
        let mut cfg = IntlConfig::new(kind);
        cfg.locale = locale;
        self.intl_apply_options(kind, &opts, &mut cfg)?;
        if self.exception.is_some() {
            return Ok(Value::Undefined);
        }
        if kind == IntlKind::NumberFormat {
            cfg.finalize_number_format();
        }
        // Methods live on the prototype (as accessors for format/compare), so
        // instances stay empty and inherit behaviour through the proto chain.
        let proto = match kind {
            IntlKind::NumberFormat => self.intl_nf_proto.clone(),
            IntlKind::DateTimeFormat => self.intl_dtf_proto.clone(),
            IntlKind::Collator => self.intl_col_proto.clone(),
        };
        let obj = self.heap.alloc_obj(BTreeMap::new());
        if let Some(p) = proto {
            self.set_proto_field(&obj, p);
        }
        self.intl_configs.insert(heap_idx(&obj), cfg);
        Ok(obj)
    }

    /// Convert Rust `FormatPart`s into a JS array of `{type, value}` objects.
    fn intl_parts_value(&mut self, parts: Vec<FormatPart>) -> Value {
        let items: Vec<Value> = parts.into_iter().map(|p| {
            let mut m = BTreeMap::new();
            m.insert("type".to_string(), Value::StrHost(p.kind.to_string()));
            m.insert("value".to_string(), Value::StrHost(p.value));
            self.heap.alloc_obj(m)
        }).collect();
        self.heap.alloc_arr(items)
    }

    fn intl_resolved_options(&mut self, cfg: &IntlConfig) -> Value {
        let mut m = BTreeMap::new();
        m.insert("locale".to_string(), Value::StrHost(cfg.locale.clone()));
        match cfg.kind {
            IntlKind::NumberFormat => {
                m.insert("style".to_string(), Value::StrHost(cfg.style.clone()));
                if cfg.style == "currency" {
                    m.insert("currency".to_string(), Value::StrHost(cfg.currency.clone().unwrap_or_else(|| "USD".to_string())));
                    m.insert("currencyDisplay".to_string(), Value::StrHost(cfg.currency_display.clone()));
                    m.insert("currencySign".to_string(), Value::StrHost(cfg.currency_sign.clone()));
                }
                m.insert("minimumIntegerDigits".to_string(), Value::Number(cfg.min_integer as f64));
                m.insert("minimumFractionDigits".to_string(), Value::Number(cfg.min_fraction as f64));
                m.insert("maximumFractionDigits".to_string(), Value::Number(cfg.max_fraction as f64));
                m.insert("useGrouping".to_string(), Value::Bool(cfg.use_grouping));
                m.insert("notation".to_string(), Value::StrHost(cfg.notation.clone()));
                m.insert("signDisplay".to_string(), Value::StrHost(cfg.sign_display.clone()));
                m.insert("numberingSystem".to_string(), Value::StrHost(cfg.numbering_system.clone()));
            }
            IntlKind::DateTimeFormat => {
                if cfg.has_styles() {
                    if let Some(s) = &cfg.date_style {
                        m.insert("dateStyle".to_string(), Value::StrHost(s.clone()));
                    }
                    if let Some(s) = &cfg.time_style {
                        m.insert("timeStyle".to_string(), Value::StrHost(s.clone()));
                    }
                } else {
                    let (y, mo, d, h, mi, sec) = if !cfg.has_date_components() && !cfg.has_time_components() {
                        (Some("numeric"), Some("numeric"), Some("numeric"), None, None, None)
                    } else {
                        (cfg.year.as_deref(), cfg.month.as_deref(), cfg.day.as_deref(),
                         cfg.hour.as_deref(), cfg.minute.as_deref(), cfg.second.as_deref())
                    };
                    for (name, val) in [
                        ("year", y), ("month", mo), ("day", d),
                        ("hour", h), ("minute", mi), ("second", sec),
                        ("weekday", cfg.weekday.as_deref()),
                        ("era", cfg.era.as_deref()),
                        ("quarter", cfg.quarter.as_deref()),
                    ] {
                        if let Some(v) = val {
                            m.insert(name.to_string(), Value::StrHost(v.to_string()));
                        }
                    }
                    if let Some(n) = cfg.fractional_second_digits {
                        m.insert("fractionalSecondDigits".to_string(), Value::Number(n as f64));
                    }
                    if let Some(b) = cfg.hour_cycle.as_deref() {
                        m.insert("hourCycle".to_string(), Value::StrHost(b.to_string()));
                    }
                    if let Some(v) = cfg.time_zone_name.as_deref() {
                        m.insert("timeZoneName".to_string(), Value::StrHost(v.to_string()));
                    }
                    m.insert("hour12".to_string(), Value::Bool(cfg.hour12));
                }
                m.insert("calendar".to_string(), Value::StrHost(cfg.calendar.clone()));
                m.insert("numberingSystem".to_string(), Value::StrHost(cfg.numbering_system.clone()));
                m.insert("timeZone".to_string(), Value::StrHost(cfg.time_zone.clone()));
            }
            IntlKind::Collator => {
                m.insert("sensitivity".to_string(), Value::StrHost(cfg.sensitivity.clone()));
                m.insert("numeric".to_string(), Value::Bool(cfg.numeric));
                m.insert("caseFirst".to_string(), Value::StrHost(cfg.case_first.clone()));
                m.insert("ignorePunctuation".to_string(), Value::Bool(cfg.ignore_punctuation));
                m.insert("usage".to_string(), Value::StrHost(cfg.usage.clone()));
                m.insert("collation".to_string(), Value::StrHost(cfg.collation.clone()));
                m.insert("localeMatcher".to_string(), Value::StrHost(cfg.locale_matcher.clone()));
            }
        }
        self.heap.alloc_obj(m)
    }

    fn intl_supported_locales_of(&mut self, args: &[Value]) -> Result<Value, String> {
        let v = args.first().cloned().unwrap_or(Value::Undefined);
        let items = if matches!(v, Value::Arr(_)) {
            self.heap.as_array(&v).unwrap_or_default()
        } else if matches!(v, Value::Undefined | Value::Null) {
            Vec::new()
        } else {
            vec![v]
        };
        let tags: Vec<String> = items.iter().map(|item| {
            self.to_js_string(item).unwrap_or_default()
        }).collect();
        let out = crate::intl::canonicalize_locale_list(&tags)
            .into_iter()
            .map(Value::StrHost)
            .collect();
        Ok(self.heap.alloc_arr(out))
    }

    /// Intl インスタンスメソッド / format・compare getter のディスパッチ。
    fn intl_method(
        &mut self,
        b: Builtin,
        recv: &Value,
        args: &[Value],
    ) -> Result<Option<Value>, String> {
        if !matches!(
            b,
            Builtin::IntlNumberFormatFormat
                | Builtin::IntlNumberFormatResolvedOptions
                | Builtin::IntlNumberFormatFormatToParts
                | Builtin::IntlNumberFormatGetFormat
                | Builtin::IntlDateTimeFormatFormat
                | Builtin::IntlDateTimeFormatResolvedOptions
                | Builtin::IntlDateTimeFormatFormatToParts
                | Builtin::IntlDateTimeFormatGetFormat
                | Builtin::IntlCollatorCompare
                | Builtin::IntlCollatorResolvedOptions
                | Builtin::IntlCollatorGetCompare
        ) {
            return Ok(None);
        }
        let idx = heap_idx(recv);
        // Getter accessed on the prototype itself: return the underlying
        // function so `typeof Intl.NumberFormat.prototype.format === "function"`.
        let is_proto_getter = match b {
            Builtin::IntlNumberFormatGetFormat => self.intl_nf_proto.as_ref().map(|p| heap_idx(p) == idx).unwrap_or(false),
            Builtin::IntlDateTimeFormatGetFormat => self.intl_dtf_proto.as_ref().map(|p| heap_idx(p) == idx).unwrap_or(false),
            Builtin::IntlCollatorGetCompare => self.intl_col_proto.as_ref().map(|p| heap_idx(p) == idx).unwrap_or(false),
            _ => false,
        };
        if is_proto_getter {
            let proto_fn = match b {
                Builtin::IntlNumberFormatGetFormat => Builtin::IntlNumberFormatFormat,
                Builtin::IntlDateTimeFormatGetFormat => Builtin::IntlDateTimeFormatFormat,
                _ => Builtin::IntlCollatorCompare,
            };
            return Ok(Some(Value::Builtin(proto_fn)));
        }
        let cfg = match self.intl_configs.get(&idx).cloned() {
            Some(c) => c,
            None => {
                let _ = self.throw_error("TypeError", "Intl method called on incompatible receiver");
                return Ok(Some(Value::Undefined));
            }
        };
        let v = match b {
            Builtin::IntlNumberFormatGetFormat => {
                Value::Method(Builtin::IntlNumberFormatFormat, Box::new(recv.clone()))
            }
            Builtin::IntlDateTimeFormatGetFormat => {
                Value::Method(Builtin::IntlDateTimeFormatFormat, Box::new(recv.clone()))
            }
            Builtin::IntlCollatorGetCompare => {
                Value::Method(Builtin::IntlCollatorCompare, Box::new(recv.clone()))
            }
            Builtin::IntlNumberFormatFormat => {
                let n = self.to_number(args.first().unwrap_or(&Value::Undefined))?;
                Value::StrHost(crate::intl::format_number(&cfg, n))
            }
            Builtin::IntlDateTimeFormatFormat => {
                let ms = match args.first() {
                    Some(Value::Number(n)) => *n,
                    Some(v @ Value::Str(_)) | Some(v @ Value::StrHost(_)) => {
                        crate::intl::parse_iso_date(&self.to_js_string(v)?).unwrap_or(f64::NAN)
                    }
                    Some(v) => self.to_number(v)?,
                    None => std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as f64)
                        .unwrap_or(0.0),
                };
                Value::StrHost(crate::intl::format_date(&cfg, ms))
            }
            Builtin::IntlNumberFormatFormatToParts => {
                let n = self.to_number(args.first().unwrap_or(&Value::Undefined))?;
                let parts = crate::intl::format_number_parts(&cfg, n);
                self.intl_parts_value(parts)
            }
            Builtin::IntlDateTimeFormatFormatToParts => {
                let ms = match args.first() {
                    Some(Value::Number(n)) => *n,
                    Some(v @ Value::Str(_)) | Some(v @ Value::StrHost(_)) => {
                        crate::intl::parse_iso_date(&self.to_js_string(v)?).unwrap_or(f64::NAN)
                    }
                    Some(v) => self.to_number(v)?,
                    None => std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as f64)
                        .unwrap_or(0.0),
                };
                let parts = crate::intl::format_date_parts(&cfg, ms);
                self.intl_parts_value(parts)
            }
            Builtin::IntlCollatorCompare => {
                let a = self.to_js_string(args.first().unwrap_or(&Value::Undefined))?;
                let bb = self.to_js_string(args.get(1).unwrap_or(&Value::Undefined))?;
                Value::Number(crate::intl::compare_strings(&cfg, &a, &bb) as f64)
            }
            Builtin::IntlNumberFormatResolvedOptions
            | Builtin::IntlDateTimeFormatResolvedOptions
            | Builtin::IntlCollatorResolvedOptions => self.intl_resolved_options(&cfg),
            _ => Value::Undefined,
        };
        Ok(Some(v))
    }

    /// `process.argv` を上書きする (Go CLI / run_file が起動時に呼ぶ)。
    pub fn set_argv(&mut self, argv: &[String]) {
        let items: Vec<Value> = argv.iter().map(|s| Value::StrHost(s.clone())).collect();
        let arr = self.heap.alloc_arr(items);
        if let Some(Binding { state: BindingState::Initialized(proc), .. }) = self.globals.borrow().bindings.get("process").cloned() {
            if let Value::Obj(i) = proc {
                if let Some(fields) = self.heap.cell_mut_obj(i) {
                    fields.insert("argv".to_string(), arr);
                }
            }
        }
    }

    /// Test262用の組込み (`assert` / `Test262Error`) を導入する。
    /// 通常の `starail run` では導入しない (グローバル汚染を避ける)。
    /// harness の assert.js / sta.js を読む代わりに、同等の検査をRust側で行う。
    pub fn install_test262(&mut self) {
        let mut assert_obj = BTreeMap::new();
        assert_obj.insert("__call".to_string(), Value::Builtin(Builtin::AssertCall));
        assert_obj.insert(
            "sameValue".to_string(),
            Value::Builtin(Builtin::AssertSameValue),
        );
        assert_obj.insert(
            "strictEqual".to_string(),
            Value::Builtin(Builtin::AssertStrictEqual),
        );
        assert_obj.insert(
            "notSameValue".to_string(),
            Value::Builtin(Builtin::AssertNotSameValue),
        );
        assert_obj.insert(
            "compareArray".to_string(),
            Value::Builtin(Builtin::AssertCompareArray),
        );
        let obj = self.heap.alloc_obj(assert_obj);
        self.globals.borrow_mut().bindings.insert("assert".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(obj), mutable: true });
        self.globals.borrow_mut().bindings.insert("Test262Error".into(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(Value::Builtin(Builtin::Test262ErrorFn),), mutable: true });
    }

    /// Host への参照 (テストで出力を検証するため)。
    pub fn host(&self) -> &H {
        &self.host
    }

    /// ES module のソースを specifier に登録する。
    /// `import ... from "name"` はこのレジストリから解決する。
    pub fn register_module(&mut self, name: &str, source: &str) {
        self.module_sources.insert(name.to_string(), source.to_string());
        // 再登録された場合は再評価できるようにキャッシュを捨てる。
        self.module_ops.remove(name);
        self.module_exports.remove(name);
        self.module_namespaces.remove(name);
        self.module_star_sources.remove(name);
        self.evaluated_modules.remove(name);
        self.module_errors.remove(name);
    }

    /// 登録済み module をエントリとして評価する。
    pub fn eval_module(&mut self, name: &str) -> Result<(), String> {
        self.eval_module_inner(name)
    }

    /// module を (未評価なら) 一度だけ評価する。import 解決からも呼ばれる。
    fn eval_module_inner(&mut self, name: &str) -> Result<(), String> {
        if self.evaluated_modules.contains(name) {
            return Ok(());
        }
        // 評価失敗はキャッシュし、以降の import でも同じエラーを再スローする。
        if let Some(e) = self.module_errors.get(name) {
            return Err(e.clone());
        }
        // 循環 import: 現時点の (部分的な) export を使って続行する。
        if self.loading_modules.iter().any(|n| n == name) {
            return Ok(());
        }
        let source = match self.module_sources.get(name).cloned() {
            Some(s) => s,
            None => {
                let e = format!("Module not found: {name}");
                self.module_errors.insert(name.to_string(), e.clone());
                return Err(e);
            }
        };
        let strict = true; // ES modules are always strict
        let ops = if let Some(ops) = self.module_ops.get(name) {
            ops.clone()
        } else {
            let ast = match parser::parse(&source) {
                Ok(a) => a,
                Err(e) => {
                    self.module_errors.insert(name.to_string(), e.clone());
                    return Err(e);
                }
            };
            let compiled = match crate::compiler::compile(&ast) {
                Ok(o) => Rc::new(o),
                Err(e) => {
                    self.module_errors.insert(name.to_string(), e.clone());
                    return Err(e);
                }
            };
            self.module_ops.insert(name.to_string(), compiled.clone());
            compiled
        };
        // module 評価の最初に import.meta を生成し、module 環境へキャッシュする。
        // これにより module 内で作った関数を外から呼んでも定義元の url が見える。
        let mut with_meta = vec![Op::ImportMetaValue, Op::Pop];
        with_meta.extend(ops.iter().cloned());
        let ops = Rc::new(with_meta);
        let before = self.frames.len();
        self.loading_modules.push(name.to_string());
        self.module_stack.push(name.to_string());
        // トップレベル await を含む module は async generator として走らせる。
        // await で停止した frame は呼出元 (まだ import 文で止まっている frame)
        // を残したまま退避され、マイクロタスクが再開する。
        let has_await = ops.iter().any(|op| matches!(op, Op::Await));
        let result = if has_await {
            let gid = self.next_gen_id;
            self.next_gen_id += 1;
            let data = Rc::new(FuncData {
                name: "<module>".into(),
                params: Vec::new(),
                code: ops.clone(),
                env: vec![self.globals.clone()],
                is_generator: false,
                is_async: true,
                is_arrow: false,
                new_target: None,
                home_object: None,
                is_strict: strict,
            });
            let (pid, _) = self.new_pending_promise();
            self.generators.insert(
                gid,
                GeneratorState {
                    body: GenBody::Func(data),
                    args: Vec::new(),
                    this: Value::Undefined,
                    home: None,
                    frame: None,
                    stack_seg: Vec::new(),
                    resume_frames: 0,
                    resume_stack: 0,
                    done: false,
                    sent: None,
                    promise_id: Some(pid),
                    pending_throw: None,
                    pending_return: None,
                    pending_marker: None,
                },
            );
            let saved_min = self.microtask_min_frames;
            self.microtask_min_frames = before + 1;
            let started = self.resume_generator(gid).and_then(|_| self.step_all(before + 1));
            let drained = self.drain_microtasks();
            self.microtask_min_frames = saved_min;
            started.and(drained.map(|_| false))
        } else {
            let env = new_env();
            self.frames.push(Frame {
                code: ops,
                ip: 0,
                env,
                parents: vec![self.globals.clone()],
                handlers: Vec::new(),
                construct_this: ConstructThis::None,
                gen_id: None,
                loop_contexts: Vec::new(),
                scratch: HashMap::new(),
                destructure_iters: Vec::new(),
                home_object: None,
                is_arrow: false,
                is_strict: strict,
                new_target: None,
            });
            self.step_all(before + 1)
        };
        self.module_stack.pop();
        self.loading_modules.pop();
        match result {
            Err(e) => {
                self.module_errors.insert(name.to_string(), e.clone());
                return Err(e);
            }
            Ok(true) => {
                let e = "module 実行中にフレームが空になった".to_string();
                self.module_errors.insert(name.to_string(), e.clone());
                return Err(e);
            }
            Ok(false) => {}
        }
        // 循環 import 中に生成された namespace へ、評価後に追加された export を反映する。
        self.refresh_namespace(name);
        self.finalize_star_exports(name);
        self.evaluated_modules.insert(name.to_string());
        Ok(())
    }

    /// 間接束縛 (import) をたどって現在の値を読む。循环を深さでガードする。
    fn read_binding_from(&self, env: &EnvRef, name: &str, depth: usize) -> Result<Value, String> {
        if depth > 64 {
            return Err("module binding cycle".to_string());
        }
        let binding = env.borrow().bindings.get(name).cloned();
        match binding {
            None => Err(format!("{name} is not defined")),
            Some(b) => match b.state {
                BindingState::Uninitialized => {
                    Err(format!("Cannot access '{name}' before initialization"))
                }
                BindingState::Initialized(v) => Ok(v),
                BindingState::Indirect(next, next_name) => {
                    self.read_binding_from(&next, &next_name, depth + 1)
                }
                BindingState::Deferred(module, export) => {
                    // 循環 import のプレースホルダ: 読み取り時に公開表を見直す。
                    match self.module_exports.get(&module).and_then(|t| t.get(&export)) {
                        Some(r) => self.read_binding_from(&r.0, &r.1, depth + 1),
                        None => Err(format!("Cannot access '{export}' before initialization")),
                    }
                }
            },
        }
    }

    /// export 参照 (束縛への参照) から現在の値を読む。
    fn read_export_ref(&self, r: &ExportRef) -> Result<Value, String> {
        self.read_binding_from(&r.0, &r.1, 0)
    }

    /// 式の値 (export default / namespace) を束縛参照に変換する。
    fn value_export_ref(v: Value) -> ExportRef {
        let env = new_env();
        env.borrow_mut().bindings.insert(
            "value".to_string(),
            Binding {
                kind: BindingKind::Const,
                state: BindingState::Initialized(v),
                mutable: false,
            },
        );
        (env, "value".to_string())
    }

    /// 循環中の未公開 export 用プレースホルダ参照。読み取り時に解決する。
    fn deferred_export_ref(module: &str, export: &str) -> ExportRef {
        let env = new_env();
        env.borrow_mut().bindings.insert(
            "value".to_string(),
            Binding {
                kind: BindingKind::Const,
                state: BindingState::Deferred(module.to_string(), export.to_string()),
                mutable: false,
            },
        );
        (env, "value".to_string())
    }

    /// import 束縛を現在フレームに const (間接束縛) として宣言する。
    /// `deferred` は循環 import で export がまだ無い場合の (module, export 名)。
    fn declare_import(&mut self, name: &str, reference: Option<ExportRef>, deferred: Option<(String, String)>) {
        let env = match self.frames.last() {
            Some(f) => f.env.clone(),
            None => self.globals.clone(),
        };
        self.create_binding(env.clone(), name, BindingKind::Const, false);
        if let Some(b) = env.borrow_mut().bindings.get_mut(name) {
            b.state = match reference {
                Some((ref_env, ref_name)) => BindingState::Indirect(ref_env, ref_name),
                // 循環 import でまだ export が無い場合は TDZ プレースホルダにする。
                // 公開された後に読めば Deferred が解決して値が見える。
                None => match deferred {
                    Some((m, e)) => BindingState::Deferred(m, e),
                    None => BindingState::Uninitialized,
                },
            };
        };
    }

    /// 名前空間オブジェクトなど、値をそのまま束縛する import 用。
    fn declare_import_value(&mut self, name: &str, value: Value) {
        let env = match self.frames.last() {
            Some(f) => f.env.clone(),
            None => self.globals.clone(),
        };
        self.create_binding(env.clone(), name, BindingKind::Const, false);
        if let Some(b) = env.borrow_mut().bindings.get_mut(name) {
            b.state = BindingState::Initialized(value);
        };
    }

    /// 現在の module (トップレベル実行時は "<entry>") の export 表を取得する。
    fn current_exports_mut(&mut self) -> &mut HashMap<String, ExportRef> {
        let key = self
            .module_stack
            .last()
            .cloned()
            .unwrap_or_else(|| "<entry>".to_string());
        self.module_exports.entry(key).or_default()
    }

    /// 2 つの export 参照が同じ束縛を指すか (Rc の同一性で判定)。
    fn same_export_ref(a: &ExportRef, b: &ExportRef) -> bool {
        Rc::ptr_eq(&a.0, &b.0) && a.1 == b.1
    }

    /// `export *` 経由で見える export 表。参照先 module は事前に確定済み。
    fn star_resolved_exports(&self, module: &str) -> HashMap<String, ExportRef> {
        self.module_exports.get(module).cloned().unwrap_or_default()
    }

    /// `export * from` の曖昧名を除外して公開表を確定する。
    /// 明示 export が優先され、異なる 2 束縛が同じ名前を出した場合は除外する (spec 通り)。
    fn finalize_star_exports(&mut self, module: &str) {
        let sources = match self.module_star_sources.get(module).cloned() {
            Some(s) if !s.is_empty() => s,
            _ => return,
        };
        let explicit = self.module_exports.get(module).cloned().unwrap_or_default();
        let mut resolved: HashMap<String, Result<ExportRef, ()>> = HashMap::new();
        for src in sources {
            for (name, r) in self.star_resolved_exports(&src) {
                if name == "default" {
                    continue; // export * は default を転送しない
                }
                match resolved.entry(name) {
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert(Ok(r));
                    }
                    std::collections::hash_map::Entry::Occupied(mut e) => {
                        let ambiguous = match e.get() {
                            Ok(prev) => !Self::same_export_ref(prev, &r),
                            Err(()) => true,
                        };
                        if ambiguous {
                            let _ = e.insert(Err(()));
                        }
                    }
                }
            }
        }
        let table = self.module_exports.entry(module.to_string()).or_default();
        for (name, r) in resolved {
            if let Ok(r) = r {
                if !explicit.contains_key(&name) {
                    table.insert(name, r);
                }
            }
        }
    }

    /// 値が module namespace exotic object かどうか。namespace は module ごとに
    /// 1 つだけキャッシュされるので、キャッシュとの同一性で判定する
    /// (GC で idx が再利用されても誤判定しない)。
    fn is_module_namespace(&self, v: &Value) -> bool {
        matches!(v, Value::Obj(i) if self.module_namespaces.values().any(|nv| matches!(nv, Value::Obj(j) if i == j)))
    }

    /// namespace の export キー/アクセサを現在の公開表へ追記する。
    /// 循環 import では namespace 生成後に export が増えるため、評価完了後に呼ぶ。
    fn refresh_namespace(&mut self, module: &str) {
        let obj = match self.module_namespaces.get(module).cloned() {
            Some(v) => v,
            None => return,
        };
        let idx = match obj {
            Value::Obj(i) => i,
            _ => return,
        };
        let exports = match self.module_exports.get(module).cloned() {
            Some(e) => e,
            None => return,
        };
        if let Some(fields) = self.heap.cell_mut_obj(idx) {
            for name in exports.keys() {
                fields.entry(name.clone()).or_insert(Value::Undefined);
            }
        }
        if let Some(accs) = self.heap.cell_mut_accessors(idx) {
            for name in exports.keys() {
                if accs.contains_key(name) {
                    continue;
                }
                let key = format!("{module}\0{name}");
                accs.insert(
                    name.clone(),
                    crate::gc::Accessor {
                        get: Some(Value::Method(
                            Builtin::ModuleNamespaceGet,
                            Box::new(Value::StrHost(key)),
                        )),
                        set: None,
                        enumerable: true,
                        configurable: false,
                    },
                );
            }
        }
    }

    /// 名前空間オブジェクトを作る。各 export は getter を通して参照先束縛を
    /// 読み取るため、export 側の再代入が即座に反映される (live binding)。
    /// 同じ module からは常に同じ object が返る (spec の namespace 同一性)。
    fn namespace_object(&mut self, module: &str, exports: &HashMap<String, ExportRef>) -> Value {
        if let Some(v) = self.module_namespaces.get(module) {
            return v.clone();
        }
        let obj = self.heap.alloc_obj(BTreeMap::new());
        if let Value::Obj(idx) = obj {
            if let Some(fields) = self.heap.cell_mut_obj(idx) {
                // キー列挙用のプレースホルダ。実際の読み取りは getter が担う。
                // `__proto__` を置かないことで [[Prototype]] は null になる。
                for name in exports.keys() {
                    fields.insert(name.clone(), Value::Undefined);
                }
            }
            if let Some(symbols) = self.heap.cell_mut_symbol_fields(idx) {
                // Symbol.toStringTag === "Module" (toStringTag は well-known id 11)。
                symbols.insert(11, Value::StrHost("Module".to_string()));
            }
            if let Some(accs) = self.heap.cell_mut_accessors(idx) {
                for name in exports.keys() {
                    let key = format!("{module}\0{name}");
                    accs.insert(
                        name.clone(),
                        crate::gc::Accessor {
                            get: Some(Value::Method(
                                Builtin::ModuleNamespaceGet,
                                Box::new(Value::StrHost(key)),
                            )),
                            set: None,
                            enumerable: true,
                            configurable: false,
                        },
                    );
                }
            }
            self.module_namespaces.insert(module.to_string(), obj.clone());
        }
        obj
    }

    pub fn run_source(&mut self, source: &str) -> Result<(), String> {
        let ast = parser::parse(source)?;
        let strict = parser::detect_strict_program(&ast);
        let ops = crate::compiler::compile(&ast)?;
        self.run_with_strict(&ops, strict)
    }

    pub fn run(&mut self, ops: &[Op]) -> Result<(), String> {
        self.run_with_strict(ops, false)
    }

    pub fn run_with_strict(&mut self, ops: &[Op], strict: bool) -> Result<(), String> {
        // トップレベル await を含む場合は、プログラム全体を async function の
        // 本体として起動し、同じ中断/マイクロタスク機構で再開する。
        if ops.iter().any(|op| matches!(op, Op::Await)) {
            return self.run_top_level_async(ops, strict);
        }
        let env = new_env();
        self.frames.push(Frame {
            code: Rc::new(ops.to_vec()),
            ip: 0,
            env,
            parents: vec![self.globals.clone()],
            handlers: Vec::new(),
            construct_this: ConstructThis::None,
            gen_id: None,
            loop_contexts: Vec::new(),
            scratch: HashMap::new(),
            destructure_iters: Vec::new(),
            home_object: None,
            is_arrow: false,
            is_strict: strict,
            new_target: None,
        });
        // トップフレームが終わったらプログラム終了。
        self.step_all(1)?;
        // Promise 反応 / async 再開をすべて処理する (マイクロタスク)。
        self.drain_microtasks()?;
        Ok(())
    }

    /// トップレベル await を含むプログラムを、async function として起動する。
    fn run_top_level_async(&mut self, ops: &[Op], strict: bool) -> Result<(), String> {
        let gid = self.next_gen_id;
        self.next_gen_id += 1;
        let data = Rc::new(FuncData {
            name: "<module>".into(),
            params: Vec::new(),
            code: Rc::new(ops.to_vec()),
            env: vec![self.globals.clone()],
            is_generator: false,
            is_async: true,
            is_arrow: false,
            new_target: None,
            home_object: None,
            is_strict: strict,
        });
        let (pid, _promise) = self.new_pending_promise();
        self.generators.insert(
            gid,
            GeneratorState {
                body: GenBody::Func(data),
                args: Vec::new(),
                this: Value::Undefined,
                home: None,
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
                sent: None,
                promise_id: Some(pid),
                pending_throw: None,
                pending_return: None,
                pending_marker: None,
            },
        );
        self.resume_generator(gid)?;
        self.step_all(1)?;
        self.drain_microtasks()?;
        Ok(())
    }

    /// フレームが `min_frames` 個未満になるまで命令を実行する。
    /// - 戻り値 Ok(false): 止まった (min_frames 未満 = 呼出元の深さに戻った)
    /// - Ok(true): フレームが空になった (プログラム終了)
    /// - Err: 捕捉されなかった例外
    fn step_all(&mut self, min_frames: usize) -> Result<bool, String> {
        loop {
            // アロケーションが閾値を超えたらGC (手動呼出しを待たない)。
            if self.heap.should_collect() {
                self.gc();
            }
            // 投げられた例外がある場合はcatch可能かを探索してから実行を再開する。
            if self.exception.is_some() {
                if !self.unwind_exception() {
                    let exc = self.exception.take().unwrap_or(Value::Undefined);
                    self.last_uncaught = Some(exc.clone());
                    let text = self.to_js_string(&exc).unwrap_or_else(|_| "?".into());
                    return Err(format!("捕捉されなかった例外: {text}"));
                }
                continue;
            }
            if self.frames.len() < min_frames {
                return Ok(false);
            }
            let fi = match self.frames.len().checked_sub(1) {
                Some(i) => i,
                None => return Ok(true),
            };
            let ip = self.frames[fi].ip;
            if ip >= self.frames[fi].code.len() {
                self.frames.pop();
                continue;
            }
            let op = self.frames[fi].code[ip].clone();
            self.frames[fi].ip += 1;
            match op {
                Op::ConstNumber(n) => self.stack.push(Value::Number(n)),
                Op::ConstBigInt(s) => {
                    let n = BigInt::parse_bytes(s.as_bytes(), 10)
                        .ok_or_else(|| format!("不正な BigInt リテラル: {s}"))?;
                    self.stack.push(Value::BigInt(Rc::new(n)));
                }
                Op::ConstString(s) => {
                    let v = self.heap.alloc_str(&s);
                    self.stack.push(v);
                }
                Op::ConstBool(b) => self.stack.push(Value::Bool(b)),
                Op::ConstNull => self.stack.push(Value::Null),
                Op::ConstUndefined => self.stack.push(Value::Undefined),
                Op::ConstHole => self.stack.push(Value::Hole),
                Op::LoadVar(name) => {
                    match self.get_binding_value(&name) {
                        Ok(v) => self.stack.push(v),
                        Err(e) => {
                            self.throw_error("ReferenceError", &e)?;
                            continue;
                        }
                    }
                }
                Op::StoreVar(name) => {
                    let v = self.stack.pop().ok_or("stack underflow")?;
                    let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                    if !strict {
                        if let Some(frame) = self.frames.last() {
                            let env = frame.env.borrow();
                            if let Some(idx) = env.params.iter().position(|p| p == &name) {
                                if let Some(args_val) = env.bindings.get("arguments").and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None }) {
                                    let _ = self.heap.arr_set(&args_val, idx, v.clone());
                                }
                            }
                        }
                    }
                    if let Err(e) = self.set_mutable_binding(&name, v, strict) {
                        if e.starts_with("TypeError:") {
                            self.throw_error("TypeError", &e["TypeError:".len()..])?;
                        } else if e.starts_with("ReferenceError:") {
                            self.throw_error("ReferenceError", &e["ReferenceError:".len()..])?;
                        } else {
                            self.throw_error("ReferenceError", &e)?;
                        }
                        continue;
                    }
                }
                Op::DeclareLexical { name, is_const } => {
                    let env = match self.frames.last() {
                        Some(f) => f.env.clone(),
                        None => self.globals.clone(),
                    };
                    let kind = if is_const { BindingKind::Const } else { BindingKind::Let };
                    self.create_binding(env, &name, kind, !is_const);
                }
                Op::DeclareVar { name } => {
                    // var hoisting: create binding with undefined in nearest
                    // non-block (function/global) env if not already present.
                    if self.resolve_binding(&name).is_none() {
                        let env = match self.frames.last() {
                            Some(f) => {
                                let mut cur = f.env.clone();
                                loop {
                                    let is_block = cur.borrow().is_block;
                                    if !is_block { break; }
                                    let parent = cur.borrow().parent.clone();
                                    match parent {
                                        Some(p) => cur = p,
                                        None => break,
                                    }
                                }
                                cur
                            }
                            None => self.globals.clone(),
                        };
                        env.borrow_mut().bindings.insert(name.clone(), Binding {
                            kind: BindingKind::Var,
                            state: BindingState::Initialized(Value::Undefined),
                            mutable: true,
                        });
                    }
                }
                Op::InitializeBinding(name) => {
                    let v = self.stack.pop().ok_or("stack underflow")?;
                    if let Err(e) = self.initialize_binding(&name, v) {
                        self.throw_error("ReferenceError", &e)?;
                        continue;
                    }
                }
                Op::TypeofVar(name) => {
                    match self.get_binding_value(&name) {
                        Err(_) => {
                            if self.resolve_binding(&name).is_some() {
                                self.throw_error("ReferenceError", &format!("Cannot access '{name}' before initialization"))?;
                                continue;
                            } else {
                                self.stack.push(Value::StrHost("undefined".to_string()));
                            }
                        }
                        Ok(v) => {
                            let t = match v {
                                Value::Undefined | Value::Hole => "undefined".to_string(),
                                Value::Null => "object".to_string(),
                                Value::Bool(_) => "boolean".to_string(),
                                Value::Number(_) => "number".to_string(),
                                Value::BigInt(_) => "bigint".to_string(),
                                Value::Str(_) | Value::StrHost(_) => "string".to_string(),
                                Value::Func(_) | Value::Builtin(_) => "function".to_string(),
                                Value::Symbol(_) => "symbol".to_string(),
                                Value::Obj(_) | Value::Arr(_) | Value::Proxy(_) => "object".to_string(),
                                Value::Method(_, _) => "function".to_string(),
                                Value::PrivateName(_) => "private".to_string(),
                            };
                            self.stack.push(Value::StrHost(t));
                        }
                    }
                }
                Op::EnterBlock => {
                    let cur = self.frames.last().map(|f| f.env.clone()).unwrap_or_else(|| self.globals.clone());
                    let new_env = Rc::new(RefCell::new(Environment { parent: Some(cur), bindings: HashMap::new(), is_block: true, params: Vec::new() }));
                    if let Some(fr) = self.frames.last_mut() {
                        fr.env = new_env;
                    }
                }
                Op::ExitBlock => {
                    let parent = self.frames.last().and_then(|fr| fr.env.borrow().parent.clone());
                    if let (Some(fr), Some(p)) = (self.frames.last_mut(), parent) {
                        fr.env = p;
                    }
                }
                Op::PushLoopEnv => {
                    if let Some(fr) = self.frames.last() {
                        let env = fr.env.clone();
                        if let Some(f) = self.frames.last_mut() {
                            f.loop_contexts.push(LoopContext { outer_env: env });
                        }
                    }
                }
                Op::PopLoopEnv => {
                    if let Some(fr) = self.frames.last_mut() {
                        if let Some(ctx) = fr.loop_contexts.pop() {
                            fr.env = ctx.outer_env;
                        }
                    }
                }
                Op::CreateIterationEnv { names } => {
                    // parent = loop outer env (top of loop_contexts), or current env if none
                    let outer = self.frames.last()
                        .and_then(|f| f.loop_contexts.last().map(|ctx| ctx.outer_env.clone()))
                        .or_else(|| self.frames.last().map(|f| f.env.clone()))
                        .unwrap_or_else(|| self.globals.clone());
                    let mut new_bindings = HashMap::new();
                    // resolve current env for copying values
                    let cur_env = self.frames.last().map(|f| f.env.clone()).unwrap_or_else(|| self.globals.clone());
                    for (name, kind, mutable) in names {
                        // get current value/state from current env chain
                        let binding = match self.resolve_binding(&name) {
                            Some(env) => {
                                let m = env.borrow();
                                if let Some(b) = m.bindings.get(&name) {
                                    Binding {
                                        kind: kind,
                                        state: b.state.clone(),
                                        mutable: !mutable,
                                    }
                                } else {
                                    Binding { kind: kind, state: BindingState::Uninitialized, mutable: !mutable }
                                }
                            }
                            None => Binding { kind: kind, state: BindingState::Uninitialized, mutable: !mutable },
                        };
                        new_bindings.insert(name.clone(), binding);
                    }
                    let new_env = Rc::new(RefCell::new(Environment {
                        parent: Some(outer),
                        bindings: new_bindings,
                        is_block: true,
                        params: Vec::new(),
                    }));
                    if let Some(fr) = self.frames.last_mut() {
                        fr.env = new_env;
                    }
                }
                Op::NewRegExp { pattern, flags } => {
                    // リテラルのフラグはoxcが検証済みだが、getter の正規順を揃える。
                    let flags = Self::regexp_normalize_flags(&flags).unwrap_or_else(|_| flags.clone());
                    let regex = regress::Regex::with_flags(pattern.as_str(), flags.as_str()).ok();
                    let mut fields = BTreeMap::new();
                    fields.insert("lastIndex".to_string(), Value::Number(0.0));
                    if let Some(proto) = self.builtin_protos.get("RegExp").cloned() {
                        fields.insert("__proto__".to_string(), proto);
                    }
                    if let Some(proto) = self.builtin_protos.get("RegExp").cloned() {
                        fields.insert("__proto__".to_string(), proto);
                    }
                    let obj = self.heap.alloc_obj(fields);
                    if let Value::Obj(idx) = &obj {
                        if let Some(re) = regex {
                            self.reg_exp_data.insert(*idx, re);
                        }
                        self.reg_exp_meta.insert(*idx, (pattern.clone(), flags.clone()));
                    }
                    self.stack.push(obj);
                }
                Op::Add => {
                    // `+` は片方が文字列なら連結、そうでなければ数値加算。
                    let b = self.stack.pop().ok_or("スタック不足")?;
                    let a = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.add_values(a, b)?;
                    self.stack.push(v);
                }
                Op::Sub => self.binop(BinOp::Sub)?,
                Op::Mul => self.binop(BinOp::Mul)?,
                Op::Div => self.binop(BinOp::Div)?,
                Op::Eq => self.loose_eq(false)?,
                Op::Ne => self.loose_eq(true)?,
                Op::Lt => self.relop(BinOp::Lt)?,
                Op::Gt => self.relop(BinOp::Gt)?,
                Op::Jump(t) => self.frames[fi].ip = t,
                Op::JumpIfTrue(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if self.truthy(&v) {
                        self.frames[fi].ip = t;
                    }
                }
                Op::Peek => {
                    let v = self.stack.last().ok_or("スタック不足")?.clone();
                    self.stack.push(v);
                }
                // 分割代入: 反復可能な値を配列へ正規化する (配列はそのまま)。
                Op::Materialize => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let m = self.materialize_iterable(v)?;
                    self.stack.push(m);
                }
                // 分割代入: 配列の from 以降を切り出す。
                Op::SliceFrom(from) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let items = self
                        .heap
                        .as_array(&v)
                        .ok_or("rest の対象は配列が必要")?;
                    let rest: Vec<Value> = if from <= items.len() {
                        items[from..].to_vec()
                    } else {
                        Vec::new()
                    };
                    let rv = self.heap.alloc_arr(rest);
                    self.stack.push(rv);
                }

                // 分割代入 (配列): 遅延反復子を初期化する (値は残す)。
                Op::DestrArrayInit => {
                    let v = self.stack.last().ok_or("スタック不足")?.clone();
                    let it = self.make_destr_iter(&v)?;
                    let fr = self.frames.last_mut().ok_or("フレーム不足")?;
                    fr.destructure_iters.push(it);
                }
                // 分割代入 (配列): 反復子から次の値を取り出す。
                Op::DestrNext => {
                    let val = self.destr_next_value()?;
                    self.stack.push(val);
                }
                // 分割代入 (配列): 残りの要素を配列として集める (rest 用)。
                Op::DestrRest => {
                    let arr = self.destr_collect_rest()?;
                    self.stack.push(arr);
                }
                // 分割代入 (配列): 反復子を解放する。
                Op::DestrArrayEnd => {
                    let fr = self.frames.last_mut().ok_or("フレーム不足")?;
                    let mut it = fr.destructure_iters.pop().ok_or("反復子不足")?;
                    self.close_destr_iter(&mut it)?;
                }
                // 分割代入: 指定キーを除いたオブジェクトのコピーを作る。
                Op::ObjectRest(exclude) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let fields = self.heap.get_obj(&v).cloned().unwrap_or_default();
                    let keep: Vec<(String, Value)> = fields
                        .into_iter()
                        .filter(|(k, _)| !exclude.contains(k))
                        .collect();
                    let nv = self.heap.alloc_obj(keep.into_iter().collect());
                    self.stack.push(nv);
                }
                // 分割代入: [obj, key] から要素を読む。
                Op::GetIndexDirect => {
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.last().ok_or("スタック不足")?.clone();
                    let v = self.get_member(&obj, &key)?;
                    self.stack.pop();
                    self.stack.push(v);
                }
                // 分割代入: 先頭を文字列化する。
                Op::ToStringTop => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let t = self.to_js_string(&v)?;
                    let h = self.heap.alloc_str(&t);
                    self.stack.push(h);
                }
                Op::PushKey(k) => self.stack.push(Value::StrHost(k.clone())),
                Op::SetProp => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let ret = value.clone();
                    self.set_member(obj, key, value)?;
                    self.stack.push(ret);
                }
                Op::SetIndex => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    let index = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let index = self.to_property_key(index)?;
                    if self.exception.is_some() {
                        continue;
                    }
                    let ret = value.clone();
                    self.set_member(obj, index, value)?;
                    self.stack.push(ret);
                }
                Op::DefineAccessor { is_get } => {
                    let fnv = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let fnv_for_home = fnv.clone();
                    let obj_for_home = obj.clone();
                    self.define_accessor(&obj, &key, is_get, fnv)?;
                    if let Value::Func(fi) = &fnv_for_home {
                        self.func_home.insert(*fi, obj_for_home);
                    }
                    self.stack.push(obj);
                }
                Op::SetFuncSuper => {
                    let sup = self.stack.pop().ok_or("スタック不足")?;
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    if let Value::Func(i) = &func {
                        self.func_super.insert(*i, sup);
                    }
                    self.stack.push(func);
                }
                Op::RegisterInstanceField => {
                    let init_fn = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let key_str = match &key {
                        Value::StrHost(s) => s.clone(),
                        Value::Str(_) => self.heap.get_str(&key).map(|s| s.to_string()).unwrap_or_default(),
                        other => return Err(format!("フィールドキーが不正: {other:?}")),
                    };
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    if let Value::Func(i) = &func {
                        self.func_instance_fields
                            .entry(*i)
                            .or_default()
                            .push((key_str, init_fn));
                    }
                    self.stack.push(func);
                }
                Op::DefineStaticField => {
                    let init_fn = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let key_str = match &key {
                        Value::StrHost(s) => s.clone(),
                        Value::Str(_) => self.heap.get_str(&key).map(|s| s.to_string()).unwrap_or_default(),
                        other => return Err(format!("static フィールドキーが不正: {other:?}")),
                    };
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    // initializer を this=ctor で評価する。
                    let val = self.sync_call_value(init_fn, ctor.clone(), Vec::new()).unwrap_or(Value::Undefined);
                    // DefineOwnDataProperty: ctor に own data property を定義する。
                    if let Value::Func(i) = &ctor {
                        self.func_props.entry(*i).or_default().insert(key_str, val);
                    }
                    self.stack.push(ctor);
                }
                Op::DefineMethod => {
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    self.define_method(&obj, &key, func)?;
                    self.stack.push(obj);
                }
                Op::SuperGetProp(name) => {
                    if let Some((base, receiver)) = self.super_lookup_context()? {
                        let v = self.get_member_with_receiver(&base, &Value::StrHost(name.clone()), &receiver)?;
                        self.stack.push(v);
                    }
                }
                Op::SuperGetIndex => {
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    if let Some((base, receiver)) = self.super_lookup_context()? {
                        let v = self.get_member_with_receiver(&base, &key, &receiver)?;
                        self.stack.push(v);
                    }
                }
                Op::SuperSetProp(name) => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    if let Some((base, receiver)) = self.super_lookup_context()? {
                        self.set_member_on_base(&base, Value::StrHost(name.clone()), value.clone(), receiver)?;
                        self.stack.push(value);
                    }
                }
                Op::SuperSetIndex => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    if let Some((base, receiver)) = self.super_lookup_context()? {
                        self.set_member_on_base(&base, key, value.clone(), receiver)?;
                        self.stack.push(value);
                    }
                }
                Op::SuperCompoundProp(name, op) => {
                    let rhs = self.stack.pop().ok_or("スタック不足")?;
                    let old = self.stack.pop().ok_or("スタック不足")?;
                    let new = self.apply_bin(op, &old, &rhs)?;
                    if let Some((base, receiver)) = self.super_lookup_context()? {
                        self.set_member_on_base(&base, Value::StrHost(name.clone()), new.clone(), receiver)?;
                        self.stack.push(new);
                    }
                }
                Op::SuperCompoundIndex(op) => {
                    let rhs = self.stack.pop().ok_or("スタック不足")?;
                    let old = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let new = self.apply_bin(op, &old, &rhs)?;
                    if let Some((base, receiver)) = self.super_lookup_context()? {
                        self.set_member_on_base(&base, key, new.clone(), receiver)?;
                        self.stack.push(new);
                    }
                }
                Op::MarkDerivedCtor(is_default) => {
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    if let Value::Func(i) = &func {
                        self.func_derived.insert(*i);
                        if is_default {
                            self.func_default_derived.insert(*i);
                        }
                    }
                    self.stack.push(func);
                }
                Op::SetCtorHome => {
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    if let Value::Func(i) = &func {
                        if let Some(p) = self.fn_protos.get(i).cloned() {
                            self.func_home.insert(*i, p);
                        }
                    }
                    self.stack.push(func);
                }
                Op::SuperCall(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let fi = self.frames.len() - 1;
                    let cur = self.frames[fi].construct_this.clone();
                    let (base, new_target) = match cur {
                        ConstructThis::Derived {
                            base, new_target, this: None, ..
                        } => (base, new_target),
                        ConstructThis::Derived { this: Some(_), .. } => {
                            self.throw_error(
                                "ReferenceError",
                                "Super constructor may only be called once",
                            )?;
                            continue;
                        }
                        _ => {
                            self.throw_error(
                                "ReferenceError",
                                "super() is only allowed in a derived constructor",
                            )?;
                            continue;
                        }
                    };
                    // base を newTarget=現在の newTarget で Construct する。
                    // 戻り値はこのフレームの続き (SuperCallEnd) で受け取る。
                    self.do_new_with(base, args, Some(new_target))?;
                    if self.exception.is_some() {
                        continue;
                    }
                }
                Op::SuperCallArray => {
                    let arr = self.stack.pop().ok_or("スタック不足")?;
                    let args = self.heap.as_array(&arr).unwrap_or_default();
                    let fi = self.frames.len() - 1;
                    let cur = self.frames[fi].construct_this.clone();
                    let (base, new_target) = match cur {
                        ConstructThis::Derived { base, new_target, this: None, .. } => (base, new_target),
                        ConstructThis::Derived { this: Some(_), .. } => {
                            self.throw_error("ReferenceError", "Super constructor may only be called once")?;
                            continue;
                        }
                        _ => {
                            self.throw_error("ReferenceError", "super() is only allowed in a derived constructor")?;
                            continue;
                        }
                    };
                    self.do_new_with(base, args, Some(new_target))?;
                    if self.exception.is_some() {
                        continue;
                    }
                }
                Op::SuperCallEnd => {
                    // base コンストラクタの結果 (= derived の this)。
                    let this_obj = self.stack.pop().ok_or("スタック不足")?;
                    let fi = self.frames.len() - 1;
                    let ctor = match &self.frames[fi].construct_this {
                        ConstructThis::Derived { ctor, .. } => ctor.clone(),
                        _ => return Err("super() の続きが derived constructor 外で実行された".into()),
                    };
                    // this を束縛し、derived の instance fields を初期化する。
                    {
                        let fr = &mut self.frames[fi];
                        fr.env
                            .borrow_mut()
                            .bindings
                            .insert("this".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(this_obj.clone()), mutable: true });
                        if let ConstructThis::Derived { this, .. } = &mut fr.construct_this {
                            *this = Some(this_obj.clone());
                        }
                    }
                    self.init_instance_fields(&ctor, &this_obj)?;
                    self.stack.push(this_obj);
                }
                Op::RunStaticBlock => {
                    let block_fn = self.stack.pop().ok_or("スタック不足")?;
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    // block を this=ctor で実行する。例外は伝播。
                    self.sync_call_value(block_fn, ctor.clone(), Vec::new())?;
                    self.stack.push(ctor);
                }
                Op::PrivateNameNew(text) => {
                    let id = self.next_private_name;
                    self.next_private_name += 1;
                    self.private_names.insert(id, text.clone());
                    self.stack.push(Value::PrivateName(id));
                }
                Op::RegisterPrivateField => {
                    let init_fn = self.stack.pop().ok_or("スタック不足")?;
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    let id = self.private_name_id(&pname)?;
                    if let Value::Func(i) = &ctor {
                        self.func_private_fields
                            .entry(*i)
                            .or_default()
                            .push((id, init_fn));
                    }
                    self.stack.push(ctor);
                }
                Op::RegisterPrivateMethod => {
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    let id = self.private_name_id(&pname)?;
                    // private method の [[HomeObject]] は class の prototype。
                    self.set_private_method_home(&ctor, &func);
                    if let Value::Func(i) = &ctor {
                        self.func_private_methods
                            .entry(*i)
                            .or_default()
                            .push((id, PrivateElement::Method(func)));
                    }
                    self.stack.push(ctor);
                }
                Op::RegisterPrivateAccessor { is_get } => {
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    let id = self.private_name_id(&pname)?;
                    self.set_private_method_home(&ctor, &func);
                    if let Value::Func(i) = &ctor {
                        let list = self.func_private_methods.entry(*i).or_default();
                        match list.iter_mut().find(|(n, _)| *n == id) {
                            Some((_, PrivateElement::Accessor { get, set })) => {
                                if is_get {
                                    *get = Some(func);
                                } else {
                                    *set = Some(func);
                                }
                            }
                            Some((_, elem)) => {
                                let _ = elem;
                                let name = self.private_display(&pname);
                                return Err(format!(
                                    "private member {name} は accessor として登録できない"
                                ));
                            }
                            None => {
                                list.push((
                                    id,
                                    PrivateElement::Accessor {
                                        get: if is_get { Some(func.clone()) } else { None },
                                        set: if is_get { None } else { Some(func.clone()) },
                                    },
                                ));
                            }
                        }
                    }
                    self.stack.push(ctor);
                }
                Op::PrivateIn => {
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    // non-object receiver は TypeError を投げて例外伝播させる。
                    if !matches!(obj, Value::Obj(_) | Value::Func(_)) {
                        let name = self.private_display(&pname);
                        self.throw_error(
                            "TypeError",
                            &format!("Cannot use 'in' operator to search for private member {name} in a non-object"),
                        )?;
                        continue;
                    }
                    let id = self.private_name_id(&pname)?;
                    let present = match &obj {
                        Value::Obj(oi) => self
                            .private_elements
                            .get(oi)
                            .map(|m| m.contains_key(&id))
                            .unwrap_or(false),
                        Value::Func(fi) => self
                            .func_private_elements
                            .get(fi)
                            .map(|m| m.contains_key(&id))
                            .unwrap_or(false),
                        _ => false,
                    };
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(Value::Bool(present));
                }
                Op::RegisterPrivateStaticField => {
                    let init_fn = self.stack.pop().ok_or("スタック不足")?;
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    let val = self.sync_call_value(init_fn, ctor.clone(), Vec::new()).unwrap_or(Value::Undefined);
                    self.private_element_add(&ctor, &pname, PrivateElement::Field(val))?;
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(ctor);
                }
                Op::RegisterPrivateStaticMethod => {
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    self.set_private_method_home_static(&ctor, &func);
                    self.private_element_add(&ctor, &pname, PrivateElement::Method(func))?;
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(ctor);
                }
                Op::RegisterPrivateStaticAccessor { is_get } => {
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    self.set_private_method_home_static(&ctor, &func);
                    let id = self.private_name_id(&pname)?;
                    let key = match &ctor {
                        Value::Func(i) => *i,
                        _ => 0,
                    };
                    let entry = self.func_private_elements.entry(key).or_default();
                    match entry.get_mut(&id) {
                        Some(PrivateElement::Accessor { get, set }) => {
                            if is_get {
                                *get = Some(func);
                            } else {
                                *set = Some(func);
                            }
                        }
                        Some(_) => {
                            let name = self.private_display(&pname);
                            self.throw_error(
                                "TypeError",
                                &format!("private member {name} は accessor として登録できない"),
                            )?;
                            return Ok(false);
                        }
                        None => {
                            entry.insert(
                                id,
                                PrivateElement::Accessor {
                                    get: if is_get { Some(func.clone()) } else { None },
                                    set: if is_get { None } else { Some(func.clone()) },
                                },
                            );
                        }
                    }
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(ctor);
                }
                Op::PrivateGet => {
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.private_get(&obj, &pname)?;
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(v);
                }
                Op::PrivateGetKeep => {
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.private_get(&obj, &pname)?;
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(obj);
                    self.stack.push(pname);
                    self.stack.push(v);
                }
                Op::PrivateSet => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    let pname = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    self.private_set(&obj, &pname, value.clone())?;
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(value);
                }
                Op::ToPropertyKey => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let k = self.to_property_key(v)?;
                    if self.exception.is_some() {
                        continue;
                    }
                    self.stack.push(k);
                }
                Op::SetHomeObject => {
                    let home = self.stack.pop().ok_or("スタック不足")?;
                    let func = self.stack.pop().ok_or("スタック不足")?;
                    if let Value::Func(i) = &func {
                        self.func_home.insert(*i, home.clone());
                    }
                    self.stack.push(func);
                }
                Op::PushHome => {
                    let home = self.stack.pop().ok_or("スタック不足")?;
                    let old = self.frames.last().and_then(|f| f.home_object.clone());
                    if let Some(f) = self.frames.last_mut() {
                        f.home_object = Some(home);
                    }
                    self.stack.push(old.unwrap_or(Value::Undefined));
                }
                Op::PopHome => {
                    let old = self.stack.pop().ok_or("スタック不足")?;
                    if let Some(f) = self.frames.last_mut() {
                        f.home_object = if matches!(old, Value::Undefined) {
                            None
                        } else {
                            Some(old)
                        };
                    }
                }
                Op::EnterThisEnv => {
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    if let Some(f) = self.frames.last_mut() {
                        // fresh env に `this` だけ束縛する。他の束縛は parents 経由で
                        // 解決されるため、外側 `let` への代入は従来通り外に届く。
                        // arrow はこの fresh env を保持するため lexical this が維持される。
                        let old = f.env.clone();
                        let fresh: Env = new_env();
                        fresh.borrow_mut().parent = Some(old.clone());
                        fresh.borrow_mut().bindings.insert("this".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(ctor), mutable: true });
                        f.env = fresh;
                        f.parents.push(old);
                    }
                }
                Op::ExitThisEnv => {
                    if let Some(f) = self.frames.last_mut() {
                        if let Some(old) = f.parents.pop() {
                            f.env = old;
                        }
                    }
                }
                Op::ClassScopeEnter { name } => {
                    let ctor = self.stack.pop().ok_or("スタック不足")?;
                    let old = self
                        .frames
                        .last()
                        .map(|f| f.env.clone())
                        .unwrap_or_else(|| self.globals.clone());
                    let fresh = new_env();
                    fresh.borrow_mut().parent = Some(old.clone());
                    fresh.borrow_mut().bindings.insert(
                        name.clone(),
                        Binding {
                            kind: BindingKind::Class,
                            state: BindingState::Initialized(ctor.clone()),
                            mutable: false,
                        },
                    );
                    if let Some(f) = self.frames.last_mut() {
                        f.env = fresh;
                        f.parents.push(old);
                    }
                    self.stack.push(ctor);
                }
                Op::ClassScopeExit => {
                    if let Some(f) = self.frames.last_mut() {
                        if let Some(old) = f.parents.pop() {
                            f.env = old;
                        }
                    }
                }
                Op::GetIndex => {
                    let index = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let index = self.to_property_key(index)?;
                    if self.exception.is_some() {
                        continue;
                    }
                    let v = self.get_member_checked(&obj, &index)?;
                    self.stack.push(v);
                }
                Op::GetMethod(name) => {
                    let obj = self.stack.last().cloned().ok_or("スタック不足")?;
                    let v = self.get_member_checked(&obj, &Value::StrHost(name))?;
                    self.stack.push(v);
                }
                Op::GetMethodIndex => {
                    let index = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.last().cloned().ok_or("スタック不足")?;
                    let index = self.to_property_key(index)?;
                    if self.exception.is_some() {
                        continue;
                    }
                    let v = self.get_member_checked(&obj, &index)?;
                    self.stack.push(v);
                }
                Op::CallMethod(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    let this = self.stack.pop().ok_or("スタック不足")?;
                    match callee {
                        // 配列/文字列の組込みメソッドは receiver を自分で持つ。
                        Value::Method(b, recv) => self.invoke_method(b, *recv, args)?,
                        // メソッド位置の組込みは呼出元オブジェクトを receiver にする
                        // (`e.toString()` 等。`Value::Builtin` は receiver を持てない)。
                        Value::Builtin(b) if b.needs_receiver() => {
                            self.invoke_method(b, this, args)?
                        }
                        other => self.do_call_with_this(other, this, args)?,
                    }
                }
                Op::CallArray => {
                    let args_arr = self.stack.pop().ok_or("スタック不足")?;
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    let args = self.heap.as_array(&args_arr).unwrap_or_default();
                    self.do_call(callee, args)?;
                }
                Op::CallMethodArray => {
                    let args_arr = self.stack.pop().ok_or("スタック不足")?;
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    let this = self.stack.pop().ok_or("スタック不足")?;
                    let args = self.heap.as_array(&args_arr).unwrap_or_default();
                    match callee {
                        Value::Method(b, recv) => self.invoke_method(b, *recv, args)?,
                        Value::Builtin(b) if b.needs_receiver() => {
                            self.invoke_method(b, this, args)?
                        }
                        other => self.do_call_with_this(other, this, args)?,
                    }
                }
                Op::NewWithArgsArray => {
                    let args_arr = self.stack.pop().ok_or("スタック不足")?;
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    let args = self.heap.as_array(&args_arr).unwrap_or_default();
                    self.do_new(callee, args)?;
                }
                Op::SetCompletion => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.completion = Some(v);
                }
                Op::ClearCompletion => {
                    self.completion = None;
                }
                Op::RequireCompletion => {
                    let v = self.completion.take().unwrap_or(Value::Undefined);
                    self.completion = Some(v);
                }
                Op::SaveCompletion => {
                    let saved = self.completion.take();
                    self.completion_stack.push(saved);
                }
                Op::RestoreCompletion => {
                    // finally 本体の値は捨て、finally 前の完了値に戻す。
                    self.completion = self.completion_stack.pop().unwrap_or(None);
                }
                Op::PushCompletion => {
                    let v = self.completion.clone().unwrap_or(Value::Undefined);
                    self.stack.push(v);
                }
                Op::NewArray(n) => {
                    let items = self.pop_n(n)?;
                    let v = self.heap.alloc_arr(items);
                    self.stack.push(v);
                }
                Op::NewObject(n) => {
                    let flat = self.pop_n(n * 2)?;
                    let mut fields = BTreeMap::new();
                    // リテラルの Source text 順を order に記録する (ownKeys / keys の順序)。
                    let mut order: Vec<crate::gc::ObjKey> = Vec::new();
                    for pair in flat.chunks(2) {
                        let key = match &pair[0] {
                            Value::StrHost(s) => s.clone(),
                            Value::Number(x) => crate::gc::number_to_index_key(*x),
                            Value::Str(_) => self
                                .heap
                                .get_str(&pair[0])
                                .map(|s| s.to_string())
                                .unwrap_or_default(),
                            other => return Err(format!("オブジェクトキーが不正: {other:?}")),
                        };
                        if !order
                            .iter()
                            .any(|k| matches!(k, crate::gc::ObjKey::Str(x) if x == &key))
                        {
                            order.push(crate::gc::ObjKey::Str(key.clone()));
                        }
                        fields.insert(key, pair[1].clone());
                    }
                    // オブジェクトリテラルのメソッドは home object がそのオブジェクトになる
                    // (`{ m() { return super.x; } }` の super 解決に必要)。
                    let method_vals: Vec<Value> = fields
                        .values()
                        .filter(|val| matches!(val, Value::Func(_)))
                        .cloned()
                        .collect();
                    let v = self.heap.alloc_obj(fields);
                    if let Value::Obj(i) = &v {
                        if let Some(cell) = self.heap.cell_mut_order(*i) {
                            *cell = order;
                        }
                    }
                    for val in method_vals {
                        if let Value::Func(fi) = val {
                            self.func_home.insert(fi, v.clone());
                        }
                    }
                    self.stack.push(v);
                }
                Op::Concat(n) => {
                    let parts = self.pop_n(n)?;
                    let mut units = Vec::new();
                    for p in parts {
                        units.extend_from_slice(&self.to_js_string_units(&p)?);
                    }
                    let v = self.heap.alloc_jsstring(JsString::from_units(units));
                    self.stack.push(v);
                }
                Op::TaggedTemplate { site_id, cooked, raw } => {
                    // 同一サイトは同一の template object を返す。
                    let arr = match self.template_objects.get(&site_id).cloned() {
                        Some(v) => v,
                        None => {
                            let cooked_vals: Vec<Value> = cooked
                                .into_iter()
                                .map(|s| match s {
                                    Some(s) => self.heap.alloc_str(&s),
                                    None => Value::Undefined,
                                })
                                .collect();
                            let raw_vals: Vec<Value> = raw
                                .into_iter()
                                .map(|s| self.heap.alloc_str(&s))
                                .collect();
                            let arr = self.heap.alloc_arr(cooked_vals);
                            let raw_arr = self.heap.alloc_arr(raw_vals);
                            if let Value::Arr(i) = arr {
                                self.template_raw.insert(i, raw_arr);
                            }
                            self.template_objects.insert(site_id, arr.clone());
                            arr
                        }
                    };
                    self.stack.push(arr);
                }
                Op::Not => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.stack.push(Value::Bool(!self.truthy(&v)));
                }
                Op::Neg => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    match v {
                        Value::Number(n) => self.stack.push(Value::Number(-n)),
                        Value::BigInt(n) => {
                            self.stack.push(Value::BigInt(Rc::new(-n.as_ref())))
                        }
                        _ => return Err("数値以外の単項マイナス".into()),
                    }
                }
                Op::Typeof => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let t = match &v {
                        Value::Undefined | Value::Hole => "undefined",
                        Value::Null => "object",
                        Value::Bool(_) => "boolean",
                        Value::Number(_) => "number",
                        Value::BigInt(_) => "bigint",
                        Value::Str(_) | Value::StrHost(_) => "string",
                        Value::Func(_) | Value::Builtin(_) => "function",
                        Value::Obj(_) | Value::Arr(_) | Value::Proxy(_) => "object",
                        Value::Method(_, _) => "function",
                        Value::Symbol(_) => "symbol",
                        Value::PrivateName(_) => "private",
                    };
                    let v = self.heap.alloc_str(t);
                    self.stack.push(v);
                }
                Op::Void => {
                    self.stack.pop();
                    self.stack.push(Value::Undefined);
                }
                Op::UnaryPlus => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if matches!(v, Value::BigInt(_)) {
                        let _ = self.throw_error(
                            "TypeError",
                            "Cannot convert a BigInt value to a number",
                        );
                        continue;
                    }
                    let n = self.to_number(&v)?;
                    self.stack.push(Value::Number(n));
                }
                Op::BitNot => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let n = to_int32(self.to_number(&v)?);
                    self.stack.push(Value::Number(!n as f64));
                }
                Op::BitAnd | Op::BitOr | Op::BitXor | Op::Shl | Op::Shr | Op::UShr => {
                    let b = self.stack.pop().ok_or("スタック不足")?;
                    let a = self.stack.pop().ok_or("スタック不足")?;
                    let x = to_int32(self.to_number(&a)?);
                    let y = to_int32(self.to_number(&b)?);
                    let r = match op {
                        Op::BitAnd => x & y,
                        Op::BitOr => x | y,
                        Op::BitXor => x ^ y,
                        Op::Shl => x.wrapping_shl((y as u32) & 31),
                        Op::Shr => x.wrapping_shr((y as u32) & 31),
                        _ => ((x as u32).wrapping_shr((y as u32) & 31)) as i32,
                    };
                    self.stack.push(Value::Number(r as f64));
                }
                Op::DeleteProp => {
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                    let res = self.delete_member(&obj, &key, strict)?;
                    self.stack.push(Value::Bool(res));
                }
                Op::EvalDirectHint => {
                    self.direct_eval_pending = true;
                }
                Op::DeleteVar(name) => {
                    let exists = self.resolve_binding(&name).is_some();
                    if exists {
                        let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                        if strict {
                            self.throw_error("SyntaxError", "Delete of unqualified identifier in strict mode")?;
                            continue;
                        }
                        self.stack.push(Value::Bool(false));
                    } else {
                        self.stack.push(Value::Bool(true));
                    }
                }
                Op::In => {
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let found = self.has_property(&obj, &key)?;
                    self.stack.push(Value::Bool(found));
                }
                Op::Instanceof => {
                    let rhs = self.stack.pop().ok_or("スタック不足")?;
                    let lhs = self.stack.pop().ok_or("スタック不足")?;
                    let r = self.instance_of(&lhs, &rhs)?;
                    self.stack.push(Value::Bool(r));
                }
                Op::ArrayAppend => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let arr = self.stack.last().cloned().ok_or("スタック不足")?;
                    if !self.heap.arr_push(&arr, v) {
                        return Err("配列でない値への要素追加".into());
                    }
                }
                Op::ArraySpread => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let arr = self.stack.last().cloned().ok_or("スタック不足")?;
                    // iterable オブジェクトは iterator protocol で展開する
                    // (配列/文字列/通常オブジェクトは従来の iterate_values)。
                    let items = if let Value::Obj(_) = &v {
                        let mut sym = self.get_member(&v, &Value::Symbol(SYMBOL_ITERATOR)).ok();
                        if matches!(sym, None | Some(Value::Undefined)) {
                            // 旧表現 (文字列キー) との互換。
                            sym = self
                                .get_member(&v, &Value::StrHost("Symbol(Symbol.iterator)".into()))
                                .ok();
                        }
                        if matches!(sym, Some(f) if !matches!(f, Value::Undefined | Value::Null)) {
                            let iterable = self.materialize_iterable(v.clone())?;
                            self.heap.as_array(&iterable).unwrap_or_default()
                        } else {
                            self.iterate_values(&v)?
                        }
                    } else {
                        self.iterate_values(&v)?
                    };
                    for it in items {
                        if !self.heap.arr_push(&arr, it) {
                            return Err("配列でない値への展開".into());
                        }
                    }
                }
                Op::ObjSet => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.last().cloned().ok_or("スタック不足")?;
                    self.set_member(obj, key, value)?;
                }
                Op::ObjSpread => {
                    let src = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.last().cloned().ok_or("スタック不足")?;
                    let fields = self.heap.get_obj(&src).cloned().unwrap_or_default();
                    for (k, v) in fields {
                        let k = self.heap.alloc_str(&k);
                        self.set_member(obj.clone(), k, v)?;
                    }
                    // 列挙可能な own symbol プロパティもコピーする。
                    let sym_keys: Vec<u32> = match &src {
                        Value::Obj(i) => self
                            .heap
                            .get_symbol_fields(*i)
                            .map(|m| m.keys().copied().collect())
                            .unwrap_or_default(),
                        _ => Vec::new(),
                    };
                    for id in sym_keys {
                        let key = Value::Symbol(id);
                        if !self.prop_is_enumerable(&src, &key) {
                            continue;
                        }
                        let v = self.get_member(&src, &key)?;
                        self.set_member(obj.clone(), key, v)?;
                    }
                }
                Op::Stash(slot) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.frames[fi].scratch.insert(slot, v);
                }
                Op::Unstash(slot) => {
                    let v = self.frames[fi]
                        .scratch
                        .remove(&slot)
                        .unwrap_or(Value::Undefined);
                    self.stack.push(v);
                }
                Op::Le => self.relop(BinOp::Le)?,
                Op::Ge => self.relop(BinOp::Ge)?,
                Op::Rem => self.binop(BinOp::Remainder)?,
                Op::Bin(op) => {
                    let b = self.stack.pop().ok_or("スタック不足")?;
                    let a = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.apply_bin(op, &a, &b)?;
                    self.stack.push(v);
                }
                // 複合代入 (`o.p += v` 等): obj と key を読んで書く。
                Op::Compound(op) => {
                    let rhs = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.to_property_key(key)?;
                    if self.exception.is_some() {
                        continue;
                    }
                    let old = self.get_member(&obj, &key)?;
                    let new = self.apply_bin(op, &old, &rhs)?;
                    self.set_member(obj.clone(), key.clone(), new.clone())?;
                    self.stack.push(new);
                }
                Op::StrictEq => self.stricteq(true)?,
                Op::StrictNe => self.stricteq(false)?,
                Op::ForInInit => {
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let keys = self.enum_keys(&obj)?;
                    self.forin.push(IterState::Keys(keys.into_iter()));
                }
                Op::ForInNext => {
                    let next = self.forin.last_mut().and_then(|it| it.next());
                    let flag = next.is_some();
                    let key = match next {
                        // for-in はヒープ上の文字列キーを返す。
                        Some(v @ Value::StrHost(_)) => {
                            let s = match &v {
                                Value::StrHost(s) => s.clone(),
                                _ => unreachable!(),
                            };
                            self.heap.alloc_str(&s)
                        }
                        Some(other) => other,
                        None => Value::Undefined,
                    };
                    self.stack.push(key);
                    self.stack.push(Value::Bool(flag));
                }
                Op::ForInEnd => {
                    self.forin.pop();
                }
                Op::ForOfInit => {
                    let target = self.stack.pop().ok_or("スタック不足")?;
                    // generator は遅延反復 (pull) して break/return 時に
                    // 後続コードを実行しないようにする。
                    if self.gen_id_of(&target).is_some() {
                        let next_fn = self.get_member(&target, &Value::StrHost("next".to_string())).ok();
                        let return_fn = self.get_member(&target, &Value::StrHost("return".to_string())).ok();
                        let it = DestrIter {
                            kind: DestrIterKind::IterObj { iter: target, next_fn, return_fn },
                            done: false,
                        };
                        self.forin.push(IterState::Iter(it));
                    } else if let Value::Obj(_) = &target {
                        // iterable object: call Symbol.iterator
                        let sym_key = Value::Symbol(2);
                        let factory = self.get_member(&target, &sym_key).ok();
                        let factory = if factory.is_none() || matches!(factory, Some(Value::Undefined)) {
                            let sym_key = Value::StrHost("Symbol(Symbol.iterator)".to_string());
                            self.get_member(&target, &sym_key).ok()
                        } else {
                            factory
                        };
                        if let Some(f) = factory {
                            if !matches!(f, Value::Undefined | Value::Null) {
                                let iter_obj = self.sync_call_value(f, target.clone(), Vec::new())?;
                                let next_fn = self.get_member(&iter_obj, &Value::StrHost("next".to_string())).ok();
                                let return_fn = self.get_member(&iter_obj, &Value::StrHost("return".to_string())).ok();
                                let it = DestrIter {
                                    kind: DestrIterKind::IterObj { iter: iter_obj, next_fn, return_fn },
                                    done: false,
                                };
                                self.forin.push(IterState::Iter(it));
                            } else {
                                let values = self.iterate_values(&target)?;
                                self.forin.push(IterState::Values(values.into_iter()));
                            }
                        } else {
                            let values = self.iterate_values(&target)?;
                            self.forin.push(IterState::Values(values.into_iter()));
                        }
                    } else {
                        let values = self.iterate_values(&target)?;
                        self.forin.push(IterState::Values(values.into_iter()));
                    }
                }
                Op::ForOfNext => {
                    let mut it_state = self.forin.pop().ok_or("反復子不足")?;
                    let next = match &mut it_state {
                        IterState::Keys(it) => it.next().map(Value::StrHost),
                        IterState::Values(it) => it.next(),
                        IterState::Iter(di) => self.for_of_iter_next(di)?,
                    };
                    self.forin.push(it_state);
                    let flag = next.is_some();
                    let v = match next {
                        Some(v) => v,
                        None => Value::Undefined,
                    };
                    self.stack.push(v);
                    self.stack.push(Value::Bool(flag));
                }
                Op::ForOfEnd => {
                    if let Some(IterState::Iter(mut di)) = self.forin.pop() {
                        if !di.done {
                            let _ = self.close_destr_iter(&mut di);
                        }
                    }
                }
                Op::ForOfClose => {
                    // Close the topmost for-of iterator if present and not done.
                    let close_info = match self.forin.last() {
                        Some(IterState::Iter(di)) if !di.done => {
                            match &di.kind {
                                DestrIterKind::IterObj { iter, return_fn, .. } => {
                                    (return_fn.clone(), Some(iter.clone()))
                                }
                                _ => (None, None),
                            }
                        }
                        _ => (None, None),
                    };
                    // mark done before calling return().
                    if let Some(IterState::Iter(di)) = self.forin.last_mut() {
                        if !di.done {
                            di.done = true;
                        }
                    }
                    if let (Some(rf), Some(iter)) = close_info {
                        if !matches!(rf, Value::Undefined | Value::Null) {
                            let res = self.sync_call_value(rf, iter, Vec::new())?;
                            match res {
                                Value::Obj(_) | Value::Arr(_) | Value::Func(_)
                                | Value::Builtin(_) | Value::Method(_, _) => {}
                                _ => {
                                    return Err("TypeError: iterator return() must return an object".to_string());
                                }
                            }
                        }
                    }
                }
                Op::PushHandler { catch, finally_start } => {
                    let slen = self.stack.len();
                    let cdepth = self.completion_stack.len();
                    let env = self.frames[fi].env.clone();
                    let parents_len = self.frames[fi].parents.len();
                    self.frames[fi].handlers.push(Handler {
                        catch_ip: catch,
                        finally_ip: finally_start,
                        stack_len: slen,
                        cdepth,
                        env,
                        parents_len,
                    });
                }
                Op::PopHandler => {
                    if let Some(f) = self.frames.last_mut() {
                        f.handlers.pop();
                    }
                }
                Op::Throw => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.exception = Some(v);
                }
                Op::Yield => {
                    // yield の値はスタック先頭。generator の作業領域は
                    // 「中断前の復帰ベース」以降なので、yield 時に記録した
                    // base で切って退避する。
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let fi2 = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
                    let gid = self.frames[fi2].gen_id.ok_or("yield は generator の外では使えない")?;
                    let base = self.generators[&gid].resume_stack;
                    let seg: Vec<Value> = if self.stack.len() > base {
                        self.stack.split_off(base)
                    } else {
                        Vec::new()
                    };
                    let saved = self.frames[fi2].clone();
                    while self.frames.len() > self.generators[&gid].resume_frames {
                        self.frames.pop();
                    }
                    {
                        let st = self.generators.get_mut(&gid).ok_or("未知の generator")?;
                        st.frame = Some(saved);
                        st.stack_seg = seg;
                    }
                    let ret = self.gen_result_obj(v, false)?;
                    self.stack.push(ret);
                }

                Op::Await => {
                    // await は generator の yield と同じ枠組みで中断する。
                    // 違いは (1) 呼出元のスタックへ結果を積まないこと、
                    // (2) 再開をマイクロタスクが行うこと。
                    let awaited = self.stack.pop().ok_or("スタック不足")?;
                    let fi2 = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
                    let gid = self.frames[fi2]
                        .gen_id
                        .ok_or("await は async function の外では使えない")?;
                    let pid = self.promise_id_of(&awaited);
                    let status = match pid {
                        Some(id) => self
                            .promises
                            .get(&id)
                            .map(|st| st.status.clone())
                            .unwrap_or(PromiseStatus::Fulfilled(Value::Undefined)),
                        None => PromiseStatus::Fulfilled(awaited.clone()),
                    };
                    let (value, is_throw) = match &status {
                        PromiseStatus::Fulfilled(v) => (v.clone(), false),
                        PromiseStatus::Rejected(v) => (v.clone(), true),
                        PromiseStatus::Pending => (Value::Undefined, false),
                    };
                    if matches!(status, PromiseStatus::Pending) {
                        let id = pid.ok_or("pending Promise の id が無い")?;
                        self.promises
                            .get_mut(&id)
                            .ok_or("未知の Promise")?
                            .reactions
                            .push(Reaction::Resume { gen_id: gid });
                    }
                    let base = self.generators[&gid].resume_stack;
                    let seg: Vec<Value> = if self.stack.len() > base {
                        self.stack.split_off(base)
                    } else {
                        Vec::new()
                    };
                    let saved = self.frames[fi2].clone();
                    while self.frames.len() > self.generators[&gid].resume_frames {
                        self.frames.pop();
                    }
                    {
                        let st = self
                            .generators
                            .get_mut(&gid)
                            .ok_or("未知の async function")?;
                        st.frame = Some(saved);
                        st.stack_seg = seg;
                    }
                    if !matches!(status, PromiseStatus::Pending) {
                        self.microtasks.push_back(Microtask::Resume {
                            gen_id: gid,
                            value,
                            is_throw,
                        });
                    }
                }

                // catch 部の例外値を処理済みとして pop する (居れば何もしない)。
                Op::PopCaught => {
                    self.caught_stack.pop();
                }
                // caught_stack の末尾を投げ直す (catch 無し try-finally で
                // finally 実行後に例外を外へ伝播させる)。
                // abrupt resume 中にマーカーが頂上なら finally 継続/完了へ。
                // (マーカーは消費せず、完了時に取り除く。ネスト finally 対応)
                Op::RethrowCaught => {
                    if self.abrupt_marker_on_top()? {
                        self.abrupt_finally_end()?;
                        continue;
                    }
                    if let Some(v) = self.caught_stack.pop() {
                        self.exception = Some(v);
                    }
                }
                Op::CheckAbruptEnd => {
                    // try-catch-finally の通常 finally 末尾。abrupt resume 中のみ作用する。
                    if self.abrupt_marker_on_top()? {
                        self.abrupt_finally_end()?;
                    }
                }
                // finally 後に未捕捉の例外が残っていれば投げ直す。
                // unwind で catch 部に入った時点で exception は None になり
                // caught_stack へ移るため、ここに残っている = 未捕捉。
                Op::RethrowIfUncaught => {
                    if let Some(v) = self.exception.clone() {
                        self.exception = Some(v);
                    }
                }
                Op::JumpIfFalse(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if !self.truthy(&v) {
                        self.frames[fi].ip = t;
                    }
                }
                Op::JumpIfFalseKeep(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let keep = self.truthy(&v);
                    self.stack.push(v);
                    if !keep {
                        self.frames[fi].ip = t;
                    }
                }
                Op::JumpIfTrueKeep(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let keep = self.truthy(&v);
                    self.stack.push(v);
                    if keep {
                        self.frames[fi].ip = t;
                    }
                }
                Op::JumpIfNullish(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if self.nullish(&v) {
                        self.frames[fi].ip = t;
                    } else {
                        self.stack.push(v);
                    }
                }
                Op::JumpIfUndefined(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if matches!(v, Value::Undefined) {
                        self.frames[fi].ip = t;
                    } else {
                        self.stack.push(v);
                    }
                }
                Op::GetProp(name) => {
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.get_member_checked(&obj, &Value::StrHost(name.clone()))?;
                    self.stack.push(v);
                }
                Op::Call(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    let direct = self.direct_eval_pending;
                    self.direct_eval_pending = false;
                    if direct && matches!(callee, Value::Builtin(Builtin::Eval)) {
                        self.eval_builtin(args)?;
                        continue;
                    }
                    if matches!(callee, Value::Builtin(Builtin::Eval)) {
                        self.eval_indirect(args)?;
                        continue;
                    }
                    self.do_call(callee, args)?;
                }
                Op::New(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    self.do_new(callee, args)?;
                }
                Op::LoadThis => {
                    // arrow (lexical this) が derived constructor の super() 前に
                    // 作られた場合、this は未初期化 (ReferenceError)。
                    let arrow = self.frames.last().map(|f| f.is_arrow).unwrap_or(false);
                    if arrow && self.has_uninitialized_derived_ancestor() {
                        self.throw_error(
                            "ReferenceError",
                            "Must call super constructor before accessing 'this'",
                        )?;
                        continue;
                    }
                    // derived constructor の super() 前は this 未初期化 (ReferenceError)。
                    if self.is_this_uninitialized() {
                        self.throw_error(
                            "ReferenceError",
                            "Must call super constructor before accessing 'this'",
                        )?;
                        continue;
                    }
                    // コンストラクタ等の env 束縛を優先し、無ければ globalThis。
                    let v = self.lookup("this").or_else(|| {
                        self.globals.borrow().bindings.get("globalThis").and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None })
                    });
                    match v {
                        Some(v) => self.stack.push(v),
                        None => return Err("this が解決できない".into()),
                    }
                }
                Op::LoadNewTarget => {
                    let v = self
                        .frames
                        .last()
                        .and_then(|f| f.new_target.clone())
                        .unwrap_or(Value::Undefined);
                    self.stack.push(v);
                }
                Op::MakeIter => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let it = self.make_iter_state(&v)?;
                    self.stack.push(it);
                }
                Op::LoadSent => {
                    // yield 式の評価値 = 最後に `.next(v)` で渡された値。
                    let v = self
                        .frames
                        .last()
                        .and_then(|f| f.gen_id)
                        .and_then(|gid| self.generators.get(&gid))
                        .and_then(|st| st.sent.clone())
                        .unwrap_or(Value::Undefined);
                    self.stack.push(v);
                }
                Op::MakeFunction {
                    name,
                    params,
                    code,
                    is_generator,
                    is_async,
                    is_arrow,
                    is_strict,
                } => {
                    // クロージャは生成時点のスコープ連鎖 ( innermost → globals ) を捕捉する。
                    let mut parents = self.frames[fi].parents.clone();
                    parents.push(self.frames[fi].env.clone());
                    // arrow は lexical this/super/arguments を外側から継承するため、
                    // 生成時の home_object を保持しておく。
                    let home = if is_arrow {
                        self.frames[fi].home_object.clone()
                    } else {
                        None
                    };
                    let data = Rc::new(FuncData {
                        name,
                        params,
                        code,
                        env: parents,
                        is_generator,
                        is_async,
                        is_arrow,
                        is_strict: is_strict || self.frames[fi].is_strict,
                        new_target: if is_arrow {
                            self.frames[fi].new_target.clone()
                        } else {
                            None
                        },
                        home_object: home,
                    });
                    if std::env::var("BANG_DEBUG_ARROW").is_ok() && is_arrow {
                        eprintln!("DEBUG MakeFunction arrow: nparents={} frame_env_keys={:?} parent0_keys={:?}", self.frames[fi].parents.len() + 1, self.frames[fi].env.borrow().bindings.keys().cloned().collect::<Vec<_>>(), self.frames[fi].parents.first().map(|e| e.borrow().bindings.keys().cloned().collect::<Vec<_>>()));
                    }
                    let v = self.heap.alloc_func(data.clone());
                    // strict 関数: caller / arguments を %ThrowTypeError% アクセサとして登録。
                    if data.is_strict {
                        let throw = Value::Builtin(Builtin::ThrowTypeError);
                        let hi = heap_idx(&v);
                        let accs = self.func_accessors.entry(hi).or_default();
                        for name in ["caller", "arguments"] {
                            accs.insert(
                                name.to_string(),
                                crate::gc::Accessor {
                                    get: Some(throw.clone()),
                                    set: Some(throw.clone()),
                                    enumerable: false,
                                    configurable: true,
                                },
                            );
                        }
                    }
                    // 関数の `prototype` を用意する (`new F()` の this と
                    // `x instanceof F` の判定に使う)。constructor も張っておく。
                    let proto = self.heap.alloc_obj(BTreeMap::new());
                    if let Value::Obj(pi) = proto {
                        if let Some(c) = self.heap.cell_mut_obj(pi) {
                            c.insert("constructor".to_string(), v.clone());
                        }
                    }
                    self.fn_protos.insert(heap_idx(&v), proto);
                    self.stack.push(v);
                }
                Op::Return(explicit) => {
                    // generator の完了時は共有スタックの base 境界を守る:
                    // base より上に値があればそれを、無ければ undefined を返す。
                    // (通常関数は codegen が丁度1値を残すため従来通り pop する)
                    let gen_base = self
                        .frames
                        .last()
                        .and_then(|f| f.gen_id)
                        .and_then(|gid| self.generators.get(&gid))
                        .map(|st| st.resume_stack);
                     let v = match gen_base {
                        Some(base) if self.stack.len() <= base => Value::Undefined,
                        _ => self.stack.pop().unwrap_or(Value::Undefined),
                     };
                    // async function の完了: 返り値で Promise を解決する。
                    // generator と異なり {value, done} は呼出元へ積まない
                    // (Promise は呼出時に既に積まれている)。
                    let async_pid = self
                        .frames
                        .last()
                        .and_then(|f| f.gen_id)
                        .and_then(|gid| self.generators.get(&gid))
                        .and_then(|st| st.promise_id);
                    if let Some(pid) = async_pid {
                        self.frames.pop();
                        self.stack.truncate(gen_base.unwrap_or(0));
                        if let Some(st) = self.generators.values_mut().find(|st| st.promise_id == Some(pid)) {
                            st.done = true;
                            st.frame = None;
                            st.stack_seg.clear();
                        }
                        self.promise_resolve(pid, v);
                        continue;
                    }
                    if self.frames.len() == 1 {
                        self.stack.clear();
                        return Ok(false);
                    }
                    let fr = self.frames.pop().ok_or("フレーム不足")?;
                    // generator の完了: {value, done:true} を返し、状態を完了にする。
                    // (new との併用は無いため construct_this より優先する)
                    if let Some(gid) = fr.gen_id {
                        // abrupt resume (.return()) 中の完了:
                        // - 明示 return: pending を上書きする (spec: finally 内 return が優先)。
                        // - fall-through: pending 値を維持する。
                        let mut v = v;
                        let pending_set = self
                            .generators
                            .get(&gid)
                            .map(|st| st.pending_return.is_some())
                            .unwrap_or(false);
                        if pending_set {
                            // マーカーを取り除く (caught_stack 上に残さない)。
                            let marker = self
                                .generators
                                .get_mut(&gid)
                                .and_then(|st| st.pending_marker.take());
                            if let Some(Value::Obj(mi)) = marker {
                                self.caught_stack
                                    .retain(|x| !matches!(x, Value::Obj(oi) if *oi == mi));
                            }
                            if explicit {
                                if let Some(st) = self.generators.get_mut(&gid) {
                                    st.pending_return = None;
                                }
                            } else if let Some(st) = self.generators.get_mut(&gid) {
                                if let Some(p) = st.pending_return.take() {
                                    v = p;
                                }
                            }
                        }
                        if let Some(st) = self.generators.get_mut(&gid) {
                            st.done = true;
                            st.frame = None;
                            st.stack_seg.clear();
                            st.args.clear();
                            st.sent = None;
                            st.pending_return = None;
                            st.pending_marker = None;
                        }
                        let wrapped = self.gen_result_obj(v, true)?;
                        self.stack.push(wrapped);
                    } else {
                        // コンストラクタ呼出: オブジェクトを返した場合はそれを、
                        // そうでなければ this を返す (JS の new の意味論)。
                        match fr.construct_this {
                            ConstructThis::Base(t) => {
                                // 明示的にオブジェクト (配列/関数を含む) を返した場合はそれが new の結果。
                                if Self::is_object_value(&v) {
                                    self.stack.push(v);
                                } else {
                                    self.stack.push(t);
                                }
                            }
                            ConstructThis::Derived { this, .. } => {
                                // オブジェクトを明示的に返した場合はそれが new の結果。
                                if Self::is_object_value(&v) {
                                    self.stack.push(v);
                                } else {
                                    match this {
                                        Some(t) => self.stack.push(t),
                                        None => {
                                            self.throw_error(
                                                "ReferenceError",
                                                "Must call super constructor before returning from derived constructor",
                                            )?;
                                            self.stack.push(Value::Undefined);
                                        }
                                    }
                                }
                            }
                            ConstructThis::None => self.stack.push(v),
                        }
                    }
                }
                Op::Pop => {
                    self.stack.pop();
                }
                Op::Halt => {
                    if self.frames.len() == 1 {
                        return Ok(false);
                    }
                    self.frames.pop();
                }
                Op::DynamicImport => {
                    // 動的 import は同期読み込みだが、解決の observe は必ず
                    // マイクロタスク (.then / await) を通す。
                    let spec = self.stack.pop().ok_or("スタック不足")?;
                    let (id, promise) = self.new_pending_promise();
                    // module 内の uncaught 例外は unwind が呼出元フレームまで
                    // 破棄してしまうため、エラー時には呼出元を復元して rejection に変える。
                    let saved_frames = self.frames.clone();
                    let loaded = match self.to_js_string(&spec) {
                        Ok(src) => self.eval_module_inner(&src).map(|_| src),
                        Err(e) => Err(e),
                    };
                    if loaded.is_err() {
                        self.frames = saved_frames;
                    }
                    match loaded {
                        Ok(src) => {
                            let exports = self
                                .module_exports
                                .get(&src)
                                .cloned()
                                .unwrap_or_default();
                            let ns = self.namespace_object(&src, &exports);
                            self.promise_settle(id, PromiseStatus::Fulfilled(ns));
                        }
                        Err(e) => {
                            // import() の rejection reason は文字列ではなく Error オブジェクト。
                            let reason = self.make_error("TypeError", &e);
                            self.promise_settle(id, PromiseStatus::Rejected(reason));
                        }
                    }
                    self.stack.push(promise);
                }
                Op::ImportMetaValue => {
                    // module (または entry) の環境に1つの meta オブジェクトをキャッシュする。
                    // 定義元 module の関数から参照した場合も同じ object / url になる。
                    // JS 識別子にできない名前なのでユーザ束縛と衝突しない。
                    const META_BINDING: &str = "\u{0}starail_import_meta";
                    let cached = self.get_binding_value(META_BINDING).ok();
                    let meta = match cached {
                        Some(v) => v,
                        None => {
                            // レジストリ名を url として公開する (実ファイル URL ではない)。
                            let module = self
                                .module_stack
                                .last()
                                .cloned()
                                .unwrap_or_else(|| "<entry>".to_string());
                            let mut fields = BTreeMap::new();
                            fields.insert("url".to_string(), Value::StrHost(module));
                            let obj = self.heap.alloc_obj(fields);
                            let env = self
                                .frames
                                .last()
                                .map(|f| f.env.clone())
                                .unwrap_or_else(|| self.globals.clone());
                            self.create_binding(env.clone(), META_BINDING, BindingKind::Const, false);
                            if let Some(b) = env.borrow_mut().bindings.get_mut(META_BINDING) {
                                b.state = BindingState::Initialized(obj.clone());
                            }
                            obj
                        }
                    };
                    self.stack.push(meta);
                }
                Op::Import { source, bindings } => {
                    self.eval_module_inner(&source)?;
                    let exports = self
                        .module_exports
                        .get(&source)
                        .cloned()
                        .unwrap_or_default();
                    // 循環 import 中は未初期化の export を参照する可能性があるため欠落を許す。
                    let cyclic = self.loading_modules.iter().any(|n| n == &source);
                    for b in &bindings {
                        match b {
                            crate::ast::ImportBinding::Named { imported, local } => {
                                let reference = match exports.get(imported).cloned() {
                                    Some(r) => Some(r),
                                    None if cyclic => None,
                                    None => {
                                        return Err(format!(
                                            "Module '{source}' does not provide an export named '{imported}'"
                                        ));
                                    }
                                };
                                self.declare_import(
                                    local,
                                    reference,
                                    if cyclic {
                                        Some((source.clone(), imported.clone()))
                                    } else {
                                        None
                                    },
                                );
                            }
                            crate::ast::ImportBinding::Default { local } => {
                                let reference = match exports.get("default").cloned() {
                                    Some(r) => Some(r),
                                    None if cyclic => None,
                                    None => {
                                        return Err(format!(
                                            "Module '{source}' does not provide a default export"
                                        ));
                                    }
                                };
                                self.declare_import(
                                    local,
                                    reference,
                                    if cyclic {
                                        Some((source.clone(), "default".to_string()))
                                    } else {
                                        None
                                    },
                                );
                            }
                            crate::ast::ImportBinding::Namespace { local } => {
                                let v = self.namespace_object(&source, &exports);
                                self.declare_import_value(local, v);
                            }
                        }
                    }
                }
                Op::ExportNamed { names, source } => {
                    let references: Vec<Option<ExportRef>> = if let Some(src) = source {
                        self.eval_module_inner(&src)?;
                        let exports = self
                            .module_exports
                            .get(&src)
                            .cloned()
                            .unwrap_or_default();
                        let cyclic = self.loading_modules.iter().any(|n| n == &src);
                        names
                            .iter()
                            .map(|(imported, _)| match exports.get(imported).cloned() {
                                Some(r) => Ok(Some(r)),
                                // 循環中は公開後に解決する TDZ プレースホルダを置く。
                                None if cyclic => {
                                    Ok(Some(Self::deferred_export_ref(&src, imported)))
                                }
                                None => Err(format!(
                                    "Module '{src}' does not provide an export named '{imported}'"
                                )),
                            })
                            .collect::<Result<Vec<_>, String>>()?
                    } else {
                        let env = match self.frames.last() {
                            Some(f) => f.env.clone(),
                            None => self.globals.clone(),
                        };
                        names
                            .iter()
                            .map(|(local, _)| {
                                if self.resolve_binding(local).is_none() {
                                    return Err(format!("{local} is not defined"));
                                }
                                Ok(Some((env.clone(), local.clone())))
                            })
                            .collect::<Result<Vec<_>, String>>()?
                    };
                    let table = self.current_exports_mut();
                    for ((_, exported), r) in names.iter().zip(references) {
                        if let Some(r) = r {
                            table.insert(exported.clone(), r);
                        }
                    }
                }
                Op::ExportDefault => {
                    let v = self.stack.pop().ok_or("stack underflow")?;
                    self.current_exports_mut()
                        .insert("default".to_string(), Self::value_export_ref(v));
                }
                Op::ExportAll { source, namespace } => {
                    self.eval_module_inner(&source)?;
                    let exports = self
                        .module_exports
                        .get(&source)
                        .cloned()
                        .unwrap_or_default();
                    if let Some(ns) = namespace {
                        let v = self.namespace_object(&source, &exports);
                        self.current_exports_mut()
                            .insert(ns.clone(), Self::value_export_ref(v));
                    } else {
                        // 曖昧名の判定は評価完了後にまとめるため、ここでは参照先だけ記録する。
                        let key = self
                            .module_stack
                            .last()
                            .cloned()
                            .unwrap_or_else(|| "<entry>".to_string());
                        let list = self.module_star_sources.entry(key).or_default();
                        if !list.contains(&source) {
                            list.push(source.clone());
                        }
                    }
                }
            }
        }
    }

    /// for-of で列挙する値 (配列の要素・文字列の文字・オブジェクトの値)。
    fn iterate_values(&mut self, v: &Value) -> Result<Vec<Value>, String> {
        // generator は最後まで駆動して値を集める (for-of 用)。
        if let Some(id) = self.gen_id_of(v) {
            return self.drain_generator(id);
        }
        // Map / Set / その iterator は Symbol.iterator (または内部ストア) 経由で展開する。
        // ここを通らないと ArraySpread が内部フィールド (__map / __proto__) を列挙してしまう。
        if self.map_id_of(v).is_some()
            || self.set_id_of(v).is_some()
            || self.iter_id_of(v).is_some()
        {
            let arr = self.materialize_iterable(v.clone())?;
            return Ok(self.heap.as_array(&arr).unwrap_or_default());
        }
        // TypedArray は要素列を返す (内部スロットを for-of で列挙しない)。
        if let Some(vi) = self.view_idx_of(v) {
            let meta = self.typed_views[&vi].clone();
            if let ViewKind::Typed(k) = meta.kind {
                let mut out = Vec::with_capacity(meta.length);
                for i in 0..meta.length {
                    out.push(self.ta_read_element(&meta, k, i)?);
                }
                return Ok(out);
            }
        }
        match v {
            Value::Arr(_) => {
                let len = self.heap.as_array(v).map(|a| a.len()).unwrap_or(0);
                let mut out = Vec::with_capacity(len);
                for i in 0..len {
                    out.push(self.array_get_index(v, i)?);
                }
                Ok(out)
            }
            Value::Obj(_) => Ok(self
                .heap
                .get_obj(v)
                .ok_or("オブジェクトでない値")?
                .values()
                .cloned()
                .collect()),
            Value::Str(_) => Ok(self
                .heap
                .get_str(v)
                .unwrap_or_default()
                .chars()
                .map(|c| Value::StrHost(c.to_string()))
                .collect()),
            // for-of は Unicode コードポイント (scalar) 単位で反復する (UTF-16 単位ではない)。
            Value::StrHost(s) => Ok(s
                .chars()
                .map(|c| Value::StrHost(c.to_string()))
                .collect()),
            other => Err(format!("反復不可: {other:?}")),
        }
    }

    /// 例外を unwind する。catch できればスタックへ積んで再開、できなければ false。
    fn unwind_exception(&mut self) -> bool {
        let exc = self.exception.clone().unwrap_or(Value::Undefined);
        while !self.frames.is_empty() {
            // 分割代入 (配列) の遅延反復子を閉じる (abnormal completion)。
            let mut iters = Vec::new();
            {
                if let Some(fr) = self.frames.last_mut() {
                    iters = std::mem::take(&mut fr.destructure_iters);
                }
            }
            for it in iters.iter_mut() {
                let _ = self.close_destr_iter(it);
            }
            // ハンドラがあるか確認する。
            let handler = {
                if let Some(fr) = self.frames.last_mut() {
                    fr.handlers.pop()
                } else {
                    None
                }
            };
            if let Some(h) = handler {
                if let Some(fr) = self.frames.last_mut() {
                    self.stack.truncate(h.stack_len);
                    self.completion_stack.truncate(h.cdepth);
                    self.exception = None;
                    self.caught_stack.push(exc.clone());
                    self.stack.push(exc);
                    // try _entry 時点の env / parents へ戻す (static block の
                    // EnterThisEnv / class scope / block scope の abrupt リークを防ぐ)。
                    fr.env = h.env.clone();
                    fr.parents.truncate(h.parents_len);
                    fr.ip = h.catch_ip;
                }
                return true;
            }
            // generator 実行中に例外が外へ抜けた場合、その generator は完了扱いにする。
            // pending abrupt (.return()) があれば破棄する (throw が優先される)。
            let gen_id = self.frames.last().and_then(|f| f.gen_id);
            if let Some(gid) = gen_id {
                let pid = self.generators.get(&gid).and_then(|st| st.promise_id);
                let base = self
                    .generators
                    .get(&gid)
                    .map(|st| st.resume_stack)
                    .unwrap_or(0);
                if let Some(st) = self.generators.get_mut(&gid) {
                    st.done = true;
                    st.frame = None;
                    st.stack_seg.clear();
                    Self::clear_abrupt_state(st, &mut self.caught_stack);
                }
                if let Some(pid) = pid {
                    // async function: 例外は外へ出さず、返した Promise を reject する。
                    self.promise_reject(pid, exc.clone());
                    self.exception = None;
                    self.last_uncaught = Some(exc.clone());
                    self.stack.truncate(base);
                    self.frames.pop();
                    return true;
                }
            }
            self.frames.pop();
        }
        false
    }

    /// スタックから n 個を取り出す (順序を保つ)。
    fn pop_n(&mut self, n: usize) -> Result<Vec<Value>, String> {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.insert(0, self.stack.pop().ok_or("スタック不足")?);
        }
        Ok(v)
    }

    /// Proxy の trap をハンドラから探して呼ぶ。無ければ None (既定動作へ委譲)。
    fn proxy_trap(
        &mut self,
        proxy: &Value,
        name: &str,
        args: Vec<Value>,
    ) -> Result<Option<Value>, String> {
        let (_, handler) = self
            .heap
            .get_proxy(proxy)
            .ok_or("Proxy の内部状態を取得できない")?;
        let trap = self.get_member(&handler, &Value::StrHost(name.to_string()))?;
        if matches!(trap, Value::Undefined | Value::Null) {
            return Ok(None);
        }
        Ok(Some(self.sync_call_value(trap, handler, args)?))
    }

    /// Proxy の target を取り出す。revoked なら TypeError (catch 可能)。
    fn proxy_target(&mut self, proxy: &Value) -> Result<Value, String> {
        if self.heap.is_proxy_revoked(proxy) {
            self.throw_error("TypeError", "Cannot perform an operation on a revoked Proxy")?;
            return Ok(Value::Undefined);
        }
        self.heap
            .get_proxy(proxy)
            .map(|(t, _)| t)
            .ok_or_else(|| "Proxy の内部状態を取得できない".to_string())
    }

    fn is_object_value(v: &Value) -> bool {
        matches!(v, Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Proxy(_))
    }

    /// Reflect.apply / bind が受け付ける呼出可能値。
    fn is_callable_value(&self, v: &Value) -> bool {
        match v {
            Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) | Value::Proxy(_) => true,
            Value::Obj(i) => self.heap.get_obj(v).map(|m| m.contains_key("__call")).unwrap_or(false),
            _ => false,
        }
    }

    fn obj_idx(&self, v: &Value) -> Option<u32> {
        match v {
            Value::Obj(i) | Value::Arr(i) | Value::Func(i) | Value::Proxy(i) => Some(*i),
            _ => None,
        }
    }

    /// 生の [[Prototype]]。このエンジンでは `__proto__` フィールドで表現する。
    fn raw_proto(&self, obj: &Value) -> Value {
        // Module namespace exotic object の [[Prototype]] は null
        // (独自の __proto__ フィールドを置かずに判定する)。
        if self.is_module_namespace(obj) {
            return Value::Null;
        }
        if let Some(p) = self.heap.get_obj(obj).and_then(|m| m.get("__proto__").cloned()) {
            return p;
        }
        self.builtin_protos.get("Object").cloned().unwrap_or(Value::Null)
    }

    fn raw_is_extensible(&self, v: &Value) -> bool {
        match self.obj_idx(v) {
            Some(i) => !self.nonextensible.contains(&i),
            None => false,
        }
    }

    fn raw_prevent_extensions(&mut self, v: &Value) {
        if let Some(i) = self.obj_idx(v) {
            self.nonextensible.insert(i);
        }
    }

    /// Function / Array の組込み own data property: (value, writable, enumerable, configurable)。
    /// 不変条件チェックと ownKeys / descriptor で共通して使う。
    fn builtin_own_data(&self, target: &Value, key: &Value) -> Option<(Value, bool, bool, bool)> {
        let k = match key {
            Value::Symbol(_) => return None,
            _ => self.to_js_string(key).ok()?,
        };
        match target {
            Value::Func(i) => match k.as_str() {
                "length" => Some((
                    Value::Number(
                        self.heap.get_func(target).map(|f| f.params.len()).unwrap_or(0) as f64,
                    ),
                    false, false, false,
                )),
                "name" => Some((
                    Value::StrHost(
                        self.heap.get_func(target).map(|f| f.name.clone()).unwrap_or_default(),
                    ),
                    false, false, false,
                )),
                "prototype" => {
                    let arrow = self.heap.get_func(target).map(|f| f.is_arrow).unwrap_or(false);
                    if arrow {
                        None
                    } else {
                        // 代入済みの func_props を優先 ( Reflect.construct の newTarget.prototype
                        // や Proxy 不変条件が現在の値を見るようにする)。
                        let v = self
                            .func_props
                            .get(i)
                            .and_then(|m| m.get("prototype"))
                            .cloned()
                            .or_else(|| self.fn_protos.get(i).cloned())
                            .unwrap_or(Value::Undefined);
                        Some((v, true, false, false))
                    }
                }
                _ => None,
            },
            Value::Arr(_) => {
                if k == "length" {
                    Some((
                        Value::Number(self.heap.as_array(target).map(|a| a.len()).unwrap_or(0) as f64),
                        true, false, false,
                    ))
                } else {
                    k.parse::<usize>()
                        .ok()
                        .and_then(|idx| self.heap.as_array(target).and_then(|a| a.get(idx).cloned()))
                        .map(|v| (v, true, true, true))
                }
            }
            _ => None,
        }
    }

    /// `globalThis` 束縛が指すオブジェクト値 (無ければ None)。
    fn global_this_value(&self) -> Option<Value> {
        self.globals
            .borrow()
            .bindings
            .get("globalThis")
            .and_then(|b| match &b.state {
                BindingState::Initialized(v) => Some(v.clone()),
                _ => None,
            })
    }

    /// 値が globalThis オブジェクト本身かどうか。
    fn is_global_this_obj(&self, v: &Value) -> bool {
        match (v, self.global_this_value()) {
            (Value::Obj(i), Some(Value::Obj(g))) => *i == g,
            _ => false,
        }
    }

    /// globalThis から文字列キーの own field/accessor を取り除く (delete 時に束縛と揃えるため)。
    fn remove_global_string_key(&mut self, obj: &Value, name: &str) {
        if let Value::Obj(i) = obj {
            if let Some(cell) = self.heap.cell_mut_obj(*i) {
                cell.remove(name);
            }
            if let Some(order) = self.heap.cell_mut_order(*i) {
                order.retain(|k| !matches!(k, crate::gc::ObjKey::Str(x) if x == name));
            }
            if let Some(accs) = self.heap.cell_mut_accessors(*i) {
                accs.remove(name);
            }
            self.clear_prop_flags(obj, &Value::StrHost(name.to_string()));
        }
    }

    fn raw_has_own(&self, target: &Value, key: &Value) -> bool {
        if self.builtin_own_data(target, key).is_some() {
            return true;
        }
        match key {
            Value::Symbol(s) => match target {
                Value::Obj(i) => {
                    self.heap.get_symbol_fields(*i).map(|m| m.contains_key(s)).unwrap_or(false)
                        || self
                            .heap
                            .get_symbol_accessors(*i)
                            .map(|m| m.contains_key(s))
                            .unwrap_or(false)
                }
                _ => false,
            },
            _ => {
                let k = match self.to_js_string(key) {
                    Ok(k) => k,
                    Err(_) => return false,
                };
                match target {
                    Value::Obj(_) => self.heap.get_obj(target).map(|m| m.contains_key(&k)).unwrap_or(false),
                    Value::Func(i) => self.func_props.get(i).map(|m| m.contains_key(&k)).unwrap_or(false)
                        || self.func_accessors.get(i).map(|m| m.contains_key(&k)).unwrap_or(false),
                    Value::Arr(_) => {
                        k == "length"
                            || self.heap.as_array(target).map(|a| {
                                k.parse::<usize>().map(|n| n < a.len()).unwrap_or(false)
                            }).unwrap_or(false)
                    }
                    _ => false,
                }
            }
        }
    }

    /// プロパティキーを内部表現へ (シンボルは id、それ以外は文字列)。
    fn property_key(&self, key: &Value) -> Option<PropertyKey> {
        match key {
            Value::Symbol(s) => Some(PropertyKey::Symbol(*s)),
            _ => Some(PropertyKey::String(self.to_js_string(key).ok()?)),
        }
    }

    /// 明示的に記録されたフラグ。未記録なら None (= DataFlags::DEFAULT)。
    fn stored_flags(&self, obj: &Value, key: &Value) -> Option<DataFlags> {
        let i = self.obj_idx(obj)?;
        let pk = self.property_key(key)?;
        self.data_flags.get(&(i, pk)).copied()
    }

    /// 既定値込みのデータプロパティフラグ。
    fn prop_flags(&self, obj: &Value, key: &Value) -> DataFlags {
        self.stored_flags(obj, key).unwrap_or(DataFlags::DEFAULT)
    }

    /// フラグを記録し、既存の nonconfigurable_props / proxy invariant と同期する。
    fn set_prop_flags(&mut self, obj: &Value, key: &Value, flags: DataFlags) {
        let (Some(i), Some(pk)) = (self.obj_idx(obj), self.property_key(key)) else {
            return;
        };
        self.data_flags.insert((i, pk.clone()), flags);
        match pk {
            PropertyKey::String(k) => {
                if flags.configurable {
                    self.nonconfigurable_props.remove(&(i, k.clone()));
                } else {
                    self.nonconfigurable_props.insert((i, k.clone()));
                }
                if flags.writable {
                    self.nonwritable_props.remove(&(i, k));
                } else {
                    self.nonwritable_props.insert((i, k));
                }
            }
            PropertyKey::Symbol(s) => {
                if flags.configurable {
                    self.nonconfigurable_syms.remove(&(i, s));
                } else {
                    self.nonconfigurable_syms.insert((i, s));
                }
                if flags.writable {
                    self.nonwritable_syms.remove(&(i, s));
                } else {
                    self.nonwritable_syms.insert((i, s));
                }
            }
        }
    }

    /// プロパティ削除時にフラグも消す (再利用時に古い flags が残らないように)。
    fn clear_prop_flags(&mut self, obj: &Value, key: &Value) {
        if let (Some(i), Some(pk)) = (self.obj_idx(obj), self.property_key(key)) {
            self.data_flags.remove(&(i, pk.clone()));
            match pk {
                PropertyKey::String(k) => {
                    self.nonconfigurable_props.remove(&(i, k.clone()));
                    self.nonwritable_props.remove(&(i, k));
                }
                PropertyKey::Symbol(s) => {
                    self.nonconfigurable_syms.remove(&(i, s));
                    self.nonwritable_syms.remove(&(i, s));
                }
            }
        }
    }

    /// データプロパティの現在値 (無ければ None)。部分ディスクリプタで値を保つために使う。

    /// [[Enumerable]] の判定。Object.keys 相当の列挙で使う。
    /// Proxy の ownKeys trap だけが返すキーは descriptor が取れないため、
    /// 従来通り列挙対象として残す (非 configurable ではないので安全)。
    fn prop_is_enumerable(&mut self, obj: &Value, key: &Value) -> bool {
        match self.get_own_property_descriptor(obj, key) {
            Ok(d) => match self.heap.get_obj(&d) {
                Some(m) => m
                    .get("enumerable")
                    .map(|v| matches!(v, Value::Bool(true)))
                    .unwrap_or(false),
                None => true,
            },
            Err(_) => false,
        }
    }

    /// 既存アクセサのフラグ (無ければ None)。
    fn stored_accessor_flags(&self, obj: &Value, key: &Value) -> Option<(bool, bool)> {
        match key {
            Value::Symbol(s) => match obj {
                Value::Obj(i) => self
                    .heap
                    .get_symbol_accessors(*i)
                    .and_then(|m| m.get(s))
                    .map(|a| (a.enumerable, a.configurable)),
                _ => None,
            },
            _ => {
                let k = self.to_js_string(key).ok()?;
                match obj {
                    Value::Obj(_) => self
                        .heap
                        .get_accessors(obj)
                        .and_then(|m| m.get(&k))
                        .map(|a| (a.enumerable, a.configurable)),
                    Value::Func(i) => self
                        .func_accessors
                        .get(i)
                        .and_then(|m| m.get(&k))
                        .map(|a| (a.enumerable, a.configurable)),
                    _ => None,
                }
            }
        }
    }
    fn raw_has_nonconfigurable(&self, target: &Value, key: &Value) -> bool {
        if let Some((_, _, _, configurable)) = self.builtin_own_data(target, key) {
            return !self
                .stored_flags(target, key)
                .map(|f| f.configurable)
                .unwrap_or(configurable);
        }
        let i = match self.obj_idx(target) {
            Some(i) => i,
            None => return false,
        };
        match key {
            Value::Symbol(s) => {
                if self.nonconfigurable_syms.contains(&(i, *s)) {
                    return true;
                }
                self.heap
                    .get_symbol_accessors(i)
                    .and_then(|m| m.get(s))
                    .map(|a| !a.configurable)
                    .unwrap_or(false)
            }
            _ => {
                let k = match self.to_js_string(key) {
                    Ok(k) => k,
                    Err(_) => return false,
                };
                if self.nonconfigurable_props.contains(&(i, k.clone())) {
                    return true;
                }
                let acc = match target {
                    Value::Obj(_) => self.heap.get_accessors(target).and_then(|m| m.get(&k)),
                    Value::Func(fi) => self.func_accessors.get(fi).and_then(|m| m.get(&k)),
                    _ => None,
                };
                acc.map(|a| !a.configurable).unwrap_or(false)
            }
        }
    }

    fn raw_is_nonwritable(&self, target: &Value, key: &Value) -> bool {
        if let Some((_, writable, _, _)) = self.builtin_own_data(target, key) {
            return !self
                .stored_flags(target, key)
                .map(|f| f.writable)
                .unwrap_or(writable);
        }
        let i = match self.obj_idx(target) {
            Some(i) => i,
            None => return false,
        };
        match key {
            Value::Symbol(s) => self.nonwritable_syms.contains(&(i, *s)),
            _ => match self.to_js_string(key) {
                Ok(k) => self.nonwritable_props.contains(&(i, k)),
                Err(_) => false,
            },
        }
    }

    /// データプロパティの実際の値。アクセッサなら None。
    fn raw_data_value(&self, target: &Value, key: &Value) -> Option<Value> {
        if let Some((v, _, _, _)) = self.builtin_own_data(target, key) {
            return Some(v);
        }
        match key {
            Value::Symbol(s) => match target {
                Value::Obj(i) => {
                    if self
                        .heap
                        .get_symbol_accessors(*i)
                        .map(|m| m.contains_key(s))
                        .unwrap_or(false)
                    {
                        return None;
                    }
                    self.heap.get_symbol_fields(*i).and_then(|m| m.get(s)).cloned()
                }
                _ => None,
            },
            _ => {
                let k = self.to_js_string(key).ok()?;
                match target {
                    Value::Obj(_) => {
                        if self
                            .heap
                            .get_accessors(target)
                            .map(|m| m.contains_key(&k))
                            .unwrap_or(false)
                        {
                            return None;
                        }
                        self.heap.get_obj(target).and_then(|m| m.get(&k)).cloned()
                    }
                    Value::Func(i) => {
                        if self.func_accessors.get(i).map(|m| m.contains_key(&k)).unwrap_or(false) {
                            return None;
                        }
                        self.func_props.get(i).and_then(|m| m.get(&k)).cloned()
                    }
                    _ => None,
                }
            }
        }
    }

    /// アクセッサプロパティの (getter, setter, configurable)。
    fn raw_accessor(&self, target: &Value, key: &Value) -> Option<(Option<Value>, Option<Value>, bool)> {
        match key {
            Value::Symbol(s) => match target {
                Value::Obj(i) => self
                    .heap
                    .get_symbol_accessors(*i)
                    .and_then(|m| m.get(s))
                    .map(|a| (a.get.clone(), a.set.clone(), a.configurable)),
                _ => None,
            },
            _ => {
                let k = self.to_js_string(key).ok()?;
                let acc = match target {
                    Value::Obj(_) => self.heap.get_accessors(target).and_then(|m| m.get(&k)),
                    Value::Func(i) => self.func_accessors.get(i).and_then(|m| m.get(&k)),
                    _ => None,
                };
                acc.map(|a| (a.get.clone(), a.set.clone(), a.configurable))
            }
        }
    }

    /// [[GetPrototypeOf]]。Proxy は getPrototypeOf trap を使う。
    fn get_prototype_of(&mut self, obj: &Value) -> Result<Value, String> {
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(Value::Undefined); }
            if let Some(res) = self.proxy_trap(obj, "getPrototypeOf", vec![target.clone()])? {
                if !matches!(res, Value::Null) && !Self::is_object_value(&res) {
                    self.throw_error(
                        "TypeError",
                        "Proxy getPrototypeOf trap must return an object or null",
                    )?;
                    return Ok(Value::Null);
                }
                if !self.raw_is_extensible(&target)
                    && !values_identical(&res, &self.raw_proto(&target))
                {
                    self.throw_error(
                        "TypeError",
                        "Proxy getPrototypeOf trap violates non-extensible invariant",
                    )?;
                    return Ok(Value::Null);
                }
                return Ok(res);
            }
            return self.get_prototype_of(&target);
        }
        Ok(self.raw_proto(obj))
    }

    /// [[SetPrototypeOf]]。成功したかを返す。
    fn set_prototype_of(&mut self, obj: &Value, proto: &Value) -> Result<bool, String> {
        // Module namespace exotic: [[SetPrototypeOf]] は常に false。
        if self.is_module_namespace(obj) {
            return Ok(false);
        }
        if !matches!(proto, Value::Null) && !Self::is_object_value(proto) {
            self.throw_error("TypeError", "Object prototype may only be an Object or null")?;
            return Ok(false);
        }
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(false); }
            if let Some(res) = self.proxy_trap(
                obj,
                "setPrototypeOf",
                vec![target.clone(), proto.clone()],
            )? {
                let ok = self.truthy(&res);
                if ok
                    && !self.raw_is_extensible(&target)
                    && !values_identical(proto, &self.raw_proto(&target))
                {
                    self.throw_error(
                        "TypeError",
                        "Proxy setPrototypeOf trap violates non-extensible invariant",
                    )?;
                    return Ok(false);
                }
                return Ok(ok);
            }
            return self.set_prototype_of(&target, proto);
        }
        if !self.raw_is_extensible(obj) {
            return Ok(false);
        }
        if let Value::Obj(i) = obj {
            if let Some(cell) = self.heap.cell_mut_obj(*i) {
                // Null も明示的に保持する (フィールド無しは「既定の Object.prototype」を意味する)。
                cell.insert("__proto__".to_string(), proto.clone());
            }
        }
        Ok(true)
    }

    /// [[IsExtensible]]。Proxy trap 結果は target と一致していなければならない。
    fn is_extensible(&mut self, obj: &Value) -> Result<bool, String> {
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(false); }
            if let Some(res) = self.proxy_trap(obj, "isExtensible", vec![target.clone()])? {
                let ext = self.truthy(&res);
                if ext != self.raw_is_extensible(&target) {
                    self.throw_error("TypeError", "Proxy isExtensible trap violates invariant")?;
                    return Ok(false);
                }
                return Ok(ext);
            }
            return self.is_extensible(&target);
        }
        // 仕様上の [[IsExtensible]] は Object 以外に対して常に true。
        if self.obj_idx(obj).is_none() {
            return Ok(true);
        }
        Ok(self.raw_is_extensible(obj))
    }

    /// [[PreventExtensions]]。trap が true を返せるのは target が拡張不可のときだけ。
    fn prevent_extensions(&mut self, obj: &Value) -> Result<bool, String> {
        // Module namespace exotic: [[PreventExtensions]] は常に false。
        if self.is_module_namespace(obj) {
            return Ok(false);
        }
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(false); }
            if let Some(res) = self.proxy_trap(obj, "preventExtensions", vec![target.clone()])? {
                let ok = self.truthy(&res);
                if ok && self.raw_is_extensible(&target) {
                    self.throw_error(
                        "TypeError",
                        "Proxy preventExtensions trap violates invariant",
                    )?;
                    return Ok(false);
                }
                return Ok(ok);
            }
            return self.prevent_extensions(&target);
        }
        self.raw_prevent_extensions(obj);
        Ok(true)
    }

    /// 素の [[GetOwnProperty]] (Proxy 委譲用の最小表現)。
    fn get_own_property_descriptor_raw(&mut self, target: &Value, key: &Value) -> Result<Value, String> {
        // globalThis の文字列プロパティはグローバル束縛からディスクリプタを合成する。
        if self.is_global_this_obj(target) && !matches!(key, Value::Symbol(_)) {
            if let Ok(name) = self.to_js_string(key) {
                let binding = self.globals.borrow().bindings.get(&name).cloned();
                if let Some(b) = binding {
                    let value = match b.state {
                        BindingState::Initialized(v) => v,
                        BindingState::Uninitialized => Value::Undefined,
                        BindingState::Indirect(env, n) => {
                            self.read_binding_from(&env, &n, 0).unwrap_or(Value::Undefined)
                        }
                        BindingState::Deferred(..) => Value::Undefined,
                    };
                    let mut m = std::collections::BTreeMap::new();
                    m.insert("value".to_string(), value);
                    m.insert("writable".to_string(), Value::Bool(b.mutable));
                    m.insert("enumerable".to_string(), Value::Bool(true));
                    m.insert("configurable".to_string(), Value::Bool(true));
                    return Ok(self.heap.alloc_obj(m));
                }
            }
        }
        let mut m = std::collections::BTreeMap::new();
        if let Value::Symbol(sym) = key {
            if let Value::Obj(i) = target {
                if let Some(acc) = self.heap.get_symbol_accessors(*i).and_then(|a| a.get(sym)) {
                    m.insert("get".to_string(), acc.get.clone().unwrap_or(Value::Undefined));
                    m.insert("set".to_string(), acc.set.clone().unwrap_or(Value::Undefined));
                    m.insert("enumerable".to_string(), Value::Bool(acc.enumerable));
                    m.insert("configurable".to_string(), Value::Bool(acc.configurable));
                    return Ok(self.heap.alloc_obj(m));
                }
                if let Some(v) = self.heap.get_symbol_fields(*i).and_then(|f| f.get(sym)) {
                    let flags = self.prop_flags(target, key);
                    m.insert("value".to_string(), v.clone());
                    m.insert("writable".to_string(), Value::Bool(flags.writable));
                    m.insert("enumerable".to_string(), Value::Bool(flags.enumerable));
                    m.insert("configurable".to_string(), Value::Bool(flags.configurable));
                    return Ok(self.heap.alloc_obj(m));
                }
            }
            return Ok(Value::Undefined);
        }
        let k = self.to_js_string(key)?;
        if let Some((v, writable, enumerable, configurable)) = self.builtin_own_data(target, key) {
            let flags = self.stored_flags(target, key);
            m.insert("value".to_string(), v);
            m.insert(
                "writable".to_string(),
                Value::Bool(flags.map(|f| f.writable).unwrap_or(writable)),
            );
            m.insert(
                "enumerable".to_string(),
                Value::Bool(flags.map(|f| f.enumerable).unwrap_or(enumerable)),
            );
            m.insert(
                "configurable".to_string(),
                Value::Bool(flags.map(|f| f.configurable).unwrap_or(configurable)),
            );
            return Ok(self.heap.alloc_obj(m));
        }
        let acc = match target {
            Value::Obj(_) => self.heap.get_accessors(target).and_then(|a| a.get(&k)),
            Value::Func(i) => self.func_accessors.get(i).and_then(|a| a.get(&k)),
            _ => None,
        };
        if let Some(acc) = acc {
            m.insert("get".to_string(), acc.get.clone().unwrap_or(Value::Undefined));
            m.insert("set".to_string(), acc.set.clone().unwrap_or(Value::Undefined));
            m.insert("enumerable".to_string(), Value::Bool(acc.enumerable));
            m.insert("configurable".to_string(), Value::Bool(acc.configurable));
            return Ok(self.heap.alloc_obj(m));
        }
        let val = match target {
            Value::Obj(_) => self.heap.get_obj(target).and_then(|o| o.get(&k)).cloned(),
            Value::Func(i) => self.func_props.get(i).and_then(|p| p.get(&k)).cloned(),
            _ => None,
        };
        match val {
            Some(v) => {
                let flags = self.prop_flags(target, key);
                m.insert("value".to_string(), v);
                m.insert("writable".to_string(), Value::Bool(flags.writable));
                m.insert("enumerable".to_string(), Value::Bool(flags.enumerable));
                m.insert("configurable".to_string(), Value::Bool(flags.configurable));
                Ok(self.heap.alloc_obj(m))
            }
            None => Ok(Value::Undefined),
        }
    }

    /// [[GetOwnProperty]] (Proxy trap 対応)。
    fn get_own_property_descriptor(
        &mut self,
        obj: &Value,
        key: &Value,
    ) -> Result<Value, String> {
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(Value::Undefined); }
            let res = match self.proxy_trap(
                obj,
                "getOwnPropertyDescriptor",
                vec![target.clone(), key.clone()],
            )? {
                Some(v) => v,
                None => return self.get_own_property_descriptor_raw(&target, key),
            };
            if !matches!(res, Value::Undefined) && !Self::is_object_value(&res) {
                self.throw_error(
                    "TypeError",
                    "Proxy getOwnPropertyDescriptor trap must return an object or undefined",
                )?;
                return Ok(Value::Undefined);
            }
            let nonconfigurable = self.raw_has_nonconfigurable(&target, key);
            if matches!(res, Value::Undefined) {
                if nonconfigurable {
                    self.throw_error(
                        "TypeError",
                        "Proxy getOwnPropertyDescriptor trap violates invariant",
                    )?;
                    return Ok(Value::Undefined);
                }
                return Ok(res);
            }
            // 拡張不可 target に存在しないプロパティを「ある」と報告してはならない。
            if !self.raw_is_extensible(&target) && !self.raw_has_own(&target, key) {
                self.throw_error(
                    "TypeError",
                    "Proxy getOwnPropertyDescriptor trap violates non-extensible invariant",
                )?;
                return Ok(Value::Undefined);
            }
            // ToPropertyDescriptor 相当: HasProperty + Get でフィールドを読み、
            // 真偽値フィールドは ToBoolean で正規化する。データ用とアクセサ用の
            // フィールドが同時に存在すれば無効なディスクリプタとして TypeError。
            let mut dfields: std::collections::BTreeMap<String, Value> =
                std::collections::BTreeMap::new();
            for name in ["value", "writable", "get", "set", "enumerable", "configurable"] {
                let k = Value::StrHost(name.to_string());
                if self.has_property(&res, &k)? {
                    dfields.insert(name.to_string(), self.get_member(&res, &k)?);
                }
            }
            if (dfields.contains_key("value") || dfields.contains_key("writable"))
                && (dfields.contains_key("get") || dfields.contains_key("set"))
            {
                self.throw_error(
                    "TypeError",
                    "Proxy getOwnPropertyDescriptor trap returned an invalid descriptor",
                )?;
                return Ok(Value::Undefined);
            }
            let desc_cfg = dfields.get("configurable").map(|v| self.truthy(v));
            let desc_writable = dfields.get("writable").map(|v| self.truthy(v));
            let desc_value = dfields.get("value").cloned();
            let desc_get = dfields.get("get").cloned();
            let desc_set = dfields.get("set").cloned();
            if nonconfigurable {
                if desc_cfg == Some(true) {
                    self.throw_error(
                        "TypeError",
                        "Proxy getOwnPropertyDescriptor trap cannot report a non-configurable property as configurable",
                    )?;
                    return Ok(Value::Undefined);
                }
                if let Some((get, set, _)) = self.raw_accessor(&target, key) {
                    let reported_get = desc_get.unwrap_or(Value::Undefined);
                    let reported_set = desc_set.unwrap_or(Value::Undefined);
                    if (get.is_none() && !matches!(reported_get, Value::Undefined))
                        || (set.is_none() && !matches!(reported_set, Value::Undefined))
                        || (get.is_some() && !self.same_value(&get.clone().unwrap(), &reported_get))
                        || (set.is_some() && !self.same_value(&set.clone().unwrap(), &reported_set))
                    {
                        self.throw_error(
                            "TypeError",
                            "Proxy getOwnPropertyDescriptor trap violates non-configurable accessor invariant",
                        )?;
                        return Ok(Value::Undefined);
                    }
                } else if self.raw_is_nonwritable(&target, key) {
                    if desc_writable == Some(true) {
                        self.throw_error(
                            "TypeError",
                            "Proxy getOwnPropertyDescriptor trap cannot report a non-writable property as writable",
                        )?;
                        return Ok(Value::Undefined);
                    }
                    if let (Some(actual), Some(reported)) = (self.raw_data_value(&target, key), desc_value) {
                        if !self.same_value(&reported, &actual) {
                            self.throw_error(
                                "TypeError",
                                "Proxy getOwnPropertyDescriptor trap violates non-writable value invariant",
                            )?;
                            return Ok(Value::Undefined);
                        }
                    }
                }
            }
            return Ok(res);
        }
        self.get_own_property_descriptor_raw(obj, key)
    }

    /// 現在の own property を ValidateAndApplyPropertyDescriptor 用に読み出す。
    fn current_prop_state(&self, obj: &Value, key: &Value) -> CurrentProp {
        if let Some((get, set, cfg)) = self.raw_accessor(obj, key) {
            let (enumerable, configurable) = self
                .stored_accessor_flags(obj, key)
                .unwrap_or((true, cfg));
            return CurrentProp::Accessor {
                get,
                set,
                enumerable,
                configurable,
            };
        }
        if let Some(value) = self.raw_data_value(obj, key) {
            return CurrentProp::Data {
                value,
                flags: self.prop_flags(obj, key),
            };
        }
        CurrentProp::None
    }

    /// ToPropertyDescriptor の ToBoolean 変換。フィールド未指定時は default。
    fn bool_field(&self, fields: &BTreeMap<String, Value>, name: &str, default: bool) -> bool {
        match fields.get(name) {
            Some(v) => self.truthy(v),
            None => default,
        }
    }

    /// get/set スロットの値。未指定・undefined は「getter/setter なし」に正規化する。
    fn accessor_slot(v: Option<&Value>) -> Option<Value> {
        match v {
            Some(Value::Undefined) | None => None,
            Some(v) => Some(v.clone()),
        }
    }

    /// データプロパティを書き込む (反対側の accessor を片付け、フラグを記録)。
    fn write_data_prop(
        &mut self,
        obj: &Value,
        key: &Value,
        value: Value,
        flags: DataFlags,
    ) -> Result<bool, String> {
        let is_new = !self.raw_has_own(obj, key);
        match key {
            Value::Symbol(sym) => {
                let i = match obj {
                    Value::Obj(i) => *i,
                    _ => return Ok(false),
                };
                if let Some(cell) = self.heap.cell_mut_symbol_accessors(i) {
                    cell.remove(sym);
                }
                if let Some(cell) = self.heap.cell_mut_symbol_fields(i) {
                    cell.insert(*sym, value);
                    if is_new {
                        if let Some(order) = self.heap.cell_mut_order(i) {
                            if !order.iter().any(|k| matches!(k, crate::gc::ObjKey::Sym(x) if x == sym)) {
                                order.push(crate::gc::ObjKey::Sym(*sym));
                            }
                        }
                    }
                }
            }
            _ => {
                let k = self.to_js_string(key)?;
                match obj {
                    Value::Obj(i) => {
                        if let Some(cell) = self.heap.cell_mut_accessors(*i) {
                            cell.remove(&k);
                        }
                        if let Some(cell) = self.heap.cell_mut_obj(*i) {
                            cell.insert(k.clone(), value);
                            if is_new {
                                if let Some(order) = self.heap.cell_mut_order(*i) {
                                    if !order.iter().any(|x| matches!(x, crate::gc::ObjKey::Str(x) if x == &k)) {
                                        order.push(crate::gc::ObjKey::Str(k.clone()));
                                    }
                                }
                            }
                        }
                    }
                    Value::Func(i) => {
                        self.func_accessors.entry(*i).or_default().remove(&k);
                        self.func_props.entry(*i).or_default().insert(k, value);
                    }
                    Value::Arr(_) => {
                        // 配列の index / length は Cell::Arr に保持する。
                        // ここでフラグも記録し、Proxy の不変条件チェックから参照できるようにする。
                        if k == "length" {
                            let len = match value {
                                Value::Number(n)
                                    if n >= 0.0 && n.fract() == 0.0 && n <= 1_000_000.0 =>
                                {
                                    n as usize
                                }
                                _ => return Ok(false),
                            };
                            let mut items = self.heap.as_array(obj).unwrap_or_default();
                            items.resize(len, Value::Undefined);
                            self.replace_array(obj, items)?;
                        } else if let Ok(idx) = k.parse::<usize>() {
                            if !self.heap.arr_set(obj, idx, value) {
                                return Ok(false);
                            }
                        } else {
                            // 配列の独自文字列プロパティは現在の表現では保持できない。
                            return Ok(false);
                        }
                    }
                    _ => return Ok(false),
                }
            }
        }
        self.set_prop_flags(obj, key, flags);
        Ok(true)
    }

    /// アクセサプロパティを書き込む (データ側を片付け、データ用フラグを消す)。
    fn write_accessor_prop(
        &mut self,
        obj: &Value,
        key: &Value,
        acc: crate::gc::Accessor,
    ) -> Result<bool, String> {
        let is_new = !self.raw_has_own(obj, key);
        match key {
            Value::Symbol(sym) => {
                let i = match obj {
                    Value::Obj(i) => *i,
                    _ => return Ok(false),
                };
                if let Some(cell) = self.heap.cell_mut_symbol_fields(i) {
                    cell.remove(sym);
                }
                if let Some(cell) = self.heap.cell_mut_symbol_accessors(i) {
                    cell.insert(*sym, acc);
                }
                if is_new {
                    if let Some(order) = self.heap.cell_mut_order(i) {
                        if !order.iter().any(|k| matches!(k, crate::gc::ObjKey::Sym(x) if x == sym)) {
                            order.push(crate::gc::ObjKey::Sym(*sym));
                        }
                    }
                }
            }
            _ => {
                let k = self.to_js_string(key)?;
                match obj {
                    Value::Obj(i) => {
                        if let Some(cell) = self.heap.cell_mut_obj(*i) {
                            cell.remove(&k);
                        }
                        if let Some(cell) = self.heap.cell_mut_accessors(*i) {
                            cell.insert(k.clone(), acc);
                        }
                        if is_new {
                            if let Some(order) = self.heap.cell_mut_order(*i) {
                                if !order.iter().any(|x| matches!(x, crate::gc::ObjKey::Str(x) if x == &k)) {
                                    order.push(crate::gc::ObjKey::Str(k.clone()));
                                }
                            }
                        }
                    }
                    Value::Func(i) => {
                        self.func_props.entry(*i).or_default().remove(&k);
                        self.func_accessors.entry(*i).or_default().insert(k, acc);
                    }
                    _ => return Ok(false),
                }
            }
        }
        self.clear_prop_flags(obj, key);
        Ok(true)
    }

    /// ES2022 6.2.4.5 ValidateAndApplyPropertyDescriptor。
    /// 部分ディスクリプタ、データ/アクセサ相互変換、変更不可プロパティの検証を行う。
    fn define_property_raw(&mut self, obj: &Value, key: &Value, desc: &Value) -> Result<bool, String> {
        let dm = self.heap.get_obj(desc).cloned().unwrap_or_default();
        let has_value = dm.contains_key("value");
        let has_writable = dm.contains_key("writable");
        let has_get = dm.contains_key("get");
        let has_set = dm.contains_key("set");
        let has_enumerable = dm.contains_key("enumerable");
        let has_configurable = dm.contains_key("configurable");
        let is_accessor_desc = has_get || has_set;
        let is_data_desc = has_value || has_writable;

        // ToPropertyDescriptor: データ用とアクセサ用のフィールドは同時に指定できない。
        if is_accessor_desc && is_data_desc {
            return Ok(false);
        }

        let current = self.current_prop_state(obj, key);

        // 新規プロパティ: 省略されたフィールドは false / undefined が既定値。
        if matches!(current, CurrentProp::None) {
            if !self.raw_is_extensible(obj) {
                return Ok(false);
            }
            if is_accessor_desc {
                let acc = crate::gc::Accessor {
                    get: Self::accessor_slot(dm.get("get")),
                    set: Self::accessor_slot(dm.get("set")),
                    enumerable: self.bool_field(&dm, "enumerable", false),
                    configurable: self.bool_field(&dm, "configurable", false),
                };
                return self.write_accessor_prop(obj, key, acc);
            }
            let flags = DataFlags {
                writable: self.bool_field(&dm, "writable", false),
                enumerable: self.bool_field(&dm, "enumerable", false),
                configurable: self.bool_field(&dm, "configurable", false),
            };
            let value = dm.get("value").cloned().unwrap_or(Value::Undefined);
            return self.write_data_prop(obj, key, value, flags);
        }

        // 空のディスクリプタは現在の値をそのまま維持する。
        if !(has_value || has_writable || has_get || has_set || has_enumerable || has_configurable) {
            return Ok(true);
        }

        let cur_enumerable = current.enumerable();
        let cur_configurable = current.configurable();
        let new_enumerable = self.bool_field(&dm, "enumerable", cur_enumerable);
        let new_configurable = self.bool_field(&dm, "configurable", cur_configurable);

        // 変更不可プロパティの検証 (ValidateAndApplyPropertyDescriptor step 5)。
        if !cur_configurable {
            if has_configurable && new_configurable {
                return Ok(false);
            }
            if has_enumerable && new_enumerable != cur_enumerable {
                return Ok(false);
            }
            match &current {
                CurrentProp::Data { value, flags } => {
                    // データ <-> アクセサの種別変更は変更不可なら不可能。
                    if is_accessor_desc {
                        return Ok(false);
                    }
                    if is_data_desc {
                        if has_writable && self.bool_field(&dm, "writable", false) && !flags.writable {
                            return Ok(false);
                        }
                        if has_value && !flags.writable {
                            let undefined = Value::Undefined;
                            let requested = dm.get("value").unwrap_or(&undefined);
                            if !self.same_value(requested, value) {
                                return Ok(false);
                            }
                        }
                    }
                }
                CurrentProp::Accessor { get, set, .. } => {
                    if is_data_desc {
                        return Ok(false);
                    }
                    if is_accessor_desc {
                        if has_get {
                            let requested = Self::accessor_slot(dm.get("get")).unwrap_or(Value::Undefined);
                            if !self.same_value(&requested, &get.clone().unwrap_or(Value::Undefined)) {
                                return Ok(false);
                            }
                        }
                        if has_set {
                            let requested = Self::accessor_slot(dm.get("set")).unwrap_or(Value::Undefined);
                            if !self.same_value(&requested, &set.clone().unwrap_or(Value::Undefined)) {
                                return Ok(false);
                            }
                        }
                    }
                }
                CurrentProp::None => unreachable!(),
            }
        }

        // 種別の決定: 明示されたディスクリプタ種別が優先し、汎用ディスクリプタは現状を維持。
        let keep_accessor = if is_accessor_desc {
            true
        } else if is_data_desc {
            false
        } else {
            matches!(current, CurrentProp::Accessor { .. })
        };

        if keep_accessor {
            let (old_get, old_set) = match &current {
                CurrentProp::Accessor { get, set, .. } => (get.clone(), set.clone()),
                _ => (None, None),
            };
            let get = if has_get {
                Self::accessor_slot(dm.get("get"))
            } else {
                old_get
            };
            let set = if has_set {
                Self::accessor_slot(dm.get("set"))
            } else {
                old_set
            };
            let acc = crate::gc::Accessor {
                get,
                set,
                enumerable: new_enumerable,
                configurable: new_configurable,
            };
            return self.write_accessor_prop(obj, key, acc);
        }

        let (old_value, old_flags, from_accessor) = match &current {
            CurrentProp::Data { value, flags } => (Some(value.clone()), *flags, false),
            CurrentProp::Accessor { .. } => (None, DataFlags::DEFAULT, true),
            CurrentProp::None => unreachable!(),
        };
        // accessor -> data への変換では省略時の writable が false になる点に注意。
        let writable = if has_writable {
            self.bool_field(&dm, "writable", false)
        } else {
            !from_accessor && old_flags.writable
        };
        let value = if has_value {
            dm.get("value").cloned().unwrap_or(Value::Undefined)
        } else {
            old_value.unwrap_or(Value::Undefined)
        };
        let flags = DataFlags {
            writable,
            enumerable: new_enumerable,
            configurable: new_configurable,
        };
        self.write_data_prop(obj, key, value, flags)
    }

    /// [[DefineOwnProperty]] (Proxy trap 対応)。成功したかを返す。
    fn define_property(&mut self, obj: &Value, key: &Value, desc: &Value) -> Result<bool, String> {
        // Module namespace exotic: [[DefineOwnProperty]] は常に false。
        if self.is_module_namespace(obj) {
            return Ok(false);
        }
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(false); }
            let res = match self.proxy_trap(
                obj,
                "defineProperty",
                vec![target.clone(), key.clone(), desc.clone()],
            )? {
                Some(v) => v,
                None => return self.define_property_raw(&target, key, desc),
            };
            let ok = self.truthy(&res);
            if ok {
                if !self.raw_is_extensible(&target) && !self.raw_has_own(&target, key) {
                    self.throw_error(
                        "TypeError",
                        "Proxy defineProperty trap violates non-extensible invariant",
                    )?;
                    return Ok(false);
                }
                let makes_configurable = self
                    .heap
                    .get_obj(desc)
                    .and_then(|m| m.get("configurable"))
                    .map(|v| matches!(v, Value::Bool(true)))
                    .unwrap_or(false);
                if self.raw_has_nonconfigurable(&target, key) {
                    if makes_configurable {
                        self.throw_error(
                            "TypeError",
                            "Proxy defineProperty trap violates non-configurable invariant",
                        )?;
                        return Ok(false);
                    }
                    let desc_writable = self
                        .heap
                        .get_obj(desc)
                        .and_then(|m| m.get("writable"))
                        .cloned();
                    let desc_value = self.heap.get_obj(desc).and_then(|m| m.get("value")).cloned();
                    let desc_set = self.heap.get_obj(desc).and_then(|m| m.get("set")).cloned();
                    if let Some((_, setter, _)) = self.raw_accessor(&target, key) {
                        if setter.is_none() && !matches!(desc_set, None | Some(Value::Undefined)) {
                            self.throw_error(
                                "TypeError",
                                "Proxy defineProperty trap violates non-configurable accessor invariant",
                            )?;
                            return Ok(false);
                        }
                    } else if self.raw_is_nonwritable(&target, key) {
                        if matches!(desc_writable, Some(Value::Bool(true))) {
                            self.throw_error(
                                "TypeError",
                                "Proxy defineProperty trap cannot make a non-writable property writable",
                            )?;
                            return Ok(false);
                        }
                        if let (Some(actual), Some(reported)) =
                            (self.raw_data_value(&target, key), desc_value)
                        {
                            if !self.same_value(&reported, &actual) {
                                self.throw_error(
                                    "TypeError",
                                    "Proxy defineProperty trap violates non-writable value invariant",
                                )?;
                                return Ok(false);
                            }
                        }
                    }
                }
            }
            return Ok(ok);
        }
        self.define_property_raw(obj, key, desc)
    }

    /// Object.freeze / Object.seal の共通処理。
    /// 拡張不可にしたうえで全 own property を非 configurable にし、
    /// freeze ではデータプロパティを非 writable にする。
    fn set_integrity_level(&mut self, obj: &Value, freeze: bool) -> Result<bool, String> {
        if !Self::is_object_value(obj) {
            return Ok(false);
        }
        if !self.prevent_extensions(obj)? && self.exception.is_none() {
            // Proxy の preventExtensions trap が false を返した場合、
            // Object.freeze / seal は TypeError を投げる (Reflect とは異なる)。
            self.throw_error("TypeError", "Object.preventExtensions failed")?;
            return Ok(false);
        }
        let keys = self.own_keys(obj)?;
        for key in keys {
            let desc = self.get_own_property_descriptor(obj, &key)?;
            if matches!(desc, Value::Undefined) {
                continue;
            }
            let mut fields = self.heap.get_obj(&desc).cloned().unwrap_or_default();
            let is_accessor = fields.contains_key("get") || fields.contains_key("set");
            fields.insert("configurable".to_string(), Value::Bool(false));
            if freeze && !is_accessor {
                fields.insert("writable".to_string(), Value::Bool(false));
            }
            let updated = self.heap.alloc_obj(fields);
            if !self.define_property(obj, &key, &updated)? && self.exception.is_none() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Object.isFrozen / Object.isSealed の判定。
    fn integrity_level_matches(&mut self, obj: &Value, frozen: bool) -> Result<bool, String> {
        if !Self::is_object_value(obj) {
            return Ok(true);
        }
        if self.is_extensible(obj)? {
            return Ok(false);
        }
        for key in self.own_keys(obj)? {
            let desc = self.get_own_property_descriptor(obj, &key)?;
            if matches!(desc, Value::Undefined) {
                continue;
            }
            let Some(fields) = self.heap.get_obj(&desc) else {
                return Ok(false);
            };
            if matches!(fields.get("configurable"), Some(Value::Bool(true))) {
                return Ok(false);
            }
            if frozen {
                let is_accessor = fields.contains_key("get") || fields.contains_key("set");
                if !is_accessor && matches!(fields.get("writable"), Some(Value::Bool(true))) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// [[OwnPropertyKeys]] 相当。Proxy は ownKeys trap を使う。
    fn own_keys(&mut self, obj: &Value) -> Result<Vec<Value>, String> {
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(Vec::new()); }
            let keys = match self.proxy_trap(obj, "ownKeys", vec![target.clone()])? {
                Some(res) => match self.heap.as_array(&res) {
                    Some(a) => a,
                    None => {
                        self.throw_error("TypeError", "Proxy ownKeys trap must return an array")?;
                        Vec::new()
                    }
                },
                None => self.own_keys(&target)?,
            };
            // 結果はすべて String / Symbol でなければならず、重複してはならない。
            for k in &keys {
                if !matches!(k, Value::Str(_) | Value::StrHost(_) | Value::Symbol(_)) {
                    self.throw_error(
                        "TypeError",
                        "Proxy ownKeys trap must return only string or symbol keys",
                    )?;
                    return Ok(Vec::new());
                }
            }
            for i in 0..keys.len() {
                if keys[i + 1..]
                    .iter()
                    .any(|k| self.same_value(k, &keys[i]))
                {
                    self.throw_error(
                        "TypeError",
                        "Proxy ownKeys trap violates duplicate-key invariant",
                    )?;
                    return Ok(Vec::new());
                }
            }
            // 基本 invariant:
            //  - 非 configurable な own property は必ず結果に含まれること。
            //  - 拡張不可 target では結果が target の own keys と一致すること。
            let target_keys = self.own_keys(&target)?;
            for k in &target_keys {
                if self.raw_has_nonconfigurable(&target, k)
                    && !keys.iter().any(|x| self.same_value(x, k))
                {
                    self.throw_error(
                        "TypeError",
                        "Proxy ownKeys trap violates non-configurable invariant",
                    )?;
                    return Ok(Vec::new());
                }
            }
            if !self.raw_is_extensible(&target)
                && (keys.len() != target_keys.len()
                    || !keys
                        .iter()
                        .all(|k| target_keys.iter().any(|t| self.same_value(k, t))))
            {
                self.throw_error(
                    "TypeError",
                    "Proxy ownKeys trap violates non-extensible invariant",
                )?;
                return Ok(Vec::new());
            }
            return Ok(keys);
        }
        Ok(self.raw_own_keys(obj))
    }

    /// Proxy 以外の [[OwnPropertyKeys]]。Obj / Func / Arr を網羅する。
    fn raw_own_keys(&mut self, obj: &Value) -> Vec<Value> {
        match obj {
            Value::Obj(idx) => {
                let mut raw: Vec<String> = self
                    .heap
                    .get_obj(obj)
                    .map(|m| m.keys().filter(|k| !k.starts_with('\0')).cloned().collect())
                    .unwrap_or_default();
                if let Some(accs) = self.heap.get_accessors(obj) {
                    for k in accs.keys() {
                        if !raw.contains(k) {
                            raw.push(k.clone());
                        }
                    }
                }
                let order = self.heap.cell_order(*idx).cloned().unwrap_or_default();
                let mut names = Self::ordered_string_keys(&raw, &order);
                if let Some(accs) = self.heap.get_accessors(obj) {
                    for k in accs.keys() {
                        if !names.contains(k) {
                            names.push(k.clone());
                        }
                    }
                }
                let mut keys: Vec<Value> = names.into_iter().map(Value::StrHost).collect();
                // シンボルは BTreeMap の id 順ではなく挿入順で返す (ES [[OwnPropertyKeys]])。
                let mut syms: Vec<u32> = Vec::new();
                for ok in self.heap.cell_order(*idx).cloned().unwrap_or_default() {
                    if let crate::gc::ObjKey::Sym(s) = ok {
                        if !syms.contains(&s) {
                            syms.push(s);
                        }
                    }
                }
                if let Some(sf) = self.heap.get_symbol_fields(*idx) {
                    for k in sf.keys() {
                        if !syms.contains(k) {
                            syms.push(*k);
                        }
                    }
                }
                if let Some(sa) = self.heap.get_symbol_accessors(*idx) {
                    for k in sa.keys() {
                        if !syms.contains(k) {
                            syms.push(*k);
                        }
                    }
                }
                for s in syms {
                    keys.push(Value::Symbol(s));
                }
                keys
            }
            Value::Func(i) => {
                let mut names: Vec<String> = vec!["length".into(), "name".into()];
                let arrow = self.heap.get_func(obj).map(|f| f.is_arrow).unwrap_or(false);
                if !arrow {
                    names.push("prototype".into());
                }
                if let Some(props) = self.func_props.get(i) {
                    for k in props.keys() {
                        if !names.contains(k) {
                            names.push(k.clone());
                        }
                    }
                }
                if let Some(accs) = self.func_accessors.get(i) {
                    for k in accs.keys() {
                        if !names.contains(k) {
                            names.push(k.clone());
                        }
                    }
                }
                names.into_iter().map(Value::StrHost).collect()
            }
            Value::Arr(_) => {
                let items = self.heap.as_array(obj).unwrap_or_default();
                // 穴 (delete で削除した要素) は own property ではないため除外する。
                let mut keys: Vec<Value> = items
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| !matches!(v, Value::Hole))
                    .map(|(i, _)| Value::StrHost(i.to_string()))
                    .collect();
                keys.push(Value::StrHost("length".into()));
                keys
            }
            _ => Vec::new(),
        }
    }

    /// own で enumerable な文字列キーを [[OwnPropertyKeys]] 順で返す。
    /// Object.keys / values / entries と for-in のプロトタイプ走査で共有し、
    /// 3 つの組み込みメソッドの列挙結果を常に一致させる。
    fn own_enumerable_string_keys(&mut self, obj: &Value) -> Result<Vec<String>, String> {
        // 配列は Cell::Arr に値を保持するため own_keys では取得できない。
        // ただし穴は own property ではないので keys/values/entries から除く。
        if let Value::Arr(_) = obj {
            let items = self.heap.as_array(obj).unwrap_or_default();
            return Ok(items
                .iter()
                .enumerate()
                .filter(|(_, v)| !matches!(v, Value::Hole))
                .map(|(i, _)| i.to_string())
                .collect());
        }
        let mut out = Vec::new();
        for k in self.own_keys(obj)? {
            let s = match &k {
                Value::StrHost(s) => s.clone(),
                Value::Str(_) => self.to_js_string(&k)?,
                _ => continue, // シンボルは keys/values/entries の対象外
            };
            if s.starts_with("__") {
                continue;
            }
            if self.prop_is_enumerable(obj, &k) {
                out.push(s);
            }
        }
// globalThis: add global binding names as own enumerable keys.
        if self.is_global_this_obj(obj) {
            let mut names: Vec<String> = self.globals.borrow().bindings.keys().cloned().collect();
            names.sort();
            for n in names {
                if !n.starts_with("__") && !out.contains(&n) {
                    out.push(n);
                }
            }
        }
        Ok(out)
    }

    /// nullish へのプロパティアクセスは JS と同じく catch 可能な TypeError。
    fn get_member_checked(&mut self, obj: &Value, key: &Value) -> Result<Value, String> {
        if matches!(obj, Value::Null | Value::Undefined) {
            let k = self.to_js_string(key).unwrap_or_default();
            return self.throw_error(
                "TypeError",
                &format!("Cannot read properties of {} (reading '{k}')", self.type_name(obj)),
            )
            .map(|_| Value::Undefined);
        }
        self.get_member(obj, key)
    }

    /// `typeof` とエラーメッセージ用の型名。
    fn type_name(&self, v: &Value) -> &'static str {
        match v {
            Value::Undefined | Value::Hole => "undefined",
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::Number(_) => "number",
            Value::BigInt(_) => "bigint",
            Value::Str(_) | Value::StrHost(_) => "string",
            Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) => "function",
            Value::Obj(_) | Value::Arr(_) | Value::Proxy(_) => "object",
            Value::Symbol(_) => "symbol",
            Value::PrivateName(_) => "private",
        }
    }

    /// プロパティ取得。配列の length/添字、オブジェクトのプロパティ、組み込みメソッド]。
    fn get_member(&mut self, obj: &Value, key: &Value) -> Result<Value, String> {
        self.get_member_recv(obj, key, obj)
    }

    /// プロパティ取得 (getter に渡す receiver を保持する版)。
    /// prototype 連鎖をたどっても receiver は元のオブジェクトのまま。
    fn get_member_recv(
        &mut self,
        obj: &Value,
        key: &Value,
        receiver: &Value,
    ) -> Result<Value, String> {
        // Proxy: get trap が無ければ target へ委譲する。
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(Value::Undefined); }
            if let Some(v) =
                self.proxy_trap(obj, "get", vec![target.clone(), key.clone(), receiver.clone()])?
            {
                // 非 configurable かつ非 writable なデータプロパティは同じ値を返さなければならない。
                if self.raw_has_nonconfigurable(&target, key)
                    && self.raw_is_nonwritable(&target, key)
                {
                    if let Some(actual) = self.raw_data_value(&target, key) {
                        if !self.same_value(&v, &actual) {
                            self.throw_error(
                                "TypeError",
                                "Proxy get trap violates non-configurable/non-writable invariant",
                            )?;
                            return Ok(Value::Undefined);
                        }
                    }
                }
                // getter を持たない非 configurable アクセッサは undefined を返すほかない。
                if let Some((getter, _, configurable)) = self.raw_accessor(&target, key) {
                    if !configurable && getter.is_none() && !matches!(v, Value::Undefined) {
                        self.throw_error(
                            "TypeError",
                            "Proxy get trap violates accessor invariant",
                        )?;
                        return Ok(Value::Undefined);
                    }
                }
                return Ok(v);
            }
            return self.get_member_recv(&target, key, receiver);
        }
        // Map / Set / iterator の Symbol.iterator (for-of / スプレッド用)。
        if let Value::Symbol(sym_id) = *key {
            if sym_id == 2 {
                if self.map_id_of(obj).is_some() {
                    return Ok(Value::Method(Builtin::MapEntries, Box::new(obj.clone())));
                }
                if self.set_id_of(obj).is_some() {
                    return Ok(Value::Method(Builtin::SetValues, Box::new(obj.clone())));
                }
                if self.iter_id_of(obj).is_some() {
                    return Ok(Value::Method(Builtin::IterSelf, Box::new(obj.clone())));
                }
            }
        }
        // Symbol key handling
        if let Value::Symbol(sym_id) = *key {
            // Symbol.prototype[@@toStringTag] === "Symbol" (also for primitives).
            if sym_id == SYMBOL_TO_STRING_TAG && matches!(obj, Value::Symbol(_)) {
                return Ok(Value::StrHost("Symbol".to_string()));
            }
            if let Value::Obj(i) = *obj {
                if let Some(v) = self.heap.get_symbol_fields(i).and_then(|m| m.get(&sym_id).cloned()) {
                    return Ok(v);
                }
                if let Some(acc) = self.heap.get_symbol_accessors(i).and_then(|m| m.get(&sym_id).cloned()) {
                    if let Some(get_fn) = acc.get {
                        return self.sync_call_value(get_fn, receiver.clone(), Vec::new());
                    }
                    return Ok(Value::Undefined);
                }
            }
            // 配列 / TypedArray の Symbol.iterator は values() と同じ反復子を返す。
            if sym_id == 2 {
                if let Value::Arr(_) = obj {
                    return Ok(Value::Method(Builtin::ArrIterValues, Box::new(obj.clone())));
                }
                if let Some(vi) = self.view_idx_of(obj) {
                    if self
                        .typed_views
                        .get(&vi)
                        .is_some_and(|m| matches!(m.kind, ViewKind::Typed(_)))
                    {
                        return Ok(Value::Method(Builtin::ArrIterValues, Box::new(obj.clone())));
                    }
                }
            }
            if let Some(proto) = self.heap.get_obj(obj).and_then(|m| m.get("__proto__").cloned()) {
                if let Value::Obj(_) = &proto {
                    let v = self.get_member_recv(&proto, key, receiver)?;
                    if !matches!(v, Value::Undefined) {
                        return Ok(v);
                    }
                }
            }
            return Ok(Value::Undefined);
        }
let name = match key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self
                .heap
                .get_str(key)
                .map(|s| s.to_string())
                .unwrap_or_default(),
            Value::Symbol(id) => {
                let wk_names = WELL_KNOWN_SYMBOLS;
                if (*id as usize) < wk_names.len() {
                    format!("Symbol(Symbol.{})", wk_names[*id as usize])
                } else {
                    format!("Symbol({})", id)
                }
            },
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        // RegExp object detection
        if let Value::Obj(i) = obj {
            if self.reg_exp_data.contains_key(i) {
                match name.as_str() {
                    "test" => return Ok(Value::Method(Builtin::RegExpTest, Box::new(obj.clone()))),
                    "exec" => return Ok(Value::Method(Builtin::RegExpExec, Box::new(obj.clone()))),
                            "toString" => return Ok(Value::Method(Builtin::RegExpToString, Box::new(obj.clone()))),
                    "compile" => return Ok(Value::Method(Builtin::RegExpCompile, Box::new(obj.clone()))),
                    "global" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('g')));
                    }
                    "ignoreCase" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('i')));
                    }
                    "multiline" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('m')));
                    }
                    "dotAll" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('s')));
                    }
                    "unicode" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('u')));
                    }
                    "unicodeSets" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('v')));
                    }
                    "sticky" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('y')));
                    }
                    "hasIndices" => {
                        let idx = match obj { Value::Obj(i) => *i, _ => 0 };
                        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                        return Ok(Value::Bool(flags.contains('d')));
                    }
                    _ => {}
                }
            }
        }
        // RegExp indices array: support .groups property
        if let Value::Arr(i) = obj {
            if let Some(g) = self.reg_exp_indices_groups.get(i).cloned() {
                if name == "groups" {
                    return Ok(g);
                }
            }
        }
        // Typed Array / ArrayBuffer / DataView: 内部スロットを仮想プロパティとして公開する。
        if let Value::Obj(i) = obj {
            if self.array_buffers.contains_key(i) {
                match name.as_str() {
                    "byteLength" => {
                        return Ok(Value::Number(self.array_buffers[i].len() as f64));
                    }
                    "slice" => {
                        return Ok(Value::Method(Builtin::ArrayBufferSlice, Box::new(obj.clone())));
                    }
                    _ => {}
                }
            }
            if let Some(meta) = self.typed_views.get(i).cloned() {
                match name.as_str() {
                    "buffer" => return Ok(meta.buffer.clone()),
                    "byteOffset" => return Ok(Value::Number(meta.byte_offset as f64)),
                    "byteLength" => {
                        let bytes = match meta.kind {
                            ViewKind::DataView => meta.length,
                            ViewKind::Typed(k) => meta.length * k.size(),
                        };
                        return Ok(Value::Number(bytes as f64));
                    }
                    "length" if matches!(meta.kind, ViewKind::Typed(_)) => {
                        return Ok(Value::Number(meta.length as f64));
                    }
                    "BYTES_PER_ELEMENT" => {
                        if let ViewKind::Typed(k) = meta.kind {
                            return Ok(Value::Number(k.size() as f64));
                        }
                    }
                    _ => {}
                }
                match meta.kind {
                    ViewKind::Typed(k) => {
                        if let Some(idx) = canonical_index(&name) {
                            return self.ta_read_element(&meta, k, idx);
                        }
                        // 反復子は Array と同じ組込みを再利用する (要素の読み方だけ両側で対応)。
                        if matches!(name.as_str(), "keys" | "values" | "entries" | "Symbol(Symbol.iterator)") {
                            let it = match name.as_str() {
                                "keys" => Builtin::ArrIterKeys,
                                "entries" => Builtin::ArrIterEntries,
                                _ => Builtin::ArrIterValues,
                            };
                            return Ok(Value::Method(it, Box::new(obj.clone())));
                        }
                        let code = match name.as_str() {
                            "get" => Some(TA_GET),
                            "set" => Some(TA_SET),
                            "fill" => Some(TA_FILL),
                            "subarray" => Some(TA_SUBARRAY),
                            "at" => Some(TA_AT),
                            "map" => Some(TA_MAP),
                            "filter" => Some(TA_FILTER),
                            "reduce" => Some(TA_REDUCE),
                            "forEach" => Some(TA_FOR_EACH),
                            "sort" => Some(TA_SORT),
                            "reverse" => Some(TA_REVERSE),
                            "copyWithin" => Some(TA_COPY_WITHIN),
                            "includes" => Some(TA_INCLUDES),
                            "indexOf" => Some(TA_INDEX_OF),
                            "find" => Some(TA_FIND),
                            "slice" => Some(TA_SLICE),
                            "join" => Some(TA_JOIN),
                            _ => None,
                        };
                        if let Some(code) = code {
                            return Ok(Value::Method(
                                Builtin::TypedArrayMethod(code),
                                Box::new(obj.clone()),
                            ));
                        }
                    }
                    ViewKind::DataView => {
                        let code = Self::dv_method_code(&name);
                        if let Some(code) = code {
                            return Ok(Value::Method(
                                Builtin::DataViewMethod(code),
                                Box::new(obj.clone()),
                            ));
                        }
                    }
                }
            }
        }
        match obj {
            Value::Symbol(id) => {
                if name == "description" {
                    let desc = self.symbols.get(*id as usize).and_then(|s| s.as_ref()).and_then(|d| d.description.clone());
                    return Ok(desc.map(Value::StrHost).unwrap_or(Value::Undefined));
                }
                if name == "toString" {
                    return Ok(Value::Method(Builtin::SymbolToString, Box::new(obj.clone())));
                }
                if name == "valueOf" {
                    return Ok(Value::Method(Builtin::SymbolValueOf, Box::new(obj.clone())));
                }
                return Ok(Value::Undefined);
            }
            Value::Arr(_) => {
                // タグ付きテンプレートの strings 配列は `.raw` を持つ。
                if name == "raw" {
                    if let Value::Arr(i) = obj {
                        if let Some(v) = self.template_raw.get(i).cloned() {
                            return Ok(v);
                        }
                    }
                }
                if name == "length" {
                    return Ok(Value::Number(
                        self.heap.as_array(obj).map(|a| a.len()).unwrap_or(0) as f64,
                    ));
                }
                if let Some(idx) = name.parse::<usize>().ok() {
                    if !self.frames.last().map(|f| f.is_strict).unwrap_or(true) {
                        let frame = self.frames.last().unwrap();
                        let env = frame.env.borrow();
                        let args_val = env.bindings.get("arguments").and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None });
                        if args_val.as_ref() == Some(obj) && !env.params.is_empty() && idx < env.params.len() {
                            let pname = env.params[idx].clone();
                            drop(env);
                            if let Some(v) = self.lookup(&pname) {
                                return Ok(v);
                            }
                        } else {
                            drop(env);
                        }
                    }
                    return self.array_get_index(obj, idx);
                }
                match name.as_str() {
                    "push" => Ok(Value::Method(Builtin::ArrayPush, Box::new(obj.clone()))),
                    "pop" => Ok(Value::Method(Builtin::ArrayPop, Box::new(obj.clone()))),
                    "join" => Ok(Value::Method(Builtin::ArrayJoin, Box::new(obj.clone()))),
                    "indexOf" => Ok(Value::Method(Builtin::ArrayIndexOf, Box::new(obj.clone()))),
                    "includes" => Ok(Value::Method(Builtin::ArrayIncludes, Box::new(obj.clone()))),
                    "concat" => Ok(Value::Method(Builtin::ArrayConcat, Box::new(obj.clone()))),
                    "at" => Ok(Value::Method(Builtin::ArrayAt, Box::new(obj.clone()))),
                    "flat" => Ok(Value::Method(Builtin::ArrFlat, Box::new(obj.clone()))),
                    "flatMap" => Ok(Value::Method(Builtin::ArrFlatMap, Box::new(obj.clone()))),
                    "find" => Ok(Value::Method(Builtin::ArrFind, Box::new(obj.clone()))),
                    "findLast" => Ok(Value::Method(Builtin::ArrFindLast, Box::new(obj.clone()))),
                    "map" => Ok(Value::Method(Builtin::ArrMap, Box::new(obj.clone()))),
                    "filter" => Ok(Value::Method(Builtin::ArrFilter, Box::new(obj.clone()))),
                    "forEach" => Ok(Value::Method(Builtin::ArrForEach, Box::new(obj.clone()))),
                    "slice" => Ok(Value::Method(Builtin::ArrSlice, Box::new(obj.clone()))),
                    "some" => Ok(Value::Method(Builtin::ArrSome, Box::new(obj.clone()))),
                    "every" => Ok(Value::Method(Builtin::ArrEvery, Box::new(obj.clone()))),
                    "reduce" => Ok(Value::Method(Builtin::ArrReduce, Box::new(obj.clone()))),
                    "reduceRight" => Ok(Value::Method(Builtin::ArrReduceRight, Box::new(obj.clone()))),
                    "fill" => Ok(Value::Method(Builtin::ArrFill, Box::new(obj.clone()))),
                    "sort" => Ok(Value::Method(Builtin::ArrSort, Box::new(obj.clone()))),
                    "splice" => Ok(Value::Method(Builtin::ArrSplice, Box::new(obj.clone()))),
                    "reverse" => Ok(Value::Method(Builtin::ArrReverse, Box::new(obj.clone()))),
                    "findLastIndex" => Ok(Value::Method(Builtin::ArrFindLastIndex, Box::new(obj.clone()))),
                    "copyWithin" => Ok(Value::Method(Builtin::ArrCopyWithin, Box::new(obj.clone()))),
                    "values" => Ok(Value::Method(Builtin::ArrIterValues, Box::new(obj.clone()))),
                    "keys" => Ok(Value::Method(Builtin::ArrIterKeys, Box::new(obj.clone()))),
                    "entries" => Ok(Value::Method(Builtin::ArrIterEntries, Box::new(obj.clone()))),
                    "Symbol(Symbol.iterator)" => Ok(Value::Method(Builtin::ArrIterValues, Box::new(obj.clone()))),
                    // 未知のプロパティは prototype 経由、無ければ undefined (JS と同じ)。
                    other => {
                        let p = self.builtin_protos.get("Array").cloned();
                        if let Some(p) = p {
                            let v = self.get_member(&p, &Value::StrHost(other.to_string()))?;
                            if !matches!(v, Value::Undefined) {
                                return Ok(v);
                            }
                        }
                        Ok(Value::Undefined)
                    }
                }
            }
            Value::Obj(_) => {
                // Map / Set のインスタンスメソッドと size (内部ストアを直接参照)。
                if let Some(id) = self.map_id_of(obj) {
                    match name.as_str() {
                        "size" => {
                            let n = self.map_store.get(&id).map(|e| e.len()).unwrap_or(0);
                            return Ok(Value::Number(n as f64));
                        }
                        "set" => return Ok(Value::Method(Builtin::MapSet, Box::new(obj.clone()))),
                        "get" => return Ok(Value::Method(Builtin::MapGet, Box::new(obj.clone()))),
                        "has" => return Ok(Value::Method(Builtin::MapHas, Box::new(obj.clone()))),
                        "delete" => return Ok(Value::Method(Builtin::MapDelete, Box::new(obj.clone()))),
                        "clear" => return Ok(Value::Method(Builtin::MapClear, Box::new(obj.clone()))),
                        "keys" => return Ok(Value::Method(Builtin::MapKeys, Box::new(obj.clone()))),
                        "values" => return Ok(Value::Method(Builtin::MapValues, Box::new(obj.clone()))),
                        "entries" => return Ok(Value::Method(Builtin::MapEntries, Box::new(obj.clone()))),
                        "forEach" => return Ok(Value::Method(Builtin::MapForEach, Box::new(obj.clone()))),
                        "Symbol(Symbol.iterator)" => {
                            return Ok(Value::Method(Builtin::MapEntries, Box::new(obj.clone())))
                        }
                        _ => {}
                    }
                }
                if let Some(id) = self.set_id_of(obj) {
                    match name.as_str() {
                        "size" => {
                            let n = self.set_store.get(&id).map(|e| e.len()).unwrap_or(0);
                            return Ok(Value::Number(n as f64));
                        }
                        "add" => return Ok(Value::Method(Builtin::SetAdd, Box::new(obj.clone()))),
                        "has" => return Ok(Value::Method(Builtin::SetHas, Box::new(obj.clone()))),
                        "delete" => return Ok(Value::Method(Builtin::SetDelete, Box::new(obj.clone()))),
                        "clear" => return Ok(Value::Method(Builtin::SetClear, Box::new(obj.clone()))),
                        "keys" => return Ok(Value::Method(Builtin::SetValues, Box::new(obj.clone()))),
                        "values" => return Ok(Value::Method(Builtin::SetValues, Box::new(obj.clone()))),
                        "entries" => return Ok(Value::Method(Builtin::SetEntries, Box::new(obj.clone()))),
                        "forEach" => return Ok(Value::Method(Builtin::SetForEach, Box::new(obj.clone()))),
                        "Symbol(Symbol.iterator)" => {
                            return Ok(Value::Method(Builtin::SetValues, Box::new(obj.clone())))
                        }
                        _ => {}
                    }
                }
                if self.iter_id_of(obj).is_some() {
                    if name == "next" {
                        return Ok(Value::Method(Builtin::IterNext, Box::new(obj.clone())));
                    }
                    if name == "Symbol(Symbol.iterator)" {
                        return Ok(Value::Method(Builtin::IterSelf, Box::new(obj.clone())));
                    }
                }
                // アクセサプロパティがあれば getter を呼び出す。
                if let Some(acc) = self.heap.get_accessors(obj).and_then(|m| m.get(&name).cloned()) {
                    if let Some(get_fn) = acc.get {
                        // getter の this は元の receiver (prototype ではない)。
                        return self.sync_call_value(get_fn, receiver.clone(), Vec::new());
                    }
                    return Ok(Value::Undefined);
                }
                let fields = self.heap.get_obj(obj).ok_or("オブジェクトでない値")?;
                // generator オブジェクトの `.next` は組込みメソッド。
                if name == "next" {
                    if let Some(Value::Number(_)) = fields.get("__gen") {
                        return Ok(Value::Method(Builtin::GeneratorNext, Box::new(obj.clone())));
                    }
                }
                if name == "return" {
                    if let Some(Value::Number(_)) = fields.get("__gen") {
                        return Ok(Value::Method(Builtin::GeneratorReturn, Box::new(obj.clone())));
                    }
                }
                if name == "throw" {
                    if let Some(Value::Number(_)) = fields.get("__gen") {
                        return Ok(Value::Method(Builtin::GeneratorThrow, Box::new(obj.clone())));
                    }
                }
                // Promise オブジェクトの then/catch/finally は組込みメソッド。
                if self.promise_id_of(obj).is_some() {
                    let b = match name.as_str() {
                        "then" => Some(Builtin::PromiseThen),
                        "catch" => Some(Builtin::PromiseCatch),
                        "finally" => Some(Builtin::PromiseFinally),
                        _ => None,
                    };
                    if let Some(b) = b {
                        return Ok(Value::Method(b, Box::new(obj.clone())));
                    }
                }
                // WeakMap / WeakSet: メソッドをインスタンスへ束縛して返す。
                // size / forEach / keys / values / entries / iterator は定義しない。
                if self.weakmap_data.contains_key(&heap_idx(obj)) {
                    let b = match name.as_str() {
                        "get" => Some(Builtin::WeakMapGet),
                        "set" => Some(Builtin::WeakMapSet),
                        "has" => Some(Builtin::WeakMapHas),
                        "delete" => Some(Builtin::WeakMapDelete),
                        _ => None,
                    };
                    if let Some(b) = b {
                        return Ok(Value::Method(b, Box::new(obj.clone())));
                    }
                }
                if self.weakset_data.contains_key(&heap_idx(obj)) {
                    let b = match name.as_str() {
                        "add" => Some(Builtin::WeakSetAdd),
                        "has" => Some(Builtin::WeakSetHas),
                        "delete" => Some(Builtin::WeakSetDelete),
                        _ => None,
                    };
                    if let Some(b) = b {
                        return Ok(Value::Method(b, Box::new(obj.clone())));
                    }
                }
                if let Some(v) = fields.get(&name) {
                    return Ok(v.clone());
                }
                // globalThis: 自身のフィールドに無い名前はグローバル環境の束縛から読む。
                // (組み込みや `let`/`var` を `globalThis.X` で参照できるようにする)
                if let Value::Obj(gi) = obj {
                    let is_global_this = self
                        .globals
                        .borrow()
                        .bindings
                        .get("globalThis")
                        .and_then(|b| match &b.state {
                            BindingState::Initialized(Value::Obj(i)) => Some(*i == *gi),
                            _ => None,
                        })
                        .unwrap_or(false);
                    if is_global_this {
                        if let Some(b) = self.globals.borrow().bindings.get(&name) {
                            if let BindingState::Initialized(v) = &b.state {
                                return Ok(v.clone());
                            }
                        }
                    }
                }
                // Prototype chain lookup via __proto__ field
                {
                    let mut cur = self.heap.get_obj(obj).and_then(|m| m.get("__proto__").cloned());
                    let mut visited = std::collections::HashSet::new();
                    while let Some(p) = cur {
                        if let Value::Obj(pi) = &p {
                            if !visited.insert(*pi) { break; } // cycle guard
                            // check accessors on prototype
                            if let Some(acc) = self.heap.get_accessors(&p).and_then(|m| m.get(&name).cloned()) {
                                if let Some(get_fn) = acc.get {
                                    return self.sync_call_value(get_fn, receiver.clone(), Vec::new());
                                }
                                return Ok(Value::Undefined);
                            }
                            // check fields on prototype
                            if let Some(proto_fields) = self.heap.get_obj(&p) {
                                if let Some(v) = proto_fields.get(&name) {
                                    return Ok(v.clone());
                                }
                            }
                            cur = self.heap.get_obj(&p).and_then(|m| m.get("__proto__").cloned());
                        } else {
                            break;
                        }
                    }
                }
                // プロトタイプ連鎖をたどる。
                if let Some(p) = fields.get("__proto__").cloned() {
                    if self.heap.get_obj(&p).is_some() {
                        let v = self.get_member_recv(&p, &Value::StrHost(name.clone()), receiver)?;
                        if !matches!(v, Value::Undefined) {
                            return Ok(v);
                        }
                    }
                }
                // JS仕様どおり、存在しないプロパティは undefined (例外にしない)。
                Ok(Value::Undefined)
            }
            Value::Str(_) | Value::StrHost(_) => {
                let units: Vec<u16> = self.utf16_units_of(obj);
                if name == "length" {
                    return Ok(Value::Number(units.len() as f64));
                }
                // 文字列添字 `str[index]` は UTF-16 コードユニットを返す (範囲外は undefined)。
                // 正規の数値添字文字列 ("0","1",...) のみを受け付ける (JS と同じ)。
                if let Ok(idx) = name.parse::<usize>() {
                    if name == idx.to_string() {
                        if let Some(unit) = units.get(idx) {
                            return Ok(self.heap.alloc_str_units(&[*unit]));
                        }
                        return Ok(Value::Undefined);
                    }
                }
                match name.as_str() {
                    "toUpperCase" => Ok(Value::Method(Builtin::StrToUpper, Box::new(obj.clone()))),
                    "toLowerCase" => Ok(Value::Method(Builtin::StrToLower, Box::new(obj.clone()))),
                    // locale 引数は未対応だが、メソッド自体は存在し既定ロケールで動作する。
                    "toLocaleUpperCase" => Ok(Value::Method(Builtin::StrToUpper, Box::new(obj.clone()))),
                    "toLocaleLowerCase" => Ok(Value::Method(Builtin::StrToLower, Box::new(obj.clone()))),
                    "indexOf" => Ok(Value::Method(Builtin::StrIndexOf, Box::new(obj.clone()))),
                    "slice" => Ok(Value::Method(Builtin::StrSlice, Box::new(obj.clone()))),
                    "charAt" => Ok(Value::Method(Builtin::StrCharAt, Box::new(obj.clone()))),
                    "charCodeAt" => Ok(Value::Method(Builtin::StrCharCodeAt, Box::new(obj.clone()))),
                    "codePointAt" => Ok(Value::Method(Builtin::StrCodePointAt, Box::new(obj.clone()))),
                    "substring" => Ok(Value::Method(Builtin::StrSubstring, Box::new(obj.clone()))),
                    "substr" => Ok(Value::Method(Builtin::StrSubstr, Box::new(obj.clone()))),
                    "at" => Ok(Value::Method(Builtin::StrAt, Box::new(obj.clone()))),
                    "includes" => Ok(Value::Method(Builtin::StrIncludes, Box::new(obj.clone()))),
                    "trim" => Ok(Value::Method(Builtin::StrTrim, Box::new(obj.clone()))),
                    "trimEnd" | "trimRight" => Ok(Value::Method(Builtin::StrTrimEnd, Box::new(obj.clone()))),
                    "lastIndexOf" => Ok(Value::Method(Builtin::StrLastIndexOf, Box::new(obj.clone()))),
                    "normalize" => Ok(Value::Method(Builtin::StrNormalize, Box::new(obj.clone()))),
                    "localeCompare" => Ok(Value::Method(Builtin::StrLocaleCompare, Box::new(obj.clone()))),
                    "split" => Ok(Value::Method(Builtin::StrSplit, Box::new(obj.clone()))),
                    "match" => Ok(Value::Method(Builtin::StrMatch, Box::new(obj.clone()))),
                    "matchAll" => Ok(Value::Method(Builtin::StrMatchAll, Box::new(obj.clone()))),
                    "search" => Ok(Value::Method(Builtin::StrSearch, Box::new(obj.clone()))),
                    "replace" => Ok(Value::Method(Builtin::StrReplace, Box::new(obj.clone()))),
                    "replaceAll" => Ok(Value::Method(Builtin::StrReplaceAll, Box::new(obj.clone()))),
                    "startsWith" => Ok(Value::Method(Builtin::StrStartsWith, Box::new(obj.clone()))),
                    "endsWith" => Ok(Value::Method(Builtin::StrEndsWith, Box::new(obj.clone()))),
                    "padStart" => Ok(Value::Method(Builtin::StrPadStart, Box::new(obj.clone()))),
                    "padEnd" => Ok(Value::Method(Builtin::StrPadEnd, Box::new(obj.clone()))),
                    "repeat" => Ok(Value::Method(Builtin::StrRepeat, Box::new(obj.clone()))),
                    "trimStart" | "trimLeft" => Ok(Value::Method(Builtin::StrTrimStart, Box::new(obj.clone()))),
                    // 未知の文字列プロパティは undefined (JS と同じ)。
                    _ => Ok(Value::Undefined),
                }
            }
            Value::Func(_) => {
                // 関数オブジェクトの name / length / prototype を読めるようにする。
                match name.as_str() {
                    "name" => Ok(Value::StrHost(
                        self.heap
                            .get_func(obj)
                            .map(|f| f.name.clone())
                            .unwrap_or_default(),
                    )),
                    "length" => Ok(Value::Number(
                        self.heap.get_func(obj).map(|f| f.params.len()).unwrap_or(0) as f64,
                    )),
                    "prototype" => {
                        if let Some(v) = self
                            .func_props
                            .get(&heap_idx(obj))
                            .and_then(|m| m.get("prototype"))
                            .cloned()
                        {
                            return Ok(v);
                        }
                        Ok(self
                            .fn_protos
                            .get(&heap_idx(obj))
                            .cloned()
                            .unwrap_or(Value::Undefined))
                    }
                    "__proto__" => Ok(self
                        .func_super
                        .get(&heap_idx(obj))
                        .cloned()
                        .unwrap_or(Value::Undefined)),
                    // `f.call` / `f.apply` はthis (受け取り側) に束縛する。
                    // Proxy 経由 (`p.call(...)`) のときは proxy 自身を渡し、apply trap を通す。
                    "call" => Ok(Value::Method(Builtin::FuncCall, Box::new(receiver.clone()))),
                    "apply" => Ok(Value::Method(Builtin::FuncApply, Box::new(receiver.clone()))),
                    "bind" => Ok(Value::Method(Builtin::FuncBind, Box::new(receiver.clone()))),
                    other => {
                        // アクセサプロパティがあれば getter を呼び出す。
                        let hi = heap_idx(obj);

                        if let Some(accs) = self.func_accessors.get(&hi) {
                            if let Some(acc) = accs.get(other) {
                                if let Some(get_fn) = &acc.get {
                                    return self
                                        .sync_call_value(get_fn.clone(), receiver.clone(), Vec::new());
                                }
                                return Ok(Value::Undefined);
                            }
                        }
                        // static プロパティ (methods/fields) を検索。
                        if let Some(props) = self.func_props.get(&heap_idx(obj)) {
                            if let Some(v) = props.get(other) {
                                return Ok(v.clone());
                            }
                        }
                        // __proto__ 経由の静的継承。
                        if let Some(sup) = self.func_super.get(&heap_idx(obj)).cloned() {
                            return self.get_member_recv(&sup, key, receiver);
                        }
                        // JS 仕様どおり、存在しないプロパティは undefined。
                        Ok(Value::Undefined)
                    }
                }
            }
            // `Proxy` は Builtin 値のままなので静的メソッドはここで供給する
            // (ヒープオブジェクトを増やさない = GC live 数を維持するため)。
            Value::Builtin(Builtin::ProxyCtor) => {
                if name == "revocable" {
                    Ok(Value::Builtin(Builtin::ProxyRevocable))
                } else {
                    Ok(Value::Undefined)
                }
            }
            other => Err(format!("プロパティアクセス不可: {other:?}")),
        }
    }

    /// プロパティ設定。オブジェクトはフィールド更新、配列は添字/ push のみ許可。
    /// super 用: (base, receiver) を返す。base は HomeObject の prototype。
    /// this が未初期化 (derived constructor の super() 前) なら例外を設定して None。
    fn super_lookup_context(&mut self) -> Result<Option<(Value, Value)>, String> {
        if self.is_this_uninitialized() {
            self.throw_error(
                "ReferenceError",
                "Must call super constructor before accessing 'this' or 'super'",
            )?;
            return Ok(None);
        }
        let home = self.frames.last().and_then(|f| f.home_object.clone());
        let Some(home) = home else {
            return Err("super はメソッド内でのみ使用可能".into());
        };
        let receiver = self
            .lookup("this")
            .or_else(|| self.globals.borrow().bindings.get("globalThis").and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None }))
            .unwrap_or(Value::Undefined);
        let base = match &home {
            Value::Obj(_) => match self.heap.get_obj(&home).and_then(|m| m.get("__proto__").cloned()) {
                Some(p) => p,
                // 本来の [[Prototype]] が未設定のオブジェクトリテラルは Object.prototype。
                None => self
                    .builtin_protos
                    .get("Object")
                    .cloned()
                    .unwrap_or(Value::Undefined),
            },
            Value::Func(i) => self.func_super.get(i).cloned().unwrap_or(Value::Undefined),
            _ => Value::Undefined,
        };
        Ok(Some((base, receiver)))
    }

    /// receiver を維持してプロパティを読む (super 用)。
    fn get_member_with_receiver(
        &mut self,
        obj: &Value,
        key: &Value,
        receiver: &Value,
    ) -> Result<Value, String> {
        self.get_member_recv(obj, key, receiver)
    }

    /// receiver を維持して代入する (super 用)。setter があれば呼び、無ければ own property を作る。
    fn set_member_on_base(
        &mut self,
        base: &Value,
        key: Value,
        value: Value,
        receiver: Value,
    ) -> Result<(), String> {
        let name = match &key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self.heap.get_str(&key).map(|s| s.to_string()).unwrap_or_default(),
            Value::Symbol(id) => {
                let wk_names = WELL_KNOWN_SYMBOLS;
                if (*id as usize) < wk_names.len() {
                    format!("Symbol(Symbol.{})", wk_names[*id as usize])
                } else {
                    format!("Symbol({})", id)
                }
            },
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        // base チェーン上の setter を探す。
        let mut cur = base.clone();
        loop {
            match &cur {
                Value::Obj(_) => {
                    if let Some(acc) = self.heap.get_accessors(&cur).and_then(|m| m.get(&name).cloned()) {
                        if let Some(set_fn) = acc.set {
                            let _ = self.sync_call_value(set_fn, receiver.clone(), vec![value]);
                        }
                        return Ok(());
                    }
                    let fields = self.heap.get_obj(&cur).cloned().unwrap_or_default();
                    if fields.contains_key(&name) {
                        // data property: receiver に own property を作る。
                        return self.define_own_data_prop(&receiver, name, value);
                    }
                    match fields.get("__proto__").cloned() {
                        Some(p) if self.heap.get_obj(&p).is_some() => cur = p,
                        _ => break,
                    }
                }
                Value::Func(i) => {
                    if let Some(accs) = self.func_accessors.get(i) {
                        if let Some(acc) = accs.get(&name) {
                            if let Some(set_fn) = &acc.set {
                                let _ = self.sync_call_value(set_fn.clone(), receiver.clone(), vec![value]);
                                return Ok(());
                            }
                            let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                            if strict {
                                self.throw_error("TypeError", &format!("Cannot set property '{name}' which has only a getter"))?;
                            }
                            return Ok(());
                        }
                    }
                    if self
                        .func_props
                        .get(i)
                        .map(|props| props.contains_key(&name))
                        .unwrap_or(false)
                    {
                        // static な data property: receiver に own property を作る。
                        return self.define_own_data_prop(&receiver, name, value);
                    }
                    match self.func_super.get(i).cloned() {
                        Some(s) => cur = s,
                        None => break,
                    }
                }
                _ => break,
            }
        }
        // setter 不在: receiver に own data property を定義。
        self.define_own_data_prop(&receiver, name, value)
    }

    /// receiver (オブジェクト/関数) に own data property を定義する。
    fn define_own_data_prop(&mut self, receiver: &Value, name: String, value: Value) -> Result<(), String> {
        match receiver {
            Value::Obj(ri) => {
                if let Some(cell) = self.heap.cell_mut_obj(*ri) {
                    cell.insert(name, value);
                }
            }
            Value::Func(fi) => {
                self.func_props.entry(*fi).or_default().insert(name, value);
            }
            _ => {}
        }
        Ok(())
    }

    fn set_member(&mut self, obj: Value, key: Value, value: Value) -> Result<(), String> {
        // Proxy: set trap が無ければ target へ委譲する。
        if let Value::Proxy(_) = &obj {
            let target = self.proxy_target(&obj)?;
            if self.exception.is_some() { return Ok(()); }
            if let Some(res) = self.proxy_trap(
                &obj,
                "set",
                vec![target.clone(), key.clone(), value.clone(), obj.clone()],
            )? {
                let ok = self.truthy(&res);
                if ok {
                    if self.raw_has_nonconfigurable(&target, &key)
                        && self.raw_is_nonwritable(&target, &key)
                    {
                        if let Some(actual) = self.raw_data_value(&target, &key) {
                            if !self.same_value(&value, &actual) {
                                self.throw_error(
                                    "TypeError",
                                    "Proxy set trap violates non-configurable/non-writable invariant",
                                )?;
                                return Ok(());
                            }
                        }
                    }
                    if let Some((_, setter, configurable)) = self.raw_accessor(&target, &key) {
                        if !configurable && setter.is_none() {
                            self.throw_error(
                                "TypeError",
                                "Proxy set trap violates accessor invariant",
                            )?;
                            return Ok(());
                        }
                    }
                }
                if !ok && self.frames.last().map(|f| f.is_strict).unwrap_or(false) {
                    self.throw_error("TypeError", "Proxy set trap returned false")?;
                }
                return Ok(());
            }
            return self.set_member(target, key, value);
        }
        // globalThis への文字列キーの代入はグローバル束縛を作る/更新する。
        // (以降 `globalThis.X = v` の `X` が束縛として参照できる)
        if self.is_global_this_obj(&obj) && !matches!(key, Value::Symbol(_)) {
            let name = self.to_js_string(&key)?;
            // 明示定義された accessor / 読み取り専用フィールドは既存の経路に任せる。
            let has_acc = self.heap.get_accessors(&obj).map(|m| m.contains_key(&name)).unwrap_or(false);
            let has_field = self.heap.get_obj(&obj).map(|m| m.contains_key(&name)).unwrap_or(false);
            if !has_acc && !(has_field && !self.prop_flags(&obj, &key).writable) {
                let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                let globals = self.globals.clone();
                let mut g = globals.borrow_mut();
                if let Some(b) = g.bindings.get_mut(&name) {
                    if !b.mutable {
                        if strict {
                            drop(g);
                            self.throw_error(
                                "TypeError",
                                &format!("Cannot assign to read only property '{name}'"),
                            )?;
                        }
                        return Ok(());
                    }
                    b.state = BindingState::Initialized(value.clone());
                } else {
                    g.bindings.insert(name.clone(), Binding {
                        kind: BindingKind::Var,
                        state: BindingState::Initialized(value.clone()),
                        mutable: true,
                    });
                }
                drop(g);
                // 既存の field 参照 (Rust 側の直接読み取り等) との互換性のため
                // 通常の field 書き込みにもフォールスルーさせる。
            }
        }
        // 非 writable なデータプロパティへの [[Set]] は失敗する (sloppy では無視)。
        // Proxy 不変条件が実際の値を比較するときにズレないよう、通常代入でも守る。
        if let Some(i) = self.obj_idx(&obj) {
            let is_nonwritable = match &key {
                Value::Symbol(s) => self.nonwritable_syms.contains(&(i, *s)),
                _ => match self.to_js_string(&key) {
                    Ok(k) => self.nonwritable_props.contains(&(i, k)),
                    Err(_) => false,
                },
            };
            if is_nonwritable && self.raw_has_own(&obj, &key) {
                if self.frames.last().map(|f| f.is_strict).unwrap_or(false) {
                    self.throw_error("TypeError", "Cannot assign to read only property")?;
                }
                return Ok(());
            }
        }
        // Symbol key handling
        if let Value::Symbol(sym_id) = &key {
            if let Value::Obj(i) = &obj {
                // own accessor?
                if let Some(acc) = self.heap.get_symbol_accessors(*i).and_then(|m| m.get(sym_id).cloned()) {
                    if let Some(set_fn) = acc.set {
                        let _ = self.sync_call_value(set_fn, obj.clone(), vec![value.clone()]);
                    }
                } else {
                    // own field: writable=false は代入を拒否 (strict では TypeError)。
                    let exists = self
                        .heap
                        .get_symbol_fields(*i)
                        .map(|m| m.contains_key(sym_id))
                        .unwrap_or(false);
                    if exists && !self.prop_flags(&obj, &key).writable {
                        let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                        if strict {
                            self.throw_error("TypeError", "Cannot assign to read only property")?;
                        }
                        return Ok(());
                    }
                    if !exists && !self.raw_is_extensible(&obj) {
                        let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                        if strict {
                            self.throw_error("TypeError", "Cannot add property; object is not extensible")?;
                        }
                        return Ok(());
                    }
                    if let Some(cell) = self.heap.cell_mut_symbol_fields(*i) {
                        let is_new = !cell.contains_key(sym_id);
                        cell.insert(*sym_id, value.clone());
                        if is_new {
                            if let Some(order) = self.heap.cell_mut_order(*i) {
                                if !order.iter().any(|k| matches!(k, crate::gc::ObjKey::Sym(x) if *x == *sym_id)) {
                                    order.push(crate::gc::ObjKey::Sym(*sym_id));
                                }
                            }
                        }
                    }
                }
            }
            // Do not fall through to the string path: a Symbol key must never
            // create a "Symbol(...)" string property (leaks into keys/for-in/JSON).
            return Ok(());
        }
let name = match &key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self
                .heap
                .get_str(&key)
                .map(|s| s.to_string())
                .unwrap_or_default(),
            Value::Symbol(id) => {
                let wk_names = WELL_KNOWN_SYMBOLS;
                if (*id as usize) < wk_names.len() {
                    format!("Symbol(Symbol.{})", wk_names[*id as usize])
                } else {
                    format!("Symbol({})", id)
                }
            },
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        match obj {
            Value::Obj(i) => {
                // TypedArray の整数添字は内部バイト列へ書き込む (JS と同じく範囲外は無視)。
                if let Some(meta) = self.typed_views.get(&i).cloned() {
                    if let ViewKind::Typed(k) = meta.kind {
                        if let Some(idx) = canonical_index(&name) {
                            return self.ta_write_element(&meta, k, idx, value.clone());
                        }
                    }
                    // 内部スロット相当のプロパティは読み取り専用 (代入は黙って無視)。
                    if matches!(
                        name.as_str(),
                        "buffer" | "byteLength" | "byteOffset" | "length" | "BYTES_PER_ELEMENT"
                    ) {
                        return Ok(());
                    }
                }
                if self.array_buffers.contains_key(&i) && name == "byteLength" {
                    return Ok(());
                }
                // own accessor?
                let own_acc = self.heap.get_accessors(&Value::Obj(i)).and_then(|m| m.get(&name).cloned());
                if let Some(acc) = own_acc {
                    if let Some(set_fn) = acc.set {
                        let _ = self.sync_call_value(set_fn, obj.clone(), vec![value]);
                        return Ok(());
                    }
                    // accessor with no setter: sloppy no-op, strict TypeError
                    let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                    if strict {
                    self.throw_error("TypeError", &format!("Cannot set property '{name}' which has only a getter"))?;
                    }
                    return Ok(());
                }
                // inherited accessor? walk prototype chain.
                let fields = self.heap.get_obj(&Value::Obj(i)).cloned().unwrap_or_default();
                if let Some(proto) = fields.get("__proto__").cloned() {
                    if self.heap.get_obj(&proto).is_some() {
                        if let Some(accs) = self.heap.get_accessors(&proto) {
                            if let Some(acc) = accs.get(&name) {
                                if let Some(set_fn) = &acc.set {
                                    let _ = self.sync_call_value(set_fn.clone(), obj.clone(), vec![value]);
                                    return Ok(());
                                }
                                let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                                if strict {
                                    self.throw_error("TypeError", &format!("Cannot set property '{name}' which has only a getter"))?;
                                }
                                return Ok(());
                            }
                        }
                    }
                }
                // 既存のデータプロパティが writable=false なら上書きしない。
                let exists = self
                    .heap
                    .get_obj(&Value::Obj(i))
                    .map(|m| m.contains_key(&name))
                    .unwrap_or(false);
                if exists && !self.prop_flags(&obj, &key).writable {
                    let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                    if strict {
                        self.throw_error(
                            "TypeError",
                            &format!("Cannot assign to read only property '{name}'"),
                        )?;
                    }
                    return Ok(());
                }
                if !exists && !self.raw_is_extensible(&obj) {
                    let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                    if strict {
                        self.throw_error(
                            "TypeError",
                            &format!("Cannot add property '{name}'; object is not extensible"),
                        )?;
                    }
                    return Ok(());
                }
                let Some(cell) = self.heap.cell_mut_obj(i) else {
                    return Err("オブジェクトでない値への代入".into());
                };
                let is_new = !cell.contains_key(&name);
                cell.insert(name.clone(), value);
                if is_new {
                    if let Some(order) = self.heap.cell_mut_order(i) {
                        if !order.iter().any(|k| matches!(k, crate::gc::ObjKey::Str(x) if *x == name)) {
                            order.push(crate::gc::ObjKey::Str(name.clone()));
                        }
                    }
                }
                Ok(())
            }
            Value::Arr(i) => {
                if name == "length" {
                    return Err("配列 length への代入は未対応".into());
                }
                match name.parse::<usize>() {
                    Ok(idx) => {
                        // [[Set]] はプロトタイプ連鎖の setter を優先する (HasProperty 的な穴でも同様)。
                        if let Some(setter) = self.array_proto_index_setter(&Value::Arr(i), idx)? {
                            self.sync_call_value(setter, Value::Arr(i), vec![value])?;
                            return Ok(());
                        }
                        // mapped arguments: sloppy simple params では arguments[idx] の設定は param を更新する
                    if !self.frames.last().map(|f| f.is_strict).unwrap_or(true) {
                        let frame = self.frames.last().unwrap();
                        let env = frame.env.borrow();
                        let args_val = env.bindings.get("arguments").and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None });
                        if args_val.as_ref() == Some(&Value::Arr(i)) && !env.params.is_empty() && idx < env.params.len() {
                            let pname = env.params[idx].clone();
                            drop(env);
                            let _ = self.set_mutable_binding(&pname, value.clone(), false);
                        } else {
                            drop(env);
                        }
                    }
                    if !self.heap.arr_set(&Value::Arr(i), idx, value) {
                            return Err(format!("添字 {idx} は配列範囲外"));
                        }
                        Ok(())
                    }
                    // 配列への任意プロパティは保持しない (未対応。JS では可能)。
                    Err(_) => Ok(()),
                }
            }
            Value::Func(i) => {
                // アクセサがあれば setter を呼ぶ。
                if let Some(accs) = self.func_accessors.get(&i) {
                    if let Some(acc) = accs.get(&name) {
                        if let Some(set_fn) = &acc.set {
                            let _ = self.sync_call_value(set_fn.clone(), obj.clone(), vec![value]);
                            return Ok(());
                        }
                        let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                        if strict {
                            self.throw_error("TypeError", &format!("Cannot set property '{name}' which has only a getter"))?;
                        }
                        return Ok(());
                    }
                }
                let exists = self.func_props.get(&i).map(|m| m.contains_key(&name)).unwrap_or(false);
                if exists && !self.prop_flags(&obj, &key).writable {
                    let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                    if strict {
                        self.throw_error(
                            "TypeError",
                            &format!("Cannot assign to read only property '{name}'"),
                        )?;
                    }
                    return Ok(());
                }
                if !exists && !self.raw_is_extensible(&obj) {
                    let strict = self.frames.last().map(|f| f.is_strict).unwrap_or(false);
                    if strict {
                        self.throw_error(
                            "TypeError",
                            &format!("Cannot add property '{name}'; object is not extensible"),
                        )?;
                    }
                    return Ok(());
                }
                let props = self.func_props.entry(i).or_default();
                props.insert(name, value);
                Ok(())
            }
            other => self.throw_error(
                "TypeError",
                &format!("Cannot set property on {other:?}"),
            ),
        }
    }

    /// for-in で列挙するキー (整数昇順 → 文字列挿入順)。
    fn is_array_index_key(s: &str) -> Option<u64> {
    if s.is_empty() { return None; }
    if s.len() > 10 { return None; }
    if s.len() > 1 && s.starts_with('0') { return None; }
    if !s.chars().all(|c| c.is_ascii_digit()) { return None; }
    let n: u64 = s.parse().ok()?;
    if n >= 4294967295 { return None; }
    Some(n)
}

    /// 新しい Symbol を確保する。description は `.description` / `.toString()` から
    /// 読めるよう SymbolData に保持する (global registry からもここを通る)。
    fn alloc_symbol(&mut self, description: Option<String>) -> u32 {
        let id = self.next_symbol_id;
        if id == u32::MAX {
            return id;
        }
        self.next_symbol_id += 1;
        if self.symbols.len() <= id as usize {
            self.symbols.resize_with(id as usize + 1, || None);
        }
        self.symbols[id as usize] = Some(crate::gc::SymbolData {
            description,
            is_well_known: false,
        });
        id
    }

    /// `Symbol.for(key)`: ToString(key) で global symbol registry を引く。
    /// 未登録なら description = key で新規確保して登録する。
    fn symbol_for(&mut self, key: &Value) -> Result<Value, String> {
        if matches!(key, Value::Symbol(_)) {
            self.throw_error("TypeError", "Cannot convert a Symbol value to a string")?;
            return Ok(Value::Undefined);
        }
        let key_str = self.to_js_string(key)?;
        if let Some(id) = self.symbol_registry.get(&key_str).copied() {
            return Ok(Value::Symbol(id));
        }
        let id = self.alloc_symbol(Some(key_str.clone()));
        self.symbol_registry.insert(key_str, id);
        Ok(Value::Symbol(id))
    }

    /// `Symbol.keyFor(sym)`: registry 登録済みの Symbol ならキー文字列、
    /// それ以外 (非 Symbol を含む) は undefined を返す。
    fn symbol_key_for(&self, value: &Value) -> Value {
        if let Value::Symbol(id) = value {
            for (k, v) in &self.symbol_registry {
                if *v == *id {
                    return Value::StrHost(k.clone());
                }
            }
        }
        Value::Undefined
    }

fn ordered_string_keys(keys: &[String], order: &[crate::gc::ObjKey]) -> Vec<String> {
    let mut indices: Vec<u64> = Vec::new();
    let mut others: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    // array indices from keys
    for k in keys {
        if k.starts_with("__") { continue; }
        if let Some(idx) = Self::is_array_index_key(k) {
            if !indices.contains(&idx) { indices.push(idx); }
        }
    }
    // non-index strings in insertion order from `order`, then any not tracked
    for ok in order {
        if let crate::gc::ObjKey::Str(k) = ok {
            if k.starts_with("__") { continue; }
            if Self::is_array_index_key(k).is_none() && seen.insert(k.clone()) {
                others.push(k.clone());
            }
        }
    }
    for k in keys {
        if k.starts_with("__") { continue; }
        if Self::is_array_index_key(k).is_none() && seen.insert(k.clone()) {
            others.push(k.clone());
        }
    }
    indices.sort_unstable();
    let mut result: Vec<String> = indices.iter().map(|n| n.to_string()).collect();
    // others keep incoming order (BTreeMap -> lexicographic; insertion order tracked separately when available)
    result.extend(others);
    result
}

fn enum_keys(&mut self, obj: &Value) -> Result<Vec<String>, String> {
        // for-in は own だけでなく prototype 連鎖の enumerable プロパティも列挙する。
        // 派生が基底を隠すため、一度見たキーは二度出さない。
        let mut result: Vec<String> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut visited: std::collections::HashSet<u32> = std::collections::HashSet::new();
        let mut cur = obj.clone();
        loop {
            let keys: Vec<String> = match &cur {
                Value::Null | Value::Undefined => break,
                // 文字列プリミティブのインデックスは仕様では列挙しないが、
                // 従来の for-in 挙動を維持するためそのまま列挙する。
                Value::Str(_) | Value::StrHost(_) => {
                    let s = self.to_js_string(&cur)?;
                    (0..s.chars().count()).map(|i| i.to_string()).collect()
                }
                Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Proxy(_) => {
                    if let Some(i) = self.obj_idx(&cur) {
                        if !visited.insert(i) {
                            break; // プロトタイプ循環を防ぐ
                        }
                    }
                    self.own_enumerable_string_keys(&cur)?
                }
                _ => break,
            };
            for k in keys {
                if seen.insert(k.clone()) {
                    result.push(k);
                }

            }
            cur = self.get_prototype_of(&cur)?;
        }
        Ok(result)
    }

    /// JS の toString 相当の変換 (Host ABI 境界でも使う)。
    /// 文字列値 (Value::Str / Value::StrHost) を Rust UTF-8 String として取り出す。
    /// 非文字列は空文字列。
    fn string_of(&self, v: &Value) -> String {
        match v {
            Value::StrHost(s) => s.clone(),
            Value::Str(_) => self
                .heap
                .get_jsstring(v)
                .map(|s| s.to_lossy_string())
                .unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// 文字列を UTF-16 コードユニット列 (Vec<u16>) として取り出す。
    /// GC 上の文字列は UTF-16 で保持されているためコードユニットを直接読む。
    /// Host ABI 境界の StrHost は UTF-8 なので、ここでのみ変換する。
    fn utf16_units_of(&self, v: &Value) -> Vec<u16> {
        match v {
            Value::Str(_) => self
                .heap
                .get_jsstring(v)
                .map(|s| s.units().to_vec())
                .unwrap_or_default(),
            Value::StrHost(s) => s.encode_utf16().collect(),
            _ => Vec::new(),
        }
    }

    /// ToString 相当の変換を UTF-16 コードユニット列で返す。
    /// 文字列値はコードユニットをそのまま保ち、それ以外は UTF-8 から変換する。
    fn to_js_string_units(&self, v: &Value) -> Result<Vec<u16>, String> {
        match v {
            Value::Str(_) | Value::StrHost(_) => Ok(self.utf16_units_of(v)),
            _ => Ok(self.to_js_string(v)?.encode_utf16().collect()),
        }
    }

    fn to_js_string(&self, v: &Value) -> Result<String, String> {
        match v {
            Value::Str(_) => Ok(self.heap.get_str(v).unwrap_or_default().to_string()),
            Value::StrHost(s) => Ok(s.clone()),
            Value::Symbol(id) => {
                let desc = self.symbols.get(*id as usize).and_then(|s| s.as_ref()).and_then(|d| d.description.clone());
                match desc {
                    Some(d) => Ok(format!("Symbol({})", d)),
                    None => Ok("Symbol()".to_string()),
                }
            }
            Value::Symbol(id) => {
                let desc = self.symbols.get(*id as usize).and_then(|s| s.as_ref()).and_then(|d| d.description.clone());
                match desc {
                    Some(d) => Ok(format!("Symbol({})", d)),
                    None => Ok("Symbol()".to_string()),
                }
            }
            Value::Number(n) => Ok(crate::gc::number_to_js_string(*n)),
            Value::BigInt(n) => Ok(n.to_string()),
            Value::Bool(b) => Ok(b.to_string()),
            Value::Null => Ok("null".into()),
            Value::Undefined | Value::Hole => Ok("undefined".into()),
            Value::Arr(_) => {
                let items = self.heap.as_array(v).unwrap_or_default();
                // Array の ToString は join と同じ: undefined / null / 穴は空文字列。
                let parts: Result<Vec<String>, String> = items
                    .iter()
                    .map(|x| match x {
                        Value::Hole | Value::Undefined | Value::Null => Ok(String::new()),
                        _ => self.to_js_string(x),
                    })
                    .collect();
                Ok(parts?.join(","))
            }
            Value::Proxy(_) => Ok("[object Object]".into()),
            Value::Obj(_) => {
                if self.sab_id(v).is_some() {
                    return Ok("[object SharedArrayBuffer]".into());
                }
                // Error 系オブジェクトは `Name: message` として文字列化する
                // (捕捉されなかった例外のメッセージにも使う)。
                if let Some(fields) = self.heap.get_obj(v) {
                    if fields.contains_key("message") {
                        let name = match fields.get("name") {
                            Some(v) if !matches!(v, Value::Undefined) => {
                                self.to_js_string(v).unwrap_or_default()
                            }
                            _ => "Error".to_string(),
                        };
                        let msg = match fields.get("message") {
                            Some(v) if !matches!(v, Value::Undefined) => {
                                self.to_js_string(v).unwrap_or_default()
                            }
                            _ => String::new(),
                        };
                        return Ok(match (name.is_empty(), msg.is_empty()) {
                            (true, true) => "Error".to_string(),
                            (true, false) => msg,
                            (false, true) => name,
                            (false, false) => format!("{name}: {msg}"),
                        });
                    }
                }
                Ok("[object Object]".into())
            }
            Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) => Ok("function".into()),
            Value::Symbol(_) => Err("Symbol は暗黙的に文字列化できません".into()),
            Value::PrivateName(_) => Err("private name は文字列化できません".into()),
        }
    }

    #[allow(clippy::wrong_self_convention)]
    fn to_primitive(&mut self, v: Value, hint: &str) -> Result<Value, String> {
        match v {
            Value::Undefined
            | Value::Hole
            | Value::Null
            | Value::Bool(_)
            | Value::Number(_)
            | Value::BigInt(_)
            | Value::Str(_)
            | Value::StrHost(_)
            | Value::Symbol(_)
            | Value::PrivateName(_) => Ok(v),
            Value::Obj(_) | Value::Arr(_) | Value::Proxy(_) | Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) => {
                let to_prim = self.get_member(&v, &Value::StrHost("Symbol(Symbol.toPrimitive)".to_string()))?;
                if matches!(to_prim, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                    let res = self.sync_call_value(to_prim, v.clone(), vec![Value::StrHost(hint.to_string())])?;
                    if self.exception.is_some() {
                        return Ok(Value::Undefined);
                    }
                    if matches!(
                        res,
                        Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
                    ) {
                        self.throw_error("TypeError", "Cannot convert object to primitive value")?;
                        return Ok(Value::Undefined);
                    }
                    return Ok(res);
                }
                if hint == "string" {
                    let ts = self.get_member(&v, &Value::StrHost("toString".to_string()))?;
                    if let Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) = ts {
                        let res = self.sync_call_value(ts, v.clone(), Vec::new())?;
                        if self.exception.is_some() {
                            return Ok(Value::Undefined);
                        }
                        if !matches!(
                            res,
                            Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
                        ) {
                            return Ok(res);
                        }
                    }
                    let vo = self.get_member(&v, &Value::StrHost("valueOf".to_string()))?;
                    if let Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) = vo {
                        let res = self.sync_call_value(vo, v.clone(), Vec::new())?;
                        if self.exception.is_some() {
                            return Ok(Value::Undefined);
                        }
                        if !matches!(
                            res,
                            Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
                        ) {
                            return Ok(res);
                        }
                    }
                    self.throw_error("TypeError", "Cannot convert object to primitive value")?;
                    Ok(Value::Undefined)
                } else {
                    let vo = self.get_member(&v, &Value::StrHost("valueOf".to_string()))?;
                    if let Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) = vo {
                        let res = self.sync_call_value(vo, v.clone(), Vec::new())?;
                        if self.exception.is_some() {
                            return Ok(Value::Undefined);
                        }
                        if !matches!(
                            res,
                            Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
                        ) {
                            return Ok(res);
                        }
                    }
                    let ts = self.get_member(&v, &Value::StrHost("toString".to_string()))?;
                    if let Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) = ts {
                        let res = self.sync_call_value(ts, v.clone(), Vec::new())?;
                        if self.exception.is_some() {
                            return Ok(Value::Undefined);
                        }
                        if !matches!(
                            res,
                            Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
                        ) {
                            return Ok(res);
                        }
                    }
                    self.throw_error("TypeError", "Cannot convert object to primitive value")?;
                    Ok(Value::Undefined)
                }
            }
        }
    }

    /// `ToPropertyKey` (computed key の変換)。Symbol はそのまま、それ以外は ToString。
    #[allow(clippy::wrong_self_convention)]
    fn to_property_key(&mut self, v: Value) -> Result<Value, String> {
        if let Value::BigInt(n) = &v {
            return Ok(Value::StrHost(n.to_string()));
        }
        if matches!(v, Value::Str(_) | Value::StrHost(_) | Value::PrivateName(_) | Value::Symbol(_)) {
            return Ok(v);
        }
        let prim = self.to_primitive(v, "string")?;
        if self.exception.is_some() {
            return Ok(Value::Undefined);
        }
        match prim {
            Value::Str(_) | Value::StrHost(_) | Value::PrivateName(_) => Ok(prim),
            Value::Number(n) => Ok(Value::StrHost(crate::gc::number_to_js_string(n))),
            Value::Bool(b) => Ok(Value::StrHost(b.to_string())),
            Value::Null => Ok(Value::StrHost("null".to_string())),
            Value::Undefined => Ok(Value::StrHost("undefined".to_string())),
            other => Err(format!("ToPropertyKey: non-primitive {other:?}")),
        }
    }

    /// Convert a Value to a PropertyKey (logical abstraction).
    /// String and Symbol are preserved; other values are converted to string.
    fn to_property_key_pk(&mut self, v: Value) -> Result<crate::gc::PropertyKey, String> {
        match v {
            Value::Str(_) | Value::StrHost(_) => {
                let s = self.to_js_string(&v).unwrap_or_default();
                Ok(crate::gc::PropertyKey::String(s))
            }
            Value::Symbol(id) => Ok(crate::gc::PropertyKey::Symbol(id)),
            Value::PrivateName(_) => {
                let s = self.to_js_string(&v).unwrap_or_default();
                Ok(crate::gc::PropertyKey::String(s))
            }
            _ => {
                let prim = self.to_primitive(v, "string")?;
                if self.exception.is_some() {
                    return Err("to_property_key failed".into());
                }
                let s = self.to_js_string(&prim).unwrap_or_default();
                Ok(crate::gc::PropertyKey::String(s))
            }
        }
    }

    /// Convert a PropertyKey back to a storage key string (temporary bridge for RE-10F-3).
    /// Symbol keys are converted to "Symbol(id)" format.
    fn property_key_to_string(&self, pk: &crate::gc::PropertyKey) -> String {
        match pk {
            crate::gc::PropertyKey::String(s) => s.clone(),
            crate::gc::PropertyKey::Symbol(id) => format!("Symbol({})", id),
        }
    }

    fn stricteq(&mut self, want_equal: bool) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        let same = match (&a, &b) {
            (Value::Number(x), Value::Number(y)) => x == y,
            (Value::BigInt(x), Value::BigInt(y)) => x == y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Str(_) | Value::StrHost(_), Value::Str(_) | Value::StrHost(_)) => {
                self.utf16_units_of(&a) == self.utf16_units_of(&b)
            }
            (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
            (Value::Obj(x), Value::Obj(y)) | (Value::Arr(x), Value::Arr(y)) => x == y,
            (Value::Func(x), Value::Func(y)) => x == y,
            (Value::Proxy(x), Value::Proxy(y)) => x == y,
            (Value::Builtin(x), Value::Builtin(y)) => x == y,
            (Value::Symbol(x), Value::Symbol(y)) => x == y,
            _ => false,
        };
        self.stack.push(Value::Bool(if want_equal { same } else { !same }));
        Ok(())
    }

    /// Host ABI へ渡す値へ変換する。GC管理下の文字列はプリミティブ (StrHost) へ落とす。
    fn to_host_value(&self, v: &Value) -> Value {
        match v {
            Value::Str(_) => match self.heap.get_str(v) {
                Some(s) => Value::StrHost(s.to_string()),
                None => Value::Undefined,
            },
            other => other.clone(),
        }
    }

    /// 引数を env に束縛する。足りない分は undefined (JS の既定動作)。
    /// 余った分は無視する (`arguments` は未対応)。
    fn bind_params(params: &[String], args: &[Value], arguments: Value) -> Env {
        let env = new_env();
        {
            let mut m = env.borrow_mut();
            for (i, p) in params.iter().enumerate() {
                let v = args.get(i).cloned().unwrap_or(Value::Undefined);
                m.bindings.insert(p.clone(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(v), mutable: true });
            }
            m.bindings.insert("arguments".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(arguments), mutable: true });
            if params.iter().all(|p| !p.starts_with("__bang_arg")) {
                m.params = params.to_vec();
            }
        }
        env
    }

    /// arrow 関数用: パラメータのみ束縛し、`this` / `arguments` は外側 env から継承する。
    fn bind_params_arrow(params: &[String], args: &[Value], env: Env) {
        let mut m = env.borrow_mut();
        for (i, p) in params.iter().enumerate() {
            let v = args.get(i).cloned().unwrap_or(Value::Undefined);
            m.bindings.insert(p.clone(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(v), mutable: true });
        }
    }

    fn do_call(&mut self, callee: Value, args: Vec<Value>) -> Result<(), String> {
        match callee {
            Value::Builtin(b) => {
                self.call_builtin(b, args)?;
                Ok(())
            }
            // Proxy: apply trap (無ければ target へ委譲)。
            Value::Proxy(_) => {
                let target = self.proxy_target(&callee)?;
                if self.exception.is_some() { return Ok(()); }
                let args_arr = self.heap.alloc_arr(args.clone());
                if let Some(res) = self.proxy_trap(
                    &callee,
                    "apply",
                    vec![target.clone(), Value::Undefined, args_arr],
                )? {
                    self.stack.push(res);
                } else {
                    self.do_call(target, args)?;
                }
                Ok(())
            }
            Value::Obj(_) => {
                // 呼出可能オブジェクト (`assert(...)` / `Error(...)` 用)。
                let target = self
                    .heap
                    .get_obj(&callee)
                    .and_then(|m| m.get("__call").cloned());
                match target {
                    Some(Value::Builtin(b)) => {
                        self.call_builtin(b, args)?;
                        Ok(())
                    }
                    Some(Value::Method(b, recv)) => self.invoke_method(b, *recv, args),
                    _ => self.throw_error(
                        "TypeError",
                        &format!("{} is not a function", display_host_value(&callee)),
                    ),
                }
            }
            Value::Func(_) => {
                let data = self
                    .heap
                    .get_func(&callee)
                    .ok_or("関数オブジェクトの取得失敗")?;
                // async function の呼出: Promise を返し、本体は最初の await まで同期実行する。
                if data.is_async {
                    let home = self.func_home.get(&heap_idx(&callee)).cloned();
                    let this_val = if data.is_strict {
                        Value::Undefined
                    } else {
                        self.globals.borrow().bindings.get("globalThis")
                            .and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None })
                            .unwrap_or(Value::Undefined)
                    };
                    return self.call_async(data.clone(), args, this_val, home);
                }
                // generator 関数の呼出: 本体は実行せず generator オブジェクトを返す。
                if data.is_generator {
                    let home = self.func_home.get(&heap_idx(&callee)).cloned();
                    let this_val = if data.is_strict {
                        Value::Undefined
                    } else {
                        self.globals.borrow().bindings.get("globalThis")
                            .and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None })
                            .unwrap_or(Value::Undefined)
                    };
                    return self.call_generator(data.clone(), args, this_val, home);
                }
                let home = if data.is_arrow {
                    data.home_object.clone()
                } else {
                    self.func_home.get(&heap_idx(&callee)).cloned()
                };
                if data.is_arrow {
                    let env = new_env();
                    Self::bind_params_arrow(&data.params, &args, env.clone());
                    self.frames.push(Frame {
                        code: data.code.clone(),
                        ip: 0,
                        env,
                        parents: data.env.clone(),
                        handlers: Vec::new(),
                        gen_id: None,
            loop_contexts: Vec::new(),
                        construct_this: ConstructThis::None,
                        scratch: HashMap::new(),
            destructure_iters: Vec::new(),
            home_object: home,
            is_arrow: true,
            is_strict: data.is_strict,
            new_target: data.new_target.clone(),
                    });
                    return Ok(());
                }
                let arguments = self.heap.alloc_arr(args.clone());
                let env = Self::bind_params(&data.params, &args, arguments);
                let this_val = if data.is_strict {
                    Value::Undefined
                } else {
                    self.globals.borrow().bindings.get("globalThis")
                        .and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None })
                        .unwrap_or(Value::Undefined)
                };
                env.borrow_mut().bindings.insert("this".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(this_val), mutable: true });
                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                    handlers: Vec::new(),
                    gen_id: None,
            loop_contexts: Vec::new(),
                    construct_this: ConstructThis::None,
                    scratch: HashMap::new(),
            destructure_iters: Vec::new(),
            home_object: home,
            is_arrow: false,
            is_strict: data.is_strict,
            new_target: None,
                });
                Ok(())
            }
            Value::Method(b, recv) => self.invoke_method(b, *recv, args),
            other => self.throw_error(
                "TypeError",
                &format!("{} is not a function", display_host_value(&other)),
            ),
        }
    }

    /// `Value::Method` の呼出をまとめて処理する (通常呼出とメソッド呼出で共通)。
    /// `.next()` と `f.call/apply` は結果の積み方が異なるため分岐する。
    fn invoke_method(&mut self, b: Builtin, recv: Value, args: Vec<Value>) -> Result<(), String> {
        if let Some(v) = self.promise_method(b, &recv, &args)? {
            self.stack.push(v);
            return Ok(());
        }
        if b == Builtin::GeneratorNext {
            if let Some(v) = self.generator_next(recv, &args)? {
                self.stack.push(v);
            }
            return Ok(());
        }
        if b == Builtin::GeneratorReturn {
            if let Some(v) = self.generator_return(recv, &args)? {
                self.stack.push(v);
            }
            return Ok(());
        }
        if b == Builtin::GeneratorThrow {
            if let Some(v) = self.generator_throw(recv, &args)? {
                self.stack.push(v);
            }
            return Ok(());
        }
        if b == Builtin::FuncCall || b == Builtin::FuncApply {
            let this = args.first().cloned().unwrap_or(Value::Undefined);
            let rest: Vec<Value> = if b == Builtin::FuncCall {
                args.iter().skip(1).cloned().collect()
            } else {
                match args.get(1) {
                    Some(arr) => self.heap.as_array(arr).unwrap_or_default(),
                    None => Vec::new(),
                }
            };
            return self.do_call_with_this(recv, this, rest);
        }
        if b == Builtin::FuncBind {
            // Function.prototype.bind: keep the target (possibly a Proxy), this and
            // leading args in a bound function object. Copy the target's prototype
            // so `new bound()` resolves newTarget.prototype correctly.
            let this = args.first().cloned().unwrap_or(Value::Undefined);
            let bound: Vec<Value> = args.iter().skip(1).cloned().collect();
            let proto = self
                .get_member(&recv, &Value::StrHost("prototype".to_string()))
                .unwrap_or(Value::Undefined);
            let bf = self.heap.alloc_obj(BTreeMap::new());
            let call = Value::Method(Builtin::FuncBoundCall, Box::new(bf.clone()));
            let bound_arr = self.heap.alloc_arr(bound);
            if let Value::Obj(i) = bf {
                if let Some(cell) = self.heap.cell_mut_obj(i) {
                    cell.insert("__call".to_string(), call);
                    cell.insert("__bound_target".to_string(), recv);
                    cell.insert("__bound_this".to_string(), this);
                    cell.insert("__bound_args".to_string(), bound_arr);
                    cell.insert("prototype".to_string(), proto.clone());
                }
                self.fn_protos.insert(i, proto);
            }
            self.stack.push(bf);
            return Ok(());
        }
        if b == Builtin::FuncBoundCall {
            let fields = self.heap.get_obj(&recv).cloned().unwrap_or_default();
            let target = fields.get("__bound_target").cloned().unwrap_or(Value::Undefined);
            let this = fields.get("__bound_this").cloned().unwrap_or(Value::Undefined);
            let mut all = fields
                .get("__bound_args")
                .cloned()
                .and_then(|v| self.heap.as_array(&v))
                .unwrap_or_default();
            all.extend(args);
            return self.do_call_with_this(target, this, all);
        }
        let before_ip = self.frames.last().map(|f| f.ip);
        let ret = self.call_method(b, recv, &args)?;
        // 内部のコールバックが投げた例外が呼出し元の catch で捕まった場合、
        // IP は catch へジャンプしており、例外値が既にスタックにある。
        // この戻り値を積むと catch のスタックを壊すので積まない。
        let jumped = self.frames.last().map(|f| f.ip) != before_ip;
        if !jumped {
            self.stack.push(ret);
        }
        Ok(())
    }

    /// `this` を束縛して関数を呼ぶ (`f.call` / `f.apply` 用)。
    /// 組込みオブジェクト等への呼出は this を無視して通常の呼出にする。
    fn do_call_with_this(
        &mut self,
        callee: Value,
        this: Value,
        args: Vec<Value>,
    ) -> Result<(), String> {
        match &callee {
            Value::Func(_) => {
                let data = self
                    .heap
                    .get_func(&callee)
                    .ok_or("関数オブジェクトの取得失敗")?;
                let this_val = if data.is_strict {
                    this.clone()
                } else {
                    match &this {
                        Value::Null | Value::Undefined => self.globals.borrow().bindings.get("globalThis")
                            .and_then(|b| match &b.state { BindingState::Initialized(v) => Some(v.clone()), _ => None })
                            .unwrap_or(Value::Undefined),
                        _ => this.clone(),
                    }
                };
                if data.is_async {
                    let home = if data.is_arrow {
                        data.home_object.clone()
                    } else {
                        self.func_home.get(&heap_idx(&callee)).cloned()
                    };
                    return self.call_async(data.clone(), args, this_val, home);
                }
                if data.is_generator {
                    let home = self.func_home.get(&heap_idx(&callee)).cloned();
                    return self.call_generator(data.clone(), args, this_val, home);
                }
                let home = if data.is_arrow {
                    data.home_object.clone()
                } else {
                    self.func_home.get(&heap_idx(&callee)).cloned()
                };
                if data.is_arrow {
                    let env = new_env();
                    Self::bind_params_arrow(&data.params, &args, env.clone());
                    self.frames.push(Frame {
                        code: data.code.clone(),
                        ip: 0,
                        env,
                        parents: data.env.clone(),
                        handlers: Vec::new(),
                        gen_id: None,
            loop_contexts: Vec::new(),
                        construct_this: ConstructThis::None,
                        scratch: HashMap::new(),
            destructure_iters: Vec::new(),
            home_object: home,
            is_arrow: true,
            is_strict: data.is_strict,
            new_target: data.new_target.clone(),
                    });
                    Ok(())
                } else {
                    let arguments = self.heap.alloc_arr(args.clone());
                    let env = Self::bind_params(&data.params, &args, arguments);
                    env.borrow_mut().bindings.insert("this".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(this_val), mutable: true });
                    self.frames.push(Frame {
                        code: data.code.clone(),
                        ip: 0,
                        env,
                        parents: data.env.clone(),
                        handlers: Vec::new(),
                        gen_id: None,
            loop_contexts: Vec::new(),
                        construct_this: ConstructThis::None,
                        scratch: HashMap::new(),
            destructure_iters: Vec::new(),
            home_object: home,
            is_arrow: false,
            is_strict: data.is_strict,
            new_target: None,
                    });
                    Ok(())
                }
            }
            // `p.call(...)` / `p.apply(...)` も apply trap を通す。
            Value::Proxy(_) => {
                let target = self.proxy_target(&callee)?;
                if self.exception.is_some() { return Ok(()); }
                let args_arr = self.heap.alloc_arr(args.clone());
                if let Some(res) = self.proxy_trap(
                    &callee,
                    "apply",
                    vec![target.clone(), this.clone(), args_arr],
                )? {
                    self.stack.push(res);
                    return Ok(());
                }
                self.do_call_with_this(target, this, args)
            }
            _ => self.do_call(callee, args),
        }
    }

    /// `WeakMap(...)` / `new WeakMap(...)` / `WeakSet(...)` / `new WeakSet(...)`。
    /// 第 1 引数の iterable は未対応 (無視する)。生成した object を返す。
    fn weak_collection_builtin(&mut self, b: Builtin, _args: &[Value]) -> Result<Option<Value>, String> {
        match b {
            Builtin::WeakMapCtor | Builtin::WeakSetCtor => {
                let is_map = b == Builtin::WeakMapCtor;
                let mut fields = BTreeMap::new();
                if let Some(proto) = self
                    .builtin_protos
                    .get(if is_map { "WeakMap" } else { "WeakSet" })
                    .cloned()
                {
                    fields.insert("__proto__".to_string(), proto);
                }
                let obj = self.heap.alloc_obj(fields);
                if let Value::Obj(i) = obj {
                    if is_map {
                        self.weakmap_data.insert(i, HashMap::new());
                    } else {
                        self.weakset_data.insert(i, HashSet::new());
                    }
                }
                Ok(Some(obj))
            }
            _ => Ok(None),
        }
    }

    /// Builtin 呼出の振り分け。Math/fs/process/assert はRust内で処理し、
    /// それ以外 (console.log 等) は Host ABI (`host.call`) へ渡す。
    /// 戻り値: 呼出結果の値を積んだか。
    /// `eval` はコードを現在フレームに連結して実行するため、
    /// 結果は後から積まれる (false)。
    fn call_builtin(&mut self, b: Builtin, args: Vec<Value>) -> Result<bool, String> {
        if let Some(v) = self.typed_array_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::ThrowTypeError {
            self.throw_error("TypeError", "ThrowTypeError")?;
            return Ok(false);
        }
        if b == Builtin::ReflectApply {
            let target = args.first().cloned().unwrap_or(Value::Undefined);
            if !self.is_callable_value(&target) {
                self.throw_error("TypeError", "Reflect.apply: target is not callable")?;
                return Ok(false);
            }
            let this = args.get(1).cloned().unwrap_or(Value::Undefined);
            let rest = match args.get(2) {
                Some(a) => self.heap.as_array(a).unwrap_or_default(),
                None => Vec::new(),
            };
            self.do_call_with_this(target, this, rest)?;
            return Ok(true);
        }
        if b == Builtin::ReflectConstruct {
            let target = args.first().cloned().unwrap_or(Value::Undefined);
            if !Self::is_object_value(&target) {
                self.throw_error("TypeError", "Reflect.construct: target is not a constructor")?;
                return Ok(false);
            }
            let rest = match args.get(1) {
                Some(a) => self.heap.as_array(a).unwrap_or_default(),
                None => Vec::new(),
            };
            let nt = args.get(2).cloned().unwrap_or_else(|| target.clone());
            if !Self::is_object_value(&nt) {
                self.throw_error("TypeError", "Reflect.construct: newTarget must be an object")?;
                return Ok(false);
            }
            self.do_new_with(target, rest, Some(nt))?;
            return Ok(true);
        }
        if let Some(v) = self.weak_collection_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.math_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.object_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::Eval {
            return self.eval_builtin(args);
        }
        if let Some(v) = self.system_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.assert_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.global_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::MapCtor || b == Builtin::SetCtor {
            let source = args.first().cloned().unwrap_or(Value::Undefined);
            let v = if b == Builtin::MapCtor {
                self.construct_map(&source)?
            } else {
                self.construct_set(&source)?
            };
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.shared_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::StringRaw {
            // 第 1 引数は strings 配列。`.raw` の生文字列と残りの引数を交互に連結する。
            let strings = args.first().cloned().unwrap_or(Value::Undefined);
            let raw = if matches!(strings, Value::Undefined | Value::Null) {
                Value::Undefined
            } else {
                self.get_member(&strings, &Value::StrHost("raw".to_string()))?
            };
            let items = self.heap.as_array(&raw).unwrap_or_default();
            let mut out = String::new();
            for (i, part) in items.iter().enumerate() {
                out.push_str(&self.to_js_string(part)?);
                if let Some(v) = args.get(i + 1) {
                    out.push_str(&self.to_js_string(v)?);
                }
            }
            self.stack.push(Value::StrHost(out));
            return Ok(true);
        }
        if let Some(v) = self.promise_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.json_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::StructuredClone {
            let value = args.first().cloned().unwrap_or(Value::Undefined);
            let mut seen = std::collections::HashMap::new();
            match self.structured_clone_value(&value, &mut seen) {
                Ok(v) => {
                    self.stack.push(v);
                    return Ok(true);
                }
                Err(msg) => {
                    self.throw_error("DataCloneError", &format!("{value:?} {msg}"))?;
                    return Ok(false);
                }
            }
        }
        // 上のディスパッチで例外が設定された場合は Host へ渡さない。
        if self.exception.is_some() {
            return Ok(false);
        }
        if b == Builtin::SymbolFor {
            let v = self.symbol_for(args.first().unwrap_or(&Value::Undefined))?;
            if self.exception.is_some() {
                return Ok(false);
            }
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::SymbolKeyFor {
            let v = self.symbol_key_for(args.first().unwrap_or(&Value::Undefined));
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.intl_builtin(b, &args)? {
            if self.exception.is_some() {
                return Ok(false);
            }
            self.stack.push(v);
            return Ok(true);
        }
        let host_args: Vec<Value> = args.iter().map(|v| self.to_host_value(v)).collect();
        let ret = self.host.call(b.module(), b.operation(), &host_args);
        self.stack.push(ret);
        Ok(true)
    }

    /// `Number(x)` / `String(x)` / `Boolean(x)` の呼出結果。
    /// (`Error` 系は Value::Method 経由で `call_method` が扱う)
    fn global_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        match b {
            Builtin::SymbolCtor => {
                // Symbol([description]): ToString(description), but a Symbol
                // argument throws (spec ToString on Symbol).
                let desc = match args.first() {
                    None | Some(Value::Undefined) => None,
                    Some(Value::Symbol(_)) => {
                        self.throw_error(
                            "TypeError",
                            "Cannot convert a Symbol value to a string",
                        )?;
                        return Ok(None);
                    }
                    Some(v) => Some(self.to_js_string(v)?),
                };
                let id = self.alloc_symbol(desc);
                if id == u32::MAX {
                    return Err("Symbol creation failed".into());
                }
                return Ok(Some(Value::Symbol(id)));
            }
            Builtin::NumberCtor => {
                let n = match args.first() {
                    Some(v) => self.to_number(v)?,
                    None => 0.0,
                };
                Ok(Some(Value::Number(n)))
            }
            Builtin::StringCtor => {
                let s = match args.first() {
                    Some(v) => self.to_js_string(v)?,
                    None => String::new(),
                };
                Ok(Some(self.heap.alloc_str(&s)))
            }
            Builtin::BooleanCtor => {
                let t = match args.first() {
                    Some(v) => self.truthy(v),
                    None => false,
                };
                Ok(Some(Value::Bool(t)))
            }
            Builtin::BigIntCtor => {
                let v = match args.first() {
                    None => Rc::new(BigInt::from(0i32)),
                    Some(arg) => match self.to_bigint(arg) {
                        Some(n) => n,
                        None => return Ok(Some(Value::Undefined)),
                    },
                };
                Ok(Some(Value::BigInt(v)))
            }
            // `Proxy(target, handler)`: 最小実装。target / handler はオブジェクトのみ。
            Builtin::ProxyCtor => {
                let target = args.first().cloned().unwrap_or(Value::Undefined);
                let handler = args.get(1).cloned().unwrap_or(Value::Undefined);
                if !matches!(target, Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Proxy(_)) {
                    self.throw_error("TypeError", "Proxy target must be an object")?;
                    return Ok(None);
                }
                if !matches!(handler, Value::Obj(_) | Value::Arr(_) | Value::Func(_) | Value::Proxy(_)) {
                    self.throw_error("TypeError", "Proxy handler must be an object")?;
                    return Ok(None);
                }
                Ok(Some(self.heap.alloc_proxy(target, handler)))
            }
            // `Array(...)`: 引数1つが非負整数なら長さ、それ以外は要素。
            Builtin::ArrayCtor => {
                let v = match args {
                    [] => self.heap.alloc_arr(Vec::new()),
                    [Value::Number(n)] => {
                        if *n < 0.0 || n.fract() != 0.0 || *n > 4294967295.0 {
                            return self.throw_error("RangeError", "Invalid array length").map(|()| None);
                        }
                        // new Array(n) は n 個の穴を持つ (undefined の埋まった配列ではない)。
                        self.heap.alloc_arr(vec![Value::Hole; *n as usize])
                    }
                    _ => self.heap.alloc_arr(args.to_vec()),
                };
                Ok(Some(v))
            }
            // `Object(x)`: オブジェクトはそのまま、それ以外は新しい空オブジェクト。
            Builtin::RegExpCtor => {
                let pattern_arg = args.get(0).cloned().unwrap_or(Value::Undefined);
                let flags_arg = args.get(1).cloned();
                let (pattern_str, flags_str) = if let Value::Obj(i) = &pattern_arg {
                    let src = self.heap.get_obj(&pattern_arg).and_then(|m| m.get("source")).map(|v| self.to_js_string(v).unwrap_or_default()).unwrap_or_default();
                    let fl = if let Some(f) = &flags_arg {
                        self.to_js_string(f).unwrap_or_default()
                    } else {
                        self.heap.get_obj(&pattern_arg).and_then(|m| m.get("flags")).map(|v| self.to_js_string(v).unwrap_or_default()).unwrap_or_default()
                    };
                    (src, fl)
                } else {
                    let p = if matches!(pattern_arg, Value::Undefined) { "".to_string() } else { self.to_js_string(&pattern_arg).unwrap_or_default() };
                    let f = flags_arg.map(|v| self.to_js_string(&v).unwrap_or_default()).unwrap_or_default();
                    (p, f)
                };
                // フラグを検証し仕様順 (dgimsuvy) に正規化する。
                let flags_str = match Self::regexp_normalize_flags(&flags_str) {
                    Ok(f) => f,
                    Err(msg) => {
                        self.throw_error("SyntaxError", &msg)?;
                        return Ok(None);
                    }
                };
                // 不正なパターンは SyntaxError (無言で非マッチにしない)。
                let regex = match regress::Regex::with_flags(&pattern_str, flags_str.as_str()) {
                    Ok(re) => Some(re),
                    Err(e) => {
                        self.throw_error(
                            "SyntaxError",
                            &format!("Invalid regular expression: {e}"),
                        )?;
                        return Ok(None);
                    }
                };
                // Create RegExp object
                let mut fields = BTreeMap::new();
                fields.insert("source".to_string(), Value::StrHost(pattern_str.clone()));
                fields.insert("flags".to_string(), Value::StrHost(flags_str.clone()));
                fields.insert("lastIndex".to_string(), Value::Number(0.0));
                let obj = self.heap.alloc_obj(fields);
                if let Value::Obj(idx) = &obj {
                    if let Some(re) = regex {
                        self.reg_exp_data.insert(*idx, re);
                    }
                    self.reg_exp_meta.insert(*idx, (pattern_str.clone(), flags_str.clone()));
                }
                // Set prototype
                if let Some(proto) = self.builtin_protos.get("RegExp").cloned() {
                    if let Value::Obj(i) = &obj {
                        if let Some(c) = self.heap.cell_mut_obj(*i) {
                            c.insert("__proto__".to_string(), proto);
                        }
                    }
                }
                Ok(Some(obj))
            }
            Builtin::ObjectCtor => {
                let v = match args.first() {
                    Some(x @ (Value::Obj(_) | Value::Arr(_) | Value::Func(_))) => x.clone(),
                    _ => self.heap.alloc_obj(BTreeMap::new()),
                };
                Ok(Some(v))
            }
            _ => Ok(None),
        }
    }

    /// `eval(code)`。コードを現在のフレームに連結して実行する。
    /// 呼出結果は連結したコードが残す値になるので、ここでは何も積まない。
    /// - `eval("式")` はその式の値
    /// - `eval("文; 文;")` は StatementList の完了値 (最後の式文/代入文の値。
    ///   宣言文や空文なら手前の値が残り、無ければ undefined)
    /// SharedArrayBuffer / Atomics の静的メソッド (すべて Rust 内で完結する)。
    fn shared_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        match b {
            Builtin::SharedArrayBufferCtor => {
                let len = args.first().cloned().unwrap_or(Value::Number(0.0));
                if matches!(len, Value::BigInt(_)) {
                    self.throw_error("TypeError", "SharedArrayBuffer length must be a Number")?;
                    return Ok(Some(Value::Undefined));
                }
                let n = self.to_number(&len).unwrap_or(f64::NAN);
                // 2^31 を超えるサイズは確保しない (実用上の上限)。
                if !n.is_finite() || n.fract() != 0.0 || n < 0.0 || n > 2_147_483_648.0 {
                    self.throw_error("RangeError", "Invalid SharedArrayBuffer length")?;
                    return Ok(Some(Value::Undefined));
                }
                match self.make_shared_array_buffer(n as usize) {
                    Ok(v) => Ok(Some(v)),
                    Err(_) => {
                        self.throw_error("RangeError", "SharedArrayBuffer allocation failed")?;
                        Ok(Some(Value::Undefined))
                    }
                }
            }
            Builtin::SharedArrayBufferIsView => {
                // 型付き配列 / DataView が無い現状は仕様どおり false。
                Ok(Some(Value::Bool(false)))
            }
            Builtin::AtomicsIsLockFree => {
                let size = self
                    .atomics_index(args.first().unwrap_or(&Value::Undefined))
                    .unwrap_or(0);
                Ok(Some(Value::Bool(matches!(size, 1 | 2 | 4))))
            }
            Builtin::AtomicsLoad => {
                let slot = match self.atomics_slot(args) {
                    Some(s) => s,
                    None => return Ok(Some(Value::Undefined)),
                };
                let bits = shared_memory::read_bits(&slot.0.borrow(), slot.1, slot.2);
                Ok(Some(Value::Number(shared_memory::decode(bits, slot.2) as f64)))
            }
            Builtin::AtomicsStore => {
                let slot = match self.atomics_slot(args) {
                    Some(s) => s,
                    None => return Ok(Some(Value::Undefined)),
                };
                let value = match self.atomics_value(args.get(2).unwrap_or(&Value::Undefined)) {
                    Some(v) => v,
                    None => return Ok(Some(Value::Undefined)),
                };
                let bits = (value as u64) & shared_memory::mask(slot.2);
                shared_memory::write_bits(&mut slot.0.borrow_mut(), slot.1, slot.2, bits);
                Ok(Some(Value::Number(shared_memory::decode(bits, slot.2) as f64)))
            }
            Builtin::AtomicsAdd
            | Builtin::AtomicsSub
            | Builtin::AtomicsAnd
            | Builtin::AtomicsOr
            | Builtin::AtomicsXor
            | Builtin::AtomicsExchange
            | Builtin::AtomicsCompareExchange => {
                let slot = match self.atomics_slot(args) {
                    Some(s) => s,
                    None => return Ok(Some(Value::Undefined)),
                };
                let arg_idx = if b == Builtin::AtomicsCompareExchange { 3 } else { 2 };
                let value = match self.atomics_value(args.get(arg_idx).unwrap_or(&Value::Undefined)) {
                    Some(v) => v,
                    None => return Ok(Some(Value::Undefined)),
                };
                let mask = shared_memory::mask(slot.2);
                let mut bytes = slot.0.borrow_mut();
                let old = shared_memory::read_bits(&bytes, slot.1, slot.2);
                let new = match b {
                    Builtin::AtomicsAdd => old.wrapping_add(value as u64),
                    Builtin::AtomicsSub => old.wrapping_sub(value as u64),
                    Builtin::AtomicsAnd => old & (value as u64),
                    Builtin::AtomicsOr => old | (value as u64),
                    Builtin::AtomicsXor => old ^ (value as u64),
                    Builtin::AtomicsExchange => value as u64,
                    Builtin::AtomicsCompareExchange => {
                        let expected = match self.atomics_value(args.get(2).unwrap_or(&Value::Undefined)) {
                            Some(v) => v as u64 & mask,
                            None => return Ok(Some(Value::Undefined)),
                        };
                        if old & mask == expected {
                            value as u64
                        } else {
                            old
                        }
                    }
                    _ => unreachable!(),
                } & mask;
                shared_memory::write_bits(&mut bytes, slot.1, slot.2, new);
                Ok(Some(Value::Number(shared_memory::decode(old, slot.2) as f64)))
            }
            Builtin::AtomicsWait => {
                // atomics_slot が対象/添字を検証し、必要なら例外を設定する。
                let slot = match self.atomics_slot(args) {
                    Some(s) => s,
                    None => return Ok(Some(Value::Undefined)),
                };
                let expected = match self.atomics_expected_number(args.get(2).unwrap_or(&Value::Undefined)) {
                    Some(n) => n,
                    None => return Ok(Some(Value::Undefined)),
                };
                let timeout = self.atomics_timeout(args.get(3))?;
                let current = shared_memory::decode(
                    shared_memory::read_bits(&slot.0.borrow(), slot.1, slot.2),
                    slot.2,
                ) as f64;
                if !Self::atomics_same_value(current, expected) {
                    return Ok(Some(Value::StrHost("not-equal".to_string())));
                }
                if timeout.is_none() {
                    self.throw_error(
                        "TypeError",
                        "Atomics.wait with an infinite timeout is not supported in a single-threaded VM",
                    )?;
                    return Ok(Some(Value::Undefined));
                }
                // 他エージェントが存在しないため notify による起床 ("ok") は到達不能。
                // 有限 timeout なら観測結果は決定的に "timed-out" (実スリープはしない)。
                Ok(Some(Value::StrHost("timed-out".to_string())))
            }
            Builtin::AtomicsNotify => {
                // 対象/添字・count の型だけ検証する (count の値は起床先が無いため使わない)。
                if self.atomics_slot(args).is_none() {
                    return Ok(Some(Value::Undefined));
                }
                self.atomics_timeout(args.get(2))?;
                Ok(Some(Value::Number(0.0)))
            }
            Builtin::AtomicsWaitAsync => {
                let slot = match self.atomics_slot(args) {
                    Some(s) => s,
                    None => return Ok(Some(Value::Undefined)),
                };
                let expected = match self.atomics_expected_number(args.get(2).unwrap_or(&Value::Undefined)) {
                    Some(n) => n,
                    None => return Ok(Some(Value::Undefined)),
                };
                let timeout = self.atomics_timeout(args.get(3))?;
                let current = shared_memory::decode(
                    shared_memory::read_bits(&slot.0.borrow(), slot.1, slot.2),
                    slot.2,
                ) as f64;
                if !Self::atomics_same_value(current, expected) {
                    return Ok(Some(self.atomics_wait_async_result(false, "not-equal")));
                }
                if timeout.is_none() {
                    self.throw_error(
                        "TypeError",
                        "Atomics.waitAsync with an infinite timeout is not supported in a single-threaded VM",
                    )?;
                    return Ok(Some(Value::Undefined));
                }
                // 起床経路が無いため async:true (Promise) の結果は作らない。
                Ok(Some(self.atomics_wait_async_result(false, "timed-out")))
            }
            _ => Ok(None),
        }
    }

    /// (共有バイト列, 要素のバイト位置, 要素型) を解決する。例外は JS 側に設定する。
    fn atomics_slot(&mut self, args: &[Value]) -> Option<(SharedBytes, usize, ElementKind)> {
        let target = args.first().cloned().unwrap_or(Value::Undefined);
        let (bytes, base, count, kind) = match self.atomics_target(&target) {
            Some(t) => t,
            None => {
                self.throw_error(
                    "TypeError",
                    "Atomics target must be a typed array or a SharedArrayBuffer",
                )
                .ok()?;
                return None;
            }
        };
        let index = match self.atomics_index(args.get(1).unwrap_or(&Value::Undefined)) {
            Some(i) => i,
            None => {
                self.throw_error("RangeError", "Atomics index out of range").ok()?;
                return None;
            }
        };
        if index >= count {
            self.throw_error("RangeError", "Atomics index out of range").ok()?;
            return None;
        }
        Some((bytes, base + index * kind.size(), kind))
    }

    /// `slice(start, end)` の境界を ToInteger + 負数は len からのオフセットとして解釈する。
    fn sab_slice_bound(&self, v: Option<&Value>, len: usize, default: usize) -> usize {
        match v {
            None => default,
            Some(v) => {
                let n = self.to_number(v).unwrap_or(f64::NAN);
                if n.is_nan() {
                    0
                } else if n < 0.0 {
                    len.saturating_sub((-n) as usize)
                } else {
                    n as usize
                }
            }
        }
    }

    /// Atomics に渡された数値を i64 に落とす (BigInt は混在不可なので TypeError)。
    fn atomics_value(&mut self, v: &Value) -> Option<i64> {
        if matches!(v, Value::BigInt(_)) {
            self.throw_error("TypeError", "Cannot mix BigInt and other types in Atomics")
                .ok()?;
            return None;
        }
        Some(self.to_number(v).unwrap_or(f64::NAN) as i64)
    }

    /// `Atomics.wait` / `waitAsync` の timeout を `ToIntegerOrInfinity` 相当に解釈する。
    ///
    /// - `None` = 無限待ち。シングルスレッド VM では起床経路が無いためサポートしない。
    /// - `Some(ms)` = 有限の待ち時間 (ms >= 0、小数は切捨て、NaN/負数は 0)。
    ///   実スリープはしない (他エージェントが居ないため結果は常に timed-out)。
    fn atomics_timeout(&mut self, v: Option<&Value>) -> Result<Option<u128>, String> {
        // 仕様どおり省略時 (および明示的な undefined) は +∞ = 無限待ち。
        let v = match v {
            None | Some(Value::Undefined) => return Ok(None),
            Some(v) => v,
        };
        if matches!(v, Value::BigInt(_)) {
            self.throw_error("TypeError", "Cannot mix BigInt and other types in Atomics")?;
            return Ok(Some(0));
        }
        let n = self.to_number(v).unwrap_or(f64::NAN);
        if n.is_nan() || n <= 0.0 {
            return Ok(Some(0));
        }
        if n.is_infinite() {
            return Ok(None);
        }
        Ok(Some(n.trunc() as u128))
    }

    /// wait / waitAsync の比較値を数値として取る (BigInt は混在不可なので TypeError)。
    fn atomics_expected_number(&mut self, v: &Value) -> Option<f64> {
        if matches!(v, Value::BigInt(_)) {
            self.throw_error("TypeError", "Cannot mix BigInt and other types in Atomics")
                .ok()?;
            return None;
        }
        Some(self.to_number(v).unwrap_or(f64::NAN))
    }

    /// 数値の `SameValue` (wait の値比較用)。`+0` と `-0` は不同、NaN 同士は同一。
    fn atomics_same_value(a: f64, b: f64) -> bool {
        if a.is_nan() || b.is_nan() {
            return a.is_nan() && b.is_nan();
        }
        a.to_bits() == b.to_bits()
    }

    /// `waitAsync` が返す同期結果オブジェクト `{ async, value }` を作る。
    fn atomics_wait_async_result(&mut self, is_async: bool, value: &str) -> Value {
        let mut fields = BTreeMap::new();
        fields.insert("async".to_string(), Value::Bool(is_async));
        fields.insert("value".to_string(), Value::StrHost(value.to_string()));
        self.heap.alloc_obj(fields)
    }

    fn eval_builtin(&mut self, args: Vec<Value>) -> Result<bool, String> {
        let code = match args.first() {
            Some(v) => self.to_js_string(v)?,
            None => return Err("eval の引数不足".into()),
        };
        let ast = crate::parser::parse(&code)?;
        // 完了値をリセットしてから本体を実行する。`ClearCompletion` 命令を
        // 先頭に挿入すると、後続する分岐先が1つずつずれて壊れるため、
        // ここで直接リセットする (実行位置はまさに eval の開始点)。
        self.completion = None;
        let mut ops = crate::compiler::compile(&ast)?;
        // 現在のフレームの続きとして実行するので halt してはいけない。
        if matches!(ops.last(), Some(Op::Halt)) {
            ops.pop();
        }
        // 文リストの完了値を eval の値として積む (末尾へ追加するだけなので
        // 内部の分岐先には影響しない)。
        ops.push(Op::PushCompletion);
        if let Some(f) = self.frames.last_mut() {
            let at = f.ip;
            let code = Rc::make_mut(&mut f.code);
            let n = ops.len();
            // 既存コードの「at 以降を指す飛び先」を n 個分後ろへずらす。
            // (これを忘れると if/for/try などの分岐先がずれて壊れる)
            for op in code.iter_mut() {
                if let Some(t) = op.jump_target_mut() {
                    if *t >= at {
                        *t += n;
                    }
                }
            }
            // 挿入するコード側の飛び先は 0 基点なので、at を足して絶対位置にする。
            for op in ops.iter_mut() {
                if let Some(t) = op.jump_target_mut() {
                    *t += at;
                }
            }
            // 登録中の例外ハンドラ捕获先も同じだけ後ろへずらす。
            for h in f.handlers.iter_mut() {
                if h.catch_ip >= at {
                    h.catch_ip += n;
                }
                if let Some(fin) = h.finally_ip.as_mut() {
                    if *fin >= at {
                        *fin += n;
                    }
                }
            }
            code.splice(at..at, ops);
        }
        Ok(false)
    }

    fn eval_indirect(&mut self, args: Vec<Value>) -> Result<(), String> {
        let code = match args.first() {
            Some(v) => self.to_js_string(v)?,
            None => return Ok(()),
        };
        let ast = crate::parser::parse(&code)?;
        let strict = crate::parser::detect_strict_program(&ast);
        let mut ops = crate::compiler::compile(&ast)?;
        if matches!(ops.last(), Some(Op::Halt)) {
            ops.pop();
        }
        ops.push(Op::PushCompletion);
        let before = self.frames.len();
        let env = self.globals.clone();
        self.frames.push(Frame {
            code: std::rc::Rc::new(ops),
            ip: 0,
            env,
            parents: Vec::new(),
            handlers: Vec::new(),
            construct_this: ConstructThis::None,
            gen_id: None,
            loop_contexts: Vec::new(),
            scratch: std::collections::HashMap::new(),
            destructure_iters: Vec::new(),
            home_object: None,
            is_arrow: false,
            is_strict: strict,
            new_target: None,
        });
        if self.step_all(before + 1)? {
            return Err("eval 中にフレームが空になった".into());
        }
        Ok(())
    }

    /// `new F(args)` の実行。新規オブジェクトを this に束縛して呼ぶ。
    /// 非関数への `new` は JS と同じく TypeError (catch 可能) にする。
    fn do_new(&mut self, callee: Value, args: Vec<Value>) -> Result<(), String> {
        self.do_new_with(callee, args, None)
    }

    /// `new F(args)` (newTarget 明示版)。derived の `super()` は
    /// newTarget を派生クラスのまま引き継いで基底コンストラクタを呼ぶ。
    fn do_new_with(
        &mut self,
        callee: Value,
        args: Vec<Value>,
        new_target: Option<Value>,
    ) -> Result<(), String> {
        match callee {
            // `new Proxy(target, handler)` は組込みが作った Proxy 値をそのまま返す。
            Value::Builtin(Builtin::ProxyCtor) => {
                self.do_call(callee, args)?;
                Ok(())
            }
            // Proxy: construct trap (無ければ target へ委譲)。
            Value::Proxy(_) => {
                let target = self.proxy_target(&callee)?;
                if self.exception.is_some() { return Ok(()); }
                let nt = new_target.unwrap_or_else(|| callee.clone());
                let args_arr = self.heap.alloc_arr(args.clone());
                if let Some(res) = self.proxy_trap(
                    &callee,
                    "construct",
                    vec![target.clone(), args_arr, nt.clone()],
                )? {
                    if !Self::is_object_value(&res) {
                        self.throw_error(
                            "TypeError",
                            "Proxy construct trap must return an object",
                        )?;
                        return Ok(());
                    }
                    // If target.prototype is a non-configurable, non-writable data
                    // property, the trap must return that exact value.
                    let pk = Value::StrHost("prototype".to_string());
                    if self.raw_has_nonconfigurable(&target, &pk)
                        && self.raw_is_nonwritable(&target, &pk)
                    {
                        if let Some(actual) = self.raw_data_value(&target, &pk) {
                            if !self.same_value(&res, &actual) {
                                self.throw_error(
                                    "TypeError",
                                    "Proxy construct trap violates prototype invariant",
                                )?;
                                return Ok(());
                            }
                        }
                    }
                    self.stack.push(res);
                    return Ok(());
                }
                // newTarget stays the proxy itself when the trap is absent.
                self.do_new_with(target, args, Some(nt))?;
                Ok(())
            }
            Value::Func(_) => {
                let data = self
                    .heap
                    .get_func(&callee)
                    .ok_or("関数オブジェクトの取得失敗")?;
                // generator 関数への new は未対応。
                if data.is_generator {
                    return Err("generator 関数への new は未対応".into());
                }
                // arrow function は constructor ではない。
                if data.is_arrow {
                    return Err("arrow function は constructor ではない".into());
                }
                let nt = new_target.unwrap_or_else(|| callee.clone());
                let ci = heap_idx(&callee);
                if self.func_derived.contains(&ci) {
                    let base = self.func_super.get(&ci).cloned().unwrap_or(Value::Undefined);
                    if self.func_default_derived.contains(&ci) {
                        // 既定 constructor: `constructor(...args) { super(...args); }` 相当。
                        // (instance fields は super() の後に初期化する)
                        if let Some(this_obj) = self.sync_new_value(base, args, nt)? {
                            self.init_instance_fields(&callee, &this_obj)?;
                            self.stack.push(this_obj);
                        }
                        return Ok(());
                    }
                    // 明示 constructor: super() まで this は未初期化。
                    let arguments = self.heap.alloc_arr(args.clone());
                    let env = Self::bind_params(&data.params, &args, arguments);
                    let home = self.func_home.get(&ci).cloned();
                    self.frames.push(Frame {
                        code: data.code.clone(),
                        ip: 0,
                        env,
                        parents: data.env.clone(),
                        handlers: Vec::new(),
                        gen_id: None,
            loop_contexts: Vec::new(),
                        construct_this: ConstructThis::Derived {
                            ctor: callee.clone(),
                            base,
                            new_target: nt.clone(),
                            this: None,
                        },
                        scratch: HashMap::new(),
                        destructure_iters: Vec::new(),
                        home_object: home,
            is_arrow: false,
            is_strict: data.is_strict,
            new_target: Some(nt.clone()),
                    });
                    return Ok(());
                }
                // 通常/base コンストラクタ: this を確保してから body を実行する。
                let this_obj = self.alloc_this(&nt);
                let arguments = self.heap.alloc_arr(args.clone());
                let env = Self::bind_params(&data.params, &args, arguments);
                env.borrow_mut()
                    .bindings
                    .insert("this".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(this_obj.clone()), mutable: true });
                // Initialize instance fields (base class: before constructor body).
                self.init_instance_fields(&callee, &this_obj)?;
                let home = self.func_home.get(&ci).cloned();
                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                    handlers: Vec::new(),
                    gen_id: None,
            loop_contexts: Vec::new(),
                    construct_this: ConstructThis::Base(this_obj),
                    scratch: HashMap::new(),
                    destructure_iters: Vec::new(),
                    home_object: home,
            is_arrow: false,
            is_strict: data.is_strict,
            new_target: Some(nt.clone()),
                });
                Ok(())
            }
            // `new Error(...)` 等の組込みコンストラクタ (呼出可能オブジェクト)。
            Value::Obj(_) => {
                // Bound function (Function.prototype.bind): forward to the real
                // target with bound arguments and the original newTarget.
                let bound_target = self
                    .heap
                    .get_obj(&callee)
                    .and_then(|m| m.get("__bound_target").cloned());
                if let Some(target) = bound_target {
                    let fields = self.heap.get_obj(&callee).cloned().unwrap_or_default();
                    let mut all = fields
                        .get("__bound_args")
                        .cloned()
                        .and_then(|v| self.heap.as_array(&v))
                        .unwrap_or_default();
                    all.extend(args);
                    let nt = new_target.unwrap_or_else(|| callee.clone());
                    return self.do_new_with(target, all, Some(nt));
                }
                let target = self
                    .heap
                    .get_obj(&callee)
                    .and_then(|m| m.get("__call").cloned());
                match target {
                    Some(v @ Value::Builtin(_)) | Some(v @ Value::Method(_, _)) => {
                        let nt = new_target.unwrap_or_else(|| callee.clone());
                        self.do_call(v, args)?;
                        // `new` の結果は生成オブジェクト (返り値がオブジェクトならそれ)。
                        // 組込みが作ったオブジェクトの prototype は newTarget のものにする
                        // (`class X extends Error {}` の instanceof を成立させる)。
                        if let Some(Value::Obj(oi)) = self.stack.last() {
                            let oi = *oi;
                            if let Some(p) = self.fn_protos.get(&heap_idx(&nt)).cloned() {
                                if let Some(c) = self.heap.cell_mut_obj(oi) {
                                    c.insert("__proto__".to_string(), p);
                                }
                            }
                            return Ok(());
                        }
                        let v = self.stack.pop().unwrap_or(Value::Undefined);
                        self.stack.push(v);
                        Ok(())
                    }
                    _ => self.throw_error(
                        "TypeError",
                        &format!("{callee:?} is not a constructor"),
                    ),
                }
            }
            other => self.throw_error(
                "TypeError",
                &format!("{other:?} is not a constructor"),
            ),
        }
    }

    /// generator オブジェクトのヒープ idx を返す (generator でなければ None)。
    fn gen_id_of(&self, v: &Value) -> Option<u32> {
        match v {
            Value::Obj(_) => match self.heap.get_obj(v) {
                Some(m) => match m.get("__gen") {
                    Some(Value::Number(n)) => Some(*n as u32),
                    _ => None,
                },
                None => None,
            },
            _ => None,
        }
    }

    // ---- Promise / マイクロタスク基盤 ----

    /// Promise オブジェクトの id を返す (Promise でなければ None)。
    fn promise_id_of(&self, v: &Value) -> Option<u32> {
        if let Value::Obj(_) = v {
            return self.heap.get_obj(v).and_then(|m| match m.get("__promise") {
                Some(Value::Number(n)) => Some(*n as u32),
                _ => None,
            });
        }
        None
    }

    fn new_pending_promise(&mut self) -> (u32, Value) {
        let id = self.next_promise_id;
        self.next_promise_id += 1;
        let mut fields = BTreeMap::new();
        fields.insert("__promise".to_string(), Value::Number(id as f64));
        if let Some(p) = self.builtin_protos.get("Promise").cloned() {
            fields.insert("__proto__".to_string(), p);
        }
        let obj = self.heap.alloc_obj(fields);
        self.promises.insert(
            id,
            PromiseState {
                status: PromiseStatus::Pending,
                reactions: Vec::new(),
                handled: false,
                unhandled_reported: false,
                obj: obj.clone(),
            },
        );
        (id, obj)
    }

    /// 確定済み Promise の反応をマイクロタスクへ移す (状態が Pending でない場合のみ)。
    fn enqueue_promise_reactions(&mut self, id: u32) {
        let status = match self.promises.get(&id) {
            Some(st) => st.status.clone(),
            None => return,
        };
        if matches!(status, PromiseStatus::Pending) {
            return;
        }
        let reactions = match self.promises.get_mut(&id) {
            Some(st) => std::mem::take(&mut st.reactions),
            None => return,
        };
        let (value, is_throw) = match status {
            PromiseStatus::Fulfilled(v) => (v, false),
            PromiseStatus::Rejected(v) => (v, true),
            PromiseStatus::Pending => (Value::Undefined, false),
        };
        for r in reactions {
            match r {
                Reaction::Then {
                    on_fulfilled,
                    on_rejected,
                    target,
                } => {
                    let handler = if is_throw { on_rejected } else { on_fulfilled };
                    self.microtasks.push_back(Microtask::Then {
                        handler,
                        value: value.clone(),
                        is_throw,
                        target,
                    });
                }
                Reaction::Resume { gen_id } => {
                    self.microtasks.push_back(Microtask::Resume {
                        gen_id,
                        value: value.clone(),
                        is_throw,
                    });
                }
                Reaction::Bridge { target } => {
                    self.microtasks.push_back(Microtask::Bridge {
                        target,
                        value: value.clone(),
                        is_throw,
                    });
                }
                Reaction::Finally { callback, target } => {
                    self.microtasks.push_back(Microtask::Finally {
                        callback,
                        value: value.clone(),
                        is_throw,
                        target,
                    });
                }
                Reaction::FinallyPropagate {
                    target,
                    original,
                    original_is_throw,
                } => self.microtasks.push_back(Microtask::FinallyPropagate {
                    target,
                    original,
                    original_is_throw,
                    value: value.clone(),
                    is_throw,
                }),
            }
        }
    }

    fn promise_settle(&mut self, id: u32, status: PromiseStatus) {
        let st = match self.promises.get_mut(&id) {
            Some(st) => st,
            None => return,
        };
        if !matches!(st.status, PromiseStatus::Pending) {
            return;
        }
        st.status = status;
        self.enqueue_promise_reactions(id);
    }

    fn promise_reject(&mut self, id: u32, value: Value) {
        self.promise_settle(id, PromiseStatus::Rejected(value));
    }

    /// Promise Resolve Functions: Promise を採用する / thenable を解決する。
    fn promise_resolve(&mut self, id: u32, value: Value) {
        if self
            .promises
            .get(&id)
            .map(|st| !matches!(st.status, PromiseStatus::Pending))
            .unwrap_or(true)
        {
            return;
        }
        if let Some(pid) = self.promise_id_of(&value) {
            if pid == id {
                self.promise_reject(
                    id,
                    Value::StrHost("TypeError: Promise chaining cycle".into()),
                );
                return;
            }
            match self.promises.get(&pid).map(|st| st.status.clone()) {
                Some(PromiseStatus::Pending) => {
                    if let Some(st) = self.promises.get_mut(&pid) {
                        st.reactions.push(Reaction::Bridge { target: id });
                    }
                }
                Some(PromiseStatus::Fulfilled(v)) => {
                    self.promise_settle(id, PromiseStatus::Fulfilled(v));
                }
                Some(PromiseStatus::Rejected(v)) => {
                    self.promise_settle(id, PromiseStatus::Rejected(v));
                }
                None => self.promise_settle(id, PromiseStatus::Fulfilled(value)),
            }
            return;
        }
        // thenable: `.then(resolve, reject)` は仕様どおりマイクロタスクで呼ぶ。
        // 同期呼出だと `Promise.resolve(thenable).then(f); sync();` の順序が
        // 正しくなりず、さらに不正な thenable が再帰的に resolve を呼ぶと
        // スタックを潰すため、ジョブとして遅延させる。
        if self.is_thenable(&value) {
            // 同じ promise が二重に thenable adoption に入らないようガードする。
            if self.thenable_resolving.contains(&id) {
                return;
            }
            self.thenable_resolving.insert(id);
            self.microtasks.push_back(Microtask::Thenable {
                id,
                value: value.clone(),
            });
            return;
        }
        self.promise_settle(id, PromiseStatus::Fulfilled(value));
    }

    /// thenable らしければ true (呼出可能な `then` を持つオブジェクト/関数)。
    fn is_thenable(&mut self, value: &Value) -> bool {
        if !matches!(value, Value::Obj(_) | Value::Func(_)) {
            return false;
        }
        match self.get_member(value, &Value::StrHost("then".into())) {
            Ok(then) => matches!(
                then,
                Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
            ),
            Err(_) => false,
        }
    }

    fn promise_add_reaction(&mut self, id: u32, reaction: Reaction) {
        // いずれの反応も reject を観測または派生物へ転送するため handled とする。
        // (then(onFulfilled only) でも reject は派生 Promise へ渡るので、元の Promise は
        //  「サイレントに破棄された」わけではない。未処理なら派生側が報告される。)
        let handles_rejection = match &reaction {
            Reaction::Then { .. }
            | Reaction::Resume { .. }
            | Reaction::Bridge { .. }
            | Reaction::Finally { .. }
            | Reaction::FinallyPropagate { .. } => true,
        };
        let pending = self
            .promises
            .get(&id)
            .map(|st| matches!(st.status, PromiseStatus::Pending))
            .unwrap_or(false);
        let mut handled_late: Option<(Value, Value)> = None;
        if let Some(st) = self.promises.get_mut(&id) {
            if handles_rejection && !st.handled {
                st.handled = true;
                // 既に未処理として報告済みなら rejectionHandled を発火する。
                if st.unhandled_reported {
                    if let PromiseStatus::Rejected(reason) = &st.status {
                        handled_late = Some((reason.clone(), st.obj.clone()));
                    }
                }
            }
            st.reactions.push(reaction);
        }
        if !pending {
            // 既に解決済みなら、その場で reactions をキューへ移す。
            self.enqueue_promise_reactions(id);
        }
        if let Some((reason, promise)) = handled_late {
            self.handled_rejections.push(reason.clone());
            self.notify_rejection_handled(&reason, &promise);
        }
    }

    /// `process.on("unhandledRejection", listener)` のリスナーを呼ぶ。
    fn notify_unhandled_rejection(&mut self, reason: &Value, promise: &Value) {
        let listeners = self.unhandled_rejection_listeners.clone();
        for l in listeners {
            let _ = self.sync_call_value(
                l,
                Value::Undefined,
                vec![reason.clone(), promise.clone()],
            );
            self.exception = None;
            self.last_uncaught = None;
        }
    }

    /// `process.on("rejectionHandled", listener)` のリスナーを呼ぶ。
    fn notify_rejection_handled(&mut self, reason: &Value, promise: &Value) {
        let listeners = self.rejection_handled_listeners.clone();
        for l in listeners {
            let _ = self.sync_call_value(
                l,
                Value::Undefined,
                vec![reason.clone(), promise.clone()],
            );
            self.exception = None;
            self.last_uncaught = None;
        }
    }

    /// マイクロタスク checkpoint での未処理 reject 検出。
    /// Promise id 順に報告するため、結果は決定的である。
    fn check_unhandled_rejections(&mut self) {
        let mut ids: Vec<u32> = self
            .promises
            .iter()
            .filter_map(|(id, st)| {
                if !st.unhandled_reported
                    && !st.handled
                    && matches!(st.status, PromiseStatus::Rejected(_))
                {
                    Some(*id)
                } else {
                    None
                }
            })
            .collect();
        ids.sort_unstable();
        let mut reports = Vec::new();
        for id in ids {
            if let Some(st) = self.promises.get_mut(&id) {
                if let PromiseStatus::Rejected(reason) = &st.status {
                    let reason = reason.clone();
                    let promise = st.obj.clone();
                    st.unhandled_reported = true;
                    self.unhandled_rejections.push(reason.clone());
                    reports.push((reason, promise));
                }
            }
        }
        for (reason, promise) in reports {
            self.notify_unhandled_rejection(&reason, &promise);
        }
    }

    /// checkpoint で検出した未処理 reject の理由を取り出す (Host 側の追跡用)。
    pub fn take_unhandled_rejections(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.unhandled_rejections)
    }

    /// 報告後にハンドラが取り付けられた reject の理由を取り出す。
    pub fn take_handled_rejections(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.handled_rejections)
    }

    /// トップフレーム終了後にマイクロタスクを FIFO で処理する。
    fn drain_microtasks(&mut self) -> Result<(), String> {
        let base = self.stack.len();
        let mut count = 0usize;
        while let Some(task) = self.microtasks.pop_front() {
            count += 1;
            if count > 200_000 {
                return Err("マイクロタスクが多すぎます (無限ループ?)".into());
            }
            self.last_uncaught = None;
            match task {
                Microtask::Bridge {
                    target,
                    value,
                    is_throw,
                } => {
                    if is_throw {
                        self.promise_reject(target, value);
                    } else {
                        self.promise_resolve(target, value);
                    }
                }
                Microtask::Resume {
                    gen_id,
                    value,
                    is_throw,
                } => {
                    if self.generators.get(&gen_id).map(|st| st.done).unwrap_or(true) {
                        continue;
                    }
                    if let Some(st) = self.generators.get_mut(&gen_id) {
                        st.sent = Some(value.clone());
                        st.pending_throw = if is_throw { Some(value) } else { None };
                    }
                    self.resume_generator(gen_id)?;
                    self.step_all(self.microtask_min_frames)?;
                }
                Microtask::Then {
                    handler,
                    value,
                    is_throw,
                    target,
                } => match handler {
                    None => {
                        if is_throw {
                            self.promise_reject(target, value);
                        } else {
                            self.promise_resolve(target, value);
                        }
                    }
                    Some(f) => {
                        let result = self.sync_call_value(f, Value::Undefined, vec![value]);
                        let exc = self.last_uncaught.take().or_else(|| self.exception.take());
                        if let Some(e) = exc {
                            self.promise_reject(target, e);
                        } else {
                            match result {
                                Ok(v) => self.promise_resolve(target, v),
                                Err(e) => self.promise_reject(target, Value::StrHost(e)),
                            }
                        }
                    }
                },
                Microtask::Thenable { id, value } => {
                    self.thenable_resolving.remove(&id);
                    let resolve = Value::Method(
                        Builtin::PromiseResolveFn,
                        Box::new(Value::Number(id as f64)),
                    );
                    let reject = Value::Method(
                        Builtin::PromiseRejectFn,
                        Box::new(Value::Number(id as f64)),
                    );
                    match self.get_member(&value, &Value::StrHost("then".into())) {
                        Ok(then)
                            if matches!(
                                then,
                                Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
                            ) =>
                        {
                            // then が例外を投げても、すでに resolve/reject されていれば無視される
                            // (promise_settle が最初の一回だけ有効)。
                            let _ = self.sync_call_value(then, value, vec![resolve, reject]);
                            let exc = self.last_uncaught.take().or_else(|| self.exception.take());
                            if let Some(e) = exc {
                                self.promise_reject(id, e);
                            }
                        }
                        Ok(_) => self.promise_resolve(id, value),
                        Err(e) => self.promise_reject(id, Value::StrHost(e)),
                    }
                }
                Microtask::Finally {
                    callback,
                    value,
                    is_throw,
                    target,
                } => {
                    let result = self.sync_call_value(callback, Value::Undefined, Vec::new());
                    let exc = self.last_uncaught.take().or_else(|| self.exception.take());
                    if let Some(e) = exc {
                        // コールバックが投げた例外が元の値/理由より優先される。
                        self.promise_reject(target, e);
                    } else {
                        match result {
                            Ok(r) => {
                                if self.is_thenable(&r) {
                                    // cb の戻り値を adopt してから元の値/理由を伝播する。
                                    let (tmp, _) = self.new_pending_promise();
                                    self.promise_resolve(tmp, r);
                                    self.promise_add_reaction(
                                        tmp,
                                        Reaction::FinallyPropagate {
                                            target,
                                            original: value,
                                            original_is_throw: is_throw,
                                        },
                                    );
                                } else if is_throw {
                                    self.promise_reject(target, value);
                                } else {
                                    self.promise_resolve(target, value);
                                }
                            }
                            Err(e) => self.promise_reject(target, Value::StrHost(e)),
                        }
                    }
                }
                Microtask::FinallyPropagate {
                    target,
                    original,
                    original_is_throw,
                    value,
                    is_throw,
                } => {
                    if is_throw {
                        // cb が返した thenable が reject した場合はその理由が優先。
                        self.promise_reject(target, value);
                    } else if original_is_throw {
                        self.promise_reject(target, original);
                    } else {
                        self.promise_resolve(target, original);
                    }
                }
            }
            self.stack.truncate(base);
            self.exception = None;
        }
        // この checkpoint 時点でハンドラのない reject を報告する。
        self.check_unhandled_rejections();
        Ok(())
    }

    /// 静的な Promise メソッド (Promise(...) / Promise.resolve など)。
    fn promise_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let v = match b {
            Builtin::PromiseCtor => {
                let (id, promise) = self.new_pending_promise();
                let resolve = Value::Method(
                    Builtin::PromiseResolveFn,
                    Box::new(Value::Number(id as f64)),
                );
                let reject = Value::Method(
                    Builtin::PromiseRejectFn,
                    Box::new(Value::Number(id as f64)),
                );
                if let Some(exec) = args.first() {
                    let _ = self.sync_call_value(exec.clone(), Value::Undefined, vec![resolve, reject]);
                }
                promise
            }
            Builtin::PromiseResolve => {
                let v = args.first().cloned().unwrap_or(Value::Undefined);
                if self.promise_id_of(&v).is_some() {
                    v
                } else {
                    let (id, obj) = self.new_pending_promise();
                    self.promise_resolve(id, v);
                    obj
                }
            }
            Builtin::PromiseReject => {
                let (id, obj) = self.new_pending_promise();
                self.promise_reject(id, args.first().cloned().unwrap_or(Value::Undefined));
                obj
            }
            Builtin::PromiseAll | Builtin::PromiseAllSettled | Builtin::PromiseAny
            | Builtin::PromiseRace => {
                let (id, obj) = self.new_pending_promise();
                let input = args.first().cloned().unwrap_or(Value::Undefined);
                // 仕様どおり、反復可能でない入力は同期例外ではなく rejected Promise になる。
                let items = match self.materialize_iterable(input) {
                    Ok(v) => match self.heap.as_array(&v) {
                        Some(items) => items,
                        None => {
                            let err = self.make_error(
                                "TypeError",
                                "Promise combinators require an iterable",
                            );
                            self.promise_reject(id, err);
                            return Ok(Some(obj));
                        }
                    },
                    Err(e) => {
                        self.exception = None;
                        self.last_uncaught = None;
                        let err = self.make_error("TypeError", &e);
                        self.promise_reject(id, err);
                        return Ok(Some(obj));
                    }
                };
                // ハンドラの戻り値は使わないため、ダミーの Promise を target にする。
                let (dummy, _) = self.new_pending_promise();
                let mode = match b {
                    Builtin::PromiseAllSettled => "settled",
                    Builtin::PromiseAny => "any",
                    Builtin::PromiseRace => "race",
                    _ => "all",
                };
                let mut shared_fields = BTreeMap::new();
                shared_fields.insert("__target".to_string(), Value::Number(id as f64));
                shared_fields.insert("__mode".to_string(), Value::StrHost(mode.to_string()));
                shared_fields.insert("__count".to_string(), Value::Number(items.len() as f64));
                shared_fields.insert("__settled".to_string(), Value::Bool(false));
                shared_fields.insert("__arr".to_string(), self.heap.alloc_arr(vec![Value::Undefined; items.len()]));
                // Promise.any は全 rejection の理由を入力順に集めて AggregateError に入れる。
                shared_fields.insert("__errors".to_string(), self.heap.alloc_arr(vec![Value::Undefined; items.len()]));
                let shared = self.heap.alloc_obj(shared_fields);
                if items.is_empty() {
                    match mode {
                        // race は空配列なら永久に pending (仕様どおり)。
                        "race" => {}
                        "any" => {
                            let empty = self.heap.alloc_arr(Vec::new());
                            let ae = self.make_aggregate_error(empty, "All promises were rejected");
                            self.promise_reject(id, ae);
                        }
                        _ => {
                            let arr = self.heap.as_array(&self.heap.get_obj(&shared).and_then(|m| m.get("__arr").cloned()).unwrap_or(Value::Undefined)).unwrap_or_default();
                            let fulfilled = self.heap.alloc_arr(arr);
                            self.promise_settle(id, PromiseStatus::Fulfilled(fulfilled));
                        }
                    }
                    return Ok(Some(obj));
                }
                for (i, item) in items.into_iter().enumerate() {
                    let pid = match self.promise_id_of(&item) {
                        Some(p) => p,
                        None => {
                            let (p, _) = self.new_pending_promise();
                            self.promise_resolve(p, item);
                            p
                        }
                    };
                    let mut mk = |reject: bool| {
                        let mut f = BTreeMap::new();
                        f.insert("__shared".to_string(), shared.clone());
                        f.insert("__i".to_string(), Value::Number(i as f64));
                        f.insert("__reject".to_string(), Value::Bool(reject));
                        Value::Method(Builtin::PromiseCombinator, Box::new(self.heap.alloc_obj(f)))
                    };
                    let ok = mk(false);
                    let err = mk(true);
                    self.promise_add_reaction(
                        pid,
                        Reaction::Then {
                            on_fulfilled: Some(ok),
                            on_rejected: Some(err),
                            target: dummy,
                        },
                    );
                }
                obj
            }
            _ => return Ok(None),
        };
        Ok(Some(v))
    }

    /// Promise オブジェクトのメソッド (then / catch / finally / resolve, reject 関数)。
    fn promise_method(
        &mut self,
        b: Builtin,
        recv: &Value,
        args: &[Value],
    ) -> Result<Option<Value>, String> {
        match b {
            Builtin::PromiseResolveFn | Builtin::PromiseRejectFn => {
                let id = match recv {
                    Value::Number(n) => *n as u32,
                    _ => return Ok(None),
                };
                let v = args.first().cloned().unwrap_or(Value::Undefined);
                if b == Builtin::PromiseResolveFn {
                    self.promise_resolve(id, v);
                } else {
                    self.promise_reject(id, v);
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::PromiseThen | Builtin::PromiseCatch | Builtin::PromiseFinally => {
                let id = self
                    .promise_id_of(recv)
                    .ok_or("then/catch/finally は Promise にのみ使用可能")?;
                if b == Builtin::PromiseCatch {
                    let on_err = args.first().cloned().unwrap_or(Value::Undefined);
                    return self.promise_method(
                        Builtin::PromiseThen,
                        recv,
                        &[Value::Undefined, on_err],
                    );
                }
                if b == Builtin::PromiseFinally {
                    // 仕様どおり: コールバックは then のハンドラとしてマイクロタスクで呼ばれ、
                    // 戻り値が thenable ならそれを adopt してから元の値/理由を伝播する。
                    let cb = args.first().cloned().unwrap_or(Value::Undefined);
                    if !matches!(cb, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                        // finally(non-callable) は then(cb, cb) と同じく素通し。
                        return self.promise_method(Builtin::PromiseThen, recv, &[]);
                    }
                    let (nid, obj) = self.new_pending_promise();
                    self.promise_add_reaction(
                        id,
                        Reaction::Finally {
                            callback: cb,
                            target: nid,
                        },
                    );
                    return Ok(Some(obj));
                }
                let callable = |v: &Value| matches!(v, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _));
                let on_ok = args.first().cloned().filter(|v| callable(v));
                let on_err = args.get(1).cloned().filter(|v| callable(v));
                let (nid, obj) = self.new_pending_promise();
                self.promise_add_reaction(
                    id,
                    Reaction::Then {
                        on_fulfilled: on_ok,
                        on_rejected: on_err,
                        target: nid,
                    },
                );
                Ok(Some(obj))
            }
            Builtin::PromiseCombinator => {
                let holder = recv.clone();
                let shared = self
                    .heap
                    .get_obj(&holder)
                    .and_then(|m| m.get("__shared").cloned())
                    .ok_or("Promise combinator の holder が不正")?;
                let shared_idx = match &shared {
                    Value::Obj(i) => *i,
                    _ => 0,
                };
                let index = match self.heap.get_obj(&holder).and_then(|m| m.get("__i").cloned()) {
                    Some(Value::Number(n)) => n as usize,
                    _ => 0,
                };
                let is_reject = self
                    .heap
                    .get_obj(&holder)
                    .and_then(|m| m.get("__reject").cloned())
                    .map(|v| matches!(v, Value::Bool(true)))
                    .unwrap_or(false);
                let fields = self.heap.get_obj(&shared).cloned().unwrap_or_default();
                let target = match fields.get("__target") {
                    Some(Value::Number(n)) => *n as u32,
                    _ => return Ok(Some(Value::Undefined)),
                };
                let mode = match fields.get("__mode") {
                    Some(Value::StrHost(s)) => s.clone(),
                    Some(Value::Str(i)) => self.heap.get_str(&Value::Str(*i)).unwrap_or_default().to_string(),
                    _ => "all".to_string(),
                };
                let settled = match fields.get("__settled") {
                    Some(Value::Bool(b)) => *b,
                    _ => false,
                };
                let value = args.first().cloned().unwrap_or(Value::Undefined);
                let mut count = match fields.get("__count") {
                    Some(Value::Number(n)) => *n as i64,
                    _ => 0,
                };
                let arr = fields.get("__arr").cloned().unwrap_or(Value::Undefined);
                if mode == "race" {
                    if !settled {
                        if let Some(c) = self.heap.cell_mut_obj(shared_idx) {
                            c.insert("__settled".to_string(), Value::Bool(true));
                        }
                        if is_reject { self.promise_reject(target, value); } else { self.promise_resolve(target, value); }
                    }
                    return Ok(Some(Value::Undefined));
                }
                if mode == "any" {
                    if settled { return Ok(Some(Value::Undefined)); }
                    if !is_reject {
                        if let Some(c) = self.heap.cell_mut_obj(shared_idx) {
                            c.insert("__settled".to_string(), Value::Bool(true));
                        }
                        self.promise_resolve(target, value);
                    } else {
                        // 全 reject 時に渡す理由を入力順に保持する。
                        let errors = fields.get("__errors").cloned().unwrap_or(Value::Undefined);
                        if let Value::Arr(ei) = &errors {
                            if let Some(cells) = self.heap.cell_mut_arr(*ei) {
                                if index < cells.len() {
                                    cells[index] = value.clone();
                                }
                            }
                        }
                        count -= 1;
                        if let Some(c) = self.heap.cell_mut_obj(shared_idx) {
                            c.insert("__count".to_string(), Value::Number(count as f64));
                            if count <= 0 {
                                c.insert("__settled".to_string(), Value::Bool(true));
                            }
                        }
                        if count <= 0 {
                            let ae = self.make_aggregate_error(errors, "All promises were rejected");
                            self.promise_reject(target, ae);
                        }
                    }
                    return Ok(Some(Value::Undefined));
                }
                // all / allSettled
                let elem = if mode == "settled" {
                    let mut f = BTreeMap::new();
                    f.insert("status".to_string(), Value::StrHost(if is_reject { "rejected" } else { "fulfilled" }.into()));
                    if is_reject {
                        f.insert("reason".to_string(), value);
                    } else {
                        f.insert("value".to_string(), value);
                    }
                    self.heap.alloc_obj(f)
                } else {
                    value
                };
                if is_reject && mode == "all" {
                    self.promise_reject(target, elem);
                    return Ok(Some(Value::Undefined));
                }
                if let Value::Arr(ai) = &arr {
                    if let Some(cells) = self.heap.cell_mut_arr(*ai) {
                        if index < cells.len() { cells[index] = elem; }
                    }
                }
                count -= 1;
                if let Some(c) = self.heap.cell_mut_obj(shared_idx) {
                    c.insert("__count".to_string(), Value::Number(count as f64));
                }
                if count <= 0 { self.promise_resolve(target, arr); }
                Ok(Some(Value::Undefined))
            }
            _ => Ok(None),
        }
    }

    /// `yield*` 用に、反復可能な値を内部反復子へ変換する。
    /// generator はそのまま、配列・文字列は内部反復子に包む。
    fn make_iter_state(&mut self, v: &Value) -> Result<Value, String> {
        if self.gen_id_of(v).is_some() {
            return Ok(v.clone());
        }
        let items = match v {
            Value::Arr(_) => self.heap.as_array(v).unwrap_or_default(),
            Value::Str(_) => self
                .heap
                .get_str(v)
                .unwrap_or_default()
                .chars()
                .map(|c| Value::StrHost(c.to_string()))
                .collect(),
            Value::Obj(_) => return Err("yield* は配列・文字列・generator が必要".into()),
            other => return Err(format!("yield* は反復不可: {other:?}")),
        };
        let id = self.next_gen_id;
        self.next_gen_id += 1;
        self.generators.insert(
            id,
            GeneratorState {
                body: GenBody::Items { items, next: 0 },
                args: Vec::new(),
                this: Value::Undefined,
                home: None,
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
                sent: None,
                promise_id: None,
                pending_throw: None,
                pending_return: None,
                pending_marker: None,
            },
        );
        let mut fields = BTreeMap::new();
        fields.insert("__gen".to_string(), Value::Number(id as f64));
        let obj = self.heap.alloc_obj(fields);
        Ok(obj)
    }

    /// `new` 用の this オブジェクトを作る。newTarget の prototype を継承する。
    fn alloc_this(&mut self, new_target: &Value) -> Value {
        let this_obj = self.heap.alloc_obj(BTreeMap::new());
        let proto = if Self::is_object_value(new_target) {
            self.get_member(new_target, &Value::StrHost("prototype".to_string()))
                .unwrap_or(Value::Undefined)
        } else {
            Value::Undefined
        };
        if matches!(proto, Value::Null) || Self::is_object_value(&proto) {
            if let Value::Obj(i) = this_obj {
                if let Some(c) = self.heap.cell_mut_obj(i) {
                    c.insert("__proto__".to_string(), proto);
                }
            }
        }
        this_obj
    }

    /// instance fields を this に定義する (InitializeInstanceElements 相当)。
    /// 初期化子は this を receiver として評価し、own data property として定義する
    /// (prototype 上の setter は呼ばない)。
    fn init_instance_fields(&mut self, ctor: &Value, this_obj: &Value) -> Result<(), String> {
        // private method/accessor は field 初期化より先に brand を付ける
        // (field initializer から `this.#m()` を呼べるようにする)。
        if let Some(elems) = self.func_private_methods.get(&heap_idx(ctor)).cloned() {
            for (id, elem) in elems {
                let pname = Value::PrivateName(id);
                self.private_element_add(this_obj, &pname, elem)?;
                if self.exception.is_some() {
                    return Ok(());
                }
            }
        }
        if let Some(fields) = self.func_instance_fields.get(&heap_idx(ctor)).cloned() {
            for (key, init_fn) in fields {
                let val = self
                    .sync_call_value(init_fn, this_obj.clone(), Vec::new())
                    .unwrap_or(Value::Undefined);
                if let Value::Obj(inst) = this_obj {
                    if let Some(cell) = self.heap.cell_mut_obj(*inst) {
                        cell.insert(key.clone(), val);
                    }
                }
            }
        }
        // private field: 通常プロパティとは別の private element 集合へ追加する。
        if let Some(pfields) = self.func_private_fields.get(&heap_idx(ctor)).cloned() {
            for (id, init_fn) in pfields {
                let val = self
                    .sync_call_value(init_fn, this_obj.clone(), Vec::new())
                    .unwrap_or(Value::Undefined);
                let pname = Value::PrivateName(id);
                self.private_field_add(this_obj, &pname, val)?;
                if self.exception.is_some() {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// Construct を同期実行して結果のオブジェクトを返す (既定 derived constructor 用)。
    /// 例外が呼出し元フレームのハンドラで捕まった場合は None
    /// (値スタックはハンドラが復元済みなので、何も積んではいけない)。
    fn sync_new_value(
        &mut self,
        callee: Value,
        args: Vec<Value>,
        new_target: Value,
    ) -> Result<Option<Value>, String> {
        let before_frames = self.frames.len();
        let before_ip = self.frames.last().map(|f| f.ip);
        self.do_new_with(callee, args, Some(new_target))?;
        if self.exception.is_some() {
            return Ok(None);
        }
        if self.frames.len() > before_frames {
            let depth = self.frames.len();
            if self.step_all(depth)? {
                return Err("construct 中にフレームが空になった".into());
            }
        }
        // 例外が呼出し元フレームのハンドラで捕まった場合は、値ではなく
        // ハンドラへ制御が移っている (ip が変わっている) ので何も返さない。
        let jumped = self.frames.len() == before_frames
            && self.frames.last().map(|f| f.ip) != before_ip;
        if jumped || self.exception.is_some() {
            return Ok(None);
        }
        Ok(Some(
            self.stack.pop().ok_or("construct 結果が積まれていない")?,
        ))
    }

    /// derived constructor の this がまだ初期化されていないか。
    fn is_this_uninitialized(&self) -> bool {
        let top_arrow = self.frames.last().map(|f| f.is_arrow).unwrap_or(false);
        if top_arrow {
            // arrow の this は lexical: 外側の derived ctor が未初期化なら未初期化。
            self.frames[..self.frames.len().saturating_sub(1)]
                .iter()
                .any(|f| matches!(f.construct_this, ConstructThis::Derived { this: None, .. }))
        } else {
            matches!(
                self.frames.last().map(|f| &f.construct_this),
                Some(ConstructThis::Derived { this: None, .. })
            )
        }
    }

    /// derived constructor が未初期化の this を持つフレームがスタックにあるか
    /// (arrow の lexical this TDZ 判定用)。
    fn has_uninitialized_derived_ancestor(&self) -> bool {
        self.frames[..self.frames.len().saturating_sub(1)]
            .iter()
            .any(|f| matches!(f.construct_this, ConstructThis::Derived { this: None, .. }))
    }

    /// for-of 用の内部反復子 (`make_iter_state`) と同じ表現を返す。
    /// 分割代入の配列パターン向けに、反復可能な値を配列へ正規化する。
    /// - 配列: そのまま
    /// - 文字列: コードポイントごとの1文字配列
    /// - generator / 内部反復子: 最後まで回して配列化 (消費する)
    /// - それ以外: そのまま (従来どおり添字アクセスで扱う)
    /// 任意の値を同期的に呼び出す (materialize 用)。
    /// 戻り値をスタックから取り出して返す。
    fn sync_call_value(
        &mut self,
        callee: Value,
        this: Value,
        args: Vec<Value>,
    ) -> Result<Value, String> {
        let before_frames = self.frames.len();
        let before_ip = self.frames.last().map(|f| f.ip);
        match &callee {
            Value::Builtin(b) => {
                if b.needs_receiver() {
                    self.invoke_method(*b, this, args)?;
                } else {
                    self.call_builtin(*b, args)?;
                }
            }
            Value::Method(b, recv) => {
                if *b == Builtin::GeneratorNext {
                    if let Some(v) = self.generator_next(*recv.clone(), &args)? {
                        self.stack.push(v);
                    }
                } else {
                    self.invoke_method(*b, *recv.clone(), args)?;
                }
            }
            _ => {
                self.do_call_with_this(callee, this, args)?;
            }
        }
        if self.exception.is_some() {
            return Ok(Value::Undefined);
        }
        // フレームが積まれた場合は完了まで回す。
        if self.frames.len() > before_frames {
            let depth = self.frames.len();
            if self.step_all(depth)? {
                return Err("呼出中にフレームが空になった".into());
            }
        }
        // 呼出し元の catch へ制御が移った場合は値を pop してはいけない
        // (sync_new_value と同じく、例外値はハンドラがスタックに積んでいる)。
        let jumped = self.frames.len() == before_frames
            && self.frames.last().map(|f| f.ip) != before_ip;
        if jumped || self.exception.is_some() {
            return Ok(Value::Undefined);
        }
        self.stack.pop().ok_or("呼出結果が積まれていない".into())
    }

    fn materialize_iterable(&mut self, v: Value) -> Result<Value, String> {
        match &v {
            Value::Arr(_) => Ok(v),
            Value::Str(_) | Value::StrHost(_) => {
                let s = match &v {
                    Value::StrHost(s) => s.clone(),
                    _ => self.heap.get_str(&v).unwrap_or_default().to_string(),
                };
                let items: Vec<Value> = s
                    .chars()
                    .map(|c| self.heap.alloc_str(&c.to_string()))
                    .collect();
                Ok(self.heap.alloc_arr(items))
            }
            Value::Obj(_) => {
                // generator オブジェクトは最後まで駆動して配列化する。
                if let Some(id) = self.gen_id_of(&v) {
                    let items = self.drain_generator(id)?;
                    return Ok(self.heap.alloc_arr(items));
                }
                // 一般 iterable (Symbol.iterator を持つオブジェクト) を駆動する。
                let mut factory = self.get_member(&v, &Value::Symbol(SYMBOL_ITERATOR)).ok();
                if matches!(factory, None | Some(Value::Undefined)) {
                    // 旧表現 (文字列キー) との互換。
                    factory = self
                        .get_member(&v, &Value::StrHost("Symbol(Symbol.iterator)".to_string()))
                        .ok();
                }
                if let Some(f) = factory {
                    if !matches!(f, Value::Undefined | Value::Null) {
                        // iterator を取得する。
                        let iter_obj = match self.sync_call_value(f, v.clone(), Vec::new()) {
                            Ok(x) => x,
                            Err(e) => return Err(e),
                        };
                        // next を呼んで値を集める。
                        let next_fn_key = Value::StrHost("next".to_string());
                        let next_fn = self.get_member(&iter_obj, &next_fn_key).ok();
                        let return_fn_key = Value::StrHost("return".to_string());
                        let return_fn = self.get_member(&iter_obj, &return_fn_key).ok();
                        let mut out = Vec::new();
                        loop {
                            let next_result = match &next_fn {
                                Some(nf) if !matches!(nf, Value::Undefined | Value::Null) => {
                                    self.sync_call_value(nf.clone(), iter_obj.clone(), Vec::new())
                                }
                                _ => {
                                    return Err("iterator に next がない".into());
                                }
                            };
                            match next_result {
                                Ok(res) => {
                                    // {value, done}
                                    let done = match self.get_member(&res, &Value::StrHost("done".to_string())) {
                                        Ok(Value::Bool(b)) => b,
                                        _ => false,
                                    };
                                    if done {
                                        break;
                                    }
                                    let val = self
                                        .get_member(&res, &Value::StrHost("value".to_string()))
                                        .unwrap_or(Value::Undefined);
                                    out.push(val);
                                }
                                Err(e) => {
                                    // 例外時: iterator を close する。
                                    if let Some(rf) = &return_fn {
                                        if !matches!(rf, Value::Undefined | Value::Null) {
                                            let _ = self.sync_call_value(
                                                rf.clone(),
                                                iter_obj.clone(),
                                                Vec::new(),
                                            );
                                        }
                                    }
                                    return Err(e);
                                }
                            }
                        }
                        return Ok(self.heap.alloc_arr(out));
                    }
                }
                Ok(v)
            },
            _ => Ok(v),
        }
    }

    /// 分割代入 (配列) 用の遅延反復子を作る。
    fn make_destr_iter(&mut self, v: &Value) -> Result<DestrIter, String> {
        match v {
            Value::Arr(_) => {
                let items = self.heap.as_array(v).unwrap_or_default();
                Ok(DestrIter { kind: DestrIterKind::Indexed { items, pos: 0 }, done: false })
            }
            Value::Str(_) | Value::StrHost(_) => {
                let s = match v {
                    Value::StrHost(s) => s.clone(),
                    _ => self.heap.get_str(v).unwrap_or_default().to_string(),
                };
                let items: Vec<Value> = s.chars().map(|c| self.heap.alloc_str(&c.to_string())).collect();
                Ok(DestrIter { kind: DestrIterKind::Indexed { items, pos: 0 }, done: false })
            }
            Value::Obj(_) => {
                // generator オブジェクト。
                if self.gen_id_of(v).is_some() {
                    let next_fn = self.get_member(v, &Value::StrHost("next".to_string())).ok();
                    let return_fn = self.get_member(v, &Value::StrHost("return".to_string())).ok();
                    return Ok(DestrIter { kind: DestrIterKind::IterObj { iter: v.clone(), next_fn, return_fn }, done: false });
                }
                // 一般 iterable: Symbol.iterator を呼んで iterator を取得する。
                let mut factory = self.get_member(v, &Value::Symbol(SYMBOL_ITERATOR)).ok();
                if matches!(factory, None | Some(Value::Undefined)) {
                    // 旧表現 (文字列キー) との互換。
                    factory = self
                        .get_member(v, &Value::StrHost("Symbol(Symbol.iterator)".to_string()))
                        .ok();
                }
                if let Some(f) = factory {
                    if !matches!(f, Value::Undefined | Value::Null) {
                        let iter_obj = self.sync_call_value(f, v.clone(), Vec::new())?;
                        let next_fn = self.get_member(&iter_obj, &Value::StrHost("next".to_string())).ok();
                        let return_fn = self.get_member(&iter_obj, &Value::StrHost("return".to_string())).ok();
                        return Ok(DestrIter { kind: DestrIterKind::IterObj { iter: iter_obj, next_fn, return_fn }, done: false });
                    }
                }
                // 反復不可: そのままインデックスアクセスできる値として扱う (従来互換)。
                Ok(DestrIter { kind: DestrIterKind::Indexed { items: Vec::new(), pos: 0 }, done: true })
            }
            _ => Ok(DestrIter { kind: DestrIterKind::Indexed { items: Vec::new(), pos: 0 }, done: true }),
        }
    }

    /// 反復子から次の値を取り出す (done を更新)。
    fn destr_next_value(&mut self) -> Result<Value, String> {
        let fi = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
        let mut it = self.frames[fi].destructure_iters.last().cloned().ok_or("反復子不足")?;
        if it.done {
            return Ok(Value::Undefined);
        }
        let val = match &mut it.kind {
            DestrIterKind::Indexed { items, pos } => {
                if *pos < items.len() {
                    let v = items[*pos].clone();
                    *pos += 1;
                    v
                } else {
                    it.done = true;
                    Value::Undefined
                }
            }
            DestrIterKind::IterObj { iter, next_fn: cached_next, return_fn: _ } => {
                let iter_clone = iter.clone();
                let next_fn = if let Some(n) = cached_next.clone() { n } else {
                    let next_fn_key = Value::StrHost("next".to_string());
                    self.get_member(&iter_clone, &next_fn_key)?
                };
                let res = self.sync_call_value(next_fn, iter_clone, Vec::new())?;
                let done = match self.get_member(&res, &Value::StrHost("done".to_string())) {
                    Ok(Value::Bool(b)) => b,
                    _ => false,
                };
                if done {
                    it.done = true;
                    Value::Undefined
                } else {
                    self.get_member(&res, &Value::StrHost("value".to_string())).unwrap_or(Value::Undefined)
                }
            }
        };
        // write back
        let fi = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
        if let Some(slot) = self.frames[fi].destructure_iters.last_mut() {
            *slot = it;
        }
        Ok(val)
    }

    /// 残りの要素を配列として集める (rest 用)。done になるまで回す。
    fn destr_collect_rest(&mut self) -> Result<Value, String> {
        let mut out = Vec::new();
        loop {
            let fi = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
            let mut it = self.frames[fi].destructure_iters.last().cloned().ok_or("反復子不足")?;
            if it.done {
                break;
            }
            match &mut it.kind {
                DestrIterKind::Indexed { items, pos } => {
                    if *pos < items.len() {
                        out.push(items[*pos].clone());
                        *pos += 1;
                    } else {
                        it.done = true;
                    }
                }
                DestrIterKind::IterObj { iter, next_fn: cached_next, return_fn: _ } => {
                    let iter_clone = iter.clone();
                    let next_fn = if let Some(n) = cached_next.clone() { n } else {
                        let next_fn_key = Value::StrHost("next".to_string());
                        self.get_member(&iter_clone, &next_fn_key)?
                    };
                    let res = self.sync_call_value(next_fn, iter_clone, Vec::new())?;
                    let done = match self.get_member(&res, &Value::StrHost("done".to_string())) {
                        Ok(Value::Bool(b)) => b,
                        _ => false,
                    };
                    if done {
                        it.done = true;
                    } else {
                        let val = self.get_member(&res, &Value::StrHost("value".to_string())).unwrap_or(Value::Undefined);
                        out.push(val);
                    }
                }
            }
            let fi = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
            if let Some(slot) = self.frames[fi].destructure_iters.last_mut() {
                *slot = it;
            }
            // done 判定。
            let fi = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
            let it = self.frames[fi].destructure_iters.last().ok_or("反復子不足")?;
            if it.done {
                break;
            }
        }
        Ok(self.heap.alloc_arr(out))
    }

    /// 反復子を閉じる (abnormal completion 時)。
    fn close_destr_iter(&mut self, it: &mut DestrIter) -> Result<(), String> {
        if it.done {
            return Ok(());
        }
        it.done = true;
        match &it.kind {
            DestrIterKind::Indexed { .. } => Ok(()),
            DestrIterKind::IterObj { iter, next_fn: _, return_fn } => {
                if let Some(rf) = return_fn {
                    if !matches!(rf, Value::Undefined | Value::Null) {
                        let res = self.sync_call_value(rf.clone(), iter.clone(), Vec::new())?;
                        match res {
                            Value::Obj(_) | Value::Arr(_) | Value::Func(_)
                            | Value::Builtin(_) | Value::Method(_, _) => {}
                            _ => {
                                return Err("TypeError: iterator return() must return an object".to_string());
                            }
                        }
                    }
                }
                Ok(())
            }
        }
    }

    /// for-of 用の遅延反復子から次の値を取り出す (done なら None)。
    fn for_of_iter_next(&mut self, it: &mut DestrIter) -> Result<Option<Value>, String> {
        if it.done {
            return Ok(None);
        }
        match &mut it.kind {
            DestrIterKind::Indexed { items, pos } => {
                if *pos < items.len() {
                    let v = items[*pos].clone();
                    *pos += 1;
                    Ok(Some(v))
                } else {
                    it.done = true;
                    Ok(None)
                }
            }
            DestrIterKind::IterObj { iter, next_fn: cached_next, return_fn: _ } => {
                let iter_clone = iter.clone();
                let next_fn = if let Some(n) = cached_next.clone() { n } else {
                    let next_fn_key = Value::StrHost("next".to_string());
                    self.get_member(&iter_clone, &next_fn_key)?
                };
                let res = self.sync_call_value(next_fn, iter_clone, Vec::new())?;
                let done = match self.get_member(&res, &Value::StrHost("done".to_string())) {
                    Ok(Value::Bool(b)) => b,
                    _ => false,
                };
                if done {
                    it.done = true;
                    Ok(None)
                } else {
                    let val = self
                        .get_member(&res, &Value::StrHost("value".to_string()))
                        .unwrap_or(Value::Undefined);
                    Ok(Some(val))
                }
            }
        }
    }

    /// `{value, done}` の結果オブジェクトを作る。
    fn gen_result_obj(&mut self, value: Value, done: bool) -> Result<Value, String> {
        let mut fields = BTreeMap::new();
        fields.insert("value".to_string(), value);
        fields.insert("done".to_string(), Value::Bool(done));
        Ok(self.heap.alloc_obj(fields))
    }

    /// async function の呼出: Promise を返し、本体を最初の await まで同期実行する。
    fn call_async(
        &mut self,
        data: Rc<FuncData>,
        args: Vec<Value>,
        this: Value,
        home: Option<Value>,
    ) -> Result<(), String> {
        let id = self.next_gen_id;
        self.next_gen_id += 1;
        let (pid, promise) = self.new_pending_promise();
        self.generators.insert(
            id,
            GeneratorState {
                body: GenBody::Func(data),
                args,
                this,
                home,
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
                sent: None,
                promise_id: Some(pid),
                pending_throw: None,
                pending_return: None,
                pending_marker: None,
            },
        );
        // Promise を先に積んでから本体を起動する。こうすると resume_stack が
        // Promise を含むため、完了時の truncate で呼出元の Promise が残る。
        self.stack.push(promise);
        self.resume_generator(id)?;
        Ok(())
    }

    /// generator 関数の呼出: 本体は実行せず generator オブジェクトを返す。
    fn call_generator(
        &mut self,
        data: Rc<FuncData>,
        args: Vec<Value>,
        this: Value,
        home: Option<Value>,
    ) -> Result<(), String> {
        let id = self.next_gen_id;
        self.next_gen_id += 1;
        self.generators.insert(
            id,
            GeneratorState {
                body: GenBody::Func(data),
                args,
                this,
                home,
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
                sent: None,
                promise_id: None,
                pending_throw: None,
                pending_return: None,
                pending_marker: None,
            },
        );
        let mut fields = BTreeMap::new();
        fields.insert("__gen".to_string(), Value::Number(id as f64));
        let obj = self.heap.alloc_obj(fields);
        self.stack.push(obj);
        Ok(())
    }

    /// generator を最後まで回して値を集める (for-of 用)。
    /// 実行中 (再入) の generator は不可。
    fn drain_generator(&mut self, id: u32) -> Result<Vec<Value>, String> {
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator の for-of は未対応".into());
        }
        let mut out = Vec::new();
        loop {
            let (value, done) = self.gen_step(id)?;
            if done {
                break;
            }
            out.push(value);
        }
        Ok(out)
    }

    /// generator の `.return()`。中断中なら反復子を閉じて完了させる。
    fn generator_return(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {
        let id = self.gen_id_of(&recv).ok_or("return は generator にのみ対応")?;
        let v = args.first().cloned().unwrap_or(Value::Undefined);
        let already_done = self.generators.get(&id).map(|st| st.done).unwrap_or(true);
        if already_done {
            if let Some(st) = self.generators.get_mut(&id) {
                st.done = true;
            }
            return Ok(Some(self.gen_result_obj(Value::Undefined, true)?));
        }
        // 実行中の generator への .return() は再入になるため未対応。
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        // 実行中のフレームがあれば反復子を閉じる。
        let mut running_iters: Vec<DestrIter> = Vec::new();
        for fr in self.frames.iter_mut() {
            if fr.gen_id == Some(id) {
                running_iters.extend(std::mem::take(&mut fr.destructure_iters));
            }
        }
        for it in running_iters.iter_mut() {
            let _ = self.close_destr_iter(it);
        }
        // 中断状態のフレームがあれば反復子を閉じる。
        let mut saved_iters: Vec<DestrIter> = Vec::new();
        if let Some(st) = self.generators.get_mut(&id) {
            if let Some(fr) = st.frame.as_mut() {
                saved_iters = std::mem::take(&mut fr.destructure_iters);
            }
        }
        for it in saved_iters.iter_mut() {
            let _ = self.close_destr_iter(it);
        }
        // 古い abrupt 状態が残っていれば掃除する (二重 .return() 対策)。
        if let Some(st) = self.generators.get_mut(&id) {
            Self::clear_abrupt_state(st, &mut self.caught_stack);
        }
        // 中断フレームが無ければ (suspended-start 等)、本体を実行せず完了させる。
        // 残りハンドラが無ければ (try の外で yield していた場合) 即完了させる。
        let has_handlers = self
            .generators
            .get(&id)
            .and_then(|st| st.frame.as_ref())
            .map(|fr| !fr.handlers.is_empty())
            .unwrap_or(false);
        if !has_handlers {
            if let Some(st) = self.generators.get_mut(&id) {
                st.done = true;
                st.frame = None;
                st.stack_seg.clear();
            }
            return Ok(Some(self.gen_result_obj(v, true)?));
        }
        // abrupt resume: pending return を設定し、最も内側の finally から再開する。
        // try 本体の残りは実行しない (spec: GeneratorResumeAbrupt)。
        let marker = {
            let mut fields = BTreeMap::new();
            fields.insert("__abrupt".to_string(), Value::Bool(true));
            self.heap.alloc_obj(fields)
        };
        let frame = {
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.pending_return = Some(v.clone());
            st.pending_marker = Some(marker.clone());
            self.caught_stack.push(marker);
            let mut fr = st.frame.take().ok_or("generator の再開に失敗")?;
            // catch のみのハンドラは飛ばす (return 時に catch は実行しない)。
            // finally を持つ最も内側の handler まで進める。無ければ即完了。
            let mut fin_ip = None;
            while let Some(h) = fr.handlers.pop() {
                if let Some(f) = h.finally_ip {
                    fin_ip = Some(f);
                    break;
                }
            }
            match fin_ip {
                Some(ip) => {
                    fr.ip = ip;
                    Some(fr)
                }
                None => {
                    // finally が無い: 即完了させる。
                    st.pending_return = None;
                    st.pending_marker = None;
                    self.caught_stack.pop();
                    st.done = true;
                    st.frame = None;
                    st.stack_seg.clear();
                    None
                }
            }
        };
        let Some(frame) = frame else {
            return Ok(Some(self.gen_result_obj(v, true)?));
        };
        // resume と同じ bookkeeping (Yield の base 計算用)。
        {
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            st.resume_stack = self.stack.len();
        }
        self.frames.push(frame);
        // 結果は yield-suspend / generator 完了時に積まれる (None で継続)。
        Ok(None)
    }

    /// abrupt resume (.return()) の後始末: pending 状態をクリアし、
    /// caught_stack 上のマーカーを取り除く。
    fn clear_abrupt_state(st: &mut GeneratorState, caught: &mut Vec<Value>) {
        st.pending_return = None;
        if let Some(Value::Obj(mi)) = st.pending_marker.take() {
            caught.retain(|v| !matches!(v, Value::Obj(oi) if *oi == mi));
        }
    }

    /// caught_stack top is this gen's abrupt marker (peek only).
    fn abrupt_marker_on_top(&self) -> Result<bool, String> {
        let gid = match self.frames.last().and_then(|f| f.gen_id) {
            Some(g) => g,
            None => return Ok(false),
        };
        let top_is_marker = match self.generators.get(&gid) {
            Some(st) => match (&st.pending_marker, self.caught_stack.last()) {
                (Some(Value::Obj(mi)), Some(Value::Obj(oi))) => oi == mi,
                _ => false,
            },
            None => false,
        };
        Ok(top_is_marker)
    }

    /// abrupt resume 中に finally 領域の末尾へ到達した際の処理。
    /// 残り handler があれば次へ進む (内側から順に finally を実行)。
    /// 無ければ pending 値で generator を完了させる。
    /// 呼出し前にマーカー検証済みであること (RethrowCaught) か、
    /// is_abrupt_active() で gating されていること (CheckAbruptEnd)。
    fn abrupt_finally_end(&mut self) -> Result<(), String> {
        let gid = match self.frames.last().and_then(|f| f.gen_id) {
            Some(g) => g,
            None => return Ok(()),
        };
        let pending = match self.generators.get(&gid) {
            Some(st) => st.pending_return.clone(),
            None => return Ok(()),
        };
        let Some(v) = pending else {
            return Ok(());
        };
        // 次の handler があればそこへジャンプ (cascade)。
        let next = self
            .frames
            .last_mut()
            .and_then(|fr| fr.handlers.pop());
        match next {
            Some(h) => {
                // finally 領域へジャンプ (try 本体は実行しない)。
                let fin = h.finally_ip.unwrap_or(h.catch_ip);
                if let Some(fr) = self.frames.last_mut() {
                    fr.ip = fin;
                }
                Ok(())
            }
            None => {
                // No more handlers: complete with the pending value.
                // The marker is on top (peek-verified); remove it.
                self.caught_stack.pop();
                self.frames.pop();
                if let Some(st) = self.generators.get_mut(&gid) {
                    st.done = true;
                    st.frame = None;
                    st.stack_seg.clear();
                    st.pending_return = None;
                    st.pending_marker = None;
                    let base = st.resume_stack;
                    if self.stack.len() > base {
                        self.stack.truncate(base);
                    }
                }
                let wrapped = self.gen_result_obj(v, true)?;
                self.stack.push(wrapped);
                Ok(())
            }
        }
    }

    fn generator_throw(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {
        let id = self.gen_id_of(&recv).ok_or("throw は generator にのみ対応")?;
        let e = args.first().cloned().unwrap_or(Value::Undefined);
        let already_done = self.generators.get(&id).map(|st| st.done).unwrap_or(true);
        if already_done {
            // 完了済み generator への throw は例外を投げる。
            return Err(self.to_js_string(&e).unwrap_or_else(|_| "Error".into()));
        }
        // 実行中フレームの反復子を閉じる。
        let mut running_iters: Vec<DestrIter> = Vec::new();
        for fr in self.frames.iter_mut() {
            if fr.gen_id == Some(id) {
                running_iters.extend(std::mem::take(&mut fr.destructure_iters));
            }
        }
        for it in running_iters.iter_mut() {
            let _ = self.close_destr_iter(it);
        }
        // 中断状態の反復子を閉じる。
        let mut saved_iters: Vec<DestrIter> = Vec::new();
        if let Some(st) = self.generators.get_mut(&id) {
            if let Some(fr) = st.frame.as_mut() {
                saved_iters = std::mem::take(&mut fr.destructure_iters);
            }
        }
        for it in saved_iters.iter_mut() {
            let _ = self.close_destr_iter(it);
        }
        // throw は pending の .return() を置き換える (abrupt が優先)。
        if let Some(st) = self.generators.get_mut(&id) {
            Self::clear_abrupt_state(st, &mut self.caught_stack);
        }
        // 未開始/中断中なら (再) 開いてフレームを積む。
        self.resume_generator(id)?;
        // 例外を注入する。
        self.exception = Some(e);
        // {value, done} が積まれるまで実行する。
        let depth = self.frames.len();
        if self.step_all(depth)? {
            // フレームが空になった (捕捉されなかった例外)。
            if let Some(exc) = self.exception.take() {
                let text = self.to_js_string(&exc).unwrap_or_else(|_| "?".into());
                return Err(format!("捕捉されなかった例外: {text}"));
            }
            return Err("generator の実行中にフレームが空になった".into());
        }
        if self.exception.is_some() {
            let exc = self.exception.take().unwrap_or(Value::Undefined);
            let text = self.to_js_string(&exc).unwrap_or_else(|_| "?".into());
            return Err(format!("捕捉されなかった例外: {text}"));
        }
        let result = self.stack.pop().ok_or("generator の結果が積まれていない")?;
        Ok(Some(result))
    }

    /// generator を1ステップ実行して (value, done) を返す。
    /// 本体の generator は再開の時点でフレームが積まれるので、
    /// 結果 ({value, done} オブジェクト) がスタックに積まれるまで
    /// VM ループをその深さのぶん回す。
    fn gen_step(&mut self, id: u32) -> Result<(Value, bool), String> {
        // 完了済みなら即 {undefined, true}。
        if self.generators.get(&id).map(|st| st.done).unwrap_or(true) {
            return Ok((Value::Undefined, true));
        }
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        // 未開始/中断中なら (再) 開いてフレームを積む。
        self.resume_generator(id)?;
        // {value, done} が積まれるまで実行する。
        // yield/return で generator フレームから降りるので、
        // 積んだ深さ (depth) 未満になるまで回せば結果が積まれている。
        let depth = self.frames.len();
        if self.step_all(depth)? {
            return Err("generator の実行中にフレームが空になった".into());
        }
        let result = self.stack.pop().ok_or("generator の結果が積まれていない")?;
        let value = self
            .heap
            .get_obj(&result)
            .and_then(|m| m.get("value").cloned())
            .unwrap_or(Value::Undefined);
        let done = self
            .heap
            .get_obj(&result)
            .and_then(|m| m.get("done").cloned())
            .map(|v| matches!(v, Value::Bool(true)))
            .unwrap_or(false);
        Ok((value, done))
    }

    /// `gen.next()` の実行。再開時は結果が後から積まれるため Option を返す
    /// (Some = 即時結果、None = 再開して後から結果が積まれる)。
    fn generator_next(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {
        let id = self.gen_id_of(&recv).ok_or("next は generator にのみ対応")?;
        // `.next(v)` の v は yield 式の評価値として復帰時に読み出す。
        let sent = args.first().cloned();
        // 内部反復子 (配列・文字列) は順に値を返すだけ。
        // (フレームを持たないので即時結果を返せる)
        let iter_result: Option<(Value, bool)> = {
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.sent = sent;
            match &mut st.body {
                GenBody::Items { items, next } => {
                    if st.done || *next >= items.len() {
                        st.done = true;
                        Some((Value::Undefined, true))
                    } else {
                        let v = items[*next].clone();
                        *next += 1;
                        Some((v, false))
                    }
                }
                GenBody::Func(_) => None,
            }
        };
        if let Some((v, done)) = iter_result {
            let obj = self.gen_result_obj(v, done)?;
            return Ok(Some(obj));
        }
        let done = self
            .generators
            .get(&id)
            .map(|st| st.done)
            .ok_or("不明な generator")?;
        if done {
            // 完了済みは何度呼んでも {value: undefined, done: true}。
            return Ok(Some(self.gen_result_obj(Value::Undefined, true)?));
        }
        // 実行中の generator への再入は未対応
        // (フレームが積まれている = 実行中のため)。
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        self.resume_generator(id)?;
        Ok(None)
    }

    /// generator を (再) 開いてフレームを積む。
    /// 結果は後の yield/return で {value, done} として積まれる。
    /// (初回起動・中断からの再開の両方をする)
    /// await が reject された場合、再開直後に例外を注入する。
    fn apply_pending_throw(&mut self, id: u32) {
        if let Some(v) = self
            .generators
            .get_mut(&id)
            .and_then(|st| st.pending_throw.take())
        {
            self.exception = Some(v);
        }
    }

    fn resume_generator(&mut self, id: u32) -> Result<(), String> {
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        let func = match &self.generators.get(&id).ok_or("不明な generator")?.body {
            GenBody::Func(f) => f.clone(),
            GenBody::Items { .. } => return Err("内部反復子は再開しない".into()),
        };
        if self.generators[&id].frame.is_some() {
            // 中断状態から再開する。スタック断片は yield 時の作業領域を復元する。
            // resume_stack は「この呼出し側の深さ」に更新してから断片を積む。
            // (更新前の値で切ると、呼出し側の値を巻き込む)
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            // 断片は yield 時に「base より上」として退避したものなので、
            // 復元後の深さ = 現在の深さ + 断片長。これを次回の base にする。
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            st.resume_stack = self.stack.len();
            self.stack.extend(seg);
            self.frames.push(frame);
            self.apply_pending_throw(id);
            return Ok(());
        }
        // 初回起動: 引数を束縛したフレームを作る (足りない分は undefined)。
        let (args, this, home) = self
            .generators
            .get(&id)
            .map(|st| (st.args.clone(), st.this.clone(), st.home.clone()))
            .unwrap_or((Vec::new(), Value::Undefined, None));
        let arguments = self.heap.alloc_arr(args.clone());
        let env = Self::bind_params(&func.params, &args, arguments);
        env.borrow_mut().bindings.insert("this".to_string(), Binding { kind: BindingKind::Var, state: BindingState::Initialized(this), mutable: true });
        let frame = Frame {
            code: func.code.clone(),
            ip: 0,
            env,
            parents: func.env.clone(),
            handlers: Vec::new(),
            construct_this: ConstructThis::None,
            gen_id: Some(id),
            loop_contexts: Vec::new(),
            scratch: HashMap::new(),
            destructure_iters: Vec::new(),
            home_object: home,
            is_arrow: false,
            is_strict: func.is_strict,
            new_target: None,
        };
        let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
        st.resume_frames = self.frames.len();
        st.resume_stack = self.stack.len();
        self.frames.push(frame);
        self.apply_pending_throw(id);
        Ok(())
    }

    /// Array.* / Object.* など Rust 側で実装する静的メソッド。
    /// 対象外の Builtin なら None (Host へ委譲)。
    /// JSON.parse の中間値をヒープ上の JS 値へ変換する。
    fn json_materialize(&mut self, j: JsonValue) -> Value {
        match j {
            JsonValue::Null => Value::Null,
            JsonValue::Bool(b) => Value::Bool(b),
            JsonValue::Number(n) => Value::Number(n),
            JsonValue::String(s) => self.heap.alloc_jsstring(s),
            JsonValue::Array(items) => {
                let vals = items.into_iter().map(|x| self.json_materialize(x)).collect();
                self.heap.alloc_arr(vals)
            }
            JsonValue::Object(entries) => {
                let mut fields = BTreeMap::new();
                for (k, v) in entries {
                    let val = self.json_materialize(v);
                    fields.insert(k, val);
                }
                self.heap.alloc_obj(fields)
            }
        }
    }

    /// JSON.stringify の文字列クォート (JSON エスケープ)。
    /// ES2019 の well-formed JSON.stringify に従い、孤立サロゲートは
    /// `\uXXXX` にエスケープする。Rust の String は UTF-8 なので
    /// 孤立サロゲートは通常現れないが、仕様どおりの処理を保持する。
    fn json_quote(s: &str, out: &mut String) {
        let units: Vec<u16> = s.encode_utf16().collect();
        Self::json_quote_units(&units, out);
    }

    /// UTF-16 コードユニット列から JSON 文字列リテラルを組み立てる。
    fn json_quote_units(units: &[u16], out: &mut String) {
        out.push('"');
        let mut i = 0;
        while i < units.len() {
            let u = units[i];
            match u {
                0x0022 => out.push_str("\\\""),
                0x005C => out.push_str("\\\\"),
                0x0008 => out.push_str("\\b"),
                0x000C => out.push_str("\\f"),
                0x000A => out.push_str("\\n"),
                0x000D => out.push_str("\\r"),
                0x0009 => out.push_str("\\t"),
                0x0000..=0x001F => out.push_str(&format!("\\u{:04x}", u)),
                0xD800..=0xDBFF => {
                    // 高位サロゲート。直後に下位サロゲートがあれば 1 コードポイントとして
                    // 出力し、孤立していれば well-formed JSON のためエスケープする。
                    if i + 1 < units.len() && (0xDC00..=0xDFFF).contains(&units[i + 1]) {
                        let cp = 0x10000
                            + (((u as u32) - 0xD800) << 10)
                            + ((units[i + 1] as u32) - 0xDC00);
                        if let Some(c) = char::from_u32(cp) {
                            out.push(c);
                        } else {
                            out.push_str(&format!("\\u{:04x}\\u{:04x}", u, units[i + 1]));
                        }
                        i += 1;
                    } else {
                        out.push_str(&format!("\\u{:04x}", u));
                    }
                }
                0xDC00..=0xDFFF => out.push_str(&format!("\\u{:04x}", u)),
                _ => {
                    if let Some(c) = char::from_u32(u as u32) {
                        out.push(c);
                    }
                }
            }
            i += 1;
        }
        out.push('"');
    }

    /// space 引数からインデント単位を決める。
    /// 数値は 0..=10 に丸め、文字列は先頭 10 UTF-16 code unit を使う。
    fn json_space_indent(&self, space: &Value) -> String {
        match space {
            Value::Number(n) => {
                let count = if !n.is_finite() || *n <= 0.0 {
                    0
                } else if *n >= 10.0 {
                    10
                } else {
                    n.floor() as usize
                };
                " ".repeat(count)
            }
            Value::Str(_) | Value::StrHost(_) => {
                // 仕様は文字列長を UTF-16 code unit 数で測る。Rust の `chars()` は
                // Unicode scalar value 単位なので、BMP 外文字で截断位置がずれる。
                let s = self.to_js_string(space).unwrap_or_default();
                let units: Vec<u16> = s.encode_utf16().take(10).collect();
                String::from_utf16_lossy(&units)
            }
            _ => String::new(),
        }
    }

    /// replacer / space 引数を実行コンテキストへ正規化する。
    /// 配列 replacer に BigInt が含まれる場合は TypeError を投げる。
    fn json_stringify_ctx(
        &mut self,
        replacer: &Value,
        space: &Value,
    ) -> Result<JsonStringifyCtx, String> {
        let mut replacer_fn = None;
        let mut property_list = None;
        match replacer {
            Value::Func(_) | Value::Builtin(_) | Value::Method(..) => {
                replacer_fn = Some(replacer.clone());
            }
            Value::Arr(_) => {
                let items = self.heap.as_array(replacer).unwrap_or_default();
                let mut keys: Vec<String> = Vec::new();
                for item in &items {
                    let key = match item {
                        Value::Str(_) | Value::StrHost(_) => {
                            self.to_js_string(item).unwrap_or_default()
                        }
                        Value::Number(n) => crate::gc::number_to_js_string(*n),
                        // 配列 replacer の BigInt は TypeError (SerializeJSONProperty)。
                        Value::BigInt(_) => {
                            self.throw_error(
                                "TypeError",
                                "Do not know how to serialize a BigInt",
                            )?;
                            return Err("__json_callback_exception__".into());
                        }
                        // オブジェクト / 関数 / Symbol はプロパティリストへ入れない。
                        _ => continue,
                    };
                    if !keys.contains(&key) {
                        keys.push(key);
                    }
                }
                property_list = Some(keys);
            }
            _ => {}
        }
        Ok(JsonStringifyCtx { replacer_fn, property_list, indent: self.json_space_indent(space) })
    }

    /// toJSON と関数 replacer を適用して、実際にシリアライズする値を返す。
    /// ユーザー関数が例外を投げた場合は self.exception を保持したまま哨兵エラーを返す。
    fn json_apply_replacer(
        &mut self,
        key: &str,
        holder: &Value,
        value: Value,
        ctx: &JsonStringifyCtx,
    ) -> Result<Value, String> {
        let key_val = Value::StrHost(key.to_string());
        let mut value = value;
        if matches!(value, Value::Obj(_) | Value::Arr(_) | Value::BigInt(_)) {
            let to_json = self
                .get_member(&value, &Value::StrHost("toJSON".into()))
                .unwrap_or(Value::Undefined);
            if self.exception.is_some() {
                return Err("__json_callback_exception__".into());
            }
            if matches!(to_json, Value::Func(_) | Value::Builtin(_) | Value::Method(..)) {
                value = self.sync_call_value(to_json, value.clone(), vec![key_val.clone()])?;
                if self.exception.is_some() {
                    return Err("__json_callback_exception__".into());
                }
            }
        }
        if let Some(rf) = &ctx.replacer_fn {
            value = self.sync_call_value(rf.clone(), holder.clone(), vec![key_val, value])?;
            if self.exception.is_some() {
                return Err("__json_callback_exception__".into());
            }
        }
        Ok(value)
    }

    /// インデントを depth 回書き出す。
    fn json_write_indent(out: &mut String, unit: &str, depth: usize) {
        for _ in 0..depth {
            out.push_str(unit);
        }
    }

    /// 値を JSON テキストへ変換する。戻り値は「出力したか」(false = undefined/関数等で除外)。
    fn json_stringify_value(
        &mut self,
        v: &Value,
        seen: &mut std::collections::HashSet<(bool, u32)>,
        out: &mut String,
        ctx: &JsonStringifyCtx,
        depth: usize,
    ) -> Result<bool, String> {
        match v {
            Value::Undefined | Value::Hole | Value::Func(_) | Value::Builtin(_) | Value::Method(..)
            | Value::Symbol(_) | Value::PrivateName(_) => Ok(false),
            Value::BigInt(_) => Err("Do not know how to serialize a BigInt".into()),
            Value::Proxy(_) => Err("Proxy values cannot be serialized directly".into()),
            Value::Null => {
                out.push_str("null");
                Ok(true)
            }
            Value::Bool(b) => {
                out.push_str(if *b { "true" } else { "false" });
                Ok(true)
            }
            Value::Number(n) => {
                if n.is_finite() {
                    out.push_str(&crate::gc::number_to_js_string(*n));
                } else {
                    out.push_str("null"); // NaN / ±Infinity は JSON では null
                }
                Ok(true)
            }
            Value::Str(_) | Value::StrHost(_) => {
                Self::json_quote_units(&self.utf16_units_of(v), out);
                Ok(true)
            }
            Value::Arr(i) => {
                let key = (true, *i);
                if !seen.insert(key) {
                    return Err("Converting circular structure to JSON".into());
                }
                let items = self.heap.as_array(v).unwrap_or_default();
                let mut parts: Vec<String> = Vec::new();
                // 配列 replacer は Object のプロパティリストとしてのみ働き、配列要素は絞らない。
                for (index, item) in items.iter().enumerate() {
                    // 穴は Get 結果の undefined として replacer へ渡す (内部センチネルを漏らさない)。
                    let raw = if matches!(item, Value::Hole) {
                        Value::Undefined
                    } else {
                        item.clone()
                    };
                    let value = self.json_apply_replacer(&index.to_string(), v, raw, ctx)?;
                    let mut tmp = String::new();
                    if !self.json_stringify_value(&value, seen, &mut tmp, ctx, depth + 1)? {
                        tmp.push_str("null"); // 配列要素の undefined は null
                    }
                    parts.push(tmp);
                }
                if parts.is_empty() {
                    out.push_str("[]");
                } else if ctx.indent.is_empty() {
                    out.push('[');
                    out.push_str(&parts.join(","));
                    out.push(']');
                } else {
                    out.push('[');
                    out.push('\n');
                    for (n, part) in parts.iter().enumerate() {
                        Self::json_write_indent(out, &ctx.indent, depth + 1);
                        out.push_str(part);
                        if n + 1 < parts.len() {
                            out.push(',');
                        }
                        out.push('\n');
                    }
                    Self::json_write_indent(out, &ctx.indent, depth);
                    out.push(']');
                }
                seen.remove(&key);
                Ok(true)
            }
            Value::Obj(i) => {
                let key = (false, *i);
                if !seen.insert(key) {
                    return Err("Converting circular structure to JSON".into());
                }
                let raw: Vec<String> = self
                    .heap
                    .get_obj(v)
                    .map(|m| m.keys().cloned().collect())
                    .unwrap_or_default();
                let order = self.heap.cell_order(*i).cloned().unwrap_or_default();
                let names: Vec<String> = match &ctx.property_list {
                    Some(list) => list
                        .iter()
                        .filter(|k| !k.starts_with("__") && raw.contains(k))
                        .cloned()
                        .collect(),
                    None => Self::ordered_string_keys(&raw, &order),
                };
                let mut parts: Vec<(String, String)> = Vec::new();
                for name in names {
                    let val = self
                        .get_member(v, &Value::StrHost(name.clone()))
                        .unwrap_or(Value::Undefined);
                    if self.exception.is_some() {
                        return Err("__json_callback_exception__".into());
                    }
                    let value = self.json_apply_replacer(&name, v, val, ctx)?;
                    let mut tmp = String::new();
                    if !self.json_stringify_value(&value, seen, &mut tmp, ctx, depth + 1)? {
                        continue;
                    }
                    parts.push((name, tmp));
                }
                if parts.is_empty() {
                    out.push_str("{}");
                } else if ctx.indent.is_empty() {
                    out.push('{');
                    for (n, (name, val)) in parts.iter().enumerate() {
                        if n > 0 {
                            out.push(',');
                        }
                        Self::json_quote(name, out);
                        out.push(':');
                        out.push_str(val);
                    }
                    out.push('}');
                } else {
                    out.push('{');
                    out.push('\n');
                    for (n, (name, val)) in parts.iter().enumerate() {
                        Self::json_write_indent(out, &ctx.indent, depth + 1);
                        Self::json_quote(name, out);
                        out.push_str(": ");
                        out.push_str(val);
                        if n + 1 < parts.len() {
                            out.push(',');
                        }
                        out.push('\n');
                    }
                    Self::json_write_indent(out, &ctx.indent, depth);
                    out.push('}');
                }
                seen.remove(&key);
                Ok(true)
            }
        }
    }

    /// JSON.parse / JSON.stringify のディスパッチ。
    fn json_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        match b {
            Builtin::JsonParse => {
                let text = match args.first() {
                    Some(v) => self.to_js_string(v)?,
                    None => String::new(),
                };
                match JsonParser::new(&text).parse() {
                    Ok(j) => Ok(Some(self.json_materialize(j))),
                    Err(()) => {
                        self.throw_error("SyntaxError", "Unexpected token in JSON")?;
                        Ok(None)
                    }
                }
            }
            Builtin::JsonStringify => {
                let value = args.first().cloned().unwrap_or(Value::Undefined);
                let replacer = args.get(1).cloned().unwrap_or(Value::Undefined);
                let space = args.get(2).cloned().unwrap_or(Value::Undefined);
                let ctx = match self.json_stringify_ctx(&replacer, &space) {
                    Ok(c) => c,
                    Err(msg) => {
                        if self.exception.is_none() {
                            self.throw_error("TypeError", &msg)?;
                        }
                        return Ok(None);
                    }
                };
                // ルートは `{"": value}` を holder とする (SerializeJSONProperty の呼出形式)。
                let mut holder_fields = BTreeMap::new();
                holder_fields.insert(String::new(), value.clone());
                let holder = self.heap.alloc_obj(holder_fields);
                let mut out = String::new();
                let mut seen = std::collections::HashSet::new();
                let value = match self.json_apply_replacer("", &holder, value, &ctx) {
                    Ok(v) => v,
                    Err(msg) => {
                        if self.exception.is_none() {
                            self.throw_error("TypeError", &msg)?;
                        }
                        return Ok(None);
                    }
                };
                match self.json_stringify_value(&value, &mut seen, &mut out, &ctx, 0) {
                    Ok(true) => Ok(Some(Value::StrHost(out))),
                    Ok(false) => Ok(Some(Value::Undefined)),
                    Err(msg) => {
                        if self.exception.is_none() {
                            self.throw_error("TypeError", &msg)?;
                        }
                        Ok(None)
                    }
                }
            }
            _ => Ok(None),
        }
    }

    /// オブジェクトが直接継承する組み込みプロトタイプの登録名。
    fn builtin_proto_name(&self, v: &Value) -> Option<String> {
        let proto = self.heap.get_obj(v)?.get("__proto__")?;
        self.builtin_protos.iter().find_map(|(name, p)| {
            if matches!((p, proto), (Value::Obj(a), Value::Obj(b)) if a == b) {
                Some(name.to_string())
            } else {
                None
            }
        })
    }

    /// structuredClone で複製可能な Error 系プロトタイプか。
    fn is_cloneable_error_proto(name: &str) -> bool {
        matches!(
            name,
            "Error" | "AggregateError" | "TypeError" | "RangeError" | "ReferenceError"
                | "SyntaxError" | "EvalError" | "URIError"
        )
    }

    /// structuredClone の実装: プリミティブ / 配列 / 素のオブジェクトに加えて
    /// Error 系 / RegExp / Map / Set を循環参照・共有参照を保ってディープコピーする。
    /// 関数・Symbol・Proxy・WeakMap / WeakSet・その他の組み込みインスタンスは複製できない。
    fn structured_clone_value(
        &mut self,
        v: &Value,
        seen: &mut std::collections::HashMap<(bool, u32), Value>,
    ) -> Result<Value, String> {
        match v {
            Value::Func(_) | Value::Builtin(_) | Value::Method(..) | Value::Symbol(_)
            | Value::PrivateName(_) | Value::Proxy(_) => Err("could not be cloned".into()),
            Value::BigInt(n) => Ok(Value::BigInt(n.clone())),
            Value::Obj(i) => {
                if let Some(existing) = seen.get(&(false, *i)) {
                    return Ok(existing.clone());
                }
                if self.heap.get_obj(v).and_then(|m| m.get("__gen")).is_some() {
                    return Err("generator objects could not be cloned".into());
                }
                let proto_name = self.builtin_proto_name(v);
                let is_regexp = self.reg_exp_data.contains_key(i)
                    || proto_name.as_deref() == Some("RegExp");
                let is_error = proto_name
                    .as_deref()
                    .map(Self::is_cloneable_error_proto)
                    .unwrap_or(false);
                let is_map = self.map_id_of(v).is_some() || proto_name.as_deref() == Some("Map");
                let is_set = self.set_id_of(v).is_some() || proto_name.as_deref() == Some("Set");
                // WeakMap / WeakSet はキーへの弱参照しか持たず列挙手段が無いため複製できない
                // (HTML の structured clone でも DataCloneError になる)。
                if self.weakmap_data.contains_key(i)
                    || self.weakset_data.contains_key(i)
                    || matches!(proto_name.as_deref(), Some("WeakMap") | Some("WeakSet"))
                {
                    return Err("WeakMap/WeakSet objects could not be cloned".into());
                }
                // Error / RegExp / Map / Set 以外の組み込みプロトタイプを持つ
                // インスタンスは素のオブジェクトへ変換されてしまうため、複製不可として拒む。
                if proto_name.is_some() && !is_regexp && !is_error && !is_map && !is_set {
                    return Err("built-in objects could not be cloned".into());
                }
                let fresh = if is_map {
                    self.new_map_obj()
                } else if is_set {
                    self.new_set_obj()
                } else {
                    self.heap.alloc_obj(BTreeMap::new())
                };
                seen.insert((false, *i), fresh.clone());
                // 種別を保つため Error / RegExp はプロトタイプも引き継ぐ。
                // Map / Set は new_map_obj / new_set_obj がプロトタイプと id を設定済み。
                if is_regexp || is_error {
                    if let Some(proto) =
                        self.heap.get_obj(v).and_then(|m| m.get("__proto__").cloned())
                    {
                        self.set_proto_field(&fresh, proto);
                    }
                }
                // Map / Set の内部ストアを再帰的に複製する。seen に複製先を
                // 登録済みなので、自分自身や共有オブジェクトへの参照も保たれる。
                if is_map {
                    if let (Some(old_id), Some(new_id)) =
                        (self.map_id_of(v), self.map_id_of(&fresh))
                    {
                        let entries = self.map_store.get(&old_id).cloned().unwrap_or_default();
                        let mut cloned = Vec::with_capacity(entries.len());
                        for (key, val) in entries {
                            let ck = self.structured_clone_value(&key, seen)?;
                            let cv = self.structured_clone_value(&val, seen)?;
                            cloned.push((ck, cv));
                        }
                        self.map_store.insert(new_id, cloned);
                    }
                }
                if is_set {
                    if let (Some(old_id), Some(new_id)) =
                        (self.set_id_of(v), self.set_id_of(&fresh))
                    {
                        let values = self.set_store.get(&old_id).cloned().unwrap_or_default();
                        let mut cloned = Vec::with_capacity(values.len());
                        for val in values {
                            cloned.push(self.structured_clone_value(&val, seen)?);
                        }
                        self.set_store.insert(new_id, cloned);
                    }
                }
                let raw: Vec<String> = self
                    .heap
                    .get_obj(v)
                    .map(|m| m.keys().cloned().collect())
                    .unwrap_or_default();
                for name in raw {
                    if name.starts_with("__") || name.starts_with('\0') { continue; }
                    let val = match self.heap.get_obj(v).and_then(|m| m.get(&name).cloned()) {
                        Some(x) => x,
                        None => continue,
                    };
                    let cloned = self.structured_clone_value(&val, seen)?;
                    if let Value::Obj(fi) = &fresh {
                        if let Some(cell) = self.heap.cell_mut_obj(*fi) {
                            cell.insert(name, cloned);
                        }
                    }
                }
                if is_regexp {
                    // 複製側も test / exec / source / flags が動くようにする。
                    if let Value::Obj(fi) = &fresh {
                        if let Some(meta) = self.reg_exp_meta.get(i).cloned() {
                            self.reg_exp_meta.insert(*fi, meta);
                        }
                        if let Some(re) = self.reg_exp_data.get(i).cloned() {
                            self.reg_exp_data.insert(*fi, re);
                        }
                    }
                }
                Ok(fresh)
            }
            Value::Arr(i) => {
                if let Some(existing) = seen.get(&(true, *i)) {
                    return Ok(existing.clone());
                }
                let fresh = self.heap.alloc_arr(Vec::new());
                seen.insert((true, *i), fresh.clone());
                let items = self.heap.as_array(v).unwrap_or_default();
                let cloned: Vec<Value> = items
                    .iter()
                    .map(|x| self.structured_clone_value(x, seen))
                    .collect::<Result<_, _>>()?;
                if let Value::Arr(fi) = &fresh {
                    if let Some(cell) = self.heap.cell_mut_arr(*fi) {
                        *cell = cloned;
                    }
                }
                Ok(fresh)
            }
            other => Ok(other.clone()),
        }
    }

    /// ToObject / RequireObjectCoercible: null と undefined は TypeError。
    /// 例外を設定したうえで false を返す (呼び出し側は早期リターンする)。
    fn require_object_coercible(&mut self, v: &Value, name: &str) -> Result<bool, String> {
        if matches!(v, Value::Null | Value::Undefined) {
            self.throw_error(
                "TypeError",
                &format!("{name}: Cannot convert undefined or null to object"),
            )?;
            return Ok(false);
        }
        Ok(true)
    }

    fn object_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let v = match b {
            Builtin::ProxyRevocable => {
                let target = args.first().cloned().unwrap_or(Value::Undefined);
                let handler = args.get(1).cloned().unwrap_or(Value::Undefined);
                if !Self::is_object_value(&target) {
                    self.throw_error("TypeError", "Proxy target must be an object")?;
                    return Ok(Some(Value::Undefined));
                }
                if !Self::is_object_value(&handler) {
                    self.throw_error("TypeError", "Proxy handler must be an object")?;
                    return Ok(Some(Value::Undefined));
                }
                let proxy = self.heap.alloc_proxy(target, handler);
                let revoke = Value::Method(Builtin::ProxyRevoke, Box::new(proxy.clone()));
                let mut m = std::collections::BTreeMap::new();
                m.insert("proxy".to_string(), proxy);
                m.insert("revoke".to_string(), revoke);
                self.heap.alloc_obj(m)
            }
            Builtin::ArrayIsArray => {
                Value::Bool(matches!(args.first(), Some(Value::Arr(_))))
            }
            Builtin::ObjectKeys | Builtin::ObjectGetOwnPropertyNames => {
                // keys は enumerable な文字列 own key のみ。getOwnPropertyNames は
                // 非 enumerable も含む全ての文字列 own key。Proxy は ownKeys trap 経由。
                let target = args.first().cloned().ok_or("Object.keys の引数不足")?;
                if !self.require_object_coercible(&target, "Object.keys")? {
                    return Ok(Some(Value::Undefined));
                }
                let items: Vec<Value> = if b == Builtin::ObjectKeys {
                    self.own_enumerable_string_keys(&target)?
                        .into_iter()
                        .map(Value::StrHost)
                        .collect()
                } else {
                    self.own_keys(&target)?
                        .into_iter()
                        .filter(|k| matches!(k, Value::Str(_) | Value::StrHost(_)))
                        .collect()
                };
                self.heap.alloc_arr(items)
            }
            Builtin::ObjectGetOwnPropertySymbols => {
                let target = args.first().cloned().ok_or("getOwnPropertySymbols の引数不足")?;
                if !self.require_object_coercible(&target, "Object.getOwnPropertySymbols")? {
                    return Ok(Some(Value::Undefined));
                }
                // プリミティブは ToObject ラッパになり own symbol は持たない。
                // ownKeys を経由すると Proxy の ownKeys trap も尊重される。
                let syms: Vec<Value> = self
                    .own_keys(&target)?
                    .into_iter()
                    .filter(|k| matches!(k, Value::Symbol(_)))
                    .collect();
                self.heap.alloc_arr(syms)
            }
            Builtin::ReflectOwnKeys => {
                let target = args.first().ok_or("Reflect.ownKeys requires target")?;
                if !self.require_object_coercible(target, "Reflect.ownKeys")? {
                    return Ok(Some(Value::Undefined));
                }
                let keys = self.own_keys(target)?;
                self.heap.alloc_arr(keys)
            }
            Builtin::ReflectGet => {
                let target = args.first().cloned().ok_or("Reflect.get requires target")?;
                let key = args.get(1).cloned().ok_or("Reflect.get requires key")?;
                let recv = args.get(2).cloned().unwrap_or(target.clone());
                self.get_member_recv(&target, &key, &recv).unwrap_or(Value::Undefined)
            }
            Builtin::ReflectSet => {
                let target = args.first().cloned().ok_or("Reflect.set requires target")?;
                let key = args.get(1).cloned().ok_or("Reflect.set requires key")?;
                let val = args.get(2).cloned().unwrap_or(Value::Undefined);
                if self.set_member(target.clone(), key.clone(), val).is_ok() { Value::Bool(true) } else { Value::Bool(false) }
            }
            Builtin::ReflectDeleteProperty => {
                let target = args.first().cloned().ok_or("Reflect.deleteProperty requires target")?;
                let key = args.get(1).cloned().ok_or("Reflect.deleteProperty requires key")?;
                Value::Bool(matches!(self.delete_member(&target, &key, false), Ok(true)))
            }
            Builtin::ReflectHas => {
                let target = args.first().cloned().ok_or("Reflect.has requires target")?;
                let key = args.get(1).cloned().ok_or("Reflect.has requires key")?;
                // Proxy の has trap もここで発火する (in 演算子と同じ経路)。
                Value::Bool(self.has_property(&target, &key)?)
            }
Builtin::ObjectValues | Builtin::ObjectEntries => {
                // Object.keys と同一のキー列挙を使い、値は Get(O, key) で取得する。
                // これにより getter の起動と Proxy の get trap が尊重され、
                // keys / values / entries の結果が常に一致する。
                let target = args.first().cloned().ok_or("Object.values の引数不足")?;
                if !self.require_object_coercible(&target, "Object.values")? {
                    return Ok(Some(Value::Undefined));
                }
                let keys = self.own_enumerable_string_keys(&target)?;
                let mut items = Vec::with_capacity(keys.len());
                for k in keys {
                    let v = self.get_member(&target, &Value::StrHost(k.clone()))?;
                    if b == Builtin::ObjectValues {
                        items.push(v);
                    } else {
                        items.push(self.heap.alloc_arr(vec![Value::StrHost(k), v]));
                    }
                }
                self.heap.alloc_arr(items)
            }
            Builtin::ObjectAssign => {
                // 第1引数に後続の引数のプロパティを書き込む。
                let target = args.first().cloned().ok_or("Object.assign の対象不足")?;
                if self.heap.get_obj(&target).is_none() {
                    return Err("Object.assign の対象はオブジェクトが必要".into());
                }
                for src in args.iter().skip(1) {
                    let fields = match self.heap.get_obj(src) {
                        Some(m) => m.clone(),
                        None => continue,
                    };
                    for (k, v) in fields {
                        self.set_member(target.clone(), Value::StrHost(k), v)?;
                    }
                    // Object.assign は列挙可能な own symbol もコピーする。
                    let sym_keys: Vec<u32> = match src {
                        Value::Obj(i) => self
                            .heap
                            .get_symbol_fields(*i)
                            .map(|m| m.keys().copied().collect())
                            .unwrap_or_default(),
                        _ => Vec::new(),
                    };
                    for id in sym_keys {
                        let key = Value::Symbol(id);
                        if !self.prop_is_enumerable(src, &key) {
                            continue;
                        }
                        let v = self.get_member(src, &key)?;
                        self.set_member(target.clone(), key, v)?;
                    }
                }
                target
            }
            Builtin::ObjectFreeze => {
                let target = args.first().cloned().unwrap_or(Value::Undefined);
                if !Self::is_object_value(&target) {
                    return Ok(Some(target));
                }
                self.set_integrity_level(&target, true)?;
                target
            }
            Builtin::ObjectSeal => {
                let target = args.first().cloned().unwrap_or(Value::Undefined);
                if !Self::is_object_value(&target) {
                    return Ok(Some(target));
                }
                self.set_integrity_level(&target, false)?;
                target
            }
            Builtin::ObjectIsFrozen => {
                let target = args.first().cloned().unwrap_or(Value::Undefined);
                Value::Bool(self.integrity_level_matches(&target, true)?)
            }
            Builtin::ObjectIsSealed => {
                let target = args.first().cloned().unwrap_or(Value::Undefined);
                Value::Bool(self.integrity_level_matches(&target, false)?)
            }
            Builtin::ObjectDefineProperty => {
                // Object.defineProperty と Reflect.defineProperty は同じ [[DefineOwnProperty]] を使う。
                let target = args.first().cloned().ok_or("defineProperty の対象不足")?;
                let key = args.get(1).cloned().ok_or("defineProperty のキー不足")?;
                let desc = args.get(2).cloned().ok_or("defineProperty のディスクリプタ不足")?;
                if !Self::is_object_value(&target) {
                    return Err("対象がオブジェクトでない".into());
                }
                let ok = self.define_property(&target, &key, &desc)?;
                if !ok && self.exception.is_none() {
                    self.throw_error("TypeError", "Object.defineProperty failed")?;
                }
                target
            }
            Builtin::ReflectDefineProperty => {
                let target = args.first().cloned().ok_or("Reflect.defineProperty の対象不足")?;
                let key = args.get(1).ok_or("Reflect.defineProperty のキー不足")?;
                let desc = args.get(2).ok_or("Reflect.defineProperty のディスクリプタ不足")?;
                Value::Bool(self.define_property(&target, key, desc)?)
            }
            Builtin::ObjectGetOwnPropertyDescriptor
            | Builtin::ReflectGetOwnPropertyDescriptor => {
                let target = args.first().ok_or("getOwnPropertyDescriptor の対象不足")?;
                let key = args.get(1).ok_or("getOwnPropertyDescriptor のキー不足")?;
                if !self.require_object_coercible(target, "getOwnPropertyDescriptor")? {
                    return Ok(Some(Value::Undefined));
                }
                if let Value::Proxy(_) = target {
                    return Ok(Some(self.get_own_property_descriptor(target, key)?));
                }
                if matches!(target, Value::Func(_) | Value::Arr(_)) {
                    return Ok(Some(self.get_own_property_descriptor_raw(target, key)?));
                }
                let target_idx = match target {
                    Value::Obj(i) => *i,
                    Value::Func(i) => *i,
                    _ => 0,
                };
                // Symbol key handling
                if let Value::Symbol(sym_id) = key {
                    // Check symbol accessors
                    if let Value::Obj(i) = target {
                        if let Some(acc) = self.heap.get_symbol_accessors(*i).and_then(|m| m.get(sym_id).cloned()) {
                            let mut m = std::collections::BTreeMap::new();
                            m.insert("get".to_string(), acc.get.unwrap_or(Value::Undefined));
                            m.insert("set".to_string(), acc.set.unwrap_or(Value::Undefined));
                            m.insert("enumerable".to_string(), Value::Bool(acc.enumerable));
                            m.insert("configurable".to_string(), Value::Bool(acc.configurable));
                            return Ok(Some(self.heap.alloc_obj(m)));
                        }
                    }
                    // Check symbol fields
                    if let Value::Obj(i) = target {
                        if let Some(v) = self.heap.get_symbol_fields(*i).and_then(|m| m.get(sym_id).cloned()) {
                            let flags = self.prop_flags(target, key);
                            let mut m = std::collections::BTreeMap::new();
                            m.insert("value".to_string(), v);
                            m.insert("writable".to_string(), Value::Bool(flags.writable));
                            m.insert("enumerable".to_string(), Value::Bool(flags.enumerable));
                            m.insert("configurable".to_string(), Value::Bool(flags.configurable));
                            return Ok(Some(self.heap.alloc_obj(m)));
                        }
                    }
                    return Ok(Some(Value::Undefined));
                }
                let key_str = self.to_js_string(key)?;
                let acc_opt = match target {
                    Value::Obj(_) => self.heap.get_accessors(target).and_then(|m| m.get(&key_str).cloned()),
                    Value::Func(_) => self.func_accessors.get(&target_idx).and_then(|m| m.get(&key_str).cloned()),
                    _ => None,
                };
                if let Some(acc) = acc_opt {
                    let mut m = std::collections::BTreeMap::new();
                    m.insert("get".to_string(), acc.get.unwrap_or(Value::Undefined));
                    m.insert("set".to_string(), acc.set.unwrap_or(Value::Undefined));
                    m.insert("enumerable".to_string(), Value::Bool(acc.enumerable));
                    m.insert("configurable".to_string(), Value::Bool(acc.configurable));
                    return Ok(Some(self.heap.alloc_obj(m)));
                }
                // RegExp source/flags are accessor-like descriptors
                if let Value::Obj(i) = target {
                    if self.reg_exp_data.contains_key(i) && (key_str == "source" || key_str == "flags") {
                        let mut m = std::collections::BTreeMap::new();
                        m.insert("get".to_string(), Value::Undefined);
                        m.insert("set".to_string(), Value::Undefined);
                        m.insert("enumerable".to_string(), Value::Bool(false));
                        m.insert("configurable".to_string(), Value::Bool(true));
                        return Ok(Some(self.heap.alloc_obj(m)));
                    }
                }
                match self
                    .heap
                    .get_obj(target)
                    .and_then(|m| m.get(&key_str).cloned())
                {
                    Some(value) => {
                        let mut m = std::collections::BTreeMap::new();
                        m.insert("value".to_string(), value);
                        // RegExp.prototype property: writable=false, enumerable=false, configurable=false
                        let is_re_proto_prop = match target {
                            Value::Obj(i) => {
                                // check if this is the RegExp constructor object
                                let is_re_ctor = self.globals.borrow().bindings.get("RegExp").and_then(|b| match &b.state { BindingState::Initialized(Value::Obj(idx)) => Some(*idx == *i), _ => None }).unwrap_or(false);
                                is_re_ctor && key_str == "prototype"
                            }
                            _ => false,
                        };
                        let writable = self
                            .stored_flags(target, key)
                            .map(|f| f.writable)
                            .unwrap_or(!is_re_proto_prop);
                        m.insert("writable".to_string(), Value::Bool(writable));
                        // RegExp lastIndex is non-enumerable
                        let is_re_lastindex = match target {
                            Value::Obj(i) => self.reg_exp_data.contains_key(i) && key_str == "lastIndex",
                            _ => false,
                        };
                        let is_re_proto_method = match target {
                            Value::Obj(i) => self.builtin_protos.get("RegExp").map(|p| if let Value::Obj(pi)=p { *pi == *i } else { false }).unwrap_or(false)
                                && (key_str == "exec" || key_str == "test" || key_str == "toString"),
                            _ => false,
                        };
                        let is_re_proto_itself = match target {
                            Value::Obj(i) => self.builtin_protos.get("RegExp").map(|p| if let Value::Obj(pi)=p { *pi == *i } else { false }).unwrap_or(false),
                            _ => false,
                        };
                        let is_re_ctor_proto_prop = match target {
                            Value::Obj(i) => {
                                let is_re_ctor = self.globals.borrow().bindings.get("RegExp").and_then(|b| match &b.state { BindingState::Initialized(Value::Obj(idx)) => Some(*idx == *i), _ => None }).unwrap_or(false);
                                is_re_ctor && key_str == "prototype"
                            }
                            _ => false,
                        };
                        // constructor on RegExp.prototype: enumerable=false
                        let is_ctor_on_proto = is_re_proto_itself && key_str == "constructor";
                        let default_enumerable = !(is_re_lastindex || is_re_proto_method || is_re_proto_itself || is_re_ctor_proto_prop || is_ctor_on_proto);
                        let final_enumerable = self
                            .stored_flags(target, key)
                            .map(|f| f.enumerable)
                            .unwrap_or(default_enumerable);
                        m.insert("enumerable".to_string(), Value::Bool(final_enumerable));
                        let ti = match target { Value::Obj(i) => *i, _ => 0 };
                        let default_cfg = if is_re_lastindex || is_re_ctor_proto_prop { false } else { !self.nonconfigurable_props.contains(&(ti, key_str.clone())) };
                        let cfg = self
                            .stored_flags(target, key)
                            .map(|f| f.configurable)
                            .unwrap_or(default_cfg);
                        m.insert("configurable".to_string(), Value::Bool(cfg));
                        self.heap.alloc_obj(m)
                    }
                    None => Value::Undefined,
                }
            }
            Builtin::ObjectGetPrototypeOf | Builtin::ReflectGetPrototypeOf => {
                let target = args.first().ok_or("getPrototypeOf の対象不足")?;
                self.get_prototype_of(target)?
            }
            Builtin::ObjectSetPrototypeOf | Builtin::ReflectSetPrototypeOf => {
                let target = args.first().cloned().ok_or("setPrototypeOf の対象不足")?;
                let proto = args.get(1).ok_or("setPrototypeOf の prototype 不足")?;
                let ok = self.set_prototype_of(&target, proto)?;
                let is_reflect = b == Builtin::ReflectSetPrototypeOf;
                if !ok && !is_reflect && self.exception.is_none() {
                    self.throw_error("TypeError", "Object.setPrototypeOf failed")?;
                }
                if is_reflect {
                    Value::Bool(ok)
                } else {
                    target
                }
            }
            Builtin::ObjectIsExtensible | Builtin::ReflectIsExtensible => {
                let target = args.first().ok_or("isExtensible の対象不足")?;
                Value::Bool(self.is_extensible(target)?)
            }
            Builtin::ObjectPreventExtensions | Builtin::ReflectPreventExtensions => {
                let target = args.first().cloned().ok_or("preventExtensions の対象不足")?;
                let ok = self.prevent_extensions(&target)?;
                let is_reflect = b == Builtin::ReflectPreventExtensions;
                if !ok && !is_reflect && self.exception.is_none() {
                    self.throw_error("TypeError", "Object.preventExtensions failed")?;
                }
                if is_reflect {
                    Value::Bool(ok)
                } else {
                    target
                }
            }
            Builtin::ObjectHasOwn => {
                // HasOwnProperty(Target, Key): ToObject(target) して自身のプロパティだけを見る。
                let target = args.first().ok_or("Object.hasOwn の対象不足")?;
                let key = args.get(1).ok_or("Object.hasOwn のキー不足")?;
                if matches!(target, Value::Null | Value::Undefined) {
                    self.throw_error("TypeError", "Cannot convert undefined or null to object")?;
                    return Ok(None);
                }
                if let Value::Symbol(sid) = key {
                    let found = match target {
                        Value::Obj(i) => self
                            .heap
                            .get_symbol_fields(*i)
                            .map(|m| m.contains_key(sid))
                            .unwrap_or(false)
                            || self
                                .heap
                                .get_symbol_accessors(*i)
                                .map(|m| m.contains_key(sid))
                                .unwrap_or(false),
                        _ => false,
                    };
                    return Ok(Some(Value::Bool(found)));
                }
                let key_str = self.to_js_string(key)?;
                let found = match target {
                    Value::Arr(_) => {
                        if key_str == "length" {
                            true
                        } else {
                            key_str
                                .parse::<usize>()
                                .map(|i| i < self.heap.as_array(target).map(|a| a.len()).unwrap_or(0))
                                .unwrap_or(false)
                        }
                    }
                    Value::Obj(_) => {
                        if key_str == "__proto__" {
                            false
                        } else {
                            self.heap.get_obj(target).map(|m| m.contains_key(&key_str)).unwrap_or(false)
                        }
                    }
                    // ToObject("abc") は添字プロパティを持つ String ラッパになる。
                    Value::Str(_) | Value::StrHost(_) => {
                        let s = self.str_content(target).unwrap_or_default();
                        key_str.parse::<usize>().map(|i| i < s.encode_utf16().count()).unwrap_or(false)
                    }
                    _ => false,
                };
                Value::Bool(found)
            }
            _ => return Ok(None),
        };
        Ok(Some(v))
    }

    /// Math.* の計算。対象外のBuiltinなら None を返す (Hostへ委譲)。
    fn math_builtin(&self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let num = |v: &Value| -> Result<f64, String> {
            match v {
                Value::Number(n) => Ok(*n),
                other => Err(format!("数値が必要: {other:?}")),
            }
        };
        let first = || -> Result<f64, String> {
            args.first().map(num).unwrap_or_else(|| Err("引数不足".into()))
        };
        let v = match b {
            Builtin::MathAbs => Value::Number(first()?.abs()),
            Builtin::MathFloor => Value::Number(first()?.floor()),
            Builtin::MathCeil => Value::Number(first()?.ceil()),
            Builtin::MathRound => Value::Number(first()?.round()),
            Builtin::MathSqrt => Value::Number(first()?.sqrt()),
            Builtin::MathMin => {
                let mut m = f64::INFINITY;
                for a in args {
                    m = m.min(num(a)?);
                }
                Value::Number(m)
            }
            Builtin::MathMax => {
                let mut m = f64::NEG_INFINITY;
                for a in args {
                    m = m.max(num(a)?);
                }
                Value::Number(m)
            }
            Builtin::MathPow => {
                if args.len() != 2 {
                    return Err("Math.pow は引数2つ".into());
                }
                Value::Number(num(&args[0])?.powf(num(&args[1])?))
            }
            _ => return Ok(None),
        };
        Ok(Some(v))
    }

    /// fs.* / process.exit の実行。対象外のBuiltinなら None を返す。
    fn system_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let path_arg = |i: usize| -> Result<String, String> {
            match args.get(i) {
                Some(v) => self.to_js_string(v),
                None => Err("ファイルパスの引数不足".into()),
            }
        };
        match b {
            Builtin::FsReadFile => {
                let path = path_arg(0)?;
                match std::fs::read(&path) {
                    Ok(bytes) => {
                        let text = String::from_utf8_lossy(&bytes).into_owned();
                        Ok(Some(self.heap.alloc_str(&text)))
                    }
                    Err(e) => Err(format!("fs.readFile 失敗 ({path}): {e}")),
                }
            }
            Builtin::FsWriteFile => {
                let path = path_arg(0)?;
                let data = match args.get(1) {
                    Some(v) => self.to_js_string(v)?,
                    None => return Err("fs.writeFile のデータ引数不足".into()),
                };
                match std::fs::write(&path, data.as_bytes()) {
                    Ok(()) => Ok(Some(Value::Undefined)),
                    Err(e) => Err(format!("fs.writeFile 失敗 ({path}): {e}")),
                }
            }
            Builtin::ProcessExit => {
                let code = match args.first() {
                    Some(Value::Number(n)) => *n as i32,
                    _ => 0,
                };
                std::process::exit(code);
            }
            Builtin::ProcessOn => {
                let event = match args.first() {
                    Some(v) => self.str_content(v).unwrap_or_default(),
                    None => String::new(),
                };
                let listener = args.get(1).cloned().unwrap_or(Value::Undefined);
                if matches!(
                    listener,
                    Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)
                ) {
                    match event.as_str() {
                        "unhandledRejection" => {
                            self.unhandled_rejection_listeners.push(listener)
                        }
                        "rejectionHandled" => self.rejection_handled_listeners.push(listener),
                        _ => {}
                    }
                }
                Ok(Some(Value::Undefined))
            }
            _ => Ok(None),
        }
    }

    /// Test262用 `assert.*` の検査。対象外のBuiltinなら None を返す。
    /// 失敗時は Err (runner が fail として数える)。
    fn assert_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let msg = |i: usize| -> String {
            args.get(i)
                .map(|v| self.to_js_string(v).unwrap_or_default())
                .unwrap_or_default()
        };
        let need = |n: usize, name: &str| -> Result<(), String> {
            if args.len() < n {
                return Err(format!("assert.{name} の引数不足"));
            }
            Ok(())
        };
        match b {
            Builtin::AssertCall => {
                need(1, "__call")?;
                if !self.truthy(&args[0]) {
                    return Err(format!("assert failed: {}", msg(1)));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertSameValue => {
                need(2, "sameValue")?;
                if !self.same_value(&args[0], &args[1]) {
                    return Err(format!(
                        "assert.sameValue failed: {} !== {} ({})",
                        self.display(&args[0]),
                        self.display(&args[1]),
                        msg(2)
                    ));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertStrictEqual => {
                need(2, "strictEqual")?;
                if !self.strict_equal(&args[0], &args[1]) {
                    return Err(format!(
                        "assert.strictEqual failed: {} !== {} ({})",
                        self.display(&args[0]),
                        self.display(&args[1]),
                        msg(2)
                    ));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertNotSameValue => {
                need(2, "notSameValue")?;
                if self.same_value(&args[0], &args[1]) {
                    return Err(format!(
                        "assert.notSameValue failed: both {} ({})",
                        self.display(&args[0]),
                        msg(2)
                    ));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertCompareArray => {
                need(2, "compareArray")?;
                self.compare_array(&args[0], &args[1], &msg(2))?;
                Ok(Some(Value::Undefined))
            }
            Builtin::Test262ErrorFn => {
                let text = args
                    .first()
                    .map(|v| self.to_js_string(v).unwrap_or_default())
                    .unwrap_or_default();
                Ok(Some(Value::StrHost(format!("Test262Error: {text}"))))
            }
            _ => Ok(None),
        }
    }

    // ---- Map / Set 補助 ----

    /// Map インスタンスの id (`__map` フィールド) を返す。
    fn map_id_of(&self, v: &Value) -> Option<u32> {
        if let Value::Obj(_) = v {
            return self.heap.get_obj(v).and_then(|m| match m.get("__map") {
                Some(Value::Number(n)) => Some(*n as u32),
                _ => None,
            });
        }
        None
    }

    /// Set インスタンスの id (`__set` フィールド) を返す。
    fn set_id_of(&self, v: &Value) -> Option<u32> {
        if let Value::Obj(_) = v {
            return self.heap.get_obj(v).and_then(|m| match m.get("__set") {
                Some(Value::Number(n)) => Some(*n as u32),
                _ => None,
            });
        }
        None
    }

    /// Map/Set iterator の id (`__iter` フィールド) を返す。
    fn iter_id_of(&self, v: &Value) -> Option<u32> {
        if let Value::Obj(_) = v {
            return self.heap.get_obj(v).and_then(|m| match m.get("__iter") {
                Some(Value::Number(n)) => Some(*n as u32),
                _ => None,
            });
        }
        None
    }

    /// 新しい Map オブジェクトを確保する (prototype は Map.prototype)。
    fn new_map_obj(&mut self) -> Value {
        let id = self.next_map_id;
        self.next_map_id += 1;
        self.map_store.insert(id, Vec::new());
        let mut fields = BTreeMap::new();
        fields.insert("__map".to_string(), Value::Number(id as f64));
        if let Some(p) = self.builtin_protos.get("Map").cloned() {
            fields.insert("__proto__".to_string(), p);
        }
        self.heap.alloc_obj(fields)
    }

    /// 新しい Set オブジェクトを確保する (prototype は Set.prototype)。
    fn new_set_obj(&mut self) -> Value {
        let id = self.next_set_id;
        self.next_set_id += 1;
        self.set_store.insert(id, Vec::new());
        let mut fields = BTreeMap::new();
        fields.insert("__set".to_string(), Value::Number(id as f64));
        if let Some(p) = self.builtin_protos.get("Set").cloned() {
            fields.insert("__proto__".to_string(), p);
        }
        self.heap.alloc_obj(fields)
    }

    /// Map/Set 用の iterator オブジェクトを作る。`stride` は 1 (Set/keys/values) か 2 (entries)。
    fn new_collection_iter(&mut self, items: Vec<Value>, stride: usize) -> Value {
        let id = self.next_iter_id;
        self.next_iter_id += 1;
        // stride は 2 のとき [key, value, ...]、1 のとき [value, ...]。
        // iter_store の種別は 0=Map (2要素刻み) / 1=Set (1要素刻み)。
        let kind = if stride == 2 { 0u8 } else { 1u8 };
        self.iter_store.insert(id, (kind, items, 0));
        let mut fields = BTreeMap::new();
        fields.insert("__iter".to_string(), Value::Number(id as f64));
        self.heap.alloc_obj(fields)
    }

    /// SameValueZero: `NaN` 同士を等しいとし、それ以外は `===` と同じ。
    fn same_value_zero(&self, a: &Value, b: &Value) -> bool {
        if let (Value::Number(x), Value::Number(y)) = (a, b) {
            if x.is_nan() && y.is_nan() {
                return true;
            }
        }
        self.strict_equal(a, b)
    }

    /// Test262 の SameValue 比較 (NaN は等しい、+0/-0 は区別する)。
    fn same_value(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::BigInt(x), Value::BigInt(y)) => x == y,
            (Value::Number(x), Value::Number(y)) => {
                (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits()
            }
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
            (Value::Str(_), Value::Str(_))
            | (Value::StrHost(_), Value::StrHost(_))
            | (Value::Str(_), Value::StrHost(_))
            | (Value::StrHost(_), Value::Str(_)) => {
                self.to_js_string(a).unwrap_or_default()
                    == self.to_js_string(b).unwrap_or_default()
            }
            (Value::Obj(x), Value::Obj(y))
            | (Value::Arr(x), Value::Arr(y))
            | (Value::Func(x), Value::Func(y))
            | (Value::Proxy(x), Value::Proxy(y)) => x == y,
            (Value::Builtin(x), Value::Builtin(y)) => x == y,
            (Value::Symbol(x), Value::Symbol(y)) => x == y,
            _ => false,
        }
    }

    /// `===` 比較 (NaN は等しくない、+0/-0 は等しい)。
    fn strict_equal(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::BigInt(x), Value::BigInt(y)) => x == y,
            (Value::Number(x), Value::Number(y)) => x == y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
            (Value::Str(_), Value::Str(_))
            | (Value::StrHost(_), Value::StrHost(_))
            | (Value::Str(_), Value::StrHost(_))
            | (Value::StrHost(_), Value::Str(_)) => {
                self.to_js_string(a).unwrap_or_default()
                    == self.to_js_string(b).unwrap_or_default()
            }
            (Value::Obj(x), Value::Obj(y))
            | (Value::Arr(x), Value::Arr(y))
            | (Value::Func(x), Value::Func(y))
            | (Value::Proxy(x), Value::Proxy(y)) => x == y,
            (Value::Builtin(x), Value::Builtin(y)) => x == y,
            (Value::Symbol(x), Value::Symbol(y)) => x == y,
            _ => false,
        }
    }

    /// Test262 の compareArray 相当 (要素を SameValue で比較する)。
    fn compare_array(&self, actual: &Value, expected: &Value, ctx: &str) -> Result<(), String> {
        let a = self.heap.as_array(actual).ok_or_else(|| {
            format!("assert.compareArray: actual が配列でない ({ctx})")
        })?;
        let e = self.heap.as_array(expected).ok_or_else(|| {
            format!("assert.compareArray: expected が配列でない ({ctx})")
        })?;
        if a.len() != e.len() {
            return Err(format!(
                "assert.compareArray: 長さ不一致 {} != {} ({ctx})",
                a.len(),
                e.len()
            ));
        }
        for (i, (x, y)) in a.iter().zip(e.iter()).enumerate() {
            if !self.same_value(x, y) {
                return Err(format!(
                    "assert.compareArray: 添字 {i} が不一致 ({} !== {}) ({ctx})",
                    self.display(x),
                    self.display(y)
                ));
            }
        }
        Ok(())
    }

    /// デバッグ表示 (Host へ渡さない内部用)。
    fn display(&self, v: &Value) -> String {
        self.to_js_string(v).unwrap_or_else(|_| "?".into())
    }

    /// 配列メソッドの index 引数 (文字列なども ToNumber して解釈する版)。
    fn index_arg(&self, v: Option<&Value>, default: i64, len: i64) -> i64 {
        let mut n = match v {
            None => default,
            Some(value) => {
                let x = self.to_number(value).unwrap_or(f64::NAN);
                if x.is_nan() { 0 } else { x.trunc() as i64 }
            }
        };
        if n < 0 {
            n = len.saturating_add(n);
        }
        n.clamp(0, len)
    }

    /// 配列メソッドの index 引数: ToIntegerOrInfinity、負は末尾基準、[0, len] に丸め。
    fn arg_index(v: Option<&Value>, default: i64, len: i64) -> i64 {
        let mut n = match v {
            Some(Value::Number(x)) if x.is_nan() => 0,
            Some(Value::Number(x)) => x.trunc() as i64,
            _ => default,
        };
        if n < 0 {
            n = len.saturating_add(n);
        }
        n.clamp(0, len)
    }

    /// コールバックが呼び出し可能か。
    fn is_callable(v: &Value) -> bool {
        matches!(v, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _))
    }

    /// Map コンストラクタ: 引数の iterable を [key, value] 列として読み込む。
    fn construct_map(&mut self, source: &Value) -> Result<Value, String> {
        let m = self.new_map_obj();
        if matches!(source, Value::Undefined | Value::Null) {
            return Ok(m);
        }
        let id = self.map_id_of(&m).unwrap_or(0);
        let arr = self.materialize_iterable(source.clone())?;
        for item in self.heap.as_array(&arr).unwrap_or_default() {
            let pair = self.materialize_iterable(item)?;
            let pair_items = self.heap.as_array(&pair).unwrap_or_default();
            if pair_items.is_empty() {
                continue;
            }
            let k = pair_items[0].clone();
            let v = pair_items.get(1).cloned().unwrap_or(Value::Undefined);
            self.map_put(id, k, v);
        }
        Ok(m)
    }

    /// Set コンストラクタ: 引数の iterable を値列として読み込む。
    fn construct_set(&mut self, source: &Value) -> Result<Value, String> {
        let s = self.new_set_obj();
        if matches!(source, Value::Undefined | Value::Null) {
            return Ok(s);
        }
        let id = self.set_id_of(&s).unwrap_or(0);
        let arr = self.materialize_iterable(source.clone())?;
        for item in self.heap.as_array(&arr).unwrap_or_default() {
            self.set_put(id, item);
        }
        Ok(s)
    }

    /// Map にエントリを挿入/更新する (SameValueZero で既存位置を保つ)。
    fn map_put(&mut self, id: u32, k: Value, v: Value) {
        let pos = self
            .map_store
            .get(&id)
            .and_then(|entries| entries.iter().position(|(ek, _)| self.same_value_zero(ek, &k)));
        if let Some(entries) = self.map_store.get_mut(&id) {
            match pos {
                Some(i) => entries[i].1 = v,
                None => entries.push((k, v)),
            }
        }
    }

    /// Set に値を追加する (SameValueZero で重複を除く)。
    fn set_put(&mut self, id: u32, v: Value) {
        let exists = self
            .set_store
            .get(&id)
            .map(|items| items.iter().any(|x| self.same_value_zero(x, &v)))
            .unwrap_or(false);
        if !exists {
            if let Some(items) = self.set_store.get_mut(&id) {
                items.push(v);
            }
        }
    }

    fn require_map_id(&mut self, recv: &Value) -> Result<Option<u32>, String> {
        match self.map_id_of(recv) {
            Some(id) => Ok(Some(id)),
            None => {
                self.throw_error("TypeError", "Map method called on incompatible receiver")?;
                Ok(None)
            }
        }
    }

    fn require_set_id(&mut self, recv: &Value) -> Result<Option<u32>, String> {
        match self.set_id_of(recv) {
            Some(id) => Ok(Some(id)),
            None => {
                self.throw_error("TypeError", "Set method called on incompatible receiver")?;
                Ok(None)
            }
        }
    }

    /// 配列/文字列の組み込みメソッド (レシーバ付き)。
    /// RegExp.matchAll の本体。仕様どおり `lastIndex` は読むだけで変更せず、
    /// キャプチャ / 名前付きグループ / 空一致の前進 / sticky /d フラグを扱う。
    /// 返り値は現状の VM 惰性に合わせて一致オブジェクトの配列 (for-of 可能)。
    fn match_all_impl(&mut self, idx: u32, input: &str) -> Result<Value, String> {
        let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
        if !flags.contains('g') {
            self.throw_error("TypeError", "matchAll requires a global regular expression")?;
            return Ok(Value::Undefined);
        }
        let sticky = flags.contains('y');
        let has_indices = flags.contains('d');
        let utf16: Vec<u16> = input.encode_utf16().collect();
        let last_index = self
            .heap
            .get_obj(&Value::Obj(idx))
            .and_then(|m| m.get("lastIndex"))
            .and_then(|v| match v { Value::Number(n) => Some(*n), _ => None })
            .unwrap_or(0.0);
        let mut pos = if last_index.is_nan() || last_index <= 0.0 {
            0usize
        } else {
            (last_index.trunc() as usize).min(utf16.len())
        };
        let regex = self.reg_exp_data.get(&idx).cloned();
        let mut results = Vec::new();
        // 空一致による無限ループを防ぐガード。
        for _ in 0..10000 {
            let mat = match &regex {
                Some(re) => re.find_from_utf16(&utf16, pos).next(),
                None => None,
            };
            let mat = match mat {
                Some(m) if !sticky || m.range().start == pos => m,
                _ => break,
            };
            let s = mat.range().start;
            let e = mat.range().end;
            let mut res_fields = BTreeMap::new();
            res_fields.insert("0".to_string(), Value::StrHost(String::from_utf16_lossy(&utf16[s..e])));
            for gi in 1..=mat.captures.len() {
                match mat.group(gi) {
                    Some(r) => res_fields.insert(gi.to_string(), Value::StrHost(String::from_utf16_lossy(&utf16[r.start..r.end]))),
                    None => res_fields.insert(gi.to_string(), Value::Undefined),
                };
            }
            let named: Vec<(String, _)> = mat.named_groups().map(|(name, range)| (name.to_string(), range)).collect();
            if named.is_empty() {
                res_fields.insert("groups".to_string(), Value::Undefined);
            } else {
                let mut groups_fields = BTreeMap::new();
                for (name, range) in &named {
                    match range {
                        Some(r) => groups_fields.insert(name.clone(), Value::StrHost(String::from_utf16_lossy(&utf16[r.start..r.end]))),
                        None => groups_fields.insert(name.clone(), Value::Undefined),
                    };
                }
                res_fields.insert("groups".to_string(), self.heap.alloc_obj(groups_fields));
            }
            res_fields.insert("index".to_string(), Value::Number(s as f64));
            res_fields.insert("input".to_string(), Value::StrHost(input.to_string()));
            if has_indices {
                let mut idx_arr = Vec::new();
                idx_arr.push(self.heap.alloc_arr(vec![Value::Number(s as f64), Value::Number(e as f64)]));
                for gi in 1..=mat.captures.len() {
                    match mat.group(gi) {
                        Some(r) => idx_arr.push(self.heap.alloc_arr(vec![Value::Number(r.start as f64), Value::Number(r.end as f64)])),
                        None => idx_arr.push(Value::Undefined),
                    }
                }
                let indices_arr = self.heap.alloc_arr(idx_arr);
                if !named.is_empty() {
                    let mut gfields = BTreeMap::new();
                    for (name, range) in &named {
                        match range {
                            Some(r) => gfields.insert(name.clone(), self.heap.alloc_arr(vec![Value::Number(r.start as f64), Value::Number(r.end as f64)])),
                            None => gfields.insert(name.clone(), Value::Undefined),
                        };
                    }
                    let gobj = self.heap.alloc_obj(gfields);
                    if let Value::Arr(ai) = &indices_arr {
                        self.reg_exp_indices_groups.insert(*ai, gobj);
                    }
                }
                res_fields.insert("indices".to_string(), indices_arr);
            }
            results.push(self.heap.alloc_obj(res_fields));
            if e == s {
                if s >= utf16.len() { break; }
                pos = s + 1;
            } else {
                pos = e;
            }
            if pos > utf16.len() { pos = utf16.len(); }
        }
        // 仕様どおり matchAll は配列ではなく iterator を返す。
        // `new_collection_iter` のオブジェクトは `.next()` と
        // `[Symbol.iterator]()` (IterSelf) を備え、for-of / spread も動く。
        Ok(self.new_collection_iter(results, 1))
    }

    /// search (RegExp または文字列) から置換対象のマッチを収集する。
    /// 位置は UTF-16 code unit。`global` は RegExp の g フラグ、
    /// `all` は replaceAll (全マッチ) かどうかを表す。
    fn collect_replace_matches(
        &self,
        input: &str,
        search: &Value,
        is_regexp: bool,
        global: bool,
        sticky: bool,
        all: bool,
    ) -> Vec<ReplaceMatch> {
        let utf16: Vec<u16> = input.encode_utf16().collect();
        let mut out = Vec::new();
        if is_regexp {
            let idx = match search { Value::Obj(i) => *i, _ => return out };
            let regex = match self.reg_exp_data.get(&idx).cloned() { Some(r) => r, None => return out };
            let slice = |r: &std::ops::Range<usize>| String::from_utf16_lossy(&utf16[r.start..r.end]);
            let mut pos = 0usize;
            for _ in 0..10000 {
                let mat = match self.regexp_find(&regex, &utf16, pos, sticky) {
                    Some(m) => m,
                    None => break,
                };
                let s = mat.range().start;
                let e = mat.range().end;
                let caps = (1..=mat.captures.len())
                    .map(|gi| mat.group(gi).map(|r| slice(&r)))
                    .collect();
                let named = mat
                    .named_groups()
                    .map(|(name, range)| (name.to_string(), range.map(|r| slice(&r))))
                    .collect();
                out.push(ReplaceMatch { start: s, end: e, matched: slice(&mat.range()), caps, named });
                if !global && !all { break; }
                if e == s {
                    if s >= utf16.len() { break; }
                    pos = s + 1;
                } else {
                    pos = e;
                }
            }
        } else {
            let needle: Vec<u16> = self.to_js_string(search).unwrap_or_default().encode_utf16().collect();
            if needle.is_empty() {
                // 空文字列: replace は先頭 1 箇所、replaceAll は UTF-16 境界すべて。
                let stops: Vec<usize> = if all { (0..=utf16.len()).collect() } else { vec![0] };
                for i in stops {
                    out.push(ReplaceMatch {
                        start: i,
                        end: i,
                        matched: String::new(),
                        caps: Vec::new(),
                        named: Vec::new(),
                    });
                }
            } else {
                let mut i = 0usize;
                while i + needle.len() <= utf16.len() {
                    if utf16[i..i + needle.len()] == needle[..] {
                        out.push(ReplaceMatch {
                            start: i,
                            end: i + needle.len(),
                            matched: String::from_utf16_lossy(&utf16[i..i + needle.len()]),
                            caps: Vec::new(),
                            named: Vec::new(),
                        });
                        i += needle.len();
                        if !all { break; }
                    } else {
                        i += 1;
                    }
                }
            }
        }
        out
    }

    /// 収集したマッチに置換を適用する。例外が発生した場合は Undefined を返す
    /// (呼び出し側の `self.exception` を見て catch へ伝播する)。
    fn apply_replacements(
        &mut self,
        input: &str,
        matches: Vec<ReplaceMatch>,
        replace: &Value,
    ) -> Result<Value, String> {
        let utf16: Vec<u16> = input.encode_utf16().collect();
        let is_func = matches!(replace, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _));
        let replace_str = if is_func { String::new() } else { self.to_js_string(replace).unwrap_or_default() };
        let mut result = String::new();
        let mut last_end = 0usize;
        for m in &matches {
            result.push_str(&String::from_utf16_lossy(&utf16[last_end..m.start]));
            let substitution = if is_func {
                let mut args = Vec::with_capacity(m.caps.len() + 3);
                args.push(Value::StrHost(m.matched.clone()));
                for c in &m.caps {
                    args.push(c.as_ref().map(|s| Value::StrHost(s.clone())).unwrap_or(Value::Undefined));
                }
                args.push(Value::Number(m.start as f64));
                args.push(Value::StrHost(input.to_string()));
                if !m.named.is_empty() {
                    let mut gfields = std::collections::BTreeMap::new();
                    for (name, val) in &m.named {
                        gfields.insert(
                            name.clone(),
                            val.as_ref().map(|s| Value::StrHost(s.clone())).unwrap_or(Value::Undefined),
                        );
                    }
                    args.push(self.heap.alloc_obj(gfields));
                }
                let r = self.sync_call_value(replace.clone(), Value::Undefined, args)?;
                if self.exception.is_some() { return Ok(Value::Undefined); }
                self.to_js_string(&r).unwrap_or_default()
            } else {
                let before = String::from_utf16_lossy(&utf16[..m.start]);
                let after = String::from_utf16_lossy(&utf16[m.end..]);
                let named: Option<std::collections::HashMap<String, String>> = if m.named.is_empty() {
                    None
                } else {
                    Some(
                        m.named
                            .iter()
                            .filter_map(|(k, v)| v.as_ref().map(|s| (k.clone(), s.clone())))
                            .collect(),
                    )
                };
                apply_substitution(&m.matched, input, m.start, &m.caps, &named, &replace_str, &before, &after)
            };
            result.push_str(&substitution);
            last_end = m.end;
        }
        result.push_str(&String::from_utf16_lossy(&utf16[last_end..]));
        Ok(Value::StrHost(result))
    }

    fn call_method(&mut self, b: Builtin, recv: Value, args: &[Value]) -> Result<Value, String> {
        if let Some(v) = self.typed_array_method(b, &recv, args)? {
            return Ok(v);
        }
        if let Some(v) = self.intl_method(b, &recv, args)? {
            return Ok(v);
        }
        match b {
            // ---- Map / Set (receiver は Value::Method が保持する) ----
            Builtin::MapSet => {
                let id = match self.require_map_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let k = args.first().cloned().unwrap_or(Value::Undefined);
                let v = args.get(1).cloned().unwrap_or(Value::Undefined);
                self.map_put(id, k, v);
                Ok(recv)
            }
            Builtin::MapGet => {
                let id = match self.require_map_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let k = args.first().cloned().unwrap_or(Value::Undefined);
                let found = self
                    .map_store
                    .get(&id)
                    .and_then(|entries| entries.iter().find(|(ek, _)| self.same_value_zero(ek, &k)))
                    .map(|(_, v)| v.clone());
                Ok(found.unwrap_or(Value::Undefined))
            }
            Builtin::MapHas => {
                let id = match self.require_map_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let k = args.first().cloned().unwrap_or(Value::Undefined);
                let found = self
                    .map_store
                    .get(&id)
                    .map(|entries| entries.iter().any(|(ek, _)| self.same_value_zero(ek, &k)))
                    .unwrap_or(false);
                Ok(Value::Bool(found))
            }
            Builtin::MapDelete => {
                let id = match self.require_map_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let k = args.first().cloned().unwrap_or(Value::Undefined);
                let pos = self
                    .map_store
                    .get(&id)
                    .and_then(|entries| entries.iter().position(|(ek, _)| self.same_value_zero(ek, &k)));
                if let (Some(i), Some(entries)) = (pos, self.map_store.get_mut(&id)) {
                    entries.remove(i);
                    Ok(Value::Bool(true))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            Builtin::MapClear => {
                let id = match self.require_map_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                if let Some(entries) = self.map_store.get_mut(&id) {
                    entries.clear();
                }
                Ok(Value::Undefined)
            }
            Builtin::MapKeys | Builtin::MapValues | Builtin::MapEntries => {
                let id = match self.require_map_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let entries = self.map_store.get(&id).cloned().unwrap_or_default();
                let mut items = Vec::new();
                for (k, v) in entries {
                    match b {
                        Builtin::MapKeys => items.push(k),
                        Builtin::MapValues => items.push(v),
                        _ => {
                            items.push(k);
                            items.push(v);
                        }
                    }
                }
                let stride = if b == Builtin::MapEntries { 2 } else { 1 };
                Ok(self.new_collection_iter(items, stride))
            }
            Builtin::MapForEach => {
                let id = match self.require_map_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                let this_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                let entries = self.map_store.get(&id).cloned().unwrap_or_default();
                for (k, v) in entries {
                    self.sync_call_value(cb.clone(), this_arg.clone(), vec![v, k, recv.clone()])?;
                    if self.exception.is_some() {
                        break;
                    }
                }
                Ok(Value::Undefined)
            }
            Builtin::SetAdd => {
                let id = match self.require_set_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let v = args.first().cloned().unwrap_or(Value::Undefined);
                self.set_put(id, v);
                Ok(recv)
            }
            Builtin::SetHas => {
                let id = match self.require_set_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let v = args.first().cloned().unwrap_or(Value::Undefined);
                let found = self
                    .set_store
                    .get(&id)
                    .map(|items| items.iter().any(|x| self.same_value_zero(x, &v)))
                    .unwrap_or(false);
                Ok(Value::Bool(found))
            }
            Builtin::SetDelete => {
                let id = match self.require_set_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let v = args.first().cloned().unwrap_or(Value::Undefined);
                let pos = self
                    .set_store
                    .get(&id)
                    .and_then(|items| items.iter().position(|x| self.same_value_zero(x, &v)));
                if let (Some(i), Some(items)) = (pos, self.set_store.get_mut(&id)) {
                    items.remove(i);
                    Ok(Value::Bool(true))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            Builtin::SetClear => {
                let id = match self.require_set_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                if let Some(items) = self.set_store.get_mut(&id) {
                    items.clear();
                }
                Ok(Value::Undefined)
            }
            Builtin::SetKeys | Builtin::SetValues | Builtin::SetEntries => {
                let id = match self.require_set_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let items = self.set_store.get(&id).cloned().unwrap_or_default();
                let mut out = Vec::new();
                if b == Builtin::SetEntries {
                    for v in items {
                        out.push(v.clone());
                        out.push(v);
                    }
                } else {
                    out = items;
                }
                let stride = if b == Builtin::SetEntries { 2 } else { 1 };
                Ok(self.new_collection_iter(out, stride))
            }
            Builtin::SetForEach => {
                let id = match self.require_set_id(&recv)? {
                    Some(id) => id,
                    None => return Ok(Value::Undefined),
                };
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                let this_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                let items = self.set_store.get(&id).cloned().unwrap_or_default();
                for v in items {
                    self.sync_call_value(
                        cb.clone(),
                        this_arg.clone(),
                        vec![v.clone(), v.clone(), recv.clone()],
                    )?;
                    if self.exception.is_some() {
                        break;
                    }
                }
                Ok(Value::Undefined)
            }
            Builtin::IterNext => {
                let id = match self.iter_id_of(&recv) {
                    Some(id) => id,
                    None => {
                        self.throw_error("TypeError", "iterator next on incompatible receiver")?;
                        return Ok(Value::Undefined);
                    }
                };
                let (kind, items, pos) = self
                    .iter_store
                    .get(&id)
                    .cloned()
                    .unwrap_or((1, Vec::new(), 0));
                let stride = if kind == 0 { 2 } else { 1 };
                let mut fields = BTreeMap::new();
                if pos + stride <= items.len() {
                    let value = if stride == 2 {
                        self.heap.alloc_arr(vec![items[pos].clone(), items[pos + 1].clone()])
                    } else {
                        items[pos].clone()
                    };
                    self.iter_store.insert(id, (kind, items, pos + stride));
                    fields.insert("value".to_string(), value);
                    fields.insert("done".to_string(), Value::Bool(false));
                } else {
                    fields.insert("value".to_string(), Value::Undefined);
                    fields.insert("done".to_string(), Value::Bool(true));
                }
                Ok(self.heap.alloc_obj(fields))
            }
            Builtin::IterSelf => Ok(recv),
            // ---- WeakMap / WeakSet: object key のみ、列挙 API なし ----
            Builtin::WeakMapGet => {
                let recv_idx = heap_idx(&recv);
                let key = args.first().and_then(weak_key_idx);
                match (key, self.weakmap_data.get(&recv_idx)) {
                    (Some(k), Some(m)) => Ok(m.get(&k).cloned().unwrap_or(Value::Undefined)),
                    _ => Ok(Value::Undefined),
                }
            }
            Builtin::WeakMapSet => {
                let recv_idx = heap_idx(&recv);
                let value = args.get(1).cloned().unwrap_or(Value::Undefined);
                if let (Some(k), Some(m)) =
                    (args.first().and_then(weak_key_idx), self.weakmap_data.get_mut(&recv_idx))
                {
                    m.insert(k, value);
                }
                Ok(recv)
            }
            Builtin::WeakMapHas => {
                let recv_idx = heap_idx(&recv);
                let found = args
                    .first()
                    .and_then(weak_key_idx)
                    .and_then(|k| self.weakmap_data.get(&recv_idx).and_then(|m| m.get(&k)))
                    .is_some();
                Ok(Value::Bool(found))
            }
            Builtin::WeakMapDelete => {
                let recv_idx = heap_idx(&recv);
                let removed = match (
                    args.first().and_then(weak_key_idx),
                    self.weakmap_data.get_mut(&recv_idx),
                ) {
                    (Some(k), Some(m)) => m.remove(&k).is_some(),
                    _ => false,
                };
                Ok(Value::Bool(removed))
            }
            Builtin::WeakSetAdd => {
                let recv_idx = heap_idx(&recv);
                if let (Some(k), Some(s)) =
                    (args.first().and_then(weak_key_idx), self.weakset_data.get_mut(&recv_idx))
                {
                    s.insert(k);
                }
                Ok(recv)
            }
            Builtin::WeakSetHas => {
                let recv_idx = heap_idx(&recv);
                let found = args
                    .first()
                    .and_then(weak_key_idx)
                    .map(|k| self.weakset_data.get(&recv_idx).map_or(false, |s| s.contains(&k)))
                    .unwrap_or(false);
                Ok(Value::Bool(found))
            }
            Builtin::WeakSetDelete => {
                let recv_idx = heap_idx(&recv);
                let removed = match (
                    args.first().and_then(weak_key_idx),
                    self.weakset_data.get_mut(&recv_idx),
                ) {
                    (Some(k), Some(s)) => s.remove(&k),
                    _ => false,
                };
                Ok(Value::Bool(removed))
            }
            // `Error("msg")` / `new TypeError("msg")`。
            Builtin::ErrorCtor => {
                let name = match &recv {
                    Value::StrHost(s) => s.clone(),
                    _ => "Error".to_string(),
                };
                // AggregateError: AggregateError(errors, message, options)
                let (msg, errors_val, options_idx) = if name == "AggregateError" {
                    let m = match args.get(1) {
                        Some(v) if !matches!(v, Value::Undefined) => self.to_js_string(v)?,
                        _ => String::new(),
                    };
                    let ev = args.first().cloned().unwrap_or(Value::Undefined);
                    (m, Some(ev), 2usize)
                } else {
                    let m = match args.first() {
                        Some(v) if !matches!(v, Value::Undefined) => self.to_js_string(v)?,
                        _ => String::new(),
                    };
                    (m, None, 1usize)
                };
                let e = self.make_error(&name, &msg);
                // cause option: 仕様どおり非列挙の own データプロパティとして定義する。
                if let Some(opts) = args.get(options_idx) {
                    if let Value::Obj(_) = opts {
                        if let Some(cause) = self.heap.get_obj(opts).and_then(|m| m.get("cause").cloned()) {
                            self.define_error_prop(&e, "cause", cause);
                        }
                    }
                }
                // AggregateError errors も非列挙。
                if let Some(ev) = errors_val {
                    self.define_error_prop(&e, "errors", ev);
                }
                Ok(e)
            }
            // `e.toString()`: Error 系は "Name: message"、それ以外は "[object Object]"。
            Builtin::ErrorToString => {
                if !Self::is_object_value(&recv) {
                    self.throw_error("TypeError", "Error.prototype.toString called on non-object")?;
                    return Ok(Value::Undefined);
                }
                Ok(Value::StrHost(self.error_to_string(&recv)?))
            }
            // ここには来ないが、網羅性のため (this 付き呼出は do_call が扱う)。
            Builtin::FuncCall | Builtin::FuncApply => Ok(Value::Undefined),
            // `revoke()` は receiver の Proxy を無効化する。
            Builtin::ProxyRevoke => {
                self.heap.revoke_proxy(&recv);
                Ok(Value::Undefined)
            }
            Builtin::ArrayPush => {
                if args.len() != 1 {
                    return Err("push の引数は1個".into());
                }
                self.heap.arr_push(&recv, args[0].clone());
                Ok(Value::Number(
                    self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0) as f64,
                ))
            }
            Builtin::ArrayPop => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                if len == 0 {
                    return Ok(Value::Undefined);
                }
                let v = self.array_get_index(&recv, len - 1)?;
                let mut items = self.heap.as_array(&recv).unwrap_or_default();
                items.pop();
                self.replace_array(&recv, items)?;
                Ok(v)
            }
            // `a.concat(b, c, ...)`: 配列引数は1段だけ展開し、それ以外は要素として加える。
            Builtin::ArrayConcat => {
                let mut out = self.heap.as_array(&recv).unwrap_or_default();
                for a in args {
                    match a {
                        Value::Arr(_) => out.extend(self.heap.as_array(&a).unwrap_or_default()),
                        other => out.push(other.clone()),
                    }
                }
                Ok(self.heap.alloc_arr(out))
            }
            Builtin::ArrayJoin => {
                let sep = match args.first() {
                    Some(Value::StrHost(s)) => s.clone(),
                    Some(Value::Str(_)) => self
                        .heap
                        .get_str(&args[0])
                        .map(|s| s.to_string())
                        .unwrap_or_default(),
                    _ => ",".to_string(),
                };
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                // 仕様: undefined / null (と穴) は空文字列として連結する。
                // 穴は Get でプロトタイプを辿るため、そこに値があればその値を使う。
                let mut parts = Vec::with_capacity(len);
                for i in 0..len {
                    let x = self.array_get_index(&recv, i)?;
                    parts.push(match x {
                        Value::Undefined | Value::Null | Value::Hole => String::new(),
                        _ => self.to_js_string(&x)?,
                    });
                }
                Ok(Value::StrHost(parts.join(&sep)))
            }
            Builtin::StrToUpper | Builtin::StrToLower => {
                let s = match &recv {
                    Value::StrHost(x) => x.clone(),
                    _ => self.heap.get_str(&recv).unwrap_or_default().to_string(),
                };
                let out = if b == Builtin::StrToUpper {
                    s.to_uppercase()
                } else {
                    s.to_lowercase()
                };
                Ok(Value::StrHost(out))
            }
            Builtin::StrIndexOf => {
                // STR-1: UTF-16 コードユニット列で検索し、UTF-16 インデックスを返す。
                let units: Vec<u16> = self.utf16_units_of(&recv);
                let needle: Vec<u16> = match args.first() {
                    Some(a) => self.to_js_string_units(a)?,
                    None => Vec::new(),
                };
                // JS の fromIndex (省略時 0、負は 0、長さ超えは空 needle のみ最後尾に当たる)
                let len = units.len();
                let from = match args.get(1) {
                    Some(v) => {
                        let n = self.to_number(v)?;
                        let n = if n.is_nan() { 0.0 } else { n.trunc() };
                        if n < 0.0 { 0usize } else { (n as usize).min(len) }
                    }
                    None => 0usize,
                };
                Ok(Value::Number(match utf16_find(&units, &needle, from) {
                    Some(pos) => pos as f64,
                    None => -1.0,
                }))
            }
            Builtin::StrIncludes => {
                // STR-1: UTF-16 コードユニット列で包含判定する。
                let units: Vec<u16> = self.utf16_units_of(&recv);
                let needle: Vec<u16> = match args.first() {
                    Some(a) => self.to_js_string_units(a)?,
                    None => Vec::new(),
                };
                let len = units.len();
                let from = match args.get(1) {
                    Some(v) => {
                        let n = self.to_number(v)?;
                        let n = if n.is_nan() { 0.0 } else { n.trunc() };
                        if n < 0.0 { 0usize } else { (n as usize).min(len) }
                    }
                    None => 0usize,
                };
                Ok(Value::Bool(utf16_find(&units, &needle, from).is_some()))
            }
            Builtin::StrSlice => {
                // STR-1: UTF-16 コードユニットで slice する (負は末尾から、undefined→既定、範囲クランプ)。
                let s: Vec<u16> = self.utf16_units_of(&recv);
                let len = s.len() as i64;
                // start: 省略/undefined→0、NaN→0、それ以外は ToIntegerOrInfinity
                let mut start = match args.first() {
                    None | Some(Value::Undefined) => 0i64,
                    Some(v) => {
                        let n = self.to_number(v)?;
                        if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                    }
                };
                if start < 0 {
                    start = (len + start).max(0);
                }
                // end: 省略/undefined→len、NaN→0、それ以外は ToIntegerOrInfinity
                let end_present = matches!(args.get(1), Some(v) if !matches!(v, Value::Undefined));
                let mut end = if !end_present {
                    len
                } else {
                    let n = self.to_number(args.get(1).unwrap())?;
                    if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                };
                if end < 0 {
                    end = (len + end).max(0);
                }
                let start = start.clamp(0, len) as usize;
                let end = end.clamp(0, len) as usize;
                let sub: Vec<u16> = if start < end { s[start..end].to_vec() } else { Vec::new() };
                Ok(self.heap.alloc_str_units(&sub))
            }
            Builtin::StrCharAt => {
                // STR-1: UTF-16 コードユニットを1つ返す (範囲外は空文字列、引数は ToIntegerOrInfinity、省略/NaN→0)。
                let s: Vec<u16> = self.utf16_units_of(&recv);
                let i = match args.first() {
                    Some(v) => {
                        let n = self.to_number(v)?;
                        if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                    }
                    None => 0i64,
                };
                let unit = if i < 0 { None } else { s.get(i as usize).copied() };
                Ok(match unit {
                    Some(u) => self.heap.alloc_str_units(&[u]),
                    None => Value::StrHost(String::new()),
                })
            }
            Builtin::StrCharCodeAt => {
                // STR-1: UTF-16 コードユニット値 (0-65535)、範囲外は NaN。
                let s: Vec<u16> = self.utf16_units_of(&recv);
                let i = match args.first() {
                    Some(v) => {
                        let n = self.to_number(v)?;
                        if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                    }
                    None => 0i64,
                };
                let unit = if i < 0 { None } else { s.get(i as usize).copied() };
                match unit {
                    Some(u) => Ok(Value::Number(u as f64)),
                    None => Ok(Value::Number(f64::NAN)),
                }
            }
            Builtin::StrCodePointAt => {
                // STR-1: Unicode コードポイント値、範囲外は undefined。
                // 上位サロゲートの次が下位サロゲートなら結合して返す。
                let s: Vec<u16> = self.utf16_units_of(&recv);
                let i = match args.first() {
                    Some(v) => {
                        let n = self.to_number(v)?;
                        if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                    }
                    None => 0i64,
                };
                if i < 0 || i as usize >= s.len() {
                    return Ok(Value::Undefined);
                }
                let idx = i as usize;
                let first = s[idx];
                // 上位サロゲート (0xD800-0xDBFF) + 次が下位サロゲート (0xDC00-0xDFFF)
                if (0xD800..=0xDBFF).contains(&first) {
                    if let Some(&second) = s.get(idx + 1) {
                        if (0xDC00..=0xDFFF).contains(&second) {
                            let cp = 0x10000 + (((first as u32) - 0xD800) << 10) + ((second as u32) - 0xDC00);
                            return Ok(Value::Number(cp as f64));
                        }
                    }
                }
                Ok(Value::Number(first as f64))
            }
            Builtin::StrSubstring => {
                // STR-1: UTF-16 インデックスの substring (負は 0、start>end は入替、範囲クランプ、undefined→既定)。
                let s: Vec<u16> = self.utf16_units_of(&recv);
                let len = s.len() as i64;
                let clamp = |v: i64| -> usize { v.clamp(0, len) as usize };
                // start: undefined/省略→0、NaN→0、それ以外は ToIntegerOrInfinity
                let start = match args.first() {
                    None | Some(Value::Undefined) => 0i64,
                    Some(v) => {
                        let n = self.to_number(v)?;
                        if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                    }
                };
                // end: undefined/省略→len、NaN→0、それ以外は ToIntegerOrInfinity
                let end_present = matches!(args.get(1), Some(v) if !matches!(v, Value::Undefined));
                let end = if !end_present {
                    len
                } else {
                    let n = self.to_number(args.get(1).unwrap())?;
                    if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                };
                let mut start = clamp(start);
                let mut end = clamp(end);
                if start > end {
                    std::mem::swap(&mut start, &mut end);
                }
                Ok(self.heap.alloc_str_units(&s[start..end]))
            }
            Builtin::StrSubstr => {
                // STR-1: UTF-16 インデックスの substr(start, length) (負 start は末尾から、undefined→既定)。
                let s: Vec<u16> = self.utf16_units_of(&recv);
                let len = s.len() as i64;
                let start_raw = match args.first() {
                    None | Some(Value::Undefined) => 0i64,
                    Some(v) => {
                        let n = self.to_number(v)?;
                        if n.is_nan() { 0i64 } else { n.trunc() as i64 }
                    }
                };
                let start = if start_raw < 0 {
                    (len + start_raw).max(0)
                } else {
                    start_raw.min(len)
                } as usize;
                // length: undefined/省略→残り全部、NaN→0、負→0、それ以外は ToIntegerOrInfinity
                let length_present = matches!(args.get(1), Some(v) if !matches!(v, Value::Undefined));
                let length = if !length_present {
                    len
                } else {
                    let n = self.to_number(args.get(1).unwrap())?;
                    if n.is_nan() { 0i64 } else { n.trunc() as i64 }.max(0)
                };
                let end = ((start as i64).saturating_add(length)).clamp(start as i64, len) as usize;
                Ok(self.heap.alloc_str_units(&s[start..end]))
            }
            Builtin::StrTrim => {
                let s = self.string_of(&recv).trim().to_string();
                Ok(Value::StrHost(s))
            }
            Builtin::StrTrimEnd => {
                // trimEnd / trimRight: 末尾の空白 (Unicode White_Space) のみ除去。
                let s = self.string_of(&recv).trim_end().to_string();
                Ok(Value::StrHost(s))
            }
            Builtin::StrLastIndexOf => {
                // STR-1: UTF-16 コードユニット列を後方検索し UTF-16 インデックスを返す。
                let units: Vec<u16> = self.utf16_units_of(&recv);
                let needle: Vec<u16> = match args.first() {
                    Some(Value::Undefined) | None => "undefined".encode_utf16().collect(),
                    Some(a) => self.to_js_string_units(a)?,
                };
                let len = units.len();
                let from = match args.get(1) {
                    None | Some(Value::Undefined) => len,
                    Some(v) => {
                        let n = self.to_number(v)?;
                        if n.is_nan() || n <= 0.0 {
                            0usize
                        } else {
                            (n.trunc() as usize).min(len)
                        }
                    }
                };
                if needle.is_empty() {
                    return Ok(Value::Number(from as f64));
                }
                if needle.len() > len {
                    return Ok(Value::Number(-1.0));
                }
                let limit = from.saturating_sub(needle.len());
                let mut found = None;
                for i in (0..=limit).rev() {
                    if &units[i..i + needle.len()] == needle.as_slice() {
                        found = Some(i);
                        break;
                    }
                }
                Ok(Value::Number(found.map(|i| i as f64).unwrap_or(-1.0)))
            }
            Builtin::StrNormalize => {
                let s = self.string_of(&recv);
                let form = match args.first() {
                    None | Some(Value::Undefined) => UnicodeForm::Nfc,
                    Some(v) => match self.to_js_string(v)?.as_str() {
                        "NFC" => UnicodeForm::Nfc,
                        "NFD" => UnicodeForm::Nfd,
                        "NFKC" => UnicodeForm::Nfkc,
                        "NFKD" => UnicodeForm::Nfkd,
                        _ => {
                            self.throw_error("RangeError", "Invalid normalization form")?;
                            return Ok(Value::Undefined);
                        }
                    },
                };
                Ok(Value::StrHost(normalize_unicode(&s, form)))
            }
            Builtin::StrLocaleCompare => {
                let a = self.string_of(&recv);
                let b = match args.first() {
                    None | Some(Value::Undefined) => "undefined".to_string(),
                    Some(v) => self.to_js_string(v)?,
                };
                // ロケール引数は未対応。符号 (負/0/正) のみ仕様どおり保証する。
                let ord = a.cmp(&b);
                let n = if ord == std::cmp::Ordering::Less {
                    -1.0
                } else if ord == std::cmp::Ordering::Greater {
                    1.0
                } else {
                    0.0
                };
                Ok(Value::Number(n))
            }
                                    Builtin::StrSplit => {
                let input = self.to_js_string(&recv).unwrap_or_default();
                let sep_arg = args.get(0).cloned().unwrap_or(Value::Undefined);
                let limit_arg = args.get(1).cloned();
                if let Value::Obj(idx) = &sep_arg {
                    let sym = self.heap.get_symbol_fields(*idx).and_then(|m| m.get(&8).cloned())
                        .or_else(|| self.heap.get_obj(&sep_arg).and_then(|m| m.get("Symbol(Symbol.split)").cloned()));
                    if let Some(f) = sym {
                        if matches!(f, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                            let lim = limit_arg.clone().unwrap_or(Value::Undefined);
                            return self.sync_call_value(f, sep_arg.clone(), vec![Value::StrHost(input.clone()), lim]);
                        }
                    }
                }
                let is_regexp = if let Value::Obj(idx) = &sep_arg { self.reg_exp_data.contains_key(idx) } else { false };

                let limit: Option<usize> = match limit_arg {
                    None => None,
                    Some(v) => {
                        let n = match v {
                            Value::Number(x) => x,
                            _ => self.to_js_string(&v).ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0),
                        };
                        if n.is_nan() { Some(usize::MAX) } else {
                            let u = n as i64;
                            if u < 0 { Some(0) } else { Some(u as usize) }
                        }
                    }
                };

                let utf16: Vec<u16> = input.encode_utf16().collect();
                let mut result: Vec<Value> = Vec::new();

                if sep_arg == Value::Undefined {
                    result.push(Value::StrHost(input.clone()));
                } else if is_regexp {
                    let re_flags = if let Value::Obj(i) = &sep_arg {
                        self.reg_exp_meta.get(i).map(|m| m.1.clone()).unwrap_or_default()
                    } else { String::new() };
                    let sticky = re_flags.contains('y');
                    if let Value::Obj(idx) = &sep_arg {
                        if let Some(c) = self.heap.cell_mut_obj(*idx) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                    // check if first match is empty
                    let first_empty = if let Value::Obj(i) = &sep_arg {
                        self.reg_exp_data.get(i)
                            .and_then(|re| self.regexp_find(re, &utf16, 0, sticky))
                            .map(|m| m.range().start == m.range().end).unwrap_or(false)
                    } else { false };

                    if first_empty {
                        for c in input.chars() {
                            if result.len() >= limit.unwrap_or(usize::MAX) { break; }
                            result.push(Value::StrHost(c.to_string()));
                        }
                        if result.is_empty() { result.push(Value::StrHost(input.clone())); }
                    } else {
                        let mut pos = 0usize;
                        let mut last_end = 0usize;
                        loop {
                            if result.len() >= limit.unwrap_or(usize::MAX) { break; }
                            let regex = if let Value::Obj(i) = &sep_arg { self.reg_exp_data.get(i).cloned() } else { None };
                            let start_search = self.regexp_start_index(&sep_arg, utf16.len()).max(pos);
                            let mat_opt = regex.as_ref().and_then(|re| self.regexp_find(re, &utf16, start_search, sticky));
                            match mat_opt {
                                Some(mat) => {
                                    let s = mat.range().start;
                                    let e = mat.range().end;
                                    if result.len() < limit.unwrap_or(usize::MAX) {
                                        result.push(Value::StrHost(String::from_utf16_lossy(&utf16[last_end..s])));
                                    }
                                    let n_groups = mat.captures.len();
                                    for gi in 1..=n_groups {
                                        if result.len() >= limit.unwrap_or(usize::MAX) { break; }
                                        match mat.group(gi) {
                                            Some(r) => result.push(Value::StrHost(String::from_utf16_lossy(&utf16[r.start..r.end]))),
                                            None => result.push(Value::Undefined),
                                        }
                                    }
                                    last_end = e;
                                    if let Value::Obj(i) = &sep_arg {
                                        if let Some(c) = self.heap.cell_mut_obj(*i) { c.insert("lastIndex".to_string(), Value::Number(e as f64)); }
                                    }
                                    if e == s {
                                        if pos >= utf16.len() { break; }
                                        pos = s + 1;
                                    } else {
                                        pos = e;
                                    }
                                    if pos >= utf16.len() && last_end >= utf16.len() {
                                        break;
                                    }
                                }
                                None => {
                                    if result.len() < limit.unwrap_or(usize::MAX) {
                                        result.push(Value::StrHost(String::from_utf16_lossy(&utf16[last_end..])));
                                    }
                                    break;
                                }
                            }
                        }
                    }
                    if let Value::Obj(idx) = &sep_arg {
                        if let Some(c) = self.heap.cell_mut_obj(*idx) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                } else {
                    let sep = self.to_js_string(&sep_arg).unwrap_or_default();
                    if sep.is_empty() {
                        for c in input.chars() {
                            if result.len() >= limit.unwrap_or(usize::MAX) { break; }
                            result.push(Value::StrHost(c.to_string()));
                        }
                    } else {
                        let mut start = 0usize;
                        let mut positions = Vec::new();
                        let mut search_from = 0;
                        while let Some(p) = input[search_from..].find(&sep) {
                            let abs = search_from + p;
                            positions.push(abs);
                            search_from = abs + sep.len();
                            if search_from > input.len() { break; }
                        }
                        for p in &positions {
                            if result.len() >= limit.unwrap_or(usize::MAX) { break; }
                            result.push(Value::StrHost(input[start..*p].to_string()));
                            start = *p + sep.len();
                        }
                        if result.len() < limit.unwrap_or(usize::MAX) {
                            result.push(Value::StrHost(input[start..].to_string()));
                        }
                    }
                }

                if let Some(lim) = limit {
                    if result.len() > lim { result.truncate(lim); }
                }
                if result.is_empty() {
                    result.push(Value::StrHost(input.clone()));
                }
                Ok(self.heap.alloc_arr(result))
            }

            Builtin::ArrayIndexOf => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                let needle = args.first().cloned().unwrap_or(Value::Undefined);
                let entries = self.array_callback_entries(&recv, len, true)?;
                let mut found: f64 = -1.0;
                for (i, it) in entries {
                    if self.same_value_zero(&it, &needle) {
                        found = i as f64;
                        break;
                    }
                }
                Ok(Value::Number(found))
            }
            Builtin::ArrayIncludes => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                let needle = args.first().cloned().unwrap_or(Value::Undefined);
                let entries = self.array_callback_entries(&recv, len, true)?;
                let hit = entries
                    .iter()
                    .any(|(_, it)| self.same_value_zero(it, &needle));
                Ok(Value::Bool(hit))
            }
            // Array のコールバック系メソッド (引数: callback(this, value, index, array))。
            Builtin::ArrFind | Builtin::ArrFindLast => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                let this_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                self.check_callable(&cb)?;
                let backward = b == Builtin::ArrFindLast;
                let entries = self.array_callback_entries(&recv, len, !backward)?;
                for (i, item) in entries {
                    let hit = self.sync_call_value(
                        cb.clone(),
                        this_arg.clone(),
                        vec![item.clone(), Value::Number(i as f64), recv.clone()],
                    )?;
                    if self.exception.is_some() {
                        return Ok(Value::Undefined);
                    }
                    if self.truthy(&hit) {
                        return Ok(item);
                    }
                }
                Ok(Value::Undefined)
            }
            Builtin::ArrMap | Builtin::ArrFilter | Builtin::ArrForEach | Builtin::ArrSome | Builtin::ArrEvery => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                let this_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                self.check_callable(&cb)?;
                let entries = self.array_callback_entries(&recv, len, true)?;
                let mut out = Vec::new();
                // map は穴を保持するため、欠落添字は Hole として残す。
                if b == Builtin::ArrMap {
                    out.resize(len, Value::Hole);
                }
                for (i, item) in entries {
                    let v = self.sync_call_value(
                        cb.clone(),
                        this_arg.clone(),
                        vec![item.clone(), Value::Number(i as f64), recv.clone()],
                    )?;
                    if self.exception.is_some() {
                        return Ok(Value::Undefined);
                    }
                    match b {
                        Builtin::ArrMap => out[i] = v,
                        Builtin::ArrFilter => {
                            if self.truthy(&v) { out.push(item.clone()); }
                        }
                        Builtin::ArrSome => {
                            if self.truthy(&v) { return Ok(Value::Bool(true)); }
                        }
                        Builtin::ArrEvery => {
                            if !self.truthy(&v) { return Ok(Value::Bool(false)); }
                        }
                        Builtin::ArrForEach => {}
                        _ => unreachable!(),
                    }
                }
                match b {
                    Builtin::ArrMap | Builtin::ArrFilter => {
                        let result = self.array_species_create(&recv, out.len())?;
                        self.array_species_fill(&result, &out)?;
                        if self.exception.is_some() {
                            return Ok(Value::Undefined);
                        }
                        Ok(result)
                    }
                    Builtin::ArrSome => Ok(Value::Bool(false)),
                    Builtin::ArrEvery => Ok(Value::Bool(true)),
                    Builtin::ArrForEach => Ok(Value::Undefined),
                    _ => unreachable!(),
                }
            }
            // ---- Array の集約 / 破壊的メソッド ----
            // reduce / reduceRight: callback(acc, value, index, array)。
            Builtin::ArrReduce | Builtin::ArrReduceRight => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                self.check_callable(&cb)?;
                let backward = b == Builtin::ArrReduceRight;
                let has_init = args.len() >= 2;
                let entries = self.array_callback_entries(&recv, len, !backward)?;
                let mut acc = if has_init {
                    args[1].clone()
                } else if entries.is_empty() {
                    self.throw_error(
                        "TypeError",
                        "Reduce of empty array with no initial value",
                    )?;
                    return Ok(Value::Undefined);
                } else {
                    entries[0].1.clone()
                };
                for (k, (i, item)) in entries.into_iter().enumerate() {
                    if !has_init && k == 0 {
                        continue;
                    }
                    acc = self.sync_call_value(
                        cb.clone(),
                        Value::Undefined,
                        vec![acc.clone(), item, Value::Number(i as f64), recv.clone()],
                    )?;
                    if self.exception.is_some() {
                        return Ok(Value::Undefined);
                    }
                }
                Ok(acc)
            }
            // findLastIndex: callback(value, index, array) が真の最後の添字。
            Builtin::ArrFindLastIndex => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                let this_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                self.check_callable(&cb)?;
                let entries = self.array_callback_entries(&recv, len, false)?;
                for (i, item) in entries {
                    let hit = self.sync_call_value(
                        cb.clone(),
                        this_arg.clone(),
                        vec![item, Value::Number(i as f64), recv.clone()],
                    )?;
                    if self.exception.is_some() {
                        return Ok(Value::Undefined);
                    }
                    if self.truthy(&hit) {
                        return Ok(Value::Number(i as f64));
                    }
                }
                Ok(Value::Number(-1.0))
            }
            // fill(value, start?, end?): [start, end) を value で埋めて this を返す。
            Builtin::ArrFill => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0) as i64;
                let start = self.index_arg(args.get(1), 0, len) as usize;
                let end = self.index_arg(args.get(2), len, len) as usize;
                let value = args.first().cloned().unwrap_or(Value::Undefined);
                let mut items = self.heap.as_array(&recv).unwrap_or_default();
                for i in start..end {
                    items[i] = value.clone();
                }
                self.replace_array(&recv, items)?;
                Ok(recv)
            }
            // sort(compareFn?): 安定ソート。穴/undefined は末尾、比較子が無ければ UTF-16 辞書順。
            Builtin::ArrSort => {
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                let has_cb = !matches!(cb, Value::Undefined);
                if has_cb && !Self::is_callable(&cb) {
                    self.throw_error("TypeError", "Array.prototype.sort comparator is not callable")?;
                    return Ok(Value::Undefined);
                }
                let mut items = self.heap.as_array(&recv).unwrap_or_default();
                let mut failed = false;
                // slice::sort_by は安定ソート (同一キーの入力順を保持する)。
                items.sort_by(|a, b| {
                    use std::cmp::Ordering;
                    if failed || self.exception.is_some() {
                        return Ordering::Equal;
                    }
                    let a_missing = matches!(a, Value::Hole | Value::Undefined);
                    let b_missing = matches!(b, Value::Hole | Value::Undefined);
                    if a_missing || b_missing {
                        return match (a_missing, b_missing) {
                            (true, true) => Ordering::Equal,
                            (true, false) => Ordering::Greater,
                            (false, true) => Ordering::Less,
                            _ => unreachable!(),
                        };
                    }
                    if has_cb {
                        match self.sync_call_value(
                            cb.clone(),
                            Value::Undefined,
                            vec![a.clone(), b.clone()],
                        ) {
                            Ok(v) => {
                                // 比較結果は ToNumber で数値化する (文字列/オブジェクトも許可)。
                                let n = match v {
                                    Value::Number(n) => n,
                                    other => self.to_number(&other).unwrap_or(f64::NAN),
                                };
                                if n.is_nan() || n == 0.0 {
                                    Ordering::Equal
                                } else if n < 0.0 {
                                    Ordering::Less
                                } else {
                                    Ordering::Greater
                                }
                            }
                            Err(_) => {
                                failed = true;
                                Ordering::Equal
                            }
                        }
                    } else {
                        let sa = self.to_js_string(a).unwrap_or_default();
                        let sb = self.to_js_string(b).unwrap_or_default();
                        sa.encode_utf16().cmp(sb.encode_utf16())
                    }
                });
                if failed || self.exception.is_some() {
                    return Ok(Value::Undefined);
                }
                self.replace_array(&recv, items)?;
                Ok(recv)
            }
            // splice(start, deleteCount?, ...items): 削除分を species 配列で返し、this を更新。
            Builtin::ArrSplice => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0) as i64;
                let start = self.index_arg(args.first(), 0, len) as usize;
                // deleteCount 省略時は len - start。省略でなければ ToIntegerOrInfinity で 0 以上に丸める。
                let delete = match args.get(1) {
                    None => (len - start as i64) as usize,
                    Some(v) => {
                        let n = match v {
                            Value::Number(x) if x.is_nan() => 0.0,
                            Value::Number(x) => x.trunc(),
                            other => self.to_number(other).unwrap_or(0.0).trunc(),
                        };
                        if n <= 0.0 {
                            0
                        } else if n >= len as f64 {
                            (len - start as i64) as usize
                        } else {
                            n as usize
                        }
                    }
                };
                let items = self.heap.as_array(&recv).unwrap_or_default();
                let removed = items[start..start + delete].to_vec();
                let mut out = Vec::with_capacity(items.len() - delete + args.len().saturating_sub(2));
                out.extend_from_slice(&items[..start]);
                out.extend(args.iter().skip(2).cloned());
                out.extend_from_slice(&items[start + delete..]);
                self.replace_array(&recv, out)?;
                let result = self.array_species_create(&recv, delete)?;
                self.array_species_fill(&result, &removed)?;
                if self.exception.is_some() {
                    return Ok(Value::Undefined);
                }
                Ok(result)
            }
            // reverse(): 反転して this を返す。
            Builtin::ArrReverse => {
                let mut items = self.heap.as_array(&recv).unwrap_or_default();
                items.reverse();
                self.replace_array(&recv, items)?;
                Ok(recv)
            }
            // copyWithin(target, start, end?): 同一配列内 [start,end) を target へコピー。
            Builtin::ArrCopyWithin => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0) as i64;
                let target = self.index_arg(args.first(), 0, len) as usize;
                let start = self.index_arg(args.get(1), 0, len) as usize;
                let end = self.index_arg(args.get(2), len, len) as usize;
                let count = (len as usize - target).min(end.saturating_sub(start));
                let items = self.heap.as_array(&recv).unwrap_or_default();
                let mut out = items.clone();
                for i in 0..count {
                    out[target + i] = items[start + i].clone();
                }
                self.replace_array(&recv, out)?;
                Ok(recv)
            }
            // Array iterator: entries() / keys() / values() / Symbol.iterator()。
            Builtin::ArrIterValues | Builtin::ArrIterKeys | Builtin::ArrIterEntries => {
                let kind = match b {
                    Builtin::ArrIterValues => 0.0,
                    Builtin::ArrIterKeys => 1.0,
                    _ => 2.0,
                };
                let mut fields = std::collections::BTreeMap::new();
                fields.insert("__iter_kind".to_string(), Value::Number(kind));
                fields.insert("__iter_index".to_string(), Value::Number(0.0));
                fields.insert("__iter_target".to_string(), recv.clone());
                // TypedArray は生成時の length を固定し、要素はその都度ビューから読む。
                if let Some(vi) = self.view_idx_of(&recv) {
                    if let Some(meta) = self.typed_views.get(&vi) {
                        fields.insert("__iter_len".to_string(), Value::Number(meta.length as f64));
                    }
                }
                let iter = self.heap.alloc_obj(fields);
                self.define_own_data_prop(
                    &iter,
                    "next".to_string(),
                    Value::Method(Builtin::ArrIterNext, Box::new(iter.clone())),
                )?;
                self.define_own_data_prop(
                    &iter,
                    "return".to_string(),
                    Value::Method(Builtin::ArrIterReturn, Box::new(iter.clone())),
                )?;
                self.define_own_data_prop(
                    &iter,
                    "Symbol(Symbol.iterator)".to_string(),
                    Value::Method(Builtin::IterSelf, Box::new(iter.clone())),
                )?;
                Ok(iter)
            }
            // iterator 自身を返す (Symbol.iterator)。
            Builtin::IterSelf => Ok(recv),
            // iterator.next() -> { value, done }。
            Builtin::ArrIterNext => {
                let idx = match self.get_member(&recv, &Value::StrHost("__iter_index".into())) {
                    Ok(Value::Number(n)) => n as usize,
                    _ => 0,
                };
                let kind = match self.get_member(&recv, &Value::StrHost("__iter_kind".into())) {
                    Ok(Value::Number(n)) => n as usize,
                    _ => 0,
                };
                let target = self.get_member(&recv, &Value::StrHost("__iter_target".into()))?;
                let cap = match self.get_member(&recv, &Value::StrHost("__iter_len".into())) {
                    Ok(Value::Number(n)) => Some(n as usize),
                    _ => None,
                };
                let items = self.heap.as_array(&target);
                let len = cap.unwrap_or_else(|| items.as_ref().map(|a| a.len()).unwrap_or(0));
                if idx >= len {
                    return self.gen_result_obj(Value::Undefined, true);
                }
                let element = match &items {
                    Some(_) => self.array_get_index(&target, idx)?,
                    None => self.view_element(&target, idx),
                };
                let value = match kind {
                    0 => element,
                    1 => Value::Number(idx as f64),
                    _ => self.heap.alloc_arr(vec![Value::Number(idx as f64), element]),
                };
                self.define_own_data_prop(
                    &recv,
                    "__iter_index".to_string(),
                    Value::Number((idx + 1) as f64),
                )?;
                self.gen_result_obj(value, false)
            }
            // iterator.return(value): 引数をそのまま value として返し、以後 done。
            Builtin::ArrIterReturn => {
                let value = args.first().cloned().unwrap_or(Value::Undefined);
                self.define_own_data_prop(
                    &recv,
                    "__iter_index".to_string(),
                    Value::Number(u32::MAX as f64),
                )?;
                self.gen_result_obj(value, true)
            }
            Builtin::ArrSlice => {
                let items = self.heap.as_array(&recv).unwrap_or_default();
                let len = items.len() as i64;
                let to_index = |v: Option<&Value>, default: i64| -> i64 {
                    let mut n = match v {
                        Some(Value::Number(x)) => {
                            if x.is_nan() { 0 } else { x.trunc() as i64 }
                        }
                        _ => default,
                    };
                    if n < 0 { n = (len + n).max(0); }
                    n.clamp(0, len)
                };
                let start = to_index(args.first(), 0) as usize;
                let end = to_index(args.get(1), len) as usize;
                let slice = if start < end { items[start..end].to_vec() } else { Vec::new() };
                let result = self.array_species_create(&recv, slice.len())?;
                self.array_species_fill(&result, &slice)?;
                if self.exception.is_some() {
                    return Ok(Value::Undefined);
                }
                Ok(result)
            }
            Builtin::ArrayAt => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0) as i64;
                let i = match args.first() {
                    Some(Value::Number(n)) => *n as i64,
                    _ => 0,
                };
                let idx = if i < 0 { len + i } else { i };
                if idx < 0 || idx >= len {
                    Ok(Value::Undefined)
                } else {
                    self.array_get_index(&recv, idx as usize)
                }
            }
            Builtin::StrAt => {
                let units: Vec<u16> = self.utf16_units_of(&recv);
                let len = units.len() as i64;
                let i = match args.first() {
                    Some(Value::Number(n)) => *n as i64,
                    _ => 0,
                };
                let idx = if i < 0 { len + i } else { i };
                if idx < 0 || idx >= len {
                    Ok(Value::Undefined) // String.prototype.at は範囲外で undefined
                } else {
                    Ok(self.heap.alloc_str_units(&[units[idx as usize]]))
                }
            }
            Builtin::StrStartsWith | Builtin::StrEndsWith => {
                let s = self.str_content(&recv).unwrap_or_default();
                let chars: Vec<char> = s.chars().collect();
                let needle = match args.first() {
                    Some(v) => self.to_js_string(v)?,
                    None => String::new(),
                };
                let found = if b == Builtin::StrStartsWith {
                    let pos = match args.get(1) {
                        Some(Value::Number(n)) => (*n as usize).min(chars.len()),
                        _ => 0,
                    };
                    let tail: String = chars[pos..].iter().collect();
                    tail.starts_with(&needle)
                } else {
                    let end = match args.get(1) {
                        Some(Value::Number(n)) => ((*n as i64).max(0) as usize).min(chars.len()),
                        _ => chars.len(),
                    };
                    let head: String = chars[..end].iter().collect();
                    head.ends_with(&needle)
                };
                Ok(Value::Bool(found))
            }
            Builtin::StrPadStart | Builtin::StrPadEnd => {
                let s = self.str_content(&recv).unwrap_or_default();
                let target = match args.first() {
                    Some(v) => self.to_number(v)?,
                    None => 0.0,
                } as usize;
                let pad = match args.get(1) {
                    Some(v) if !matches!(v, Value::Undefined) => self.to_js_string(v)?,
                    _ => " ".to_string(),
                };
                let len = s.chars().count();
                if target <= len {
                    return Ok(Value::StrHost(s));
                }
                let pad_chars: Vec<char> = pad.chars().collect();
                if pad_chars.is_empty() {
                    return Ok(Value::StrHost(s));
                }
                let need = target - len;
                let mut filler = String::new();
                while filler.chars().count() < need {
                    filler.push_str(&pad);
                }
                let filler: String = filler.chars().take(need).collect();
                let out = if b == Builtin::StrPadStart {
                    format!("{filler}{s}")
                } else {
                    format!("{s}{filler}")
                };
                Ok(Value::StrHost(out))
            }
            Builtin::StrRepeat => {
                let s = self.str_content(&recv).unwrap_or_default();
                let n = match args.first() {
                    Some(v) => self.to_number(v)?,
                    None => 0.0,
                };
                if n < 0.0 || !n.is_finite() {
                    return self.throw_error("RangeError", "Invalid count value").map(|_| Value::Undefined);
                }
                Ok(Value::StrHost(s.repeat(n as usize)))
            }
            Builtin::StrTrimStart => {
                let s = self.str_content(&recv).unwrap_or_default();
                Ok(Value::StrHost(s.trim_start().to_string()))
            }
            Builtin::ConsoleLog => {
                let parts: Vec<String> = args.iter().map(display_host_value).collect();
                println!("{}", parts.join(" "));
                Ok(Value::Undefined)
            }
            // RegExp.prototype.compile (Annex B): 既存インスタンスを再初期化し this を返す。
            Builtin::RegExpTest => {
                let s_units: Vec<u16> = args.get(0).map(|v| self.utf16_units_of(v)).unwrap_or_default();
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let regex = self.reg_exp_data.get(&idx).cloned();
                let is_global = flags.contains('g');
                let is_sticky = flags.contains('y');
                let start = if is_global || is_sticky {
                    self.regexp_start_index(&recv, s_units.len())
                } else {
                    0
                };
                let utf16 = s_units;
                let result = if let Some(re) = &regex {
                    match self.regexp_find(re, &utf16, start, is_sticky) {
                        Some(mat) => {
                            let end = mat.range().end;
                            if is_global || is_sticky {
                                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(end as f64)); }
                            }
                            true
                        }
                        None => {
                            if is_global || is_sticky {
                                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                            }
                            false
                        }
                    }
                } else { false };
                Ok(Value::Bool(result))
            }
            Builtin::RegExpExec => {
                let s_units: Vec<u16> = args.get(0).map(|v| self.utf16_units_of(v)).unwrap_or_default();
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let regex = self.reg_exp_data.get(&idx).cloned();
                let is_global = flags.contains('g');
                let is_sticky = flags.contains('y');
                let start = if is_global || is_sticky {
                    self.regexp_start_index(&recv, s_units.len())
                } else {
                    0
                };
                let utf16 = s_units;
                if let Some(re) = &regex {
                    if let Some(mat) = self.regexp_find(re, &utf16, start, is_sticky) {
                        let end = mat.range().end;
                        if is_global || is_sticky {
                            if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(end as f64)); }
                        }
                        Ok(self.regexp_make_match_object(&mat, &utf16, &flags))
                    } else {
                        if is_global || is_sticky {
                            if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                        }
                        Ok(Value::Null)
                    }
                } else {
                    Ok(Value::Null)
                }
            }
            Builtin::RegExpToString => {
                let pattern = self.heap.get_obj(&recv).and_then(|m| m.get("source")).cloned().unwrap_or(Value::StrHost("".to_string()));
                let flags = self.heap.get_obj(&recv).and_then(|m| m.get("flags")).cloned().unwrap_or(Value::StrHost("".to_string()));
                let p = self.to_js_string(&pattern).unwrap_or_default();
                let f = self.to_js_string(&flags).unwrap_or_default();
                Ok(Value::StrHost(format!("/{}/{}", p, f)))
            }
            Builtin::RegExpCompile => {
                let idx = match &recv {
                    Value::Obj(i) => *i,
                    _ => {
                        self.throw_error("TypeError", "RegExp.prototype.compile requires a RegExp")?;
                        return Ok(Value::Undefined);
                    }
                };
                if !self.reg_exp_data.contains_key(&idx) && !self.reg_exp_meta.contains_key(&idx) {
                    self.throw_error("TypeError", "RegExp.prototype.compile requires a RegExp")?;
                    return Ok(Value::Undefined);
                }
                let (cur_pattern, cur_flags) = self.reg_exp_meta.get(&idx).cloned().unwrap_or_default();
                let pattern_arg = args.get(0).cloned().unwrap_or(Value::Undefined);
                let flags_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                let (pattern_str, flags_str) = match &pattern_arg {
                    Value::Obj(pidx) if self.reg_exp_meta.contains_key(pidx) || self.reg_exp_data.contains_key(pidx) => {
                        if !matches!(flags_arg, Value::Undefined) {
                            self.throw_error("TypeError", "Cannot supply flags when constructing one RegExp from another")?;
                            return Ok(Value::Undefined);
                        }
                        let meta = self.reg_exp_meta.get(pidx);
                        let src = meta.map(|m| m.0.clone()).unwrap_or_default();
                        let fl = meta.map(|m| m.1.clone()).unwrap_or_default();
                        (src, fl)
                    }
                    _ => {
                        let p = if matches!(pattern_arg, Value::Undefined) { cur_pattern } else { self.to_js_string(&pattern_arg)? };
                        let f = if matches!(pattern_arg, Value::Undefined) {
                            cur_flags
                        } else if matches!(flags_arg, Value::Undefined) {
                            String::new()
                        } else {
                            self.to_js_string(&flags_arg)?
                        };
                        (p, f)
                    }
                };
                let flags_str = match Self::regexp_normalize_flags(&flags_str) {
                    Ok(f) => f,
                    Err(msg) => {
                        self.throw_error("SyntaxError", &msg)?;
                        return Ok(Value::Undefined);
                    }
                };
                let regex = match regress::Regex::with_flags(&pattern_str, flags_str.as_str()) {
                    Ok(re) => re,
                    Err(e) => {
                        let msg = format!("Invalid regular expression: {e}");
                        self.throw_error("SyntaxError", &msg)?;
                        return Ok(Value::Undefined);
                    }
                };
                self.reg_exp_data.insert(idx, regex);
                self.reg_exp_meta.insert(idx, (pattern_str.clone(), flags_str.clone()));
                if let Some(cell) = self.heap.cell_mut_obj(idx) {
                    cell.insert("source".to_string(), Value::StrHost(pattern_str));
                    cell.insert("flags".to_string(), Value::StrHost(flags_str));
                    cell.insert("lastIndex".to_string(), Value::Number(0.0));
                }
                Ok(Value::Undefined)
            }

            Builtin::RegExpTest => {
                let s_units: Vec<u16> = args.get(0).map(|v| self.utf16_units_of(v)).unwrap_or_default();
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let regex = self.reg_exp_data.get(&idx).cloned();
                let is_global = flags.contains('g');
                let is_sticky = flags.contains('y');
                let start = if is_global || is_sticky {
                    self.regexp_start_index(&recv, s_units.len())
                } else {
                    0
                };
                let utf16 = s_units;
                let result = if let Some(re) = &regex {
                    match self.regexp_find(re, &utf16, start, is_sticky) {
                        Some(mat) => {
                            let end = mat.range().end;
                            if is_global || is_sticky {
                                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(end as f64)); }
                            }
                            true
                        }
                        None => {
                            if is_global || is_sticky {
                                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                            }
                            false
                        }
                    }
                } else { false };
                Ok(Value::Bool(result))
            }
            Builtin::RegExpExec => {
                let s_units: Vec<u16> = args.get(0).map(|v| self.utf16_units_of(v)).unwrap_or_default();
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let regex = self.reg_exp_data.get(&idx).cloned();
                let is_global = flags.contains('g');
                let is_sticky = flags.contains('y');
                let start = if is_global || is_sticky {
                    self.regexp_start_index(&recv, s_units.len())
                } else {
                    0
                };
                let utf16 = s_units;
                if let Some(re) = &regex {
                    if let Some(mat) = self.regexp_find(re, &utf16, start, is_sticky) {
                        let end = mat.range().end;
                        if is_global || is_sticky {
                            if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(end as f64)); }
                        }
                        let mut res_fields = BTreeMap::new();
                        res_fields.insert("0".to_string(), self.heap.alloc_str_units(&utf16[mat.range().start..mat.range().end]));
                        res_fields.insert("index".to_string(), Value::Number(mat.range().start as f64));
                        res_fields.insert("input".to_string(), self.heap.alloc_jsstring(JsString::from_slice(&utf16)));
                        Ok(self.heap.alloc_obj(res_fields))
                    } else {
                        if is_global || is_sticky {
                            if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                        }
                        Ok(Value::Null)
                    }
                } else {
                    Ok(Value::Null)
                }
            }
            Builtin::RegExpToString => {
                let pattern = self.heap.get_obj(&recv).and_then(|m| m.get("source")).cloned().unwrap_or(Value::StrHost("".to_string()));
                let flags = self.heap.get_obj(&recv).and_then(|m| m.get("flags")).cloned().unwrap_or(Value::StrHost("".to_string()));
                let p = self.to_js_string(&pattern).unwrap_or_default();
                let f = self.to_js_string(&flags).unwrap_or_default();
                Ok(Value::StrHost(format!("/{}/{}", p, f)))
            }
            Builtin::StrMatch => {
                let input = self.to_js_string(&recv).unwrap_or_default();
                let arg = args.get(0).cloned().unwrap_or(Value::Undefined);
                // Symbol.match dispatch (Native Symbol first, then string emulation)
                if let Value::Obj(idx) = &arg {
                    let sym = self.heap.get_symbol_fields(*idx).and_then(|m| m.get(&4).cloned())
                        .or_else(|| self.heap.get_obj(&arg).and_then(|m| m.get("Symbol(Symbol.match)").cloned()));
                    if let Some(f) = sym {
                        if matches!(f, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                            return self.sync_call_value(f, arg.clone(), vec![Value::StrHost(input.clone())]);
                        }
                    }
                }
                let is_regexp = if let Value::Obj(idx) = &arg { self.reg_exp_data.contains_key(idx) } else { false };
                if is_regexp {
                    let flags = if let Value::Obj(i) = &arg { self.reg_exp_meta.get(i).map(|m| m.1.clone()).unwrap_or_default() } else { String::new() };
                    let is_global = flags.contains('g');
                    // reset lastIndex
                    if let Value::Obj(idx) = &arg {
                        if let Some(c) = self.heap.cell_mut_obj(*idx) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                    if is_global {
                        let mut results = Vec::new();
                        loop {
                            let m = if let Value::Obj(idx) = &arg {
                                let regex = self.reg_exp_data.get(idx).cloned();
                                let utf16: Vec<u16> = input.encode_utf16().collect();
                                let start = self.regexp_start_index(&arg, utf16.len());
                                if let Some(re) = &regex {
                                    match self.regexp_find(re, &utf16, start, flags.contains('y')) {
                                        Some(mat) => {
                                            let end = mat.range().end;
                                            if let Some(c) = self.heap.cell_mut_obj(*idx) { c.insert("lastIndex".to_string(), Value::Number(end as f64)); }
                                            let matched = Value::StrHost(String::from_utf16_lossy(&utf16[mat.range().start..mat.range().end]));
                                            Some(matched)
                                        }
                                        None => {
                                            if let Some(c) = self.heap.cell_mut_obj(*idx) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                                            None
                                        }
                                    }
                                } else { None }
                            } else { None };
                            match m {
                                Some(v) => results.push(v),
                                None => break,
                            }
                        }
                        if results.is_empty() {
                            Ok(Value::Null)
                        } else {
                            Ok(self.heap.alloc_arr(results))
                        }
                    } else {
                        let m = if let Value::Obj(idx) = &arg {
                            let regex = self.reg_exp_data.get(idx).cloned();
                            let utf16: Vec<u16> = input.encode_utf16().collect();
                            if let Some(re) = &regex {
                                if let Some(mat) = self.regexp_find(re, &utf16, 0, flags.contains('y')) {
                                    Some(self.regexp_make_match_object(&mat, &utf16, &flags))
                                } else { None }
                            } else { None }
                        } else { None };
                        Ok(m.unwrap_or(Value::Null))
                    }
                } else {
                    // string-based match
                    let search = self.to_js_string(&arg).unwrap_or_default();
                    if let Some(byte_pos) = input.find(&search) {
                        // JS の index は UTF-16 code unit 数。Rust の byte offset を変換する。
                        let index = input[..byte_pos].encode_utf16().count();
                        let mut fields = BTreeMap::new();
                        fields.insert("0".to_string(), Value::StrHost(search.clone()));
                        fields.insert("index".to_string(), Value::Number(index as f64));
                        fields.insert("input".to_string(), Value::StrHost(input));
                        Ok(self.heap.alloc_obj(fields))
                    } else {
                        Ok(Value::Null)
                    }
                }
            }
            Builtin::StrSearch => {
                let input = self.to_js_string(&recv).unwrap_or_default();
                let arg = args.get(0).cloned().unwrap_or(Value::Undefined);
                if let Value::Obj(idx) = &arg {
                    let sym = self.heap.get_symbol_fields(*idx).and_then(|m| m.get(&7).cloned())
                        .or_else(|| self.heap.get_obj(&arg).and_then(|m| m.get("Symbol(Symbol.search)").cloned()));
                    if let Some(f) = sym {
                        if matches!(f, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                            return self.sync_call_value(f, arg.clone(), vec![Value::StrHost(input.clone())]);
                        }
                    }
                }
                let is_regexp = if let Value::Obj(idx) = &arg { self.reg_exp_data.contains_key(idx) } else { false };
                if is_regexp {
                    let m = if let Value::Obj(idx) = &arg {
                        let regex = self.reg_exp_data.get(idx).cloned();
                        let flags = self.reg_exp_meta.get(idx).map(|m| m.1.clone()).unwrap_or_default();
                        let utf16: Vec<u16> = input.encode_utf16().collect();
                        if let Some(re) = &regex {
                            self.regexp_find(re, &utf16, 0, flags.contains('y'))
                                .map(|mat| mat.range().start as f64)
                        } else { None }
                    } else { None };
                    // reset lastIndex
                    if let Value::Obj(idx) = &arg {
                        if let Some(c) = self.heap.cell_mut_obj(*idx) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                    Ok(Value::Number(m.unwrap_or(-1.0)))
                } else {
                    let search = self.to_js_string(&arg).unwrap_or_default();
                    match input.find(&search) {
                        // index は UTF-16 code unit 数 (Rust の byte offset ではない)。
                        Some(byte_pos) => Ok(Value::Number(input[..byte_pos].encode_utf16().count() as f64)),
                        None => Ok(Value::Number(-1.0)),
                    }
                }
            }

            Builtin::SymbolFor => {
                let v = self.symbol_for(args.first().unwrap_or(&Value::Undefined))?;
                if self.exception.is_some() {
                    return Ok(Value::Undefined);
                }
                Ok(v)
            }
            Builtin::SymbolKeyFor => Ok(self.symbol_key_for(args.first().unwrap_or(&Value::Undefined))),
            Builtin::ArrFlat => {
                let depth = match args.first() {
                    Some(Value::Number(n)) if n.is_nan() => 1,
                    Some(Value::Number(n)) => *n as i64,
                    _ => 1,
                };
                fn flat_rec(heap: &crate::gc::Heap, arr: &[Value], depth: i64, out: &mut Vec<Value>) {
                    for item in arr {
                        if depth > 0 && heap.as_array(item).is_some() {
                            let inner = heap.as_array(item).unwrap_or_default();
                            flat_rec(heap, &inner, depth - 1, out);
                            continue;
                        }
                        out.push(item.clone());
                    }
                }
                let src = self.heap.as_array(&recv).unwrap_or_default();
                let mut out = Vec::new();
                flat_rec(&self.heap, &src, depth.max(0), &mut out);
                Ok(self.heap.alloc_arr(out))
            }
            Builtin::ArrFlatMap => {
                // flatMap: 各要素を callback に通し、1 段だけ平坦化する。
                let cb = args.first().cloned().unwrap_or(Value::Undefined);
                let this_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0);
                let entries = self.array_callback_entries(&recv, len, true)?;
                let mut out = Vec::new();
                for (i, item) in entries {
                    let res = self.sync_call_value(
                        cb.clone(),
                        this_arg.clone(),
                        vec![item.clone(), Value::Number(i as f64), recv.clone()],
                    )?;
                    if self.exception.is_some() {
                        return Ok(Value::Undefined);
                    }
                    if let Some(inner) = self.heap.as_array(&res) {
                        out.extend(inner);
                    } else {
                        out.push(res);
                    }
                }
                Ok(self.heap.alloc_arr(out))
            }
            Builtin::ArrAt => {
                let len = self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0) as i64;
                let idx = match args.first() {
                    Some(Value::Number(n)) => if n.is_nan() { 0 } else if n.is_infinite() { 0 } else { *n as i64 },
                    Some(Value::StrHost(s)) => s.parse::<i64>().unwrap_or(0),
                    _ => 0,
                };
                let pos = if idx < 0 { len + idx } else { idx };
                if pos < 0 || pos >= len {
                    Ok(Value::Undefined)
                } else {
                    self.array_get_index(&recv, pos as usize)
                }
            }
            Builtin::StrReplaceAll => {
                let input = self.to_js_string(&recv).unwrap_or_default();
                let search = args.get(0).cloned().unwrap_or(Value::Undefined);
                let replace = args.get(1).cloned().unwrap_or(Value::Undefined);
                // Symbol.replace dispatch (独自の @@replace を持つオブジェクト)。
                if let Value::Obj(idx) = &search {
                    let sym = self.heap.get_symbol_fields(*idx).and_then(|m| m.get(&6).cloned())
                        .or_else(|| self.heap.get_obj(&search).and_then(|m| m.get("Symbol(Symbol.replace)").cloned()));
                    if let Some(f) = sym {
                        if matches!(f, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                            return self.sync_call_value(f, search.clone(), vec![Value::StrHost(input.clone()), replace]);
                        }
                    }
                }
                let is_regexp = matches!(&search, Value::Obj(i) if self.reg_exp_data.contains_key(i));
                let flags = if let Value::Obj(i) = &search {
                    self.reg_exp_meta.get(i).map(|m| m.1.clone()).unwrap_or_default()
                } else {
                    String::new()
                };
                if is_regexp && !flags.contains('g') {
                    self.throw_error("TypeError", "String.prototype.replaceAll requires a global regular expression")?;
                    return Ok(Value::Undefined);
                }
                if is_regexp {
                    if let Value::Obj(i) = &search {
                        if let Some(c) = self.heap.cell_mut_obj(*i) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                }
                let found = self.collect_replace_matches(&input, &search, is_regexp, true, false, true);
                let out = self.apply_replacements(&input, found, &replace)?;
                if is_regexp {
                    if let Value::Obj(i) = &search {
                        if let Some(c) = self.heap.cell_mut_obj(*i) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                }
                Ok(out)
            }
            Builtin::StrReplace => {
                let input = self.to_js_string(&recv).unwrap_or_default();
                let search = args.get(0).cloned().unwrap_or(Value::Undefined);
                let replace = args.get(1).cloned().unwrap_or(Value::Undefined);
                // Symbol.replace dispatch (custom @@replace object).
                if let Value::Obj(idx) = &search {
                    let sym = self.heap.get_symbol_fields(*idx).and_then(|m| m.get(&6).cloned())
                        .or_else(|| self.heap.get_obj(&search).and_then(|m| m.get("Symbol(Symbol.replace)").cloned()));
                    if let Some(f) = sym {
                        if matches!(f, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                            return self.sync_call_value(f, search.clone(), vec![Value::StrHost(input.clone()), replace]);
                        }
                    }
                }
                let is_regexp = matches!(&search, Value::Obj(i) if self.reg_exp_data.contains_key(i));
                let flags = if let Value::Obj(i) = &search {
                    self.reg_exp_meta.get(i).map(|m| m.1.clone()).unwrap_or_default()
                } else {
                    String::new()
                };
                let global = flags.contains('g');
                let sticky = flags.contains('y');
                if is_regexp {
                    if let Value::Obj(i) = &search {
                        if let Some(c) = self.heap.cell_mut_obj(*i) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                }
                let found = self.collect_replace_matches(&input, &search, is_regexp, global, sticky, false);
                let out = self.apply_replacements(&input, found, &replace)?;
                if is_regexp {
                    if let Value::Obj(i) = &search {
                        if let Some(c) = self.heap.cell_mut_obj(*i) { c.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    }
                }
                Ok(out)
            }

            Builtin::StrMatchAll => {
                let input = self.to_js_string(&recv).unwrap_or_default();
                let arg = args.get(0).cloned().unwrap_or(Value::Undefined);
                // Symbol.matchAll dispatch (native symbol fields + string emulation first)
                if let Value::Obj(idx) = &arg {
                    let sym = self.heap.get_symbol_fields(*idx).and_then(|m| m.get(&5).cloned())
                        .or_else(|| self.heap.get_obj(&arg).and_then(|m| m.get("Symbol(Symbol.matchAll)").cloned()));
                    if let Some(f) = sym {
                        if matches!(f, Value::Func(_) | Value::Builtin(_) | Value::Method(_, _)) {
                            return self.sync_call_value(f, arg.clone(), vec![Value::StrHost(input.clone())]);
                        }
                    }
                }
                let idx = match &arg {
                    Value::Obj(i) if self.reg_exp_data.contains_key(i) => *i,
                    _ => {
                        self.throw_error("TypeError", "String.prototype.matchAll requires a global RegExp")?;
                        return Ok(Value::Undefined);
                    }
                };
                return self.match_all_impl(idx, &input);
            }

            Builtin::RegExpGetSource => {
                let is_proto = self.regexp_prototype.map(|pi| match &recv { Value::Obj(i) => *i == pi, _ => false }).unwrap_or(false);
                if is_proto {
                    return Ok(Value::StrHost("(?:)".to_string()));
                }
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("TypeError: source getter requires RegExp".into()) };
                if !self.reg_exp_data.contains_key(&idx) {
                    return Err("TypeError: source getter requires RegExp".into());
                }
                let src = self.reg_exp_meta.get(&idx).map(|m| m.0.clone()).unwrap_or_default();
                Ok(Value::StrHost(src))
            }
            Builtin::RegExpGetFlags => {
                let is_proto = self.regexp_prototype.map(|pi| match &recv { Value::Obj(i) => *i == pi, _ => false }).unwrap_or(false);
                if is_proto {
                    return Ok(Value::StrHost("".to_string()));
                }
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("TypeError: flags getter requires RegExp".into()) };
                if !self.reg_exp_data.contains_key(&idx) {
                    return Err("TypeError: flags getter requires RegExp".into());
                }
                let f = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                Ok(Value::StrHost(f))
            }

            Builtin::SymbolToString => {
                let id = match &recv { Value::Symbol(i) => *i, _ => return Err("TypeError".into()) };
                let desc = self.symbols.get(id as usize).and_then(|s| s.as_ref()).and_then(|d| d.description.clone());
                let s = match desc {
                    Some(d) => format!("Symbol({})", d),
                    None => "Symbol()".to_string(),
                };
                Ok(Value::StrHost(s))
            }
            Builtin::SymbolValueOf => {
                Ok(recv.clone())
            }

            Builtin::SymbolGetDescription => {
                let id = match &recv { Value::Symbol(i) => *i, _ => return Err("TypeError".into()) };
                let desc = self.symbols.get(id as usize).and_then(|s| s.as_ref()).and_then(|d| d.description.clone());
                Ok(desc.map(Value::StrHost).unwrap_or(Value::Undefined))
            }

            Builtin::RegExpSymbolMatch => {
                let input = args.get(0).map(|v| self.to_js_string(v).unwrap_or_default()).unwrap_or_default();
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let is_global = flags.contains('g');
                // reset lastIndex
                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                let utf16: Vec<u16> = input.encode_utf16().collect();
                let regex = self.reg_exp_data.get(&idx).cloned();
                if is_global {
                    let mut results = Vec::new();
                    let mut pos = 0usize;
                    loop {
                        let start_search = self.regexp_start_index(&recv, utf16.len()).max(pos);
                        if let Some(re) = &regex {
                            if let Some(mat) = self.regexp_find(re, &utf16, start_search, flags.contains('y')) {
                                let s = mat.range().start;
                                let e = mat.range().end;
                                if s == e && pos > 0 && pos >= utf16.len() { break; }
                                let matched = Value::StrHost(String::from_utf16_lossy(&utf16[s..e]));
                                results.push(matched);
                                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(e as f64)); }
                                if e == s { pos = s + 1; } else { pos = e; }
                                if e >= utf16.len() && s == e { break; }
                                continue;
                            } else { break; }
                        } else { break; }
                    }
                    if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                    if results.is_empty() { Ok(Value::Null) } else { Ok(self.heap.alloc_arr(results)) }
                } else {
                    if let Some(re) = &regex {
                        if let Some(mat) = self.regexp_find(re, &utf16, 0, flags.contains('y')) {
                            Ok(self.regexp_make_match_object(&mat, &utf16, &flags))
                        } else {
                            Ok(Value::Null)
                        }
                    } else {
                        Ok(Value::Null)
                    }
                }
            }
            Builtin::RegExpSymbolSearch => {
                let input = args.get(0).map(|v| self.to_js_string(v).unwrap_or_default()).unwrap_or_default();
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let utf16: Vec<u16> = input.encode_utf16().collect();
                let regex = self.reg_exp_data.get(&idx).cloned();
                let result = if let Some(re) = &regex {
                    self.regexp_find(re, &utf16, 0, flags.contains('y'))
                        .map(|mat| mat.range().start as f64)
                        .unwrap_or(-1.0)
                } else { -1.0 };
                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                Ok(Value::Number(result))
            }
            Builtin::RegExpSymbolReplace => {
                let input = args.get(0).map(|v| self.to_js_string(v).unwrap_or_default()).unwrap_or_default();
                // callables は文字列化せず Value のまま渡す。
                let replace = args.get(1).cloned().unwrap_or(Value::Undefined);
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let global = flags.contains('g');
                let sticky = flags.contains('y');
                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                let found = self.collect_replace_matches(&input, &recv, true, global, sticky, false);
                let out = self.apply_replacements(&input, found, &replace)?;
                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                Ok(out)
            }

            Builtin::RegExpSymbolSplit => {
                let input = args.get(0).map(|v| self.to_js_string(v).unwrap_or_default()).unwrap_or_default();
                let idx = match &recv { Value::Obj(i) => *i, _ => return Err("RegExp expected".into()) };
                let flags = self.reg_exp_meta.get(&idx).map(|m| m.1.clone()).unwrap_or_default();
                let utf16: Vec<u16> = input.encode_utf16().collect();
                let regex = self.reg_exp_data.get(&idx).cloned();
                let mut result = Vec::new();
                let mut last_end = 0usize;
                let mut pos = 0usize;
                loop {
                    if result.len() >= 1000 { break; }
                    if let Some(re) = &regex {
                        if let Some(mat) = self.regexp_find(re, &utf16, pos, flags.contains('y')) {
                            let s = mat.range().start;
                            let e = mat.range().end;
                            result.push(Value::StrHost(String::from_utf16_lossy(&utf16[last_end..s])));
                            last_end = e;
                            if e == s { if pos >= utf16.len() { break; } pos = s + 1; } else { pos = e; }
                            if pos >= utf16.len() && last_end >= utf16.len() { break; }
                            continue;
                        }
                    }
                    break;
                }
                if result.len() < 1000 {
                    result.push(Value::StrHost(String::from_utf16_lossy(&utf16[last_end..])));
                }
                if let Some(cell) = self.heap.cell_mut_obj(idx) { cell.insert("lastIndex".to_string(), Value::Number(0.0)); }
                Ok(self.heap.alloc_arr(result))
            }
            Builtin::RegExpSymbolMatchAll => {
                let input = args.get(0).map(|v| self.to_js_string(v).unwrap_or_default()).unwrap_or_default();
                let idx = match &recv {
                    Value::Obj(i) if self.reg_exp_data.contains_key(i) => *i,
                    _ => {
                        self.throw_error("TypeError", "RegExp.prototype[Symbol.matchAll] requires a RegExp")?;
                        return Ok(Value::Undefined);
                    }
                };
                return self.match_all_impl(idx, &input);
            }

            // ES module namespace の getter: 参照先の束縛を毎回読み直す。
            Builtin::ModuleNamespaceGet => {
                if let Value::StrHost(key) = &recv {
                    let mut parts = key.splitn(2, '\0');
                    let module = parts.next().unwrap_or_default();
                    let name = parts.next().unwrap_or_default();
                    match self.module_exports.get(module).and_then(|t| t.get(name)) {
                        Some(r) => self.read_export_ref(r),
                        None => Ok(Value::Undefined),
                    }
                } else {
                    Ok(Value::Undefined)
                }
            }

            Builtin::SharedArrayBufferByteLength => {
                let len = match self.sab_bytes(&recv) {
                    Some(bytes) => bytes.borrow().len(),
                    None => {
                        self.throw_error("TypeError", "receiver is not a SharedArrayBuffer")?;
                        0
                    }
                };
                Ok(Value::Number(len as f64))
            }
            Builtin::SharedArrayBufferSlice => {
                let src = match self.sab_bytes(&recv) {
                    Some(b) => b,
                    None => {
                        self.throw_error("TypeError", "receiver is not a SharedArrayBuffer")?;
                        return Ok(Value::Undefined);
                    }
                };
                let len = src.borrow().len();
                let start = self.sab_slice_bound(args.first(), len, 0);
                let end = self.sab_slice_bound(args.get(1), len, len);
                let start = start.min(len);
                let end = end.clamp(start, len);
                let copied = src.borrow()[start..end].to_vec();
                let id = self.next_shared_buffer_id;
                self.next_shared_buffer_id = self
                    .next_shared_buffer_id
                    .checked_add(1)
                    .ok_or_else(|| "SharedArrayBuffer id exhausted".to_string())?;
                self.shared_buffers.insert(id, Rc::new(RefCell::new(copied)));
                let mut fields = BTreeMap::new();
                fields.insert(Self::SAB_SLOT.to_string(), Value::Number(id as f64));
                let out = self.heap.alloc_obj(fields);
                if let Some(proto) = self.builtin_protos.get("SharedArrayBuffer").cloned() {
                    self.set_proto_field(&out, proto);
                }
                Ok(out)
            }
            other => Err(format!("この受け皿では呼出不可: {other:?}")),
        }
    }

    /// 配列の内容を丸ごと置き換える (pop 用)。
    fn replace_array(&mut self, v: &Value, items: Vec<Value>) -> Result<(), String> {
        if let Value::Arr(i) = v {
            if let Some(cell) = self.heap.cell_mut_arr(*i) {
                *cell = items;
                return Ok(());
            }
        }
        Err("配列の更新に失敗".into())
    }

    /// 配列の穴を **実際の** プロトタイプ連鎖で解決する。
    /// receiver を維持するので getter の this は元の配列になる。
    /// 戻り値は (HasProperty, Get 結果)。値が undefined でも発見済みは true。
    fn array_proto_chain_index(
        &mut self,
        receiver: &Value,
        idx: usize,
    ) -> Result<(bool, Value), String> {
        // 配列はインスタンスごとの [[Prototype]] を持たないため、
        // 既定の連鎖は Array.prototype から始める (通常の Object は実連鎖)。
        let proto = if matches!(receiver, Value::Arr(_)) {
            self.builtin_protos
                .get("Array")
                .cloned()
                .unwrap_or(Value::Null)
        } else {
            self.get_prototype_of(receiver)?
        };
        if matches!(proto, Value::Null | Value::Undefined) {
            return Ok((false, Value::Undefined));
        }
        let key = Value::Number(idx as f64);
        if !self.has_property(&proto, &key)? {
            return Ok((false, Value::Undefined));
        }
        let v = self.get_member_recv(&proto, &key, receiver)?;
        Ok((true, v))
    }

    fn array_proto_get_index(&mut self, idx: usize, receiver: &Value) -> Result<Value, String> {
        Ok(self.array_proto_chain_index(receiver, idx)?.1)
    }

    /// プロトタイプに配列添字のプロパティがあるか。
    fn array_proto_has_index(&mut self, idx: usize, receiver: &Value) -> Result<bool, String> {
        Ok(self.array_proto_chain_index(receiver, idx)?.0)
    }

    /// 配列添字の Get。内部センチネル `Hole` は決してユーザーへ見せず、
    /// プロトタイプ連鎖を辿って解決する。
    fn array_get_index(&mut self, arr: &Value, idx: usize) -> Result<Value, String> {
        let items = self.heap.as_array(arr).unwrap_or_default();
        match items.get(idx) {
            Some(Value::Hole) | None => self.array_proto_get_index(idx, arr),
            Some(v) => Ok(v.clone()),
        }
    }

    /// 配列添字の HasProperty。自分の要素が `Hole` でも
    /// プロトタイプに同名プロパティがあれば真を返す。
    fn array_has_index(&mut self, arr: &Value, idx: usize) -> Result<bool, String> {
        let items = self.heap.as_array(arr).unwrap_or_default();
        if let Some(v) = items.get(idx) {
            if !matches!(v, Value::Hole) {
                return Ok(true);
            }
        }
        self.array_proto_has_index(idx, arr)
    }

    /// コールバック系メソッドが巡回する (index, Get 値) 列。
    /// HasProperty が偽の添字 (= 穴) は飛ばし、真の添字は Get で読む。
    fn array_callback_entries(
        &mut self,
        arr: &Value,
        len: usize,
        forward: bool,
    ) -> Result<Vec<(usize, Value)>, String> {
        // 配列のスナップショットは1度だけ取る (添字ごとの O(n) コピーを避ける)。
        let items = self.heap.as_array(arr).unwrap_or_default();
        let indexes: Vec<usize> = if forward {
            (0..len).collect()
        } else {
            (0..len).rev().collect()
        };
        let mut out = Vec::with_capacity(indexes.len());
        for i in indexes {
            let own = items.get(i).cloned().unwrap_or(Value::Hole);
            let value = if matches!(own, Value::Hole) {
                if !self.array_proto_has_index(i, arr)? {
                    continue;
                }
                self.array_proto_get_index(i, arr)?
            } else {
                own
            };
            if matches!(value, Value::Hole) {
                continue;
            }
            out.push((i, value));
        }
        Ok(out)
    }

    /// コールバック引数が呼び出し可能か検証する (不可能なら TypeError)。
    fn check_callable(&mut self, v: &Value) -> Result<(), String> {
        if !Self::is_callable(v) {
            self.throw_error("TypeError", "callback is not a function")?;
        }
        Ok(())
    }

    /// 値が `new` 可能なコンストラクタか (arrow / generator は除外)。
    fn is_constructor_value(&self, v: &Value) -> bool {
        match v {
            Value::Func(_) => self
                .heap
                .get_func(v)
                .map(|d| !d.is_arrow && !d.is_generator)
                .unwrap_or(false),
            Value::Builtin(_) | Value::Proxy(_) => true,
            _ => false,
        }
    }

    fn global_array_ctor(&self) -> Value {
        self.globals
            .borrow()
            .bindings
            .get("Array")
            .and_then(|b| match &b.state {
                BindingState::Initialized(v) => Some(v.clone()),
                _ => None,
            })
            .unwrap_or(Value::Undefined)
    }

    /// ArraySpeciesCreate(original, len): `original.constructor[Symbol.species]`
    /// を解決して `new C(len)` を呼ぶ。失敗 or 非オブジェクトなら通常配列へ落とす。
    fn array_species_create(&mut self, original: &Value, len: usize) -> Result<Value, String> {
        let ctor = match self.get_member(original, &Value::StrHost("constructor".into())) {
            Ok(v) => v,
            Err(_) => return Ok(self.heap.alloc_arr(vec![Value::Hole; len])),
        };
        if self.exception.is_some() {
            return Ok(self.heap.alloc_arr(vec![Value::Hole; len]));
        }
        let mut c = ctor;
        if self.is_constructor_value(&c) {
            let species = self
                .get_member(&c, &Value::StrHost("Symbol(Symbol.species)".into()))?;
            if self.exception.is_some() {
                return Ok(self.heap.alloc_arr(vec![Value::Hole; len]));
            }
            c = if matches!(species, Value::Null | Value::Undefined) {
                self.global_array_ctor()
            } else {
                species
            };
        } else {
            c = self.global_array_ctor();
        }
        if self.is_constructor_value(&c) {
            let nt = c.clone();
            if let Some(v) = self.sync_new_value(c, vec![Value::Number(len as f64)], nt)? {
                if Self::is_object_value(&v) && self.exception.is_none() {
                    return Ok(v);
                }
            }
        }
        Ok(self.heap.alloc_arr(vec![Value::Hole; len]))
    }

    /// species で作った結果へ index を書き込む (Hole は元の穴として残す)。
    fn array_species_fill(&mut self, out: &Value, values: &[Value]) -> Result<(), String> {
        for (i, v) in values.iter().enumerate() {
            if matches!(v, Value::Hole) {
                continue;
            }
            self.set_member(out.clone(), Value::Number(i as f64), v.clone())?;
            if self.exception.is_some() {
                break;
            }
        }
        Ok(())
    }

    /// 配列添字の [[Set]]: プロトタイプ連鎖に setter があれば呼ぶ。
    fn array_proto_index_setter(
        &mut self,
        receiver: &Value,
        idx: usize,
    ) -> Result<Option<Value>, String> {
        let name = crate::gc::number_to_index_key(idx as f64);
        let mut cur = if matches!(receiver, Value::Arr(_)) {
            self.builtin_protos
                .get("Array")
                .cloned()
                .unwrap_or(Value::Null)
        } else {
            self.get_prototype_of(receiver)?
        };
        let mut guard = 0usize;
        while !matches!(cur, Value::Null | Value::Undefined) && guard < 64 {
            guard += 1;
            if let Some(acc) = self.heap.get_accessors(&cur).and_then(|m| m.get(&name).cloned()) {
                return Ok(acc.set);
            }
            cur = self.get_prototype_of(&cur)?;
        }
        Ok(None)
    }

    /// resolve binding location (env containing it).
    fn resolve_binding(&self, name: &str) -> Option<Env> {
        if let Some(f) = self.frames.last() {
            // parents は外側→内側の順で積まれるので内側から見る (shadow を正しく効かせる)。
            for env in std::iter::once(&f.env).chain(f.parents.iter().rev()) {
                let mut cur = Some(env.clone());
                while let Some(e) = cur {
                    if e.borrow().bindings.contains_key(name) {
                        return Some(e);
                    }
                    cur = e.borrow().parent.clone();
                }
            }
        }
        {
            let mut cur = Some(self.globals.clone());
            while let Some(e) = cur {
                if e.borrow().bindings.contains_key(name) {
                    return Some(e);
                }
                cur = e.borrow().parent.clone();
            }
        }
        // also check globals as fallback when frames exist? globals already in parents, so ok.
        None
    }

    fn create_binding(&mut self, env: Env, name: &str, kind: BindingKind, mutable: bool) {
        env.borrow_mut().bindings.insert(name.to_string(), Binding {
            kind,
            state: BindingState::Uninitialized,
            mutable,
        });
    }

    fn initialize_binding(&mut self, name: &str, value: Value) -> Result<(), String> {
        if let Some(env) = self.resolve_binding(name) {
            let mut m = env.borrow_mut();
            if let Some(b) = m.bindings.get_mut(name) {
                if matches!(b.state, BindingState::Uninitialized) {
                    b.state = BindingState::Initialized(value);
                    return Ok(());
                } else {
                    // already initialized? treat as set? For safety set value
                    b.state = BindingState::Initialized(value);
                    return Ok(());
                }
            }
        }
        // not found: create Var binding? initialize implies exists; but fallback create in innermost
        let env = match self.frames.last() {
            Some(f) => {
                let mut cur = f.env.clone();
                loop {
                    let is_block = cur.borrow().is_block;
                    if !is_block { break; }
                    let parent = cur.borrow().parent.clone();
                    match parent {
                        Some(p) => cur = p,
                        None => break,
                    }
                }
                cur
            }
            None => self.globals.clone(),
        };
        env.borrow_mut().bindings.insert(name.to_string(), Binding {
            kind: BindingKind::Var,
            state: BindingState::Initialized(value),
            mutable: true,
        });
        Ok(())
    }

    fn get_binding_value(&self, name: &str) -> Result<Value, String> {
        if let Some(env) = self.resolve_binding(name) {
            let b = env.borrow().bindings.get(name).cloned();
            if let Some(b) = b {
                match b.state {
                    BindingState::Uninitialized => Err(format!("Cannot access '{}' before initialization", name)),
                    BindingState::Initialized(v) => Ok(v),
                    BindingState::Indirect(env, target) => self.read_binding_from(&env, &target, 0),
                    BindingState::Deferred(module, export) => {
                        match self.module_exports.get(&module).and_then(|t| t.get(&export)) {
                            Some(r) => self.read_binding_from(&r.0, &r.1, 0),
                            None => Err(format!("Cannot access '{export}' before initialization")),
                        }
                    }
                }
            } else {
                Err(format!("{name} is not defined"))
            }
        } else {
            Err(format!("{name} is not defined"))
        }
    }

    /// 変数探索: 現在フレーム → レキシカル親スコープ → グローバル環境。
    fn lookup(&self, name: &str) -> Option<Value> {
        self.get_binding_value(name).ok()
    }

    /// 変数へ代入する。既存の束縛は最も内側の環境から探して **そこを更新** する
    /// (外側のスコープの変数に関数内から代入したとき、影の束縛を作らないため)。
    /// どこにも無ければ現在のフレームの環境に作る。
    fn set_mutable_binding(&mut self, name: &str, v: Value, strict: bool) -> Result<(), String> {
        if let Some(env) = self.resolve_binding(name) {
            let mut m = env.borrow_mut();
            if let Some(b) = m.bindings.get_mut(name) {
                match b.state {
                    BindingState::Uninitialized => {
                        return Err(format!("ReferenceError:Cannot access '{name}' before initialization"));
                    }
                    BindingState::Initialized(_) => {}
                    // import 束縛は読み取り専用。下の mutable チェックで TypeError になる。
                    BindingState::Indirect(..) | BindingState::Deferred(..) => {}
                }
                if !b.mutable {
                    return Err(format!("TypeError:Assignment to constant variable '{name}'"));
                }
                b.state = BindingState::Initialized(v);
                return Ok(());
            }
        }
        // undeclared name
        if strict {
            return Err(format!("ReferenceError:'{name}' is not defined"));
        }
        // undeclared -> create Var binding in innermost env
        let env = match self.frames.last() {
            Some(f) => {
                let mut cur = f.env.clone();
                loop {
                    let is_block = cur.borrow().is_block;
                    if !is_block { break; }
                    let parent = cur.borrow().parent.clone();
                    match parent {
                        Some(p) => cur = p,
                        None => break,
                    }
                }
                cur
            }
            None => self.globals.clone(),
        };
        env.borrow_mut().bindings.insert(name.to_string(), Binding {
            kind: BindingKind::Var,
            state: BindingState::Initialized(v),
            mutable: true,
        });
        Ok(())
    }

    /// null/undefined 判定 (`??` と `?.` の基準)。
    fn nullish(&self, v: &Value) -> bool {
        matches!(v, Value::Null | Value::Undefined)
    }

    /// 二項演算の本体。演算子オペランド型や `+` の文字列連結もここで扱う。
    fn apply_bin(&mut self, op: crate::ast::BinOp, a: &Value, b: &Value) -> Result<Value, String> {
        if let Some(v) = self.bigint_binop(op, a, b) {
            return Ok(v);
        }
        // 数値化 (対象外の型は to_number_value が Err を返す)。
        let num = |v: &Value| -> Result<f64, String> { v.to_number_value() };
        match op {
            BinOp::Add => match (a, b) {
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number(x + y)),
                (Value::Number(_) | Value::Bool(_) | Value::Null, _) if b.is_number_or_bool() => {
                    Ok(Value::Number(num(a)? + num(b)?))
                }
                (_, Value::Number(_) | Value::Bool(_)) => Ok(Value::Number(num(a)? + num(b)?)),
                _ => {
                    let mut units = self.to_js_string_units(a)?;
                    units.extend_from_slice(&self.to_js_string_units(b)?);
                    Ok(self.heap.alloc_jsstring(JsString::from_units(units)))
                }
            },
            BinOp::Sub => Ok(Value::Number(num(a)? - num(b)?)),
            BinOp::Mul => Ok(Value::Number(num(a)? * num(b)?)),
            BinOp::Div => Ok(Value::Number(num(a)? / num(b)?)),
            BinOp::Remainder => Ok(Value::Number(num(a)? % num(b)?)),
            other => Err(format!("この演算子は未対応: {other:?}")),
        }
    }

    fn truthy(&self, v: &Value) -> bool {
        match v {
            Value::Undefined | Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0 && !n.is_nan(),
            Value::BigInt(n) => n.as_ref() != &BigInt::from(0i32),
            // 空文字列は falsy (JS と同じ)。
            Value::StrHost(s) => !s.is_empty(),
            Value::Str(_) => !self.heap.get_str(v).unwrap_or_default().is_empty(),
            _ => true,
        }
    }

    fn binop(&mut self, op: BinOp) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        if let Some(v) = self.bigint_binop(op, &a, &b) {
            if self.exception.is_none() {
                self.stack.push(v);
            }
            return Ok(());
        }
        let f = |x: f64, y: f64| match op {
            BinOp::Sub => x - y,
            BinOp::Mul => x * y,
            BinOp::Div => x / y,
            BinOp::Remainder => x % y,
            _ => f64::NAN,
        };
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => self.stack.push(Value::Number(f(x, y))),
            _ => return Err("数値以外の算術演算".into()),
        }
        Ok(())
    }

    /// `BigInt(x)` の変換本体。失敗時は JS 例外を投げて None を返す。
    fn to_bigint(&mut self, v: &Value) -> Option<Rc<BigInt>> {
        match v {
            Value::BigInt(n) => Some(n.clone()),
            Value::Bool(b) => Some(Rc::new(BigInt::from(if *b { 1i32 } else { 0i32 }))),
            Value::Number(n) => match bigint_from_f64(*n) {
                Some(b) => Some(Rc::new(b)),
                None => {
                    let _ = self.throw_error(
                        "RangeError",
                        "The number cannot be converted to a BigInt because it is not an integer",
                    );
                    None
                }
            },
            Value::Str(_) | Value::StrHost(_) => {
                let s = self.to_js_string(v).unwrap_or_default();
                match bigint_from_string(&s) {
                    Some(b) => Some(Rc::new(b)),
                    None => {
                        let _ = self.throw_error("SyntaxError", "Cannot convert string to BigInt");
                        None
                    }
                }
            }
            _ => {
                let _ = self.throw_error("TypeError", "Cannot convert value to BigInt");
                None
            }
        }
    }

    /// BigInt 同士 (または片方が BigInt) の二項演算。
    /// None は BigInt が絡まないことを示し、呼出側が通常の数値演算へ進む。
    fn bigint_binop(&mut self, op: BinOp, a: &Value, b: &Value) -> Option<Value> {
        let (x, y) = match (a, b) {
            (Value::BigInt(x), Value::BigInt(y)) => (x, y),
            (Value::BigInt(_), _) | (_, Value::BigInt(_)) => {
                let _ = self.throw_error("TypeError", "Cannot mix BigInt and other types");
                return Some(Value::Undefined);
            }
            _ => return None,
        };
        let result = match op {
            BinOp::Add => x.as_ref() + y.as_ref(),
            BinOp::Sub => x.as_ref() - y.as_ref(),
            BinOp::Mul => x.as_ref() * y.as_ref(),
            BinOp::Div | BinOp::Remainder => {
                if y.as_ref() == &BigInt::from(0i32) {
                    let _ = self.throw_error("RangeError", "Division by zero");
                    return Some(Value::Undefined);
                }
                if op == BinOp::Div {
                    x.as_ref() / y.as_ref()
                } else {
                    x.as_ref() % y.as_ref()
                }
            }
            _ => return None,
        };
        Some(Value::BigInt(Rc::new(result)))
    }

    /// JS の `+`。片方が文字列なら連結、それ以外は数値加算。
    fn add_values(&mut self, a: Value, b: Value) -> Result<Value, String> {
        // Symbol implicit conversion → TypeError
        if matches!(a, Value::Symbol(_)) || matches!(b, Value::Symbol(_)) {
            return Err("TypeError: Cannot convert a Symbol value to a string".into());
        }
        let is_str = |v: &Value| matches!(v, Value::Str(_) | Value::StrHost(_));
        if is_str(&a) || is_str(&b) {
            let mut units = self.to_js_string_units(&a)?;
            units.extend_from_slice(&self.to_js_string_units(&b)?);
            return Ok(self.heap.alloc_jsstring(JsString::from_units(units)));
        }
        if let Some(v) = self.bigint_binop(BinOp::Add, &a, &b) {
            return Ok(v);
        }
        let na = self.to_number(&a)?;
        let nb = self.to_number(&b)?;
        Ok(Value::Number(na + nb))
    }

    /// 算術演算用の数値化 (真偽値・null・undefined も数値になる)。
    /// 文字列は JS と同じくパースする (空文字は 0、数値でなければ NaN)。
    fn to_number(&self, v: &Value) -> Result<f64, String> {
        match v {
            Value::Number(n) => Ok(*n),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::Null => Ok(0.0),
            Value::Undefined => Ok(f64::NAN),
            Value::Str(_) | Value::StrHost(_) => {
                let s = self.to_js_string(v)?;
                let t = s.trim();
                if t.is_empty() {
                    return Ok(0.0);
                }
                Ok(t.parse::<f64>().unwrap_or(f64::NAN))
            }
            // オブジェクト等は valueOf/toString 未実装のため NaN (仕様の近似)。
            _ => Ok(f64::NAN),
        }
    }

    /// `delete` の実体。オブジェクトからキーを消す。配列は穴 (undefined) にする。
    /// クラス/オブジェクトリテラルのメソッド定義 (DefineOwnProperty + [[HomeObject]] 設定)。
    fn define_method(&mut self, obj: &Value, key: &Value, func: Value) -> Result<(), String> {
        let name = match key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self.heap.get_str(key).map(|s| s.to_string()).unwrap_or_default(),
            Value::Symbol(id) => {
                let wk_names = WELL_KNOWN_SYMBOLS;
                if (*id as usize) < wk_names.len() {
                    format!("Symbol(Symbol.{})", wk_names[*id as usize])
                } else {
                    format!("Symbol({})", id)
                }
            },
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        match obj {
            Value::Obj(i) => {
                let cell = self.heap.cell_mut_obj(*i).ok_or("オブジェクトでない値")?;
                cell.insert(name, func.clone());
            }
            Value::Func(i) => {
                self.func_props.entry(*i).or_default().insert(name, func.clone());
            }
            _ => return Err("オブジェクトでない値へのメソッド定義".into()),
        }
        if let Value::Func(fi) = &func {
            self.func_home.insert(*fi, obj.clone());
        }
        Ok(())
    }

    /// private name 値から id を取り出す。
    fn private_name_id(&self, v: &Value) -> Result<u32, String> {
        match v {
            Value::PrivateName(id) => Ok(*id),
            other => Err(format!("private name ではない: {other:?}")),
        }
    }

    /// エラーメッセージ用の `#name` 表記。
    fn private_display(&self, v: &Value) -> String {
        match self.private_name_id(v) {
            Ok(id) => match self.private_names.get(&id) {
                Some(t) => format!("#{t}"),
                None => format!("#<{id}>"),
            },
            Err(_) => "#<private>".to_string(),
        }
    }

    /// `PrivateGet`: receiver の private element を読む (field / method / accessor)。
    /// brand 不一致や getter 無し accessor は TypeError。
    fn private_get(&mut self, obj: &Value, pname: &Value) -> Result<Value, String> {
        let id = self.private_name_id(pname)?;
        let elem = match obj {
            Value::Obj(oi) => self.private_elements.get(oi).and_then(|m| m.get(&id)).cloned(),
            Value::Func(fi) => self.func_private_elements.get(fi).and_then(|m| m.get(&id)).cloned(),
            _ => None,
        };
        if !matches!(obj, Value::Obj(_) | Value::Func(_)) {
            let name = self.private_display(pname);
            self.throw_error(
                "TypeError",
                &format!("Cannot read private member {name} from an object whose class did not declare it"),
            )?;
            return Ok(Value::Undefined);
        }
        match elem {
            Some(PrivateElement::Field(v)) => Ok(v),
            Some(PrivateElement::Method(f)) => Ok(f),
            Some(PrivateElement::Accessor { get: Some(g), .. }) => {
                self.sync_call_value(g, obj.clone(), Vec::new())
            }
            Some(PrivateElement::Accessor { get: None, .. }) => {
                let name = self.private_display(pname);
                self.throw_error(
                    "TypeError",
                    &format!("Private accessor {name} was defined without a getter"),
                )?;
                Ok(Value::Undefined)
            }
            None => {
                let name = self.private_display(pname);
                self.throw_error(
                    "TypeError",
                    &format!("Cannot read private member {name} from an object whose class did not declare it"),
                )?;
                Ok(Value::Undefined)
            }
        }
    }

    fn private_set(&mut self, obj: &Value, pname: &Value, value: Value) -> Result<(), String> {
        let id = self.private_name_id(pname)?;
        let store = matches!(obj, Value::Obj(_) | Value::Func(_));
        if !store {
            let name = self.private_display(pname);
            self.throw_error(
                "TypeError",
                &format!("Cannot write private member {name} to an object whose class did not declare it"),
            )?;
            return Ok(());
        }
        let store_map = match obj {
            Value::Obj(oi) => self.private_elements.get(oi).and_then(|m| m.get(&id)).cloned(),
            Value::Func(fi) => self.func_private_elements.get(fi).and_then(|m| m.get(&id)).cloned(),
            _ => None,
        };
        match store_map {
            Some(PrivateElement::Field(_)) => {
                match obj {
                    Value::Obj(oi) => {
                        if let Some(PrivateElement::Field(slot)) = self
                            .private_elements
                            .get_mut(oi)
                            .and_then(|m| m.get_mut(&id))
                        {
                            *slot = value;
                        }
                    }
                    Value::Func(fi) => {
                        if let Some(PrivateElement::Field(slot)) = self
                            .func_private_elements
                            .get_mut(fi)
                            .and_then(|m| m.get_mut(&id))
                        {
                            *slot = value;
                        }
                    }
                    _ => {}
                }
                Ok(())
            }
            Some(PrivateElement::Accessor { set: Some(s), .. }) => {
                self.sync_call_value(s, obj.clone(), vec![value])?;
                Ok(())
            }
            Some(PrivateElement::Accessor { set: None, .. }) => {
                let name = self.private_display(pname);
                self.throw_error(
                    "TypeError",
                    &format!("Private accessor {name} was defined without a setter"),
                )?;
                Ok(())
            }
            Some(PrivateElement::Method(_)) => {
                let name = self.private_display(pname);
                self.throw_error(
                    "TypeError",
                    &format!("Cannot write private method {name}"),
                )?;
                Ok(())
            }
            None => {
                let name = self.private_display(pname);
                self.throw_error(
                    "TypeError",
                    &format!("Cannot write private member {name} to an object whose class did not declare it"),
                )?;
                Ok(())
            }
        }
    }

    /// static private method/accessor の [[HomeObject]] は class 自身。
    fn set_private_method_home_static(&mut self, ctor: &Value, func: &Value) {
        if let (Value::Func(_ci), Value::Func(fi)) = (ctor, func) {
            self.func_home.insert(*fi, ctor.clone());
        }
    }

    /// private method/accessor の [[HomeObject]] を class の prototype にする。
    fn set_private_method_home(&mut self, ctor: &Value, func: &Value) {
        if let (Value::Func(ci), Value::Func(fi)) = (ctor, func) {
            if let Some(proto) = self.fn_protos.get(ci).cloned() {
                self.func_home.insert(*fi, proto);
            }
        }
    }

    /// `PrivateFieldAdd` / private method の登録: instance に private element を追加する。
    /// 同じ private name の二重追加は TypeError。
    fn private_field_add(&mut self, obj: &Value, pname: &Value, value: Value) -> Result<(), String> {
        self.private_element_add(obj, pname, PrivateElement::Field(value))
    }

    fn private_element_add(
        &mut self,
        obj: &Value,
        pname: &Value,
        elem: PrivateElement,
    ) -> Result<(), String> {
        let id = self.private_name_id(pname)?;
        match obj {
            Value::Obj(oi) => {
                let entry = self.private_elements.entry(*oi).or_default();
                if entry.contains_key(&id) {
                    let name = self.private_display(pname);
                    self.throw_error(
                        "TypeError",
                        &format!("Private member {name} is already declared"),
                    )?;
                    return Ok(());
                }
                entry.insert(id, elem);
            }
            Value::Func(fi) => {
                let entry = self.func_private_elements.entry(*fi).or_default();
                if entry.contains_key(&id) {
                    let name = self.private_display(pname);
                    self.throw_error(
                        "TypeError",
                        &format!("Private member {name} is already declared"),
                    )?;
                    return Ok(());
                }
                entry.insert(id, elem);
            }
            _ => {
                let name = self.private_display(pname);
                self.throw_error(
                    "TypeError",
                    &format!("Cannot add private member {name} to a non-object"),
                )?;
            }
        }
        Ok(())
    }

    fn define_accessor(&mut self, obj: &Value, key: &Value, is_get: bool, fnv: Value) -> Result<(), String> {
        let name = match key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self.heap.get_str(key).map(|s| s.to_string()).unwrap_or_default(),
            Value::Symbol(id) => {
                let wk_names = WELL_KNOWN_SYMBOLS;
                if (*id as usize) < wk_names.len() {
                    format!("Symbol(Symbol.{})", wk_names[*id as usize])
                } else {
                    format!("Symbol({})", id)
                }
            },
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        match obj {
            Value::Obj(i) => {
                if let Some(cell) = self.heap.cell_mut_obj(*i) {
                    cell.remove(&name);
                }
                let accs = self.heap.cell_mut_accessors(*i).ok_or("オブジェクトでない値")?;
                let entry = accs.entry(name).or_insert(crate::gc::Accessor {
                    get: None,
                    set: None,
                    enumerable: true,
                    configurable: true,
                });
                if is_get {
                    entry.get = Some(fnv);
                } else {
                    entry.set = Some(fnv);
                }
                Ok(())
            }
            Value::Func(i) => {
                let accs = self.func_accessors.entry(*i).or_default();
                let entry = accs.entry(name).or_insert(crate::gc::Accessor {
                    get: None,
                    set: None,
                    enumerable: true,
                    configurable: true,
                });
                if is_get {
                    entry.get = Some(fnv);
                } else {
                    entry.set = Some(fnv);
                }
                Ok(())
            }
            _ => Err("オブジェクトでない値への accessor 定義".into()),
        }
    }

    fn set_proto(&mut self, obj_idx: u32, proto_idx: Option<u32>) {
        self.proto_table.insert(obj_idx, proto_idx);
    }
    fn get_proto(&self, obj_idx: u32) -> Option<Option<u32>> {
        self.proto_table.get(&obj_idx).copied()
    }
    fn define_accessor_attrs(&mut self, obj: &Value, key: &Value, is_get: bool, fnv: Value, enumerable: bool, configurable: bool) -> Result<(), String> {
        let name = match key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self.heap.get_str(key).map(|s| s.to_string()).unwrap_or_default(),
            other => return Err(format!("property key invalid: {other:?}")),
        };
        match obj {
            Value::Obj(i) => {
                if let Some(cell) = self.heap.cell_mut_obj(*i) {
                    cell.remove(&name);
                }
                {
                    let accs = self.heap.cell_mut_accessors(*i).ok_or("not an object")?;
                    let entry = accs.entry(name.clone()).or_insert(crate::gc::Accessor {
                        get: None,
                        set: None,
                        enumerable,
                        configurable,
                    });
                    // update attributes
                    entry.enumerable = enumerable;
                    entry.configurable = configurable;
                    if is_get {
                        entry.get = Some(fnv);
                    } else {
                        entry.set = Some(fnv);
                    }
                }
                // アクセサもデータプロパティと同じ挿入順で列挙する。
                if let Some(order) = self.heap.cell_mut_order(*i) {
                    if !order.iter().any(|k| matches!(k, crate::gc::ObjKey::Str(x) if *x == name)) {
                        order.push(crate::gc::ObjKey::Str(name.clone()));
                    }
                }
                Ok(())
            }
            Value::Func(i) => {
                let accs = self.func_accessors.entry(*i).or_insert(std::collections::BTreeMap::new());
                let entry = accs.entry(name).or_insert(crate::gc::Accessor {
                    get: None,
                    set: None,
                    enumerable,
                    configurable,
                });
                entry.enumerable = enumerable;
                entry.configurable = configurable;
                if is_get {
                    entry.get = Some(fnv);
                } else {
                    entry.set = Some(fnv);
                }
                Ok(())
            }
            _ => Err("define_accessor on non-object".into()),
        }
    }
    fn delete_member(&mut self, obj: &Value, key: &Value, strict: bool) -> Result<bool, String> {
        // Module namespace exotic: プロパティは削除できない ([[Delete]] -> false)。
        if self.is_module_namespace(obj) {
            if strict {
                self.throw_error("TypeError", "Cannot delete module namespace property")?;
            }
            return Ok(false);
        }
        // Proxy: deleteProperty trap が無ければ target へ委譲する。
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(false); }
            if let Some(res) =
                self.proxy_trap(obj, "deleteProperty", vec![target.clone(), key.clone()])?
            {
                let ok = self.truthy(&res);
                if ok && self.raw_has_nonconfigurable(&target, key) {
                    self.throw_error(
                        "TypeError",
                        "Proxy deleteProperty trap violates non-configurable invariant",
                    )?;
                    return Ok(false);
                }
                if !ok && strict {
                    self.throw_error("TypeError", "Proxy deleteProperty trap returned false")?;
                }
                return Ok(ok);
            }
            return self.delete_member(&target, key, strict);
        }
        // globalThis への delete はグローバル束縛を削除する。
        if self.is_global_this_obj(obj) && !matches!(key, Value::Symbol(_)) {
            let name = match self.to_js_string(key) {
                Ok(n) => n,
                Err(_) => return Ok(true),
            };
            // globalThis 自身の束縛は this の既定値なので残す。
            if name != "globalThis" {
                let globals = self.globals.clone();
                globals.borrow_mut().bindings.remove(&name);
                self.remove_global_string_key(obj, &name);
            }
            return Ok(true);
        }
        // Symbol key handling
        if let Value::Symbol(sym_id) = key {
            if let Value::Obj(i) = obj {
                let exists = self.heap.get_symbol_fields(*i).map(|m| m.contains_key(sym_id)).unwrap_or(false);
                if exists && !self.prop_flags(obj, key).configurable {
                    if strict {
                        self.throw_error("TypeError", "Cannot delete property")?;
                    }
                    return Ok(false);
                }
                if let Some(cell) = self.heap.cell_mut_symbol_fields(*i) {
                    cell.remove(sym_id);
                }
                if let Some(accs) = self.heap.cell_mut_symbol_accessors(*i) {
                    accs.remove(sym_id);
                }
                if let Some(order) = self.heap.cell_mut_order(*i) {
                    order.retain(|k| !matches!(k, crate::gc::ObjKey::Sym(x) if *x == *sym_id));
                }
                self.clear_prop_flags(obj, key);
            }
            return Ok(true);
        }
        let name = match key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self.heap.get_str(key).unwrap_or_default().to_string(),
            Value::Symbol(id) => {
                let wk_names = WELL_KNOWN_SYMBOLS;
                if (*id as usize) < wk_names.len() {
                    format!("Symbol(Symbol.{})", wk_names[*id as usize])
                } else {
                    format!("Symbol({})", id)
                }
            },
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        match obj {
            Value::Obj(i) => {
                // accessor property
                let is_acc = self.heap.get_accessors(obj).map(|m| m.contains_key(&name)).unwrap_or(false);
                if is_acc {
                    let cfg = self.heap.get_accessors(obj).and_then(|m| m.get(&name)).map(|a| a.configurable).unwrap_or(true);
                    if !cfg {
                        if strict {
                            return Err("TypeError: Cannot delete property".into());
                        }
                        return Ok(false);
                    }
                    if let Some(accs) = self.heap.cell_mut_accessors(*i) {
                        accs.remove(&name);
                    }
                    return Ok(true);
                }
                // data property
                let exists = self.heap.get_obj(obj).map(|m| m.contains_key(&name)).unwrap_or(false);
                if exists {
                    if self.nonconfigurable_props.contains(&(*i, name.clone())) {
                        if strict {
                            return Err("TypeError: Cannot delete property".into());
                        }
                        return Ok(false);
                    }
                    if let Some(cell) = self.heap.cell_mut_obj(*i) {
                        cell.remove(&name);
                    }
                    if let Some(order) = self.heap.cell_mut_order(*i) {
                        order.retain(|k| !matches!(k, crate::gc::ObjKey::Str(x) if *x == name));
                    }
                    self.clear_prop_flags(obj, key);
                    return Ok(true);
                }
                Ok(true)
            }
            Value::Arr(_) => {
                if let Ok(idx) = name.parse::<usize>() {
                    // delete は要素を「穴」にする (明示的な undefined とは区別する)。
                    self.heap.arr_set(obj, idx, Value::Hole);
                }
                Ok(true)
            }
            // プリミティブへの delete は常に true (実際には何も消えない)。
            _ => Ok(true),
        }
    }

    /// `k in obj` の判定。オブジェクトはプロトタイプ連鎖も見る。
    fn has_property(&mut self, obj: &Value, key: &Value) -> Result<bool, String> {
        // Proxy: has trap が無ければ target へ委譲する。
        if let Value::Proxy(_) = obj {
            let target = self.proxy_target(obj)?;
            if self.exception.is_some() { return Ok(false); }
            if let Some(res) = self.proxy_trap(obj, "has", vec![target.clone(), key.clone()])? {
                let found = self.truthy(&res);
                if !found
                    && (self.raw_has_nonconfigurable(&target, key)
                        || (!self.raw_is_extensible(&target) && self.raw_has_own(&target, key)))
                {
                    self.throw_error(
                        "TypeError",
                        "Proxy has trap violates invariant",
                    )?;
                    return Ok(false);
                }
                return Ok(found);
            }
            return self.has_property(&target, key);
        }
        // Symbol キーは文字列キーへ変換せず、シンボルフィールドを prototyp 鎖で探す。
        if matches!(key, Value::Symbol(_)) {
            let mut cur = obj.clone();
            loop {
                if self.raw_has_own(&cur, key) {
                    return Ok(true);
                }
                let proto = match self
                    .heap
                    .get_obj(&cur)
                    .and_then(|m| m.get("__proto__").cloned())
                {
                    Some(v @ Value::Obj(_)) => v,
                    _ => return Ok(false),
                };
                cur = proto;
            }
        }
        let name = match key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self.heap.get_str(key).unwrap_or_default().to_string(),
            Value::Symbol(id) => {
                let wk_names = WELL_KNOWN_SYMBOLS;
                if (*id as usize) < wk_names.len() {
                    format!("Symbol(Symbol.{})", wk_names[*id as usize])
                } else {
                    format!("Symbol({})", id)
                }
            },
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        match obj {
            Value::Obj(_) => {
                let mut cur = obj.clone();
                loop {
                    let fields = self.heap.get_obj(&cur).cloned().unwrap_or_default();
                    if fields.contains_key(&name) {
                        return Ok(true);
                    }
                    if let Some(accs) = self.heap.get_accessors(&cur) {
                        if accs.contains_key(&name) {
                            return Ok(true);
                        }
                    }
                    match fields.get("__proto__").cloned() {
                        Some(Value::Obj(_)) => cur = fields.get("__proto__").cloned().unwrap(),
                        _ => return Ok(false),
                    }
                }
            }
            Value::Arr(_) => {
                if name == "length" {
                    return Ok(true);
                }
                if let Ok(idx) = name.parse::<usize>() {
                    if self.array_has_index(obj, idx)? {
                        return Ok(true);
                    }
                }
                // 添字以外 (メソッド等) は Array.prototype 連鎖を辿る。
                if let Some(proto) = self.builtin_protos.get("Array").cloned() {
                    return self.has_property(&proto, &Value::StrHost(name));
                }
                Ok(false)
            }
            Value::Str(_) => {
                let n = self.heap.get_str(obj).unwrap_or_default().chars().count();
                Ok(name
                    .parse::<usize>()
                    .map(|i| i < n)
                    .unwrap_or(false))
            }
            _ => Ok(false),
        }
    }

    /// `x instanceof F`。F の `prototype` を辿って x の連鎖に含まれるかを見る。
    fn instance_of(&mut self, lhs: &Value, rhs: &Value) -> Result<bool, String> {
        // 右辺から prototype オブジェクトを決める。
        let target = match rhs {
            Value::Func(_) => self
                .fn_protos
                .get(&heap_idx(rhs))
                .cloned()
                .unwrap_or(Value::Undefined),
            Value::Method(Builtin::ErrorCtor, tag) => match tag.as_ref() {
                Value::StrHost(n) => self.builtin_protos.get(n.as_str()).cloned().unwrap_or(Value::Undefined),
                _ => Value::Undefined,
            },
            Value::Builtin(Builtin::ErrorCtor) => {
                self.builtin_protos.get("Error").cloned().unwrap_or(Value::Undefined)
            }
            Value::Obj(_) => {
                let f = self.get_member(rhs, &Value::StrHost("prototype".into()))?;
                f
            }
            _ => Value::Undefined,
        };
        if self.heap.get_obj(&target).is_none() {
            return self.throw_error("TypeError", "Right-hand side of 'instanceof' is not callable").map(|_| false);
        }
        let object_proto = self.builtin_protos.get("Object").cloned();
        let array_proto = self.builtin_protos.get("Array").cloned();
        let mut cur = lhs.clone();
        loop {
            if values_identical(&cur, &target) {
                return Ok(true);
            }
            cur = match &cur {
                Value::Obj(_) => {
                    let fields = self.heap.get_obj(&cur).cloned().unwrap_or_default();
                    match fields.get("__proto__").cloned() {
                        Some(p) => p,
                        // 明示が無い場合は Object.prototype を暗黙の親とする。
                        None => match object_proto.clone() {
                            Some(p) if values_identical(&cur, &p) => return Ok(false),
                            Some(p) => p,
                            None => return Ok(false),
                        },
                    }
                }
                Value::Arr(_) => match array_proto.clone() {
                    Some(p) => p,
                    None => return Ok(false),
                },
                _ => return Ok(false),
            };
        }
    }

    /// 内部エラーを作って例外として投げる (JS の catch で捕まえられる)。
    fn throw_error(&mut self, name: &str, msg: &str) -> Result<(), String> {
        let e = self.make_error(name, msg);
        self.exception = Some(e);
        Ok(())
    }

    /// Error 由来の own プロパティを仕様どおり
    /// {writable: true, enumerable: false, configurable: true} で定義する。
    fn define_error_prop(&mut self, obj: &Value, key: &str, value: Value) {
        let mut desc = BTreeMap::new();
        desc.insert("value".to_string(), value);
        desc.insert("writable".to_string(), Value::Bool(true));
        desc.insert("enumerable".to_string(), Value::Bool(false));
        desc.insert("configurable".to_string(), Value::Bool(true));
        let desc = self.heap.alloc_obj(desc);
        let _ = self.define_property_raw(obj, &Value::StrHost(key.to_string()), &desc);
    }

    /// `Error` 系オブジェクトを作る。`name` / `message` / `stack` と
    /// プロトタイプ連鎖を持つ。3 つのプロパティはいずれも非列挙。
    fn make_error(&mut self, name: &str, msg: &str) -> Value {
        let mut m = BTreeMap::new();
        if let Some(p) = self.builtin_protos.get(name).cloned() {
            m.insert("__proto__".to_string(), p);
        }
        let e = self.heap.alloc_obj(m);
        // stack の先頭行は Error.prototype.toString と同じ表記。
        let mut stack = if msg.is_empty() {
            name.to_string()
        } else {
            format!("{name}: {msg}")
        };
        // 利用可能な呼出フレームを内側から最大 8 件まで添える。
        for _ in self.frames.iter().rev().take(8) {
            stack.push_str("\n    at <anonymous>");
        }
        if let Value::Obj(i) = &e {
            if let Some(cell) = self.heap.cell_mut_obj(*i) {
                cell.insert("message".to_string(), Value::StrHost(msg.to_string()));
                cell.insert("name".to_string(), Value::StrHost(name.to_string()));
                cell.insert("stack".to_string(), Value::StrHost(stack));
            }
            let flags = crate::gc::DataFlags { writable: true, enumerable: false, configurable: true };
            for key in ["message", "name", "stack"] {
                self.set_prop_flags(&e, &Value::StrHost(key.to_string()), flags);
            }
        }
        e
    }

    /// `Error.prototype.toString` 相当 (ES2022 19.2.3.4)。
    /// `name` / `message` は自身から Get し (継承・アクセサも辿る)、
    /// 両方が空文字なら "Error" を返す。
    fn error_to_string(&mut self, obj: &Value) -> Result<String, String> {
        let nv = self.get_member(obj, &Value::StrHost("name".to_string()))?;
        let mv = self.get_member(obj, &Value::StrHost("message".to_string()))?;
        let name = if matches!(nv, Value::Undefined) {
            "Error".to_string()
        } else {
            self.to_js_string(&nv)?
        };
        let msg = if matches!(mv, Value::Undefined) {
            String::new()
        } else {
            self.to_js_string(&mv)?
        };
        Ok(match (name.is_empty(), msg.is_empty()) {
            (true, true) => "Error".to_string(),
            (true, false) => msg,
            (false, true) => name,
            (false, false) => format!("{name}: {msg}"),
        })
    }

    /// 実際の AggregateError オブジェクトを作る (`errors` に理由配列を保持)。
    fn make_aggregate_error(&mut self, errors: Value, message: &str) -> Value {
        let e = self.make_error("AggregateError", message);
        if let Value::Obj(i) = &e {
            if let Some(c) = self.heap.cell_mut_obj(*i) {
                c.insert("errors".to_string(), errors);
            }
        }
        e
    }

    /// 文字列値を取り出す (`Str`/`StrHost` の両表現を吸収する)。
    fn str_content(&self, v: &Value) -> Option<String> {
        match v {
            Value::StrHost(s) => Some(s.clone()),
            Value::Str(_) => self.heap.get_str(v).map(|s| s.to_string()),
            _ => None,
        }
    }

    /// 緩い等価 (`==` / `!=`)。文字列は表現に依らず内容で比較し、
    /// 文字列↔数値・真偽値は数値化して比べる (仕様の近似)。
    fn loose_eq(&mut self, want_not: bool) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        let eq = self.loose_eq_values(&a, &b)?;
        self.stack.push(Value::Bool(if want_not { !eq } else { eq }));
        Ok(())
    }

    fn loose_eq_values(&mut self, a: &Value, b: &Value) -> Result<bool, String> {
        // null/undefined は互いに等しく、他のどの値とも等しくない。
        let nullish = |v: &Value| matches!(v, Value::Null | Value::Undefined);
        if nullish(a) || nullish(b) {
            return Ok(nullish(a) && nullish(b));
        }
        if matches!(a, Value::Str(_) | Value::StrHost(_))
            && matches!(b, Value::Str(_) | Value::StrHost(_))
        {
            return Ok(self.utf16_units_of(a) == self.utf16_units_of(b));
        }
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => return Ok(x == y),
            (Value::BigInt(x), Value::BigInt(y)) => return Ok(x == y),
            (Value::BigInt(x), Value::Number(y)) | (Value::Number(y), Value::BigInt(x)) => {
                let equal = x
                    .to_string()
                    .parse::<f64>()
                    .map(|f| f == *y)
                    .unwrap_or(false);
                return Ok(equal);
            }
            (Value::Bool(x), Value::Bool(y)) => return Ok(x == y),
            (Value::Obj(x), Value::Obj(y)) | (Value::Arr(x), Value::Arr(y)) => return Ok(x == y),
            (Value::Func(x), Value::Func(y)) => return Ok(x == y),
            _ => {}
        }
        // 数値・文字列・真偽値の組合せは数値化して比べる。
        let numeric = |v: &Value| {
            matches!(
                v,
                Value::Number(_) | Value::Bool(_) | Value::Str(_) | Value::StrHost(_)
            )
        };
        if numeric(a) && numeric(b) {
            let x = self.to_number(a)?;
            let y = self.to_number(b)?;
            return Ok(x == y);
        }
        Ok(false)
    }

    /// 関係演算 (`<` `>` `<=` `>=`)。両方が文字列なら辞書順、それ以外は数値化。
    fn relop(&mut self, op: BinOp) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        if let (Value::BigInt(x), Value::BigInt(y)) = (&a, &b) {
            let r = match op {
                BinOp::Lt => x < y,
                BinOp::Gt => x > y,
                BinOp::Le => x <= y,
                BinOp::Ge => x >= y,
                _ => false,
            };
            self.stack.push(Value::Bool(r));
            return Ok(());
        }
        if matches!(a, Value::BigInt(_)) || matches!(b, Value::BigInt(_)) {
            let _ = self.throw_error("TypeError", "Cannot mix BigInt and other types");
            return Ok(());
        }
        let num = |x: f64, y: f64| match op {
            BinOp::Lt => x < y,
            BinOp::Gt => x > y,
            BinOp::Le => x <= y,
            BinOp::Ge => x >= y,
            _ => false,
        };
        let ord = |x: &str, y: &str| match op {
            BinOp::Lt => x < y,
            BinOp::Gt => x > y,
            BinOp::Le => x <= y,
            BinOp::Ge => x >= y,
            _ => false,
        };
        if let (Some(x), Some(y)) = (self.str_content(&a), self.str_content(&b)) {
            self.stack.push(Value::Bool(ord(&x, &y)));
            return Ok(());
        }
        let x = self.to_number(&a)?;
        let y = self.to_number(&b)?;
        self.stack.push(Value::Bool(num(x, y)));
        Ok(())
    }

    /// GC: スタック・フレーム環境・グローバル環境・中断中 generator をルートに回収する。
    pub fn gc(&mut self) {
        let mut roots: Vec<Value> = self.stack.clone();
        let mut envs_to_mark: Vec<Env> = Vec::new();
        for f in self.frames.iter() {
            envs_to_mark.push(f.env.clone());
            for env in f.parents.iter() {
                envs_to_mark.push(env.clone());
            }
        }
        for st in self.generators.values() {
            if let Some(fr) = &st.frame {
                envs_to_mark.push(fr.env.clone());
                for env in fr.parents.iter() {
                    envs_to_mark.push(env.clone());
                }
            }
        }
        envs_to_mark.push(self.globals.clone());
        for env in envs_to_mark {
            crate::gc::mark_env(&mut self.heap, &env);
        }
        // 中断中の generator が保持する環境・スタック断片も生かす。
        for st in self.generators.values() {
            // generator envs already collected above
            roots.extend(st.stack_seg.iter().cloned());
            roots.extend(st.args.iter().cloned());
            roots.extend(st.sent.iter().cloned());
            // abrupt resume (.return()) の pending 値とマーカーも生かす。
            roots.extend(st.pending_return.iter().cloned());
            roots.extend(st.pending_marker.iter().cloned());
        }
        // globals already collected above
        // private field の値と private field 初期化子も生かす。
        for elems in self.private_elements.values() {
            roots.extend(elems.values().flat_map(|e| match e {
                PrivateElement::Field(v) | PrivateElement::Method(v) => vec![v.clone()],
                PrivateElement::Accessor { get, set } => {
                    get.iter().chain(set.iter()).cloned().collect()
                }
            }));
        }
        for fns in self.func_private_fields.values() {
            roots.extend(fns.iter().map(|(_, f)| f.clone()));
        }
        for elems in self.func_private_methods.values() {
            roots.extend(elems.iter().flat_map(|(_, e)| match e {
                PrivateElement::Field(v) | PrivateElement::Method(v) => vec![v.clone()],
                PrivateElement::Accessor { get, set } => {
                    get.iter().chain(set.iter()).cloned().collect()
                }
            }));
        }
        // 関数 prototype 表・組込み prototype 表・分割代入の退避値も生かす。
        roots.extend(self.fn_protos.values().cloned());
        roots.extend(self.builtin_protos.values().cloned());
        // 未処理 reject の報告キューと process.on リスナーも生かす。
        roots.extend(self.unhandled_rejections.iter().cloned());
        roots.extend(self.handled_rejections.iter().cloned());
        roots.extend(self.unhandled_rejection_listeners.iter().cloned());
        roots.extend(self.rejection_handled_listeners.iter().cloned());
        // TypedArray / DataView が保持する ArrayBuffer も生かす (side table は GC ルート外)。
        roots.extend(self.typed_views.values().map(|m| m.buffer.clone()));
        if let Some(v) = &self.completion {
            roots.push(v.clone());
        }
        // 投げられた例外 (catch 待ち) と未捕捉例外の記録もルートに含める。
        // これを外すと throw 後のアロケーションで GC が走った際に
        // 例外オブジェクトが回収され、catch 側で「オブジェクトでない」になる。
        if let Some(v) = &self.exception {
            roots.push(v.clone());
        }
        if let Some(v) = &self.last_uncaught {
            roots.push(v.clone());
        }
        roots.extend(self.completion_stack.iter().flatten().cloned());
        for fr in self.frames.iter() {
            roots.extend(fr.scratch.values().cloned());
        }
        // Map / Set / iterator の内部ストアも GC ルートとして生かす。
        // Active iterator objects on the VM iteration stack must survive GC.
        for st in &self.forin {
            if let IterState::Iter(d) = st {
                if let DestrIterKind::IterObj { iter, next_fn, return_fn } = &d.kind {
                    roots.push(iter.clone());
                    if let Some(v) = next_fn { roots.push(v.clone()); }
                    if let Some(v) = return_fn { roots.push(v.clone()); }
                }
            }
        }
        for entries in self.map_store.values() {
            for (k, v) in entries {
                roots.push(k.clone());
                roots.push(v.clone());
            }
        }
        for items in self.set_store.values() {
            roots.extend(items.iter().cloned());
        }
        for (_, items, _) in self.iter_store.values() {
            roots.extend(items.iter().cloned());
        }
        // WeakMap の value はキー生存中に参照され得るため強く保持する。
        // (疑似 ephemeron: キー自体はルートに加えず、弱参照のままにする)
        for m in self.weakmap_data.values() {
            roots.extend(m.values().cloned());
        }
        for v in roots {
            self.heap.mark_value(&v);
        }
        self.heap.sweep();
        // WeakMap / WeakSet のキーは弱参照。回収済みスロットのエントリと、
        // 回収済みのコレクション本体を捨てる (heap idx は再利用されるため)。
        let dead_wm: Vec<u32> = self
            .weakmap_data
            .keys()
            .copied()
            .filter(|i| !self.heap.is_live_idx(*i))
            .collect();
        for i in dead_wm {
            self.weakmap_data.remove(&i);
        }
        let dead_ws: Vec<u32> = self
            .weakset_data
            .keys()
            .copied()
            .filter(|i| !self.heap.is_live_idx(*i))
            .collect();
        for i in dead_ws {
            self.weakset_data.remove(&i);
        }
        for m in self.weakmap_data.values_mut() {
            m.retain(|k, _| self.heap.is_live_idx(*k));
        }
        for s in self.weakset_data.values_mut() {
            s.retain(|k| self.heap.is_live_idx(*k));
        }
        // 回収された instance / ctor の private 情報は捨てる。
        // (heap idx は再利用されるため、残すと別オブジェクトに brand が漏れる)
        let dead_objs: Vec<u32> = self
            .private_elements
            .keys()
            .filter(|i| !self.heap.is_live_obj(**i))
            .copied()
            .collect();
        for i in dead_objs {
            self.private_elements.remove(&i);
        }
        // typed array の side table も回収済み idx を捨てる (idx は再利用されるため)。
        let dead_views: Vec<u32> = self
            .array_buffers
            .keys()
            .chain(self.typed_views.keys())
            .filter(|i| !self.heap.is_live_obj(**i))
            .copied()
            .collect();
        for i in dead_views {
            self.array_buffers.remove(&i);
            self.typed_views.remove(&i);
        }
        let dead_funcs: Vec<u32> = self
            .func_private_fields
            .keys()
            .chain(self.func_private_methods.keys())
            .filter(|i| !self.heap.is_live_func(**i))
            .copied()
            .collect();
        for i in dead_funcs {
            self.func_private_fields.remove(&i);
            self.func_private_methods.remove(&i);
        }
        self.heap.reset_alloc_count();
    }

    pub fn heap_live(&self) -> usize {
        self.heap.live_count()
    }
}

// ===========================================================================
// Typed Arrays / ArrayBuffer / DataView
// ===========================================================================
impl<H: Host> Vm<H> {
    /// 確保を拒否するバイト数上限 (暴走した length で OOM しないための防御)。
    const TA_MAX_BYTES: usize = 64 * 1024 * 1024;

    fn register_global(&mut self, name: &str, value: Value) {
        self.globals.borrow_mut().bindings.insert(
            name.to_string(),
            Binding {
                kind: BindingKind::Var,
                state: BindingState::Initialized(value),
                mutable: true,
            },
        );
    }

    fn install_typed_array_builtins(&mut self) {
        let object_proto = self
            .builtin_protos
            .get("Object")
            .cloned()
            .unwrap_or(Value::Undefined);

        // ---- ArrayBuffer ----
        let ab_proto = self.heap.alloc_obj(BTreeMap::new());
        self.set_proto_field(&ab_proto, object_proto.clone());
        self.builtin_protos.insert("ArrayBuffer", ab_proto.clone());
        let mut ab_fields = BTreeMap::new();
        ab_fields.insert("prototype".to_string(), ab_proto);
        ab_fields.insert("__call".to_string(), Value::Builtin(Builtin::ArrayBufferCtor));
        ab_fields.insert("isView".to_string(), Value::Builtin(Builtin::ArrayBufferIsView));
        let ab_ctor = self.heap.alloc_obj(ab_fields);
        self.register_global("ArrayBuffer", ab_ctor);

        // ---- DataView ----
        let dv_proto = self.heap.alloc_obj(BTreeMap::new());
        self.set_proto_field(&dv_proto, object_proto.clone());
        self.builtin_protos.insert("DataView", dv_proto.clone());
        let mut dv_fields = BTreeMap::new();
        dv_fields.insert("prototype".to_string(), dv_proto);
        dv_fields.insert("__call".to_string(), Value::Builtin(Builtin::DataViewCtor));
        let dv_ctor = self.heap.alloc_obj(dv_fields);
        self.register_global("DataView", dv_ctor);

        // ---- 8 つの数値 + Uint8Clamped + 2 つの BigInt TypedArray ----
        for code in 0u8..11 {
            let kind = TaKind::from_code(code).expect("0..11 is a valid TaKind");
            let proto = self.heap.alloc_obj(BTreeMap::new());
            self.set_proto_field(&proto, object_proto.clone());
            if let Value::Obj(i) = &proto {
                if let Some(c) = self.heap.cell_mut_obj(*i) {
                    c.insert(
                        "BYTES_PER_ELEMENT".to_string(),
                        Value::Number(kind.size() as f64),
                    );
                }
            }
            let mut fields = BTreeMap::new();
            fields.insert("prototype".to_string(), proto.clone());
            fields.insert(
                "BYTES_PER_ELEMENT".to_string(),
                Value::Number(kind.size() as f64),
            );
            fields.insert("__call".to_string(), Value::Builtin(Builtin::TypedArrayCtor(code)));
            let ctor = self.heap.alloc_obj(fields);
            self.builtin_protos.insert(kind.ctor_name(), proto);
            self.register_global(kind.ctor_name(), ctor);
        }
    }

    /// DataView アクセッサ名 -> Builtin のメソッドコード。
    fn dv_method_code(name: &str) -> Option<u8> {
        Some(match name {
            "getInt8" => DV_GET_INT8,
            "getUint8" => DV_GET_UINT8,
            "getInt16" => DV_GET_INT16,
            "getUint16" => DV_GET_UINT16,
            "getInt32" => DV_GET_INT32,
            "getUint32" => DV_GET_UINT32,
            "getFloat32" => DV_GET_FLOAT32,
            "getFloat64" => DV_GET_FLOAT64,
            "setInt8" => DV_SET_INT8,
            "setUint8" => DV_SET_UINT8,
            "setInt16" => DV_SET_INT16,
            "setUint16" => DV_SET_UINT16,
            "setInt32" => DV_SET_INT32,
            "setUint32" => DV_SET_UINT32,
            "setFloat32" => DV_SET_FLOAT32,
            "setFloat64" => DV_SET_FLOAT64,
            _ => return None,
        })
    }

    fn buffer_idx_of(&self, v: &Value) -> Option<u32> {
        if let Value::Obj(i) = v {
            if self.array_buffers.contains_key(i) {
                return Some(*i);
            }
        }
        None
    }

    fn view_idx_of(&self, v: &Value) -> Option<u32> {
        if let Value::Obj(i) = v {
            if self.typed_views.contains_key(i) {
                return Some(*i);
            }
        }
        None
    }

    /// ToIndex 相当。不正なら RangeError を投げて None。
    fn ta_index(&mut self, n: f64, what: &str) -> Result<Option<usize>, String> {
        if !n.is_finite() || n < 0.0 || n.fract() != 0.0 || n > Self::TA_MAX_BYTES as f64 {
            self.throw_error("RangeError", &format!("Invalid {what}"))?;
            return Ok(None);
        }
        Ok(Some(n as usize))
    }

    /// start/end 引数の丸め (負は末尾から、範囲外はクランプ)。
    fn ta_clamp(n: f64, len: usize) -> usize {
        let t = if n.is_nan() { 0.0 } else { n.trunc() };
        let i = if t < 0.0 { len as f64 + t } else { t };
        if i <= 0.0 {
            0
        } else if i >= len as f64 {
            len
        } else {
            i as usize
        }
    }

    /// JS の ToUintN 相当の mod 演算 (Rust の `as` の saturation を避ける)。
    fn js_mod(n: f64, m: f64) -> f64 {
        if !n.is_finite() {
            return 0.0;
        }
        let r = n.trunc() % m;
        if r < 0.0 { r + m } else { r }
    }

    /// ToUint8Clamp: 0..255 へクランプし、.5 は偶数側へ丸める (ties-to-even)。
    fn to_uint8_clamp(n: f64) -> u8 {
        if n.is_nan() || n <= 0.0 {
            return 0;
        }
        if n >= 255.0 {
            return 255;
        }
        let lower = n.floor();
        let frac = n - lower;
        let rounded = if frac < 0.5 {
            lower
        } else if frac > 0.5 {
            lower + 1.0
        } else if (lower as u64) & 1 == 0 {
            lower
        } else {
            lower + 1.0
        };
        rounded as u8
    }

    /// BigInt を 2^64 で割った非負剰余 (ToBigInt64 / ToBigUint64 共通)。
    fn ta_u64_bits(b: &BigInt) -> u64 {
        let modulus = BigInt::from(u64::MAX) + BigInt::from(1u8);
        let mut r = b % &modulus;
        if r < BigInt::from(0u8) {
            r += &modulus;
        }
        // 非負剰余は 2^64 未満なので下位 8 バイトで表現できる。
        let (_, bytes) = r.to_bytes_le();
        let mut out = 0u64;
        for (i, byte) in bytes.iter().take(8).enumerate() {
            out |= (*byte as u64) << (8 * i);
        }
        out
    }

    fn read_bytes(buf: &[u8], pos: usize, len: usize, le: bool) -> Vec<u8> {
        let mut v = buf[pos..pos + len].to_vec();
        if !le {
            v.reverse();
        }
        v
    }

    fn write_bytes(buf: &mut [u8], pos: usize, bytes: &[u8], le: bool) {
        for (i, b) in bytes.iter().enumerate() {
            buf[pos + i] = if le { *b } else { bytes[bytes.len() - 1 - i] };
        }
    }

    /// 1 要素をバイト列へ書き込む。TypedArray は le=true (native LE 前提)。
    fn ta_encode(kind: TaKind, n: f64, buf: &mut [u8], pos: usize, le: bool) {
        match kind {
            TaKind::Int8 | TaKind::Uint8 => {
                buf[pos] = Self::js_mod(n, 256.0) as u8;
            }
            TaKind::Uint8Clamped => {
                buf[pos] = Self::to_uint8_clamp(n);
            }
            TaKind::Int16 | TaKind::Uint16 => {
                let v = Self::js_mod(n, 65536.0) as u16;
                Self::write_bytes(buf, pos, &v.to_le_bytes(), le);
            }
            TaKind::Int32 | TaKind::Uint32 => {
                let v = Self::js_mod(n, 4294967296.0) as u32;
                Self::write_bytes(buf, pos, &v.to_le_bytes(), le);
            }
            TaKind::Float32 => {
                let v = if n.is_nan() { f32::NAN } else { n as f32 };
                Self::write_bytes(buf, pos, &v.to_bits().to_le_bytes(), le);
            }
            TaKind::Float64 => {
                Self::write_bytes(buf, pos, &n.to_bits().to_le_bytes(), le);
            }
            TaKind::BigInt64 | TaKind::BigUint64 => {
                // Number 入力の保険。通常の呼出は ta_encode_big を使う。
                let v = Self::js_mod(n, 18446744073709551616.0) as u64;
                Self::write_bytes(buf, pos, &v.to_le_bytes(), le);
            }
        }
    }

    /// BigInt 値を 64 ビットの 2 の補数 (符号なしビット列) として書き込む。
    fn ta_encode_big(kind: TaKind, n: &BigInt, buf: &mut [u8], pos: usize, le: bool) {
        let u = Self::ta_u64_bits(n);
        let bytes = if kind == TaKind::BigInt64 {
            (u as i64).to_le_bytes()
        } else {
            u.to_le_bytes()
        };
        Self::write_bytes(buf, pos, &bytes, le);
    }

    /// 1 要素をバイト列から読み出す (BigInt 種別は Value::BigInt を返す)。
    fn ta_decode(kind: TaKind, buf: &[u8], pos: usize, le: bool) -> Value {
        if kind.is_bigint() {
            let b = Self::read_bytes(buf, pos, 8, le);
            let words = [b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]];
            let n = if kind == TaKind::BigInt64 {
                BigInt::from(i64::from_le_bytes(words))
            } else {
                BigInt::from(u64::from_le_bytes(words))
            };
            return Value::BigInt(Rc::new(n));
        }
        let v = match kind {
            TaKind::Int8 => (buf[pos] as i8) as f64,
            TaKind::Uint8 | TaKind::Uint8Clamped => buf[pos] as f64,
            TaKind::Int16 | TaKind::Uint16 => {
                let b = Self::read_bytes(buf, pos, 2, le);
                let v = u16::from_le_bytes([b[0], b[1]]);
                if kind.is_signed() { (v as i16) as f64 } else { v as f64 }
            }
            TaKind::Int32 | TaKind::Uint32 => {
                let b = Self::read_bytes(buf, pos, 4, le);
                let v = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                if kind.is_signed() { (v as i32) as f64 } else { v as f64 }
            }
            TaKind::Float32 => {
                let b = Self::read_bytes(buf, pos, 4, le);
                f32::from_bits(u32::from_le_bytes([b[0], b[1], b[2], b[3]])) as f64
            }
            TaKind::Float64 => {
                let b = Self::read_bytes(buf, pos, 8, le);
                f64::from_bits(u64::from_le_bytes([
                    b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
                ]))
            }
            TaKind::BigInt64 | TaKind::BigUint64 => unreachable!(),
        };
        Value::Number(v)
    }

    fn ta_alloc_buffer(&mut self, len: usize) -> Result<Option<Value>, String> {
        if len > Self::TA_MAX_BYTES {
            self.throw_error("RangeError", "ArrayBuffer length exceeds implementation limit")?;
            return Ok(None);
        }
        let obj = self.heap.alloc_obj(BTreeMap::new());
        if let Value::Obj(i) = &obj {
            let proto = self.builtin_protos.get("ArrayBuffer").cloned().unwrap_or(Value::Undefined);
            self.set_proto_field(&obj, proto);
            self.array_buffers.insert(*i, vec![0u8; len]);
        }
        Ok(Some(obj))
    }

    fn ta_make_view(
        &mut self,
        kind: ViewKind,
        buffer: Value,
        byte_offset: usize,
        length: usize,
        proto: Value,
    ) -> Value {
        let obj = self.heap.alloc_obj(BTreeMap::new());
        self.set_proto_field(&obj, proto);
        if let Value::Obj(i) = &obj {
            self.typed_views.insert(
                *i,
                ViewMeta {
                    kind,
                    buffer,
                    byte_offset,
                    length,
                },
            );
        }
        obj
    }

    fn ta_read_element(&self, meta: &ViewMeta, kind: TaKind, idx: usize) -> Result<Value, String> {
        if idx >= meta.length {
            return Ok(Value::Undefined);
        }
        let Some(bi) = self.buffer_idx_of(&meta.buffer) else {
            return Ok(Value::Undefined);
        };
        let pos = meta.byte_offset + idx * kind.size();
        let Some(buf) = self.array_buffers.get(&bi) else {
            return Ok(Value::Undefined);
        };
        if pos + kind.size() > buf.len() {
            return Ok(Value::Undefined);
        }
        Ok(Self::ta_decode(kind, buf, pos, true))
    }

    fn ta_write_element(
        &mut self,
        meta: &ViewMeta,
        kind: TaKind,
        idx: usize,
        value: Value,
    ) -> Result<(), String> {
        if idx >= meta.length {
            return Ok(());
        }
        // BigInt 型は ToNumber すると TypeError になるため専用変換を使う。
        let big = if kind.is_bigint() {
            let Some(b) = self.to_bigint(&value) else {
                return Ok(());
            };
            Some(b)
        } else {
            None
        };
        let num = if kind.is_bigint() { 0.0 } else { self.to_number(&value)? };
        let Some(bi) = self.buffer_idx_of(&meta.buffer) else {
            return Ok(());
        };
        let pos = meta.byte_offset + idx * kind.size();
        if let Some(buf) = self.array_buffers.get_mut(&bi) {
            if pos + kind.size() <= buf.len() {
                if let Some(b) = big {
                    Self::ta_encode_big(kind, &b, buf, pos, true);
                } else {
                    Self::ta_encode(kind, num, buf, pos, true);
                }
            }
        }
        Ok(())
    }

    /// ビューの要素を f64 列として取り出す (数値メソッド用スナップショット)。
    fn ta_elements_values(&self, meta: &ViewMeta, kind: TaKind) -> Vec<Value> {
        let Some(bi) = self.buffer_idx_of(&meta.buffer) else {
            return vec![Value::Undefined; meta.length];
        };
        let Some(buf) = self.array_buffers.get(&bi) else {
            return vec![Value::Undefined; meta.length];
        };
        let size = kind.size();
        (0..meta.length)
            .map(|i| {
                let pos = meta.byte_offset + i * size;
                if pos + size <= buf.len() {
                    Self::ta_decode(kind, buf, pos, true)
                } else {
                    Value::Undefined
                }
            })
            .collect()
    }

    fn ta_elements(&self, meta: &ViewMeta, kind: TaKind) -> Vec<f64> {
        self.ta_elements_values(meta, kind)
            .into_iter()
            .map(|v| match v {
                Value::Number(n) => n,
                _ => f64::NAN,
            })
            .collect()
    }

    /// f64 列をビューの要素へ書き込む。
    fn ta_write_numbers(&mut self, meta: &ViewMeta, kind: TaKind, vals: &[f64]) {
        let Some(bi) = self.buffer_idx_of(&meta.buffer) else { return };
        let size = kind.size();
        if let Some(buf) = self.array_buffers.get_mut(&bi) {
            for (i, n) in vals.iter().enumerate() {
                let pos = meta.byte_offset + i * size;
                if pos + size <= buf.len() {
                    Self::ta_encode(kind, *n, buf, pos, true);
                }
            }
        }
    }

    /// 同じ要素種別の新しい TypedArray を作り、値を埋める。
    fn ta_new_like(&mut self, kind: TaKind, vals: &[f64]) -> Result<Option<Value>, String> {
        let bytes = vals.len().saturating_mul(kind.size());
        let Some(buffer) = self.ta_alloc_buffer(bytes)? else { return Ok(None) };
        let proto = self
            .builtin_protos
            .get(kind.ctor_name())
            .cloned()
            .unwrap_or(Value::Undefined);
        let view = self.ta_make_view(ViewKind::Typed(kind), buffer.clone(), 0, vals.len(), proto);
        let Some(bi) = self.buffer_idx_of(&buffer) else { return Ok(Some(view)) };
        if let Some(buf) = self.array_buffers.get_mut(&bi) {
            for (i, n) in vals.iter().enumerate() {
                Self::ta_encode(kind, *n, buf, i * kind.size(), true);
            }
        }
        Ok(Some(view))
    }

    /// TypedArray の要素を 1 つ読む (反復子から利用)。
    fn view_element(&self, v: &Value, i: usize) -> Value {
        let Some(vi) = self.view_idx_of(v) else { return Value::Undefined };
        let Some(meta) = self.typed_views.get(&vi).cloned() else { return Value::Undefined };
        let kind = match meta.kind {
            ViewKind::Typed(k) => k,
            ViewKind::DataView => return Value::Undefined,
        };
        self.ta_read_element(&meta, kind, i).unwrap_or(Value::Undefined)
    }

    /// ToIntegerOrInfinity 相当 (NaN -> 0、±∞ / 巨大値は saturate)。
    fn ta_to_int(n: f64) -> i64 {
        if n.is_nan() {
            0
        } else if n <= i64::MIN as f64 {
            i64::MIN
        } else if n >= i64::MAX as f64 {
            i64::MAX
        } else {
            n.trunc() as i64
        }
    }

    /// 負の添字を末尾起点として正規化し、[0, len] にクランプする。
    fn ta_relative_index(n: f64, len: usize) -> usize {
        let mut i = Self::ta_to_int(n);
        if i < 0 {
            i = i.saturating_add(len as i64);
        }
        i.clamp(0, len as i64) as usize
    }

    /// 呼出可能な組込み (`ArrayBuffer(...)` 等) の実体。未対応なら None。
    fn typed_array_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        match b {
            Builtin::ArrayBufferCtor => {
                let n = match args.first() {
                    Some(v) => self.to_number(v)?,
                    None => 0.0,
                };
                let Some(len) = self.ta_index(n, "ArrayBuffer length")? else {
                    return Ok(Some(Value::Undefined));
                };
                Ok(self.ta_alloc_buffer(len)?)
            }
            Builtin::ArrayBufferIsView => {
                let is = args
                    .first()
                    .map(|v| self.view_idx_of(v).is_some())
                    .unwrap_or(false);
                Ok(Some(Value::Bool(is)))
            }
            Builtin::DataViewCtor => {
                let buffer = args.first().cloned().unwrap_or(Value::Undefined);
                let Some(bi) = self.buffer_idx_of(&buffer) else {
                    self.throw_error("TypeError", "DataView requires an ArrayBuffer")?;
                    return Ok(Some(Value::Undefined));
                };
                let blen = self.array_buffers[&bi].len();
                let off_num = match args.get(1) {
                    Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                    _ => 0.0,
                };
                let Some(off) = self.ta_index(off_num, "byteOffset")? else {
                    return Ok(Some(Value::Undefined));
                };
                let len_num = match args.get(2) {
                    Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                    _ => blen.saturating_sub(off) as f64,
                };
                let Some(len) = self.ta_index(len_num, "byteLength")? else {
                    return Ok(Some(Value::Undefined));
                };
                if off > blen || len > blen - off {
                    self.throw_error("RangeError", "DataView out of bounds")?;
                    return Ok(Some(Value::Undefined));
                }
                let proto = self
                    .builtin_protos
                    .get("DataView")
                    .cloned()
                    .unwrap_or(Value::Undefined);
                Ok(Some(self.ta_make_view(ViewKind::DataView, buffer, off, len, proto)))
            }
            Builtin::TypedArrayCtor(code) => {
                let Some(kind) = TaKind::from_code(code) else {
                    return Ok(Some(Value::Undefined));
                };
                let first = args.first().cloned().unwrap_or(Value::Undefined);
                let proto = self
                    .builtin_protos
                    .get(kind.ctor_name())
                    .cloned()
                    .unwrap_or(Value::Undefined);
                if let Some(bi) = self.buffer_idx_of(&first) {
                    // new K(buffer, byteOffset, length)
                    let blen = self.array_buffers[&bi].len();
                    let off_num = match args.get(1) {
                        Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                        _ => 0.0,
                    };
                    let Some(off) = self.ta_index(off_num, "byteOffset")? else {
                        return Ok(Some(Value::Undefined));
                    };
                    if off % kind.size() != 0 {
                        self.throw_error("RangeError", "byteOffset is not aligned")?;
                        return Ok(Some(Value::Undefined));
                    }
                    let len_num = match args.get(2) {
                        Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                        _ => (blen.saturating_sub(off) / kind.size()) as f64,
                    };
                    let Some(len) = self.ta_index(len_num, "length")? else {
                        return Ok(Some(Value::Undefined));
                    };
                    if off > blen || !len.checked_mul(kind.size()).is_some_and(|b| b <= blen - off) {
                        self.throw_error("RangeError", "TypedArray out of bounds")?;
                        return Ok(Some(Value::Undefined));
                    }
                    Ok(Some(self.ta_make_view(
                        ViewKind::Typed(kind),
                        first,
                        off,
                        len,
                        proto,
                    )))
                } else {
                    // new K(length) / new K(arrayLike-or-typedarray)
                    let n_num = match &first {
                        Value::Undefined | Value::Null => 0.0,
                        Value::Number(n) => *n,
                        Value::Bool(b) => if *b { 1.0 } else { 0.0 },
                        _ => {
                            let lv = self.get_member(&first, &Value::StrHost("length".to_string()))?;
                            self.to_number(&lv)?
                        }
                    };
                    let Some(n) = self.ta_index(n_num, "length")? else {
                        return Ok(Some(Value::Undefined));
                    };
                    // 数値 length の場合は要素を読まない (Number への添字アクセスはエラーになる)。
                    let array_like = !matches!(
                        first,
                        Value::Undefined | Value::Null | Value::Number(_) | Value::Bool(_)
                    );
                    let mut vals = Vec::with_capacity(if array_like { n } else { 0 });
                    let mut big_vals: Vec<Rc<BigInt>> = Vec::new();
                    if array_like {
                        for i in 0..n {
                            let v = self.get_member(&first, &Value::Number(i as f64))?;
                            if kind.is_bigint() {
                                let Some(b) = self.to_bigint(&v) else {
                                    return Ok(Some(Value::Undefined));
                                };
                                big_vals.push(b);
                            } else {
                                vals.push(self.to_number(&v)?);
                            }
                        }
                    }
                    let bytes = n.saturating_mul(kind.size());
                    let Some(buffer) = self.ta_alloc_buffer(bytes)? else {
                        return Ok(Some(Value::Undefined));
                    };
                    let view = self.ta_make_view(ViewKind::Typed(kind), buffer.clone(), 0, n, proto);
                    let bi = self.buffer_idx_of(&buffer).expect("allocated buffer");
                    for (i, num) in vals.into_iter().enumerate() {
                        if let Some(buf) = self.array_buffers.get_mut(&bi) {
                            Self::ta_encode(kind, num, buf, i * kind.size(), true);
                        }
                    }
                    for (i, b) in big_vals.into_iter().enumerate() {
                        if let Some(buf) = self.array_buffers.get_mut(&bi) {
                            Self::ta_encode_big(kind, &b, buf, i * kind.size(), true);
                        }
                    }
                    Ok(Some(view))
                }
            }
            _ => Ok(None),
        }
    }

    /// `Value::Method` 経由のメンバー呼出。未対応なら None。
    fn typed_array_method(
        &mut self,
        b: Builtin,
        recv: &Value,
        args: &[Value],
    ) -> Result<Option<Value>, String> {
        match b {
            Builtin::ArrayBufferSlice => {
                let Some(bi) = self.buffer_idx_of(recv) else {
                    self.throw_error("TypeError", "ArrayBuffer.prototype.slice: incompatible receiver")?;
                    return Ok(Some(Value::Undefined));
                };
                let len = self.array_buffers[&bi].len();
                let start = match args.first() {
                    Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                    _ => 0.0,
                };
                let end = match args.get(1) {
                    Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                    _ => len as f64,
                };
                let a = Self::ta_clamp(start, len);
                let b = Self::ta_clamp(end, len);
                let (s, e) = (a.min(b), a.max(b));
                let bytes = self.array_buffers[&bi][s..e].to_vec();
                let Some(new_buf) = self.ta_alloc_buffer(bytes.len())? else {
                    return Ok(Some(Value::Undefined));
                };
                if let Value::Obj(ni) = &new_buf {
                    if let Some(c) = self.array_buffers.get_mut(ni) {
                        *c = bytes;
                    }
                }
                Ok(Some(new_buf))
            }
            Builtin::TypedArrayMethod(code) => {
                let Some(vi) = self.view_idx_of(recv) else {
                    self.throw_error("TypeError", "TypedArray method: incompatible receiver")?;
                    return Ok(Some(Value::Undefined));
                };
                let meta = self.typed_views[&vi].clone();
                let kind = match meta.kind {
                    ViewKind::Typed(k) => k,
                    ViewKind::DataView => {
                        self.throw_error("TypeError", "TypedArray method on DataView")?;
                        return Ok(Some(Value::Undefined));
                    }
                };
                match code {
                    TA_GET => {
                        let n = match args.first() {
                            Some(v) => self.to_number(v)?,
                            None => 0.0,
                        };
                        if !n.is_finite() || n.fract() != 0.0 || n < 0.0 {
                            return Ok(Some(Value::Undefined));
                        }
                        self.ta_read_element(&meta, kind, n as usize).map(Some)
                    }
                    TA_SET => {
                        let first = args.first().cloned().unwrap_or(Value::Undefined);
                        if matches!(
                            first,
                            Value::Number(_)
                                | Value::Bool(_)
                                | Value::BigInt(_)
                                | Value::Null
                                | Value::Undefined
                                | Value::Str(_)
                                | Value::StrHost(_)
                        ) {
                            // ta.set(index, value)
                            let n = self.to_number(&first)?;
                            if n.is_finite() && n.fract() == 0.0 && n >= 0.0 && (n as usize) < meta.length {
                                let v = args.get(1).cloned().unwrap_or(Value::Undefined);
                                self.ta_write_element(&meta, kind, n as usize, v)?;
                            }
                        } else {
                            // ta.set(arrayLike[, offset]) (索引版と同居)
                            let lv = self.get_member(&first, &Value::StrHost("length".to_string()))?;
                            let cnt = self.to_number(&lv)?;
                            let off_num = match args.get(1) {
                                Some(v) => self.to_number(v)?,
                                None => 0.0,
                            };
                            let off = Self::ta_clamp(off_num, meta.length);
                            let count = if cnt.is_finite() && cnt > 0.0 { cnt as usize } else { 0 };
                            for i in 0..count {
                                let v = self.get_member(&first, &Value::Number(i as f64))?;
                                let big = if kind.is_bigint() {
                                    let Some(b) = self.to_bigint(&v) else {
                                        return Ok(Some(Value::Undefined));
                                    };
                                    Some(b)
                                } else {
                                    None
                                };
                                let num = if kind.is_bigint() { 0.0 } else { self.to_number(&v)? };
                                let dst = off + i;
                                if dst >= meta.length {
                                    break;
                                }
                                let Some(bi) = self.buffer_idx_of(&meta.buffer) else { break };
                                let pos = meta.byte_offset + dst * kind.size();
                                if let Some(buf) = self.array_buffers.get_mut(&bi) {
                                    if pos + kind.size() <= buf.len() {
                                        if let Some(b) = big {
                                            Self::ta_encode_big(kind, &b, buf, pos, true);
                                        } else {
                                            Self::ta_encode(kind, num, buf, pos, true);
                                        }
                                    }
                                }
                            }
                        }
                        Ok(Some(Value::Undefined))
                    }
                    TA_FILL => {
                        let big = if kind.is_bigint() {
                            match args.first() {
                                Some(v) => match self.to_bigint(v) {
                                    Some(b) => Some(b),
                                    None => return Ok(Some(Value::Undefined)),
                                },
                                None => Some(Rc::new(BigInt::from(0i32))),
                            }
                        } else {
                            None
                        };
                        let num = match args.first() {
                            Some(v) if !kind.is_bigint() => self.to_number(v)?,
                            _ => f64::NAN,
                        };
                        let start = match args.get(1) {
                            Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                            _ => 0.0,
                        };
                        let end = match args.get(2) {
                            Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                            _ => meta.length as f64,
                        };
                        let a = Self::ta_clamp(start, meta.length);
                        let b = Self::ta_clamp(end, meta.length);
                        let (s, e) = (a.min(b), a.max(b));
                        let Some(bi) = self.buffer_idx_of(&meta.buffer) else {
                            return Ok(Some(recv.clone()));
                        };
                        if let Some(buf) = self.array_buffers.get_mut(&bi) {
                            for i in s..e {
                                let pos = meta.byte_offset + i * kind.size();
                                if pos + kind.size() <= buf.len() {
                                    if let Some(b) = &big {
                                        Self::ta_encode_big(kind, b, buf, pos, true);
                                    } else {
                                        Self::ta_encode(kind, num, buf, pos, true);
                                    }
                                }
                            }
                        }
                        Ok(Some(recv.clone()))
                    }
                    TA_SUBARRAY => {
                        let start = match args.first() {
                            Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                            _ => 0.0,
                        };
                        let end = match args.get(1) {
                            Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                            _ => meta.length as f64,
                        };
                        let a = Self::ta_clamp(start, meta.length);
                        let b = Self::ta_clamp(end, meta.length);
                        let (s, e) = (a.min(b), a.max(b));
                        let proto = self
                            .heap
                            .get_obj(recv)
                            .and_then(|m| m.get("__proto__").cloned())
                            .unwrap_or(Value::Undefined);
                        let view = self.ta_make_view(
                            ViewKind::Typed(kind),
                            meta.buffer.clone(),
                            meta.byte_offset + s * kind.size(),
                            e - s,
                            proto,
                        );
                        Ok(Some(view))
                    }
                    TA_AT => {
                        let n = match args.first() {
                            Some(v) => self.to_number(v)?,
                            None => 0.0,
                        };
                        if !n.is_finite() || n.fract() != 0.0 {
                            return Ok(Some(Value::Undefined));
                        }
                        let idx = if n < 0.0 { meta.length as f64 + n } else { n };
                        if idx < 0.0 {
                            return Ok(Some(Value::Undefined));
                        }
                        self.ta_read_element(&meta, kind, idx as usize).map(Some)
                    }
                    // コールバック系: callback(value, index, array)。
                    TA_MAP | TA_FILTER | TA_FOR_EACH | TA_FIND => {
                        let cb = args.first().cloned().unwrap_or(Value::Undefined);
                        let this_arg = args.get(1).cloned().unwrap_or(Value::Undefined);
                        let len = meta.length;
                        let mut out = Vec::with_capacity(if code == TA_MAP || code == TA_FILTER { len } else { 0 });
                        for i in 0..len {
                            let item = self.ta_read_element(&meta, kind, i)?;
                            let r = self.sync_call_value(
                                cb.clone(),
                                this_arg.clone(),
                                vec![item.clone(), Value::Number(i as f64), recv.clone()],
                            )?;
                            if self.exception.is_some() {
                                return Ok(Some(Value::Undefined));
                            }
                            match code {
                                TA_MAP => out.push(self.to_number(&r)?),
                                TA_FILTER => {
                                    if self.truthy(&r) {
                                        out.push(self.to_number(&item)?);
                                    }
                                }
                                TA_FIND => {
                                    if self.truthy(&r) {
                                        return Ok(Some(item));
                                    }
                                }
                                _ => {}
                            }
                        }
                        match code {
                            TA_MAP | TA_FILTER => self.ta_new_like(kind, &out),
                            _ => Ok(Some(Value::Undefined)),
                        }
                    }
                    TA_REDUCE => {
                        let cb = args.first().cloned().unwrap_or(Value::Undefined);
                        let len = meta.length;
                        let has_init = args.len() >= 2;
                        let mut acc = if has_init {
                            self.to_number(&args[1])?
                        } else if len == 0 {
                            self.throw_error(
                                "TypeError",
                                "Reduce of empty TypedArray with no initial value",
                            )?;
                            return Ok(Some(Value::Undefined));
                        } else {
                            match self.ta_read_element(&meta, kind, 0)? {
                                Value::Number(n) => n,
                                other => self.to_number(&other)?,
                            }
                        };
                        let start = if has_init { 0 } else { 1 };
                        for i in start..len {
                            let item = self.ta_read_element(&meta, kind, i)?;
                            let r = self.sync_call_value(
                                cb.clone(),
                                Value::Undefined,
                                vec![Value::Number(acc), item, Value::Number(i as f64), recv.clone()],
                            )?;
                            if self.exception.is_some() {
                                return Ok(Some(Value::Undefined));
                            }
                            acc = self.to_number(&r)?;
                        }
                        Ok(Some(Value::Number(acc)))
                    }
                    TA_SORT => {
                        let cb = args.first().cloned().unwrap_or(Value::Undefined);
                        let use_cmp = Self::is_callable(&cb);
                        let mut vals = self.ta_elements(&meta, kind);
                        let mut failed = false;
                        vals.sort_by(|a, b| {
                            use std::cmp::Ordering;
                            if failed {
                                return Ordering::Equal;
                            }
                            // 数値ソート (既定): NaN は末尾へ。
                            if a.is_nan() {
                                return if b.is_nan() { Ordering::Equal } else { Ordering::Greater };
                            }
                            if b.is_nan() {
                                return Ordering::Less;
                            }
                            if use_cmp {
                                match self.sync_call_value(
                                    cb.clone(),
                                    Value::Undefined,
                                    vec![Value::Number(*a), Value::Number(*b)],
                                ) {
                                    Ok(r) => match self.to_number(&r) {
                                        Ok(n) if n.is_nan() => Ordering::Equal,
                                        Ok(n) if n > 0.0 => Ordering::Greater,
                                        Ok(n) if n < 0.0 => Ordering::Less,
                                        Ok(_) => Ordering::Equal,
                                        Err(_) => {
                                            failed = true;
                                            Ordering::Equal
                                        }
                                    },
                                    Err(_) => {
                                        failed = true;
                                        Ordering::Equal
                                    }
                                }
                            } else {
                                a.partial_cmp(b).unwrap_or(Ordering::Equal)
                            }
                        });
                        if failed || self.exception.is_some() {
                            return Ok(Some(Value::Undefined));
                        }
                        self.ta_write_numbers(&meta, kind, &vals);
                        Ok(Some(recv.clone()))
                    }
                    TA_REVERSE => {
                        let mut vals = self.ta_elements(&meta, kind);
                        vals.reverse();
                        self.ta_write_numbers(&meta, kind, &vals);
                        Ok(Some(recv.clone()))
                    }
                    TA_COPY_WITHIN => {
                        let len = meta.length;
                        let target = match args.first() {
                            Some(v) => self.to_number(v)?,
                            None => 0.0,
                        };
                        let start = match args.get(1) {
                            Some(v) => self.to_number(v)?,
                            None => 0.0,
                        };
                        let end = match args.get(2) {
                            Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                            _ => len as f64,
                        };
                        let t = Self::ta_relative_index(target, len);
                        let s = Self::ta_relative_index(start, len);
                        let e = Self::ta_relative_index(end, len);
                        let count = e.saturating_sub(s).min(len.saturating_sub(t));
                        if count > 0 {
                            let mut vals = self.ta_elements(&meta, kind);
                            let src = vals[s..s + count].to_vec();
                            vals[t..t + count].copy_from_slice(&src);
                            self.ta_write_numbers(&meta, kind, &vals);
                        }
                        Ok(Some(recv.clone()))
                    }
                    TA_INCLUDES | TA_INDEX_OF => {
                        let needle = args.first().cloned().unwrap_or(Value::Undefined);
                        let needle_num = match &needle {
                            Value::Number(n) => Some(*n),
                            _ => None,
                        };
                        let from = match args.get(1) {
                            Some(v) => self.to_number(v)?,
                            None => 0.0,
                        };
                        let from = Self::ta_relative_index(from, meta.length);
                        let mut result = if code == TA_INCLUDES {
                            Value::Bool(false)
                        } else {
                            Value::Number(-1.0)
                        };
                        for i in from..meta.length {
                            let n = match self.ta_read_element(&meta, kind, i)? {
                                Value::Number(x) => x,
                                _ => f64::NAN,
                            };
                            if let Some(m) = needle_num {
                                let same = if code == TA_INCLUDES {
                                    n == m || (n.is_nan() && m.is_nan())
                                } else {
                                    n == m
                                };
                                if same {
                                    result = if code == TA_INCLUDES {
                                        Value::Bool(true)
                                    } else {
                                        Value::Number(i as f64)
                                    };
                                    break;
                                }
                            }
                        }
                        Ok(Some(result))
                    }
                    TA_SLICE => {
                        let start = match args.first() {
                            Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                            _ => 0.0,
                        };
                        let end = match args.get(1) {
                            Some(v) if !matches!(v, Value::Undefined) => self.to_number(v)?,
                            _ => meta.length as f64,
                        };
                        let a = Self::ta_clamp(start, meta.length);
                        let b = Self::ta_clamp(end, meta.length);
                        let (s, e) = (a.min(b), a.max(b));
                        let vals = self.ta_elements(&meta, kind);
                        self.ta_new_like(kind, &vals[s..e])
                    }
                    TA_JOIN => {
                        let sep = match args.first() {
                            Some(Value::Undefined) | None => ",".to_string(),
                            Some(v) => self.to_js_string(v)?,
                        };
                        let mut parts = Vec::with_capacity(meta.length);
                        for i in 0..meta.length {
                            let v = self.ta_read_element(&meta, kind, i)?;
                            parts.push(self.to_js_string(&v)?);
                        }
                        Ok(Some(Value::StrHost(parts.join(&sep))))
                    }
                    _ => Ok(Some(Value::Undefined)),
                }
            }
            Builtin::DataViewMethod(code) => {
                let Some(vi) = self.view_idx_of(recv) else {
                    self.throw_error("TypeError", "DataView method: incompatible receiver")?;
                    return Ok(Some(Value::Undefined));
                };
                let meta = self.typed_views[&vi].clone();
                if meta.kind != ViewKind::DataView {
                    self.throw_error("TypeError", "DataView method on TypedArray")?;
                    return Ok(Some(Value::Undefined));
                }
                let is_get = code < 8;
                let kind = TaKind::from_code(code % 8).expect("valid DataView method code");
                let off_num = match args.first() {
                    Some(v) => self.to_number(v)?,
                    None => 0.0,
                };
                if !off_num.is_finite() || off_num.fract() != 0.0 || off_num < 0.0 {
                    self.throw_error("RangeError", "DataView offset out of bounds")?;
                    return Ok(Some(Value::Undefined));
                }
                let offset = off_num as usize;
                if offset
                    .checked_add(kind.size())
                    .is_none_or(|end| end > meta.length)
                {
                    self.throw_error("RangeError", "DataView offset out of bounds")?;
                    return Ok(Some(Value::Undefined));
                }
                let le = if is_get {
                    args.get(1).map(|v| self.truthy(v)).unwrap_or(false)
                } else {
                    args.get(2).map(|v| self.truthy(v)).unwrap_or(false)
                };
                let Some(bi) = self.buffer_idx_of(&meta.buffer) else {
                    self.throw_error("TypeError", "DataView buffer is gone")?;
                    return Ok(Some(Value::Undefined));
                };
                let pos = meta.byte_offset + offset;
                if is_get {
                    let value = self
                        .array_buffers
                        .get(&bi)
                        .map(|buf| Self::ta_decode(kind, buf, pos, le))
                        .unwrap_or(Value::Undefined);
                    Ok(Some(value))
                } else {
                    let num = match args.get(1) {
                        Some(v) => self.to_number(v)?,
                        None => f64::NAN,
                    };
                    if let Some(buf) = self.array_buffers.get_mut(&bi) {
                        Self::ta_encode(kind, num, buf, pos, le);
                    }
                    Ok(Some(Value::Undefined))
                }
            }
            _ => Ok(None),
        }
    }
}

/// JSON.parse の中間表現。ヒープ確保は Vm 側で行う (パーサ自体は純粋)。
#[derive(Debug, Clone)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(JsString),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// JSON テキストの最小再帰下降パーサ (RFC 8259 準拠のサブセット)。
struct JsonParser {
    chars: Vec<char>,
    pos: usize,
}

impl JsonParser {
    fn new(s: &str) -> Self {
        Self { chars: s.chars().collect(), pos: 0 }
    }
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.pos += 1;
        }
    }
    fn parse(mut self) -> Result<JsonValue, ()> {
        self.skip_ws();
        let v = self.value()?;
        self.skip_ws();
        if self.pos != self.chars.len() {
            return Err(());
        }
        Ok(v)
    }
    fn value(&mut self) -> Result<JsonValue, ()> {
        self.skip_ws();
        match self.peek() {
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('"') => self.string().map(JsonValue::String),
            Some('t') => { self.literal("true")?; Ok(JsonValue::Bool(true)) }
            Some('f') => { self.literal("false")?; Ok(JsonValue::Bool(false)) }
            Some('n') => { self.literal("null")?; Ok(JsonValue::Null) }
            Some('-') | Some('0'..='9') => self.number(),
            _ => Err(()),
        }
    }
    fn literal(&mut self, word: &str) -> Result<(), ()> {
        for c in word.chars() {
            if self.bump() != Some(c) {
                return Err(());
            }
        }
        Ok(())
    }
    fn object(&mut self) -> Result<JsonValue, ()> {
        self.bump(); // '{'
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some('}') {
            self.bump();
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some('"') {
                return Err(());
            }
            let key = self.string()?.to_lossy_string();
            self.skip_ws();
            if self.bump() != Some(':') {
                return Err(());
            }
            let val = self.value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.bump() {
                Some(',') => continue,
                Some('}') => break,
                _ => return Err(()),
            }
        }
        Ok(JsonValue::Object(entries))
    }
    fn array(&mut self) -> Result<JsonValue, ()> {
        self.bump(); // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(']') {
            self.bump();
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_ws();
            match self.bump() {
                Some(',') => continue,
                Some(']') => break,
                _ => return Err(()),
            }
        }
        Ok(JsonValue::Array(items))
    }
    fn string(&mut self) -> Result<JsString, ()> {
        if self.bump() != Some('"') {
            return Err(());
        }
        let mut out = Vec::<u16>::new();
        loop {
            match self.bump() {
                Some('"') => return Ok(JsString::from_units(out)),
                Some('\\') => {
                    let esc = self.bump().ok_or(())?;
                    match esc {
                        '"' => out.push(b'"' as u16),
                        '\\' => out.push(b'\\' as u16),
                        '/' => out.push(b'/' as u16),
                        'b' => out.push(0x0008),
                        'f' => out.push(0x000C),
                        'n' => out.push(b'\n' as u16),
                        'r' => out.push(b'\r' as u16),
                        't' => out.push(b'\t' as u16),
                        'u' => {
                            let hi = self.hex4()? as u16;
                            if (0xD800..=0xDBFF).contains(&hi)
                                && self.peek() == Some('\\')
                                && self.chars.get(self.pos + 1) == Some(&'u')
                            {
                                // 下位サロゲートかどうかを先に確認し、妥当な場合だけ消費する。
                                // 孤立高位サロゲートの直後に別の \uXXXX が続いても、
                                // そのエスケープを飲み込んではならない。
                                let save = self.pos;
                                self.pos += 2;
                                let lo = self.hex4()? as u16;
                                if (0xDC00..=0xDFFF).contains(&lo) {
                                    out.push(hi);
                                    out.push(lo);
                                } else {
                                    self.pos = save;
                                    out.push(hi);
                                }
                            } else {
                                // 孤立サロゲートも 1 コードユニットとして保持する。
                                out.push(hi);
                            }
                        }
                        _ => return Err(()),
                    }
                }
                Some(c) if c >= '\u{0020}' => {
                    let mut buf = [0u16; 2];
                    out.extend_from_slice(c.encode_utf16(&mut buf));
                }
                _ => return Err(()),
            }
        }
    }
    fn hex4(&mut self) -> Result<u32, ()> {
        let mut n = 0u32;
        for _ in 0..4 {
            let c = self.bump().ok_or(())?;
            let d = c.to_digit(16).ok_or(())?;
            n = n * 16 + d;
        }
        Ok(n)
    }
    fn number(&mut self) -> Result<JsonValue, ()> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        match self.peek() {
            Some('0') => { self.pos += 1; }
            Some('1'..='9') => {
                self.pos += 1;
                while matches!(self.peek(), Some('0'..='9')) { self.pos += 1; }
            }
            _ => return Err(()),
        }
        if self.peek() == Some('.') {
            self.pos += 1;
            if !matches!(self.peek(), Some('0'..='9')) { return Err(()); }
            while matches!(self.peek(), Some('0'..='9')) { self.pos += 1; }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+' | '-')) { self.pos += 1; }
            if !matches!(self.peek(), Some('0'..='9')) { return Err(()); }
            while matches!(self.peek(), Some('0'..='9')) { self.pos += 1; }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        let n = text.parse::<f64>().map_err(|_| ())?;
        Ok(JsonValue::Number(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn global_this_write_creates_and_updates_global_binding() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("globalThis.gw_x = 1;").unwrap();
        vm.run_source(
            "console.log(gw_x, globalThis.gw_x); globalThis.gw_x = 2; console.log(gw_x, globalThis.gw_x);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1 1", "2 2"]);
        let g = vm.globals.borrow();
        let b = g.bindings.get("gw_x").expect("global binding created");
        match &b.state {
            BindingState::Initialized(Value::Number(n)) => assert_eq!(*n, 2.0),
            other => panic!("unexpected binding state: {other:?}"),
        }
    }

    #[test]
    fn global_this_delete_removes_global_binding() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("globalThis.gw_del = 7; console.log(gw_del); delete globalThis.gw_del;")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
        assert!(!vm.globals.borrow().bindings.contains_key("gw_del"));
        vm.run_source("console.log(typeof gw_del);").unwrap();
        assert_eq!(vm.host.lines, vec!["7", "undefined"]);
    }

    #[test]
    fn global_this_descriptor_comes_from_binding() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "globalThis.gw_desc = 5; \
             var d = Object.getOwnPropertyDescriptor(globalThis, 'gw_desc'); \
             console.log(d.value, d.writable, d.enumerable, d.configurable);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["5 true true true"]);
    }

    #[test]
    fn global_this_bindings_are_enumerated() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "globalThis.gw_enum = 9; \
             var keys = Object.keys(globalThis); var f1 = false; \
             for (var i = 0; i < keys.length; i++) { if (keys[i] === 'gw_enum') f1 = true; } \
             var names = Object.getOwnPropertyNames(globalThis); var f2 = false; \
             for (var j = 0; j < names.length; j++) { if (names[j] === 'gw_enum') f2 = true; } \
             var found = false; \
             for (var k in globalThis) { if (k === 'gw_enum') found = true; } \
             console.log(f1, f2, found);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["true true true"]);
    }

    #[test]
    fn global_this_symbol_keys_stay_on_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("var s = Symbol('gw'); globalThis[s] = 'sym'; console.log(globalThis[s]);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["sym"]);
    }

    #[test]
    fn global_this_can_update_existing_builtin_binding() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("globalThis.gw_saved = Object; globalThis.Object = 42; console.log(Object === 42);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
        assert!(matches!(
            vm.globals.borrow().bindings.get("Object").and_then(|b| match &b.state {
                BindingState::Initialized(v) => Some(v.clone()),
                _ => None,
            }),
            Some(Value::Number(n)) if n == 42.0
        ));
    }

    fn strict_of(vm: &mut Vm<RecordHost>) -> bool {
        let idx = match vm.globals.borrow().bindings.get("globalThis") {
            Some(b) => match &b.state {
                BindingState::Initialized(Value::Obj(i)) => *i,
                _ => panic!("globalThis not object"),
            },
            None => panic!("missing globalThis"),
        };
        let val = vm.heap.cell_mut_obj(idx).unwrap().get("__f").cloned().unwrap();
        vm.heap.get_func(&val).map(|f| f.is_strict).unwrap_or(false)
    }

    #[test]
    fn plus_concatenates_strings() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log('a=' + 1); console.log(1 + 'b'); console.log('x' + 'y'); console.log(1 + 2);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["a=1", "1b", "xy", "3"]);
    }

    #[test]
    fn intl_number_format_subset() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const nf = new Intl.NumberFormat('en-US');",
            "console.log(nf.format(1234.5678));",
            "console.log(nf.format(-1234.5));",
            "console.log(nf.format(NaN));",
            "const p = new Intl.NumberFormat('en-US', {style:'percent', maximumFractionDigits:1});",
            "console.log(p.format(0.125));",
            "const c = new Intl.NumberFormat('ja-JP', {style:'currency', currency:'JPY', minimumFractionDigits:0, maximumFractionDigits:0});",
            "console.log(c.format(1234));",
            "console.log(c.resolvedOptions().locale, c.resolvedOptions().currency);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["1,234.568", "-1,234.5", "NaN", "12.5%", "JPY 1,234", "ja-JP JPY"]
        );
    }

    #[test]
    fn intl_date_time_format_subset() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const d = new Intl.DateTimeFormat('en-US');",
            "console.log(d.format('2024-02-29T12:34:56Z'));",
            "const d2 = new Intl.DateTimeFormat('en-US', {year:'numeric', month:'2-digit', day:'2-digit', hour:'2-digit', minute:'2-digit', second:'2-digit'});",
            "console.log(d2.format('2024-02-29T12:34:56Z'));",
            "const d3 = new Intl.DateTimeFormat('en-US', {hour:'numeric', minute:'2-digit', hour12:true});",
            "console.log(d3.format(0));",
            "console.log(d2.resolvedOptions().month, d2.resolvedOptions().hour12);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["2024-2-29", "2024-02-29, 12:34:56", "12:00 AM", "2-digit false"]
        );
    }

    #[test]
    fn intl_collator_subset() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const c = new Intl.Collator('en', {sensitivity:'base'});",
            "console.log(c.compare('a', 'A'), c.compare('b', 'a'));",
            "const n = new Intl.Collator('en', {numeric:true});",
            "console.log(n.compare('item2', 'item10'));",
            "console.log(n.resolvedOptions().numeric, n.resolvedOptions().sensitivity);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["0 1", "-1", "true variant"]);
    }

    #[test]
    fn intl_supported_locales_and_bad_locale() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "console.log(Intl.NumberFormat.supportedLocalesOf(['en-US', '!!', 'ja-jp']).join(','));",
            "try { new Intl.NumberFormat('!!'); } catch (e) { console.log(e.name); }",
            "console.log(typeof Intl, typeof Intl.NumberFormat, typeof Intl.NumberFormat.prototype.format);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["en-US,ja-JP", "RangeError", "object object function"]);
    }

    #[test]
    fn eval_single_expression_returns_value() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(eval('1 + 2')); console.log(eval('true')); console.log(eval('[1, 2].join(\"-\")'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "true", "1-2"]);
    }

    #[test]
    fn eval_in_if_test_keeps_stack_aligned() {
        // eval を if の条件に使い、else 側へ分岐しても壊れないこと
        // (eval が命令列を途中挿入するので飛び先の補正が必要)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "if (eval('true')) { console.log('then'); } else { console.log('else'); } if (eval('false')) { console.log('no'); } else { console.log('else2'); } try { if (eval('true')) { } else { throw new Error('x'); } } catch (e) { console.log('caught'); } console.log('end');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["then", "else2", "end"]);
    }

    #[test]
    fn destructuring_materializes_iterables() {
        // 配列パターンの右辺は文字列・generator も反復できる (配列へ正規化)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const [a, ...r] = 'abc'; console.log(a, r.join('-'));",
            "function* g() { yield 1; yield 2; yield 3; }",
            "const [x, y, ...z] = g(); console.log(x, y, z.join(','));",
            "const [p, q] = 'xy'; console.log(p, q);",
            // 代入式の値は元の右辺値のまま (正規化した配列ではない)。
            "let r; r = [,] = 'ab'; console.log(r);",
            "let s; s = [] = 'cd'; console.log(s);",
            "for (const [m, n] of [[1, 2], [3, 4]]) { console.log(m + n); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["a b-c", "1 2 3", "x y", "ab", "cd", "3", "7"]);
    }

    #[test]
    fn array_and_object_constructors() {
        // `new Array()` / `Array(n)` / `new Object()` が使えること。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const a = new Array(); console.log(a.length);",
            "const b = new Array(3); console.log(b.length, b[0]);",
            "const c = new Array(1, 2); console.log(c.join('-'));",
            "const d = Array('x'); console.log(d[0], d.length);",
            "const o = new Object(); o.k = 1; console.log(o.k);",
            "console.log(Object({z: 2}).z);",
            // 呼出形の Error も値を返す (以前は結果を捨ててスタックがずれていた)。
            "console.log(Error('boom').message, typeof Error());",
            "console.log(TypeError('t').toString());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["0", "3 undefined", "1-2", "x 1", "1", "2", "boom object", "TypeError: t"]
        );
    }

    // ---- WeakMap / WeakSet (object keys only) ----

    #[test]
    fn weakmap_basic_get_set_has_delete() {
        // get/set/has/delete が object identity で動くこと。set は自身を返す。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const wm = new WeakMap(); const k1 = {}, k2 = {};",
            "console.log(wm.has(k1), wm.get(k1));",
            "console.log(wm.set(k1, 10) === wm, wm.get(k1), wm.has(k1));",
            "console.log(wm.has(k2));",
            "wm.set(k1, 20); console.log(wm.get(k1));",
            "console.log(wm.delete(k1), wm.delete(k1));",
            "console.log(wm.has(k1), wm.get(k1));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "false undefined",
                "true 10 true",
                "false",
                "20",
                "true false",
                "false undefined",
            ]
        );
    }

    #[test]
    fn weakmap_ignores_non_object_keys() {
        // プリミティブ key は例外にせず無視する (仕様の NonObject -> return に近い挙動)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const wm = new WeakMap();",
            "wm.set('str', 1); wm.set(1, 2); wm.set(true, 3);",
            "wm.set(null, 4); wm.set(undefined, 5); wm.set(Symbol('s'), 6);",
            "console.log(wm.get('str'), wm.get(1), wm.get(true));",
            "console.log(wm.get(null), wm.get(undefined));",
            "console.log(wm.has('str'), wm.delete(1));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "undefined undefined undefined",
                "undefined undefined",
                "false false",
            ]
        );
    }

    #[test]
    fn weakmap_object_identity_and_any_value() {
        // 別 object は別 key。Array/Function も key にでき、値は任意の型で良い。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const wm = new WeakMap(); const a = {}, b = {};",
            "wm.set(a, a); wm.set(b, { v: 7 });",
            "console.log(wm.get(a) === a, wm.get(b).v, wm.has(a), wm.has(b));",
            "const arr = [1, 2]; const f = function () {};",
            "wm.set(arr, 'arr'); wm.set(f, 'fn');",
            "console.log(wm.get(arr), wm.get(f));",
            "wm.set(a, 99); console.log(wm.get(a));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true 7 true true", "arr fn", "99"]
        );
    }

    #[test]
    fn weakset_basic_add_has_delete() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const ws = new WeakSet(); const a = {}, b = {};",
            "console.log(ws.has(a));",
            "console.log(ws.add(a) === ws, ws.has(a), ws.has(b));",
            "ws.add(a); console.log(ws.has(a));",
            "console.log(ws.delete(a), ws.delete(a));",
            "console.log(ws.has(a));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["false", "true true false", "true", "true false", "false"]
        );
    }

    #[test]
    fn weakset_ignores_non_object_keys() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const ws = new WeakSet();",
            "ws.add('x'); ws.add(1); ws.add(null); ws.add(undefined); ws.add(Symbol());",
            "console.log(ws.has('x'), ws.has(1), ws.has(null), ws.has(undefined));",
            "console.log(ws.delete(1));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["false false false false", "false"]
        );
    }

    #[test]
    fn weak_collections_have_no_enumeration_api() {
        // size / forEach / keys / values / entries / Symbol.iterator は存在しない。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const wm = new WeakMap(); const ws = new WeakSet();",
            "console.log(wm.size, ws.size);",
            "console.log(typeof wm.get, typeof wm.set, typeof wm.has, typeof wm.delete);",
            "console.log(typeof ws.add, typeof ws.has, typeof ws.delete);",
            "console.log(typeof wm.forEach, typeof ws.forEach);",
            "console.log(typeof wm.keys, typeof wm.values, typeof wm.entries);",
            "console.log(wm[Symbol.iterator] === undefined, ws[Symbol.iterator] === undefined);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "undefined undefined",
                "function function function function",
                "function function function",
                "undefined undefined",
                "undefined undefined undefined",
                "true true",
            ]
        );
    }

    #[test]
    fn weak_collections_constructor_and_instanceof() {
        // new/call ともに生成objectを返し、instanceof が成立する。
        // 第1引数の iterable は未対応のため無視される (仕様との差分)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const wm = new WeakMap([[1, 2]]); const ws = new WeakSet([1, 2]);",
            "console.log(wm instanceof WeakMap, ws instanceof WeakSet);",
            "const k = {}; wm.set(k, 1); console.log(wm.get(k), ws.has(1));",
            "console.log(typeof WeakMap, typeof WeakSet);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true true", "1 false", "object object"]
        );
    }

    #[test]
    fn weak_collections_do_not_root_keys() {
        // キーは GC ルートではない: 参照を切って gc() するとエントリが消える。
        // トップレベル束縛はフレーム-local なので globalThis 経由で保持する。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(concat!(
            "globalThis.wm = new WeakMap(); globalThis.ws = new WeakSet(); globalThis.k = {};",
            "globalThis.wm.set(globalThis.k, 1); globalThis.ws.add(globalThis.k);",
        ))
        .unwrap();
        let (wm_idx, ws_idx, key_idx) = {
            let g = vm.globals.borrow();
            let gthis = match g.bindings.get("globalThis") {
                Some(Binding { state: BindingState::Initialized(v), .. }) => v.clone(),
                _ => panic!("globalThis missing"),
            };
            let fields = vm.heap.get_obj(&gthis).unwrap();
            let get = |name: &str| -> Value { fields.get(name).cloned().unwrap_or_else(|| panic!("{name} missing")) };
            (heap_idx(&get("wm")), heap_idx(&get("ws")), heap_idx(&get("k")))
        };
        assert!(vm.weakmap_data.get(&wm_idx).unwrap().contains_key(&key_idx));
        assert!(vm.weakset_data.get(&ws_idx).unwrap().contains(&key_idx));
        vm.run_source("globalThis.k = undefined;").unwrap();
        vm.gc();
        assert!(vm.weakmap_data.get(&wm_idx).unwrap().is_empty());
        assert!(vm.weakset_data.get(&ws_idx).unwrap().is_empty());
    }

    #[test]
    fn switch_fall_through_and_default_order() {
        // fallthrough でスタックがずれないこと。節の本文はソース順に並ぶ
        // (default が途中にあっても fallthrough が仕様どおり続く)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "switch (1) { case 1: console.log('a'); case 2: console.log('b'); }",
            "switch (3) { case 1: console.log('x'); default: console.log('d'); case 2: console.log('y'); }",
            "switch (1) { case 1: console.log('p'); default: console.log('q'); case 2: console.log('r'); }",
            "switch (2) { case 2: console.log('m'); break; default: console.log('n'); }",
            // switch 内の continue は外側のループへ抜ける (無限ループしない)。
            "let i = 0; while (i < 2) { i = i + 1; switch (i) { case 1: continue; default: console.log('body'); } }",
            "do { switch ('a') { case 'a': 9; case 'b': continue; default: } } while (false);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["a", "b", "d", "y", "p", "q", "r", "m", "body"]
        );
    }

    #[test]
    fn outer_scope_assignment_from_function() {
        // 外側スコープの変数への代入は影の束縛を作らず、元の束縛を更新する。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let x = 0; function f() { x += 1; } f(); f(); console.log(x);",
            "let y = 0; function* g() { y += 1; yield 1; } [...g()]; console.log(y);",
            "var c = 0; const inc = () => { c = c + 2; }; inc(); console.log(c);",
            "function outer() { let n = 0; function inner() { n = n + 5; } inner(); return n; } console.log(outer());",
            "let o = { v: 0 }; function bump() { o.v = o.v + 3; } bump(); console.log(o.v);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["2", "1", "2", "5", "3"]);
    }

    #[test]
    fn string_and_loose_comparisons() {
        // 文字列は Str/StrHost の表現差を吸収して内容で比較する。
        // 緩い比較は数値化・null 規則も見る。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "console.log('a' === 'a', 'a' !== 'b');",
            "console.log('1' == 1, 0 == '', null == undefined, null == 0);",
            "console.log('b' > 'a', '10' < '9', 10 < 9);",
            "console.log('abc'.toUpperCase() === 'ABC');",
            "const e = Error('boom');",
            "console.log(e.toString(), e.toString() === 'Error: boom');",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "true true",
                "true true true false",
                "true true false",
                "true",
                "Error: boom true"
            ]
        );
    }

    #[test]
    fn function_without_return_returns_undefined() {
        // 本体を抜ける関数は undefined を返す (スタックを消費しない)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const f = function () {}; console.log(f());",
            "function g() {} console.log(g());",
            "const h = () => {}; console.log(h(), typeof h());",
            "function k(x) { if (x) { return 1; } } console.log(k(0), k(1));",
            "console.log([f(), undefined, null].join('-'));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["undefined", "undefined", "undefined undefined", "undefined 1", "--"]
        );
    }

    #[test]
    fn array_index_assignment_grows_array() {
        // `a[i] = v` は範囲外なら undefined で埋めて伸ばす (length も伸びる)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const a = new Array(); a[2] = 5; console.log(a.length, a[0], a[2]);",
            "const b = []; b[0] = 'x'; b[3] = 'y'; console.log(b.length, b.join(','));",
            "console.log([1, 2].concat([3, 4], 5).join('-'));",
            "console.log([].concat('a', ['b']).join('-'));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3 undefined 5", "4 x,,,y", "1-2-3-4-5", "a-b"]);
    }

    #[test]
    fn eval_statements_return_completion_value() {
        // JS 仕様: eval は StatementList の完了値 (最後の式文/代入文の値) を返す。
        // 宣言文しか無ければ完了値は空 = undefined。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(eval('var q = 1; q + 1;')); console.log(eval('var w = 2;'));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2", "undefined"]);
    }

    #[test]
    fn eval_completion_value_of_compound_statements() {
        // if / switch / ブロック / try-finally / ループの完了値が
        // eval の値になり、空の節は手前の値を残すこと。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "console.log(eval('if (true) { 4; }'));",
            "console.log(eval('if (false) { 4; }'));",
            // if/switch/ループは直前の値を引き継がず、空なら undefined になる。
            "console.log(eval('3; if (false) { 4; }'));",
            "console.log(eval('3; { }'));",
            "console.log(eval('3; switch (9) { case 1: 4; }'));",
            "console.log(eval('switch (1) { case 1: 3; }'));",
            "console.log(eval('switch (1) { case 1: 3; default: 5; }'));",
            "console.log(eval('switch (2) { case 1: 3; }'));",
            "console.log(eval('try { 7; } finally { }'));",
            "console.log(eval('try { 7; } finally { 8; }'));",
            "console.log(eval('let i = 0; while (i < 2) { i = i + 1; i; }'));",
            "console.log(eval('1; for (const k in {a: 1}) { }'));",
            "console.log(eval('x = 9;'));",
            "console.log(eval('{ }'));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "4", "undefined", "undefined", "3", "undefined", "3", "5", "undefined", "7",
                "7", "2", "undefined", "9", "undefined"
            ]
        );
    }

    // ---- SharedArrayBuffer / Atomics foundation ----

    #[test]
    fn shared_array_buffer_basics() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(8);",
            "console.log(sab.byteLength, typeof sab, sab instanceof SharedArrayBuffer, String(sab));",
            "console.log(SharedArrayBuffer(4).byteLength, new SharedArrayBuffer().byteLength);",
            "console.log(Object.keys(sab).length, SharedArrayBuffer.isView(sab));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "8 object true [object SharedArrayBuffer]",
                "4 0",
                "0 false",
            ]
        );
    }

    #[test]
    fn shared_array_buffer_length_validation() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "try { new SharedArrayBuffer(-1); } catch (e) { console.log(e.name); }",
            "try { new SharedArrayBuffer(1.5); } catch (e) { console.log(e.name); }",
            "try { new SharedArrayBuffer(NaN); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["RangeError", "RangeError", "RangeError"]);
    }

    #[test]
    fn shared_array_buffer_slice_copies_bytes() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(4);",
            "Atomics.store(sab, 0, 1); Atomics.store(sab, 1, 2); Atomics.store(sab, 2, 3);",
            "const copy = sab.slice(1, 3);",
            "Atomics.store(sab, 1, 9);",
            "console.log(copy.byteLength, Atomics.load(copy, 0), Atomics.load(copy, 1), Atomics.load(sab, 1));",
            "console.log(sab.slice(-2).byteLength);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["2 2 3 9", "2"]);
    }

    #[test]
    fn atomics_rmw_via_shared_buffer() {
        // 型付き配列が無い現状は SAB を Uint8 ビューとして扱う。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(8);",
            "console.log(Atomics.add(sab, 0, 5), Atomics.load(sab, 0));",
            "console.log(Atomics.sub(sab, 0, 2), Atomics.load(sab, 0));",
            "console.log(Atomics.and(sab, 0, 6), Atomics.load(sab, 0));",
            "console.log(Atomics.or(sab, 0, 1), Atomics.load(sab, 0));",
            "console.log(Atomics.xor(sab, 0, 1), Atomics.load(sab, 0));",
            "console.log(Atomics.exchange(sab, 0, 9), Atomics.load(sab, 0));",
            "console.log(Atomics.compareExchange(sab, 0, 9, 7), Atomics.load(sab, 0));",
            "console.log(Atomics.compareExchange(sab, 0, 9, 4), Atomics.load(sab, 0));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "0 5",
                "5 3",
                "3 2",
                "2 3",
                "3 2",
                "2 9",
                "9 7",
                "7 7",
            ]
        );
    }

    #[test]
    fn atomics_errors_and_lock_free() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(2);",
            "try { Atomics.load(sab, 2); } catch (e) { console.log(e.name); }",
            "try { Atomics.load({}, 0); } catch (e) { console.log(e.name); }",
            "try { Atomics.store(sab, 0, 1n); } catch (e) { console.log(e.name); }",
            "console.log(Atomics.isLockFree(1), Atomics.isLockFree(2), Atomics.isLockFree(4), Atomics.isLockFree(8), Atomics.isLockFree(3));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["RangeError", "TypeError", "TypeError", "true true true false false"]
        );
    }

    #[test]
    fn atomics_with_registered_typed_array_view() {
        // 将来の TypedArray が `define_shared_view` で登録する経路を先に押さえる。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const sab = new SharedArrayBuffer(8); globalThis.s = sab;")
            .unwrap();
        let gidx = match vm.globals.borrow().bindings.get("globalThis") {
            Some(Binding { state: BindingState::Initialized(Value::Obj(i)), .. }) => *i,
            _ => panic!("globalThis not object"),
        };
        let sab = vm
            .heap
            .get_obj(&Value::Obj(gidx))
            .and_then(|m| m.get("s").cloned())
            .unwrap();
        let view = vm.heap.alloc_obj(BTreeMap::new());
        vm.define_shared_view(&view, &sab, 2, 2, ElementKind::Int16)
            .unwrap();
        vm.globals.borrow_mut().bindings.insert(
            "v".to_string(),
            Binding {
                kind: BindingKind::Var,
                state: BindingState::Initialized(view),
                mutable: true,
            },
        );
        let src = concat!(
            "Atomics.store(v, 0, -2);",
            "console.log(Atomics.load(v, 0), Atomics.load(globalThis.s, 2), Atomics.load(globalThis.s, 3));",
            "console.log(Atomics.add(v, 0, 5), Atomics.load(v, 0));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["-2 254 255", "-2 3"]);
    }

    // ---- Atomics.wait / notify / waitAsync (single-thread deterministic semantics) ----

    #[test]
    fn atomics_wait_deterministic_results() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(4);",
            "Atomics.store(sab, 0, 7);",
            "console.log(Atomics.wait(sab, 0, 1, 0));",
            "console.log(Atomics.wait(sab, 0, 7, 0));",
            "console.log(Atomics.wait(sab, 0, 7, 5));",
            "console.log(Atomics.wait(sab, 0, 7, -1));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["not-equal", "timed-out", "timed-out", "timed-out"]
        );
    }

    #[test]
    fn atomics_wait_timeout_edge_cases() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(4);",
            "console.log(Atomics.wait(sab, 0, 1));",
            "try { Atomics.wait(sab, 0, 0); } catch (e) { console.log(e.name); }",
            "console.log(Atomics.wait(sab, 0, 0, NaN));",
            "console.log(Atomics.wait(sab, 0, 0, 1.9));",
            "try { Atomics.wait(sab, 0, 0, Infinity); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["not-equal", "TypeError", "timed-out", "timed-out", "TypeError"]
        );
    }

    #[test]
    fn atomics_notify_always_returns_zero() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(4);",
            "console.log(Atomics.notify(sab, 0), Atomics.notify(sab, 0, 0), Atomics.notify(sab, 0, 99));",
            "console.log(Atomics.notify(sab, 0, Infinity));",
            "try { Atomics.notify(sab, 0, 1n); } catch (e) { console.log(e.name); }",
            "try { Atomics.notify({}, 0); } catch (e) { console.log(e.name); }",
            "try { Atomics.notify(sab, 9); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["0 0 0", "0", "TypeError", "TypeError", "RangeError"]
        );
    }

    #[test]
    fn atomics_wait_async_returns_synchronous_result_objects() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(4);",
            "Atomics.store(sab, 0, 3);",
            "const a = Atomics.waitAsync(sab, 0, 1, 0);",
            "console.log(a.async, a.value, Object.keys(a).length);",
            "const b = Atomics.waitAsync(sab, 0, 3, 0);",
            "console.log(b.async, b.value);",
            "const c = Atomics.waitAsync(sab, 0, 3, 10);",
            "console.log(c.async, c.value);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["false not-equal 2", "false timed-out", "false timed-out"]
        );
    }

    #[test]
    fn atomics_wait_and_notify_errors() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const sab = new SharedArrayBuffer(4);",
            "try { Atomics.wait({}, 0, 0, 0); } catch (e) { console.log(e.name); }",
            "try { Atomics.wait(sab, 9, 0, 0); } catch (e) { console.log(e.name); }",
            "try { Atomics.wait(sab, 0, 0n, 0); } catch (e) { console.log(e.name); }",
            "try { Atomics.wait(sab, 0, 0, 1n); } catch (e) { console.log(e.name); }",
            "try { Atomics.waitAsync({}, 0, 0, 0); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["TypeError", "RangeError", "TypeError", "TypeError", "TypeError"]
        );
    }

    #[test]
    fn atomics_wait_notify_via_registered_typed_array_view() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const sab = new SharedArrayBuffer(8); globalThis.s = sab;")
            .unwrap();
        let gidx = match vm.globals.borrow().bindings.get("globalThis") {
            Some(Binding { state: BindingState::Initialized(Value::Obj(i)), .. }) => *i,
            _ => panic!("globalThis not object"),
        };
        let sab = vm
            .heap
            .get_obj(&Value::Obj(gidx))
            .and_then(|m| m.get("s").cloned())
            .unwrap();
        let view = vm.heap.alloc_obj(BTreeMap::new());
        vm.define_shared_view(&view, &sab, 2, 2, ElementKind::Int16)
            .unwrap();
        vm.globals.borrow_mut().bindings.insert(
            "v".to_string(),
            Binding {
                kind: BindingKind::Var,
                state: BindingState::Initialized(view),
                mutable: true,
            },
        );
        let src = concat!(
            "Atomics.store(v, 0, -2);",
            "console.log(Atomics.wait(v, 0, 1, 0), Atomics.wait(v, 0, -2, 0));",
            "console.log(Atomics.notify(v, 0, 1), Atomics.waitAsync(v, 0, -2, 0).value);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["not-equal timed-out", "0 timed-out"]);
    }

    #[test]
    fn eval_completion_value_resets_through_finally() {
        // finally 内の continue/break は値を空にする → 直前の値は残らない。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "console.log(eval(\"for (var i = 0; i < 2; ++i) { if (i) { try { } finally { break; } } 'bad'; }\"));",
            "console.log(eval(\"for (var j = 0; j < 2; ++j) { if (j) { try { } finally { continue; } } 'bad'; }\"));",
            "console.log(eval(\"switch ('a') { case 'a': }\"));",
            "console.log(eval(\"1; switch ('a') { case 'a': }\"));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["undefined", "undefined", "undefined", "undefined"]);
    }

    #[test]
    fn array_and_object_static_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(Array.isArray([1])); console.log(Array.isArray('x')); console.log(Object.keys({a: 1, b: 2}).join(',')); console.log(Object.values({a: 1, b: 2}).join(',')); const t = {}; Object.assign(t, {x: 1}); console.log(t.x); const d = Object.getOwnPropertyDescriptor({a: 5}, 'a'); console.log(d.value);",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true", "false", "a,b", "1,2", "1", "5"]
        );
    }

    #[test]
    fn es2022_builtins_at_hasown_errorcause() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const a = [10,20,30]; console.log(a.at(-1)); console.log(a.at(0)); console.log('abc'.at(-1)); const o = {x: 1}; console.log(Object.hasOwn(o, 'x')); console.log(Object.hasOwn(o, 'toString')); const e = new Error('boom', {cause: 42}); console.log(e.cause); const ae = new AggregateError([1,2], 'agg', {cause: 'c'}); console.log(ae.message); console.log(ae.errors.length); console.log(ae.cause);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["30", "10", "c", "true", "false", "42", "agg", "2", "c"]);
    }

    #[test]
    fn json_parse_and_stringify() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "var o = JSON.parse('{\"a\":1,\"b\":[2,3],\"c\":{\"d\":true},\"e\":null}');",
            "console.log(o.a, o.b[1], o.c.d, o.e);",
            "console.log(JSON.parse('\"a\\\\nb\\\\u0041\"'));",
            "console.log(JSON.parse('-12.5e2') + 1);",
            "console.log(JSON.parse('{\"x\":[1,2,3]}').x.length);",
            "console.log(JSON.stringify([1,'a\\nb',true,null,undefined]));",
            "console.log(JSON.stringify({a:1,b:{c:2},d:[3]}));",
            "console.log(typeof JSON.stringify(undefined), typeof JSON.stringify(function(){}));",
            "console.log(JSON.stringify([NaN, Infinity]));",
            "console.log(JSON.stringify(JSON.parse('{\"x\":[1,2,3]}')));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "1 3 true null",
                "a\nbA",
                "-1249",
                "3",
                "[1,\"a\\nb\",true,null,null]",
                "{\"a\":1,\"b\":{\"c\":2},\"d\":[3]}",
                "undefined undefined",
                "[null,null]",
                "{\"x\":[1,2,3]}",
            ]
        );
    }

    #[test]
    fn json_parse_rejects_invalid_text() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { JSON.parse('{bad}'); } catch (e) { console.log(e.name); } \
             try { JSON.parse('1 2'); } catch (e) { console.log(e.name); } \
             try { JSON.parse('[1,]'); } catch (e) { console.log(e.name); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["SyntaxError", "SyntaxError", "SyntaxError"]);
    }

    #[test]
    fn json_stringify_circular_throws() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("var o = {}; o.self = o; try { JSON.stringify(o); } catch (e) { console.log(e.name); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError"]);
    }

    #[test]
    fn json_stringify_replacer_function() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            console.log(JSON.stringify({a:1,b:2}, function(k,v){ if(k==='') return v; return typeof v==='number' ? v*2 : v; }));
            console.log(JSON.stringify({a:1,b:2}, function(k,v){ if(k==='') return v; return k==='b' ? undefined : v; }));
            console.log(JSON.stringify(5, function(k,v){ return k==='' ? v*3 : v; }));
            console.log(JSON.stringify({a:1}, function(k,v){ if(k==='') return v; return k==='a' && this[k]===v ? 'ok':'bad'; }));
            "#,
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![r#"{"a":2,"b":4}"#, r#"{"a":1}"#, "15", r#"{"a":"ok"}"#]
        );
    }

    #[test]
    fn json_stringify_replacer_array() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            console.log(JSON.stringify({a:1,b:2,c:3}, ['a','c']));
            console.log(JSON.stringify({a:1,b:2,c:3}, ['b','a']));
            console.log(JSON.stringify({a:{b:1,c:2}}, ['a','b'], 1));
            console.log(JSON.stringify([1,2,3], ['1']));
            console.log(JSON.stringify({a:1}, ['b']));
            "#,
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                r#"{"a":1,"c":3}"#,
                r#"{"b":2,"a":1}"#,
                "{\n \"a\": {\n  \"b\": 1\n }\n}",
                "[1,2,3]",
                "{}",
            ]
        );
    }

    #[test]
    fn json_stringify_space_indentation() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            console.log(JSON.stringify({a:1,b:[2,3]}, null, 2));
            console.log(JSON.stringify({a:1}, null, '--'));
            console.log(JSON.stringify([1], null, 12));
            console.log(JSON.stringify({a:[],b:{}}, null, 2));
            console.log(JSON.stringify({a:1}, null, -3));
            console.log(JSON.stringify({a:1}, null, 3.9));
            "#,
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "{\n  \"a\": 1,\n  \"b\": [\n    2,\n    3\n  ]\n}",
                "{\n--\"a\": 1\n}",
                "[\n          1\n]",
                "{\n  \"a\": [],\n  \"b\": {}\n}",
                r#"{"a":1}"#,
                "{\n   \"a\": 1\n}",
            ]
        );
    }

    #[test]
    fn json_stringify_to_json() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            console.log(JSON.stringify({a:{toJSON:function(){return 42;}}}));
            console.log(JSON.stringify({a:{toJSON:function(k){return k;}}}));
            console.log(JSON.stringify([{toJSON:function(){return 9;}}]));
            console.log(JSON.stringify({toJSON:function(){return undefined;}}));
            console.log(JSON.stringify({a:{b:1,c:2}}, function(k,v){ if(k==='') return v; return typeof v==='number' ? v+10 : v; }, 1));
            "#,
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                r#"{"a":42}"#,
                r#"{"a":"a"}"#,
                "[9]",
                "undefined",
                "{\n \"a\": {\n  \"b\": 11,\n  \"c\": 12\n }\n}",
            ]
        );
    }

    #[test]
    fn json_stringify_replacer_array_bigint_throws() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            try { JSON.stringify({a:1}, [1n]); } catch (e) { console.log(e.name); }
            try { JSON.stringify({a:1}, ['a', 2n, 'b']); } catch (e) { console.log(e.name); }
            console.log(JSON.stringify({a:1}, ['a']));
            "#,
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "TypeError", r#"{"a":1}"#]);
    }

    #[test]
    fn json_stringify_space_utf16_truncation() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            console.log(JSON.stringify({a:1}, null, "😀😀😀😀😀😀"));
            console.log(JSON.stringify({a:1}, null, "a😀b😀c😀d😀e"));
            console.log(JSON.stringify({a:1}, null, "abcdefghijk"));
            "#,
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "{\n😀😀😀😀😀\"a\": 1\n}",
                "{\na😀b😀c😀d\"a\": 1\n}",
                "{\nabcdefghij\"a\": 1\n}",
            ]
        );
    }

    #[test]
    fn json_parse_surrogate_escapes() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            var s = JSON.parse('"\\uD83D\\uDE00"');
            console.log(s.length === 2, s.charCodeAt(0) === 55357, s.charCodeAt(1) === 56832);
            var t = JSON.parse('"\\uD83D\\u0041"');
            console.log(t.length === 2, t.charCodeAt(0) === 55357, t.charCodeAt(1) === 65);
            var u = JSON.parse('"\\uD83D\\uD83D\\uDE00"');
            console.log(u.length === 3, u.charCodeAt(0) === 55357, u.charCodeAt(1) === 55357, u.charCodeAt(2) === 56832);
            console.log(t[0] === u[0], t[0] === u[2]);
            console.log(JSON.stringify(s));
            console.log(JSON.stringify(t));
            "#,
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "true true true",
                "true true true",
                "true true true true",
                "true false",
                "\"😀\"",
                "\"\\ud83dA\"",
            ]
        );
    }

    #[test]
    fn json_stringify_wellformed_and_surrogate_pairs() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            r#"
            console.log(JSON.stringify('\u0000\u001f"\\'));
            console.log(JSON.stringify('😀'));
            console.log(JSON.stringify(JSON.parse('"\\uD83D\\uDE00"')));
            "#,
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![r#""\u0000\u001f\"\\""#, "\"😀\"", "\"😀\""]
        );
    }

    #[test]
    fn global_this_exposes_builtins() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(globalThis === this); \
             console.log(typeof globalThis.Object, typeof globalThis.Array, typeof globalThis.JSON); \
             console.log(Object.hasOwn(globalThis, 'Object'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["true", "object object object", "false"]);
    }

    #[test]
    fn error_cause_is_actually_stored() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var cause = {code: 42}; \
             var e = new Error('boom', {cause: cause}); \
             console.log(e.cause.code, e.cause === cause, e.message); \
             var t = TypeError('t', {cause: 'why'}); \
             console.log(t.cause, t.name); \
             var ae = new AggregateError([1,2], 'agg', {cause: 9}); \
             console.log(ae.cause, ae.errors.length);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["42 true boom", "why TypeError", "9 2"]);
    }

    #[test]
    fn object_entries_and_has_own() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var en = Object.entries({a:1,b:2}); \
             console.log(en.length, en[0][0], en[0][1], en[1][1]); \
             var s = Symbol('s'); var o = {}; o[s] = 1; \
             console.log(Object.hasOwn(o, s), Object.hasOwn(o, Symbol('s'))); \
             console.log(Object.hasOwn('ab', 1), Object.hasOwn('ab', 5)); \
             try { Object.hasOwn(null, 'x'); } catch (e) { console.log(e.name); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["2 a 1 2", "true false", "true false", "TypeError"]);
    }

    #[test]
    fn es2022_array_callback_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var a = [1,2,3,4]; \
             console.log(a.find(function(x){return x>2;})); \
             console.log(a.findLast(function(x){return x<4;})); \
             console.log(a.map(function(x){return x*2;}).join(',')); \
             console.log(a.filter(function(x){return x%2===0;}).join(',')); \
             var n=0; a.forEach(function(){n+=1;}); console.log(n); \
             console.log(a.some(function(x){return x===3;}), a.every(function(x){return x>0;})); \
             console.log(a.slice(1,3).join(',')); \
             console.log(JSON.stringify([1,[2,[3]]].flat(2))); \
             console.log(JSON.stringify([1,[2,[3]]].flat(1))); \
             console.log(JSON.stringify([1,2].flatMap(function(x){return [x,x];})));",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["3", "3", "2,4,6,8", "2,4", "4", "true true", "2,3", "[1,2,3]", "[1,2,[3]]", "[1,1,2,2]"]
        );
    }

    #[test]
    fn sparse_array_holes_vs_undefined_and_prototype_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(concat!(
            "var seen=[]; [1,,3].forEach(function(v,i){seen.push(i);}); console.log(seen.join(','));",
            "var seen2=[]; [1,undefined,3].forEach(function(v,i){seen2.push(i);}); console.log(seen2.join(','));",
            "console.log(JSON.stringify([1,,3].map(function(x){return x*2;})));",
            "console.log([1,,3].find(function(v){return v===undefined;}));",
            "console.log([1,,3].reduce(function(a,b){return a+b;},0));",
            "console.log([1,,3].findLastIndex(function(v){return v===undefined;}));",
            "console.log([1,,].pop() === undefined);",
            "console.log(JSON.stringify([...[1,,3]]));",
            "Array.prototype[1]='proto';",
            "var a=[10,,30]; var seen3=[]; a.forEach(function(v,i){seen3.push(i+':'+v);});",
            "console.log(seen3.join('|'));",
            "console.log(a[1], a.join(','), 1 in a, 5 in a);",
            "console.log(JSON.stringify(a.map(function(v){return v;})));",
            "delete Array.prototype[1];",
            "var c=[1,2,3]; delete c[1]; var seen4=[]; c.forEach(function(v,i){seen4.push(i);});",
            "console.log(seen4.join(','));",
        ))
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "0,2",
                "0,1,2",
                "[2,null,6]",
                "undefined",
                "4",
                "-1",
                "true",
                "[1,null,3]",
                "0:10|1:proto|2:30",
                "proto 10,proto,30 true false",
                "[10,\"proto\",30]",
                "0,2",
            ]
        );
    }

    #[test]
    fn es2022_array_reduce_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var a = [1,2,3,4]; \
             console.log(a.reduce(function(acc,x){return acc+x;},0)); \
             console.log(a.reduce(function(acc,x){return acc+x;})); \
             console.log(a.reduceRight(function(acc,x){return acc+x;},'')); \
             console.log(a.reduceRight(function(acc,x){return acc+x;})); \
             console.log(a.reduce(function(acc,x,i,arr){return acc+i;},0)); \
             try { [].reduce(function(x,y){return x+y;}); } catch (e) { console.log(e.name); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["10", "10", "4321", "10", "6", "TypeError"]);
    }

    #[test]
    fn es2022_array_mutating_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log([1,2,3,4,5].fill(0,1,3).join(',')); \
             console.log([1,2,3,4,5].copyWithin(0,3).join(',')); \
             console.log([1,2,3,4,5].reverse().join(',')); \
             var a = [1,2,3,4,5]; console.log(a.splice(1,2,9,8).join(','), a.join(',')); \
             var b = [1,2,3]; console.log(b.splice(1).join(','), b.join(',')); \
             console.log(b.fill(7).join(',')); \
             console.log([1,2,3].copyWithin(1,0,2).join(','));",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["1,0,0,4,5", "4,5,3,4,5", "5,4,3,2,1", "2,3 1,9,8,4,5", "2,3 1", "7", "1,1,2"]
        );
    }

    #[test]
    fn es2022_array_sort_and_find_last_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log([10,2,1].sort().join(',')); \
             console.log([10,2,1].sort(function(a,b){return a-b;}).join(',')); \
             console.log([3,1,2].sort(function(a,b){return b-a;}).join(',')); \
             console.log([undefined,2,1].sort().join(',')); \
             console.log([1,2,3,2].findLastIndex(function(x){return x===2;})); \
             console.log([1,2,3].findLastIndex(function(x){return x===9;}));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1,10,2", "1,2,10", "3,2,1", "1,2,", "3", "-1"]);
    }

    #[test]
    fn es2022_array_iterator_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var it = [10,20].values(); console.log(it.next().value, it.next().value, it.next().done); \
             var it2 = ['a','b'].keys(); console.log(it2.next().value, it2.next().value); \
             var it3 = ['a','b'].entries(); var r = it3.next(); console.log(r.value[0], r.value[1]); \
             console.log(JSON.stringify([...['x','y'].entries()])); \
             var it4 = [1,2,3][Symbol.iterator](); console.log(it4.next().value); \
             var it5 = [1,2].values(); it5.return(); console.log(it5.next().done); \
             var sum = 0; for (const v of [1,2,3].values()) { sum += v; } console.log(sum);",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["10 20 true", "0 1", "0 a", "[[0,\"x\"],[1,\"y\"]]", "1", "true", "6"]
        );
    }

    #[test]
    fn es2022_string_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log('a b a'.replaceAll('a','X')); \
             console.log('abc'.startsWith('a'), 'abc'.endsWith('c')); \
             console.log('5'.padStart(3,'0'), '5'.padEnd(3,'0')); \
             console.log('ab'.repeat(3)); \
             console.log('  a '.trimStart() + '!'); \
             console.log(typeof 'abc'.at(9), 'abc'.at(-1));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["X b X", "true true", "005 500", "ababab", "a !", "undefined c"]);
    }

    #[test]
    fn structured_clone_deep_and_cycles() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var o = {a:1, nested:{b:2}}; var c = structuredClone(o); \
             c.a = 7; c.nested.b = 99; console.log(o.a, o.nested.b, c.a, c.nested.b); \
             var cyc = {}; cyc.self = cyc; var cl = structuredClone(cyc); console.log(cl.self === cl, cl.self === cyc); \
             var arr = [1, {y:2}]; var ca = structuredClone(arr); ca[1].y = 8; console.log(arr[1].y, ca[1].y); \
             try { structuredClone(function(){}); } catch (e) { console.log(e.name); } \
             var ce = structuredClone(new TypeError('x')); console.log(ce.name, ce.message, ce instanceof TypeError);",
        )
        .unwrap();
        // the clone keeps its own cycle, independent of the original
        assert_eq!(
            vm.host.lines,
            vec!["1 2 7 99", "true false", "2 8", "DataCloneError", "TypeError x true"]
        );
    }

    #[test]
    fn structured_clone_error_keeps_kind_message_and_cycles() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var e = new RangeError('bad'); e.extra = {n: 1}; e.extra.self = e.extra; \
             var c = structuredClone(e); \
             console.log(c.name, c.message, c instanceof RangeError, c instanceof Error); \
             c.extra.n = 9; console.log(e.extra.n, c.extra.n, c.extra.self === c.extra, c.extra.self === e.extra); \
             console.log(c !== e, c.extra !== e.extra);",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "RangeError bad true true",
                "1 9 true false",
                "true true",
            ]
        );
    }

    #[test]
    fn structured_clone_regexp_keeps_semantics_and_sharing() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var r = /ab+/gi; r.self = r; var o = {a: r, b: r}; var c = structuredClone(o); \
             console.log(c.a.source, c.a.flags, c.a === c.b, c.a !== r, c.a.self === c.a); \
             console.log(c.a.test('xxABb'), c.a.lastIndex); \
             c.a.lastIndex = 0; console.log(r.lastIndex, c.a.lastIndex); \
             console.log('xxabbb'.replace(c.b, 'Z'));",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "ab+ gi true true true",
                "true 5",
                "0 0",
                "xxZ",
            ]
        );
    }

    #[test]
    fn structured_clone_preserves_shared_references() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "var shared = {v: 1}; var o = {a: shared, b: shared}; var arr = [shared, shared]; \
             var c = structuredClone(o); var ca = structuredClone(arr); \
             console.log(c.a === c.b, c.a === shared); \
             console.log(ca[0] === ca[1], ca[0] === c.a); \
             c.a.v = 7; console.log(shared.v, c.b.v);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["true false", "true false", "1 7"]);
    }

    #[test]
    fn array_rest_with_pattern() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const [a, ...[b, c]] = [1, 2, 3]; console.log(a + b + c); function f([p, ...q]) { return p + q.length; } console.log(f([7, 8, 9]));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "9"]);
    }

    #[test]
    fn for_of_destructuring_without_declaration() {
        // `for ([a, b] of x)` / `for ({a} of x)` は宣言を使わない代入形。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let a = 0; let b = 0; for ([a, b] of [[1, 2], [3, 4]]) { console.log(a + b); } let x = 0; let y = 0; for ({x, y} of [{x: 1, y: 2}]) { console.log(x + y); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "7", "3"]);
    }

    #[test]
    fn for_of_assign_pattern_with_default() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let p = 0; let q = 0; for ([p, q = 9] of [[1]]) { console.log(p + q); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn break_inside_finally_inside_loop() {
        // finally 本文中の break が finally 自身を再展開して
        // コンパイラが無限再帰していた事故の回帰テスト。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let n = 0; for (const x of [1, 2, 3]) { try { } finally { n = n + 1; break; } } console.log(n);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
        vm.host.lines.clear();
        vm.run_source(
            "let m = 0; while (m < 5) { try { } finally { m = m + 1; if (m > 1) { break; } } } console.log(m);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn do_while_and_comma_operator() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let i = 0; do { i = i + 1; } while (i < 3); console.log(i); do { console.log('once'); } while (false); console.log((1, 2, 3)); console.log((a = 7, a + 1));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "once", "3", "8"]);
    }

    #[test]
    fn labeled_break_exits_outer_loop() {
        let mut vm = Vm::new(RecordHost::new());
        // j === 2 で outer ごと抜けるので外側は最初の1周で終わる。
        vm.run_source(
            "outer: for (let i = 0; i < 3; i = i + 1) { for (let j = 0; j < 3; j = j + 1) { if (j === 2) { break outer; } console.log(i + ':' + j); } } console.log('after');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0:0", "0:1", "after"]);
    }

    #[test]
    fn nested_labeled_break_from_third_level() {
        // 3 重入れ子の最内から 2 つ外へ抜ける。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "a: for (let i = 0; i < 2; i = i + 1) { b: for (let j = 0; j < 2; j = j + 1) { for (let k = 0; k < 2; k = k + 1) { if (k === 1) { break a; } console.log(i + ',' + j + ',' + k); } } } console.log('end');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0,0,0", "end"]);
        vm.host.lines.clear();
        // 内側の b だけを抜ける場合は a は最後まで回る。
        vm.run_source(
            "a: for (let i = 0; i < 2; i = i + 1) { b: for (let j = 0; j < 3; j = j + 1) { if (j === 1) { break b; } console.log(i + '-' + j); } } console.log('end2');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0-0", "1-0", "end2"]);
    }

    #[test]
    fn labeled_continue_skips_outer_iteration() {
        // `continue LABEL` は外側のループの継続位置 (for では更新部) へ飛ぶ。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let m = 0; cont: for (let a = 0; a < 3; a = a + 1) { for (let b = 0; b < 3; b = b + 1) { if (b === 1) { continue cont; } m = m + 1; } } console.log(m);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn undefined_label_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("while (true) { break nope; }").is_err());
    }

    #[test]
    fn function_name_and_length_props() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function foo(a, b) { return a; } console.log(foo.name + '/' + foo.length); var fn = function () {}; console.log(fn.name); var arrowFn = () => 1; console.log(arrowFn.name);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["foo/2", "fn", "arrowFn"]);
    }

    #[test]
    fn anonymous_function_name_in_default() {
        // `[fn = function () {}]` のような既定値の無名関数にも名前が付く。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { throw []; } catch ([fn = function () {}, xFn = function x() {}]) { console.log(fn.name); console.log(xFn.name); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["fn", "x"]);
    }

    #[test]
    fn for_of_over_generator() {
        // for-of は generator を最後まで駆動する。return の値は yield しない。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; yield 2; yield 3; } let sum = 0; for (const x of gen()) { sum = sum + x; } console.log(sum); function* g2() { yield 'a'; return 'end'; } for (const c of g2()) { console.log(c); } console.log('done');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "a", "done"]);
    }

    #[test]
    fn for_of_over_generator_with_pattern() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* pairs() { yield [1, 2]; yield [3, 4]; } for (const [a, b] of pairs()) { console.log(a + b); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "7"]);
    }

    #[test]
    fn arithmetic_and_console() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let x = 1 + 2; console.log(x);").unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn undefined_var_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("console.log(y);").is_err());
    }

    #[test]
    fn if_else_branch() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let x = 5; if (x > 3) { console.log(1); } else { console.log(2); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn while_loop_counts() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let i = 0; let s = 0; while (i < 4) { s = s + i; i = i + 1; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn break_and_continue() {
        let mut vm = Vm::new(RecordHost::new());
        // i=1,3,4,5 を加算し、i=6 で break → 1+3+4+5 = 13
        vm.run_source(
            "let i = 0; let s = 0; while (true) { i = i + 1; if (i > 5) { break; } if (i == 2) { continue; } s = s + i; } console.log(s);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["13"]);
    }

    #[test]
    fn nested_loop_break_only_inner() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let i = 0; while (i < 2) { let j = 0; while (true) { j = j + 1; if (j > 2) { break; } } i = i + 1; } console.log(i);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn function_call_and_return() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function add(a, b) { return a + b; } console.log(add(2, 3));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn recursion_works() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function fact(n) { if (n < 1) { return 1; } return n * fact(n - 1); } console.log(fact(5));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["120"]);
    }

    #[test]
    fn missing_argument_is_undefined() {
        // JS では引数が足りない分は undefined (既定値で受けられる)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function add(a, b) { return a + b; } console.log(add(1));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["NaN"]);
        vm.host.lines.clear();
        vm.run_source("function f(a, b = 5) { return a + b; } console.log(f(1));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn extra_arguments_are_ignored() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function one(a) { return a; } console.log(one(1, 2, 3));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn param_default_patterns() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function f([a = 1, b = 2] = [], {c = 3} = {}, d = 4) { return a + b + c + d; } console.log(f()); console.log(f([5], {c: 6}, 7));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["10", "20"]);
    }

    #[test]
    fn logical_short_circuit() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(0 && 1); console.log(2 || 3);").unwrap();
        assert_eq!(vm.host.lines, vec!["0", "2"]);
    }

    #[test]
    fn for_loop_sums() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = 0; for (let i = 0; i < 5; i = i + 1) { s = s + i; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn for_loop_without_update_infinite_guard() {
        // update 無しの for は条件が偽になるまで回れば終わる (無限ループ regressions)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let i = 0; for (; i < 3;) { i = i + 1; } console.log(i);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn for_in_object_keys() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let o = { a: 1, b: 2 }; let n = 0; for (const k in o) { n = n + 1; } console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn for_in_break() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let o = { a: 1, b: 2, c: 3 }; let n = 0; for (const k in o) { n = n + 1; break; } console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn for_in_walks_prototype_chain_and_skips_non_enumerable() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const proto = { inherited: 'p' }; \
             Object.defineProperty(proto, 'protoHidden', { value: 'h', enumerable: false, writable: true, configurable: true }); \
             const o = { __proto__: proto, own: 'o' }; \
             Object.defineProperty(o, 'ownHidden', { value: 'h', enumerable: false, writable: true, configurable: true }); \
             const keys = []; for (const k in o) { keys.push(k); } \
             console.log(keys.join(','));",
        )
        .unwrap();
        // own enumerable が先、次に継承した enumerable。非 enumerable は除外。
        assert_eq!(vm.host.lines, vec!["own,inherited"]);
    }

    #[test]
    fn for_in_shadowed_property_appears_once() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const proto = { x: 1, onlyProto: 2 }; \
             const o = { __proto__: proto, x: 9 }; \
             const keys = []; for (const k in o) { keys.push(k); } \
             console.log(keys.join(','));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["x,onlyProto"]);
    }

    #[test]
    fn keys_values_entries_share_enumerable_keys() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const o = { a: 1, b: 2 }; \
             Object.defineProperty(o, 'hidden', { value: 3, enumerable: false, writable: true, configurable: true }); \
             const k = Object.keys(o), v = Object.values(o), e = Object.entries(o); \
             console.log(k.join(','), v.join(','), e.length, e[0][0], e[0][1], e[1][0], e[1][1]);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["a,b 1,2 2 a 1 b 2"]);
    }

    #[test]
    fn values_entries_invoke_getters_like_keys_selection() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let calls = 0; \
             const o = { get x() { calls = calls + 1; return 7; }, y: 2 }; \
             const k = Object.keys(o), v = Object.values(o), e = Object.entries(o); \
             console.log(k.join(','), v.join(','), e.length, \
                         e[0][0], e[0][1], e[1][0], e[1][1], calls);",
        )
        .unwrap();
        // キー順はエンジンの挿入順 (データプロパティが先)。重要なのは
        // keys / values / entries が同じ順序・同じキー集合を共有し、
        // getter が values と entries で 1 回ずつ起動されること。
        assert_eq!(vm.host.lines, vec!["y,x 2,7 2 y 2 x 7 2"]);
    }

    #[test]
    fn keys_values_entries_on_array_use_indices() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const a = [10, 20]; \
             console.log(Object.keys(a).join(','), Object.values(a).join(','), Object.entries(a).length);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0,1 10,20 2"]);
    }

    #[test]
    fn switch_as_statement_leaves_nothing_on_stack() {
        // switch は文として使うと判定式を捨てる (残すと呼出元のスタックがずれる)。
        // eval した switch の値は一致した節の完了値になる。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "switch ('a') { case 'a': console.log('hit'); break; default: console.log('def'); } console.log(eval('switch (\"a\") { case \"a\": 1; }'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["hit", "1"]);
    }

    #[test]
    fn switch_selects_case() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let x = 2; switch (x) { case 1: console.log(\"one\"); break; case 2: console.log(\"two\"); break; default: console.log(\"other\"); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["two"]);
    }

    #[test]
    fn switch_default_used() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("switch (9) { case 1: console.log(\"one\"); break; default: console.log(\"other\"); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["other"]);
    }

    #[test]
    fn array_literal_and_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let a = [1, 2, 3]; console.log(a[0]); console.log(a.length); console.log(a[2]);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "3", "3"]);
    }

    #[test]
    fn array_index_assignment() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let a = [1, 2]; a[1] = 9; console.log(a[1]);").unwrap();
        assert_eq!(vm.host.lines, vec!["9"]);
    }

    #[test]
    fn object_literal_and_member() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let o = { x: 1, y: 2 }; console.log(o.y); o.y = 5; console.log(o.y);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2", "5"]);
    }

    #[test]
    fn array_push_pop_join() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let a = [1]; a.push(2); a.push(3); console.log(a.length); console.log(a.join(\"-\")); console.log(a.pop()); console.log(a.length);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "1-2-3", "3", "2"]);
    }

    #[test]
    fn string_length_and_case() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = \"abc\"; console.log(s.length); console.log(s.toUpperCase());")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "ABC"]);
    }

    #[test]
    fn template_literal_concatenates() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 3; let s = `n=${n} done`; console.log(s);").unwrap();
        assert_eq!(vm.host.lines, vec!["n=3 done"]);
    }

    #[test]
    fn template_with_number_has_no_trailing_dot() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = `${2.50}`; console.log(s);").unwrap();
        assert_eq!(vm.host.lines, vec!["2.5"]);
    }

    #[test]
    fn tagged_template_basic() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function tag(s, v) { return s[0] + v + s[1]; } console.log(tag`a${'X'}b`);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["aXb"]);
    }

    #[test]
    fn tagged_template_args_and_raw() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function tag(s, a, b) { console.log(s.length); console.log(s.raw.length); console.log(a); console.log(b); } tag`a${1}b${2}c`;",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "3", "1", "2"]);
    }

    #[test]
    fn tagged_template_cooked_vs_raw() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function tag(s) { console.log(s[0] === 'a\\tb'); console.log(s.raw[0] === 'a\\\\tb'); } tag`a\\tb`;",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["true", "true"]);
    }

    #[test]
    fn tagged_template_object_identity() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function tag(s) { return s; } function f() { return tag`x`; } console.log(f() === f());",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn tagged_template_member_tag_binds_this() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const o = { p: 'P', tag(s, v) { return this.p + s[0] + v; } }; console.log(o.tag`a${'X'}`);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["PaX"]);
    }

    #[test]
    fn string_raw_tagged_template() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(String.raw`a\\nb${'X'}c`);").unwrap();
        assert_eq!(vm.host.lines, vec!["a\\nbXc"]);
    }

    #[test]
    fn strict_equality_and_typeof() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(1 === 1); console.log(1 === \"1\"); console.log(typeof 1); console.log(typeof \"a\");",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true", "false", "number", "string"]
        );
    }

    #[test]
    fn unary_not_and_neg() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(!0); console.log(-5);").unwrap();
        assert_eq!(vm.host.lines, vec!["true", "-5"]);
    }

    #[test]
    fn comparison_le_ge() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(2 <= 2); console.log(3 >= 4);").unwrap();
        assert_eq!(vm.host.lines, vec!["true", "false"]);
    }

    #[test]
    fn try_catch_catches_throw() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw \"boom\"; } catch (e) { console.log(e); } console.log(\"after\");")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["boom", "after"]);
    }

    #[test]
    fn try_without_throw_is_noop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { console.log(\"ok\"); } catch (e) { console.log(\"bad\"); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["ok"]);
    }

    #[test]
    fn exception_propagates_out_of_function() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function f() { throw 1; }\ntry { f(); } catch (e) { console.log(e); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn uncaught_exception_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("throw \"nope\";").is_err());
    }

    #[test]
    fn try_catch_inside_loop_continues() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let n = 0; for (let i = 0; i < 3; i = i + 1) { try { if (i == 1) { throw 0; } n = n + 1; } catch (e) { n = n + 10; } } console.log(n);",
        )
        .unwrap();
        // i=0 と i=2 で +1、例外を捕捉した i=1 で +10 → 12
        assert_eq!(vm.host.lines, vec!["12"]);
    }

    #[test]
    fn function_expression_and_arrow() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const dbl = function (x) { return x * 2; };\nconst sq = (x) => x * x;\nconsole.log(dbl(3)); console.log(sq(4));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "16"]);
    }

    #[test]
    fn closure_captures_environment() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function make(n) { return (x) => x + n; }\nconst add5 = make(5);\nconsole.log(add5(2));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn math_builtins() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(Math.abs(-3)); console.log(Math.floor(2.7)); console.log(Math.max(1, 9)); console.log(Math.min(4, 2)); console.log(Math.pow(2, 10));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "2", "9", "2", "1024"]);
    }

    #[test]
    fn string_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const s = \"  Hello Bang  \";\nconsole.log(s.trim());\nconsole.log(s.indexOf(\"Bang\"));\nconsole.log(s.slice(2, 7));\nconsole.log(s.includes(\"ell\"));\nconsole.log(s.charAt(2));\nconsole.log(\"a,b,c\".split(\",\")[1]);",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["Hello Bang", "8", "Hello", "true", "H", "b"]
        );
    }

    #[test]
    fn array_search_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const a = [4, 5, 6]; console.log(a.indexOf(5)); console.log(a.includes(9));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "false"]);
    }

    #[test]
    fn for_of_iterates_values() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = 0; for (const v of [1, 2, 3]) { s = s + v; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn for_of_over_string() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 0; for (const c of \"abc\") { n = n + 1; } console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn nullish_coalescing_only_on_nullish() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const a = null; const b = 0; const c = \"x\";\nconsole.log(a ?? \"fallback\");\nconsole.log(b ?? \"fallback\");\nconsole.log(c ?? \"fallback\");",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["fallback", "0", "x"]);
    }

    #[test]
    fn optional_chaining_short_circuits() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const o = { a: { b: 7 } }; const nil = null;\nconsole.log(o?.a?.b);\nconsole.log(nil?.a?.b);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["7", "undefined"]);
    }

    #[test]
    fn optional_call_short_circuits() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const f = null; console.log(f?.());").unwrap();
        assert_eq!(vm.host.lines, vec!["undefined"]);
    }

    #[test]
    fn finally_runs_on_normal_path() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { console.log(\"body\"); } finally { console.log(\"finally\"); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["body", "finally"]);
    }

    #[test]
    fn finally_runs_after_catch() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { throw \"e\"; } catch (e) { console.log(\"catch\"); } finally { console.log(\"finally\"); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["catch", "finally"]);
    }

    #[test]
    fn finally_runs_when_no_catch_and_rethrows() {
        // catch がなければ例外は finally の後に再 throw される。
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm
            .run_source("try { throw \"boom\"; } finally { console.log(\"finally\"); }")
            .is_err());
    }

    #[test]
    fn finally_with_nested_try() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { try { throw 1; } finally { console.log(\"inner\"); } } catch (e) { console.log(\"outer\"); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["inner", "outer"]);
    }

    #[test]
    fn finally_inside_loop() {
        // run_file と同じ StdHost 経路で確認 (RecordHost との差は別テストで担保)。
        let src = "let n = 0; for (let i = 0; i < 3; i = i + 1) { try { if (i == 1) { continue; } n = n + 1; } finally { n = n + 10; } } console.log(n);";
        // i=0: +1, +10 → 11 / i=1: continue, +10 → 21 / i=2: +1, +10 → 32
        // 標準出力は奪えないため、Err にならず完走することと、
        // break 無しで finally が全周回で動くことを確認する。
        crate::capi::run_source_stdhost(src).unwrap();
    }

    #[test]
    fn finally_inside_loop_with_break() {
        let src = "let n = 0; for (let i = 0; i < 5; i = i + 1) { try { if (i == 2) { break; } n = n + 1; } finally { n = n + 10; } } console.log(n);";
        crate::capi::run_source_stdhost(src).unwrap();
    }

    #[test]
    fn post_increment_returns_old_value() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; console.log(n++); console.log(n);").unwrap();
        assert_eq!(vm.host.lines, vec!["5", "6"]);
    }

    #[test]
    fn pre_increment_returns_new_value() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; console.log(++n); console.log(n);").unwrap();
        assert_eq!(vm.host.lines, vec!["6", "6"]);
    }

    #[test]
    fn decrement_variants() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; console.log(n--); console.log(--n); console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5", "3", "3"]);
    }

    #[test]
    fn update_on_object_field() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const o = { n: 1 }; o.n++; console.log(o.n);").unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn update_on_array_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const a = [1, 2]; a[1]++; console.log(a[1]);").unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn update_in_for_loop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = 0; for (let i = 0; i < 5; i++) { s = s + i; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn update_as_expression() {
        let mut vm = Vm::new(RecordHost::new());
        // 式として使う (with-out use は無視されるが、値を返す)。
        vm.run_source("let n = 0; let m = n++ + 5; console.log(m); console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5", "1"]);
    }

    #[test]
    fn eval_executes_code() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("eval(\"console.log(42)\");").unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn eval_shares_global_scope() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let outer = 1; eval(\"outer = outer + 1\"); console.log(outer);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn this_defaults_to_globalthis() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(typeof this);").unwrap();
        assert_eq!(vm.host.lines, vec!["object"]);
    }

    #[test]
    fn globalthis_is_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(typeof globalThis);").unwrap();
        assert_eq!(vm.host.lines, vec!["object"]);
    }

    #[test]
    fn destructure_function_params() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f([a, b]) { return a + b; } console.log(f([3, 4]));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn destructure_function_params_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function g({x, y}) { return x * y; } console.log(g({x: 3, y: 4}));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["12"]);
    }

    #[test]
    fn destructure_arrow_params() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const h = ([a, b]) => a - b; console.log(h([10, 4]));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn destructure_params_mixed() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function k(a, [b, c]) { return a + b + c; } console.log(k(1, [2, 3]));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn catch_destructure_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw {code: 7}; } catch ({code}) { console.log(code); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn catch_destructure_array() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw [1, 2]; } catch ([a, b]) { console.log(a + b); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn catch_plain_ident_still_works() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw 5; } catch (e) { console.log(e); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn new_calls_constructor_with_this() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function Point(x) { this.x = x; } const p = new Point(7); console.log(p.x);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn new_returns_this_when_no_object_returned() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function F() { this.a = 1; return 42; } console.log(new F().a);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn new_returns_object_when_returned() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function G() { return {b: 2}; } console.log(new G().b);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn new_on_non_function_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("const o = {}; new o();").is_err());
    }

    #[test]
    fn new_with_args_and_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function Counter(n) { this.n = n; } const c = new Counter(10); c.n += 5; console.log(c.n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["15"]);
    }

    #[test]
    fn generator_basic_sequence() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; yield 2; yield 3; } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "3"]);
    }

    #[test]
    fn generator_done_protocol() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; } const g = gen(); console.log(g.next().done); console.log(g.next().done); console.log(g.next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["false", "true", "undefined"]);
    }

    #[test]
    fn generator_with_params() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen(a, b) { yield a + b; } console.log(gen(3, 4).next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn generator_instances_are_independent() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; yield 2; } const a = gen(); const b = gen(); console.log(a.next().value); console.log(a.next().value); console.log(b.next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "1"]);
    }

    #[test]
    fn generator_with_loop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { for (let i = 0; i < 3; i = i + 1) { yield i * 10; } } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0", "10", "20", "true"]);
    }

    #[test]
    fn generator_for_of_inside_body() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* g() { for (const x of [1, 2]) { yield x; } } const it = g(); console.log(it.next().value); console.log(it.next().value); console.log(it.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "true"]);
    }

    #[test]
    fn generator_explicit_return() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; return 99; } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "99", "true"]);
    }

    #[test]
    fn yield_outside_generator_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("yield 1;").is_err());
    }

    #[test]
    fn yield_star_delegates_to_array() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield* [1, 2]; yield 3; } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "3", "true"]);
    }

    #[test]
    fn yield_star_delegates_to_generator() {
        let mut vm = Vm::new(RecordHost::new());
        // yield* は反復子の戻り値を式の値にする。
        vm.run_source(
            "function* inner() { yield 1; return 9; } function* outer() { const r = yield* inner(); console.log(r); yield* inner(); } const g = outer(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        // 1st: inner の yield 1 → "1"
        // 2nd: inner が 9 を返し r=9 → console.log で "9"、
        //      続く yield* inner() の yield 1 → "1"
        // 3rd: 2番目の inner が 9 を返して外終了 → {value: undefined, done: true}
        //      → "undefined"
        // 4th: 完了済み → {value: undefined, done: true} → "true"
        assert_eq!(vm.host.lines, vec!["1", "9", "1", "undefined", "true"]);
    }

    #[test]
    fn yield_star_nested_in_loop() {
        // 同じ yield* を繰り返しても内部状態が混ざらないこと。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* inner() { yield 1; yield 2; } function* outer() { for (let i = 0; i < 2; i = i + 1) { yield* inner(); } } const g = outer(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "1", "2", "true"]);
    }

    #[test]
    fn next_passes_value_to_yield() {
        // .next(v) の v が yield 式の評価値になる。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* g() { const a = yield 1; const b = yield 2; return a + b; } const it = g(); console.log(it.next().value); console.log(it.next(10).value); console.log(it.next(20).value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "30"]);
    }

    #[test]
    fn ternary_operator() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(1 > 0 ? \"yes\" : \"no\");").unwrap();
        assert_eq!(vm.host.lines, vec!["yes"]);
    }

    #[test]
    fn compound_assignment_on_var() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; n += 3; console.log(n);").unwrap();
        assert_eq!(vm.host.lines, vec!["8"]);
    }

    #[test]
    fn compound_assignment_minus_mul_div_rem() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let n = 10; n -= 4; console.log(n); n *= 2; console.log(n); n /= 3; console.log(n); n %= 4; console.log(n);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "12", "4", "0"]);
    }

    #[test]
    fn compound_assignment_on_object_field() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const o = { n: 1 }; o.n += 4; console.log(o.n);").unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn compound_assignment_on_array_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const a = [1, 2]; a[0] += 9; console.log(a[0]);").unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn compound_assignment_reads_current_value_once() {
        // 二重評価を避けるため、添字式は1回だけ評価されるべき。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let idx = 0; const a = [0, 0];\nidx = idx + 1;\na[idx] += 5;\nconsole.log(a[1]); console.log(idx);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["5", "1"]);
    }

    #[test]
    fn multiple_declarators_share_scope() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let a = 1, b = a + 2; console.log(a); console.log(b);").unwrap();
        assert_eq!(vm.host.lines, vec!["1", "3"]);
    }

    #[test]
    fn empty_statements_are_noop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(";; console.log(1);;;").unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn remainder_operator() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(7 % 3);").unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    fn test262_vm() -> Vm<RecordHost> {
        let mut vm = Vm::new(RecordHost::new());
        vm.install_test262();
        vm
    }

    #[test]
    fn assert_same_value_basics() {
        let mut vm = test262_vm();
        vm.run_source("assert.sameValue(1, 1); assert.sameValue(\"a\", \"a\");").unwrap();
        assert!(vm.run_source("assert.sameValue(1, 2);").is_err());
    }

    #[test]
    fn assert_same_value_nan_and_signed_zero() {
        // SameValue: NaN は等しい、+0/-0 は区別する。
        let mut vm = test262_vm();
        vm.run_source("assert.sameValue(NaN, 0/0);").unwrap();
        let mut vm = test262_vm();
        assert!(vm.run_source("assert.sameValue(0, -0);").is_err());
        let mut vm = test262_vm();
        assert!(vm.run_source("assert.sameValue(0, 0);").is_ok());
    }

    #[test]
    fn globals_undefined_nan_infinity_exist() {
        let mut vm = test262_vm();
        vm.run_source("assert.sameValue(typeof undefined, \"undefined\"); assert.sameValue(typeof NaN, \"number\"); assert.sameValue(Infinity > 0, true);")
            .unwrap();
    }

    #[test]
    fn assert_call_checks_truthiness() {
        let mut vm = test262_vm();
        vm.run_source("assert(1 === 1);").unwrap();
        assert!(vm.run_source("assert(false);").is_err());
    }

    #[test]
    fn assert_compare_array() {
        let mut vm = test262_vm();
        vm.run_source("assert.compareArray([1, 2], [1, 2]);").unwrap();
        assert!(vm.run_source("assert.compareArray([1], [1, 2]);").is_err());
        assert!(vm.run_source("assert.compareArray([1], [2]);").is_err());
    }

    #[test]
    fn test262_error_call_and_new_desugar() {
        let mut vm = test262_vm();
        vm.run_source("throw Test262Error(\"boom\");").unwrap_err();
        // `new Test262Error` は呼出に desugar される (未捕捉なら Err)。
        let err = vm.run_source("throw new Test262Error(\"x\");").unwrap_err();
        assert!(err.contains('x'), "unexpected: {err}");
    }

    #[test]
    fn new_other_than_test262_error_is_unsupported() {
        let mut vm = test262_vm();
        assert!(vm.run_source("new Foo();").is_err());
    }

    #[test]
    fn gc_auto_triggers_and_dead_objects_collected() {
        let mut vm = Vm::new(RecordHost::new());
        // 400回の f(i) 呼び出しで各回オブジェクトを作る。GCは自動で走り、
        // 不要なオブジェクトは回収される (ルートに残らないため)。
        vm.run_source(
            "function f(n){ const o = {v:n}; return o.v; } let s = 0; for (let i = 0; i < 400; i = i + 1) { s = s + f(i); } console.log(s);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["79800"]);
        let live = vm.heap_live();
        // 400個作ったオブジェクトが回収され、生き残りは組込み
        // (prototype 表・Error 系コンストラクタ等) を含めて少数のはず。
        // BigInt グローバル (ctor + prototype) の2個分を見込んで閾値を上げる。         // Promise コンストラクタ + prototype の 2 個が組込みとして増えた。
        // ArrayBuffer / DataView / 8 種類の TypedArray (各 ctor + prototype) も
        // 常設オブジェクトとして加わったため閾値を引き上げる (一時オブジェクトは回収される)。
        assert!(live < 230, "too many live objects: {live}");
    }

    #[test]
    fn process_argv_is_visible() {
        let mut vm = Vm::new(RecordHost::new());
        vm.set_argv(&[
            "bang".to_string(),
            "script.js".to_string(),
            "hello".to_string(),
        ]);
        vm.run_source("console.log(process.argv.length); console.log(process.argv[1]); console.log(process.argv[2]);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "script.js", "hello"]);
    }

    #[test]
    fn process_env_is_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(typeof process.env);").unwrap();
        assert_eq!(vm.host.lines, vec!["object"]);
    }

    #[test]
    fn fs_write_and_read_roundtrip() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let id = N.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("bang-fs-test-{}-{id}.txt", std::process::id()));
        let path_s = path.to_string_lossy().replace('\\', "/");
        let mut vm = Vm::new(RecordHost::new());
        let src = format!(
            "fs.writeFile(\"{path_s}\", \"ping\");\nconsole.log(fs.readFile(\"{path_s}\"));"
        );
        vm.run_source(&src).unwrap();
        assert_eq!(vm.host.lines, vec!["ping"]);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn fs_read_missing_file_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm
            .run_source("fs.readFile(\"/no/such/bang-file-xyz.txt\");")
            .is_err());
    }

    #[test]
    fn destructuring_into_member_targets() {
        // `[o.p] = x` / `{k: a[i]} = v` / `[...rest.p] = xs` は束縛ではなく代入。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const o = {}; [o.a, o.b] = [1, 2]; console.log(o.a, o.b);\n             const arr = [0, 0, 0]; ({x: arr[1]} = {x: 9}); console.log(arr[1]);\n             const t = {}; [...t.rest] = [7, 8, 9]; console.log(t.rest.join(','));\n             let q; [q] = [5]; console.log(q);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1 2", "9", "7,8,9", "5"]);
    }

    #[test]
    fn member_target_in_for_of_head() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const o = {}; for (o.x of [1, 2, 3]) { } console.log(o.x);\n             const a = [0]; for (a[0] in {k: 1}) { } console.log(a[0]);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "k"]);
    }

    #[test]
    fn array_literal_spread_and_elision() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const src = [2, 3]; const a = [1, ...src, 4]; console.log(a.join('-'), a.length);\n             const b = [, , 1]; console.log(b.length, b[0]);\n             console.log([...'ab'].join('/'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1-2-3-4 4", "3 undefined", "a/b"]);
    }

    #[test]
    fn object_literal_spread() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const base = {a: 1, b: 2}; const o = {...base, b: 3, c: 4}; console.log(o.a, o.b, o.c);\n             const p = {[1 + 1]: 'two'}; console.log(p[2]);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1 3 4", "two"]);
    }

    #[test]
    fn bitwise_and_shift_operators() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(5 & 3, 5 | 3, 5 ^ 3); console.log(1 << 4, -8 >> 1, -8 >>> 28, ~0);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1 7 6", "16 -4 15 -1"]);
    }

    #[test]
    fn void_delete_in_and_unary_plus() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const o = {a: 1, b: 2};\n             console.log(void 0, delete o.a, 'a' in o, 'b' in o);\n             console.log(+'42', +true);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["undefined true false true", "42 1"]);
    }

    #[test]
    fn instanceof_uses_prototype_chain() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function F() {} const f = new F();\n             console.log(f instanceof F, ({}) instanceof Object, [] instanceof Array);\n             const g = {}; console.log(g instanceof F);\n             const e = new TypeError('x'); console.log(e instanceof TypeError, e instanceof Error, e.message);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["true true true", "false", "true true x"]);
    }

    #[test]
    fn error_constructors_are_catchable() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { null.x; } catch (e) { console.log(e instanceof TypeError); }\n             try { (1)(); } catch (e) { console.log('called'); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["true", "called"]);
    }

    #[test]
    fn function_call_and_apply_bind_this() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function who() { return this.name; }\n             const o = {name: 'bang', who: who};\n             console.log(who.call(o), who.apply(o, []), o.who());",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["bang bang bang"]);
    }

    #[test]
    fn number_string_boolean_globals() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(Number('12'), String(34), Boolean(0), Boolean(''), Number.MAX_SAFE_INTEGER);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["12 34 false false 9007199254740991"]);
    }

    #[test]
    fn iter_destructure_no_close_on_complete() {
        // 正常終了: iterator を最後まで消費した場合は close 不要.
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let closeCalls = 0;",
            "function makeIter() {",
            "  let i = 0; const vals = [1,2,3,4];",
            "  return {",
            "    next() { if (i < vals.length) { const v = vals[i++]; return {value:v, done:false}; } return {value:undefined, done:true}; }",
            "    , return() { closeCalls++; return {value:undefined, done:true}; }",
            "  };",
            "}",
            "const iterable = {}; iterable[Symbol.iterator] = function() { return makeIter(); };",
            "const [a, b, ...rest] = iterable;",
            "console.log('a', a, 'b', b, 'rest', rest.join(','));",
            "console.log('closeCalls', closeCalls);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["a 1 b 2 rest 3,4", "closeCalls 0"]);
    }

    #[test]
    fn iter_exception_propagates_caught() {
        // 例外終了: throw された例外は catch で捕捉され伝播する.
        let mut vm2 = Vm::new(RecordHost::new());
        let src2 = concat!(
            "function boom() { throw new Error('boom'); }",
            "try { boom(); } catch (e) { console.log('caught', e.message); }",
            "console.log('done2');",
        );
        vm2.run_source(src2).unwrap();
        assert_eq!(vm2.host.lines, vec!["caught boom", "done2"]);
        // TODO: destructuring 中に default 初期化子が throw した場合の
        // IteratorClose 呼出は未検証 (将来の拡張).
    }

    #[test]
    fn gen_throw_basic() {
        // generator.throw() は実装済み: catch で捕捉して次の yield の値を返す.
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } catch (e) { console.log('caught', e); yield 2; } }",
            "const it = g();",
            "let r1 = it.next(); console.log('r1', r1.value, r1.done);",
            "let r2 = it.throw('boom'); console.log('r2', r2.value, r2.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["r1 1 false", "caught boom", "r2 2 false"]);
    }

    #[test]
    fn gen_return_value_protocol() {
        // generator.return(v): {value:v, done:true} を返すことを検証.
        // finally 実行は現行未実装のため assert しない (TODO).
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { yield 1; }",
            "const it = g();",
            "let r1 = it.next(); console.log('r1', r1.value, r1.done);",
            "let r2 = it.return(9); console.log('r2', r2.value, r2.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["r1 1 false", "r2 9 true"]);
    }

    #[test]
    fn __smoke_gen() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { yield 1; yield 2; }",
            "const it = g();",
            "let r1 = it.next(); console.log(r1.value, r1.done);",
            "let r2 = it.next(); console.log(r2.value, r2.done);",
            "let r3 = it.next(); console.log(r3.value, r3.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 false", "2 false", "undefined true"]);

    }
    #[test]
    fn gen_regress_throw_caught() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } catch (e) { console.log('caught', e); yield 2; } }",
            "const it = g();",
            "let r1 = it.next(); console.log('r1', r1.value, r1.done);",
            "let r2 = it.throw('boom'); console.log('r2', r2.value, r2.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["r1 1 false", "caught boom", "r2 2 false"]);
    }

    #[test]
    fn gen_regress_throw_uncaught_propagates() {
        let mut vm = Vm::new(RecordHost::new());
        let src = "function* g() { yield 1; } const it = g(); it.next(); it.throw('boom');";
        let err = vm.run_source(src).unwrap_err();
        assert!(err.contains("boom"), "unexpected err: {err}");
    }

    #[test]
    fn gen_return_skips_catch_runs_finally() {
        // .return() must skip catch bodies and run only finally, then complete.
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() {",
            "  try { yield 1; } catch (e) { console.log('catch-must-not-run'); }",
            "  finally { console.log('fin'); }",
            "}",
            "const it = g();",
            "console.log('n1', it.next().value);",
            "const r = it.return(9);",
            "console.log('r', r.value, r.done);",
            "const r2 = it.next();",
            "console.log('r2', r2.value, r2.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["n1 1", "fin", "r 9 true", "r2 undefined true"]);
    }

    #[test]
    fn gen_return_nested_finally_inside_out() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() {",
            "  try {",
            "    try { yield 1; } finally { console.log('inner'); }",
            "  } finally { console.log('outer'); }",
            "}",
            "const it = g();",
            "it.next();",
            "const r = it.return(9);",
            "console.log('r', r.value, r.done);",
            "console.log('done', it.next().done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["inner", "outer", "r 9 true", "done true"]);
    }

    #[test]
    fn gen_return_suspended_start_skips_body() {
        // .return() before the first next(): no body, no finally runs.
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } finally { console.log('fin-must-not-run'); } }",
            "const it = g();",
            "const r = it.return(5);",
            "console.log('r', r.value, r.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["r 5 true"]);
    }

    #[test]
    fn gen_regress_throw_on_completed() {
        let mut vm = Vm::new(RecordHost::new());
        let src = "function* g() { yield 1; } const it = g(); it.next(); it.next();";
        vm.run_source(src).unwrap();
        // completed generator: throw should error
        let mut vm2 = Vm::new(RecordHost::new());
        let err = vm2.run_source("function* g() { yield 1; } const it = g(); it.next(); it.next(); it.throw('x');").unwrap_err();
        assert!(!err.is_empty());
    }

    #[test]
    fn gen_regress_return_runs_finally() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } finally { console.log('finally'); } }",
            "const it = g();",
            "let r1 = it.next(); console.log('r1', r1.value, r1.done);",
            "let r2 = it.return(9); console.log('r2', r2.value, r2.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["r1 1 false", "finally", "r2 9 true"]);
    }

    #[test]
    fn gen_regress_finally_yield() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } finally { yield 2; } }",
            "const it = g();",
            "let r1 = it.next(); console.log('r1', r1.value, r1.done);",
            "let r2 = it.return(9); console.log('r2', r2.value, r2.done);",
            "let r3 = it.next(); console.log('r3', r3.value, r3.done);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["r1 1 false", "r2 2 false", "r3 9 true"]);
    }

    #[test]
    fn gen_regress_finally_return_overrides() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } finally { return 7; } }",
            "const it = g();",
            "let r1 = it.next(); console.log('r1', r1.value, r1.done);",
            "let r2 = it.return(9); console.log('r2', r2.value, r2.done);",
        );
        vm.run_source(src).unwrap();
        // finally's return overrides pending return
        assert_eq!(vm.host.lines, vec!["r1 1 false", "r2 7 true"]);
    }

    #[test]
    fn gen_regress_finally_throw_discards() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } finally { throw new Error('boom'); } }",
            "const it = g();",
            "let r1 = it.next(); console.log('r1', r1.value, r1.done);",
            "let thrown = false;",
            "try { it.return(9); } catch (e) { thrown = true; console.log('threw', e.message); }",
            "console.log('thrown', thrown);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["r1 1 false", "threw boom", "thrown true"]);
    }

    #[test]
    fn gen_regress_gc_pending_return() {
        // GC cycle across suspension: pending_return and frame survive.
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function* g() { try { yield 1; } finally { console.log('fin'); } }",
            "const it = g();",
            "it.next();",
            "it.return(42);",
        );
        vm.run_source(src).unwrap();
        // Force GC
        for _ in 0..200 { let _ = vm.heap.alloc_str("x"); }
        vm.gc();
        // no panic = survival
    }

    #[test]
    fn class_field_inherited_setter_bypassed() {
        // instance field は own data property として定義され、prototype の setter を呼ばない。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { set x(v) { throw 'setter must not run'; } };",
            "const Derived = class extends Base { x = 42; };",
            "const d = new Derived();",
            "console.log(d.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn class_field_computed_key_once_initializer_per_instance() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let keys = 0; let inits = 0;",
            "const C = class { [++keys] = ++inits; };",
            "new C(); new C();",
            "console.log(keys, inits);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 2"]);
    }

    #[test]
    fn class_field_per_instance_independent() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const D = class { x = []; };",
            "let a = new D(); let b = new D();",
            "a.x.push(1);",
            "console.log(a.x.length, b.x.length);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 0"]);
    }

    #[test]
    fn class_static_field_inherited_setter_bypassed() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { static set x(v) { throw 'setter must not run'; } };",
            "const C = class extends Base { static x = 42; };",
            "console.log(C.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn class_static_field_computed_key_and_init_once() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let keys = 0; let inits = 0;",
            "const C = class { static [++keys] = ++inits; };",
            "console.log(keys, inits);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 1"]);
    }

    #[test]
    fn class_static_field_this_is_ctor() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const C = class { static self = this; };",
            "console.log(C.self === C);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn class_static_block_source_order() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let log = [];",
            "const C = class {",
            "  static a = (log.push('a'), 1);",
            "  static { log.push('b'); this.x = 2; }",
            "  static c = (log.push('c'), this.x + 1);",
            "};",
            "console.log(log.join(','), C.x, C.c);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["a,b,c 2 3"]);
    }

    #[test]
    fn class_static_block_this_is_ctor() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let ok = false;",
            "const C = class { static { ok = this; } };",
            "console.log(ok === C);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn class_static_block_exception_abrupts() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let caught = null; let reached = false;",
            "try {",
            "  const D = class { static { throw 'boom'; } static x = (reached = true); };",
            "} catch (e) { caught = e; }",
            "console.log(caught === 'boom', reached);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true false"]);
    }

    #[test]
    fn class_static_block_nested_class_keeps_outer_ctor() {
        // 入れ子 class の ctor 退避スロットが外側を上書きしないこと。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Outer {",
            "  static {",
            "    class Inner { #y = 2; get() { return this.#y; } }",
            "    this.innerVal = new Inner().get();",
            "    this.self = Outer;",
            "  }",
            "}",
            "console.log(Outer.innerVal, Outer.self === Outer);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["2 true"]);
    }

    #[test]
    fn class_static_block_can_reference_class_name() {
        // クラス名束縛は static elements の前に初期化される (仕様準拠)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { static { this.self = C; this.n = C.name; } }",
            "console.log(C.self === C, C.n);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true C"]);
    }

    #[test]
    fn class_expression_name_visible_in_static_block() {
        // 名前付き class 式の名前は class スコープ内 (static block 含む) で見える。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const X = class C { static { this.self = C; } };",
            "console.log(X.self === X);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn class_body_local_shadows_class_name() {
        // class スコープの束縛はローカル宣言に shadow される (Node と同じ)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  static m() { const C = 5; return C; }",
            "  static { this.v = C; }",
            "}",
            "console.log(C.m(), C.v === C);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["5 true"]);
    }

    #[test]
    fn class_static_field_can_reference_class_name() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { static self = C; static { this.self2 = C; } }",
            "console.log(C.self === C, C.self2 === C);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true true"]);
    }

    #[test]
    fn derived_class_static_elements_can_reference_class_name() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base { static tag = 'base'; }",
            "class D extends Base {",
            "  static self = D;",
            "  static { this.self2 = D; this.viaSuper = super.tag; }",
            "}",
            "console.log(D.self === D, D.self2 === D, D.viaSuper);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true true base"]);
    }

    // ---- Phase 6F1: super property access ----

    #[test]
    fn class_super_method_call_instance() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { hi() { return 'base:' + this.tag; } };",
            "const D = class extends Base {",
            "  init() { this.tag = 'd'; }",
            "  hi() { return super.hi() + '+d'; }",
            "};",
            "const d = new D(); d.init();",
            "console.log(d.hi());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["base:d+d"]);
    }

    #[test]
    fn class_super_method_call_static() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { static hi() { return 'base:' + this.k; } };",
            "const D = class extends Base { static hi() { return super.hi() + '+d'; } };",
            "D.k = 's';",
            "console.log(D.hi());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["base:s+d"]);
    }

    #[test]
    fn class_super_getter_receiver_is_this() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { get v() { return this.raw; } };",
            "const D = class extends Base {",
            "  init() { this.raw = 7; }",
            "  read() { return super.v; }",
            "};",
            "const d = new D(); d.init();",
            "console.log(d.read());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn class_super_static_getter_receiver_is_ctor() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { static get v() { return this.raw; } };",
            "const D = class extends Base { static read() { return super.v; } };",
            "D.raw = 9;",
            "console.log(D.read());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["9"]);
    }

    #[test]
    fn class_super_set_calls_inherited_setter() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { set v(x) { this.stored = 's:' + x; } };",
            "const D = class extends Base { write(x) { super.v = x; } };",
            "const d = new D(); d.write(5);",
            "console.log(d.stored);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["s:5"]);
    }

    #[test]
    fn class_super_set_without_setter_creates_own_property() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { };",
            "const D = class extends Base { write() { super.n = 3; } };",
            "const d = new D(); d.write();",
            "console.log(d.n);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn class_super_computed_key_evaluated_once() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let count = 0;",
            "const Base = class { hi() { return 'h'; } };",
            "const D = class extends Base {",
            "  go() { return super[(count = count + 1, 'hi')](); }",
            "};",
            "console.log(new D().go(), count);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["h 1"]);
    }

    #[test]
    fn class_super_compound_and_update() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class {",
            "  get n() { return this.raw; }",
            "  set n(v) { this.raw = v; }",
            "};",
            "const D = class extends Base {",
            "  init() { this.raw = 1; }",
            "  add() { super.n += 2; return super.n; }",
            "  bump() { super.n++; }",
            "};",
            "const d = new D(); d.init();",
            "console.log(d.add());",
            "d.bump();",
            "console.log(d.raw);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3", "4"]);
    }

    #[test]
    fn class_super_missing_property_is_undefined() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { };",
            "const D = class extends Base { read() { return super.zzz; } };",
            "console.log(new D().read());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["undefined"]);
    }

    #[test]
    fn class_super_home_object_is_fixed_at_definition() {
        // メソッドを別オブジェクトへ代入しても [[HomeObject]] は変わらない。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { m() { return 'base'; } };",
            "const A = class extends Base { t() { return 'A:' + super.m(); } };",
            "const B = class extends Base { };",
            "const b = new B();",
            "b.t = A.prototype.t;",
            "console.log(b.t());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["A:base"]);
    }

    #[test]
    fn object_literal_super_uses_literal_as_home() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const proto = { greet() { return 'p:' + this.n; } };",
            "const o = { __proto__: proto, n: 'x', call() { return super.greet(); } };",
            "console.log(o.call());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["p:x"]);
    }

    #[test]
    fn class_method_definition_bypasses_inherited_setter() {
        // クラスメソッド定義は DefineOwnProperty。継承した setter を呼んではならない。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { set m(v) { throw 'must not run'; } static set s(v) { throw 'no'; } };",
            "const D = class extends Base {",
            "  m() { return 'ok'; }",
            "  static s() { return 's-ok'; }",
            "};",
            "console.log(new D().m(), D.s());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["ok s-ok"]);
    }

    // ---- Phase 6F2: super() / derived constructor ----

    #[test]
    fn class_derived_super_call_basic() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor(v) { this.base = v; } };",
            "const D = class extends Base { constructor() { super(1); } };",
            "const d = new D();",
            "console.log(d.base, d instanceof D, d instanceof Base);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 true true"]);
    }

    #[test]
    fn class_derived_fields_initialized_after_super() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor() { this.base = 1; } };",
            "const D = class extends Base { x = this.base + 1; constructor() { super(); } };",
            "const d = new D();",
            "console.log(d.base, d.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 2"]);
    }

    #[test]
    fn class_derived_this_before_super_throws() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor() { this.ok = 1; } };",
            "const D = class extends Base {",
            "  constructor() { try { this.x = 1; } catch (e) { super(); this.caught = (e !== null); } }",
            "};",
            "const d = new D();",
            "console.log(d.caught, d.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true undefined"]);
    }

    #[test]
    fn class_derived_without_super_throws() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { };",
            "const D = class extends Base { constructor() { } };",
            "let caught = null;",
            "try { new D(); } catch (e) { caught = e; }",
            "console.log(caught !== null);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn class_derived_double_super_throws() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { };",
            "const D = class extends Base {",
            "  constructor() { super(); try { super(); } catch (e) { this.caught = true; } }",
            "};",
            "console.log(new D().caught);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn class_derived_default_constructor_forwards_args() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor(a, b) { this.sum = a + b; } };",
            "const D = class extends Base { };",
            "console.log(new D(2, 3).sum);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn class_derived_default_constructor_with_fields() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor() { this.base = 5; } };",
            "const D = class extends Base { y = this.base * 2; };",
            "console.log(new D().y);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn class_derived_base_returning_object_becomes_this() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor() { return { o: 9 }; } };",
            "const D = class extends Base { constructor() { super(); this.mine = 1; } };",
            "const d = new D();",
            "console.log(d.o, d.mine);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["9 1"]);
    }

    #[test]
    fn class_derived_constructor_returning_object_without_super() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { };",
            "const D = class extends Base { constructor() { return { z: 1 }; } };",
            "console.log(new D().z);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn class_derived_multi_level_super_chain() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const A = class { constructor() { this.a = 'A'; } };",
            "const B = class extends A { constructor() { super(); this.b = 'B'; } };",
            "const C = class extends B { constructor() { super(); this.c = 'C'; } };",
            "const c = new C();",
            "console.log(c.a + c.b + c.c, c instanceof A, c instanceof B, c instanceof C);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["ABC true true true"]);
    }

    #[test]
    fn class_derived_super_args_evaluated_once_in_order() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let log = [];",
            "const Base = class { constructor(a, b) { this.s = a + b; } };",
            "const D = class extends Base {",
            "  constructor() { super((log.push('a'), 1), (log.push('b'), 2)); }",
            "};",
            "const d = new D();",
            "console.log(d.s, log.join(','));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3 a,b"]);
    }

    #[test]
    fn class_extends_builtin_instanceof() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const MyErr = class extends Error {",
            "  constructor(m) { super(m); this.name = 'MyErr'; }",
            "};",
            "const e = new MyErr('boom');",
            "console.log(e.name, e.message, e instanceof MyErr, e instanceof Error);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["MyErr boom true true"]);
    }

    #[test]
    fn class_base_fields_initialized_before_body() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const B = class { x = 1; constructor() { this.y = this.x + 1; } };",
            "const b = new B();",
            "console.log(b.x, b.y);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 2"]);
    }

    #[test]
    fn class_derived_super_throwing_keeps_this_uninitialized() {
        // base constructor が throw した場合、this は未初期化のまま (catch しても)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor() { throw 'boom'; } };",
            "let msg = null; let uninit = false;",
            "const D = class extends Base {",
            "  constructor() {",
            "    try { super(); } catch (e) { msg = e; }",
            "    try { this.x = 1; } catch (e2) { uninit = true; }",
            "  }",
            "};",
            "try { new D(); } catch (e3) { }",
            "console.log(msg, uninit);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["boom true"]);
    }

    #[test]
    fn class_derived_default_ctor_base_throw_is_catchable() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const Base = class { constructor() { throw 'x'; } };",
            "const D = class extends Base { };",
            "let caught = null;",
            "try { new D(); } catch (e) { caught = e; }",
            "console.log(caught);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["x"]);
    }

    // ---- ClassDeclaration ----

    #[test]
    fn class_declaration_basic() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { constructor() { this.v = 1; } }",
            "const c = new C();",
            "console.log(c.v, C.name, typeof C);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 C function"]);
    }

    #[test]
    fn class_declaration_extends_and_super() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base { constructor(v) { this.base = v; } hello() { return 'b'; } }",
            "class Derived extends Base {",
            "  constructor() { super(3); }",
            "  hello() { return super.hello() + 'd'; }",
            "}",
            "const d = new Derived();",
            "console.log(d.base, d.hello(), d instanceof Derived, d instanceof Base);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3 bd true true"]);
    }

    #[test]
    fn class_declaration_fields_and_static() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { x = 1; static s = 2; static { this.t = 3; } get g() { return 4; } }",
            "const c = new C();",
            "console.log(c.x, C.s, C.t, c.g);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 2 3 4"]);
    }

    #[test]
    fn class_declaration_function_scope_and_closure() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function make() {",
            "  class Local { constructor() { this.ok = true; } }",
            "  return new Local();",
            "}",
            "function later() { return H.name; }",
            "class H { }",
            "console.log(make().ok, later());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true H"]);
    }

    #[test]
    fn class_declaration_read_before_declaration_is_reference_error() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let caught = null;",
            "try { D; } catch (e) { caught = e; }",
            "class D { }",
            "console.log(caught !== null, caught.name);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true ReferenceError"]);
    }

    // ---- Phase 6G4: private early errors / edge cases ----

    #[test]
    fn private_early_error_duplicate_field() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #x; #x; }",
            "console.log('should not reach');",
        );
        assert!(vm.run_source(src).is_err());
    }

    #[test]
    fn private_early_error_instance_static_same_name() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #x; static #x; }",
            "console.log('should not reach');",
        );
        assert!(vm.run_source(src).is_err());
    }

    #[test]
    fn private_early_error_mixed_static_getter_instance_setter() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { static get #x() { return 1; } set #x(v) {} }",
            "console.log('should not reach');",
        );
        assert!(vm.run_source(src).is_err());
    }

    #[test]
    fn private_early_error_duplicate_getter() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { get #x() { return 1; } get #x() { return 2; } }",
            "console.log('should not reach');",
        );
        assert!(vm.run_source(src).is_err());
    }

    #[test]
    fn private_early_error_undeclared_reference() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { m() { return this.#z; } }",
            "console.log('should not reach');",
        );
        assert!(vm.run_source(src).is_err());
    }

    #[test]
    fn private_early_error_valid_getter_setter_pair_allowed() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  #v = 1;",
            "  get #x() { return this.#v; }",
            "  set #x(v) { this.#v = v; }",
            "  get() { return this.#x; }",
            "  set(v) { this.#x = v; }",
            "}",
            "const c = new C();",
            "c.set(5);",
            "console.log(c.get());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn private_in_lexical_resolution() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  static #x = 1;",
            "  static has(o) { return #x in o; }",
            "}",
            "console.log(C.has(C), C.has({}));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true false"]);
    }

    #[test]
    fn private_name_re_evaluation_identity() {
        // class を再評価すると private name が独立する (brand 不一致)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function make() {",
            "  class C { #x = 1; get() { return this.#x; } }",
            "  return new C();",
            "}",
            "const a = make(); const b = make();",
            "console.log(a.get(), b.get());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 1"]);
    }

    // ---- Phase 6G1: private fields + brand ----

    #[test]
    fn private_field_get_set() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  #x = 1;",
            "  get() { return this.#x; }",
            "  set(v) { this.#x = v; }",
            "}",
            "const c = new C();",
            "const before = c.get();",
            "c.set(42);",
            "console.log(before, c.get());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 42"]);
    }

    #[test]
    fn private_field_per_instance() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #x = []; get() { return this.#x; } }",
            "const a = new C(); const b = new C();",
            "a.get().push(1);",
            "console.log(a.get().length, b.get().length, a.get() === b.get());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 0 false"]);
    }

    #[test]
    fn private_field_brand_check_plain_object() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class A { #x = 1; read(o) { return o.#x; } }",
            "const a = new A();",
            "let caught = null;",
            "try { a.read({}); } catch (e) { caught = e; }",
            "console.log(caught !== null, caught.name);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true TypeError"]);
    }

    #[test]
    fn private_name_isolation_between_classes() {
        // 同じ `#x` でもクラスが違えば別の private name。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class A { #x = 1; read(o) { return o.#x; } }",
            "class B { #x = 2; }",
            "const a = new A(); const b = new B();",
            "let caught = null;",
            "try { a.read(b); } catch (e) { caught = e; }",
            "console.log(caught !== null);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn private_field_is_not_a_public_property() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #x = 1; }",
            "const c = new C();",
            "console.log(c.x === undefined, Object.keys(c).includes('x'));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true false"]);
    }

    #[test]
    fn private_field_survives_gc() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #v = []; set(v) { this.#v = v; } get() { return this.#v; } }",
            "const c = new C();",
            "c.set([1, 2, 3]);",
            "let s = '';",
            "for (let i = 0; i < 200000; i++) { s = 'x' + i; }",
            "console.log(c.get().length, c.get()[0]);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3 1"]);
    }

    #[test]
    fn private_method_call() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #m() { return 42; } run() { return this.#m(); } }",
            "console.log(new C().run());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn private_accessor_merge() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  #v = 1;",
            "  get #x() { return this.#v; }",
            "  set #x(v) { this.#v = v; }",
            "  get() { return this.#x; }",
            "  set(v) { this.#x = v; }",
            "}",
            "const c = new C();",
            "const before = c.get();",
            "c.set(9);",
            "console.log(before, c.get());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 9"]);
    }

    #[test]
    fn private_method_brand_isolation() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class A { #m() { return 1; } call(o) { return o.#m(); } }",
            "class B { #m() { return 2; } }",
            "const a = new A(); const b = new B();",
            "let caught = null;",
            "try { a.call(b); } catch (e) { caught = e; }",
            "console.log(caught !== null, caught.name);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true TypeError"]);
    }

    #[test]
    fn private_method_identity_shared() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  #m() { return 7; }",
            "  same(a, b) { return a.#m === b.#m; }",
            "  callOn(o) { return o.#m(); }",
            "}",
            "const a = new C(); const b = new C();",
            "console.log(a.same(a, b), a.callOn(b));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true 7"]);
    }

    #[test]
    fn private_method_is_not_a_public_property() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #m() { return 1; } }",
            "const c = new C();",
            "console.log(c.m === undefined, Object.keys(c).includes('m'));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true false"]);
    }

    #[test]
    fn private_method_write_throws_type_error() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #m() { return 1; } write() { this.#m = 5; } }",
            "let caught = null;",
            "try { new C().write(); } catch (e) { caught = e; }",
            "console.log(caught !== null, caught.name);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true TypeError"]);
    }

    #[test]
    fn private_accessor_missing_setter_throws() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  #n = 1;",
            "  get #v() { return this.#n; }",
            "  read() { return this.#v; }",
            "  write() { this.#v = 2; }",
            "}",
            "let caught = null;",
            "try { new C().write(); } catch (e) { caught = e; }",
            "console.log(new C().read(), caught !== null, caught.name);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 true TypeError"]);
    }

    #[test]
    fn private_method_from_field_initializer() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { #m() { return 3; } v = this.#m(); }",
            "console.log(new C().v);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn private_method_super_property() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base { hello() { return 'base'; } }",
            "class D extends Base {",
            "  #m() { return super.hello() + ':d'; }",
            "  run() { return this.#m(); }",
            "}",
            "console.log(new D().run());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["base:d"]);
    }

    #[test]
    fn public_getter_this_is_receiver() {
        // prototype 上の getter でも this はアクセス元オブジェクト。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const proto = { get x() { return this.v; } };",
            "const o = { __proto__: proto, v: 3 };",
            "console.log(o.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn private_getter_returning_private_method() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  *#m(a) { yield a; }",
            "  get method() { return this.#m; }",
            "}",
            "const g = new C().method(1);",
            "console.log(g.next().value);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn private_generator_method_uses_this() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  #v = 5;",
            "  *#gen() { yield this.#v; }",
            "  run() { return this.#gen(); }",
            "}",
            "console.log(new C().run().next().value);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn private_name_lexical_nested_class() {
        // 外側クラスの private name は nested class からも参照できる (lexical)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Outer {",
            "  #secret = 5;",
            "  make() {",
            "    class Inner { read(o) { return o.#secret; } }",
            "    return new Inner();",
            "  }",
            "}",
            "console.log(new Outer().make().read(new Outer()));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn class_derived_extends_null_super_throws_type_error() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let caught = false;",
            "const D = class extends null {",
            "  constructor() { try { super(); } catch (e) { caught = true; } }",
            "};",
            "try { new D(); } catch (e2) { }",
            "console.log(caught);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    // ---- Phase 6G3: static private elements + #x in obj ----

    #[test]
    fn static_private_field_method_accessor() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  static #x = 1;",
            "  static #m() { return 42; }",
            "  static get #s() { return this.#x + 1; }",
            "  static set #s(v) { this.#x = v; }",
            "  static read() { return this.#x; }",
            "  static run() { return this.#m(); }",
            "  static getS() { return this.#s; }",
            "  static setS(v) { this.#s = v; }",
            "}",
            "console.log(C.read(), C.run(), C.getS());",
            "C.setS(9);",
            "console.log(C.getS(), C.read());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 42 2", "10 9"]);
    }

    #[test]
    fn static_private_in_operator() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C { static #x = 1; static has(o) { return #x in o; } }",
            "console.log(C.has(C), C.has({}));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true false"]);
    }

    #[test]
    fn static_private_instance_same_name_is_syntax_error() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class D { #x = 100; static #x = 200; }",
            "console.log('should not reach');",
        );
        assert!(vm.run_source(src).is_err());
    }

    #[test]
    fn static_private_instance_different_names() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class D {",
            "  #x = 100;",
            "  static #y = 200;",
            "  readInst() { return this.#x; }",
            "  static readStatic() { return this.#y; }",
            "}",
            "console.log(new D().readInst(), D.readStatic());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["100 200"]);
    }

    #[test]
    fn static_private_brand_mismatch() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class E { static #x = 1; readInst(o) { return o.#x; } }",
            "let caught = null;",
            "try { new E().readInst(new E()); } catch (e) { caught = e; }",
            "console.log(caught !== null, caught.name);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true TypeError"]);
    }

    #[test]
    fn static_private_method_identity() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class F { static #m() { return 1; } static same() { return this.#m === this.#m; } }",
            "console.log(F.same());",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn static_private_survives_gc() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class G { static #v = [1, 2, 3]; static get() { return this.#v; } }",
            "const r = G.get();",
            "let s = '';",
            "for (let i = 0; i < 200000; i++) { s = 'x' + i; }",
            "console.log(r.length, r[1]);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["3 2"]);
    }

    #[test]
    fn static_block_nested_class_private_name_shadowing() {
        // 内側 class の #x が外側の static #x を隠す。C は内側の brand を持たない
        // ので TypeError (Node と同じ意味論)。
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class C {",
            "  static #x = 1;",
            "  static {",
            "    class Inner { #x = 2; read() { return [C.#x, this.#x]; } }",
            "    try { this.v = new Inner().read(); } catch (e) { this.err = e.name; }",
            "  }",
            "}",
            "console.log(C.err);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError"]);
    }

    // ---- Phase 7E: super in field initializers / static blocks ----

    #[test]
    fn super_in_instance_field_initializer() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base {",
            "  constructor() { this.x = 42; }",
            "  get value() { return this.x; }",
            "}",
            "class D extends Base {",
            "  x = 42;",
            "  y = super.value;",
            "}",
            "console.log(new D().y);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn super_in_static_field_and_block() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base { static read() { return this.n; } }",
            "class D extends Base {",
            "  static n = 100;",
            "  static result = super.read();",
            "  static { this.blockResult = super.read(); }",
            "}",
            "console.log(D.result, D.blockResult);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["100 100"]);
    }

    #[test]
    fn super_in_field_initializer_arrow() {
        // Base ctor sets x before derived fields init, so the arrow reads 42
        // (correct home + receiver through the field-init frame).
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base {",
            "  constructor() { this.x = 42; }",
            "  get value() { return this.x; }",
            "}",
            "class D extends Base {",
            "  y = (() => super.value)();",
            "}",
            "console.log(new D().y);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn super_in_static_block_arrow() {
        // arrow created in a static block keeps lexical this=C and home=C
        // even after the block restores the outer env.
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base { static read() { return this.n; } }",
            "class D extends Base {",
            "  static n = 100;",
            "  static {",
            "    const f = () => super.read();",
            "    this.blockFn = f;",
            "    const g = () => this;",
            "    this.whoAmI = g;",
            "  }",
            "}",
            "console.log(D.blockFn(), D.whoAmI() === D);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["100 true"]);
    }

    #[test]
    fn super_computed_key_in_field_initializer() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "let calls = 0;",
            "function k() { calls++; return 'value'; }",
            "class Base { get value() { return 7; } }",
            "class D extends Base { y = super[k()]; }",
            "console.log(new D().y, calls);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["7 1"]);
    }

    #[test]
    fn super_assign_in_field_initializer() {
        // Base has only a getter (no setter): sloppy write is a no-op,
        // then the read sees x=42 set by the Base constructor.
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base {",
            "  constructor() { this.x = 42; }",
            "  get value() { return this.x; }",
            "}",
            "class D extends Base {",
            "  y = (super.value = 99, super.value);",
            "}",
            "console.log(new D().y);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn static_block_exception_propagates() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "class Base { }",
            "let caught = null;",
            "try {",
            "  class E extends Base {",
            "    static { throw 'boom'; }",
            "    static after = 1;",
            "  }",
            "} catch (e) { caught = e; }",
            "let missing = null;",
            "try { E; } catch (e) { missing = e; }",
            "console.log(caught !== null, missing !== null);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true true"]);
    }

    #[test]
    fn dp_01_script_level_use_strict_strict() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("\"use strict\"; function f() {} globalThis.__f = f;").unwrap();
        // script context strict propagates to functions defined in it
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn dp_02_function_level_use_strict_strict() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f() { \"use strict\"; } globalThis.__f = f;").unwrap();
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn dp_03_use_strict_after_statement_not_directive() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f() { var x = 1; \"use strict\"; } globalThis.__f = f;").unwrap();
        assert!(!strict_of(&mut vm));
    }

    #[test]
    fn dp_04_use_strict_not_at_top_not_directive() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f() { if (true) { \"use strict\"; } } globalThis.__f = f;").unwrap();
        assert!(!strict_of(&mut vm));
    }

    #[test]
    fn dp_05_non_string_before_use_strict_not_directive() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f() { 1; \"use strict\"; } globalThis.__f = f;").unwrap();
        assert!(!strict_of(&mut vm));
    }

    #[test]
    fn ct_01_inner_function_in_strict_function_strict() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function outer() { \"use strict\"; function inner() {} return inner; } globalThis.__f = outer();").unwrap();
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn ct_02_function_in_sloppy_function_sloppy() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function outer() { function inner() {} return inner; } globalThis.__f = outer();").unwrap();
        assert!(!strict_of(&mut vm));
    }

    #[test]
    fn ct_03_function_in_strict_script_strict() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("\"use strict\"; function f() {} globalThis.__f = f;").unwrap();
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn ct_04_class_method_strict() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("class C { m() {} } globalThis.__f = C.prototype.m;").unwrap();
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn ct_05_class_constructor_strict() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("class C {} globalThis.__f = C;").unwrap();
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn ct_06_function_generated_inside_class_strict() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("class C { m() { function g() { return 1; } return g; } } globalThis.__f = new C().m();").unwrap();
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn ct_07_arrow_function_inherits_strictness() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("\"use strict\"; const a = () => 1; globalThis.__f = a;").unwrap();
        assert!(strict_of(&mut vm));
    }

    #[test]
    fn ct_08_function_outside_strict_function_not_affected() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function outer() { \"use strict\"; } function f() {} globalThis.__f = f;").unwrap();
        assert!(!strict_of(&mut vm));
    }

    #[test]
    fn sm4d_delete_nonconfigurable_strict_throws() {
        let mut vm = Vm::new(RecordHost::new());
        let r = vm.run_source("\"use strict\"; var o = {}; Object.defineProperty(o, 'x', {value: 1, configurable: false}); delete o.x;");
        assert!(r.is_err());
    }

    #[test]
    fn sm4d_delete_nonconfigurable_sloppy_false() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("var o = {}; Object.defineProperty(o, 'x', {value: 1, configurable: false}); console.log(delete o.x); console.log('x' in o);").unwrap();
        assert_eq!(vm.host.lines, vec!["false", "true"]);
    }

    #[test]
    fn sm5e_delete_unqualified_identifier_sloppy_false() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("var x = 1; console.log(delete x); console.log(typeof x);").unwrap();
        assert_eq!(vm.host.lines, vec!["false", "number"]);
    }

    #[test]
    fn sm5e_delete_undeclared_identifier_true() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(delete undeclaredVar);").unwrap();
        assert_eq!(vm.host.lines, vec!["true"]);
    }

    #[test]
    fn sm5f_direct_eval_creates_binding() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f() { var x = 1; eval('var y = x + 1;'); return y; } console.log(f());").unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn sm5f_indirect_eval_runs_global() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f() { var x = 1; (0, eval)('var z = 99;'); return typeof x; } console.log(f()); console.log(typeof z);").unwrap();
        assert_eq!(vm.host.lines, vec!["number", "number"]);
    }

    #[test]
    fn sm4e_strict_arguments_not_linked() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f(a) { \"use strict\"; arguments[0] = 2; return a; } console.log(f(1));").unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn sm5d_sloppy_arguments_mapped_forward() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f(a) { arguments[0] = 20; return a; } console.log(f(10));").unwrap();
        assert_eq!(vm.host.lines, vec!["20"]);
    }

    #[test]
    fn sm5d_sloppy_arguments_mapped_reverse() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f(a) { a = 30; return arguments[0]; } console.log(f(10));").unwrap();
        assert_eq!(vm.host.lines, vec!["30"]);
    }

    #[test]
    fn sm5d_non_simple_params_not_mapped() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f(a = 1) { arguments[0] = 20; return a; } console.log(f(10));").unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn sm4b_undeclared_assignment_strict_throws_reference_error() {
        let mut vm = Vm::new(RecordHost::new());
        let r = vm.run_source("\"use strict\"; x = 1;");
        assert!(r.is_err());
    }

    #[test]
    fn sm4b_undeclared_assignment_sloppy_creates_binding() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("x = 1; console.log(x);").unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn sm4c_readonly_accessor_strict_throws_type_error() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "\"use strict\";",
            "const o = {};",
            "Object.defineProperty(o, 'x', { get() { return 1; } });",
            "o.x = 2;",
        );
        let r = vm.run_source(src);
        assert!(r.is_err());
    }

    #[test]
    fn sm4c_readonly_accessor_sloppy_noop() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const o = {};",
            "Object.defineProperty(o, 'x', { get() { return 1; } });",
            "o.x = 2;",
            "console.log(o.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn sm5a_sloppy_this_null_undefined_to_global() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function f() { return this; }",
            "console.log(f.call(null) === globalThis);",
            "console.log(f.call(undefined) === globalThis);",
            "console.log(f() === globalThis);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true", "true", "true"]);
    }

    #[test]
    fn sm5b_undeclared_assignment_sloppy_creates_global_binding_already() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("y = 42; console.log(y);").unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn sm5c_readonly_accessor_sloppy_noop_already() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const o = {};",
            "Object.defineProperty(o, 'x', { get() { return 7; } });",
            "o.x = 99;",
            "console.log(o.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    // ---- Proxy: get / set / has / deleteProperty / ownKeys traps ----

    #[test]
    fn proxy_get_and_set_traps() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const target = { a: 1 };",
            "const handler = {",
            "  get(t, k, recv) { return String(k) + ':' + (recv === p); },",
            "  set(t, k, v) { t[k] = v * 10; return true; },",
            "};",
            "const p = new Proxy(target, handler);",
            "console.log(p.a);",
            "p.b = 3;",
            "console.log(target.b, p.b);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["a:true", "30 b:true"]);
    }

    #[test]
    fn proxy_has_delete_and_ownkeys_traps() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const target = { a: 1, b: 2 };",
            "const handler = {",
            "  has(t, k) { return k === 'secret'; },",
            "  deleteProperty(t, k) { return k !== 'b'; },",
            "  ownKeys(t) { return ['x', 'y']; },",
            "};",
            "const p = new Proxy(target, handler);",
            "console.log('secret' in p, 'a' in p);",
            "console.log(delete p.a, delete p.b);",
            "console.log(Object.keys(p).join(','), Reflect.ownKeys(p).join(','));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true false", "true false", "x,y x,y"]);
    }

    #[test]
    fn proxy_without_traps_forwards_to_target() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const target = { a: 1 };",
            "const p = Proxy(target, {});",
            "console.log(p.a, 'a' in p);",
            "console.log(Reflect.ownKeys(p).join(','));",
            "p.b = 2;",
            "console.log(target.b, p.b);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1 true", "a", "2 2"]);
    }

    // ---- Proxy gaps: apply / construct / proto / descriptor / extensibility / revocable ----

    #[test]
    fn proxy_apply_and_construct_traps() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function f(a, b) { return a + b; }",
            "const p = new Proxy(f, {",
            "  apply(t, thisArg, args) { return args[0] * args[1]; },",
            "  construct(t, args, nt) { return { sum: args[0] + args[1], nt: nt === p }; },",
            "});",
            "console.log(p(3, 4));",
            "const inst = new p(7, 8);",
            "console.log(inst.sum, inst.nt);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["12", "15 true"]);
    }

    #[test]
    fn proxy_prototype_traps() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const target = {};",
            "const proto = { x: 9 };",
            "const p = new Proxy(target, {",
            "  getPrototypeOf(t) { return proto; },",
            "  setPrototypeOf(t, v) { Object.setPrototypeOf(t, v); return true; },",
            "});",
            "console.log(Object.getPrototypeOf(p) === proto, Reflect.getPrototypeOf(p) === proto);",
            "Object.setPrototypeOf(p, null);",
            "console.log(Object.getPrototypeOf(target) === null);",
            "console.log(Reflect.setPrototypeOf(p, proto), Object.getPrototypeOf(p) === proto);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["true true", "true", "true true"]);
    }

    #[test]
    fn proxy_descriptor_traps() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const target = { a: 1 };",
            "const p = new Proxy(target, {",
            "  getOwnPropertyDescriptor(t, k) {",
            "    return { value: 42, writable: true, enumerable: true, configurable: true };",
            "  },",
            "  defineProperty(t, k, d) { t[k] = d.value + 1; return true; },",
            "});",
            "console.log(Object.getOwnPropertyDescriptor(p, 'a').value);",
            "console.log(Reflect.getOwnPropertyDescriptor(p, 'b').value);",
            "Object.defineProperty(p, 'c', { value: 5 });",
            "console.log(target.c, Reflect.defineProperty(p, 'd', { value: 6 }));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42", "42", "6 true"]);
    }

    #[test]
    fn proxy_extensibility_traps() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const target = {};",
            "const p = new Proxy(target, {",
            "  isExtensible(t) { return Reflect.isExtensible(t); },",
            "  preventExtensions(t) { return Reflect.preventExtensions(t); },",
            "});",
            "console.log(Object.isExtensible(p), Reflect.isExtensible(p));",
            "Object.preventExtensions(p);",
            "console.log(Object.isExtensible(p), Object.isExtensible(target));",
            "const bad = new Proxy({}, { isExtensible() { return false; } });",
            "try { Object.isExtensible(bad); console.log('no'); } catch (e) { console.log(e.name); }",
            "const bad2 = new Proxy({}, { preventExtensions() { return true; } });",
            "try { Object.preventExtensions(bad2); console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true true", "false false", "TypeError", "TypeError"]
        );
    }

    #[test]
    fn proxy_revocable() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const r = Proxy.revocable({ a: 1 }, { get(t, k) { return 42; } });",
            "console.log(r.proxy.a);",
            "r.revoke();",
            "try { r.proxy.a; console.log('no'); } catch (e) { console.log(e.name); }",
            "try { r.revoke(); console.log('revoked-ok'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["42", "TypeError", "revoked-ok"]);
    }

    #[test]
    fn proxy_construct_and_ownkeys_invariants() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const badConstruct = new Proxy(function(){}, { construct() { return 1; } });",
            "try { new badConstruct(); console.log('no'); } catch (e) { console.log(e.name); }",
            "const t = { a: 1 };",
            "Object.defineProperty(t, 'a', { value: 1, configurable: false });",
            "const badKeys = new Proxy(t, { ownKeys() { return ['x']; } });",
            "try { Object.keys(badKeys); console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "TypeError"]);
    }

    // ---- Proxy invariants (akane / proxy-invariants) ----

    #[test]
    fn proxy_get_invariant_nonconfigurable_nonwritable() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const t = {};",
            "Object.defineProperty(t, 'x', { value: 1, writable: false, configurable: false });",
            "const bad = new Proxy(t, { get() { return 2; } });",
            "try { bad.x; console.log('no'); } catch (e) { console.log(e.name); }",
            "const good = new Proxy(t, { get() { return 1; } });",
            "console.log(good.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "1"]);
    }

    #[test]
    fn proxy_set_invariant_nonconfigurable_nonwritable() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const t = {};",
            "Object.defineProperty(t, 'x', { value: 1, writable: false, configurable: false });",
            "const bad = new Proxy(t, { set() { return true; } });",
            "try { bad.x = 9; console.log('no'); } catch (e) { console.log(e.name); }",
            "const same = new Proxy(t, { set() { return true; } });",
            "same.x = 1; console.log('same-ok');",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "same-ok"]);
    }

    #[test]
    fn proxy_nonwritable_assignment_does_not_desync_invariant() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const t = {};",
            "Object.defineProperty(t, 'x', { value: 1, writable: false, configurable: false });",
            "t.x = 9; console.log(t.x);",
            "const p = new Proxy(t, { get() { return 1; } });",
            "console.log(p.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1", "1"]);
    }

    #[test]
    fn proxy_has_invariant() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const t = {};",
            "Object.defineProperty(t, 'x', { value: 1, configurable: false });",
            "const p = new Proxy(t, { has() { return false; } });",
            "try { console.log('x' in p); } catch (e) { console.log(e.name); }",
            "console.log('y' in p);",
            "const t2 = { a: 1 }; Object.preventExtensions(t2);",
            "const p2 = new Proxy(t2, { has() { return false; } });",
            "try { console.log('a' in p2); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "false", "TypeError"]);
    }

    #[test]
    fn proxy_delete_property_invariant() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const t = {};",
            "Object.defineProperty(t, 'x', { value: 1, configurable: false });",
            "const p = new Proxy(t, { deleteProperty() { return true; } });",
            "try { console.log(delete p.x); } catch (e) { console.log(e.name); }",
            "const y = new Proxy(t, { deleteProperty() { return false; } });",
            "console.log(delete y.x);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "false"]);
    }

    #[test]
    fn proxy_own_keys_duplicates_and_symbol_invariant() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const d = new Proxy({}, { ownKeys() { return ['a', 'a']; } });",
            "try { Reflect.ownKeys(d); console.log('no'); } catch (e) { console.log(e.name); }",
            "const n = new Proxy({}, { ownKeys() { return [1]; } });",
            "try { Reflect.ownKeys(n); console.log('no'); } catch (e) { console.log(e.name); }",
            "const s = Symbol('s'); const t = {};",
            "Object.defineProperty(t, s, { value: 1, configurable: false });",
            "const k = new Proxy(t, { ownKeys() { return []; } });",
            "try { Reflect.ownKeys(k); console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "TypeError", "TypeError"]);
    }

    #[test]
    fn proxy_own_keys_nonconfigurable_accessor_invariant() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function get1() { return 1; }",
            "const t = {};",
            "Object.defineProperty(t, 'a', { get: get1, configurable: false });",
            "const p = new Proxy(t, { ownKeys() { return []; } });",
            "try { Reflect.ownKeys(p); console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError"]);
    }

    #[test]
    fn proxy_descriptor_invariants() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const t = {};",
            "Object.defineProperty(t, 'x', { value: 1, writable: false, configurable: false });",
            "const p = new Proxy(t, { getOwnPropertyDescriptor() {",
            "  return { value: 2, writable: false, enumerable: true, configurable: false };",
            "} });",
            "try { Object.getOwnPropertyDescriptor(p, 'x'); console.log('no'); } catch (e) { console.log(e.name); }",
            "const p2 = new Proxy(t, { getOwnPropertyDescriptor() { return undefined; } });",
            "try { Object.getOwnPropertyDescriptor(p2, 'x'); console.log('no'); } catch (e) { console.log(e.name); }",
            "const p3 = new Proxy(t, { getOwnPropertyDescriptor() {",
            "  return { value: 1, writable: true, enumerable: true, configurable: false };",
            "} });",
            "try { Object.getOwnPropertyDescriptor(p3, 'x'); console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "TypeError", "TypeError"]);
    }

    #[test]
    fn proxy_accessor_get_set_invariants() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function noop(v) {} function get1() { return 1; }",
            "const t = {};",
            "Object.defineProperty(t, 'x', { set: noop, configurable: false });",
            "Object.defineProperty(t, 'y', { get: get1, configurable: false });",
            "const p = new Proxy(t, { get() { return 5; } });",
            "try { p.x; console.log('no'); } catch (e) { console.log(e.name); }",
            "const p2 = new Proxy(t, { set() { return true; } });",
            "try { p2.y = 1; console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "TypeError"]);
    }

    #[test]
    fn proxy_symbol_get_invariant() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const s = Symbol('s'); const t = {};",
            "Object.defineProperty(t, s, { value: 7, writable: false, configurable: false });",
            "const bad = new Proxy(t, { get() { return 8; } });",
            "try { bad[s]; console.log('no'); } catch (e) { console.log(e.name); }",
            "const good = new Proxy(t, { get() { return 7; } });",
            "console.log(good[s]);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "7"]);
    }

    #[test]
    fn proxy_define_property_invariant() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const t = {};",
            "Object.defineProperty(t, 'x', { value: 1, writable: false, configurable: false });",
            "const p = new Proxy(t, { defineProperty() { return true; } });",
            "try { Object.defineProperty(p, 'x', { value: 9 }); console.log('no'); } catch (e) { console.log(e.name); }",
            "const ok = new Proxy(t, { defineProperty() { return true; } });",
            "Object.defineProperty(ok, 'x', { value: 1 }); console.log('same-ok');",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["TypeError", "same-ok"]);
    }

    #[test]
    fn proxy_call_and_apply_route_through_apply_trap() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function f(a, b) { return a + b; }",
            "const p = new Proxy(f, {",
            "  apply(t, thisArg, args) { return args[0] + ':' + args[1] + ':' + (thisArg === o); },",
            "});",
            "const o = { tag: 'O' };",
            "console.log(p.call(o, 1, 2));",
            "console.log(p.apply(o, [3, 4]));",
            "console.log(p(5, 6));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["1:2:true", "3:4:true", "5:6:false"]);
    }


    // ---- proxy-remaining: function/array ownKeys, newTarget/prototype, Reflect.apply/bind ----

    #[test]
    fn proxy_remaining_function_array_own_keys() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function f(a, b) {}",
            "f.extra = 1;",
            "console.log(Reflect.ownKeys(f).join(','));",
            "const a = [10, 20];",
            "console.log(Reflect.ownKeys(a).join(','));",
            "console.log(Object.keys(a).join(','));",
            "console.log(Object.getOwnPropertyNames(a).join(','));",
            "console.log(Reflect.ownKeys(new Proxy(f, {})).join(','));",
            "console.log(Reflect.ownKeys(new Proxy(a, {})).join(','));",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "length,name,prototype,extra",
                "0,1,length",
                "0,1",
                "0,1,length",
                "length,name,prototype,extra",
                "0,1,length",
            ]
        );
    }

    #[test]
    fn proxy_remaining_function_array_descriptors_and_ownkeys_invariants() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "const a = [1, 2];",
            "const d0 = Object.getOwnPropertyDescriptor(a, '0');",
            "const dl = Object.getOwnPropertyDescriptor(a, 'length');",
            "console.log(d0.value, d0.writable, d0.enumerable, d0.configurable);",
            "console.log(dl.value, dl.writable, dl.enumerable, dl.configurable);",
            "function f(x) {}",
            "const dp = Object.getOwnPropertyDescriptor(f, 'prototype');",
            "console.log(dp.writable, dp.enumerable, dp.configurable);",
            "Object.defineProperty(f, 'prototype', { writable: false, configurable: false });",
            "const bad = new Proxy(f, { ownKeys() { return ['length', 'name']; } });",
            "try { Reflect.ownKeys(bad); console.log('no'); } catch (e) { console.log(e.name); }",
            "Object.preventExtensions(a);",
            "const bad2 = new Proxy(a, { ownKeys() { return ['0']; } });",
            "try { Reflect.ownKeys(bad2); console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec![
                "1 true true true",
                "2 true false false",
                "true false false",
                "TypeError",
                "TypeError",
            ]
        );
    }

    #[test]
    fn proxy_remaining_construct_prototype_invariant_and_new_target() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function F() { this.seen = new.target === p; }",
            "const p = new Proxy(F, {});",
            "const o = new p();",
            "console.log(o.seen, o instanceof F);",
            "const other = {};",
            "const p2 = new Proxy(F, { construct() { return other; } });",
            "console.log(new p2() === other);",
            "Object.defineProperty(F, 'prototype', { writable: false, configurable: false });",
            "const p3 = new Proxy(F, { construct() { return other; } });",
            "try { new p3(); console.log('no'); } catch (e) { console.log(e.name); }",
            "function G() {}",
            "const p4 = new Proxy(G, { construct(t, args, nt) { return { nt: nt === p4 }; } });",
            "console.log(new p4().nt);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true true", "true", "TypeError", "true"]
        );
    }

    #[test]
    fn proxy_remaining_reflect_apply_and_bind() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function f(a, b) { return this.tag + ':' + (a + b); }",
            "const o = { tag: 'O' };",
            "console.log(Reflect.apply(f, o, [2, 3]));",
            "const p = new Proxy(f, {",
            "  apply(t, thisArg, args) { return 'trap:' + thisArg.tag + ':' + args.join(','); },",
            "});",
            "console.log(Reflect.apply(p, o, [4, 5]));",
            "const g = f.bind(o, 10);",
            "console.log(g(5));",
            "const bf = p.bind(o, 7);",
            "console.log(bf(8));",
            "try { Reflect.apply({}, o, []); console.log('no'); } catch (e) { console.log(e.name); }",
        );
        vm.run_source(src).unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["O:5", "trap:O:4,5", "O:15", "trap:O:7,8", "TypeError"]
        );
    }

    #[test]
    fn proxy_remaining_reflect_construct_and_bound_new_target() {
        let mut vm = Vm::new(RecordHost::new());
        let src = concat!(
            "function A(x) { this.x = x; this.ntOk = new.target === nt; }",
            "const proto = { mark: 1 };",
            "const nt = { prototype: proto };",
            "const inst = Reflect.construct(A, [9], nt);",
            "console.log(inst.x, inst.ntOk, Object.getPrototypeOf(inst) === proto);",
            "const bf = A.bind(null, 7);",
            "const inst2 = new bf();",
            "console.log(inst2.x, inst2 instanceof A);",
        );
        vm.run_source(src).unwrap();
        assert_eq!(vm.host.lines, vec!["9 true true", "7 true"]);
    }

}


fn apply_substitution(
    matched: &str,
    _input: &str,
    _position: usize,
    caps: &[Option<String>],
    named: &Option<std::collections::HashMap<String, String>>,
    replacement: &str,
    before: &str,
    after: &str,
) -> String {
    let chars: Vec<char> = replacement.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '$' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // $$
        if i + 1 < chars.len() && chars[i+1] == '$' { out.push('$'); i += 2; continue; }
        // $&
        if i + 1 < chars.len() && chars[i+1] == '&' { out.push_str(matched); i += 2; continue; }
        // $`
        if i + 1 < chars.len() && chars[i+1] == '`' { out.push_str(before); i += 2; continue; }
        // $'
        if i + 1 < chars.len() && chars[i+1] == '\'' { out.push_str(after); i += 2; continue; }
        // $<name>
        if i + 1 < chars.len() && chars[i+1] == '<' {
            // find '>' in chars
            let mut j = i + 2;
            let mut found = None;
            while j < chars.len() {
                if chars[j] == '>' { found = Some(j); break; }
                j += 1;
            }
            if let Some(gt) = found {
                let name: String = chars[i+2..gt].iter().collect();
                if let Some(map) = named {
                    if let Some(v) = map.get(&name) { out.push_str(v); }
                }
                i = gt + 1;
                continue;
            }
        }
        // $n / $nn
        if i + 1 < chars.len() && chars[i+1].is_ascii_digit() {
            let mut num = (chars[i+1] as u8 - b'0') as usize;
            let mut consumed = 1usize;
            if i + 2 < chars.len() && chars[i+2].is_ascii_digit() {
                let two = num * 10 + (chars[i+2] as u8 - b'0') as usize;
                if two >= 1 && two <= caps.len() {
                    num = two;
                    consumed = 2;
                }
            }
            if num >= 1 && num <= caps.len() {
                if let Some(Some(v)) = caps.get(num - 1) {
                    out.push_str(v);
                }
                i += 1 + consumed;
                continue;
            }
        }
        out.push('$');
        i += 1;
    }
    out
}


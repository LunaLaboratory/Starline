# Bang! SPEC (草案 v0.1)

- 状態: 章立てのみ。Phase 1以降で各章を実裝準拠に埋める。
- 作成: 2026/10/05/(utc)/17/30/00 [natsune]

## 1. 概要・実行モデル

- Bang! = JS/TSランタイム。Rustエンジン + Go Host。C ABIで同一プロセス接続。
- パイプライン: JS/TSソース → 既存crateによるparse → Bang内部AST → バイトコード → VM実行 → 組み込みJS API → (必要に応じHost ABI経由でGo Host)。

## 2. 字句・構文 (lexer/parser)

- 既存crate (oxc優先) で構文解析。Bang内部ASTへ変換する変換層を定義。
- エラーは位置情報つきで報告。

## 3. AST (Bang内部表現)

- ノード設計方針: oxc/swc ASTから構文情報を抽出し、VMが扱いやすい形に正規化 (位置情報・スコープ情報付与)。
- 方言差分 (JSX等) は対象外とする。

## 4. バイトコード・命令セット

- 形式: 関数ごとに命令列 (`Rc<Vec<Op>>`)。定数プール・ローカル数配列は未導入 (値をスタックに積む方式)。
- 実装済み命令 (2026/10/06, `src/vm.rs` の `Op`):
  - 値 push: `ConstNumber` / `ConstString` / `ConstBool` / `ConstNull` / `ConstUndefined`
  - 変数: `LoadVar` / `StoreVar` (探索順 = フレーム env → レキシカル親スコープ → グローバル)
  - 算術・比較: `Add` / `Sub` / `Mul` / `Div` / `Rem` / `Eq` / `Ne` / `Lt` / `Gt` / `Le` / `Ge` / `StrictEq` / `StrictNe`
  - 複合代入: `Bin(op)` (文字列連結対応の `+` 等) / `Compound(op)` (obj と key を読んで書く・添字の二重評価を避ける)
  - 制御: `Jump` / `JumpIfFalse` / `JumpIfTrue` / `JumpIfFalseKeep` / `JumpIfTrueKeep` / `Return` / `Pop` / `Halt`
  - 例外: `PushHandler(ip)` / `PopHandler` / `Throw` (フレームごとにハンドラ列を持ち、例外時はスタック位置を巻き戻してcatch本文へ)
  - for-in: `ForInInit` / `ForInNext` / `ForInEnd` (反復子はVM側のスタックで保持)
  - オブジェクト・配列: `Peek` / `PushKey` / `SetProp` / `SetIndex` / `GetIndex` / `NewArray` / `NewObject` / `Concat`
  - 分割代入: `DupIfUndefined` / `GetIndexDirect` / `ToStringTop`
  - 単項・比較: `Not` / `Neg` / `Typeof` / `Le` / `Ge` / `StrictEq` / `StrictNe`
  - 呼出: `GetProp` / `GetMethod` / `GetMethodIndex` / `Call` / `CallMethod` / `MakeFunction` (組み込みメソッドは `Value::Method` でレシーバ保持)
  - コンストラクタ: `New(nargs)` / `LoadThis` (`this` は env 束縛、無ければ globalThis)
  - 完了値: `SetCompletion` / `ClearCompletion` / `RequireCompletion` / `SaveCompletion` / `RestoreCompletion` / `PushCompletion` (§5.5)
  - 反復子: `ForOfInit` / `ForOfNext` / `ForOfEnd` / `GetIterNext` / `MakeIter`
- 未実装命令 (将来): ローカル直接アクセス、定数プール、switch/ジャンプ表、async/await、モジュール解決。
- 値表現: `Value` = Undefined/Null/Bool/Number/Str(ヒープidx)/Obj(ヒープidx)/Arr(ヒープidx)/Func(ヒープidx)/Builtin/Method/StrHost。`StrHost` は Host ABI 境界とリテラルキー生成専用 (GC管理外)。

## 5. VM

- 値スタック + フレームスタック。フレームは 命令列・IP・ローカル環境・レキシカル親スコープ連鎖 を持つ。
- クロージャは生成時点のスコープ連鎖 (innermost → globals) を `Rc<RefCell<HashMap>>` で捕捉する。
- 変数代入 (`Op::StoreVar`) は最も内側の環境から束縛を探し、**見つかった環境を更新** する
  (外側スコープの変数に関数内から代入したとき影の束縛を作らない)。どこにも無ければ
  現在のフレームの環境に作る。
- 関数呼出は引数数を検証し不一致はエラー。`return` はスタック値を呼出元へ返す。
- `this` 束縛: メソッド呼出 (`o.m()` / `o[k]()`) は `Op::GetMethod`/`Op::GetMethodIndex` +
  `Op::CallMethod` で receiver を `this` にする。`f.call(thisArg, ...)` / `f.apply(thisArg, arr)`
  は `Builtin::FuncCall`/`FuncApply` (do_call が特別扱い) で同じ束縛を行う。
- 分割代入のメンバ代入先 (`[o.p] = v`) の一時退避は `Frame.scratch: HashMap<usize, Value>`
  (`Op::Stash`/`Op::Unstash`)。コンパイラは順序どおり一意なスロット番号を割り当てる。
- 未実装: arguments、Promise/microtask ジョブキュー。
- 比較演算: 文字列は `Str`/`StrHost` の表現差を吸収して内容比較する (`str_content`)。
  `==`/`!=` は null/undefined 規則 (互いに等しく他とは等しくない)・
  数値/真偽値/文字列の数値化・オブジェクト同一性を実装 (ToPrimitive は未対応の近似)。
  `<` `>` `<=` `>=` は両方が文字列なら辞書順、それ以外は数値化して比べる。
- 関数本体を最後まで実行した関数は `undefined` を返す (末尾で `ConstUndefined` +
  `Return`。スタックはフレーム間で共有されるため、値無しの `Return` は禁止)。
- `switch` の低級化: 各 case を `Peek` + 比較し、一致したら判定式を `Pop` して本文へ
  `Jump` する (本文入口では Pop しない)。節の本文はソース順に並べるので、
  fallthrough も default の位置も仕様どおりになる。switch 内の `continue` は
  外側のループへ委譲する (反復ではないので自前では束ねない)。

## 5.5 完了値 (completion value)

`eval` の戻り値と、`eval` 内のブロック値のため、StatementList の完了値を追跡する。

- `Vm.completion: Option<Value>` が「直近の完了値」。式文・代入文は
  `Op::SetCompletion` で値を記録し (`None` は「空」)、空文・宣言文・関数宣言は
  変更しない。空のままなら `undefined` として扱う。
- `if` / `switch` / `while` / `do-while` / `for` / `for-in` / `for-of` / `try` は
  入口で `Op::ClearCompletion`、出口で `Op::RequireCompletion`
  (空なら undefined に確定) を出す。仕様の `UpdateEmpty(x, undefined)` に相当し、
  **直前の文の値を引き継がない** (`1; if (false) {}` は `undefined`)。
- ブロック・空文・宣言文は値を持たないので直前の値をそのまま残す
  (`1; {}` は `1`)。
- `finally` 本体の値は捨てる (`try { 7; } finally { 8; }` は `7`)。
  `Op::SaveCompletion` / `Op::RestoreCompletion` で退避・復元し、
  例外で中断した分は handler が記録した退避深さまで巻き戻す。
- `break` / `continue` が `finally` を経由するときは仕様どおり値が空になるため、
  `Op::ClearCompletion` + `Op::RequireCompletion` で undefined に確定する。
- `eval` は実行前に `completion` を消し、末尾に `Op::PushCompletion` を追加して
  値を積む (文リストの完了値 = 最後の式文・代入文の値)。
- 近似: 完了値は VM 全体で1つ (フレーム/generator ごとではない)。
  `completion_stack` も VM 全体で1つ。

## 6. オブジェクトモデル

- プロトタイプ連鎖 (実装済・近似): オブジェクトは任意フィールド `__proto__` を持つ。
  関数の `prototype` は VM 側表 `fn_protos` (関数のヒープ idx → オブジェクト)、
  `Object.prototype`/`Array.prototype`/`Error.prototype` 等は `builtin_protos` に保持する。
  `__proto__` を持たないオブジェクトは `Object.prototype` を暗黙の親とし、
  配列リテラルは `Array.prototype` を暗黙の親とする。
- プロパティ参照は `get_member` がチェーンを辿る。未知のプロパティは `undefined`。
  nullish への参照は catch 可能な `TypeError` (`get_member_checked`)。
- `instanceof` は `F.prototype` から `__proto__` を辿って一致を判定する。
- 組込みコンストラクタ: `Error` 系と `Number`/`String`/`Boolean` は `__call` を持つ
  「呼出可能オブジェクト」で、`new` は呼出に desugar される。`Array`/`Object` も
  `__call` を持ち `Array(n)`/`new Array(...)`/`Object(x)`/`new Object()` が使える
  (配列は `Value::Arr`、オブジェクトは `Value::Obj` をそのまま返す近似)。
- 近似: `new Number(x)` / `new String(x)` / `new Boolean(x)` はラッパー
  オブジェクトではなくプリミティブを返す (`2 === new Number(2)` が真になってしまう)。
- `Error` 系は `__proto__` で `Error.prototype` に繋がり、`Error.prototype.toString` が
  `"Name: message"` (message が空なら名前のみ) を返す。
- 配列メソッド: `push`/`pop`/`join`/`indexOf`/`includes`/`concat` (concat は1段平坦化)。
  添字代入は範囲外なら undefined で埋めて伸ばす (穴は未対応)。
- 未実装: プロパティ記述子 (getter/setter)、Map/Set 等。

## 7. GC

- Mark-Sweep。JSValue全てをヒープ管理し、ルート (VMスタック/フレーム/グローバル/Handleテーブル) から到達性で回収。

## 8. Host ABI

- Rust→Host要求: `host.call(module, op, args)`。GoがOS機能へ変換。
- 渡却許可: primitive/string/bytes/handle/ID/error/structured data。JSオブジェクトはHandle。
- 初期ABI最小セット: fs.readFile/writeFile、process.argv/env、process.exit、http.fetch (後続)、console.log。

## 9. 組み込みJS API (Rust側実装)

- console・JSON・基本的Object/Array/String/Number等。Host呼出が必要なものはHost ABIへ。

## 10. モジュール・TS対応

- モジュール: CommonJS/ESMの方針を Phase 4で確定。
- TS (実装済): `parser::parse_ts` が TS構文を解析し、型を自前で消去してBang内部ASTへ変換する。
  - 消去対象: 型注釈 (変数/引数/戻り値)、`interface`、`type` alias、`as`、`satisfies`、非NULL `!`、`<T>expr` 型アサーション、`f<T>()` の型引数。
  - `enum`: 数値 member は自動採番 + 逆引き (value → name) を生成する。文字列 member は順引きのみ。
  - 未対応 (明示エラー): `namespace`/`module` 宣言、private フィールド、satisfies 以外の型演算。
  - 入口: C ABI `bang_run_ts` / Go CLI は拡張子 `.ts/.mts/.cts` で振り分け。

## 11. エラー・例外

- 構文エラー/実行時エラー/Hostエラーの分類。JS例外への変換規則。
- 実装済: `throw` と `try/catch/finally` (catch パラメータ任意)。捕捉されない例外は `Err` として返す。
- JS の意味論エラー (非関数呼出・非コンストラクタ `new`・不正なプロパティキー・
  `instanceof` の右辺・nullish のプロパティ参照) は Rust の `Err` ではなく
  catch 可能な JS 例外 (`Vm.exception`) として投げる。try/catch で捕捉できる。
- Error 階層 (実装済): `Error` / `TypeError` / `RangeError` / `ReferenceError` /
  `SyntaxError` / `EvalError` / `URIError`。各コンストラクタは `__call` を持ち
  呼出・`new` の両方に対応する。プロトタイプは `Error.prototype` を親に持つため
  `new TypeError() instanceof Error` が真。`name` / `message` を持ち、
  文字列化は `Name: message`。
- 未実装: スタックトレース、AggregateError、cause。

## 12.5 Generator (`function*` / `yield` / `yield*`)

### 表現

- AST: `Stmt::Function { is_generator: bool }`、`Expr::Function { is_generator }`、
  `Expr::Yield { value: Option<Box<Expr>>, delegate: bool }`
- バイトコード: `MakeFunction { is_generator }` / `Op::Yield` / `Op::LoadSent` / `Op::MakeIter`
- `Frame.gen_id: Option<u32>` で、「このフレームは generator 本体」を示す
- `GeneratorState { body: GenBody, args, frame, stack_seg, resume_frames, resume_stack,
  done, sent }` を `Vm.generators: HashMap<u32, GeneratorState>` で保持する。
  `GenBody` は `Func(Rc<FuncData>)` (generator 関数) と
  `Items { items, next }` (`yield*` が配列・文字列を委譲するときの内部反復子)

### 呼出と再開

- generator 関数を呼んでも本体は動かない。`call_generator` が generator オブジェクト
  (heap obj, フィールド `__gen` = 状態 id) を返す。
- generator オブジェクトの `.next()` は `Builtin::GeneratorNext` として実装。
  `generator_next` は `Option<Value>` を返し、
  - `Some(result)` = {value, done} を即座に積む (内部反復子・完了済み)
  - `None` = フレームを積んで再開するので、結果は後で積まれる
- 初回起動: 引数を束縛したフレームを積み、`resume_frames = frames.len()` /
  `resume_stack = stack.len()` を記録する (これが generator 作業領域の base)
- 再開: 保存してあったフレームと `stack_seg` を元の深さに戻して積む。
  `resume_stack` は毎回「今の呼出し側の深さ」に更新する (呼出し側の値を巻き込まないため)

### `Op::Yield`

1. yield の値を pop する
2. `resume_stack` 以降 (generator 作業領域) を `stack_seg` に退避する
3. 現在フレームを clone して保存 (ip は yield 命令の次を指している)
4. `resume_frames` までフレームを pop し、呼出し側の継続へ戻る
5. `{value, done:false}` を呼出し側のスタック位置 (base) に積む

### `.next(v)` と `yield` 式の値

- `generator_next` は引数 `v` を `GeneratorState.sent` に保存する
- `Op::LoadSent` が `sent` を積む。`yield expr` は `expr; Yield; LoadSent` に
  コンパイルされるので、`const a = yield 1;` の `a` には `next(v)` の `v` が入る
- (未渡し・初回は `undefined`)

### `yield*`

- `compile_yield_star` が while ループに展開する。一時変数名は
  `%yd<seq>$it` / `%yd<seq>$res` (利用者が書けない `%` 接頭辞 + 単調増加連番)。
  `YIELD_SEQ` は AtomicUsize なので eval の再入でも衝突しない
  ```text
  %it = it;                        // MakeIter で配列/文字列は内部反復子に包む
  while (true) {
    %res = %it.next();
    if (%res.done) break;
    yield %res.value;              // 渡された値は捨てる (一方向委譲)
  }
  -> %res.value                    // yield* 式の値は反復子の戻り値
  ```
- 内部反_iterator (`GenBody::Items`) は `next` を進めるだけでフレームを持たないので
  即座に結果を返せる

### 完了

- `Op::Return` は `gen_id` があるフレームでは、`resume_stack` より上に値が無ければ
  `undefined` を戻り値にする (通常関数は codegen がちょうど1値を残すので pop する)
- generator 完了時に `{value: <戻り値>, done: true}` を積み、`done = true` にする
- 完了後の `next()` は何度でも `{value: undefined, done: true}`

### GC

- 中断中 generator は `frame.env` / `frame.parents` / `stack_seg` / `args` / `sent` を
  ルートとしてマークする (`Vm::gc`)

### 既知の制限

- for-of で generator を反復できる (配列・文字列と同じ先行評価なので
  無限 generator は停止しない)。`iterate_values` → `drain_generator` →
  `gen_step` (`step_all` で yield/return まで実行) の順に駆動する
- `Symbol.iterator` を持つ独自オブジェクトの for-of は未対応。反復先は
  配列・文字列・オブジェクト (値の列挙)・generator のみ。`Function.prototype.call`
  も無いので、ユーザ定義 iterator は呼べない
- `generator.prototype.throw` / `return` は未実装
- `yield*` は一方向 (委譲先へ送った値は捨てる)
- generator 実行中に同じ generator を再呼出しするとエラー (再入不可)

## 12. Test262

- 段階導入。Phase 1から構文系 subset、Phase 2で言語機能、Phase 4でES2022全体。
- 結果は `.agents/temp` ではなく `projects/software/bang-runtime/test262-log.md` に記録。
- harness 方針: 上流 harness をそのまま実行せず、frontmatter の `includes:` に応じた
  生成プリュード (`src/test262_harness.rs`) を前置し、Rust 組込み
  (`Vm::install_test262`、`run_file --test262`) と合わせて代替する。
  - 対応 include: `assert.js` / `sta.js` / `compareArray.js` / `propertyHelper.js` /
    `detachArrayBuffer.js`。未知の include は skip。
  - `assert(x)` / `sameValue` (SameValue: NaN同値・+0/-0区別) / `strictEqual` /
    `notSameValue` / `compareArray` (array-like 対応) を実装。
  - `assert.throws` / `compareArray` グローバル / property helper 群は生成プリュードの
    JS 関数として提供 (try/catch と descriptor プリミティブのみを使用)。
  - `$262` (`global` / `createRealm` / `evalScript` / `detachArrayBuffer`) は Test262
    専用組込みとして導入。通常実行のグローバルは汚染しない。
  - `new Test262Error(msg)` は呼出に desugar する (一般の `new` は未実装)。\n- 最新ベースライン (2026/10/16): pass 997 / fail 238 / skip 485\n  (projects/software/bang-runtime/test262-log.md)。
  - `createRealm` は浅い realm (同一 intrinsic 参照) であり、realm 固有 identity を
    要求するテスト・完全な detach 動作・module/async フラグは未対応。
  - 詳細は `reports/test262-harness.md`。
- frontmatter (/*--- ... ---*/) は正規に解析する。negative は phase にかかわらず
  エラー期待 (近似)。各テストは `timeout 10` で打切る。

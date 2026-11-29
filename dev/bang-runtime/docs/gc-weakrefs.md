# GC / WeakRef / FinalizationRegistry (gc-weakrefs)

Branch `gc-weakrefs`, base `7cc1de63`. Rust 側だけで完結し、Host ABI は使わない。

## 1. WeakMap の ephemeron 意味論

以前は WeakMap のすべての value を無条件に GC ルートとしていたため、

- key が死んでも value (と value から参照される key) が生き残る
- `wm.set(key, { back: key })` のような循環で key が永続する

という問題があった。新しい `Vm::gc` は 2 段階:

1. 通常ルート (スタック / frame env / globals / side tables / Promise / マイクロタスク等) をマーク。
2. **ephemeron 固定点**: `is_marked(key)` のエントリの value だけをマークし、
   新たに到達可能になった key があれば再帰的に処理する。value → key の循環は
   key を生かさない。WeakMap / WeakSet のキー自体はルートに加えない。

FinalizationRegistry の holdings は登録中は強参照 (cleanup に渡すため固定点でマーク)。
target は弱参照のままで、`holdings` が target を指していなければ回収される。

## 2. ルート追跡の追加

以前ルートに含まれていなかった VM 内部テーブルを追加した:

- `exception` / `caught_stack` / `last_uncaught`
- `microtasks` (Then / Resume / Bridge / Thenable / Finally / FinallyPropagate)
- `promises` (status value / obj / reactions の callback)
- `template_objects` / `template_raw` / `module_namespaces` / `reg_exp_indices_groups`
- `func_super` / `func_home` / `func_props` / `func_accessors` /
  `func_instance_fields` / `func_private_elements`
- `module_exports` の `EnvRef` (live binding)
- `finalization_jobs` の holdings

回収済み idx の再利用対策として、関数 key の side table と `template_raw` を
sweep 後に掃除する。

## 3. WeakRef

```js
const wr = new WeakRef({ id: 1 });
wr.deref();       // 生存中は object、回収後は undefined
new WeakRef(1);   // TypeError
```

- `weakref_targets: HashMap<owner_idx, Option<target_idx>>`。
- target は弱参照。`deref()` は `Heap::is_live_idx` で確認してから
  `Heap::value_at_idx` で復元する。
- target 回収後も owner のエントリは残し `None` に落とす
  (残さないと `wr.deref` 自体が undefined になる)。
- owner 回収時にエントリを削除 (idx 再利用対策)。

## 4. FinalizationRegistry

```js
const fr = new FinalizationRegistry(holdings => console.log(holdings));
fr.register(target, "payload", token);
fr.unregister(token);   // bool
fr.cleanupSome();       // 保留ジョブを実行
```

- cleanup callback は registry object の `__cleanup` フィールドに保持し、
  registry が到達可能なら通常どおりマークされる。
- target が回収されると sweep 後に `finalization_jobs` へ
  `(registry, holdings)` を積む。ジョブの holdings もルートに加える。
- 実行は `run_with_strict` / `run_top_level_async` のマイクロタスク後、
  または明示的な `vm.drain_finalization()` / `cleanupSome()`。
  GC 中に JS callback を呼ばないため再入に安全。
- unregister token も弱参照。回収済みなら `None` に落とす。

## 5. generator のリテンション

完了済み (`done == true`) の generator state が `Rc<FuncData>` と
キャプチャ環境を保持し続ける問題 (gc-r3-audit §3) を修正。GC 後に
`body` / `frame` / `args` / `stack_seg` / `this` / `home` / `sent` /
`pending_*` をクリアする。`generators` 自体は `__gen` id から参照される
ため残す ( `.next()` が "unknown generator" にならないように ) 。

## 6. 既知の制約

- `WeakRef` の target は object / array / function / proxy のみ (仕様どおり)。
  `Symbol` / private name 等の内部値は対象外。
- `FinalizationRegistry` の cleanup は非同期ジョブとしてまとめて処理され、
  cleanup 内の例外は無視する (呼出し元へ伝播しない)。
- cleanup が走る正確なタイミングは V8 等の実装と異なる (マイクロタスク後)。
- ヒープは依然として idx を再利用するため、新規 side table は sweep 後に
  掃除する。既存の全 side table を網羅したわけではない。

## 7. テスト

- `tests/weakrefs_gc.rs`: WeakRef / FinalizationRegistry / ephemeron /
  ルート追跡 / ストレス (8 件)
- `src/gc.rs` unit: `is_marked` / `value_at_idx` (1 件)
- `tests/gc_stress.rs`: 既存 5 件 (回帰確認)

ビルドは低メモリ設定 (`CARGO_TARGET_DIR` を専用 E: パス、
`CARGO_BUILD_JOBS=1`、`CARGO_INCREMENTAL=0`、`CARGO_PROFILE_DEV_DEBUG=0`)。

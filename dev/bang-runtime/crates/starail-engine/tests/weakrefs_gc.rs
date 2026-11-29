use starail_engine::vm::RecordHost;
use starail_engine::Vm;

fn vm() -> Vm<RecordHost> {
    Vm::new(RecordHost::new())
}

#[test]
fn weakref_deref_tracks_target_liveness() {
    let mut vm = vm();
    vm.run_source(
        r#"
        globalThis.target = { id: 7 };
        globalThis.wr = new WeakRef(globalThis.target);
        console.log(wr.deref().id);
        globalThis.target = null;
        "#,
    )
    .unwrap();
    // WeakRef は target を生かさない。
    vm.gc();
    vm.run_source("console.log(wr.deref() === undefined);").unwrap();
    assert_eq!(vm.host().lines, vec!["7", "true"]);
}

#[test]
fn weakref_rejects_non_object_target() {
    let mut vm = vm();
    let err = vm.run_source("new WeakRef(1);").unwrap_err();
    assert!(err.contains("WeakRef target must be an object"), "{err}");
}

#[test]
fn weakmap_is_ephemeron_even_with_value_to_key_cycle() {
    let mut vm = vm();
    vm.run_source(
        r#"
        globalThis.wm = new WeakMap();
        (function () {
            let key = { k: 1 };
            // value → key の循環があっても、key は WeakMap の外から到達可能でない限り回収される。
            let value = { v: 2, back: key };
            wm.set(key, value);
            globalThis.wr = new WeakRef(key);
        })();
        console.log(wr.deref() !== undefined);
        "#,
    )
    .unwrap();
    let before = vm.heap_live();
    vm.gc();
    vm.run_source("console.log(wr.deref() === undefined);").unwrap();
    assert_eq!(vm.host().lines, vec!["true", "true"]);
    assert!(vm.heap_live() < before, "heap should shrink: {before} -> {}", vm.heap_live());
}

#[test]
fn weakmap_live_key_keeps_value_alive() {
    let mut vm = vm();
    vm.run_source(
        r#"
        globalThis.wm = new WeakMap();
        globalThis.key = {};
        wm.set(key, { value: 99 });
        "#,
    )
    .unwrap();
    vm.gc();
    vm.run_source("console.log(wm.get(key).value);").unwrap();
    assert_eq!(vm.host().lines, vec!["99"]);
}

#[test]
fn finalization_registry_runs_cleanup_after_target_collection() {
    let mut vm = vm();
    vm.run_source(
        r#"
        globalThis.seen = [];
        globalThis.fr = new FinalizationRegistry(function (holdings) { seen.push(holdings); });
        (function () {
            let target = { tag: "gone" };
            fr.register(target, "holdings-1");
        })();
        "#,
    )
    .unwrap();
    vm.gc();
    vm.drain_finalization().unwrap();
    vm.run_source("console.log(seen.length, seen[0]);").unwrap();
    assert_eq!(vm.host().lines, vec!["1 holdings-1"]);
}

#[test]
fn finalization_registry_unregister_and_token_lifecycle() {
    let mut vm = vm();
    vm.run_source(
        r#"
        globalThis.seen = [];
        globalThis.fr = new FinalizationRegistry(function (h) { seen.push(h); });
        (function () {
            let t1 = {}, t2 = {}, token = {};
            fr.register(t1, "one", token);
            fr.register(t2, "two");
            console.log(fr.unregister(token));
            console.log(fr.unregister({}));
        })();
        "#,
    )
    .unwrap();
    assert_eq!(vm.host().lines, vec!["true", "false"]);
    vm.gc();
    vm.drain_finalization().unwrap();
    vm.run_source("console.log(seen.length, seen[0]);").unwrap();
    assert_eq!(vm.host().lines, vec!["true", "false", "1 two"]);
}

#[test]
fn promise_reaction_callback_survives_gc() {
    let mut vm = vm();
    vm.run_source(
        r#"
        globalThis.resolve = null;
        globalThis.p = new Promise(function (res) { resolve = res; });
        let obj = { n: 5 };
        p.then(function (v) { console.log("cb", obj.n, v); });
        "#,
    )
    .unwrap();
    // then の callback は promises side table にしか無い。ルートに含まれなければ回収される。
    vm.gc();
    vm.run_source("resolve(9);").unwrap();
    assert_eq!(vm.host().lines, vec!["cb 5 9"]);
}

#[test]
fn gc_stress_with_many_weakrefs_and_registrations() {
    let mut vm = vm();
    vm.run_source(
        r#"
        globalThis.wm = new WeakMap();
        globalThis.fr = new FinalizationRegistry(function (h) {});
        globalThis.keep = [];
        for (let i = 0; i < 300; i++) {
            let key = { i: i };
            let value = { back: key };
            wm.set(key, value);
            new WeakRef(key);
            fr.register(key, i);
            if (i % 10 === 0) keep.push(key);
        }
        "#,
    )
    .unwrap();
    for _ in 0..5 {
        vm.gc();
        vm.drain_finalization().unwrap();
    }
    // 生き残るキーは keep の 30 個だけ。繰り返し GC しても壊れないこと。
    vm.run_source(
        r#"
        let count = 0;
        for (let k of keep) if (wm.has(k)) count++;
        console.log(count);
        "#,
    )
    .unwrap();
    assert_eq!(vm.host().lines, vec!["30"]);
}

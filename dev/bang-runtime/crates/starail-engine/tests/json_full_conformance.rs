//! JSON.parse / JSON.stringify の ES 準拠テスト (公開 API 経由)。
use starail_engine::vm::{RecordHost, Vm};

fn run(src: &str) -> Vec<String> {
    let mut vm = Vm::new(RecordHost::new());
    vm.run_source(src).expect("source should run");
    vm.host().lines.clone()
}

#[test]
fn parse_reviver_is_bottom_up_and_can_transform_root() {
    let lines = run(
        r#"
        var v = JSON.parse('{"b":2,"a":{"c":3}}', function (k, x) {
          return typeof x === 'number' ? x + 1 : x;
        });
        console.log(JSON.stringify(v));
        "#,
    );
    assert_eq!(lines, vec![r#"{"b":3,"a":{"c":4}}"#]);
}

#[test]
fn parse_reviver_can_delete_properties() {
    let lines = run(
        r#"
        console.log(JSON.stringify(JSON.parse('{"a":1,"b":2}', function (k, x) {
          return k === 'a' ? undefined : x;
        })));
        "#,
    );
    assert_eq!(lines, vec![r#"{"b":2}"#]);
}

#[test]
fn stringify_replacer_array_ignores_bigint() {
    let lines = run(
        r#"
        console.log(JSON.stringify({a: 1}, [1n]));
        console.log(JSON.stringify({a: 1, b: 2}, ['b', 'a']));
        "#,
    );
    assert_eq!(lines, vec!["{}", r#"{"b":2,"a":1}"#]);
}

#[test]
fn stringify_supports_proxy_objects_arrays_and_tojson() {
    let lines = run(
        r#"
        console.log(JSON.stringify(new Proxy({a:1,b:2}, {
          ownKeys: function () { return ['b','a']; },
          get: function (t, k) { return t[k]; }
        })));
        console.log(JSON.stringify(new Proxy([1,2], {
          get: function (t, k) { return t[k]; }
        })));
        console.log(JSON.stringify(new Proxy({}, {
          get: function (t, k) { return k === 'toJSON' ? function () { return 7; } : undefined; }
        })));
        "#,
    );
    assert_eq!(lines, vec![r#"{"b":2,"a":1}"#, "[1,2]", "7"]);
}

#[test]
fn stringify_number_format_and_key_order_match_es() {
    let lines = run(
        r#"
        console.log(JSON.stringify(JSON.parse('{"b":1,"10":"x","2":"y","a":2,"1":"z"}')));
        console.log(JSON.stringify([-0, 1e21, 1e-7, NaN, Infinity]));
        "#,
    );
    assert_eq!(
        lines,
        vec![
            r#"{"1":"z","2":"y","10":"x","b":1,"a":2}"#,
            "[0,1e+21,1e-7,null,null]",
        ]
    );
}

#[test]
fn stringify_cycles_throw_but_shared_references_do_not() {
    let lines = run(
        r#"
        var a = [1]; a.push(a);
        try { JSON.stringify(a); } catch (e) { console.log(e.name); }
        var s = {x:1};
        console.log(JSON.stringify({p:s, q:s}));
        "#,
    );
    assert_eq!(lines, vec!["TypeError", r#"{"p":{"x":1},"q":{"x":1}}"#]);
}

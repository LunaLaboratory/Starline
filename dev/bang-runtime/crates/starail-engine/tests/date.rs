// Date / time builtins: constructor (call + construct), statics, getters,
// setters and string conversions (UTC host, no tz database).
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host};
use starail_engine::Vm;

struct CaptureHost {
    lines: Rc<RefCell<Vec<String>>>,
}

impl Host for CaptureHost {
    fn call(&mut self, _module: &str, _op: &str, args: &[Value]) -> Value {
        self.lines.borrow_mut().push(
            args.iter()
                .map(display_host_value)
                .collect::<Vec<_>>()
                .join(" "),
        );
        Value::Undefined
    }
}

fn run(src: &str) -> Vec<String> {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("実行エラー: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn constructor_call_and_construct() {
    let out = run(
        r#"
        console.log(typeof Date, typeof Date.now, typeof Date.parse, typeof Date.UTC);
        console.log(typeof Date(), typeof Date(0));
        const d = new Date(0);
        console.log(typeof d, d instanceof Date, d.getTime(), d.valueOf());
        console.log(new Date(NaN).getTime());
        console.log(Date.length, Date.name);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "function function function function",
            "string string",
            "object true 0 0",
            "NaN",
            "7 Date",
        ]
    );
}

#[test]
fn iso_and_string_conversions() {
    let out = run(
        r#"
        const d = new Date(Date.UTC(2015, 9, 21, 7, 28, 0, 0));
        console.log(d.toISOString());
        console.log(d.toUTCString());
        console.log(d.toGMTString());
        console.log(d.toDateString());
        console.log(d.toTimeString());
        console.log(d.toString());
        console.log(String(d));
        "#,
    );
    assert_eq!(
        out,
        vec![
            "2015-10-21T07:28:00.000Z",
            "Wed, 21 Oct 2015 07:28:00 GMT",
            "Wed, 21 Oct 2015 07:28:00 GMT",
            "Wed Oct 21 2015",
            "07:28:00 GMT+0000 (Coordinated Universal Time)",
            "Wed Oct 21 2015 07:28:00 GMT+0000 (Coordinated Universal Time)",
            "Wed Oct 21 2015 07:28:00 GMT+0000 (Coordinated Universal Time)",
        ]
    );
}

#[test]
fn getters_local_and_utc() {
    let out = run(
        r#"
        const d = new Date(Date.UTC(2020, 1, 29, 13, 45, 12, 345));
        console.log(d.getFullYear(), d.getMonth(), d.getDate(), d.getDay());
        console.log(d.getHours(), d.getMinutes(), d.getSeconds(), d.getMilliseconds());
        console.log(d.getTimezoneOffset());
        console.log(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate(), d.getUTCDay());
        console.log(d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds(), d.getUTCMilliseconds());
        "#,
    );
    assert_eq!(
        out,
        vec![
            "2020 1 29 6",
            "13 45 12 345",
            "0",
            "2020 1 29 6",
            "13 45 12 345",
        ]
    );
}

#[test]
fn local_setters() {
    let out = run(
        r#"
        const d = new Date(0);
        console.log(d.setFullYear(2021, 0, 2));
        console.log(d.toISOString());
        console.log(d.setMonth(2, 15));
        console.log(d.toISOString());
        console.log(d.setDate(20));
        console.log(d.toISOString());
        console.log(d.setHours(10, 20, 30, 40));
        console.log(d.toISOString());
        console.log(d.setMinutes(1, 2, 3));
        console.log(d.toISOString());
        console.log(d.setSeconds(4, 5));
        console.log(d.toISOString());
        console.log(d.setMilliseconds(6));
        console.log(d.toISOString());
        console.log(d.setTime(0));
        console.log(d.toISOString());
        "#,
    );
    assert_eq!(
        out,
        vec![
            "1609545600000",
            "2021-01-02T00:00:00.000Z",
            "1615766400000",
            "2021-03-15T00:00:00.000Z",
            "1616198400000",
            "2021-03-20T00:00:00.000Z",
            "1616235630040",
            "2021-03-20T10:20:30.040Z",
            "1616234462003",
            "2021-03-20T10:01:02.003Z",
            "1616234464005",
            "2021-03-20T10:01:04.005Z",
            "1616234464006",
            "2021-03-20T10:01:04.006Z",
            "0",
            "1970-01-01T00:00:00.000Z",
        ]
    );
}

#[test]
fn utc_setters() {
    let out = run(
        r#"
        const d = new Date(0);
        console.log(d.setUTCFullYear(2000, 0, 1));
        console.log(d.toISOString());
        console.log(d.setUTCHours(12, 30, 15, 500));
        console.log(d.toISOString());
        console.log(d.setUTCMonth(5));
        console.log(d.toISOString());
        console.log(d.setUTCDate(9));
        console.log(d.toISOString());
        "#,
    );
    assert_eq!(
        out,
        vec![
            "946684800000",
            "2000-01-01T00:00:00.000Z",
            "946729815500",
            "2000-01-01T12:30:15.500Z",
            "959862615500",
            "2000-06-01T12:30:15.500Z",
            "960553815500",
            "2000-06-09T12:30:15.500Z",
        ]
    );
}

#[test]
fn parse_and_utc_statics() {
    let out = run(
        r#"
        console.log(Date.parse("1970-01-01T00:00:00.000Z"));
        console.log(Date.parse("2015-10-21T07:28:00Z"));
        console.log(Date.parse("2015-10-21T07:28:00+01:00"));
        console.log(Date.parse("not a date"));
        console.log(Date.UTC(1970, 0, 1));
        console.log(Date.UTC(2020, 1, 29));
        console.log(Date.UTC(99, 0, 1));
        console.log(new Date(Date.UTC(2015, 9, 21, 7, 28, 0)).toISOString());
        console.log(new Date("2015-10-21T07:28:00Z").toISOString());
        "#,
    );
    assert_eq!(
        out,
        vec![
            "0",
            "1445412480000",
            "1445408880000",
            "NaN",
            "0",
            "1582934400000",
            "915148800000",
            "2015-10-21T07:28:00.000Z",
            "2015-10-21T07:28:00.000Z",
        ]
    );
}

#[test]
fn invalid_date_and_prototype() {
    let out = run(
        r#"
        const d = new Date(NaN);
        console.log(d.getTime(), d.getFullYear(), d.toISOString(), d.toString(), d.toJSON());
        console.log(d.setFullYear(2020));
        console.log(d.toISOString());
        console.log(typeof Date.prototype.getFullYear, typeof Date.prototype.toISOString);
        console.log(Date.prototype.getFullYear !== undefined, Date.prototype.constructor === Date);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "NaN NaN Invalid Date Invalid Date null",
            "1577836800000",
            "2020-01-01T00:00:00.000Z",
            "function function",
            "true true",
        ]
    );
}

#[test]
fn constructor_normalisation_and_copies() {
    let out = run(
        r#"
        console.log(new Date(2020, 1, 30).toISOString());
        console.log(new Date(2020, 12, 1).toISOString());
        console.log(new Date(99, 0, 1).toISOString());
        const d = new Date(1234567890000);
        console.log(new Date(d).getTime(), new Date(d) === d);
        console.log(new Date(null).getTime(), new Date(undefined).getTime());
        console.log(typeof Date.now(), Date.now() > 0);
        "#,
    );
    assert_eq!(
        out,
        vec![
            "2020-03-01T00:00:00.000Z",
            "2021-01-01T00:00:00.000Z",
            "1999-01-01T00:00:00.000Z",
            "1234567890000 false",
            "0 NaN",
            "number true",
        ]
    );
}

/// Date.prototype methods are stored as bare `Builtin::DateMethod` values in
/// the prototype. A regression in `get_member_recv` returned them unbound, so
/// calls escaped to the host ABI and produced `undefined`/empty output instead
/// of reaching `date_method`. Detaching a method must keep its receiver.
#[test]
fn date_methods_keep_their_receiver() {
    let out = run(
        r#"
        const d = new Date(1234567890123);
        const getTime = d.getTime;
        const toISOString = d.toISOString;
        console.log(getTime(), toISOString());
        const e = new Date(Date.UTC(2024, 0, 2, 3, 4, 5, 6));
        const getUTCDate = e.getUTCDate;
        console.log(getUTCDate(), e.getUTCMonth(), e.getUTCFullYear());
        "#,
    );
    assert_eq!(
        out,
        vec![
            "1234567890123 2009-02-13T23:31:30.123Z",
            "2 0 2024",
        ]
    );
}

/// Deterministic ES2022 time values: `TimeClip` bounds, `MakeDay` field
/// normalisation (including leap days and day zero), the 0..99 year remap and
/// the UTC host (local accessors mirror UTC ones).
#[test]
fn es2022_deterministic_edges() {
    let out = run(
        r#"
        console.log(new Date(8.64e15).getTime());
        console.log(new Date(8.64e15 + 1).getTime());
        console.log(new Date(-8.64e15).getTime());
        console.log(new Date(-8.64e15 - 1).getTime());
        console.log(new Date(2024, 1, 29).toISOString());
        console.log(new Date(2023, 1, 29).toISOString());
        console.log(Date.UTC(2020, 12, 0));
        console.log(new Date(-1, 0, 1).toISOString());
        const h = new Date(0);
        console.log(h.getTimezoneOffset(), h.getFullYear() === h.getUTCFullYear());
        "#,
    );
    assert_eq!(
        out,
        vec![
            "8640000000000000",
            "NaN",
            "-8640000000000000",
            "NaN",
            "2024-02-29T00:00:00.000Z",
            "2023-03-01T00:00:00.000Z",
            "1609372800000",
            "-000001-01-01T00:00:00.000Z",
            "0 true",
        ]
    );
}

/// ToNumber must only run for the arguments a method actually consumes, in
/// spec order. Getters/string conversions consume none; setters consume their
/// documented arity (missing later arguments use the current components
/// without coercion). Extra arguments must stay completely untouched.
#[test]
fn argument_coercion_order_and_arity() {
    let out = run(
        r#"
        const log = [];
        function probe(n) { return { valueOf() { log.push(n); return 1; } }; }
        const d = new Date(Date.UTC(2020, 0, 2, 3, 4, 5, 6));

        d.getTime(probe('getTime'));
        d.getUTCFullYear(probe('getUTCFullYear'));
        d.toISOString(probe('toISOString'));
        console.log(log.join(','));
        log.length = 0;

        d.setUTCFullYear(2021, probe('month'), probe('date'), probe('extra'));
        console.log(log.join(','));
        log.length = 0;

        d.setUTCHours(1, probe('min'), probe('sec'), probe('ms'), probe('extra'));
        console.log(log.join(','));
        log.length = 0;

        d.setUTCMinutes(2, probe('sec'), probe('ms'), probe('extra'));
        console.log(log.join(','));
        log.length = 0;

        d.setSeconds(3, probe('ms'), probe('extra'));
        console.log(log.join(','));
        log.length = 0;

        d.setTime(0, probe('extra'));
        console.log(log.join(','));
        "#,
    );
    assert_eq!(
        out,
        vec!["", "month,date", "min,sec,ms", "sec,ms", "ms", ""]
    );
}

/// `Date(value)` uses ToPrimitive with the "default" hint (custom
/// @@toPrimitive observes it); `Date.UTC()` requires a year argument.
#[test]
fn constructor_conversion_hint_and_utc_year() {
    let out = run(
        r#"
        const hints = [];
        const value = { [Symbol.toPrimitive](hint) { hints.push(hint); return 1234; } };
        console.log(new Date(value).getTime(), hints.join(','));
        console.log(Date.UTC());
        console.log(Date.UTC(undefined));
        console.log(Date.UTC(2020));
        "#,
    );
    assert_eq!(out, vec!["1234 default", "NaN", "NaN", "1577836800000"]);
}

/// The Date brand check runs before any argument coercion and rejects
/// look-alike receivers, while detached methods and explicit `.call` keep the
/// receiver that actually owns [[DateValue]].
#[test]
fn date_receiver_brand_check() {
    let out = run(
        r#"
        function caught(fn) { try { fn(); return 'ok'; } catch (e) { return e.name; } }
        const d = new Date(5);
        const lookalike = Object.create(Date.prototype);
        const detached = d.getTime;

        console.log(caught(() => Date.prototype.getTime.call({})));
        console.log(caught(() => lookalike.getTime()));
        console.log(caught(() => Date.prototype.getTime.call(undefined)));
        console.log(Date.prototype.getTime.call(d));
        console.log(detached.call(d));
        console.log(caught(() => detached.call({})));
        "#,
    );
    assert_eq!(
        out,
        vec!["TypeError", "TypeError", "TypeError", "5", "5", "TypeError"]
    );
}

/// TimeClip truncates fractional time values toward zero and still applies
/// the +/-8.64e15 bound through the setters.
#[test]
fn timeclip_fractional_and_setter_bounds() {
    let out = run(
        r#"
        console.log(new Date(1.9).getTime(), new Date(-1.9).getTime());
        console.log(Object.is(new Date(-0.5).getTime(), 0));
        const d = new Date(0);
        console.log(d.setTime(8.64e15 + 1), d.getTime());
        console.log(d.setTime(-8.64e15 - 1), d.getTime());
        "#,
    );
    assert_eq!(out, vec!["1 -1", "true", "NaN NaN", "NaN NaN"]);
}

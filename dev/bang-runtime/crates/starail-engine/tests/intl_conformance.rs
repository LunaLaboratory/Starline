// Intl 拡張サブセットの END-TO-END テスト。
// NumberFormat / DateTimeFormat / Collator のオプション、timeZone/calendar、
// supportedLocalesOf、prototype / descriptor 正确性を JS 経由で検証する。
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
        .unwrap_or_else(|e| panic!("execution error: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn number_format_options_currency_percent_grouping() {
    let out = run(
        "const nf = new Intl.NumberFormat('en-US', {minimumFractionDigits:2, maximumFractionDigits:2}); \
         console.log(nf.format(1234.5)); \
         const g = new Intl.NumberFormat('en-US', {useGrouping:false}); \
         console.log(g.format(1234567)); \
         const m2 = new Intl.NumberFormat('en-US', {useGrouping:'min2'}); \
         console.log(m2.format(1234), m2.format(123)); \
         const p = new Intl.NumberFormat('en-US', {style:'percent', maximumFractionDigits:1}); \
         console.log(p.format(0.1234)); \
         const c = new Intl.NumberFormat('en-US', {style:'currency', currency:'EUR', currencyDisplay:'symbol'}); \
         console.log(c.format(1234.5)); \
         const s = new Intl.NumberFormat('en-US', {signDisplay:'always'}); \
         console.log(s.format(5), s.format(-5)); \
         const e = new Intl.NumberFormat('en-US', {notation:'scientific', maximumFractionDigits:2}); \
         console.log(e.format(1234));",
    );
    assert_eq!(
        out,
        vec![
            "1,234.50",
            "1234567",
            "1,234 123",
            "12.3%",
            "€1,234.50",
            "+5 -5",
            "1.23E+3",
        ]
    );
}

#[test]
fn number_format_to_parts_and_resolved_options() {
    let out = run(
        "const nf = new Intl.NumberFormat('en-US', {style:'currency', currency:'USD'}); \
         console.log(nf.formatToParts(1234.5).map(p => p.type + ':' + p.value).join(',')); \
         const r = nf.resolvedOptions(); \
         console.log(r.currency, r.minimumFractionDigits, r.maximumFractionDigits, r.notation, r.numberingSystem); \
         const c = new Intl.NumberFormat('en-US', {style:'currency', currency:'JPY', currencyDisplay:'code', minimumFractionDigits:0, maximumFractionDigits:0}); \
         console.log(c.format(1234));",
    );
    assert_eq!(
        out,
        vec![
            "currency:USD ,integer:1,group:,,integer:234,decimal:.,fraction:50",
            "USD 2 2 standard latn",
            "JPY 1,234",
        ]
    );
}

#[test]
fn date_time_format_options_timezone_calendar() {
    let out = run(
        "const d = new Intl.DateTimeFormat('en-US', {year:'numeric', month:'2-digit', day:'2-digit', hour:'2-digit', minute:'2-digit', second:'2-digit', timeZone:'UTC'}); \
         console.log(d.format('2024-02-29T12:34:56Z')); \
         const t = new Intl.DateTimeFormat('en-US', {year:'numeric', month:'numeric', day:'numeric', hour:'numeric', timeZone:'Asia/Tokyo'}); \
         console.log(t.format('2024-02-29T12:34:56Z')); \
         const cal = new Intl.DateTimeFormat('ja-JP', {calendar:'japanese', timeZone:'UTC', year:'numeric'}); \
         const r = cal.resolvedOptions(); \
         console.log(r.calendar, r.timeZone, r.locale); \
         const s = new Intl.DateTimeFormat('en-US', {dateStyle:'short', timeZone:'UTC'}); \
         console.log(s.format('2024-02-29T12:34:56Z')); \
         const m = new Intl.DateTimeFormat('en-US', {year:'numeric', month:'long', day:'numeric', timeZone:'UTC'}); \
         console.log(m.format('2024-02-29T12:34:56Z'));",
    );
    assert_eq!(
        out,
        vec![
            "2024-02-29, 12:34:56",
            "2024-2-29, 21",
            "japanese UTC ja-JP",
            "2/29/24",
            "2024-February-29",
        ]
    );
}

#[test]
fn date_time_format_parts_and_dst() {
    let out = run(
        "const d = new Intl.DateTimeFormat('en-US', {year:'numeric', month:'numeric', day:'numeric', hour:'numeric', timeZone:'America/New_York'}); \
         console.log(d.format('2024-07-01T12:00:00Z')); \
         console.log(d.format('2024-01-01T12:00:00Z')); \
         const p = new Intl.DateTimeFormat('en-US', {year:'numeric', timeZone:'UTC'}); \
         console.log(p.formatToParts('2024-01-01T00:00:00Z').map(x => x.type).join(','));",
    );
    assert_eq!(
        out,
        vec!["2024-7-1, 8", "2024-1-1, 7", "year,literal,month,literal,day"]
    );
}

#[test]
fn collator_options_and_compare() {
    let out = run(
        "const c = new Intl.Collator('en', {sensitivity:'base', numeric:true, ignorePunctuation:true, usage:'search'}); \
         console.log(c.compare('a', 'A'), c.compare('item2', 'item10'), c.compare('a-b', 'ab')); \
         const r = c.resolvedOptions(); \
         console.log(r.ignorePunctuation, r.numeric, r.usage, r.collation, r.sensitivity); \
         const lower = new Intl.Collator('en', {sensitivity:'base', caseFirst:'lower'}); \
         console.log(lower.compare('a', 'A'), lower.compare('A', 'a'));",
    );
    assert_eq!(
        out,
        vec!["0 -1 0", "true true search default base", "-1 1"]
    );
}

#[test]
fn supported_locales_of_and_option_validation() {
    let out = run(
        "console.log(Intl.NumberFormat.supportedLocalesOf(['en-us', 'ja-jp', 'EN-us', '!!']).join(',')); \
         console.log(Intl.Collator.supportedLocalesOf().length); \
         try { new Intl.NumberFormat('en', {style:'currency'}); } catch (e) { console.log(e.name); } \
         try { new Intl.NumberFormat('en', {minimumFractionDigits:30}); } catch (e) { console.log(e.name); } \
         try { new Intl.DateTimeFormat('en', {timeZone:'Mars/Olympus'}); } catch (e) { console.log(e.name); } \
         try { new Intl.DateTimeFormat('en', {dateStyle:'short', year:'numeric'}); } catch (e) { console.log(e.name); }",
    );
    assert_eq!(
        out,
        vec!["en-US,ja-JP", "0", "TypeError", "RangeError", "RangeError", "TypeError"]
    );
}

#[test]
fn prototype_and_descriptor_correctness() {
    let out = run(
        "const C = Intl.NumberFormat; \
         const nf = new C('en-US'); \
         console.log(nf instanceof C, typeof nf.format, nf.format(1234.5)); \
         console.log(C.prototype.constructor === C, Object.getPrototypeOf(C.prototype) === Object.prototype); \
         const fd = Object.getOwnPropertyDescriptor(C.prototype, 'format'); \
         console.log(typeof fd.get, fd.set === undefined, fd.enumerable, fd.configurable); \
         const pd = Object.getOwnPropertyDescriptor(C, 'prototype'); \
         console.log(pd.writable, pd.enumerable, pd.configurable); \
         const rd = Object.getOwnPropertyDescriptor(C.prototype, 'resolvedOptions'); \
         console.log(typeof rd.value, rd.enumerable, rd.writable, rd.configurable); \
         console.log(typeof Intl.Collator.prototype.compare, typeof Intl.DateTimeFormat.prototype.formatToParts);",
    );
    assert_eq!(
        out,
        vec![
            "true function 1,234.5",
            "true true",
            "function true false true",
            "false false false",
            "function false true true",
            "function function",
        ]
    );
}

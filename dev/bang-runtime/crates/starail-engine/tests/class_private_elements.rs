// ES2022 class private elements の焦点テスト。
// instance / static の field・method・accessor、brand 检查 (#x in obj)、
// 前方エラー (重複・delete・宣言外)、継承、constructor 初期化順序を検証する。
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

fn assert_run(src: &str, expected: &[&str]) {
    let got = run(src);
    let exp: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    assert_eq!(got, exp, "\n--- source ---\n{src}");
}

fn rejects(src: &str) -> bool {
    let mut vm = Vm::new(CaptureHost { lines: Rc::new(RefCell::new(Vec::new())) });
    vm.run_source(src).is_err()
}

// ---- instance private fields ------------------------------------------------

#[test]
fn private_fields_are_per_instance_and_invisible_to_reflection() {
    assert_run(
        "class C { #v = 1; get(){ return this.#v } set(v){ this.#v = v } } \
         const a = new C(), b = new C(); \
         console.log(a.get(), b.get()); \
         a.set(9); \
         console.log(a.get(), b.get()); \
         console.log(Object.keys(a).length, JSON.stringify(a));",
        &["1 1", "9 1", "0 {}"],
    );
}

#[test]
fn field_initializers_run_in_source_order_across_public_and_private() {
    assert_run(
        "class C { #v = 7; f = this.#v; g = () => this.#v; } \
         const c = new C(); console.log(c.f, c.g());",
        &["7 7"],
    );
    // 前方の private を読むと brand がまだ無いので TypeError。
    assert_run(
        "class C { a = this.#b; #b = 2; } \
         try { new C(); console.log('NO-THROW') } catch (e) { console.log('THREW') }",
        &["THREW"],
    );
}

#[test]
fn compound_assignment_to_private_field() {
    assert_run(
        "class C { #x = 1; m(){ this.#x += 4; return this.#x } } \
         console.log(new C().m());",
        &["5"],
    );
}

// ---- private methods / accessors -------------------------------------------

#[test]
fn private_methods_use_the_receiver_and_can_be_called_from_initializers() {
    assert_run(
        "class C { #v = 3; #m(x){ return this.#v + x; } run(){ return this.#m(4); } } \
         console.log(new C().run()); \
         class D { v = this.#m(); #m(){ return 9 } } \
         console.log(new D().v);",
        &["7", "9"],
    );
}

#[test]
fn private_accessors_support_get_set_pairs_and_one_sided_errors() {
    assert_run(
        "class C { #v = 1; \
           get #p(){ return this.#v * 2 } \
           set #p(x){ this.#v = x } \
           get #g(){ return 1 } \
           set #s(v){} \
           run(){ this.#p = 5; return this.#p } \
           readG(){ return this.#g } writeG(){ this.#g = 2 } \
           readS(){ return this.#s } writeS(){ this.#s = 7 } \
         } \
         const c = new C(); console.log(c.readG(), c.run()); \
         for (const f of ['readS', 'writeG']) { \
           try { c[f](); console.log('NO-THROW') } catch (e) { console.log(e.name) } \
         } \
         console.log(c.writeS());",
        &["1 10", "TypeError", "TypeError", "undefined"],
    );
}

#[test]
fn private_methods_and_accessors_are_not_own_or_prototype_properties() {
    assert_run(
        "class C { #m(){} get #g(){ return 1 } } \
         const c = new C(); \
         console.log(Object.keys(c).length, Object.getOwnPropertyNames(c).length); \
         console.log(Object.getOwnPropertyNames(C.prototype).join(',')); \
         console.log('#m' in c, '#g' in c);",
        &["0 0", "constructor", "false false"],
    );
}

// ---- brand checks / private-in ---------------------------------------------

#[test]
fn private_in_is_a_brand_check_on_objects_only() {
    assert_run(
        "class C { #x = 1; has(o){ return #x in o } read(o){ return o.#x } } \
         const c = new C(); console.log(c.has(c), c.has({})); \
         for (const v of [1, null, undefined, 's']) { \
           try { c.has(v); console.log('NO-THROW') } catch (e) { console.log(e.name) } \
         } \
         try { c.read(1); console.log('NO-THROW') } catch (e) { console.log(e.name) }",
        &["true false", "TypeError", "TypeError", "TypeError", "TypeError", "TypeError"],
    );
}

#[test]
fn private_method_and_accessor_brands_match_field_brands() {
    assert_run(
        "class C { #m(){ return 1 } get #g(){ return 2 } \
           hasM(o){ return #m in o } hasG(o){ return #g in o } } \
         const c = new C(); console.log(c.hasM(c), c.hasM({}), c.hasG(c), c.hasG({}));",
        &["true false true false"],
    );
}

// ---- static private elements -----------------------------------------------

#[test]
fn static_private_field_method_and_accessor() {
    assert_run(
        "class C { static #n = 1; \
           static #m(){ return this.#n * 2 } \
           static get #p(){ return this.#n + 10 } \
           static set #p(v){ this.#n = v } \
           static run(){ this.#p = 5; \
             return [this.#n, this.#m(), this.#p, C.#n].join(',') } \
           static has(o){ return #n in o } \
         } \
         console.log(C.run(), C.has(C), C.has({}));",
        &["5,10,15,5 true false"],
    );
}

#[test]
fn static_private_field_initializer_can_read_static_private_state() {
    assert_run(
        "class C { static #n = 5; static v = this.#n; \
           static read(){ return C.v } } console.log(C.read());",
        &["5"],
    );
}

#[test]
fn static_private_elements_are_not_inherited() {
    assert_run(
        "class B { static #n = 1; static get(){ return B.#n } \
           static has(o){ return #n in o } } \
         class D extends B {} \
         console.log(B.get(), D.has(D), D.has(B), D.get());",
        &["1 false true 1"],
    );
}

#[test]
fn static_private_access_uses_lexical_scope_not_object_identity() {
    assert_run(
        "class C { static #n = 3; static read(){ const D = C; return D.#n } } \
         console.log(C.read());",
        &["3"],
    );
}

// ---- inheritance / constructor initialization ------------------------------

#[test]
fn derived_instances_carry_base_private_brands() {
    assert_run(
        "class B { #x = 1; get(){ return this.#x } has(o){ return #x in o } } \
         class D extends B { #y = 2; getY(){ return this.#y } } \
         const d = new D(); \
         console.log(d.get(), d.getY(), d.has(d), d.has(new B()));",
        &["1 2 true true"],
    );
}

#[test]
fn same_private_spelling_in_base_and_derived_is_distinct() {
    assert_run(
        "class B { #x = 1; get(){ return this.#x } } \
         class D extends B { #x = 2; get(){ return super.get() + this.#x } } \
         console.log(new D().get());",
        &["3"],
    );
}

#[test]
fn derived_private_fields_initialize_after_super() {
    assert_run(
        "class B { #b = 1; getB(){ return this.#b } \
           constructor(){ this.order = (this.#b === 1) } } \
         class D extends B { #d = this.getB() * 10; \
           constructor(){ super(); console.log(this.#d, this.order) } } \
         new D();",
        &["10 true"],
    );
}

#[test]
fn private_method_home_object_supports_super() {
    assert_run(
        "class B { m(){ return 'base' } } \
         class D extends B { #m(){ return super.m() + '!' } run(){ return this.#m() } } \
         console.log(new D().run());",
        &["base!"],
    );
}

// ---- scoping / early errors ------------------------------------------------

#[test]
fn nested_classes_have_independent_private_scopes() {
    assert_run(
        "class A { #x = 1; outer(){ \
           class B { #x = 2; inner(){ return this.#x } } \
           return [this.#x, new B().inner()] \
         } } \
         console.log(new A().outer().join(','));",
        &["1,2"],
    );
}

#[test]
fn computed_string_keys_do_not_collide_with_private_names() {
    assert_run(
        "const key = '#x'; \
         class C { [key] = 1; #x = 2; } \
         const c = new C(); \
         console.log(c['#x'], Object.keys(c).join(','));",
        &["1 #x"],
    );
}

#[test]
fn duplicate_private_declarations_are_early_errors() {
    for src in [
        "class C { #x; static #x; }",
        "class C { #x; #x; }",
        "class C { #x; #x(){} }",
        "class C { get #x(){ return 1 } get #x(){ return 2 } }",
        "class C { set #x(v){} set #x(v){} }",
    ] {
        assert!(rejects(src), "expected early error: {src}");
    }
    // getter + setter の組は合法。
    assert_run(
        "class C { #v = 1; get #x(){ return this.#v } set #x(v){ this.#v = v } \
           m(){ this.#x = 5; return this.#x } } console.log(new C().m());",
        &["5"],
    );
}

#[test]
fn undeclared_and_deleted_private_members_are_early_errors() {
    for src in [
        "const f = o => #x in o;",
        "const f = () => this.#x;",
        "class C { #x; m(o){ return delete o.#x } }",
        "class C { m(o){ return o.#zzz } }",
        "class C { #constructor(){} }",
        "class C { [#x] = 1 }",
    ] {
        assert!(rejects(src), "expected early error: {src}");
    }
}

// ---- strict / generator interaction (crash30-07) ----------------------------

#[test]
fn field_init_order_inside_generator_function() {
    assert_run(
        "function* g() { class C { #v = 7; f = this.#v; } yield new C().f; } \
         console.log(g().next().value);",
        &["7"],
    );
}

#[test]
fn nested_class_private_scope_inside_generator_method() {
    assert_run(
        "class A { #x = 1; *gen() { \
           class B { #y = 2; inner(){ return this.#y } } \
           yield new B().inner(); yield this.#x; \
         } } \
         var it = new A().gen(); \
         console.log(it.next().value, it.next().value);",
        &["2 1"],
    );
}

#[test]
fn nested_class_private_scope_inside_static_block() {
    assert_run(
        "class A { static #n = 4; \
           static { class B { #m = 5; get(){ return this.#m } } A.v = new B().get(); } \
           static read(){ return [A.v, A.#n].join(',') } \
         } console.log(A.read());",
        &["5,4"],
    );
}

#[test]
fn nested_class_private_scope_inside_strict_function() {
    assert_run(
        "'use strict'; \
         function f(){ class B { #x = 1; get(){ return this.#x } } return new B().get(); } \
         console.log(f());",
        &["1"],
    );
}

#[test]
fn derived_field_init_order_after_super_inside_generator() {
    assert_run(
        "function* g() { \
           class B { #b = 1; getB(){ return this.#b } } \
           class D extends B { #d = this.getB() * 10; \
             constructor(){ super(); console.log(this.#d) } } \
           new D(); yield 1; \
         } g().next();",
        &["10"],
    );
}

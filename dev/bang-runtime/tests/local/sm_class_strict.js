// class is implicitly strict (regression)
//> true
//> true
//> ReferenceError
class C {
  m() { return this; }
  n() { x = 1; return this; }
}
const c = new C();
const m = c.m;
console.log(m() === undefined);
console.log(m.call(null) === null);
try { c.n(); }
catch (e) { console.log(e.name); }

class C {
  #x = 1;
  has(obj) { return #x in obj; }
}
const c = new C();
console.log("same instance:", c.has(c));
console.log("other object:", c.has({}));
class D extends C {}
const d = new D();
console.log("subclass instance:", c.has(d));
// non-object throws TypeError
let caught = null;
try { c.has(null); } catch (e) { caught = e; }
console.log("threw TypeError:", caught !== null && caught.name === "TypeError");
// static block + private static field
class E {
  static #n = 0;
  static { this.#n = 7; }
  static get n() { return this.#n; }
  static has(obj) { return #n in obj; }
}
console.log("static block value:", E.n);
console.log("static brand same:", E.has(E));
console.log("static brand other:", E.has({}));
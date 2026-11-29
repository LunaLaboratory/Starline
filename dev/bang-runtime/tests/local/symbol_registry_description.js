// Symbol registry + description conformance.
//> alpha undefined
//> Symbol(alpha) Symbol()
//> true false
//> shared Symbol(shared)
//> shared undefined
const s = Symbol('alpha');
const empty = Symbol();
console.log(s.description, empty.description);
console.log(s.toString(), empty.toString());
const a = Symbol.for('shared');
const b = Symbol.for('shared');
console.log(a === b, a === Symbol('shared'));
console.log(a.description, a.toString());
console.log(Symbol.keyFor(a), Symbol.keyFor(s));

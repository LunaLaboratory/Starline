// Well-known symbols and Symbol.prototype conformance.
//> symbol Symbol.iterator
//> symbol Symbol.dispose
//> object true Symbol
//> Symbol
console.log(typeof Symbol.iterator, Symbol.iterator.description);
console.log(typeof Symbol.dispose, Symbol.dispose.description);
console.log(typeof Symbol.prototype, Symbol.prototype.constructor === Symbol, Symbol.prototype[Symbol.toStringTag]);
const s = Symbol('x');
console.log(s[Symbol.toStringTag]);

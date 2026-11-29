// Symbol protocol completion: descriptors, registry, isolation, species,
// asyncIterator / dispose keys, Object.assign / spread enumeration.
//> false false false true
//> true false true function
//> Symbol false false true
//> undefined
//> 42 Custom
//> visible
//> 2
//> true true true true
//> true 1
//> function false
//> d ad
//> 2 0
const d = Object.getOwnPropertyDescriptor(Symbol, 'iterator');
console.log(d.writable, d.enumerable, d.configurable, d.value === Symbol.iterator);
const f = Object.getOwnPropertyDescriptor(Symbol, 'for');
console.log(f.writable, f.enumerable, f.configurable, typeof f.value);
const t = Object.getOwnPropertyDescriptor(Symbol.prototype, Symbol.toStringTag);
console.log(t.value, t.writable, t.enumerable, t.configurable);
console.log(Symbol.keyFor(Symbol.asyncIterator));

const m = Symbol('m');
const o = { [m]() { return 42; }, get [Symbol.toStringTag]() { return 'Custom'; }, visible: 1 };
console.log(o[m](), o[Symbol.toStringTag]);
console.log(Object.keys(o).join(','));
console.log(Object.getOwnPropertySymbols(o).length);

const sp = Symbol.species;
const Custom = function (n) { this.n = n; };
function Maker(n) { this.n = n; }
Maker[sp] = Custom;
const sd = Object.getOwnPropertyDescriptor(Maker, sp);
console.log(sd.value === Custom, sd.writable, sd.enumerable, sd.configurable);
class Sub extends Maker { static get [sp]() { return Custom; } }
console.log(Sub[sp] === Custom, Object.getOwnPropertySymbols(Sub).length);

const ai = Symbol.asyncIterator, it = Symbol.iterator;
const iterable = {};
iterable[ai] = function () { return [5, 6][it](); };
console.log(typeof iterable[ai], iterable[ai] === undefined);
const dispose = Symbol.dispose, asyncDispose = Symbol.asyncDispose;
const resource = { [dispose]() { return 'd'; }, [asyncDispose]() { return 'ad'; } };
console.log(resource[dispose](), resource[asyncDispose]());
console.log(Object.getOwnPropertySymbols(resource).length, Object.keys(resource).length);

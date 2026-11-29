// Symbol property keys must not leak into string-key enumeration.
//> visible
//> visible
//> 2
//> {"visible":3}
//> true true 1
//> 1 undefined 1 undefined
const s = Symbol('k');
const hidden = Symbol('hidden');
const o = {};
o[s] = 1;
Object.defineProperty(o, hidden, {value: 2, enumerable: false});
o.visible = 3;
console.log(Object.keys(o).join(','));
console.log(Object.getOwnPropertyNames(o).join(','));
console.log(Object.getOwnPropertySymbols(o).length);
console.log(JSON.stringify(o));
console.log(s in o, Object.hasOwn(o, s), o[s]);
const copy = Object.assign({}, o);
const spread = {...o};
console.log(copy[s], copy[hidden], spread[s], spread[hidden]);

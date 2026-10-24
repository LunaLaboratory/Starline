const t = TypeError('t');
console.log(t.name, t.message);
const f = t.toString;
console.log(typeof f);
console.log(t.toString());

function* k() { console.log('advance'); yield 1; }
let [p] = k();
console.log('binding', p);

let it2 = 0;
function* m() { it2 += 1; }
let [,] = m();
console.log('binding-elision', it2);

let it3 = 0;
function* n() { it3 += 1; }
[,] = n();
console.log('assign-elision', it3);

let it4 = 0;
function* o() { it4 += 1; yield 5; }
let [q] = o();
console.log('binding2', q, it4);

let it5 = 0;
function* r() { it5 += 1; yield 5; }
let [s] = (it5 = it5, r());
console.log('binding3', s, it5);

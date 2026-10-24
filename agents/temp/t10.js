var first = 0, second = 0;
function* g() { first += 1; yield; second += 1; }
try { throw g(); } catch ([,]) { }
console.log('elision', first, second);

var it = 0;
function* h() { it += 1; }
try { throw h(); } catch ([...[]]) { }
console.log('rest-empty', it);

var a, b;
try { throw [1, 2, 3]; } catch ([x, y]) { a = x; b = y; }
console.log('array-src', a, b);

function* k() { yield 10; yield 20; }
try { throw k(); } catch ([p, q, ...r]) { console.log('gen-src', p, q, r.length); }

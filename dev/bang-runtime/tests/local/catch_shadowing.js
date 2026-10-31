// catch param shadows outer
//> inner
//> outer
let e = 'outer';
try { throw 'inner'; } catch (e) {
  console.log(e);
}
console.log(e);

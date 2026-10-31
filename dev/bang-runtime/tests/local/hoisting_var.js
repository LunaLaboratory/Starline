// var hoisting: return before declaration -> undefined
//> undefined
function f() {
  return x;
  var x = 10;
}
console.log(f());

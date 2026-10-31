// closure captures binding from 2+ levels up
//> 10
function outer() {
  let x = 10;
  function mid() {
    function inner() { return x; }
    return inner;
  }
  return mid();
}
const f = outer();
console.log(f());

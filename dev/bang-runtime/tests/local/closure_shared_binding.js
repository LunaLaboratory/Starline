// multiple closures share and mutate same binding
//> 1
//> 2
//> 3
function make() {
  let x = 0;
  const a = () => { x = x + 1; return x; };
  const b = () => { x = x + 1; return x; };
  return [a, b];
}
const pair = make();
console.log(pair[0]());
console.log(pair[1]());
console.log(pair[0]());

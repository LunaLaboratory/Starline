// sibling closures share environment
//> 1
function make() {
  let x = 0;
  const inc = () => { x = x + 1; };
  const get = () => x;
  inc();
  return get;
}
console.log(make()());

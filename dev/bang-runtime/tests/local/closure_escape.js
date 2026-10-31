// closure escaping accesses outer var after function returns
//> 42
function make() {
  let x = 42;
  return () => x;
}
const f = make();
console.log(f());

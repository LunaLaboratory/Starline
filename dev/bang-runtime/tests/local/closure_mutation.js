// assignment via closure reflects in original binding
//> 9
function make() {
  let x = 5;
  const set = (v) => { x = v; };
  const get = () => x;
  set(9);
  return get;
}
console.log(make()());

// closure assignment reflects in original binding
//> 2
//> 2
let x = 1;
{
  const f = () => { x = x + 1; };
  f();
  console.log(x);
}
console.log(x);

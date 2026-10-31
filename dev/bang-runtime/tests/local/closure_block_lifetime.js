// closure survives block exit
//> 8
let f;
{
  let x = 7;
  f = () => x + 1;
}
console.log(f());

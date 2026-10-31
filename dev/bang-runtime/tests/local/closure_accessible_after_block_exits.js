// closure accessible after block exits
//> 10
let f;
{
  let x = 10;
  f = () => x;
}
console.log(f());

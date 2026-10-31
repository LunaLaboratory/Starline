// inner assignment doesn't affect outer (let)
//> 3
//> 1
let x = 1;
{
  let x = 2;
  x = 3;
  console.log(x);
}
console.log(x);

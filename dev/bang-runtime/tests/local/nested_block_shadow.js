// nested block same-name let, outer preserved
//> 2
//> 1
let x = 1;
{
  let x = 2;
  console.log(x);
}
console.log(x);

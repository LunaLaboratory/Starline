// nested blocks -> different bindings captured by different closures
//> 1
//> 2
const fs = [];
{
  let x = 1;
  fs.push(() => x);
}
{
  let x = 2;
  fs.push(() => x);
}
console.log(fs[0]());
console.log(fs[1]());

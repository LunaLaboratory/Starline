// closure captures outer block binding
//> 10
{
  let x = 10;
  const f = () => x;
  console.log(f());
}

// const reassignment -> TypeError
//> TypeError: Assignment to constant variable 'c'
//> 1
{
  const c = 1;
  try { c = 2; console.log("no error"); } catch (e) { console.log(e.name + ": " + e.message); }
  console.log(c);
}

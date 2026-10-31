// const immutability via closure
//> TypeError: Assignment to constant variable 'c'
//> 5
{
  const c = 5;
  const f = () => { c = 6; };
  try { f(); console.log("no error"); } catch (e) { console.log(e.name + ": " + e.message); }
  console.log(c);
}

// const reassignment via closure throws TypeError
//> TypeError: Assignment to constant variable 'c'
{
  const c = 5;
  const f = () => { c = 6; };
  try { f(); console.log('no error'); } catch (e) { console.log(e.name + ': ' + e.message); }
}

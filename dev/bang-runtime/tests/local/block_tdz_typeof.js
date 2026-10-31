// typeof before decl -> ReferenceError
//> ReferenceError: Cannot access 'x' before initialization
{
  try { console.log(typeof x); } catch (e) { console.log(e.name + ": " + e.message); }
  let x = 1;
}

// TDZ in per-iteration loop
//> ReferenceError: Cannot access 'x' before initialization
//> ReferenceError: Cannot access 'x' before initialization
//> ReferenceError: Cannot access 'x' before initialization
for (let i = 0; i < 3; i = i + 1) {
  try { console.log(x); } catch (e) { console.log(e.name + ": " + e.message); }
  let x = i;
}
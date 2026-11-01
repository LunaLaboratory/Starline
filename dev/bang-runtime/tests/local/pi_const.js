// const in loop (no reassignment)
//> TypeError: Assignment to constant variable 'i'
try {
  for (const i = 0; i < 3; i = i + 1) {}
} catch (e) { console.log(e.name + ': ' + e.message); }
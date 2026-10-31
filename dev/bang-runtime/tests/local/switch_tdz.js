// TDZ across cases
//> ReferenceError: x is not defined
try {
  switch (2) {
    case 1: let x = 42; break;
    case 2: console.log(x); break;
  }
} catch (e) { console.log(e.name + ': ' + e.message); }

// break restores env
//> 1
let x = 1;
switch (1) {
  case 1: { let x = 2; break; }
}
console.log(x);

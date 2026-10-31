// let in case accessible in another case
//> 42
switch (1) {
  case 1: let x = 42;
  case 2: console.log(x); break;
  default: console.log('default');
}

// strict arguments non-linkage (regression)
//> param 10
//> args0 1
//> param2 10
function f(a) {
  "use strict";
  a = 10;
  console.log("param", a);
  console.log("args0", arguments[0]);
  arguments[0] = 20;
  console.log("param2", a);
}
f(1);

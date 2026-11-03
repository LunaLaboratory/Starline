// sloppy mapped arguments (regression)
//> param 10
//> args0 10
//> param2 20
function f(a) {
  a = 10;
  console.log("param", a);
  console.log("args0", arguments[0]);
  arguments[0] = 20;
  console.log("param2", a);
}
f(1);

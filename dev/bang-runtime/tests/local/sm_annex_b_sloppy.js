// sloppy block function (hoisted) (regression)
//> before undefined
//> after function
//> 9
function f() {
  console.log("before", typeof g);
  {
    function g() { return 9; }
  }
  console.log("after", typeof g);
  if (typeof g === "function") console.log(g());
}
f();

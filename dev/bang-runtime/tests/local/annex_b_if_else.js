// if/else block-level function declarations
//> yes
//> no
function f(x) {
  if (x) {
    function g() { return "yes"; }
  } else {
    function g() { return "no"; }
  }
  console.log(g());
}
f(true);
f(false);
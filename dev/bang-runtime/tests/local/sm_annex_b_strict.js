// strict block function (block-scoped) (regression)
//> 7
//> undefined
function f() {
  "use strict";
  {
    function g() { return 7; }
    console.log(g());
  }
  console.log(typeof g);
}
f();

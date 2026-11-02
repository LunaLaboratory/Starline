// strict mode block-level function declaration (block-scoped per Annex B boundary)
//> 7
//> function
function f() {
  "use strict";
  {
    function g() { return 7; }
    console.log(g());
  }
  console.log(typeof g);
}
f();
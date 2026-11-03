// directive prologue detection (regression)
//> a undefined
//> b true
function a() {
  "\u0075se strict";
  return (function(){ return this; })();
}
function b() {
  1;
  "use strict";
  return (function(){ return this; })();
}
console.log("a", a());
console.log("b", b() === globalThis);

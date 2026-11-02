// nested blocks with same-named function declarations
//> outer 1
//> inner 2
//> final function
function f() {
  {
    function h() { return 1; }
    console.log("outer", h());
  }
  {
    function h() { return 2; }
    console.log("inner", h());
  }
  console.log("final", typeof h);
}
f();
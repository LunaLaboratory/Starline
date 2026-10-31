// class in block, inaccessible outside
//> inside: function
//> outside: undefined
{
  class C {}
  console.log("inside: " + typeof C);
}
console.log("outside: " + typeof C);

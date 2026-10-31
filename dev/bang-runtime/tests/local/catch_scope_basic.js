// catch param accessible, let inside catch
//> 42
//> 7
try { throw 42; } catch (e) {
  console.log(e);
  let x = 7;
  console.log(x);
}

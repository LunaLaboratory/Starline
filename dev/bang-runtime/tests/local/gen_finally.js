// finally with block env
//> 1
//> finally 1
function* g() {
  {
    let x = 1;
    try {
      yield x;
    } finally {
      console.log("finally", x);
    }
  }
}
const it = g();
console.log(it.next().value);
it.return(99);

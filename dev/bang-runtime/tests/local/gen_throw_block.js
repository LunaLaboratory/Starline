// throw inside block env
//> e4
function* g() {
  {
    let x = 4;
    throw new Error("e" + x);
  }
}
const it = g();
try { it.next(); } catch (e) { console.log(e.message); }

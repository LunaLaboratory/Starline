// Generator + loop per-iteration capture
//> 0
//> 1
//> 2
function* gen() {
  for (let i = 0; i < 3; i = i + 1) {
    yield () => i;
  }
}
const it = gen();
const a = it.next().value;
const b = it.next().value;
const c = it.next().value;
console.log(a());
console.log(b());
console.log(c());
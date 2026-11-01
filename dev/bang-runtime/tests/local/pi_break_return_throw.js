// Break/return/throw in per-iteration loop
// Break
//> 3
//> 0
//> 1
//> 2
const fs = [];
for (let i = 0; i < 5; i = i + 1) {
  if (i === 3) break;
  fs.push(() => i);
}
console.log(fs.length);
console.log(fs[0]());
console.log(fs[1]());
console.log(fs[2]());

// Throw
//> boom
//> 2
//> 0
//> 1
const gs = [];
try {
  for (let j = 0; j < 5; j = j + 1) {
    if (j === 2) throw new Error("boom");
    gs.push(() => j);
  }
} catch (e) { console.log(e.message); }
console.log(gs.length);
console.log(gs[0]());
console.log(gs[1]());

// Return
//> 2
//> 0
//> 1
function makeArr() {
  const hs = [];
  for (let k = 0; k < 5; k = k + 1) {
    if (k === 2) return hs;
    hs.push(() => k);
  }
  return hs;
}
const hs = makeArr();
console.log(hs.length);
console.log(hs[0]());
console.log(hs[1]());
// Continue in per-iteration loop
//> 0
//> 2
//> 3
const fs = [];
for (let i = 0; i < 4; i = i + 1) {
  if (i === 1) continue;
  fs.push(() => i);
}
console.log(fs[0]());
console.log(fs[1]());
console.log(fs[2]());
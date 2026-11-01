// Nested loops per-iteration capture
//> 0
//> 1
//> 10
//> 11
const fs = [];
for (let i = 0; i < 2; i = i + 1) {
  for (let j = 0; j < 2; j = j + 1) {
    fs.push(() => i * 10 + j);
  }
}
console.log(fs[0]());
console.log(fs[1]());
console.log(fs[2]());
console.log(fs[3]());
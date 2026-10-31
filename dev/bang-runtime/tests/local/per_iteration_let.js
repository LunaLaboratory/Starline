// for (let i): closures capture distinct values
//> 0
//> 1
//> 2
const fs = [];
for (let i = 0; i < 3; i = i + 1) {
  fs.push(() => i);
}
console.log(fs[0]());
console.log(fs[1]());
console.log(fs[2]());

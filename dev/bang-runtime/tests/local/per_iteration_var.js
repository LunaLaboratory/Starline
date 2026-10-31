// for (var i): closures share same binding
//> 3
//> 3
//> 3
const fs = [];
for (var i = 0; i < 3; i = i + 1) {
  fs.push(() => i);
}
console.log(fs[0]());
console.log(fs[1]());
console.log(fs[2]());

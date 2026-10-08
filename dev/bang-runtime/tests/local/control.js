// 制御構文と関数の回帰。期待出力は `//> ` 行に1行ずつ。
//> s=6
//> fact=120
//> caught
//> 42
let s = 0;
for (let i = 0; i < 4; i = i + 1) {
    s = s + i;
}
console.log(`s=${s}`);

function fact(n) {
    if (n < 1) {
        return 1;
    }
    return n * fact(n - 1);
}
console.log(`fact=${fact(5)}`);

try {
    throw "caught";
} catch (e) {
    console.log(e);
}

const dbl = (x) => x * 2;
console.log(dbl(21));

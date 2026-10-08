// 例外処理・関数式/アロー関数・組み込みの例。
function risky(n) {
    if (n < 0) {
        throw "negative";
    }
    return n * 2;
}

try {
    console.log(risky(3));
    console.log(risky(-1));
} catch (e) {
    console.log(`caught: ${e}`);
}

const double = (x) => x * 2;
const adder = function (a, b) {
    return a + b;
};
console.log(double(21));
console.log(adder(1, 2));

console.log(Math.max(1, 7, 3));
console.log("Bang".toLowerCase());
console.log("a-b-c".split("-").join("+"));

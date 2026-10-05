// 配列/オブジェクト/テンプレート/組み込みメソッドの例。
let o = { name: "bang", version: 0 };
o.version = o.version + 1;

let langs = ["rust", "go"];
langs.push("js");
console.log(`langs=${langs.join(",")}`);
console.log(`o=${o.name} v${o.version}`);

let total = 0;
for (let i = 0; i < langs.length; i = i + 1) {
    total = total + langs[i].length;
}
console.log(total);

for (const key in o) {
    console.log(key);
}

switch (langs.length) {
    case 2:
        console.log("two");
        break;
    case 3:
        console.log("three");
        break;
    default:
        console.log("many");
}

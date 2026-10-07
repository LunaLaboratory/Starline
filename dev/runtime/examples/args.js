// Host ABI (fs/process) の例。argv[0] は実行名で環境依存のため出力しない。
console.log(process.argv.length);
console.log(process.argv[1]);
fs.writeFile("bang-args-demo.txt", "demo-data");
console.log(fs.readFile("bang-args-demo.txt"));

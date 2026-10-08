// ファイル読み書き・プロセス情報・HTTP の最小例。
// Go Host (bridge経由) の platform 呼び出しを検証する。
console.log("direct:", 1 + 2);

// process
console.log("argv:", process.argv());
console.log("env HOME set:", process.env("HOME") !== "");

// fs
console.log("write:", fs.writeFile("/tmp/bang_out.txt", "hello from bang"));
console.log("read:", fs.readFile("/tmp/bang_out.txt"));

// http (example.invalid は常に失敗 → ERR 文字列が返る)
console.log("fetch:", fetch("http://example.invalid/"));

// 失敗した読み込みは ERR 文字列として返る (現在は例外に変換しない)
console.log("read-missing:", fs.readFile("/tmp/does_not_exist.txt"));

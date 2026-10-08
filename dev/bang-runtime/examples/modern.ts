// ES2020 の現代的構文と enum (TS) の例。
enum Level {
    Low = 1,
    Mid = 5,
    High,
}

console.log(Level.Low);
console.log(Level.Mid);
console.log(Level.High);
console.log(Level[5]);

const maybe = null;
const fallback = maybe ?? "default";
console.log(fallback);
console.log(0 ?? "not-used");

const conf = { db: { host: "localhost" } };
console.log(conf?.db?.host);
console.log(conf?.cache?.host);

const missing = conf.cache;
console.log(missing?.host ?? "no host");

for (const name of ["a", "b"]) {
    console.log(name.toUpperCase());
}

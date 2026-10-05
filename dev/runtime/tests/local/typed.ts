// TS実行の回帰 (scripts/spec.sh で実行)。
//> 4
//> 6
//> n=5
//> 6
//> big
interface Point {
    x: number;
    y: number;
}

type Pair = [number, number];

function add(p: Point, q: Point): Point {
    const out: Point = { x: p.x + q.x, y: p.y + q.y };
    return out;
}

const moved = add({ x: 1, y: 2 } as Point, { x: 3, y: 4 });
console.log(moved.x);
console.log(moved.y);

const n: number = 5;
console.log(`n=${n}`);

const items: number[] = [1, 2, 3];
let total = 0;
for (const it of items) {
    total = total + it;
}
console.log(total);
console.log(n > 3 ? "big" : "small");

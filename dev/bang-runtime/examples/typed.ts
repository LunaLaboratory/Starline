// TypeScript の実行例。型注釈・interface・type alias・as は実行時に消去される。
interface Point {
    x: number;
    y: number;
}

type Pair = [number, number];

function add(p: Point, q: Point): Point {
    const out: Point = { x: p.x + q.x, y: p.y + q.y };
    return out;
}

const base = { x: 1, y: 2 } as Point;
const moved = add(base, { x: 3, y: 4 });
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

const label = n > 3 ? "big" : "small";
console.log(label);

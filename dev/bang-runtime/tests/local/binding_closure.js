// closure capture (basic)
//> 1
//> 2
function make() {
    let c = 0;
    return function() { c = c + 1; return c; };
}
const f = make();
console.log(f());
console.log(f());

// parent env resolution (nested function accessing outer let)
//> 5
function outer() {
    let a = 5;
    function inner() { return a; }
    return inner();
}
console.log(outer());

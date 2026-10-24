console.log(eval('1; switch ("a") { case "a": 2; case "b": 3; break; default: }'));
console.log(eval('4; switch ("a") { case "a": case "b": 5; break; default: }'));
console.log(eval('switch ("z") { case "a": 2; default: }'));

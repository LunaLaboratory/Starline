try { throw (Error("hello")); } catch (e) { console.log(e.toString()); }
try { throw (new Error("hello")); } catch (e) { console.log(e.toString()); }
try { throw EvalError(1); } catch (e) { console.log(e.toString()); }
try { throw RangeError(1); } catch (e) { console.log(e.toString()); }
try { throw ReferenceError(1); } catch (e) { console.log(e.toString()); }
try { throw TypeError(1); } catch (e) { console.log(e.toString()); }
try { throw URIError("message", "fileName", "1"); } catch (e) { console.log(e.toString()); }
console.log('done');

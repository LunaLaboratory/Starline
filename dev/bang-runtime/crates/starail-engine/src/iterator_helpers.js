// Iterator helpers (ES2025 Iterator Helpers proposal) implemented on top of the
// engine's existing iterator protocol. Installed once when a VM is created.
(function () {
  function def(obj, name, value) {
    Object.defineProperty(obj, name, {
      value: value, writable: true, enumerable: false, configurable: true
    });
  }

  function defSymbol(obj, value) {
    Object.defineProperty(obj, Symbol.iterator, {
      value: value, writable: true, enumerable: false, configurable: true
    });
  }

  function isObject(v) {
    return v !== null && (typeof v === "object" || typeof v === "function");
  }

  // Bound builtin methods in this engine are not ordinary objects: reading a
  // property from them (e.g. `.call`) is rejected. Reflect.apply handles both
  // ordinary functions and bound builtin methods.
  function apply(fn, thisArg) {
    var args = [];
    for (var i = 2; i < arguments.length; i++) args.push(arguments[i]);
    return Reflect.apply(fn, thisArg, args);
  }

  function getMethod(obj, name) {
    if (!isObject(obj)) return undefined;
    try {
      var fn = obj[name];
      return typeof fn === "function" ? fn : undefined;
    } catch (e) {
      return undefined;
    }
  }

  function selfIterator() { return this; }

  // GetIteratorDirect: a helper receiver only needs a callable next().
  function directIterator(obj) {
    if (!isObject(obj)) throw new TypeError("Iterator helper called on non-object");
    if (typeof obj.next !== "function") throw new TypeError("next is not a function");
    return obj;
  }

  function stepResult(res) {
    if (!isObject(res)) throw new TypeError("iterator result is not an object");
    return res;
  }

  function closeIterator(it, value) {
    var r = getMethod(it, "return");
    if (r === undefined) return { value: value, done: true };
    return stepResult(apply(r, it, value));
  }

  function make(next, ret) {
    var obj = {};
    Object.setPrototypeOf(obj, Iterator.prototype);
    def(obj, "next", next);
    if (ret) def(obj, "return", ret);
    defSymbol(obj, selfIterator);
    return obj;
  }

  function wrap(it) {
    var nextFn = getMethod(it, "next");
    if (nextFn === undefined) throw new TypeError("iterator has no next method");
    return make(
      function () { return stepResult(apply(nextFn, it)); },
      function (v) { return closeIterator(it, v); }
    );
  }

  function toIntegerLimit(v) {
    var n = Number(v);
    if (n !== n) return 0;
    n = Math.floor(n);
    if (n < 0) return 0;
    return n;
  }

  function Iterator() {
    throw new TypeError("Iterator is not a constructor");
  }

  def(Iterator, "from", function from(value) {
    if (!isObject(value)) throw new TypeError("Iterator.from called on non-object");
    var method = getMethod(value, Symbol.iterator);
    if (method === undefined) throw new TypeError("value is not iterable");
    var it = apply(method, value);
    if (!isObject(it)) throw new TypeError("iterator is not an object");
    var selfMethod = getMethod(it, Symbol.iterator);
    if (selfMethod !== undefined && apply(selfMethod, it) === it &&
        getMethod(it, "next") !== undefined &&
        getMethod(it, "take") !== undefined) {
      // Already an iteratorhelper object: keep identity.
      return it;
    }
    // A plain iterator (or a builtin iterator without an inherited helper
    // prototype) is wrapped so that %Iterator.prototype% helpers are available.
    return wrap(it);
  });

  def(Iterator, "concat", function concat() {
    var items = [];
    for (var i = 0; i < arguments.length; i++) items.push(Iterator.from(arguments[i]));
    var idx = 0;
    return make(function () {
      while (idx < items.length) {
        var step = stepResult(items[idx].next());
        if (step.done) { idx++; continue; }
        return step;
      }
      return { value: undefined, done: true };
    }, function (v) {
      for (var j = idx; j < items.length; j++) closeIterator(items[j], undefined);
      idx = items.length;
      return { value: v, done: true };
    });
  });

  var proto = Iterator.prototype;
  defSymbol(proto, selfIterator);
  def(proto, "constructor", Iterator);

  def(proto, "map", function map(mapper) {
    var it = directIterator(this);
    if (typeof mapper !== "function") throw new TypeError("mapper is not a function");
    var i = 0;
    return make(function () {
      var step = stepResult(it.next());
      if (step.done) return step;
      return { value: mapper(step.value, i++), done: false };
    }, function (v) { return closeIterator(it, v); });
  });

  def(proto, "filter", function filter(predicate) {
    var it = directIterator(this);
    if (typeof predicate !== "function") throw new TypeError("predicate is not a function");
    var i = 0;
    return make(function () {
      while (true) {
        var step = stepResult(it.next());
        if (step.done) return step;
        if (predicate(step.value, i++)) return { value: step.value, done: false };
      }
    }, function (v) { return closeIterator(it, v); });
  });

  def(proto, "take", function take(limit) {
    var it = directIterator(this);
    var remaining = toIntegerLimit(limit);
    var closed = false;
    return make(function () {
      if (remaining <= 0) {
        if (!closed) { closed = true; closeIterator(it, undefined); }
        return { value: undefined, done: true };
      }
      var step = stepResult(it.next());
      if (step.done) return step;
      remaining--;
      return step;
    }, function (v) { closed = true; return closeIterator(it, v); });
  });

  def(proto, "drop", function drop(limit) {
    var it = directIterator(this);
    var remaining = toIntegerLimit(limit);
    return make(function () {
      while (remaining > 0) {
        var skipped = stepResult(it.next());
        if (skipped.done) return skipped;
        remaining--;
      }
      return stepResult(it.next());
    }, function (v) { return closeIterator(it, v); });
  });

  def(proto, "flatMap", function flatMap(mapper) {
    var it = directIterator(this);
    if (typeof mapper !== "function") throw new TypeError("mapper is not a function");
    var i = 0;
    var current = null;
    return make(function () {
      while (true) {
        if (current === null) {
          var step = stepResult(it.next());
          if (step.done) return step;
          current = Iterator.from(mapper(step.value, i++));
        }
        var inner = stepResult(current.next());
        if (inner.done) { current = null; continue; }
        return inner;
      }
    }, function (v) {
      if (current !== null) { closeIterator(current, undefined); current = null; }
      return closeIterator(it, v);
    });
  });

  def(proto, "reduce", function reduce(reducer) {
    var it = directIterator(this);
    if (typeof reducer !== "function") throw new TypeError("reducer is not a function");
    var hasInitial = arguments.length > 1;
    var acc = hasInitial ? arguments[1] : undefined;
    var i = 0;
    if (!hasInitial) {
      var first = stepResult(it.next());
      if (first.done) throw new TypeError("Reduce of empty iterator with no initial value");
      acc = first.value;
      i = 1;
    }
    while (true) {
      var step = stepResult(it.next());
      if (step.done) break;
      acc = reducer(acc, step.value, i++);
    }
    return acc;
  });

  def(proto, "toArray", function toArray() {
    var it = directIterator(this);
    var out = [];
    while (true) {
      var step = stepResult(it.next());
      if (step.done) return out;
      out.push(step.value);
    }
  });

  def(proto, "forEach", function forEach(fn) {
    var it = directIterator(this);
    if (typeof fn !== "function") throw new TypeError("callback is not a function");
    var i = 0;
    while (true) {
      var step = stepResult(it.next());
      if (step.done) return undefined;
      fn(step.value, i++);
    }
  });

  def(proto, "some", function some(predicate) {
    var it = directIterator(this);
    if (typeof predicate !== "function") throw new TypeError("predicate is not a function");
    var i = 0;
    while (true) {
      var step = stepResult(it.next());
      if (step.done) return false;
      if (predicate(step.value, i++)) return true;
    }
  });

  def(proto, "every", function every(predicate) {
    var it = directIterator(this);
    if (typeof predicate !== "function") throw new TypeError("predicate is not a function");
    var i = 0;
    while (true) {
      var step = stepResult(it.next());
      if (step.done) return true;
      if (!predicate(step.value, i++)) return false;
    }
  });

  def(proto, "find", function find(predicate) {
    var it = directIterator(this);
    if (typeof predicate !== "function") throw new TypeError("predicate is not a function");
    var i = 0;
    while (true) {
      var step = stepResult(it.next());
      if (step.done) return undefined;
      if (predicate(step.value, i++)) return step.value;
    }
  });

  def(proto, "join", function join(separator) {
    var it = directIterator(this);
    var sep = separator === undefined ? "," : String(separator);
    var out = "";
    var first = true;
    while (true) {
      var step = stepResult(it.next());
      if (step.done) return out;
      var v = step.value;
      var s = (v === undefined || v === null) ? "" : String(v);
      if (!first) out += sep;
      out += s;
      first = false;
    }
  });

  globalThis.Iterator = Iterator;
})();

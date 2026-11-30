//! Test262 harness preprocessing.
//!
//! The engine does not execute the upstream harness files verbatim: a few of
//! the primitives they rely on (`Function.prototype.call.bind`,
//! `Object.prototype.hasOwnProperty`, ...) are not part of the runtime yet.
//! Instead, `run_source_test262` prepends a small generated prelude that
//! provides the same Surface API with syntax the engine already supports.
//!
//! Nothing in this module is installed during a normal `starail run`; the
//! prelude is only injected by the Test262 entry point.  Runtime semantics are
//! therefore untouched -- this is strictly runner/harness compatibility.

/// Harness files that the generated prelude can satisfy.
pub const SUPPORTED_INCLUDES: &[&str] = &[
    "assert.js",
    "sta.js",
    "compareArray.js",
    "propertyHelper.js",
    "detachArrayBuffer.js",
    "isConstructor.js",
];

/// Is this `includes:` entry handled by the generated prelude?
pub fn is_supported_include(name: &str) -> bool {
    SUPPORTED_INCLUDES.contains(&name.trim())
}

/// Extract the frontmatter block (`/*--- ... ---*/`) of a Test262 file.
pub fn frontmatter(src: &str) -> &str {
    let Some(start) = src.find("/*---") else {
        return "";
    };
    let body = &src[start + 5..];
    let Some(end) = body.find("---*/") else {
        return "";
    };
    &body[..end]
}

/// Collect the `includes:` entries from the frontmatter.
///
/// Both the one-line (`includes: [assert.js, sta.js]`) and the multi-line YAML
/// form are accepted.  We deliberately scan for `*.js` tokens rather than
/// writing a full YAML parser -- only the include list matters here.
pub fn includes(src: &str) -> Vec<String> {
    let fm = frontmatter(src);
    let Some(pos) = fm.find("includes:") else {
        return Vec::new();
    };
    // Keep the `includes:` line plus any following YAML list items. Stop as
    // soon as another top-level frontmatter key appears.
    let mut section = String::new();
    for line in fm[pos..].lines() {
        let trimmed = line.trim_start();
        if !section.is_empty()
            && line.starts_with(|c: char| c.is_ascii_alphabetic())
            && trimmed.contains(':')
        {
            break;
        }
        section.push_str(line);
        section.push('\n');
    }
    let mut out = Vec::new();
    for token in section.split(|c: char| c == ',' || c.is_whitespace() || c == '[' || c == ']') {
        let token = token.trim().trim_matches(|c| c == '\'' || c == '"');
        if token.ends_with(".js") && !out.iter().any(|x: &String| x == token) {
            out.push(token.to_string());
        }
    }
    out
}

/// Core prelude.  Mirrors the parts of `assert.js` / `sta.js` that the runner
/// previously implemented as opaque Rust builtins, but exposes them as normal
/// JS functions so test262's `assert.throws` / `compareArray` work.
const BASE_PRELUDE: &str = r#"
/* starail-engine test262 prelude: assert.js / sta.js / compareArray.js */
/* Test262 guard used by early-error tests: reaching this call is a failure. */
function $DONOTEVALUATE() { throw new Test262Error("DONOTEVALUATE"); }
function isNegativeZero(value) { return value === 0 && 1 / value === -Infinity; }
function isPrimitive(value) { return !value || (typeof value !== 'object' && typeof value !== 'function'); }
function formatIdentityFreeValue(value) {
  switch (value === null ? 'null' : typeof value) {
    case 'string': return typeof JSON !== 'undefined' ? JSON.stringify(value) : '"' + value + '"';
    case 'bigint': return String(value) + 'n';
    case 'number': if (isNegativeZero(value)) return '-0';
    case 'boolean':
    case 'undefined':
    case 'null': return String(value);
  }
}
function formatSimpleValue(value) {
  var basic = formatIdentityFreeValue(value);
  if (basic !== undefined) return basic;
  try { return String(value); } catch (err) { return Object.prototype.toString.call(value); }
}
function __t262_sameValue(a, b) {
  if (a === b) return a !== 0 || 1 / a === 1 / b;
  return a !== a && b !== b;
}
assert._isSameValue = __t262_sameValue;
assert._toString = formatSimpleValue;
assert._formatIdentityFreeValue = formatIdentityFreeValue;
function __t262_ctorName(value) {
  if (value === undefined || value === null) return '';
  // Some host builtins are raw `Value::Builtin` and do not allow property
  // access; compare by identity first, then guard every read.
  if (value === Test262Error) return 'Test262Error';
  try {
    if (value.name !== undefined) return String(value.name);
    if (value.constructor !== undefined && value.constructor.name !== undefined) {
      return String(value.constructor.name);
    }
  } catch (err) { /* fall through */ }
  return '';
}
function __t262_errorName(thrown) {
  if (typeof thrown === 'string' && thrown.indexOf('Test262Error:') === 0) return 'Test262Error';
  var name = __t262_ctorName(thrown);
  if (name !== '') return name;
  return '';
}
function __t262_fail(message) { throw new Test262Error(message); }
assert.throws = function (expected, func, message) {
  if (typeof func !== 'function') {
    __t262_fail('assert.throws requires an error constructor and a function');
  }
  var prefix = message === undefined ? '' : message + ' ';
  var thrown;
  var caught = false;
  try { func(); } catch (err) { thrown = err; caught = true; }
  var expectedName = __t262_ctorName(expected);
  var actualName = __t262_errorName(thrown);
  if (!caught) {
    __t262_fail(prefix + 'Expected a ' + expectedName + ' to be thrown but no exception was thrown at all');
  }
  if (expectedName !== '' && expectedName !== actualName) {
    __t262_fail(prefix + 'Expected a ' + expectedName + ' but got a ' + actualName);
  }
  return thrown;
};
function compareArray(a, b) {
  if (a === null || b === null || typeof a !== 'object' || typeof b !== 'object') return false;
  if (a.length !== b.length) return false;
  for (var i = 0; i < a.length; i++) {
    if (!__t262_sameValue(b[i], a[i])) return false;
  }
  return true;
}
assert.compareArray = function (actual, expected, message) {
  if (compareArray(actual, expected)) return;
  var format = function (x) {
    var s = '[';
    for (var i = 0; i < x.length; i++) {
      s += (i === 0 ? '' : ', ') + formatSimpleValue(x[i]);
    }
    return s + ']';
  };
  __t262_fail((message === undefined ? '' : message + ' ') +
    'Actual ' + format(actual) + ' and expected ' + format(expected) +
    ' should have the same contents');
};
"#;

/// `propertyHelper.js` prelude.  Only the public helper names are required by
/// the runner; this is a compact implementation over the descriptor primitives
/// the engine already supports (it avoids `Function.prototype.call.bind`,
/// which is not available yet).
const PROPERTY_HELPER_PRELUDE: &str = r#"
/* starail-engine test262 prelude: propertyHelper.js */
function __t262_hasOwn(obj, name) {
  return Object.getOwnPropertyDescriptor(obj, name) !== undefined;
}
function __t262_isEnumerable(obj, name) {
  var d = Object.getOwnPropertyDescriptor(obj, name);
  if (d === undefined || !d.enumerable) return false;
  if (typeof name !== 'string') return true;
  for (var k in obj) { if (k === name) return true; }
  return false;
}
function __t262_isWritable(obj, name, verifyProp, value) {
  var old = obj[name];
  var had = __t262_hasOwn(obj, name);
  var next = value;
  if (next === undefined) {
    if (typeof old === 'number') next = old <= 0 ? old + 1 : old - 1;
    else next = old !== 'unlikelyValue' ? 'unlikelyValue' : 'unlikelyValue2';
  }
  var ok = true;
  try { obj[name] = next; } catch (e) { ok = false; }
  if (ok && !__t262_sameValue(obj[verifyProp === undefined || verifyProp === null ? name : verifyProp], next)) {
    ok = false;
  }
  if (ok) { if (had) obj[name] = old; else delete obj[name]; }
  return ok;
}
function __t262_isConfigurable(obj, name) {
  var d = Object.getOwnPropertyDescriptor(obj, name);
  if (d === undefined) return false;
  var deleted = true;
  try { delete obj[name]; } catch (e) { deleted = false; }
  var result = !__t262_hasOwn(obj, name);
  if (result) Object.defineProperty(obj, name, d);
  return result;
}
var isSameValue = __t262_sameValue;
var isEnumerable = __t262_isEnumerable;
var isWritable = __t262_isWritable;
var isConfigurable = __t262_isConfigurable;
function verifyProperty(obj, name, desc, options) {
  assert(arguments.length > 2, 'verifyProperty needs obj, name and descriptor');
  var label = options && options.label ? options.label : String(name);
  var original = Object.getOwnPropertyDescriptor(obj, name);
  if (desc === undefined) {
    assert.sameValue(original, undefined, label + ' descriptor should be undefined');
    return true;
  }
  assert(__t262_hasOwn(obj, name), label + ' should be an own property');
  assert(desc !== null && typeof desc === 'object', 'desc should be an object or undefined');
  var names = Object.getOwnPropertyNames(desc);
  for (var i = 0; i < names.length; i++) {
    var f = names[i];
    assert(f === 'value' || f === 'writable' || f === 'enumerable' ||
           f === 'configurable' || f === 'get' || f === 'set',
           'Invalid descriptor field: ' + f);
  }
  if (Object.getOwnPropertyDescriptor(desc, 'value') !== undefined) {
    assert(__t262_sameValue(desc.value, original.value), label + ' descriptor value mismatch');
    assert(__t262_sameValue(desc.value, obj[name]), label + ' value mismatch');
  }
  if (Object.getOwnPropertyDescriptor(desc, 'enumerable') !== undefined && desc.enumerable !== undefined) {
    assert(desc.enumerable === original.enumerable, label + ' descriptor should be enumerable=' + desc.enumerable);
    assert(desc.enumerable === __t262_isEnumerable(obj, name), label + ' enumerability mismatch');
  }
  if (Object.getOwnPropertyDescriptor(desc, 'writable') !== undefined && desc.writable !== undefined) {
    assert(desc.writable === original.writable, label + ' descriptor should be writable=' + desc.writable);
    assert(desc.writable === __t262_isWritable(obj, name), label + ' writability mismatch');
  }
  if (Object.getOwnPropertyDescriptor(desc, 'configurable') !== undefined && desc.configurable !== undefined) {
    assert(desc.configurable === original.configurable, label + ' descriptor should be configurable=' + desc.configurable);
    assert(desc.configurable === __t262_isConfigurable(obj, name), label + ' configurability mismatch');
  }
  return true;
}
function verifyCallableProperty(obj, name, functionName, functionLength, desc, options) {
  var value = obj === null || obj === undefined ? undefined : obj[name];
  assert.sameValue(typeof value, 'function', 'value should be a function');
  if (desc === undefined) {
    desc = { value: value, writable: true, enumerable: false, configurable: true };
  } else if (Object.getOwnPropertyDescriptor(desc, 'value') === undefined &&
             Object.getOwnPropertyDescriptor(desc, 'get') === undefined) {
    desc.value = value;
  }
  verifyProperty(obj, name, desc, options);
  if (Object.getOwnPropertyDescriptor(value, 'name') !== undefined) {
    var want = functionName === undefined ? String(name) : functionName;
    assert.sameValue(value.name, want, 'function name mismatch');
  }
  if (functionLength !== undefined && Object.getOwnPropertyDescriptor(value, 'length') !== undefined) {
    assert.sameValue(value.length, functionLength, 'function length mismatch');
  }
}
function verifyAccessorProperty(obj, name, desc, options) {
  var checkGet = Object.getOwnPropertyDescriptor(desc, 'get') !== undefined;
  var checkSet = Object.getOwnPropertyDescriptor(desc, 'set') !== undefined;
  assert(checkGet || checkSet, 'verifyAccessorProperty needs get or set');
  var original = Object.getOwnPropertyDescriptor(obj, name);
  if (checkGet) {
    if (desc.get === undefined || typeof desc.get === 'function') {
      assert.sameValue(original.get, desc.get, 'getter mismatch');
    } else {
      assert.sameValue(typeof original.get, 'function', 'getter should be a function');
    }
  }
  if (checkSet) {
    if (desc.set === undefined || typeof desc.set === 'function') {
      assert.sameValue(original.set, desc.set, 'setter mismatch');
    } else {
      assert.sameValue(typeof original.set, 'function', 'setter should be a function');
    }
  }
  var resolved = { get: original.get, set: original.set };
  resolved.enumerable = Object.getOwnPropertyDescriptor(desc, 'enumerable') !== undefined
    ? desc.enumerable : false;
  resolved.configurable = Object.getOwnPropertyDescriptor(desc, 'configurable') !== undefined
    ? desc.configurable : true;
  verifyProperty(obj, name, resolved, options);
}
function verifyEqualTo(obj, name, value) {
  assert(__t262_sameValue(obj[name], value), 'obj[' + String(name) + '] should equal ' + formatSimpleValue(value));
}
function verifyWritable(obj, name, verifyProp, value) {
  if (verifyProp === undefined || verifyProp === null) {
    var d = Object.getOwnPropertyDescriptor(obj, name);
    assert(d !== undefined && d.writable === true, 'expected writable:true');
  }
  assert(__t262_isWritable(obj, name, verifyProp, value), 'expected writable');
}
function verifyNotWritable(obj, name, verifyProp, value) {
  if (verifyProp === undefined || verifyProp === null) {
    var d = Object.getOwnPropertyDescriptor(obj, name);
    assert(d !== undefined && d.writable === false, 'expected writable:false');
  }
  assert(!__t262_isWritable(obj, name, verifyProp, value), 'expected not writable');
}
function verifyEnumerable(obj, name) {
  var d = Object.getOwnPropertyDescriptor(obj, name);
  assert(d !== undefined && d.enumerable === true, 'expected enumerable:true');
  assert(__t262_isEnumerable(obj, name), 'expected enumerable');
}
function verifyNotEnumerable(obj, name) {
  var d = Object.getOwnPropertyDescriptor(obj, name);
  assert(d !== undefined && d.enumerable === false, 'expected enumerable:false');
  assert(!__t262_isEnumerable(obj, name), 'expected not enumerable');
}
function verifyConfigurable(obj, name) {
  var d = Object.getOwnPropertyDescriptor(obj, name);
  assert(d !== undefined && d.configurable === true, 'expected configurable:true');
  assert(__t262_isConfigurable(obj, name), 'expected configurable');
}
function verifyNotConfigurable(obj, name) {
  var d = Object.getOwnPropertyDescriptor(obj, name);
  assert(d !== undefined && d.configurable === false, 'expected configurable:false');
  assert(!__t262_isConfigurable(obj, name), 'expected not configurable');
}
var verifyPrimordialProperty = verifyProperty;
function verifyPrimordialCallableProperty(obj, name, functionName, functionLength, desc, options) {
  return verifyCallableProperty(obj, name, functionName, functionLength, desc, options);
}
function verifyPrimordialAccessorProperty(obj, name, desc, options) {
  return verifyAccessorProperty(obj, name, desc, options);
}
"#;

/// `detachArrayBuffer.js` prelude.  The `$262.detachArrayBuffer` builtin is
/// installed by `install_test262`; this alias only exposes the harness name.
const DETACH_PRELUDE: &str = r#"
/* starail-engine test262 prelude: detachArrayBuffer.js */
var detachArrayBuffer = $262.detachArrayBuffer;
"#;

/// `isConstructor.js` prelude. The harness helper probes constructibility with
/// `Reflect.construct(fn, [], newTarget)`, which the runtime already supports.
const IS_CONSTRUCTOR_PRELUDE: &str = r#"
/* starail-engine test262 prelude: isConstructor.js */
function isConstructor(f) {
  if (typeof f !== "function") {
    throw new Test262Error("isConstructor invoked with a non-function value");
  }
  try {
    Reflect.construct(function () {}, [], f);
  } catch (e) {
    return false;
  }
  return true;
}
"#;

/// Build the generated prelude for a source file.
///
/// The prologue is inserted before the test body.  A leading directive
/// prologue (`'use strict'`) is preserved by emitting the same directive first.
pub fn preprocess(src: &str) -> String {
    let inc = includes(src);
    let mut out = String::new();

    let trimmed = src.trim_start();
    if trimmed.starts_with("'use strict'") || trimmed.starts_with("\"use strict\"") {
        out.push_str("\"use strict\";\n");
    }

    out.push_str(BASE_PRELUDE);
    if inc.iter().any(|x| x == "propertyHelper.js") {
        out.push_str(PROPERTY_HELPER_PRELUDE);
    }
    if inc.iter().any(|x| x == "detachArrayBuffer.js") {
        out.push_str(DETACH_PRELUDE);
    }
    if inc.iter().any(|x| x == "isConstructor.js") {
        out.push_str(IS_CONSTRUCTOR_PRELUDE);
    }
    out.push('\n');
    out.push_str(src);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_line_includes() {
        let src = "/*---\nincludes: [assert.js, sta.js]\n---*/\nassert(true);";
        assert_eq!(includes(src), vec!["assert.js", "sta.js"]);
    }

    #[test]
    fn parses_multi_line_includes_and_stops_at_next_key() {
        let src = "/*---\nincludes:\n  - assert.js\n  - propertyHelper.js\nflags: [noStrict]\n---*/\n";
        assert_eq!(includes(src), vec!["assert.js", "propertyHelper.js"]);
    }

    #[test]
    fn no_includes_returns_empty() {
        assert!(includes("/*---\ndescription: hi\n---*/\n").is_empty());
        assert!(includes("assert(true);").is_empty());
    }

    #[test]
    fn prelude_selected_by_include() {
        let base = preprocess("assert(true);");
        assert!(base.contains("assert.throws"));
        assert!(!base.contains("function verifyProperty"));

        let with_helper = preprocess(
            "/*---\nincludes: [assert.js, propertyHelper.js]\n---*/\nverifyProperty({}, 'x', {});",
        );
        assert!(with_helper.contains("function verifyProperty"));
        assert!(with_helper.contains("assert.throws"));
    }

    #[test]
    fn preserves_strict_directive() {
        let out = preprocess("'use strict';\nassert(true);");
        assert!(out.starts_with("\"use strict\";"));
    }

    #[test]
    fn supported_includes_list() {
        assert!(is_supported_include("assert.js"));
        assert!(is_supported_include("sta.js"));
        assert!(is_supported_include("compareArray.js"));
        assert!(is_supported_include("propertyHelper.js"));
        assert!(is_supported_include("detachArrayBuffer.js"));
        assert!(is_supported_include("isConstructor.js"));
        assert!(!is_supported_include("asyncHelpers.js"));
    }
}

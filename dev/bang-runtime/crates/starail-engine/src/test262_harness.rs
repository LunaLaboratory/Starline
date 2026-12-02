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

/// Harness files satisfied by the frozen v1 policy. `isConstructor.js` was
/// added after that manifest was frozen, so reproducing v1 deliberately keeps
/// it unsupported here.
pub const SUPPORTED_INCLUDES_V1: &[&str] = &[
    "assert.js",
    "sta.js",
    "compareArray.js",
    "propertyHelper.js",
    "detachArrayBuffer.js",
];

/// Harness files satisfied by the v2 candidate. The larger helpers are vendored
/// byte-for-byte from the pinned Test262 corpus; no engine semantics are faked.
pub const SUPPORTED_INCLUDES: &[&str] = &[
    "assert.js",
    "sta.js",
    "compareArray.js",
    "propertyHelper.js",
    "detachArrayBuffer.js",
    "isConstructor.js",
    // decimalToHexString.js and nativeFunctionMatcher.js are vendored but NOT
    // enabled: the former uses `>>>=` (the engine's apply_bin has no UShr arm)
    // and the latter requires native function source text. Embedding either
    // would create runner-attributable failures rather than remove skips, so
    // they stay explicit blockers. See dev/bang-runtime/docs/test262-skip-v2.md.
    "fnGlobalObject.js",
    "nans.js",
    "compareIterator.js",
    "nativeErrors.js",
    "testAtomics.js",
    "proxyTrapsHelper.js",
    "regExpUtils.js",
    "deepEqual.js",
    "testTypedArray.js",
    "byteConversionValues.js",
    // temporalHelpers.js defines an assertion-only helper global. The Temporal
    // proposal itself is still out of scope; embedding this include removes the
    // runner-attributable `TemporalHelpers is not defined` ReferenceError but
    // never fakes Temporal semantics.
    "temporalHelpers.js",
];

/// Is this `includes:` entry handled by the v2 candidate prelude?
pub fn is_supported_include(name: &str) -> bool {
    SUPPORTED_INCLUDES.contains(&name.trim())
}

/// Is this `includes:` entry handled by the frozen v1 prelude policy?
pub fn is_supported_include_v1(name: &str) -> bool {
    SUPPORTED_INCLUDES_V1.contains(&name.trim())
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

/// Normalize all frontmatter line endings. Rust's `str::lines` accepts LF and
/// CRLF but not a corpus file whose frontmatter uses bare CR separators.
pub fn normalized_frontmatter(src: &str) -> std::borrow::Cow<'_, str> {
    let fm = frontmatter(src);
    if fm.contains('\r') {
        std::borrow::Cow::Owned(fm.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        std::borrow::Cow::Borrowed(fm)
    }
}

fn list_values(src: &str, key: &str) -> Vec<String> {
    let fm = normalized_frontmatter(src);
    let mut out = Vec::new();
    let mut active = false;
    for line in fm.lines() {
        if !line.starts_with(char::is_whitespace) {
            if let Some((found_key, inline)) = line.split_once(':') {
                if found_key.trim() == key {
                    active = true;
                    for token in inline.split(|c: char| {
                        c == ',' || c.is_whitespace() || c == '[' || c == ']'
                    }) {
                        let token = token.trim().trim_matches(|c| c == '\'' || c == '"');
                        if !token.is_empty() && !out.iter().any(|x| x == token) {
                            out.push(token.to_string());
                        }
                    }
                } else if active {
                    break;
                }
            }
            continue;
        }
        if !active {
            continue;
        }
        let Some(value) = line.trim().strip_prefix('-') else {
            continue;
        };
        let value = value.trim().trim_matches(|c| c == '\'' || c == '"');
        if !value.is_empty() && !out.iter().any(|x| x == value) {
            out.push(value.to_string());
        }
    }
    out
}

/// Collect the `includes:` entries from LF, CRLF, or CR-only frontmatter.
pub fn includes(src: &str) -> Vec<String> {
    list_values(src, "includes")
        .into_iter()
        .filter(|value| value.ends_with(".js"))
        .collect()
}

/// Collect frontmatter flags. Only `onlyStrict` and `noStrict` affect prelude
/// placement; module/async remain explicit runner skips.
pub fn flags(src: &str) -> Vec<String> {
    list_values(src, "flags")
}

/// Frozen v1 include parser. It intentionally retains the old CR-only blind
/// spot so the published v1 manifest remains byte-reproducible.
pub fn includes_v1(src: &str) -> Vec<String> {
    let fm = frontmatter(src);
    let Some(pos) = fm.find("includes:") else {
        return Vec::new();
    };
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

/// Upstream-compatible v2 wrapper. The frozen v1 alias above is retained for
/// replay, but upstream tests call `$DETACHBUFFER`.
const DETACH_PRELUDE_V2: &str = r#"
/* starail-engine test262 prelude: detachArrayBuffer.js */
function $DETACHBUFFER(buffer) {
  if (!$262 || typeof $262.detachArrayBuffer !== 'function') {
    throw new Test262Error('No method available to detach an ArrayBuffer');
  }
  $262.detachArrayBuffer(buffer);
}
var detachArrayBuffer = $262.detachArrayBuffer;
"#;

const V2_BASE_ADDITIONS: &str = r#"
/* starail-engine test262 prelude v2: sta.js static thrower */
Test262Error.thrower = function (message) { throw new Test262Error(message); };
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

/// Return the byte offset after the leading directive prologue and whether it
/// contains an unescaped `use strict` directive. Leading comments (including
/// Test262 frontmatter) are part of the preserved prefix.
fn directive_prologue(src: &str) -> Option<(usize, bool)> {
    fn skip_trivia(src: &str, mut pos: usize) -> usize {
        loop {
            while pos < src.len() && src.as_bytes()[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if src[pos..].starts_with("//") {
                pos += 2;
                while pos < src.len() && !matches!(src.as_bytes()[pos], b'\n' | b'\r') {
                    pos += 1;
                }
                continue;
            }
            if src[pos..].starts_with("/*") {
                let Some(end) = src[pos + 2..].find("*/") else {
                    return src.len();
                };
                pos += end + 4;
                continue;
            }
            return pos;
        }
    }

    let mut pos = skip_trivia(src, 0);
    let mut end = pos;
    let mut strict = false;
    let mut found = false;
    while pos < src.len() && matches!(src.as_bytes()[pos], b'\'' | b'"') {
        let quote = src.as_bytes()[pos];
        let start = pos;
        pos += 1;
        let mut escaped = false;
        let mut closed = false;
        while pos < src.len() {
            let byte = src.as_bytes()[pos];
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == quote {
                pos += 1;
                closed = true;
                break;
            } else if matches!(byte, b'\n' | b'\r') {
                break;
            }
            pos += 1;
        }
        if !closed {
            break;
        }
        let literal = &src[start..pos];
        let after_literal = skip_trivia(src, pos);
        let line_break_before_trivia = src[pos..after_literal]
            .bytes()
            .any(|byte| matches!(byte, b'\n' | b'\r'));
        let statement_end = if src.as_bytes().get(after_literal) == Some(&b';') {
            after_literal + 1
        } else if line_break_before_trivia
            || after_literal == src.len()
            || matches!(src.as_bytes()[after_literal], b'\n' | b'\r')
        {
            after_literal
        } else {
            // Not a standalone directive expression statement.
            break;
        };
        found = true;
        strict |= literal == "'use strict'" || literal == "\"use strict\"";
        end = statement_end;
        pos = skip_trivia(src, end);
    }
    found.then_some((end, strict))
}

fn push_helper_preludes(out: &mut String, inc: &[String]) {
    const HELPERS: &[(&str, &str)] = &[
        ("fnGlobalObject.js", include_str!("../test262-harness/fnGlobalObject.js")),
        ("nans.js", include_str!("../test262-harness/nans.js")),
        ("compareIterator.js", include_str!("../test262-harness/compareIterator.js")),
        ("nativeErrors.js", include_str!("../test262-harness/nativeErrors.js")),
        ("testAtomics.js", include_str!("../test262-harness/testAtomics.js")),
        ("proxyTrapsHelper.js", include_str!("../test262-harness/proxyTrapsHelper.js")),
        ("regExpUtils.js", include_str!("../test262-harness/regExpUtils.js")),
        ("deepEqual.js", include_str!("../test262-harness/deepEqual.js")),
        ("testTypedArray.js", include_str!("../test262-harness/testTypedArray.js")),
        ("byteConversionValues.js", include_str!("../test262-harness/byteConversionValues.js")),
        ("temporalHelpers.js", include_str!("../test262-harness/temporalHelpers.js")),
    ];
    for (name, source) in HELPERS {
        if inc.iter().any(|include| include == name) {
            out.push_str(source);
            out.push('\n');
        }
    }
}

/// Build the v2 candidate prelude. The original directive prologue stays ahead
/// of generated helpers; `onlyStrict` injects one only when `noStrict` is absent.
pub fn preprocess(src: &str) -> String {
    let inc = includes(src);
    let flags = flags(src);
    let mut out = String::new();

    if let Some((end, strict)) = directive_prologue(src) {
        if strict {
            out.push_str(&src[..end]);
            out.push('\n');
        } else if flags.iter().any(|flag| flag == "onlyStrict")
            && !flags.iter().any(|flag| flag == "noStrict")
        {
            out.push_str("\"use strict\";\n");
            out.push_str(&src[..end]);
            out.push('\n');
        } else {
            out.push_str(&src[..end]);
            out.push('\n');
        }
    } else if flags.iter().any(|flag| flag == "onlyStrict")
        && !flags.iter().any(|flag| flag == "noStrict")
    {
        out.push_str("\"use strict\";\n");
    }

    out.push_str(BASE_PRELUDE);
    out.push_str(V2_BASE_ADDITIONS);
    if inc.iter().any(|x| x == "propertyHelper.js") {
        out.push_str(PROPERTY_HELPER_PRELUDE);
    }
    if inc.iter().any(|x| x == "detachArrayBuffer.js") {
        out.push_str(DETACH_PRELUDE_V2);
    }
    if inc.iter().any(|x| x == "isConstructor.js") {
        out.push_str(IS_CONSTRUCTOR_PRELUDE);
    }
    push_helper_preludes(&mut out, &inc);
    out.push('\n');
    if let Some((end, _)) = directive_prologue(src) {
        out.push_str(&src[end..]);
    } else {
        out.push_str(src);
    }
    out
}

/// Frozen v1 preprocessing, retained only for explicit before/after replay.
pub fn preprocess_v1(src: &str) -> String {
    let inc = includes_v1(src);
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
        // v2 preserves the test's original directive verbatim ahead of the
        // generated prelude instead of rewriting it to a canonical form.
        let out = preprocess("'use strict';\nassert(true);");
        let marker = out.find("/* starail-engine test262 prelude:").expect("prelude");
        let directive = out.find("'use strict';").expect("original directive");
        assert!(directive < marker, "directive must precede the prelude");
        assert_eq!(out.matches("use strict").count(), 1, "directive must not be duplicated");
    }

    #[test]
    fn strict_directive_after_frontmatter_precedes_prelude_once() {
        let src = "/*---\ndescription: strict directive after frontmatter\n---*/\n\
                   'use strict';\nassert(true);";
        let out = preprocess(src);
        let marker = out.find("/* starail-engine test262 prelude:").expect("prelude");
        let directive = out.find("'use strict';").expect("original directive");
        assert!(directive < marker, "directive was displaced by the prelude");
        assert_eq!(out.matches("use strict").count(), 1, "directive must not be duplicated");
    }

    #[test]
    fn only_strict_multiline_flag_injects_directive_before_prelude() {
        let src = "/*---\nflags:\n  - onlyStrict\n---*/\nassert(true);";
        let out = preprocess(src);
        assert!(out.starts_with("\"use strict\";\n"));
        assert_eq!(out.matches("use strict").count(), 1);
    }

    #[test]
    fn no_strict_wins_over_conflicting_only_strict_flag() {
        let src = "/*---\nflags: [onlyStrict, noStrict]\n---*/\nassert(true);";
        let out = preprocess(src);
        assert!(!out.starts_with("\"use strict\";\n"));
    }

    #[test]
    fn cr_only_frontmatter_parses_includes_and_flags() {
        let src = "/*---\rincludes:\r  - propertyHelper.js\rflags:\r  - onlyStrict\r---*/\rassert(true);";
        assert_eq!(includes(src), vec!["propertyHelper.js"]);
        let out = preprocess(src);
        assert!(out.starts_with("\"use strict\";\n"));
        assert!(out.contains("function verifyProperty"));
    }

    #[test]
    fn supported_includes_list() {
        assert!(is_supported_include("assert.js"));
        assert!(is_supported_include("sta.js"));
        assert!(is_supported_include("compareArray.js"));
        assert!(is_supported_include("propertyHelper.js"));
        assert!(is_supported_include("detachArrayBuffer.js"));
        assert!(is_supported_include("isConstructor.js"));
        assert!(is_supported_include("temporalHelpers.js"));
        assert!(!is_supported_include("asyncHelpers.js"));
    }

    #[test]
    fn temporal_helpers_include_is_registered_and_referenced() {
        // v1 stays frozen (the include was unsupported there).
        assert!(!is_supported_include_v1("temporalHelpers.js"));
        let src = "/*---\nincludes: [assert.js, temporalHelpers.js]\n---*/\n\
                   TemporalHelpers.assertPlainDate({}, 2020, 1, '01', 1);";
        let inc = includes(src);
        assert!(inc.iter().any(|x| x == "temporalHelpers.js"));
        let out = preprocess(src);
        assert!(out.contains("globalThis.TemporalHelpers = TH"));
        assert!(out.contains("TemporalHelpers.assertPlainDate({}, 2020, 1, '01', 1);"));

        let without = preprocess("/*---\nincludes: [assert.js]\n---*/\nassert(true);");
        assert!(!without.contains("globalThis.TemporalHelpers"));
    }
}

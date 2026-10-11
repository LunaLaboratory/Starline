/**
 * luna-test-mini — minimal expect engine.
 *
 * Clean-room implementation. Semantics follow the public, widely documented
 * Jest/Vitest-compatible matcher surface (see README "Spec provenance").
 * Only Node.js standard modules are used.
 */

export class AssertionError extends Error {
  actual: unknown;
  expected: unknown;
  operator: string;
  diff: string;

  constructor(message: string, actual: unknown, expected: unknown, operator: string, diff: string) {
    super(message);
    this.name = "AssertionError";
    this.actual = actual;
    this.expected = expected;
    this.operator = operator;
    this.diff = diff;
  }
}

/* ------------------------------------------------------------------ *
 * value formatting (pretty-print for diffs)
 * ------------------------------------------------------------------ */

export function stringify(value: unknown, depth: number = 0, seen: Set<object> = new Set()): string {
  if (value === null) return "null";
  if (value === undefined) return "undefined";
  if (isMatcher(value)) return value.toString();

  const type = typeof value;
  if (type === "string") return JSON.stringify(value);
  if (type === "number" || type === "boolean" || type === "bigint") return String(value);
  if (type === "symbol") return value.toString();
  if (type === "function") {
    const fn = value as { name?: string };
    return `[Function ${fn.name || "anonymous"}]`;
  }
  if (value instanceof RegExp) return value.toString();
  if (value instanceof Date) return value.toISOString();

  if (type === "object") {
    const obj = value as object;
    if (seen.has(obj)) return "[Circular]";
    seen.add(obj);
    try {
      if (Array.isArray(obj)) {
        const items = (obj as unknown[]).map((item) => stringify(item, depth + 1, seen));
        return `[ ${items.join(", ")} ]`;
      }
      if (obj instanceof Error) {
        return `${obj.name}: ${obj.message}`;
      }
      if (obj instanceof Map) {
        const items: string[] = [];
        for (const [k, v] of obj as Map<unknown, unknown>) {
          items.push(`${stringify(k, depth + 1, seen)} => ${stringify(v, depth + 1, seen)}`);
        }
        return `Map { ${items.join(", ")} }`;
      }
      if (obj instanceof Set) {
        const items: string[] = [];
        for (const v of obj as Set<unknown>) {
          items.push(stringify(v, depth + 1, seen));
        }
        return `Set { ${items.join(", ")} }`;
      }
      const entries = Object.keys(obj as Record<string, unknown>).map(
        (key) => `${key}: ${stringify((obj as Record<string, unknown>)[key], depth + 1, seen)}`,
      );
      return `{ ${entries.join(", ")} }`;
    } finally {
      seen.delete(obj);
    }
  }
  return String(value);
}

/* ------------------------------------------------------------------ *
 * multi-line pretty print (used for diffs)
 * ------------------------------------------------------------------ */

function quoteKey(key: string): string {
  return /^[A-Za-z_$][A-Za-z0-9_$]*$/.test(key) ? key : JSON.stringify(key);
}

function indentBlock(text: string, pad: string): string {
  return text
    .split("\n")
    .map((line) => `${pad}${line}`)
    .join("\n");
}

function isPlainContainer(value: unknown): boolean {
  if (Array.isArray(value)) return true;
  return (
    typeof value === "object" &&
    value !== null &&
    !(value instanceof Map) &&
    !(value instanceof Set) &&
    !(value instanceof RegExp) &&
    !(value instanceof Date) &&
    !(value instanceof Error) &&
    !isMatcher(value)
  );
}

function prettyLines(value: unknown, depth: number, seen: Set<object>): string {
  const pad = "  ".repeat(depth);

  if (value === null) return "null";
  if (value === undefined) return "undefined";
  if (isMatcher(value)) return value.toString();

  if (Array.isArray(value)) {
    const items = value as unknown[];
    if (items.length === 0) return "[]";
    if (!items.some(isPlainContainer)) return `[ ${items.map((i) => stringify(i, depth, seen)).join(", ")} ]`;
    const body = items
      .map((item) => `${pad}  ${indentBlock(prettyLines(item, depth + 1, seen), pad)}`)
      .join(",\n");
    return `[\n${body},\n${pad}]`;
  }

  if (isPlainContainer(value)) {
    const obj = value as Record<string, unknown>;
    if (seen.has(obj)) return "[Circular]";
    const keys = Object.keys(obj);
    if (keys.length === 0) return "{}";
    if (!keys.some((key) => isPlainContainer(obj[key]))) {
      return `{ ${keys.map((key) => `${quoteKey(key)}: ${stringify(obj[key], depth, seen)}`).join(", ")} }`;
    }
    seen.add(obj);
    try {
      const body = keys
        .map((key) => `${pad}  ${quoteKey(key)}: ${indentBlock(prettyLines(obj[key], depth + 1, seen), pad)}`)
        .join(",\n");
      return `{\n${body},\n${pad}}`;
    } finally {
      seen.delete(obj);
    }
  }

  return stringify(value, depth, seen);
}

/** Multi-line rendering used as the basis of the diff shown on failure. */
export function prettyStringify(value: unknown, depth: number = 0): string {
  return prettyLines(value, depth, new Set<object>());
}

/* ------------------------------------------------------------------ *
 * diff generation (unified, line oriented)
 * ------------------------------------------------------------------ */

function splitLines(text: string): string[] {
  if (text === "") return [];
  return text.split("\n");
}

/** Small LCS diff over lines. */
function lineDiff(a: string[], b: string[]): Array<{ kind: "same" | "del" | "add"; text: string }> {
  const n = a.length;
  const m = b.length;
  const table: number[][] = Array.from({ length: n + 1 }, () => new Array<number>(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      table[i][j] = a[i] === b[j] ? table[i + 1][j + 1] + 1 : Math.max(table[i + 1][j], table[i][j + 1]);
    }
  }
  const out: Array<{ kind: "same" | "del" | "add"; text: string }> = [];
  let i = 0;
  let j = 0;
  while (i < n && j < m) {
    if (a[i] === b[j]) {
      out.push({ kind: "same", text: a[i] });
      i++;
      j++;
    } else if (table[i + 1][j] >= table[i][j + 1]) {
      out.push({ kind: "del", text: a[i] });
      i++;
    } else {
      out.push({ kind: "add", text: b[j] });
      j++;
    }
  }
  while (i < n) out.push({ kind: "del", text: a[i++] });
  while (j < m) out.push({ kind: "add", text: b[j++] });
  return out;
}

export function diffStrings(actualStr: string, expectedStr: string): string {
  const a = splitLines(actualStr);
  const b = splitLines(expectedStr);
  const ops = lineDiff(a, b);
  const lines = ops.map((op) => {
    if (op.kind === "same") return `  ${op.text}`;
    return `${op.kind === "del" ? "- " : "+ "}${op.text}`;
  });
  return lines.join("\n");
}

export function makeDiff(actual: unknown, expected: unknown): string {
  return diffStrings(prettyStringify(actual), prettyStringify(expected));
}

/* ------------------------------------------------------------------ *
 * deep equality
 * ------------------------------------------------------------------ */

function isObjectLike(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function ownEnumerableKeys(obj: object): string[] {
  const keys = Object.keys(obj as Record<string, unknown>);
  const symbols = Object.getOwnPropertySymbols(obj).filter((sym) => {
    const desc = Object.getOwnPropertyDescriptor(obj, sym);
    return desc ? desc.enumerable : false;
  });
  return [...keys, ...(symbols as unknown as string[])];
}

export function equals(
  actual: unknown,
  expected: unknown,
  depth: number = 0,
  seen: Array<[object, object]> = [],
): boolean {
  if (Object.is(actual, expected)) return true;

  // Asymmetric matcher: the *expected* side may be a matcher object.
  if (isMatcher(expected)) return expected.matches(actual);

  if (!isObjectLike(actual) || !isObjectLike(expected)) return false;

  if (depth > 100) return false;

  // Already comparing this exact pair -> assume equal (handles cycles).
  for (const [seenA, seenE] of seen) {
    if (seenA === actual && seenE === expected) return true;
  }
  seen.push([actual, expected]);
  try {
    return compareObjects(actual, expected, depth, seen);
  } finally {
    seen.pop();
  }
}

function compareObjects(
  actual: Record<string, unknown> & object,
  expected: Record<string, unknown> & object,
  depth: number,
  seen: Array<[object, object]>,
): boolean {
  const actualIsArray = Array.isArray(actual);
  const expectedIsArray = Array.isArray(expected);
  if (actualIsArray !== expectedIsArray) return false;

  const aCtor = (actual as { constructor?: unknown }).constructor;
  const eCtor = (expected as { constructor?: unknown }).constructor;
  if (aCtor !== eCtor) {
    const structuralCtor = actual instanceof Map || actual instanceof Set;
    if (!structuralCtor && aCtor !== Object && eCtor !== Object) return false;
  }

  if (actual instanceof Date) return actual.getTime() === (expected as Date).getTime();
  if (actual instanceof RegExp) return actual.toString() === (expected as RegExp).toString();

  if (actual instanceof Error) {
    if (!(expected instanceof Error)) return false;
    return actual.message === expected.message && actual.name === expected.name;
  }

  if (actual instanceof Map) {
    if (!(expected instanceof Map)) return false;
    if (actual.size !== expected.size) return false;
    for (const [key, value] of actual) {
      if (!expected.has(key)) return false;
      if (!equals(value, expected.get(key), depth + 1, seen)) return false;
    }
    return true;
  }

  if (actual instanceof Set) {
    if (!(expected instanceof Set)) return false;
    if (actual.size !== expected.size) return false;
    for (const value of actual) {
      let found = false;
      for (const other of expected) {
        if (equals(value, other, depth + 1, seen)) {
          found = true;
          break;
        }
      }
      if (!found) return false;
    }
    return true;
  }

  const actualKeys = ownEnumerableKeys(actual);
  const expectedKeys = ownEnumerableKeys(expected);
  if (actualKeys.length !== expectedKeys.length) return false;

  for (const key of expectedKeys) {
    if (!Object.prototype.hasOwnProperty.call(actual, key)) return false;
    if (!equals((actual as Record<string, unknown>)[key], (expected as Record<string, unknown>)[key], depth + 1, seen)) {
      return false;
    }
  }

  for (const key of actualKeys) {
    if (!Object.prototype.hasOwnProperty.call(expected, key)) return false;
  }
  return true;
}

/* ------------------------------------------------------------------ *
 * asymmetric matchers (minimal: expect.any / expect.anything)
 * ------------------------------------------------------------------ */

interface AsymmetricMatcher {
  matches(other: unknown): boolean;
  toString(): string;
}

/** Registry used to recognise asymmetric matchers without leaking keys. */
const asymmetricRegistry = new WeakSet<object>();

function isMatcher(value: unknown): value is AsymmetricMatcher {
  if (!isObjectLike(value)) return false;
  return asymmetricRegistry.has(value) && typeof (value as { matches?: unknown }).matches === "function";
}

function registerAsymmetric<T extends object>(matcher: T): T {
  asymmetricRegistry.add(matcher);
  return matcher;
}

class AnyMatcher implements AsymmetricMatcher {
  #sample: unknown;
  constructor(sample: unknown) {
    this.#sample = sample;
    registerAsymmetric(this);
  }
  matches(other: unknown): boolean {
    const sample = this.#sample;
    if (sample === String) return typeof other === "string" || other instanceof String;
    if (sample === Number) return typeof other === "number" || other instanceof Number;
    if (sample === Boolean) return typeof other === "boolean" || other instanceof Boolean;
    if (sample === BigInt) return typeof other === "bigint";
    if (sample === Function) return typeof other === "function";
    if (sample === Object) return isObjectLike(other);
    if (typeof sample === "function") return other instanceof (sample as new () => unknown);
    return equals(other, sample);
  }
  toString(): string {
    const sample = this.#sample as { name?: string };
    return `Any<${sample?.name || stringify(sample)}>`;
  }
}

class AnythingMatcher implements AsymmetricMatcher {
  constructor() {
    registerAsymmetric(this);
  }
  matches(other: unknown): boolean {
    return other !== null && other !== undefined;
  }
  toString(): string {
    return "Anything";
  }
}

/* ------------------------------------------------------------------ *
 * matcher definitions
 * ------------------------------------------------------------------ */

interface MatcherContext {
  actual: unknown;
  isNot: boolean;
}

type MatcherFn = (ctx: MatcherContext, args: unknown[]) => void;

function fail(message: string, actual: unknown, expected: unknown, diff?: string): never {
  throw new AssertionError(message, actual, expected, "!", diff ?? makeDiff(actual, expected));
}

function describeMismatch(ctx: MatcherContext, verb: string, actual: unknown, expected: unknown): never {
  const not = ctx.isNot ? "not " : "";
  fail(`expected ${stringify(actual)} ${not}to ${verb}`, actual, expected);
}

const matchers: Record<string, MatcherFn> = {
  /* --- strict identity ------------------------------------------- */
  toBe(ctx, args) {
    const [expected] = args;
    const ok = Object.is(ctx.actual, expected);
    if (ctx.isNot ? ok : !ok) {
      describeMismatch(ctx, "be (Object.is)", ctx.actual, expected);
    }
  },

  /* --- deep equality --------------------------------------------- */
  toEqual(ctx, args) {
    const [expected] = args;
    const ok = equals(ctx.actual, expected);
    if (ctx.isNot ? ok : !ok) {
      const not = ctx.isNot ? "not " : "";
      fail(
        `expected ${stringify(ctx.actual)} ${not}to deeply equal ${stringify(expected)}`,
        ctx.actual,
        expected,
        makeDiff(ctx.actual, expected),
      );
    }
  },

  /* --- truthiness ------------------------------------------------- */
  toBeTruthy(ctx) {
    const ok = Boolean(ctx.actual);
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} ${ctx.isNot ? "not " : ""}to be truthy`, ctx.actual, true);
    }
  },
  toBeFalsy(ctx) {
    const ok = !ctx.actual;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} ${ctx.isNot ? "not " : ""}to be falsy`, ctx.actual, false);
    }
  },
  toBeNull(ctx) {
    const ok = ctx.actual === null;
    if (ctx.isNot ? ok : !ok) fail(`expected ${stringify(ctx.actual)} to be null`, ctx.actual, null);
  },
  toBeUndefined(ctx) {
    const ok = ctx.actual === undefined;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to be undefined`, ctx.actual, undefined);
    }
  },
  toBeDefined(ctx) {
    const ok = ctx.actual !== undefined;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to be defined`, ctx.actual, undefined);
    }
  },
  toBeNaN(ctx) {
    const ok = Number.isNaN(ctx.actual);
    if (ctx.isNot ? ok : !ok) fail(`expected ${stringify(ctx.actual)} to be NaN`, ctx.actual, NaN);
  },

  /* --- numbers ---------------------------------------------------- */
  toBeGreaterThan(ctx, args) {
    const [expected] = args as [number];
    const ok = typeof ctx.actual === "number" && ctx.actual > expected;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to be greater than ${stringify(expected)}`, ctx.actual, expected);
    }
  },
  toBeGreaterThanOrEqual(ctx, args) {
    const [expected] = args as [number];
    const ok = typeof ctx.actual === "number" && ctx.actual >= expected;
    if (ctx.isNot ? ok : !ok) {
      fail(
        `expected ${stringify(ctx.actual)} to be greater than or equal to ${stringify(expected)}`,
        ctx.actual,
        expected,
      );
    }
  },
  toBeLessThan(ctx, args) {
    const [expected] = args as [number];
    const ok = typeof ctx.actual === "number" && ctx.actual < expected;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to be less than ${stringify(expected)}`, ctx.actual, expected);
    }
  },
  toBeLessThanOrEqual(ctx, args) {
    const [expected] = args as [number];
    const ok = typeof ctx.actual === "number" && ctx.actual <= expected;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to be less than or equal to ${stringify(expected)}`, ctx.actual, expected);
    }
  },
  toBeCloseTo(ctx, args) {
    const [expected, digits = 2] = args as [number, number?];
    const ok = typeof ctx.actual === "number" && Math.abs(ctx.actual - expected) < Math.pow(10, -digits) / 2;
    if (ctx.isNot ? ok : !ok) {
      fail(
        `expected ${stringify(ctx.actual)} to be close to ${stringify(expected)} (${digits} digits)`,
        ctx.actual,
        expected,
      );
    }
  },

  /* --- strings / collections -------------------------------------- */
  toContain(ctx, args) {
    const [expected] = args;
    let ok = false;
    if (typeof ctx.actual === "string") ok = ctx.actual.includes(String(expected));
    else if (Array.isArray(ctx.actual)) ok = (ctx.actual as unknown[]).some((item) => equals(item, expected));
    else if (ctx.actual instanceof Set) ok = (ctx.actual as Set<unknown>).has(expected);
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to contain ${stringify(expected)}`, ctx.actual, expected);
    }
  },
  toHaveLength(ctx, args) {
    const [expected] = args as [number];
    const len = (ctx.actual as { length?: unknown })?.length;
    const ok = len === expected;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to have length ${expected} (got ${stringify(len)})`, ctx.actual, expected);
    }
  },

  /* --- object shape ----------------------------------------------- */
  toHaveProperty(ctx, args) {
    const [path, expected] = args as [string, unknown?];
    const parts = Array.isArray(path) ? (path as string[]) : String(path).split(".");
    let cursor: unknown = ctx.actual;
    let found = true;
    for (const part of parts) {
      if (!isObjectLike(cursor) || !(part in (cursor as Record<string, unknown>))) {
        found = false;
        break;
      }
      cursor = (cursor as Record<string, unknown>)[part];
    }
    const valueMatches = args.length < 2 || equals(cursor, expected);
    const ok = found && valueMatches;
    if (ctx.isNot ? ok : !ok) {
      fail(
        `expected ${stringify(ctx.actual)} ${ctx.isNot ? "not " : ""}to have property "${String(path)}"`,
        ctx.actual,
        expected,
      );
    }
  },

  /* --- throwing --------------------------------------------------- */
  toThrow(ctx, args) {
    const expected = args.length > 0 ? args[0] : undefined;
    let thrown: unknown;
    let didThrow = false;
    try {
      const fn = ctx.actual as () => unknown;
      if (typeof fn !== "function") {
        fail(`expected ${stringify(ctx.actual)} to be a function`, ctx.actual, expected);
      }
      const result = fn();
      if (result instanceof Promise) fail(`expected function to throw synchronously, but it returned a promise`, ctx.actual, expected);
    } catch (error) {
      didThrow = true;
      thrown = error;
    }

    if (args.length === 0) {
      const ok = didThrow;
      if (ctx.isNot ? ok : !ok) {
        fail(`expected function ${ctx.isNot ? "not " : ""}to throw`, ctx.actual, undefined);
      }
      return;
    }

    const expectedError = expected as Error | string | RegExp;
    let matches = false;
    if (didThrow) {
      if (expectedError instanceof RegExp) {
        matches = expectedError.test(errorMessage(thrown));
      } else if (typeof expectedError === "string") {
        matches = errorMessage(thrown).includes(expectedError);
      } else if (typeof expectedError === "function") {
        matches = thrown instanceof (expectedError as new (...args: never[]) => unknown);
      } else {
        matches = errorMessage(thrown) === String(expectedError);
      }
    }

    if (ctx.isNot ? matches : !matches) {
      fail(
        `expected function ${ctx.isNot ? "not " : ""}to throw ${stringify(expectedError)}` +
          (didThrow ? ` but threw ${stringify(errorMessage(thrown))}` : " but it did not throw"),
        ctx.actual,
        expectedError,
      );
    }
  },

  /* --- string matching -------------------------------------------- */
  toMatch(ctx, args) {
    const [expected] = args;
    const ok = typeof ctx.actual === "string";
    const pattern = expected instanceof RegExp ? expected : new RegExp(escapeRegExp(String(expected)));
    const matched = ok && pattern.test(String(ctx.actual));
    if (ctx.isNot ? matched : !matched) {
      fail(`expected ${stringify(ctx.actual)} to match ${stringify(expected)}`, ctx.actual, expected);
    }
  },

  /* --- instance --------------------------------------------------- */
  toBeInstanceOf(ctx, args) {
    const [ctor] = args as [new (...args: never[]) => unknown];
    const ok = typeof ctor === "function" && ctx.actual instanceof ctor;
    if (ctx.isNot ? ok : !ok) {
      fail(`expected ${stringify(ctx.actual)} to be instance of ${ctor?.name ?? stringify(ctor)}`, ctx.actual, ctor);
    }
  },
};

function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}

function errorMatches(error: unknown, expected: unknown): boolean {
  if (expected instanceof RegExp) return expected.test(errorMessage(error));
  if (typeof expected === "string") return errorMessage(error).includes(expected);
  if (typeof expected === "function") return error instanceof (expected as new (...args: never[]) => unknown);
  return errorMessage(error) === String(expected);
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/* ------------------------------------------------------------------ *
 * public expect()
 * ------------------------------------------------------------------ */

function buildAsyncExpectation(
  source: Promise<unknown>,
  mode: "resolves" | "rejects",
): Record<string, unknown> {
  // For `rejects`, a rejection becomes the asserted value; for `resolves` the
  // fulfilled value is asserted and a rejection propagates as a failure.
  const settled =
    mode === "rejects"
      ? source.then(
          (value) => {
            throw new Error(`expected promise to reject, but it resolved with ${stringify(value)}`);
          },
          (error) => error,
        )
      : source;
  const target: Record<string, unknown> = {};
  for (const [name, fn] of Object.entries(matchers)) {
    target[name] = (...args: unknown[]) => settled.then((value) => (fn as MatcherFn)({ actual: value, isNot: false }, args));
  }
  return target;
}

function buildExpectation(actual: unknown, isNot: boolean): Record<string, unknown> {
  const target: Record<string, unknown> = {};

  for (const [name, fn] of Object.entries(matchers)) {
    target[name] = (...args: unknown[]) => (fn as MatcherFn)({ actual, isNot }, args);
  }

  // `resolves` / `rejects` return an async assertion chain:
  // `await expect(p).resolves.toBe(1)`
  if (!isNot) {
    Object.defineProperty(target, "resolves", {
      get() {
        return buildAsyncExpectation(Promise.resolve(actual as Promise<unknown>), "resolves");
      },
      enumerable: false,
    });
    Object.defineProperty(target, "rejects", {
      get() {
        return buildAsyncExpectation(Promise.resolve(actual as Promise<unknown>), "rejects");
      },
      enumerable: false,
    });
  }

  if (!isNot) {
    Object.defineProperty(target, "not", {
      get() {
        return buildExpectation(actual, true);
      },
      enumerable: false,
    });
  }

  return target;
}

export interface Expect {
  (actual: unknown): Record<string, unknown>;
  /** Asymmetric matchers usable inside toEqual/toEqual arguments. */
  any(sample: unknown): AsymmetricMatcher;
  anything(): AsymmetricMatcher;
  fail(message: string): never;
}

export const expect: Expect = Object.assign(
  (actual: unknown) => buildExpectation(actual, false),
  {
    any(sample: unknown) {
      return new AnyMatcher(sample);
    },
    anything() {
      return new AnythingMatcher();
    },
    fail(message: string): never {
      throw new AssertionError(message, undefined, undefined, "fail", "");
    },
  },
);

export const matcherNames = Object.keys(matchers);

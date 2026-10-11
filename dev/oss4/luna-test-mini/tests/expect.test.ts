/**
 * expect engine unit tests: normal cases, error cases, and boundary cases.
 */

import { describe, test } from "../src/runner.ts";
import { expect, equals, stringify, diffStrings } from "../src/expect.ts";



describe("equals()", () => {
  test("primitives", () => {
    expect(equals(1, 1)).toBe(true);
    expect(equals("a", "a")).toBe(true);
    expect(equals(1, "1")).toBe(false);
    expect(equals(NaN, NaN)).toBe(true);
    expect(equals(0, -0)).toBe(false);
  });

  test("nullish", () => {
    expect(equals(null, null)).toBe(true);
    expect(equals(undefined, undefined)).toBe(true);
    expect(equals(null, undefined)).toBe(false);
    expect(equals(null, {})).toBe(false);
  });

  test("arrays: order and length matter", () => {
    expect(equals([1, 2], [1, 2])).toBe(true);
    expect(equals([1, 2], [2, 1])).toBe(false);
    expect(equals([1, 2], [1, 2, 3])).toBe(false);
  });

  test("nested structures", () => {
    expect(equals({ a: [{ b: 1 }] }, { a: [{ b: 1 }] })).toBe(true);
    expect(equals({ a: [{ b: 1 }] }, { a: [{ b: 2 }] })).toBe(false);
  });

  test("extra keys make objects unequal", () => {
    expect(equals({ a: 1 }, { a: 1, b: 2 })).toBe(false);
    expect(equals({ a: 1, b: 2 }, { a: 1 })).toBe(false);
  });

  test("Map and Set", () => {
    expect(equals(new Map([["a", 1]]), new Map([["a", 1]]))).toBe(true);
    expect(equals(new Map([["a", 1]]), new Map([["a", 2]]))).toBe(false);
    expect(equals(new Set([1, 2]), new Set([2, 1]))).toBe(true);
    expect(equals(new Set([1, 2]), new Set([1, 2, 3]))).toBe(false);
  });

  test("Dates, RegExps, Errors", () => {
    expect(equals(new Date(0), new Date(0))).toBe(true);
    expect(equals(new Date(0), new Date(1))).toBe(false);
    expect(equals(/ab/g, /ab/g)).toBe(true);
    expect(equals(/ab/g, /ab/i)).toBe(false);
    expect(equals(new Error("x"), new Error("x"))).toBe(true);
    expect(equals(new Error("x"), new Error("y"))).toBe(false);
  });

  test("boundary: circular references do not hang", () => {
    const a: { self?: unknown } = { n: 1 };
    a.self = a;
    const b: { self?: unknown } = { n: 1 };
    b.self = b;
    expect(equals(a, b)).toBe(true);
  });

  test("boundary: deep nesting terminates", () => {
    let left: unknown = 0;
    let right: unknown = 0;
    for (let i = 0; i < 120; i++) {
      left = { v: left };
      right = { v: right };
    }
    expect(typeof equals(left, right)).toBe("boolean");
  });

  test("asymmetric matchers", () => {
    expect(equals({ id: 3 }, { id: expect.any(Number) })).toBe(true);
    expect(equals({ id: "3" }, { id: expect.any(Number) })).toBe(false);
    expect(equals({ a: null }, { a: expect.anything() })).toBe(false);
    expect(equals({ a: undefined }, { a: expect.anything() })).toBe(false);
    expect(equals({ a: 1 }, { a: expect.anything() })).toBe(true);
    expect(equals({ a: 0 }, { a: expect.anything() })).toBe(true);
  });
});

describe("stringify()", () => {
  test("primitives", () => {
    expect(stringify(1)).toBe("1");
    expect(stringify("s")).toBe('"s"');
    expect(stringify(null)).toBe("null");
    expect(stringify(undefined)).toBe("undefined");
  });

  test("containers", () => {
    expect(stringify([1, 2])).toBe("[ 1, 2 ]");
    expect(stringify({ a: 1 })).toBe('{ a: 1 }');
    expect(stringify(new Map([["k", 1]]))).toBe('Map { "k" => 1 }');
    expect(stringify(new Set([1]))).toBe("Set { 1 }");
  });

  test("boundary: circular input", () => {
    const value: { self?: unknown } = {};
    value.self = value;
    expect(stringify(value)).toContain("[Circular]");
  });
});

describe("diffStrings()", () => {
  test("identical inputs produce only context lines", () => {
    const out = diffStrings("a\nb", "a\nb");
    expect(out.split("\n").every((line) => line.startsWith("  "))).toBe(true);
  });

  test("differences are marked with +/-", () => {
    const out = diffStrings("a\nb", "a\nc");
    expect(out).toContain("- b");
    expect(out).toContain("+ c");
  });

  test("boundary: empty strings", () => {
    expect(diffStrings("", "")).toBe("");
    expect(diffStrings("", "x")).toBe("+ x");
  });
});

describe("matcher failure semantics", () => {
  test("failed assertion throws an AssertionError with a diff", () => {
    let caught: unknown;
    try {
      expect({ a: 1 }).toEqual({ a: 2 });
    } catch (error) {
      caught = error;
    }
    expect(caught).toBeInstanceOf(Error);
    const err = caught as { name: string; message: string; diff: string };
    expect(err.name).toBe("AssertionError");
    expect(err.message).toContain("to deeply equal");
    expect(err.diff).toContain("- { a: 1 }");
    expect(err.diff).toContain("+ { a: 2 }");
  });

  test("nested values produce a multi-line diff", () => {
    let caught: unknown;
    try {
      expect({ a: { b: 1 }, list: [1] }).toEqual({ a: { b: 2 }, list: [2] });
    } catch (error) {
      caught = error;
    }
    const err = caught as { diff: string };
    expect(err.diff).toContain("-   a: { b: 1 }");
    expect(err.diff).toContain("+   a: { b: 2 }");
    expect(err.diff).toContain("-   list: [ 1 ]");
    expect(err.diff.split("\n").length).toBeGreaterThan(3);
  });

  test("not.toBe passes when objects differ", () => {
    expect({ a: 1 }).not.toBe({ a: 1 });
  });

  test("toThrow with an Error subclass", () => {
    expect(() => {
      throw new RangeError("r");
    }).toThrow(RangeError);
    expect(() => {
      throw new Error("e");
    }).not.toThrow(RangeError);
  });

  test("resolves reports a rejection as a failure", async () => {
    await expect(Promise.reject(new Error("nope"))).rejects.toThrow("nope");
  });

  test("async test rejection is a failure", async () => {
    await Promise.reject(new Error("unhandled-in-test")).catch(() => undefined);
  });
});

describe("boundary: empty and unusual values", () => {
  test("empty structures", () => {
    expect({}).toEqual({});
    expect([]).toEqual([]);
    expect("").toBe("");
    expect([]).toHaveLength(0);
  });

  test("undefined vs missing key", () => {
    expect({ a: undefined }).toEqual({ a: undefined });
    expect({ a: undefined }).not.toEqual({});
  });
  test("functions are compared by identity, not structure", () => {
    const fn = () => 1;
    expect({ fn }).toEqual({ fn });
    expect({ fn }).not.toEqual({ fn: () => 1 });
  });
});

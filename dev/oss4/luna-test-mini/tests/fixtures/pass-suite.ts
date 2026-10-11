/**
 * Fixture: all assertions pass. Used to demonstrate exit code 0.
 */

import { describe, test, beforeEach, afterEach } from "../../src/runner.ts";
import { expect } from "../../src/expect.ts";

describe("arithmetic and identity", () => {
  test("toBe uses Object.is", () => {
    expect(1 + 1).toBe(2);
    expect(NaN).toBe(NaN);
    expect("a" + "b").toBe("ab");
  });

  test("toEqual does structural comparison", () => {
    expect({ a: 1, b: [1, 2, { c: 3 }] }).toEqual({ a: 1, b: [1, 2, { c: 3 }] });
    expect(new Map([["k", 1]])).toEqual(new Map([["k", 1]]));
    expect(new Set([1, 2, 3])).toEqual(new Set([3, 2, 1]));
  });

  test("truthiness", () => {
    expect(0).toBeFalsy();
    expect("").toBeFalsy();
    expect(null).toBeFalsy();
    expect(1).toBeTruthy();
    expect("x").toBeTruthy();
    expect([]).toBeTruthy();
  });

  test("collections", () => {
    expect([1, 2, 3]).toHaveLength(3);
    expect([1, 2, 3]).toContain(2);
    expect("hello world").toContain("world");
    expect(new Set(["a"])).toContain("a");
  });

  test("numbers", () => {
    expect(10).toBeGreaterThan(5);
    expect(10).toBeGreaterThanOrEqual(10);
    expect(2).toBeLessThan(3);
    expect(0.1 + 0.2).toBeCloseTo(0.3, 10);
  });

  test("objects", () => {
    expect({ a: { b: 2 } }).toHaveProperty("a.b", 2);
    expect(new Error("boom")).toBeInstanceOf(Error);
  });

  test("strings and regex", () => {
    expect("luna-test-mini").toMatch(/^luna/);
    expect("luna").toMatch("luna");
  });

  test("not modifier inverts", () => {
    expect(1).not.toBe(2);
    expect({ a: 1 }).not.toEqual({ a: 2 });
    expect(5).not.toBeTruthy === undefined; // sanity: property access
    expect(false).not.toBeTruthy();
    expect([1]).not.toContain(9);
    expect("abc").not.toHaveLength(4);
  });

  test("skip and todo are not failures", () => {
    expect(true).toBe(true);
  });
});

describe("skip and only options", () => {
  test("explicit skip", { skip: true }, () => {
    throw new Error("must not run");
  });

  test("todo without fn");
});describe("throwing", () => {
  test("toThrow matches message substring", () => {
    expect(() => {
      throw new Error("disk full");
    }).toThrow("disk full");
  });

  test("toThrow matches regex", () => {
    expect(() => {
      throw new TypeError("bad code 42");
    }).toThrow(/code \d+/);
  });

  test("toThrow matches error class", () => {
    expect(() => {
      throw new RangeError("out");
    }).toThrow(RangeError);
  });

  test("not.toThrow when nothing is thrown", () => {
    expect(() => 1).not.toThrow();
  });
});

describe("async", () => {
  test("resolves asserts on the fulfilled value", async () => {
    await expect(Promise.resolve(42)).resolves.toBe(42);
    await expect(Promise.resolve({ a: 1 })).resolves.toEqual({ a: 1 });
  });

  test("rejects asserts on the rejection", async () => {
    await expect(Promise.reject(new Error("nope"))).rejects.toThrow("nope");
  });
});

describe("asymmetric matchers", () => {
  test("expect.any", () => {
    expect({ id: 7, name: "x" }).toEqual({ id: expect.any(Number), name: expect.any(String) });
  });

  test("expect.anything", () => {
    expect({ a: 1 }).toEqual({ a: expect.anything() });
  });
});

describe("hooks", () => {
  let log: string[];

  beforeEach(() => {
    log = ["beforeEach"];
  });

  afterEach(() => {
    log.push("afterEach");
  });

  test("hooks run around each test", () => {
    expect(log).toEqual(["beforeEach"]);
    log.push("test");
  });

  test("hooks are re-applied", () => {
    expect(log).toEqual(["beforeEach"]);
  });
});

describe("nested suites", () => {
  let trace: string[] = [];

  describe("inner", () => {
    beforeEach(() => {
      trace.push("inner");
    });

    test("runs both beforeEach in order", () => {
      expect(trace).toEqual(["inner"]);
    });
  });
});

describe("skip and only options", () => {
  test("explicit skip", { skip: true }, () => {
    throw new Error("must not run");
  });

  test("todo without fn");
});

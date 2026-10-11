/**
 * Fixture: intentionally failing assertions. Used to demonstrate exit code 1,
 * diff output, and file:line reporting. Run with:
 *   node src/cli.ts tests/fail.test.ts
 */

import { describe, test } from "../../src/runner.ts";
import { expect } from "../../src/expect.ts";

describe("intentional failures", () => {
  test("toBe mismatch (Object.is)", () => {
    expect(2 + 2).toBe(5);
  });

  test("toEqual mismatch shows a diff", () => {
    expect({ name: "luna", version: 1, tags: ["a", "b"] }).toEqual({
      name: "luna",
      version: 2,
      tags: ["a", "c"],
    });
  });

  test("toThrow with no throw", () => {
    expect(() => 1 + 1).toThrow("should not happen");
  });

  test("toHaveLength mismatch", () => {
    expect([1, 2, 3]).toHaveLength(4);
  });

  test("not.toEqual that actually equals", () => {
    expect([1, 2]).not.toEqual([1, 2]);
  });

  test("an uncaught error is a failure", () => {
    throw new Error("this test throws before any assertion");
  });
});

describe("this block passes", () => {
  test("green test", () => {
    expect(true).toBe(true);
  });
});

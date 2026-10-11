/**
 * CLI / runner self-tests. These spawn the CLI as a child process so that the
 * real process exit codes can be asserted (0 = all pass, 1 = failure,
 * 2 = collection error).
 */

import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { resolve } from "node:path";
import { describe, test } from "../src/runner.ts";
import { expect } from "../src/expect.ts";
import { collectSpecs, globToRegExp, toRelative } from "../src/cli.ts";
import { runFile, hasOnly, createRootSuite } from "../src/runner.ts";

const execFileAsync = promisify(execFile);
const ROOT = resolve(import.meta.dirname, "..");
const CLI = resolve(ROOT, "src/cli.ts");

interface CliResult {
  code: number;
  stdout: string;
  stderr: string;
}

async function cli(args: string[]): Promise<CliResult> {
  try {
    const { stdout, stderr } = await execFileAsync(process.execPath, [CLI, ...args], { cwd: ROOT });
    return { code: 0, stdout, stderr };
  } catch (error) {
    const err = error as { code?: number; stdout?: string; stderr?: string };
    return { code: err.code ?? -1, stdout: err.stdout ?? "", stderr: err.stderr ?? "" };
  }
}

describe("globToRegExp", () => {
  test("single star does not cross directories", () => {
    expect(globToRegExp("tests/*.test.ts").test("tests/a.test.ts")).toBe(true);
    expect(globToRegExp("tests/*.test.ts").test("tests/nested/a.test.ts")).toBe(false);
  });

  test("globstar crosses directories", () => {
    expect(globToRegExp("tests/**/*.test.ts").test("tests/nested/a.test.ts")).toBe(true);
    expect(globToRegExp("tests/**/*.test.ts").test("tests/a.test.ts")).toBe(true);
  });

  test("literal patterns are escaped", () => {
    expect(globToRegExp("a+b.test.ts").test("a+b.test.ts")).toBe(true);
    expect(globToRegExp("a+b.test.ts").test("aab.test.ts")).toBe(false);
  });
});

describe("collectSpecs", () => {
  test("finds test files under tests/", async () => {
    const files = await collectSpecs(["tests/**/*.test.ts"], ROOT);
    expect(files.length).toBeGreaterThan(0);
    expect(files.every((file) => file.endsWith(".test.ts"))).toBe(true);
  });

  test("returns empty for a pattern with no matches", async () => {
    const files = await collectSpecs(["nope/**/*.test.ts"], ROOT);
    expect(files).toEqual([]);
  });

  test("accepts a literal file path", async () => {
    const files = await collectSpecs(["src/cli.ts"], ROOT);
    expect(files.length).toBe(1);
    expect(files[0]).toContain("cli.ts");
  });

  test("toRelative is cwd-relative and posix-separated", () => {
    expect(toRelative(resolve(ROOT, "tests/x.test.ts"), ROOT)).toBe("tests/x.test.ts");
  });
});

describe("runner internals", () => {
  test("hasOnly detects only markers", () => {
    const root = createRootSuite("f");
    expect(hasOnly(root)).toBe(false);
    root.tests.push({
      kind: "test",
      id: "t",
      name: "x",
      fn: () => undefined,
      location: "f:1:1",
      skip: false,
      todo: false,
      only: true,
      timeout: 5000,
    });
    expect(hasOnly(root)).toBe(true);
  });

  test("runFile collects and runs a fixture", async () => {
    const outcomes = await runFile(resolve(ROOT, "tests/fixtures/pass-suite.ts"), {
      only: false,
      timeout: 5000,
    });
    expect(outcomes.length).toBeGreaterThan(0);
    expect(outcomes.every((o) => o.status === "passed" || o.status === "skipped" || o.status === "todo")).toBe(true);
    expect(outcomes.some((o) => o.name.includes("toBe uses Object.is"))).toBe(true);
  });

  test("failures are reported, not thrown", async () => {
    const outcomes = await runFile(resolve(ROOT, "tests/fixtures/fail-suite.ts"), {
      only: false,
      timeout: 5000,
    });
    expect(outcomes.some((o) => o.status === "failed")).toBe(true);
    const failure = outcomes.find((o) => o.status === "failed");
    expect(failure?.error?.name).toBe("AssertionError");
  });

  test("a throwing import becomes a rejected promise", async () => {
    let caught: Error | undefined;
    try {
      await runFile(resolve(ROOT, "tests/fixtures/broken-suite.ts"), { only: false, timeout: 5000 });
    } catch (error) {
      caught = error as Error;
    }
    expect(caught).toBeDefined();
    expect(caught?.message).toContain("boom");
  });
});

describe("CLI exit codes", () => {
  test("all passing fixtures exit 0 and print a summary", async () => {
    const result = await cli(["tests/fixtures/pass-suite.ts"]);
    expect(result.code).toBe(0);
    expect(result.stdout).toContain("Summary:");
    expect(result.stdout).toContain("passed");
    expect(result.stdout).not.toContain("failed");
  });

  test("a failing fixture exits 1", async () => {
    const result = await cli(["--verbose", "tests/fixtures/fail-suite.ts"]);
    expect(result.code).toBe(1);
    expect(result.stdout).toContain("failed");
    expect(result.stdout).toContain("not ok");
  });

  test("a collect-time throw exits 2", async () => {
    const result = await cli(["tests/fixtures/broken-suite.ts"]);
    expect(result.code).toBe(2);
  });

  test("no matching files exits 2 with a stderr message", async () => {
    const result = await cli(["tests/fixtures/does-not-exist.ts"]);
    expect(result.code).toBe(2);
    expect(result.stderr).toContain("no test files matched");
  });

  test("--no-color keeps output plain", async () => {
    const result = await cli(["--no-color", "tests/fixtures/fail-suite.ts"]);
    expect(result.code).toBe(1);
    expect(result.stdout).not.toContain("\u001b[");
  });

  test("diff output is present on toEqual failure", async () => {
    const result = await cli(["tests/fixtures/fail-suite.ts"]);
    expect(result.stdout).toContain("diff:");
    expect(result.stdout).toContain("-   version: 1");
    expect(result.stdout).toContain("+   version: 2");
  });

  test("failure output names the fixture file", async () => {
    const result = await cli(["tests/fixtures/fail-suite.ts"]);
    expect(result.stdout).toContain("fail-suite.ts");
  });

  test("skipped and todo tests do not fail the run", async () => {
    const result = await cli(["tests/fixtures/pass-suite.ts"]);
    expect(result.code).toBe(0);
    expect(result.stdout).toContain("skipped");
    expect(result.stdout).toContain("todo");
  });
});

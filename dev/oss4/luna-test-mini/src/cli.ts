#!/usr/bin/env node
/**
 * luna-test-mini — CLI entry point.
 *
 * Responsibilities (mirroring the control flow described in
 * projects/software/oss4/reports/02-vitest-analysis.md section 5):
 *   1. spec collection (file globbing)
 *   2. run each file (describe/test/hooks)
 *   3. report (TAP-ish text + diff diagnostics)
 *   4. exit code: 0 all passed, 1 failures, 2 collection errors
 */

import { readdir, stat } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { runFile, type TestOutcome } from "./runner.ts";

export const EXIT_OK = 0;
export const EXIT_FAILED = 1;
export const EXIT_COLLECT_ERROR = 2;

/* ------------------------------------------------------------------ *
 * spec collection
 * ------------------------------------------------------------------ */

/** Expand a glob pattern like "tests/**\/*.test.ts" relative to cwd. */
export async function globSpecs(pattern: string, cwd: string = process.cwd()): Promise<string[]> {
  const normalized = pattern.replace(/\\/g, "/");
  if (!normalized.includes("*") && !normalized.includes("?")) {
    // A literal path (file or directory).
    const absolute = isAbsolute(pattern) ? pattern : resolve(cwd, pattern);
    let info;
    try {
      info = await stat(absolute);
    } catch {
      return [];
    }
    if (info.isDirectory()) return globDir(absolute, cwd);
    return [absolute];
  }

  const segments = normalized.split("/");
  const baseParts: string[] = [];
  for (const segment of segments) {
    if (segment.includes("*") || segment.includes("?")) break;
    baseParts.push(segment);
  }
  const base = baseParts.join("/");
  const baseAbsolute = isAbsolute(base) ? base : resolve(cwd, base);
  const baseIsFile = baseParts.length === segments.length && !normalized.includes("*");

  if (baseIsFile) {
    return fsExists(baseAbsolute).then((ok) => (ok ? [baseAbsolute] : []));
  }

  let baseInfo;
  try {
    baseInfo = await stat(baseAbsolute);
  } catch {
    return [];
  }
  if (baseInfo.isFile()) return [baseAbsolute];

  const regex = globToRegExp(normalized);
  const files = await walk(baseAbsolute);
  const matched = files
    .filter((file) => regex.test(file.replace(/\\/g, "/")))
    .map((file) => resolve(baseAbsolute, file));
  return matched.sort();
}

async function walk(dir: string): Promise<string[]> {
  const out: string[] = [];
  const entries = await readdir(dir, { withFileTypes: true });
  for (const entry of entries) {
    if (entry.name === "node_modules" || entry.name === ".git" || entry.name === "dist") continue;
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...(await walk(full)));
    } else if (entry.isFile()) {
      out.push(full);
    }
  }
  return out;
}

function globDir(dir: string, cwd: string): Promise<string[]> {
  return walk(dir).then((files) => files.filter((f) => isTestFile(f)).map((f) => resolve(f)).sort());
}

export function isTestFile(path: string): boolean {
  return /\.(test|spec)\.(ts|js|mts|cts|mjs|cjs)$/.test(path.replace(/\\/g, "/"));
}

export function globToRegExp(pattern: string): RegExp {
  let regex = "";
  let i = 0;
  while (i < pattern.length) {
    const char = pattern[i];
    if (char === "*") {
      if (pattern[i + 1] === "*") {
        // globstar
        if (pattern[i + 2] === "/") {
          regex += "(?:.*/)?";
          i += 3;
        } else {
          regex += ".*";
          i += 2;
        }
        continue;
      }
      regex += "[^/]*";
      i += 1;
      continue;
    }
    if (char === "?") {
      regex += "[^/]";
      i += 1;
      continue;
    }
    if (".+^${}()|[]\\".includes(char)) regex += `\\${char}`;
    else regex += char;
    i += 1;
  }
  return new RegExp(`^${regex}$`);
}

async function fsExists(path: string): Promise<boolean> {
  try {
    await stat(path);
    return true;
  } catch {
    return false;
  }
}

/** Match the pattern against an absolute path, keeping cwd-relative matching. */
export function toRelative(path: string, cwd: string): string {
  const rel = resolve(cwd, path).slice(resolve(cwd).length).replace(/\\/g, "/");
  return rel.replace(/^\//, "");
}

export async function collectSpecs(patterns: string[], cwd: string = process.cwd()): Promise<string[]> {
  const results = new Set<string>();
  for (const pattern of patterns) {
    const normalized = pattern.replace(/\\/g, "/");
    if (normalized.includes("*") || normalized.includes("?")) {
      // Match relative to cwd so "tests/**\/*.test.ts" works.
      const base = resolve(cwd);
      const files = await walk(base);
      const regex = globToRegExp(normalized);
      for (const file of files) {
        if (regex.test(toRelative(file, cwd))) results.add(file);
      }
    } else {
      for (const file of await globSpecs(pattern, cwd)) results.add(file);
    }
  }
  return [...results].sort();
}

/* ------------------------------------------------------------------ *
 * reporting
 * ------------------------------------------------------------------ */

const COLORS = {
  reset: "\u001b[0m",
  red: "\u001b[31m",
  green: "\u001b[32m",
  yellow: "\u001b[33m",
  dim: "\u001b[2m",
  bold: "\u001b[1m",
};

function colorize(useColor: boolean, text: string, color: keyof typeof COLORS): string {
  return useColor ? `${COLORS[color]}${text}${COLORS.reset}` : text;
}

function statusLabel(status: TestOutcome["status"]): string {
  switch (status) {
    case "passed":
      return "PASS";
    case "failed":
      return "FAIL";
    case "skipped":
      return "SKIP";
    case "todo":
      return "TODO";
  }
}

export interface ReportOptions {
  useColor: boolean;
  verbose: boolean;
}

export function printReport(
  fileResults: Array<{ file: string; outcomes: TestOutcome[] }>,
  options: ReportOptions,
): void {
  const lines: string[] = [];
  let totalPass = 0;
  let totalFail = 0;
  let totalSkip = 0;
  let totalTodo = 0;

  lines.push("");
  for (const { file, outcomes } of fileResults) {
    lines.push(colorize(options.useColor, file, "bold"));
    for (const outcome of outcomes) {
      if (outcome.status === "passed") totalPass += 1;
      else if (outcome.status === "failed") totalFail += 1;
      else if (outcome.status === "skipped") totalSkip += 1;
      else totalTodo += 1;
    }
    if (!options.verbose) {
      const passed = outcomes.filter((o) => o.status === "passed").length;
      const failed = outcomes.filter((o) => o.status === "failed");
      const skipped = outcomes.filter((o) => o.status === "skipped").length;
      const todo = outcomes.filter((o) => o.status === "todo").length;
      const bits = [`${passed} passed`];
      if (failed.length) bits.push(`${failed.length} failed`);
      if (skipped) bits.push(`${skipped} skipped`);
      if (todo) bits.push(`${todo} todo`);
      lines.push(`  ok ${bits.join(", ")}`);
      for (const failure of failed) lines.push(...renderFailure(failure, options));
      continue;
    }
    for (const outcome of outcomes) {
      const label = statusLabel(outcome.status);
      if (outcome.status === "passed") {
        lines.push(
          `  ${colorize(options.useColor, "ok", "green")}  ${label}  ${outcome.name}` +
            ` ${colorize(options.useColor, `(${outcome.durationMs.toFixed(1)}ms)`, "dim")}`,
        );
      } else if (outcome.status === "failed") {
        lines.push(`  ${colorize(options.useColor, "not ok", "red")}  ${label}  ${outcome.name}`);
        lines.push(...renderFailure(outcome, options));
      } else {
        lines.push(`  ${colorize(options.useColor, "ok", "yellow")}  ${label}  ${outcome.name}`);
      }    }
  }

  lines.push("");
  const parts = [colorize(options.useColor, `${totalPass} passed`, totalFail > 0 ? "yellow" : "green")];
  if (totalFail > 0) parts.push(colorize(options.useColor, `${totalFail} failed`, "red"));
  if (totalSkip > 0) parts.push(`${totalSkip} skipped`);
  if (totalTodo > 0) parts.push(`${totalTodo} todo`);
  lines.push(`Summary: ${parts.join(", ")}`);
  lines.push(`Files:  ${fileResults.length}`);
  process.stdout.write(`${lines.join("\n")}\n`);
}

function renderFailure(outcome: TestOutcome, options: ReportOptions): string[] {
  const out: string[] = [];
  const error = outcome.error;
  if (!error) return out;
  out.push(colorize(options.useColor, `      ${error.name}: ${error.message}`, "red"));
  // The declared location of the test (file:line:column) is the actionable
  // diagnostic; the error stack is shown only when it adds information.
  if (outcome.location) {
    out.push(colorize(options.useColor, `      at ${outcome.location}`, "dim"));
  }
  const frame = firstUserFrame(error.stack, outcome);
  if (frame && frame !== outcome.location) {
    out.push(colorize(options.useColor, `      thrown at ${frame}`, "dim"));
  }
  if (error.diff) {
    out.push("      diff:");
    for (const line of error.diff.split("\n")) out.push(`        ${line}`);
  }
  return out;
}

/** Pick the most relevant stack frame: prefer the test file itself. */
function firstUserFrame(stack: string | undefined, outcome: TestOutcome): string | undefined {
  if (!stack) return undefined;
  for (const raw of stack.split("\n")) {
    const trimmed = raw.trim();
    if (!trimmed.startsWith("at ")) continue;
    const frame = trimmed.slice(3).replace(/^\(|\)$/g, "");
    if (frame.includes("node:")) continue;
    if (frame.includes("/src/")) continue;
    if (frame.includes("node_modules")) continue;
    if (outcome.location && frame === outcome.location) continue;
    return frame;
  }
  return undefined;
}

/* ------------------------------------------------------------------ *
 * main
 * ------------------------------------------------------------------ */

export interface CliOptions {
  patterns: string[];
  useColor: boolean;
  verbose: boolean;
  only: boolean;
  timeout: number;
  cwd: string;
}

export function parseArgs(argv: string[], cwd: string = process.cwd()): CliOptions {
  const patterns: string[] = [];
  let useColor = process.stdout.isTTY === true;
  let verbose = false;
  let only = false;
  let timeout = 5000;

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--color") useColor = true;
    else if (arg === "--no-color") useColor = false;
    else if (arg === "--verbose" || arg === "-v") verbose = true;
    else if (arg === "--only" || arg === "-t") only = true;
    else if (arg === "--timeout") {
      const value = Number(argv[++i]);
      if (Number.isFinite(value)) timeout = value;
    } else if (arg === "--help" || arg === "-h") {
      printHelp();
      process.exit(EXIT_OK);
    } else if (arg.startsWith("-")) {
      process.stderr.write(`warning: unknown option "${arg}" ignored\n`);
    } else {
      patterns.push(arg);
    }
  }

  if (patterns.length === 0) patterns.push("tests/**/*.{test,spec}.{ts,js,mts,cts,mjs,cjs}");
  return { patterns, useColor, verbose, only, timeout, cwd };
}

function printHelp(): void {
  process.stdout.write(
    [
      "luna-test-mini - minimal zero-dependency test runner",
      "",
      "Usage: node src/cli.ts [options] [patterns...]",
      "",
      "Options:",
      "  --color / --no-color   force color on/off (default: auto by TTY)",
      "  --verbose, -v          print every test, not just failures",
      "  --timeout <ms>         default per-test timeout (default 5000)",
      "  -h, --help             show this help",
      "",
      "Patterns are globs relative to the current directory.",
      "Exit codes: 0 all passed, 1 failures, 2 collection error.",
      "",
    ].join("\n"),
  );
}

export async function run(argv: string[], cwd: string = process.cwd()): Promise<number> {
  const options = parseArgs(argv, cwd);

  let files: string[];
  try {
    files = await collectSpecs(options.patterns, cwd);
  } catch (error) {
    process.stderr.write(`collection error: ${(error as Error).message}\n`);
    return EXIT_COLLECT_ERROR;
  }

  if (files.length === 0) {
    process.stderr.write(`no test files matched: ${options.patterns.join(", ")}\n`);
    return EXIT_COLLECT_ERROR;
  }

  const fileResults: Array<{ file: string; outcomes: TestOutcome[] }> = [];
  let hadCollectionError = false;

  for (const file of files) {
    const rel = toRelative(file, cwd) || file;
    try {
      const outcomes = await runFile(file, {
        only: options.only,
        timeout: options.timeout,
      });
      fileResults.push({ file: rel, outcomes });
    } catch (error) {
      hadCollectionError = true;
      fileResults.push({
        file: rel,
        outcomes: [
          {
            id: `${rel}:collect`,
            name: `${rel} [collection]`,
            status: "failed",
            error: {
              message: (error as Error).message,
              name: (error as Error).name || "CollectionError",
              stack: (error as Error).stack,
            },
            durationMs: 0,
          },
        ],
      });
    }
  }

  printReport(fileResults, { useColor: options.useColor, verbose: options.verbose });

  if (hadCollectionError) return EXIT_COLLECT_ERROR;

  const anyFailed = fileResults.some((result) => result.outcomes.some((outcome) => outcome.status === "failed"));
  return anyFailed ? EXIT_FAILED : EXIT_OK;
}

// Run when executed directly (node src/cli.ts ...).
const invokedDirectly = (() => {
  const entry = process.argv[1];
  if (!entry) return false;
  try {
    return import.meta.url === pathToFileURL(entry).href;
  } catch {
    return false;
  }
})();

if (invokedDirectly) {
  run(process.argv.slice(2))
    .then((code) => process.exit(code))
    .catch((error: unknown) => {
      process.stderr.write(`fatal: ${(error as Error).message}\n`);
      process.exit(EXIT_COLLECT_ERROR);
    });
}

export { runFile, pathToFileURL };

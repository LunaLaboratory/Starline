/**
 * luna-test-mini 窶・suite/test tree builder and executor.
 *
 * Clean-room implementation of the public describe/test/hook semantics
 * (collection by top-level registration during module import, then
 * depth-first execution with before/after hooks at each level).
 * See README "Spec provenance".
 */

import { AssertionError, equals, stringify } from "./expect.ts";

/* ------------------------------------------------------------------ *
 * types
 * ------------------------------------------------------------------ */

export type TestFn = () => void | Promise<void>;
export type HookFn = () => void | Promise<void>;

export interface CollectedTest {
  kind: "test";
  id: string;
  name: string;
  fn: TestFn | null;
  location: string;
  skip: boolean;
  todo: boolean;
  only: boolean;
  timeout: number;
}

export interface CollectedSuite {
  kind: "suite";
  id: string;
  name: string;
  location: string;
  skip: boolean;
  only: boolean;
  timeout: number;
  tests: CollectedTest[];
  suites: CollectedSuite[];
  beforeEach: HookEntry[];
  afterEach: HookEntry[];
  beforeAll: HookEntry[];
  afterAll: HookEntry[];
}

interface HookEntry {
  fn: HookFn;
  location: string;
}

export interface FileResult {
  file: string;
  tests: TestOutcome[];
}

export interface TestOutcome {
  id: string;
  name: string;
  status: "passed" | "failed" | "skipped" | "todo";
  error?: SerializedError;
  durationMs: number;
  location?: string;
}

export interface SerializedError {
  message: string;
  name: string;
  stack?: string;
  diff?: string;
  expected?: unknown;
  actual?: unknown;
}

/* ------------------------------------------------------------------ *
 * collector context
 * ------------------------------------------------------------------ */

interface Collector {
  addTest(test: CollectedTest): void;
  addSuite(suite: CollectedSuite): void;
  addHook(kind: "beforeEach" | "afterEach" | "beforeAll" | "afterAll", entry: HookEntry): void;
}

let currentCollector: Collector | null = null;
let idCounter = 0;

function nextId(kind: string): string {
  idCounter += 1;
  return `${kind}_${idCounter}`;
}

/** Location of the caller of the public API (file:line:column). */
function callerLocation(): string {
  const stack = new Error().stack;
  if (!stack) return "<unknown>";
  const lines = stack.split("\n");
  for (const line of lines) {
    const trimmed = line.trim();
    if (!trimmed.startsWith("at ")) continue;
    const frame = trimmed.slice(3);
    const match = frame.match(/^(.*?):(\d+):(\d+)$/);
    if (!match) continue;
    const rawPath = match[1].replace(/^\(|\)$/g, "");
    if (rawPath.startsWith("node:")) continue;
    if (rawPath.includes("/src/") || rawPath.includes("\\src\\")) continue;
    if (rawPath.includes("node_modules")) continue;
    return `${rawPath}:${match[2]}:${match[3]}`;
  }
  return "<unknown>";
}

function withCollector<T>(collector: Collector, fn: () => T): T {
  const previous = currentCollector;
  currentCollector = collector;
  try {
    return fn();
  } finally {
    currentCollector = previous;
  }
}

function requireCollector(api: string): Collector {
  if (!currentCollector) {
    throw new Error(`${api}() must be called during test collection (inside a test file).`);
  }
  return currentCollector;
}

function normalizeLocation(raw: string): string {
  // Show a repo-relative-ish path: strip long absolute prefixes.
  const normalized = raw.replace(/\\/g, "/");
  const markers = ["/src/", "/tests/", "/test/", "/projects/software/"];
  const index = markers.reduce<number>((best, marker) => {
    const at = normalized.lastIndexOf(marker);
    return at > best ? at : best;
  }, -1);
  if (index > 0) return normalized.slice(index + 1);
  return normalized;
}

/* ------------------------------------------------------------------ *
 * public API surfaces
 * ------------------------------------------------------------------ */

export interface TestOptions {
  skip?: boolean;
  todo?: boolean;
  only?: boolean;
  timeout?: number;
}

export interface SuiteOptions extends TestOptions {}

export const DEFAULT_TIMEOUT = 5000;

export const api = {
  describe(name: string, fnOrOptions?: TestFn | SuiteOptions, maybeFn?: TestFn): void {
    const collector = requireCollector("describe");
    let options: SuiteOptions = {};
    let fn: TestFn | undefined;
    if (typeof fnOrOptions === "function") fn = fnOrOptions;
    else if (fnOrOptions && typeof fnOrOptions === "object") options = fnOrOptions;
    if (typeof maybeFn === "function") fn = maybeFn;
    const title = name;

    const suite: CollectedSuite = {
      kind: "suite",
      id: nextId("suite"),
      name: title,
      location: normalizeLocation(callerLocation()),
      skip: Boolean(options.skip),
      only: Boolean(options.only),
      timeout: options.timeout ?? DEFAULT_TIMEOUT,
      tests: [],
      suites: [],
      beforeEach: [],
      afterEach: [],
      beforeAll: [],
      afterAll: [],
    };
    const inner: Collector = {
      addTest(test) {
        suite.tests.push(test);
      },
      addSuite(child) {
        suite.suites.push(child);
      },
      addHook(kind, entry) {
        if (kind === "beforeEach") suite.beforeEach.push(entry);
        else if (kind === "afterEach") suite.afterEach.push(entry);
        else if (kind === "beforeAll") suite.beforeAll.push(entry);
        else suite.afterAll.push(entry);
      },
    };

    collector.addSuite(suite);
    if (fn) withCollector(inner, fn);
  },

  test(name: string, fnOrOptions?: TestFn | TestOptions, maybeFn?: TestFn): void {
    const collector = requireCollector("test");
    let fn: TestFn | null = null;
    let options: TestOptions = {};
    if (typeof fnOrOptions === "function") fn = fnOrOptions;
    else if (fnOrOptions && typeof fnOrOptions === "object") options = fnOrOptions;
    if (typeof maybeFn === "function") fn = maybeFn;
    const title = name;

    collector.addTest({
      kind: "test",
      id: nextId("test"),
      name: title,
      fn,
      location: normalizeLocation(callerLocation()),
      skip: Boolean(options.skip),
      todo: Boolean(options.todo),
      only: Boolean(options.only),
      timeout: options.timeout ?? DEFAULT_TIMEOUT,
    });
  },

  hook(
    kind: "beforeEach" | "afterEach" | "beforeAll" | "afterAll",
    fn: HookFn,
  ): void {
    const collector = requireCollector(kind);
    if (typeof fn !== "function") throw new Error(`${kind}(fn) requires a function argument.`);
    collector.addHook(kind, { fn, location: normalizeLocation(callerLocation()) });
  },
};

export function createRootSuite(file: string): CollectedSuite {
  return {
    kind: "suite",
    id: nextId("root"),
    name: "",
    location: file,
    skip: false,
    only: false,
    timeout: DEFAULT_TIMEOUT,
    tests: [],
    suites: [],
    beforeEach: [],
    afterEach: [],
    beforeAll: [],
    afterAll: [],
  };
}

const rootCollector = (root: CollectedSuite): Collector => ({
  addTest(test) {
    root.tests.push(test);
  },
  addSuite(suite) {
    root.suites.push(suite);
  },
  addHook(kind, entry) {
    if (kind === "beforeEach") root.beforeEach.push(entry);
    else if (kind === "afterEach") root.afterEach.push(entry);
    else if (kind === "beforeAll") root.beforeAll.push(entry);
    else root.afterAll.push(entry);
  },
});

/* ------------------------------------------------------------------ *
 * named re-exports of the collection API
 * ------------------------------------------------------------------ */

const { describe, test } = api;

export { describe, test };

export const it = api.test;
export const beforeEach: (fn: HookFn) => void = (fn) => api.hook("beforeEach", fn);
export const afterEach: (fn: HookFn) => void = (fn) => api.hook("afterEach", fn);
export const beforeAll: (fn: HookFn) => void = (fn) => api.hook("beforeAll", fn);
export const afterAll: (fn: HookFn) => void = (fn) => api.hook("afterAll", fn);

/* ------------------------------------------------------------------ *
 * collection
 * ------------------------------------------------------------------ */

/** Import a test file and gather everything registered at its top level. */
export async function collectFile(filePath: string): Promise<CollectedSuite> {
  const root = createRootSuite(filePath);
  const collector = rootCollector(root);
  // `await import()` resolves asynchronously, so the collector must stay
  // installed across the await - not restored on a synchronous boundary.
  const previous = currentCollector;
  currentCollector = collector;
  try {
    await import(pathToFileURL(filePath));
  } finally {
    currentCollector = previous;
  }
  return root;
}

export function pathToFileURL(filePath: string): string {
  const normalized = filePath.replace(/\\/g, "/");
  if (/^[A-Za-z]:\//.test(normalized)) {
    return `file:///${encodeURI(normalized).replace(/#/g, "%23").replace(/\?/g, "%3F")}`;
  }
  return `file://${encodeURI(normalized).replace(/#/g, "%23").replace(/\?/g, "%3F")}`;
}

/** Apply `only` filtering: keep only `only` nodes when any exist. */
export function hasOnly(suite: CollectedSuite): boolean {
  if (suite.tests.some((t) => t.only)) return true;
  return suite.suites.some((child) => hasOnly(child) || child.only);
}

function filterSuites(suite: CollectedSuite, ancestorOnly: boolean): void {
  const onlyMode = hasOnly(suite);
  if (onlyMode) {
    suite.tests = suite.tests.filter((t) => t.only || ancestorOnly);
    suite.suites = suite.suites.filter((child) => child.only || hasOnly(child));
    for (const child of suite.suites) filterSuites(child, ancestorOnly || child.only);
  } else {
    for (const child of suite.suites) filterSuites(child, ancestorOnly);
  }
}

/* ------------------------------------------------------------------ *
 * execution
 * ------------------------------------------------------------------ */

export interface RunOptions {
  only: boolean;
  timeout: number;
  onStart?: (test: CollectedTest, suitePath: string[]) => void;
}

interface ExecutionState {
  outcomes: TestOutcome[];
  beforeEachStack: HookEntry[];
  suitePath: string[];
  options: RunOptions;
}

function withTimeout<T>(promise: Promise<T>, ms: number, label: string): Promise<T> {
  if (!Number.isFinite(ms) || ms <= 0) return promise;
  return new Promise<T>((resolve, reject) => {
    const timer = setTimeout(() => {
      reject(new Error(`${label} timed out after ${ms}ms`));
    }, ms);
    promise.then(
      (value) => {
        clearTimeout(timer);
        resolve(value);
      },
      (error) => {
        clearTimeout(timer);
        reject(error);
      },
    );
  });
}

async function callMaybeAsync(fn: () => unknown, timeout: number, label: string): Promise<void> {
  const result = fn();
  if (result instanceof Promise) {
    await withTimeout(result, timeout, label);
  }
}

function serializeError(error: unknown): SerializedError {
  if (error instanceof AssertionError) {
    return {
      message: error.message,
      name: error.name,
      stack: error.stack,
      diff: error.diff,
      actual: error.actual,
      expected: error.expected,
    };
  }
  if (error instanceof Error) {
    return {
      message: error.message,
      name: error.name,
      stack: error.stack,
    };
  }
  return { message: stringify(error), name: "Error" };
}

function fullName(suitePath: string[], name: string): string {
  return [...suitePath, name].filter((part) => part.length > 0).join(" > ");
}

/** Run a suite (and its children) depth-first, in declaration order. */
export async function runSuite(suite: CollectedSuite, state: ExecutionState, parentOnly: boolean): Promise<void> {
  const suitePath = [...state.suitePath, suite.name];
  const skipAll = suite.skip;
  const inheritedOnly = parentOnly;

  if (!skipAll) {
    for (const hook of suite.beforeAll) {
      try {
        await callMaybeAsync(hook.fn, suite.timeout, "beforeAll hook");
      } catch (error) {
        const outcome: TestOutcome = {
          id: `${suite.id}:beforeAll`,
          name: `${fullName(suitePath, "")}[beforeAll]`.trim(),
          status: "failed",
          error: serializeError(error),
          durationMs: 0,
        };
        state.outcomes.push(outcome);
        return; // abort this suite; afterAll is not run
      }
    }
  }

  const activeBeforeEach = skipAll ? state.beforeEachStack : [...state.beforeEachStack, ...suite.beforeEach];

  for (const test of suite.tests) {
    await runTest(test, suite, suitePath, activeBeforeEach, state, skipAll, inheritedOnly);
  }

  for (const child of suite.suites) {
    await runSuite(child, { ...state, suitePath, beforeEachStack: activeBeforeEach }, inheritedOnly);
  }

  if (!skipAll) {
    for (const hook of suite.afterAll) {
      try {
        await callMaybeAsync(hook.fn, suite.timeout, "afterAll hook");
      } catch (error) {
        state.outcomes.push({
          id: `${suite.id}:afterAll`,
          name: `${fullName(suitePath, "")}[afterAll]`.trim(),
          status: "failed",
          error: serializeError(error),
          durationMs: 0,
        });
      }
    }
  }
}

async function runTest(
  test: CollectedTest,
  suite: CollectedSuite,
  suitePath: string[],
  beforeEachStack: HookEntry[],
  state: ExecutionState,
  skipAll: boolean,
  parentOnly: boolean,
): Promise<void> {
  const displayName = fullName(suitePath, test.name);
  const startedAt = performance.now();

  state.options.onStart?.(test, suitePath);

  if (test.todo || skipAll || test.skip || parentOnly) {
    state.outcomes.push({
      id: test.id,
      name: displayName,
      status: test.todo && !skipAll && !test.skip ? "todo" : "skipped",
      durationMs: performance.now() - startedAt,
      location: test.location,
    });
    return;
  }

  if (!test.fn) {
    state.outcomes.push({
      id: test.id,
      name: displayName,
      status: "todo",
      durationMs: performance.now() - startedAt,
      location: test.location,
    });
    return;
  }

  let failure: SerializedError | undefined;
  let enteredHooks = 0;

  // beforeEach hooks run outermost-first.
  for (const hook of beforeEachStack) {
    try {
      await callMaybeAsync(hook.fn, suite.timeout, "beforeEach hook");
      enteredHooks += 1;
    } catch (error) {
      failure = serializeError(error);
      break;
    }
  }

  if (!failure) {
    const timeout = test.timeout || suite.timeout || state.options.timeout;
    try {
      await withTimeout(Promise.resolve(test.fn()), timeout, `test "${test.name}"`);
    } catch (error) {
      failure = serializeError(error);
    }
  }

  // afterEach hooks run innermost-first and only for hooks that were entered.
  const entered = beforeEachStack.slice(0, enteredHooks);
  for (const hook of [...entered].reverse()) {
    try {
      await callMaybeAsync(hook.fn, suite.timeout, "afterEach hook");
    } catch (error) {
      if (!failure) failure = serializeError(error);
    }
  }
  for (const hook of [...suite.afterEach].reverse()) {
    try {
      await callMaybeAsync(hook.fn, suite.timeout, "afterEach hook");
    } catch (error) {
      if (!failure) failure = serializeError(error);
    }
  }

  state.outcomes.push({
    id: test.id,
    name: displayName,
    status: failure ? "failed" : "passed",
    error: failure,
    durationMs: performance.now() - startedAt,
    location: test.location,
  });
}

/** Collect + run one file. Returns the outcomes. */
export async function runFile(filePath: string, options: RunOptions): Promise<TestOutcome[]> {
  const suite = await collectFile(filePath);
  if (options.only && hasOnly(suite)) {
    filterSuites(suite, false);
  }
  const state: ExecutionState = {
    outcomes: [],
    beforeEachStack: [],
    suitePath: [],
    options,
  };
  await runSuite(suite, state, false);
  return state.outcomes;
}

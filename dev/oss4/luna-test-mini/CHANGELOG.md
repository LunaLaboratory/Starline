# CHANGELOG

All notable changes to `luna-test-mini` are recorded here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to semantic versioning.

## [0.1.0] - 2026-10-11

### Added
- Minimal zero-dependency test runner for Node.js (TypeScript, type-stripped
  at runtime by Node >= 22.18 / 24 - no `tsx`, no `ts-node`, no `npm install`).
- `describe` / `test` (`it`) / `beforeEach` / `afterEach` plus `beforeAll` /
  `afterAll`, nested suites, declaration-order execution, `skip` and `todo`.
- `expect` engine: `toBe`, `toEqual`, `toThrow`, `toBeTruthy`, `toHaveLength`,
  `not` modifier, plus `toBeFalsy`, `toBeNull`, `toBeUndefined`, `toBeDefined`,
  `toBeNaN`, numeric comparators, `toBeCloseTo`, `toContain`, `toMatch`,
  `toHaveProperty`, `toBeInstanceOf`, `resolves`, `rejects` and the
  asymmetric matchers `expect.any` / `expect.anything`.
- Deep equality with cycle detection and structural comparison of
  `Array`, `Map`, `Set`, `Date`, `RegExp` and `Error`.
- Failure diagnostics: error class + message, the declared `file:line:column`
  of the failing test, the throwing stack frame, and a unified
  expected/actual line diff with `-` / `+` markers.
- CLI with glob spec collection (including `**` globstar), a default
  reporter and `--verbose` / `--color` / `--no-color` / `--timeout`.
- Exit codes: `0` all passed, `1` at least one failure, `2` collection error
  (including "no test files matched").
- Self-tests under `tests/` covering normal, error and boundary cases,
  including subprocess tests that assert the real process exit codes.

### Notes
- This is a clean-room reimplementation of the minimal-runner concept
  documented in `projects/software/oss4/reports/02-vitest-analysis.md` (section 5,
  "collect -> run -> report", and section 15-1, "minimal test runner").
  No Vitest source code was read, cloned or referenced.

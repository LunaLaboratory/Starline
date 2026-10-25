# Changelog

All notable changes to this project are recorded here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-10-11

First working release. Clean-room subset; spec source is
`projects/software/oss4/reports/04-react-analysis.md` (React's source was not read).

### Added

- `src/hooks.ts` (pre-existing, unchanged): `useState` / `useEffect` /
  `useLayoutEffect` / `useMemo` / `useRef`, the hook linked list off
  `fiber.memoizedState`, the mount/update dispatcher swap, the circular
  update queue with the eager no-op bailout, the per-fiber effect ring and
  the 31-lane bitmask.
- `src/reconciler.ts`: element creation (`h` / `jsx` / `createElement`), a
  keyed diff that reuses fibers and host instances, host-instance type
  matching, the three commit phases (mutation -> `root.current` swap ->
  layout effects -> passive effects), the `HostConfig` seam, mount/update
  render passes, unmount cleanup, and a `createRoot` / `render` API.
- React-compatible hook wrappers exported from `src/reconciler.ts`.
- `tests/hooks.test.ts`: 9 tests / 44 assertions covering the counter known
  vector, the no-op update bailout, functional updates, effect ordering,
  layout-before-passive, `useMemo` deps, keyed moves, tag replacement and
  changed-hook-order detection.
- `README.md`, `CHANGELOG.md`.

### Not implemented (documented non-goals)

Context, refs, fragments, portals, error boundaries, Suspense, hydration,
SSR, class components, concurrent rendering / time slicing, and lanes-based
subtree bailouts.

[0.1.0]: https://example.invalid/luna-mini-react/releases/tag/v0.1.0

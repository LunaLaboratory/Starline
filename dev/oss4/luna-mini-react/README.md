# luna-mini-react

A minimal, dependency-free React-like hooks + reconciler subset.
Clean-room implementation: **React's source code was not read** for this
module. The only source of facts is
[`projects/software/oss4/reports/04-react-analysis.md`](../../reports/04-react-analysis.md)
(sections 3.1, 3.2, 3.4, 4, 7.4, 8 and 10).

Zero npm dependencies, zero build step: the source is TypeScript that Node
24+ runs directly with its built-in type stripping.

## What is implemented

| Piece | Where | Notes |
|---|---|---|
| `useState` | `src/hooks.ts` | circular update queue, eager no-op bailout, lanes |
| `useEffect` / `useLayoutEffect` | `src/hooks.ts` | per-fiber effect ring, deps gating |
| `useMemo` / `useRef` | `src/hooks.ts` | deps-based memoization, stable identity |
| hook list + dispatcher swap | `src/hooks.ts` | `fiber.memoizedState` is the head of the list |
| element creation (`h` / `jsx`) | `src/reconciler.ts` | `h('div', {class: 'a'}, 'hi')` |
| keyed diff + fiber reuse | `src/reconciler.ts` | moves become one host insertion |
| commit phases | `src/reconciler.ts` | mutation -> (root swap) -> layout -> passive |
| host seam | `src/reconciler.ts` | `HostConfig`: 7 host operations |

## Usage

```ts
import { createRoot, h, useState, useEffect } from "./src/reconciler.ts";

const host = {
  createInstance: (type, props) => document.createElement(type),
  commitUpdate: (instance, _type, oldProps, newProps) => { /* patch attrs */ },
  appendInstance: (parent, child) => parent.appendChild(child),
  insertInstance: (parent, child, before) => parent.insertBefore(child, before),
  removeInstance: (parent, child) => parent.removeChild(child),
  createTextInstance: (text) => document.createTextNode(text),
  commitTextUpdate: (instance, _old, next) => { instance.nodeValue = next; },
};

const root = createRoot(host, document.querySelector("#app"));

function Counter() {
  const [count, setCount] = useState(0);
  useEffect(() => {
    const id = setInterval(() => setCount((prev) => prev + 1), 1000);
    return () => clearInterval(id);
  }, []);
  return h("div", { class: "counter" },
    h("span", { class: "value" }, String(count)),
    h("button", { onClick: () => setCount(count + 1) }, "+"),
  );
}

root.render(h(Counter));
root.unmount();
```

`render(element, container, hostConfig)` is the `ReactDOM.render`-style
alternative; repeated calls on the same container re-render the same root.

## Rendering a real component only when it changes

The diff matches old children to new elements by `key` (or by tag for
unkeyed children), reuses the fiber and its host instance, and patches only
what actually differs:

- equal host props -> no `commitUpdate` call
- a text that did not change -> no `commitTextUpdate` call
- a reordered keyed list -> one `insertInstance`, no re-creation
- a different tag -> the old instances are removed, new ones created
- a component whose props (and therefore output) are unchanged still
  re-renders, but produces no host calls

## Tests

```powershell
npm test          # TAP output
npm run test:spec # spec output
```

`tests/hooks.test.ts` covers the known vector (counter click), the eager
no-op bailout, functional updates, effect mount/update/unmount ordering,
`useLayoutEffect` running before passive effects, `useMemo` deps gating,
keyed moves, tag replacement, and detection of a changed hook order.

## Known limits (non-goals per spec 7.4 / 10)

- **No `context`, `useRef` forwarding, fragments, portals, error boundaries,
  Suspense, hydration, SSR or class components.**
- No concurrent rendering, no time slicing, no `MessageChannel` scheduler:
  a dispatch renders synchronously. (Passive effects therefore also flush
  in the same task instead of asynchronously; documented deviation from 3.4.)
- No lanes-based bailouts across subtrees: a state update re-renders the
  whole root, then the diff keeps the host calls minimal.
- The render phase is recursive (no work loop / interruption), so very deep
  trees can exhaust the stack.
- `props.children` is the only children channel; arrays are flattened, and
  `null` / `undefined` / booleans render nothing.

## Not done in this pass

`README.md`, `CHANGELOG.md` and the report were finished after the code; see
`projects/software/oss4/reports/21-b05-react-mini-hooks.md` for the run notes and the
measured test results.

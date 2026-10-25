/**
 * luna-mini-react: hooks
 * =====================================================================
 * A clean-room subset of a React-like hooks implementation:
 *
 *   - a mutable `currentDispatcher` that is swapped for every render
 *     (mount / update mode) -- the hook functions themselves are thin
 *     closures over render-local bookkeeping.
 *   - a hook linked list hanging off the fiber being rendered
 *     (`memoizedState` is the head, `next` links the rest). Hook identity
 *     comes from *call order*, not from an array index, so a hook can
 *     never be confused with another one.
 *   - a circular (ring shaped) `Update` queue for `useState`, including
 *     the eager-state no-op bailout (`hasEagerState` / `eagerState`).
 *   - a per-fiber circular effect list (`Effect` ring) for passive
 *     (`useEffect`) and layout (`useLayoutEffect`) effects.
 *   - a tiny lanes bitmask (31 lanes max) used to mark "dirty" nodes.
 *
 * This module knows nothing about DOM / host instances. It only talks to
 * a structural `RenderTarget` (the reconciler's fiber) through a narrow
 * seam: the four fields below plus `setUpdateScheduler()`.
 *
 * SPEC SOURCE (the only one): projects/software/oss4/reports/04-react-analysis.md
 *   - section  4 (hooks: Update / UpdateQueue / Hook / Effect, linked
 *     list via memoizedState, dispatcher swap, mount/update hook)
 *   - section 10 (mini-hooks scope: 4 hooks + hook list + dirty marking)
 *   - section  5 (lanes are a bitmask, 31 lanes)
 *
 * React's source code was NOT read for this implementation.
 */

// ---------------------------------------------------------------------------
// lanes: a bitmask, at most 31 lanes
// ---------------------------------------------------------------------------

export const NoLanes = 0;
export const SyncLane = 1 << 1;
export const InputContinuousLane = 1 << 3;
export const DefaultLane = 1 << 4;
export const IdleLane = 1 << 30;

/** Total number of usable lanes (bitmask width). */
export const TotalLanes = 31;

/** OR two lane masks together. */
export function mergeLanes(a: number, b: number): number {
  return (a | b) & 0x7fffffff;
}

/** True when `set` contains at least one lane of `subset`. */
export function includesSomeLane(set: number, subset: number): boolean {
  return (set & subset) !== NoLanes;
}

/** True when every lane of `subset` is present in `set`. */
export function isLaneSubset(set: number, subset: number): boolean {
  return (set & subset) === subset;
}

// ---------------------------------------------------------------------------
// effect tags (per effect, not per fiber flag)
// ---------------------------------------------------------------------------

export const Passive = 0b00001;
export const Layout = 0b00010;
/** Tag of an effect that either has no work or has already been applied. */
export const NoEffect = 0;
export const PassiveMask = Passive | Layout;

// ---------------------------------------------------------------------------
// data structures
// ---------------------------------------------------------------------------

export type HookKind = "useState" | "useEffect" | "useLayoutEffect" | "useMemo" | "useRef";

/** One hook slot; hooks form a linked list in call order. */
export interface Hook {
  kind: HookKind;
  memoizedState: unknown;
  queue: UpdateQueue | null;
  next: Hook | null;
}

/** A state update. `next` closes a circle: `pending.next` is the first update. */
export interface Update {
  action: unknown;
  lane: number;
  hasEagerState: boolean;
  eagerState: unknown;
  next: Update;
}

/** The ring queue hanging off a `useState` hook. */
export interface UpdateQueue {
  /** Tail of the circular list (null when empty). `pending.next` === first. */
  pending: Update | null;
  lanes: number;
  lastRenderedState: unknown;
  dispatch: Dispatch;
}

/** One `useEffect` / `useLayoutEffect`. `next` closes a per-fiber ring. */
export interface Effect {
  tag: number;
  create: () => unknown;
  destroy: (() => void) | null;
  deps: unknown[] | null;
  next: Effect;
}

/**
 * The seam this module is allowed to touch. The reconciler's fiber
 * satisfies it structurally (`Fiber extends RenderTarget`).
 */
export interface RenderTarget {
  /** Head of the hook linked list. */
  memoizedState: Hook | null;
  /** Tail of the effect ring for this render (null when no effect has work). */
  effectRing: Effect | null;
  /** The previous render of this fiber, or null while mounting. */
  alternate: RenderTarget | null;
  /** Lanes that still need a re-render of this fiber. */
  lanes: number;
}

export type Dispatch = (action: unknown) => void;
export type EffectCreate = () => unknown;
export type Dispatcher = {
  useState(initialState: unknown): [unknown, Dispatch];
  useEffect(create: EffectCreate, deps?: unknown[]): void;
  useLayoutEffect(create: EffectCreate, deps?: unknown[]): void;
  useMemo(create: () => unknown, deps: unknown[]): unknown;
  useRef(initialValue: unknown): { current: unknown };
};

// ---------------------------------------------------------------------------
// render-local state (the "fiber local globals" of the dispatcher)
// ---------------------------------------------------------------------------

let currentTarget: RenderTarget | null = null;
let workInProgressHook: Hook | null = null;
let currentCursor: Hook | null = null;
let hookIndex = 0;
let isMounting = true;
let currentDispatcher: Dispatcher | null = null;

let updateScheduler: ((target: RenderTarget, lane: number) => void) | null = null;

/**
 * Injected by the reconciler: turns "a hook queue changed" into
 * "mark the tree dirty up to the root and schedule a render".
 */
export function setUpdateScheduler(
  fn: ((target: RenderTarget, lane: number) => void) | null,
): void {
  updateScheduler = fn;
}

/** Read the dispatcher for the render currently in progress. */
export function getDispatcher(): Dispatcher {
  if (currentDispatcher === null) {
    throw new Error(
      "luna-mini-react: hook called outside of a component render (no dispatcher installed)",
    );
  }
  return currentDispatcher;
}

// ---------------------------------------------------------------------------
// mount / update dispatchers
// ---------------------------------------------------------------------------

/**
 * Mount mode: every hook is new. In a real React there is real divergence
 * between mount and update here; in this subset the bodies are shared and
 * the divergence is (a) which cursor each hook walks and (b) the stricter
 * "must not see a previous hook" checks in `nextHook()`. The dispatcher
 * object is still swapped per render, which is the mechanism the spec
 * describes (renderWithHooks installs HooksDispatcherOnMount / ...OnUpdate).
 */
const mountDispatcher: Dispatcher = {
  useState: (initialState) => useStateImpl(initialState),
  useEffect: (create, deps) => useEffectImpl(Passive, create, deps),
  useLayoutEffect: (create, deps) => useEffectImpl(Layout, create, deps),
  useMemo: (create, deps) => useMemoImpl(create, deps),
  useRef: (initialValue) => useRefImpl(initialValue),
};

const updateDispatcher: Dispatcher = {
  useState: (initialState) => useStateImpl(initialState),
  useEffect: (create, deps) => useEffectImpl(Passive, create, deps),
  useLayoutEffect: (create, deps) => useEffectImpl(Layout, create, deps),
  useMemo: (create, deps) => useMemoImpl(create, deps),
  useRef: (initialValue) => useRefImpl(initialValue),
};

// ---------------------------------------------------------------------------
// renderWithHooks: install the dispatcher, run the component, validate order
// ---------------------------------------------------------------------------

/** Count hooks in a list (used for error messages). */
export function countHooks(head: Hook | null): number {
  let n = 0;
  for (let h = head; h !== null; h = h.next) n += 1;
  return n;
}

/**
 * Run a function component with the right dispatcher installed.
 * Returns whatever the component returned (the reconciler validates it).
 */
export function renderWithHooks(
  target: RenderTarget,
  component: (props: Record<string, unknown>) => unknown,
  props: Record<string, unknown>,
): unknown {
  const prevTarget = currentTarget;
  const prevWip = workInProgressHook;
  const prevCursor = currentCursor;
  const prevIndex = hookIndex;
  const prevMounting = isMounting;
  const prevDispatcher = currentDispatcher;

  const alternate = target.alternate;
  currentTarget = target;
  workInProgressHook = null;
  currentCursor = alternate === null ? null : alternate.memoizedState;
  hookIndex = 0;
  isMounting = alternate === null;
  currentDispatcher = isMounting ? mountDispatcher : updateDispatcher;

  let output: unknown;
  let fewerHooks = false;
  try {
    output = component(props);
    // Rules of hooks: the list must be at least as long as last time.
    fewerHooks = !isMounting && currentCursor !== null;
  } finally {
    currentTarget = prevTarget;
    workInProgressHook = prevWip;
    currentCursor = prevCursor;
    hookIndex = prevIndex;
    isMounting = prevMounting;
    currentDispatcher = prevDispatcher;
  }

  if (fewerHooks) {
    throw new Error(
      "luna-mini-react: rendered fewer hooks than expected (hook order changed) -- " +
        `this render used fewer hooks than the ${countHooks(target.memoizedState)} hooks of the previous render`,
    );
  }
  return output;
}

// ---------------------------------------------------------------------------
// the hook list cursor
// ---------------------------------------------------------------------------

/**
 * Advance one step along the hook list.
 * On update the previous hook is *cloned* into the new list, which is what
 * carries state across renders; on mount a fresh hook is allocated.
 */
function nextHook(kind: HookKind): [Hook, Hook | null] {
  const target = currentTarget;
  if (target === null) {
    throw new Error(
      "luna-mini-react: hook called outside of a component render (no fiber)",
    );
  }
  const prev = currentCursor;
  if (prev !== null && prev.kind !== kind) {
    throw new Error(
      `luna-mini-react: hook order changed at index ${hookIndex}: ` +
        `the previous render called <${prev.kind}> here, this render called <${kind}>`,
    );
  }
  if (isMounting && prev !== null) {
    throw new Error(
      "luna-mini-react: internal error -- mount render found a previous hook",
    );
  }

  const hook: Hook =
    prev === null
      ? { kind, memoizedState: undefined, queue: null, next: null }
      : { kind: prev.kind, memoizedState: prev.memoizedState, queue: prev.queue, next: null };

  if (workInProgressHook === null) {
    target.memoizedState = hook;
  } else {
    workInProgressHook.next = hook;
  }
  workInProgressHook = hook;
  currentCursor = prev === null ? null : prev.next;
  hookIndex += 1;
  return [hook, prev];
}

// ---------------------------------------------------------------------------
// useState (+ the circular update queue)
// ---------------------------------------------------------------------------

function applyAction(state: unknown, action: unknown): unknown {
  return typeof action === "function"
    ? (action as (prev: unknown) => unknown)(state)
    : action;
}

/** Insert an update at the tail of the circular queue. */
function enqueueUpdate(queue: UpdateQueue, update: Update): void {
  const tail = queue.pending;
  if (tail === null) {
    update.next = update;
  } else {
    update.next = tail.next;
    tail.next = update;
  }
  queue.pending = update;
}

/** True when `next` differs from `prev` (shallow, Object.is). */
function depsChanged(prev: unknown[] | null, next: unknown[] | undefined): boolean {
  if (next === undefined) return true; // no deps array -> every render
  if (prev === null) return true;
  if (prev.length !== next.length) return true;
  for (let i = 0; i < next.length; i += 1) {
    if (!Object.is(prev[i], next[i])) return true;
  }
  return false;
}

/**
 * Drain the pending ring onto the hook's base state.
 * Called once per render, before the component reads the value.
 */
export function processUpdateQueue(hook: Hook): unknown {
  const queue = hook.queue;
  if (queue === null) return hook.memoizedState;
  const pending = queue.pending;
  if (pending === null) return hook.memoizedState;
  const first = pending.next;
  let state = hook.memoizedState;
  let update: Update = first;
  do {
    state = applyAction(state, update.action);
    update = update.next;
  } while (update !== first);
  queue.pending = null;
  queue.lanes = NoLanes;
  queue.lastRenderedState = state;
  return state;
}

/**
 * The setState function. Enqueues an update and (unless the update is an
 * eager no-op) asks the reconciler to re-render.
 */
function dispatchSetState(
  owner: RenderTarget,
  queue: UpdateQueue,
  action: unknown,
  lane: number,
): void {
  const canEagerState = queue.pending === null;
  if (canEagerState) {
    const eagerState = applyAction(queue.lastRenderedState, action);
    if (Object.is(eagerState, queue.lastRenderedState)) {
      // hasEagerState bailout: the value would not change, so nothing to do.
      return;
    }
  }
  const update: Update = {
    action,
    lane,
    hasEagerState: canEagerState,
    eagerState: canEagerState ? applyAction(queue.lastRenderedState, action) : undefined,
    next: null as unknown as Update,
  };
  enqueueUpdate(queue, update);
  queue.lanes = mergeLanes(queue.lanes, lane);
  owner.lanes = mergeLanes(owner.lanes, lane);
  if (updateScheduler !== null) {
    updateScheduler(owner, lane);
  }
}

function useStateImpl(initialState: unknown): [unknown, Dispatch] {
  const [hook, prev] = nextHook("useState");
  if (hook.queue === null) {
    // mount: a function initializer is called lazily, once
    const initial =
      typeof initialState === "function"
        ? (initialState as () => unknown)()
        : initialState;
    hook.memoizedState = initial;
    const queue: UpdateQueue = {
      pending: null,
      lanes: NoLanes,
      lastRenderedState: initial,
      dispatch: null as unknown as Dispatch,
    };
    const owner = currentTarget as RenderTarget;
    queue.dispatch = (action: unknown) => dispatchSetState(owner, queue, action, DefaultLane);
    hook.queue = queue;
    return [initial, queue.dispatch];
  }
  hook.memoizedState = processUpdateQueue(hook);
  // `prev === null` here means "hooks were added after mount"; the queue
  // exists in that case, so the branch above is simply not taken.
  return [hook.memoizedState, hook.queue.dispatch];
}

// ---------------------------------------------------------------------------
// useEffect / useLayoutEffect
// ---------------------------------------------------------------------------

/** Append an effect with work to do at the tail of the fiber's ring. */
function pushEffect(target: RenderTarget, effect: Effect): void {
  const last = target.effectRing;
  if (last === null) {
    effect.next = effect;
  } else {
    const first = last.next;
    last.next = effect;
    effect.next = first;
  }
  target.effectRing = effect;
}

/** Iterate a circular effect list in creation order. */
export function walkEffectRing(ring: Effect, visit: (effect: Effect) => void): void {
  if (ring === null) return;
  const first = ring.next;
  let effect: Effect | null = first;
  while (effect !== null) {
    visit(effect);
    effect = effect.next;
    if (effect === first) break;
  }
}

function useEffectImpl(tag: number, create: EffectCreate, deps: unknown[] | undefined): void {
  const kind: HookKind = tag === Passive ? "useEffect" : "useLayoutEffect";
  const [hook, prev] = nextHook(kind);
  const prevEffect: Effect | null =
    prev === null || hook.memoizedState === null || typeof hook.memoizedState !== "object"
      ? null
      : (hook.memoizedState as Effect);
  const destroy = prevEffect === null ? null : prevEffect.destroy;
  const changed = depsChanged(prevEffect === null ? null : prevEffect.deps, deps);

  const effect: Effect = {
    tag,
    create,
    destroy,
    deps: deps === undefined ? null : deps,
    next: null as unknown as Effect,
  };
  hook.memoizedState = effect;
  if (changed && currentTarget !== null) {
    pushEffect(currentTarget, effect);
  }
}

// ---------------------------------------------------------------------------
// useMemo / useRef
// ---------------------------------------------------------------------------

function useMemoImpl(create: () => unknown, deps: unknown[]): unknown {
  const [hook, prev] = nextHook("useMemo");
  const prevEntry =
    prev === null || hook.memoizedState === null || typeof hook.memoizedState !== "object"
      ? null
      : (hook.memoizedState as { value: unknown; deps: unknown[] });
  if (prevEntry === null || depsChanged(prevEntry.deps, deps)) {
    hook.memoizedState = { value: create(), deps };
  } else {
    hook.memoizedState = { value: prevEntry.value, deps };
  }
  return (hook.memoizedState as { value: unknown }).value;
}

function useRefImpl(initialValue: unknown): { current: unknown } {
  const [hook, prev] = nextHook("useRef");
  if (prev === null) {
    hook.memoizedState = { current: initialValue };
  }
  // The very same object is carried across renders by the hook clone.
  return hook.memoizedState as { current: unknown };
}

// ---------------------------------------------------------------------------
// effect flush helpers (used by the commit phase)
// ---------------------------------------------------------------------------

/** Run all pending creates of one fiber's ring (mount / deps-change order). */
export function flushEffectRingCreates(fiber: RenderTarget, tag: number): void {
  if (fiber.effectRing === null) return;
  walkEffectRing(fiber.effectRing, (effect) => {
    if (effect.tag !== tag) return; // other phase, or already flushed
    const cleanup = effect.create();
    effect.destroy = typeof cleanup === "function" ? (cleanup as () => void) : null;
    effect.tag = NoEffect;
  });
}

/**
 * Run every destroy of one fiber's ring, in reverse creation order.
 * Used for "deps changed" (before the re-run) and for unmount.
 */
export function flushEffectRingDestroys(fiber: RenderTarget): void {
  if (fiber.effectRing === null) return;
  const destroys: Array<() => void> = [];
  walkEffectRing(fiber.effectRing, (effect) => {
    if (effect.destroy === null) return;
    const destroy = effect.destroy;
    effect.destroy = null;
    destroys.push(destroy);
  });
  for (let i = destroys.length - 1; i >= 0; i -= 1) {
    destroys[i]();
  }
}

/** True when the ring holds an unflushed effect with the given tag. */
export function effectRingHasTag(ring: Effect | null, tag: number): boolean {
  if (ring === null) return false;
  let found = false;
  walkEffectRing(ring, (effect) => {
    if (effect.tag === tag) found = true;
  });
  return found;
}

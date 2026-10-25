/**
 * luna-mini-react: minimal reconciler
 * =====================================================================
 * element -> diff -> fiber tree -> commit -> host instance.
 *
 * How the phases line up with the spec (projects/software/oss4/reports/04-react-analysis.md
 * is the only source of facts; React's source was NOT read):
 *
 *   3.1  a fiber keeps identity + tree + state + flags + lanes fields
 *   3.2  double buffering: `createWorkInProgress` clones `current`
 *   3.4  commit order: mutation -> (root.current swap) -> layout -> passive
 *   4    `fiber.memoizedState` is the head of the hook list; the effect ring
 *        hangs off the fiber
 *   7/8  known vector: a counter that patches one text node and nothing else
 *
 * The only seam to the outside world is `HostConfig`: create/update/append/
 * insert/remove of host instances plus text create/update. Point it at a DOM
 * shim, a plain object tree, or any renderer primitive.
 */

import {
  flushEffectRingCreates,
  flushEffectRingDestroys,
  getDispatcher,
  Layout,
  mergeLanes,
  NoLanes,
  Passive,
  renderWithHooks,
  setUpdateScheduler,
  type Effect,
  type Hook,
} from "./hooks.ts";

// ---------------------------------------------------------------------------
// elements
// ---------------------------------------------------------------------------

export type Props = Record<string, unknown>;
export type ElementType = ((props: Props) => unknown) | string | symbol;

const ELEMENT_TYPE = Symbol.for("react.element");
const TextType = Symbol.for("luna-mini-react.text");
const HostRoot = "HostRoot";

/** A plain element description, like React's element object. */
export interface Element {
  $$typeof: symbol;
  type: ElementType;
  key: string | null;
  props: Props;
}

export function createElement(
  type: ElementType,
  config?: Props | null,
  ...children: unknown[]
): Element {
  const props: Props = {};
  let key: string | null = null;
  if (config !== null && config !== undefined) {
    for (const name of Object.keys(config)) {
      if (name === "key") {
        const raw = config[name];
        key = raw === undefined || raw === null ? null : String(raw);
      } else if (name === "ref") {
        // refs are a known non-goal (spec 7.4): accepted and ignored.
      } else {
        props[name] = config[name];
      }
    }
  }
  if (children.length > 0) {
    props.children = children.length === 1 ? children[0] : children;
  }
  return { $$typeof: ELEMENT_TYPE, type, key, props };
}

/** Tagged alias: `h('div', {id: 'a'}, 'hi')`. */
export const h = createElement;
export const jsx = createElement;

function isElement(value: unknown): value is Element {
  return (
    typeof value === "object" &&
    value !== null &&
    (value as Element).$$typeof === ELEMENT_TYPE
  );
}

/**
 * Normalise a render output / children value into elements.
 * Strings and numbers become text nodes; booleans and null render nothing.
 */
function toChildArray(children: unknown): Element[] {
  if (children === null || children === undefined || typeof children === "boolean") {
    return [];
  }
  if (Array.isArray(children)) {
    const out: Element[] = [];
    for (const child of children) out.push(...toChildArray(child));
    return out;
  }
  if (typeof children === "string" || typeof children === "number") {
    return [
      { $$typeof: ELEMENT_TYPE, type: TextType, key: null, props: { nodeValue: String(children) } },
    ];
  }
  if (isElement(children)) return [children];
  return [];
}

// ---------------------------------------------------------------------------
// fiber
// ---------------------------------------------------------------------------

/** Mutable, double-buffered tree node. Also the `RenderTarget` hooks.ts wants. */
export interface Fiber {
  /** Function component, host tag ("div"), or the text symbol. */
  type: ElementType;
  /** `key` of the element that produced this fiber, or null. */
  key: string | null;
  /** Props of the element that produced this fiber. */
  pendingProps: Props;
  /** Props of the last committed render of this fiber. */
  memoizedProps: Props | null;
  /** Host instance (DOM element, text node, any host object). */
  stateNode: unknown;
  /** Parent. */
  return: Fiber | null;
  /** First child. */
  child: Fiber | null;
  /** Next sibling. */
  sibling: Fiber | null;
  /** Position among siblings. */
  index: number;
  /** The other half of the double buffer. */
  alternate: Fiber | null;
  /** Head of the hook list (see hooks.ts). */
  memoizedState: Hook | null;
  /** Tail of the effect ring for this fiber. */
  effectRing: Effect | null;
  /** Lanes this fiber still owes work for. */
  lanes: number;
  /** Per-pass reconciler flag: Placement / Deletion. */
  flags: number;
}

/** Nothing to do for this fiber. */
export const NoFlags = 0;
/** A host instance for this fiber must be placed (new or moved). */
export const Placement = 0b0100;
/** This fiber is being removed from the tree. */
export const Deletion = 0b0010;

/** Lane used by an explicit `render()` / `handle.render()` call. */
const DefaultLane = 0b10000;

function createFiber(type: ElementType, pendingProps: Props): Fiber {
  return {
    type,
    key: null,
    pendingProps,
    memoizedProps: null,
    stateNode: null,
    return: null,
    child: null,
    sibling: null,
    index: 0,
    alternate: null,
    memoizedState: null,
    effectRing: null,
    lanes: NoLanes,
    flags: NoFlags,
  };
}

/** 3.2: the pooled alternate. Render-scoped fields reset; identity, tree
 *  position and the host instance carry over. */
function createWorkInProgress(current: Fiber): Fiber {
  const wip = current.alternate !== null ? current.alternate : createFiber(current.type, {});
  wip.type = current.type;
  wip.key = current.key;
  wip.pendingProps = current.pendingProps;
  wip.memoizedProps = current.memoizedProps;
  wip.stateNode = current.stateNode;
  wip.index = current.index;
  wip.memoizedState = null;
  wip.effectRing = null;
  wip.lanes = NoLanes;
  wip.flags = NoFlags;
  wip.child = null;
  wip.sibling = null;
  wip.return = current.return;
  current.alternate = wip;
  wip.alternate = current;
  return wip;
}

/** True for fibers that own a host instance. */
function isHostFiber(fiber: Fiber): boolean {
  if (fiber.type === HostRoot || fiber.stateNode === null || fiber.stateNode === undefined) {
    return false;
  }
  return typeof fiber.type === "string" || fiber.type === TextType;
}

// ---------------------------------------------------------------------------
// host config: the only place host objects are touched
// ---------------------------------------------------------------------------

export interface HostConfig {
  /** Create a host instance for a host element ("div", ...). */
  createInstance(type: string, props: Props): unknown;
  /** Apply a props diff to an existing host instance. */
  commitUpdate(instance: unknown, type: string, oldProps: Props, newProps: Props): void;
  /** Add a host instance under `parent` (moves it when already attached). */
  appendInstance(parent: unknown, instance: unknown): void;
  /** Insert a host instance before a sibling (moves it when attached). */
  insertInstance(parent: unknown, instance: unknown, before: unknown): void;
  /** Detach a host instance from `parent`. */
  removeInstance(parent: unknown, instance: unknown): void;
  /** Create the host instance for a text node. */
  createTextInstance(text: string): unknown;
  /** Apply a text diff to an existing text host instance. */
  commitTextUpdate(instance: unknown, oldText: string, newText: string): void;
}

/** The no-op default, for host-less unit tests. */
const nullHostConfig: HostConfig = {
  createInstance: () => ({}),
  commitUpdate: () => {},
  appendInstance: () => {},
  insertInstance: () => {},
  removeInstance: () => {},
  createTextInstance: () => ({}),
  commitTextUpdate: () => {},
};

// ---------------------------------------------------------------------------
// root
// ---------------------------------------------------------------------------

export interface FiberRoot {
  /** The committed tree. */
  current: Fiber;
  /** The element the root rendered last (replayed on every update). */
  element: Element | null;
  /** Container object handed to `render()`. */
  containerInfo: unknown;
  /** Host config in use. */
  hostConfig: HostConfig;
  /** Lanes scheduled but not finished. */
  pendingLanes: number;
  /** The work in progress tree, or null when idle. */
  workInProgress: Fiber | null;
  /** True while a commit (mutation/layout/passive) is running. */
  isCommitting: boolean;
}

export interface RootHandle {
  readonly root: FiberRoot;
  render(element: Element): FiberRoot;
  unmount(): void;
}

const rootByContainer = new WeakMap<object, FiberRoot>();

function createFiberRoot(hostConfig: HostConfig, containerInfo: unknown): FiberRoot {
  const rootFiber = createFiber(HostRoot, {});
  const alternate = createFiber(HostRoot, {});
  rootFiber.alternate = alternate;
  alternate.alternate = rootFiber;
  const root: FiberRoot = {
    current: rootFiber,
    element: null,
    containerInfo,
    hostConfig,
    pendingLanes: NoLanes,
    workInProgress: null,
    isCommitting: false,
  };
  // 3.1: the HostRoot's stateNode is the FiberRoot, which is how a dispatch
  // climbs back to the tree it belongs to.
  rootFiber.stateNode = root;
  alternate.stateNode = root;
  return root;
}

function rootForContainer(container: unknown, hostConfig: HostConfig): FiberRoot {
  const known =
    typeof container === "object" && container !== null
      ? rootByContainer.get(container)
      : undefined;
  if (known !== undefined) return known;
  const root = createFiberRoot(hostConfig, container);
  if (typeof container === "object" && container !== null) {
    rootByContainer.set(container, root);
  }
  return root;
}

/** Create a root bound to a container; render into it with `handle.render()`. */
export function createRoot(
  hostConfig: HostConfig = nullHostConfig,
  container: unknown,
): RootHandle {
  const root = rootForContainer(container, hostConfig);
  return {
    root,
    render: (element: Element) => scheduleWork(DefaultLane, root, element),
    unmount: () => unmountRoot(root),
  };
}

/** `ReactDOM.render`-style entry point: renders, and re-renders on repeat. */
export function render(
  element: Element,
  container: unknown,
  hostConfig: HostConfig = nullHostConfig,
): FiberRoot {
  const root = rootForContainer(container, hostConfig);
  scheduleWork(DefaultLane, root, element);
  return root;
}

/** Detach the whole tree, running every unmount cleanup. */
export function unmountRoot(root: FiberRoot): void {
  removeSubtreeInstances(root, root.current);
  destroySubtreeEffects(root.current);
  const fresh = createFiberRoot(root.hostConfig, root.containerInfo);
  root.current = fresh.current;
  root.element = null;
  root.pendingLanes = NoLanes;
}

// ---------------------------------------------------------------------------
// scheduling
// ---------------------------------------------------------------------------

/** The root of the pass in flight; dispatches land here first. */
let activeRoot: FiberRoot | null = null;
/** The host config of the pass in flight. */
let activeHostConfig: HostConfig = nullHostConfig;
/** Fibers removed by the render pass in flight. */
const pendingDeletions: Fiber[] = [];

setUpdateScheduler((target, lane) => {
  const owner = target as unknown as Fiber;
  owner.lanes = mergeLanes(owner.lanes, lane);
  const root = activeRoot ?? findRoot(owner);
  if (root === null) return;
  root.pendingLanes = mergeLanes(root.pendingLanes, lane);
  if (root.workInProgress !== null || root.isCommitting) {
    // The pass in flight drains this queue anyway, or the loop at the end of
    // `commitRoot` picks the lane up. Either way: no synchronous re-entry.
    return;
  }
  performWorkOnRoot(root);
});

/** Walk `return` up to the HostRoot, whose stateNode is the FiberRoot. */
function findRoot(fiber: Fiber | null): FiberRoot | null {
  let node = fiber;
  while (node !== null) {
    if (node.type === HostRoot) return node.stateNode as FiberRoot;
    node = node.return;
  }
  return null;
}

/** Queue a render pass on a root. */
function scheduleWork(lane: number, root: FiberRoot, element: Element | null): void {
  root.pendingLanes = mergeLanes(root.pendingLanes, lane);
  if (element !== null) root.element = element;
  performWorkOnRoot(root);
}

/** One render + commit pass. Returns immediately while a pass is in flight. */
function performWorkOnRoot(root: FiberRoot): void {
  if (root.workInProgress !== null) return;
  root.pendingLanes = NoLanes;

  activeRoot = root;
  activeHostConfig = root.hostConfig;
  pendingDeletions.length = 0;

  const current = root.current;
  const wip = createWorkInProgress(current);
  root.workInProgress = wip;

  try {
    reconcileChildren(wip, childrenOf(current), root.element === null ? [] : [root.element]);
  } finally {
    // a thrown render must not wedge the root for every later update
    root.workInProgress = null;
  }
  commitRoot(root, wip);
}

function childrenOf(fiber: Fiber): Fiber[] {
  const out: Fiber[] = [];
  for (let child = fiber.child; child !== null; child = child.sibling) out.push(child);
  return out;
}

// ---------------------------------------------------------------------------
// reconciliation: keyed diff with fiber reuse
// ---------------------------------------------------------------------------

/**
 * Match old children to new elements by key (or by type, for unkeyed
 * children), reuse the fiber when the type matches, and flag the leftovers
 * for deletion. A matched fiber that would move is flagged `Placement` so the
 * commit phase re-inserts its host instance.
 */
function reconcileChildren(parent: Fiber, oldChildren: Fiber[], elements: Element[]): void {
  const used = new Array<boolean>(oldChildren.length).fill(false);
  let lastPlacedIndex = 0;
  let previousNew: Fiber | null = null;

  elements.forEach((element, index) => {
    let matchIndex = -1;
    for (let i = 0; i < oldChildren.length; i += 1) {
      if (used[i]) continue;
      const candidate = oldChildren[i];
      if (element.key !== null) {
        if (candidate.key === element.key && candidate.type === element.type) {
          matchIndex = i;
          break;
        }
      } else if (candidate.key === null && candidate.type === element.type) {
        matchIndex = i;
        break;
      }
    }

    let newFiber: Fiber;
    if (matchIndex >= 0) {
      used[matchIndex] = true;
      newFiber = createWorkInProgress(oldChildren[matchIndex]);
      // 3.2: out-of-order matches move; monotonic order is a free reuse
      if (matchIndex < lastPlacedIndex) newFiber.flags |= Placement;
      else lastPlacedIndex = matchIndex;
    } else {
      newFiber = createFiber(element.type, element.props);
      newFiber.flags |= Placement;
    }
    newFiber.key = element.key;
    newFiber.pendingProps = element.props;
    newFiber.index = index;

    if (previousNew === null) parent.child = newFiber;
    else previousNew.sibling = newFiber;
    newFiber.return = parent;
    previousNew = newFiber;

    workOnFiber(newFiber, matchIndex >= 0 ? oldChildren[matchIndex] : null, element);
  });

  for (let i = 0; i < oldChildren.length; i += 1) {
    if (used[i]) continue;
    const dead = oldChildren[i];
    dead.flags |= Deletion;
    dead.sibling = null;
    dead.return = parent;
    pendingDeletions.push(dead);
  }
}

// ---------------------------------------------------------------------------
// render: function components through renderWithHooks, host elements
// through the host config
// ---------------------------------------------------------------------------

function workOnFiber(fiber: Fiber, current: Fiber | null, element: Element): void {
  if (typeof fiber.type === "function") {
    const output = renderWithHooks(
      fiber,
      fiber.type as (props: Props) => unknown,
      fiber.pendingProps,
    );
    reconcileChildren(fiber, current === null ? [] : childrenOf(current), toChildArray(output));
    return;
  }

  const config = activeHostConfig;
  const type = String(fiber.type);

  if (fiber.type === TextType) {
    const text = String(fiber.pendingProps.nodeValue ?? "");
    if (fiber.stateNode === null || current === null) {
      fiber.stateNode = config.createTextInstance(text);
    } else {
      const oldText = String(current.pendingProps.nodeValue ?? "");
      if (oldText !== text) {
        config.commitTextUpdate(fiber.stateNode, oldText, text);
      }
    }
    fiber.memoizedProps = fiber.pendingProps;
    return;
  }

  if (fiber.stateNode === null || current === null) {
    fiber.stateNode = config.createInstance(type, fiber.pendingProps);
    fiber.memoizedProps = fiber.pendingProps;
  } else {
    const oldProps = current.memoizedProps ?? {};
    if (!shallowEqualProps(oldProps, fiber.pendingProps)) {
      config.commitUpdate(fiber.stateNode, type, oldProps, fiber.pendingProps);
    }
    fiber.memoizedProps = fiber.pendingProps;
  }
  reconcileChildren(
    fiber,
    current === null ? [] : childrenOf(current),
    toChildArray(element.props.children),
  );
}

/** React's own bailout for host updates: equal props need no host call. */
function shallowEqualProps(a: Props, b: Props): boolean {
  if (a === b) return true;
  const aKeys = Object.keys(a);
  if (aKeys.length !== Object.keys(b).length) return false;
  for (const name of aKeys) {
    if (name === "children") continue;
    if (!Object.is(a[name], b[name])) return false;
  }
  return true;
}

// ---------------------------------------------------------------------------
// commit: mutation -> (current swap) -> layout -> passive
// ---------------------------------------------------------------------------

function commitRoot(root: FiberRoot, finished: Fiber): void {
  root.isCommitting = true;
  activeRoot = root;
  activeHostConfig = root.hostConfig;

  // 1. mutation: drop deletions, run the cleanups of re-created effects,
  //    then place the new / moved host instances.
  for (const dead of pendingDeletions.splice(0)) {
    removeSubtreeInstances(root, dead);
    destroySubtreeEffects(dead);
  }
  flushPendingDestroys(finished);
  commitPlacements(finished, root);

  // 3.4: swap `root.current` *after* mutation, *before* layout effects
  root.current = finished;

  // 2. layout effects run synchronously
  flushEffects(finished, Layout);

  // 3. passive effects run at the end of the same task (async flush is a
  //    non-goal: spec 7.4 lists scheduling out of scope)
  flushEffects(finished, Passive);

  root.isCommitting = false;

  // 4. a dispatch that landed during the commit gets one more pass
  let guard = 0;
  while (root.pendingLanes !== NoLanes) {
    guard += 1;
    if (guard > 25) {
      throw new Error(
        "luna-mini-react: update loop -- a component keeps scheduling work in its effects",
      );
    }
    performWorkOnRoot(root);
  }
}

/**
 * Deps changed: the ring holds exactly the effects that are about to be
 * re-created, so this is the "destroy before create" step. Mounted effects
 * have nothing to destroy, and unchanged effects are not in the ring at all.
 */
function flushPendingDestroys(fiber: Fiber | null): void {
  if (fiber === null) return;
  if (fiber.effectRing !== null) flushEffectRingDestroys(fiber);
  flushPendingDestroys(fiber.child);
  flushPendingDestroys(fiber.sibling);
}

/**
 * Every host instance of a subtree lives under one host parent: the nearest
 * host ancestor above the subtree, with the container as the floor.
 */
function removeSubtreeInstances(root: FiberRoot, fiber: Fiber): void {
  const parent = nearestHostParent(fiber, root.containerInfo);
  if (parent === null || parent === undefined) return;
  const instances: unknown[] = [];
  collectHostInstances(fiber, instances);
  for (const instance of instances) {
    root.hostConfig.removeInstance(parent, instance);
  }
}

/**
 * Unmount cleanup, bottom-up and reverse within a fiber, so it is the exact
 * reverse of the mount order. The effects are read back off the hook list,
 * because the ring only ever holds the effects of the current pass.
 */
function destroySubtreeEffects(fiber: Fiber): void {
  for (let child = fiber.child; child !== null; child = child.sibling) {
    destroySubtreeEffects(child);
  }
  const destroys: Array<() => void> = [];
  for (let hook = fiber.memoizedState; hook !== null; hook = hook.next) {
    const effect = asEffect(hook.memoizedState);
    if (effect === null || effect.destroy === null) continue;
    const destroy = effect.destroy;
    effect.destroy = null;
    destroys.push(destroy);
  }
  for (let i = destroys.length - 1; i >= 0; i -= 1) destroys[i]();
}

/** A `useEffect` / `useLayoutEffect` hook stores its `Effect` in memoizedState. */
function asEffect(state: unknown): Effect | null {
  if (typeof state !== "object" || state === null) return null;
  const candidate = state as Effect;
  if (typeof candidate.create !== "function") return null;
  if (typeof candidate.tag !== "number") return null;
  if (!("deps" in candidate)) return null;
  return candidate;
}

/** Place every host instance that carries the flag, in tree order. */
function commitPlacements(fiber: Fiber | null, root: FiberRoot): void {
  if (fiber === null) return;
  if ((fiber.flags & Placement) !== 0 && isHostFiber(fiber)) {
    const parent = nearestHostParent(fiber, root.containerInfo);
    const before = getHostSibling(fiber);
    if (parent !== null && parent !== undefined) {
      if (before === null || before === undefined) {
        activeHostConfig.appendInstance(parent, fiber.stateNode);
      } else {
        activeHostConfig.insertInstance(parent, fiber.stateNode, before);
      }
    }
    fiber.flags &= ~Placement;
  }
  commitPlacements(fiber.child, root);
  commitPlacements(fiber.sibling, root);
}

/**
 * The host instance this placement has to go before: the first host node of
 * the next sibling subtree that is not itself moving. `null` means "append".
 */
function getHostSibling(fiber: Fiber): unknown {
  let node: Fiber | null = fiber;
  while (node !== null) {
    let candidate: Fiber | null = node.sibling;
    while (candidate === null) {
      node = node.return;
      if (node === null || node.type === HostRoot) return null;
      candidate = node.sibling;
    }
    const target = hostSiblingTarget(candidate);
    if (target !== null && target !== undefined) return target;
    node = candidate;
  }
  return null;
}

function hostSiblingTarget(fiber: Fiber): unknown {
  if ((fiber.flags & Placement) !== 0) return null; // this subtree moves too
  if (isHostFiber(fiber)) return fiber.stateNode;
  for (let child = fiber.child; child !== null; child = child.sibling) {
    const target = hostSiblingTarget(child);
    if (target !== null && target !== undefined) return target;
  }
  return null;
}

/** Host instances of a subtree, in tree order. */
function collectHostInstances(fiber: Fiber, out: unknown[]): void {
  if (isHostFiber(fiber)) out.push(fiber.stateNode);
  for (let child = fiber.child; child !== null; child = child.sibling) {
    collectHostInstances(child, out);
  }
}

/** Nearest ancestor that owns a host instance; the container is the floor. */
function nearestHostParent(fiber: Fiber, fallback: unknown): unknown {
  let node = fiber.return;
  while (node !== null) {
    if (node.type === HostRoot) return fallback;
    if (isHostFiber(node)) return node.stateNode;
    node = node.return;
  }
  return fallback;
}

// ---------------------------------------------------------------------------
// effect flushing
// ---------------------------------------------------------------------------

/** Top-down: a parent's effects run before its children's. */
function flushEffects(fiber: Fiber | null, tag: number): void {
  if (fiber === null) return;
  if (fiber.effectRing !== null) flushEffectRingCreates(fiber, tag);
  flushEffects(fiber.child, tag);
  flushEffects(fiber.sibling, tag);
}

// ---------------------------------------------------------------------------
// hook surface (React-compatible names)
// ---------------------------------------------------------------------------

export function useState<T>(
  initialState: T | (() => T),
): [T, (action: T | ((prev: T) => T)) => void] {
  const [state, dispatch] = getDispatcher().useState(initialState as unknown) as [
    unknown,
    (action: unknown) => void,
  ];
  return [state as T, dispatch as (action: T | ((prev: T) => T)) => void];
}

export function useEffect(create: () => unknown, deps?: unknown[]): void {
  getDispatcher().useEffect(create, deps);
}

export function useLayoutEffect(create: () => unknown, deps?: unknown[]): void {
  getDispatcher().useLayoutEffect(create, deps);
}

export function useMemo<T>(create: () => T, deps: unknown[]): T {
  return getDispatcher().useMemo(create, deps) as T;
}

export function useRef<T>(initialValue: T): { current: T } {
  return getDispatcher().useRef(initialValue) as { current: T };
}

/**
 * luna-mini-react: hook + reconciler behaviour
 *
 * Known vectors and their origins (projects/software/oss4/reports/04-react-analysis.md):
 *   - 7.4 / 8.2 / 8.3: the counter known vector -- one click patches the
 *     changed text node and nothing else
 *   - 8.1: fiber identity survives a re-render (the same instance is reused)
 *   - 10: acceptance criteria -- deps equal -> no re-run, unmount cleanup in
 *     the reverse of mount order, hook order changes must be detected
 */

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  createRoot,
  h,
  render,
  useEffect,
  useLayoutEffect,
  useMemo,
  useState,
  type HostConfig,
  type Props,
} from "../src/reconciler.ts";

// ---------------------------------------------------------------------------
// a plain-object host, so the tests can see exactly which host calls happen
// ---------------------------------------------------------------------------

interface FakeNode {
  tag: string;
  props: Props;
  children: FakeNode[];
  parent: FakeNode | null;
  text: string;
  updates: number;
}

const stats = { created: 0, updated: 0, appended: 0, removed: 0 };

function cleanProps(props: Props): Props {
  const out: Props = { ...props };
  delete out.children;
  return out;
}

function makeNode(tag: string, props: Props = {}): FakeNode {
  return { tag, props: cleanProps(props), children: [], parent: null, text: "", updates: 0 };
}

/** DOM move semantics: attaching a node detaches it from wherever it was. */
function detach(node: FakeNode): void {
  if (node.parent === null) return;
  const index = node.parent.children.indexOf(node);
  if (index >= 0) node.parent.children.splice(index, 1);
  node.parent = null;
}

function attach(parent: FakeNode, child: FakeNode, before?: FakeNode): void {
  detach(child);
  child.parent = parent;
  const index = before === undefined ? -1 : parent.children.indexOf(before);
  if (index < 0) parent.children.push(child);
  else parent.children.splice(index, 0, child);
}

const host: HostConfig = {
  createInstance(type, props) {
    stats.created += 1;
    return makeNode(type, props);
  },
  commitUpdate(instance, _type, _oldProps, newProps) {
    stats.updated += 1;
    instance.updates += 1;
    instance.props = cleanProps(newProps);
  },
  appendInstance(parent, child) {
    stats.appended += 1;
    attach(parent as FakeNode, child as FakeNode);
  },
  insertInstance(parent, child, before) {
    attach(parent as FakeNode, child as FakeNode, before as FakeNode);
  },
  removeInstance(_parent, child) {
    stats.removed += 1;
    detach(child as FakeNode);
  },
  createTextInstance(text) {
    stats.created += 1;
    const node = makeNode("#text");
    node.text = text;
    return node;
  },
  commitTextUpdate(instance, oldText, newText) {
    stats.updated += 1;
    assert.notEqual(oldText, newText, "no text diff means no host call");
    (instance as FakeNode).text = newText;
    (instance as FakeNode).updates += 1;
  },
};

function container(): FakeNode {
  return makeNode("root");
}

function serialize(node: FakeNode): string {
  if (node.tag === "#text") return node.text;
  const attrs = Object.entries(node.props)
    .filter(([, value]) => typeof value !== "function")
    .map(([name, value]) => ` ${name}="${String(value)}"`)
    .join("");
  return `<${node.tag}${attrs}>${node.children.map(serialize).join("")}</${node.tag}>`;
}

function textOf(node: FakeNode): string {
  if (node.tag === "#text") return node.text;
  return node.children.map(textOf).join("");
}

function find(node: FakeNode, tag: string): FakeNode {
  if (node.tag === tag) return node;
  for (const child of node.children) {
    const hit = find(child, tag);
    if (hit !== null) return hit;
  }
  return null;
}

function click(node: FakeNode): void {
  const onClick = node.props.onClick;
  assert.equal(typeof onClick, "function", `expected an onClick on <${node.tag}>`);
  (onClick as () => void)();
}

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

test("counter known vector: one state update patches only the changed text", () => {
  const root = createRoot(host, container());
  let renders = 0;

  function Counter() {
    renders += 1;
    const [count, setCount] = useState(0);
    return h(
      "div",
      { class: "counter" },
      h("span", { class: "value" }, String(count)),
      h("button", { class: "inc", onClick: () => setCount(count + 1) }, "+"),
    );
  }

  root.render(h(Counter));
  assert.equal(renders, 1);
  const box0 = (root.root.containerInfo as FakeNode).children[0];
  assert.equal(
    serialize(box0),
    '<div class="counter"><span class="value">0</span><button class="inc">+</button></div>',
  );

  const box = (root.root.containerInfo as FakeNode).children[0];
  const span = box.children[0];
  const button = box.children[1];
  assert.equal(textOf(span), "0");

  const created = stats.created;
  click(button);

  assert.equal(renders, 2, "a dispatch re-renders the component once");
  assert.equal(textOf(span), "1");
  assert.equal((root.root.containerInfo as FakeNode).children[0], box, "<div> reused");
  assert.equal(box.children[0], span, "<span> reused");
  assert.equal(span.children[0].updates, 1, "the value text was patched once");
  assert.equal(stats.created, created, "no host instance was re-created");
  assert.equal(stats.updated, 2, "only the text and the new onClick prop were patched");

  click(button);
  assert.equal(textOf(span), "2");
  assert.equal(renders, 3);
  assert.equal(stats.created, created, "still no re-creation");
  assert.equal(box.children.length, 2, "no extra children appeared");
});

test("useState: a no-op update does not re-render", () => {
  const root = createRoot(host, container());
  let renders = 0;

  function Counter() {
    renders += 1;
    const [count, setCount] = useState(0);
    return h("button", { onClick: () => setCount(1) }, String(count));
  }

  root.render(h(Counter));
  const button = find(root.root.containerInfo as FakeNode, "button");
  assert.equal(textOf(button), "0");

  click(button);
  assert.equal(renders, 2);
  assert.equal(textOf(button), "1");

  click(button); // same value -> the eager-state bailout drops the update
  assert.equal(renders, 2, "an update that computes the same state is dropped");
  assert.equal(textOf(button), "1");
});

test("useState: a functional update sees the pending state", () => {
  const root = createRoot(host, container());
  let renders = 0;

  function Stepper() {
    renders += 1;
    const [count, setCount] = useState(0);
    return h("button", { onClick: () => setCount((prev: number) => prev + 1) }, String(count));
  }

  root.render(h(Stepper));
  const button = find(root.root.containerInfo as FakeNode, "button");
  click(button);
  click(button);
  click(button);
  assert.equal(textOf(button), "3");
  assert.equal(renders, 4, "three updates, three re-renders");
});

test("useEffect: equal deps skip the re-run, unmount is the reverse of mount", () => {
  const root = createRoot(host, container());
  const log: string[] = [];

  function Leaf() {
    useEffect(() => {
      log.push("leaf mount");
      return () => log.push("leaf unmount");
    }, []);
    return h("em", {}, "leaf");
  }

  function App(props: { tick: number }) {
    useEffect(() => {
      log.push("one mount");
      return () => log.push("one unmount");
    }, []);
    useEffect(() => {
      log.push("two mount");
      return () => log.push("two unmount");
    }, [props.tick]);
    return h("div", { class: "app" }, h(Leaf));
  }

  root.render(h(App, { tick: 0 }));
  assert.deepEqual(log, ["one mount", "two mount", "leaf mount"]);

  log.length = 0;
  root.render(h(App, { tick: 0 }));
  assert.deepEqual(log, [], "deps unchanged: neither cleanup nor effect re-runs");

  log.length = 0;
  root.render(h(App, { tick: 1 }));
  assert.deepEqual(log, ["two unmount", "two mount"], "deps changed: cleanup before re-run");

  log.length = 0;
  root.unmount();
  assert.deepEqual(log, ["leaf unmount", "two unmount", "one unmount"]);
});

test("useLayoutEffect runs before passive effects, inside the same commit", () => {
  const root = createRoot(host, container());
  const log: string[] = [];

  function App() {
    useLayoutEffect(() => {
      log.push("layout");
    }, []);
    useEffect(() => {
      log.push("passive");
    }, []);
    return h("i", {}, "x");
  }

  root.render(h(App));
  assert.deepEqual(log, ["layout", "passive"]);
});

test("useMemo recomputes only when its deps change", () => {
  const root = createRoot(host, container());
  let calls = 0;

  function App(props: { a: number; b: number }) {
    const doubled = useMemo(() => {
      calls += 1;
      return props.a * 2;
    }, [props.a]);
    const passed = useMemo(() => {
      calls += 1;
      return props.b;
    }, [props.b]);
    return h("div", {}, `${doubled}|${passed}`);
  }

  root.render(h(App, { a: 1, b: 1 }));
  assert.equal(calls, 2, "both memos compute on mount");
  assert.equal(textOf((root.root.containerInfo as FakeNode).children[0]), "2|1");

  root.render(h(App, { a: 1, b: 2 }));
  assert.equal(calls, 3, "only the memo whose dep changed recomputes");
  assert.equal(textOf((root.root.containerInfo as FakeNode).children[0]), "2|2");

  root.render(h(App, { a: 1, b: 2 }));
  assert.equal(calls, 3, "a re-render with equal deps recomputes nothing");
});

test("keyed children: a move re-inserts one instance and re-creates nothing", () => {
  const root = createRoot(host, container());
  const item = (key: string) => h("li", { key }, key);

  function App(props: { order: string[] }) {
    return h("ul", null, ...props.order.map(item));
  }

  root.render(h(App, { order: ["a", "b", "c"] }));
  const list = (root.root.containerInfo as FakeNode).children[0];
  const before = list.children.slice();
  assert.deepEqual(list.children.map(textOf), ["a", "b", "c"]);

  const created = stats.created;
  root.render(h(App, { order: ["b", "a", "c"] }));

  assert.deepEqual(list.children.map(textOf), ["b", "a", "c"]);
  assert.equal(list.children[0], before[1], "<li b> kept its instance");
  assert.equal(list.children[1], before[0], "<li a> was moved, not re-created");
  assert.equal(list.children[2], before[2], "<li c> kept its instance");
  assert.equal(stats.created, created, "a move creates no host instance");
});

test("a different tag replaces the subtree and removes the old instances", () => {
  const box = container();

  function App(props: { tag: string }) {
    return h(props.tag, { class: "box" }, "content");
  }

  render(h(App, { tag: "section" }), box, host);
  const section = box.children[0];
  assert.equal(section.tag, "section");
  const created = stats.created;
  const removed = stats.removed;

  render(h(App, { tag: "div" }), box, host);
  assert.equal(box.children.length, 1);
  assert.equal(box.children[0].tag, "div");
  assert.notEqual(box.children[0], section);
  assert.equal(section.parent, null, "the replaced instance was detached");
  assert.equal(stats.created, created + 2, "the new element and its text were created");
  assert.equal(stats.removed, removed + 2, "the old element and its text were removed");
});

test("rules of hooks: a changed hook order is reported, not silently accepted", () => {
  const root = createRoot(host, container());

  function App(props: { plain: boolean }) {
    if (props.plain) {
      useState(0);
    } else {
      useMemo(() => 0, []);
    }
    return h("p", {}, "x");
  }

  root.render(h(App, { plain: true }));
  assert.throws(() => root.render(h(App, { plain: false })), /hook order changed/);
});

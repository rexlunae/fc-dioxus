import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { test } from "node:test";
import { checkout } from "../tools/sync-upstream.mjs";

const { FutureCssSelect } = await import(pathToFileURL(join(checkout(), "src/js/select.ts")));
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
const bridge = new AsyncFunction("dioxus", "document", "window", readFileSync(new URL("../crates/fc-dioxus/src/core/platform.js", import.meta.url), "utf8"));

test("select placement matches upstream and keeps flipped lists inside the viewport", async () => {
  const previous = Object.getOwnPropertyDescriptor(globalThis, "window");
  const viewport = { innerHeight: 800 };
  Object.defineProperty(globalThis, "window", { configurable: true, value: viewport });
  try {
    for (const anchor of [
      { top: 730, bottom: 760, left: 200, width: 120 },
      { top: 100, bottom: 130, left: 20, width: 200 },
    ]) {
      const actual = new Map();
      const expected = new Map();
      const invoker = { getBoundingClientRect: () => anchor };
      const list = { style: { setProperty: (key, value) => actual.set(key, value) } };
      const doc = { getElementById: id => id === "list" ? list : invoker };
      assert.equal(await bridge({ recv: async () => ["place", "list", "trigger"] }, doc, viewport), "ok");
      const binding = Object.assign(Object.create(FutureCssSelect.prototype), { invoker, list: { style: { setProperty: (key, value) => expected.set(key, value) } } });
      binding.position();
      assert.deepEqual(actual, expected, "the host bridge and pinned upstream agree");
      if (actual.get("inset-block-start") === "auto") {
        const bottom = viewport.innerHeight - parseFloat(actual.get("inset-block-end"));
        assert.equal(bottom, anchor.top - 2);
        assert.ok(bottom - 190 >= 0, "the popup's first row stays onscreen");
      } else {
        assert.equal(parseFloat(actual.get("inset-block-start")), anchor.bottom + 2);
        assert.equal(actual.get("inset-block-end"), "auto");
      }
    }
  } finally {
    if (previous) Object.defineProperty(globalThis, "window", previous);
    else Reflect.deleteProperty(globalThis, "window");
  }
});

test("a disclosure's state is read from the details around its summary", async () => {
  const section = { open: true };
  const summary = { closest: selector => selector === "details" ? section : null };
  const loose = { closest: () => null };
  const doc = { getElementById: id => ({ summary, loose })[id] ?? null };
  const ask = id => bridge({ recv: async () => ["disclosed", id, ""] }, doc, {});
  assert.equal(await ask("summary"), "true");
  section.open = false;
  assert.equal(await ask("summary"), "false");
  assert.equal(await ask("loose"), "missing", "a node outside any details");
  assert.equal(await ask("gone"), "missing");
});

test("a headline's cut is measured as upstream's dense list binding measures it", async () => {
  const { isCut } = await import(pathToFileURL(join(checkout(), "src/js/list.ts")));
  const TEXT = 3;
  const style = { paddingInlineStart: "4px", paddingInlineEnd: "4px", borderInlineStartWidth: "0px", borderInlineEndWidth: "0px" };
  const headline = (scroll, client, box, text) => ({
    scrollWidth: scroll,
    clientWidth: client,
    getBoundingClientRect: () => ({ width: box }),
    childNodes: [{ nodeType: TEXT, width: text }, { nodeType: 1, width: 500 }],
  });
  const doc = {
    nodes: {},
    getElementById(id) { return this.nodes[id] ?? null; },
    createRange() {
      let node;
      return { selectNodeContents: n => { node = n; }, getBoundingClientRect: () => ({ width: node.width }) };
    },
  };
  const globals = { document: doc, Node: { TEXT_NODE: TEXT }, getComputedStyle: () => style };
  const previous = Object.fromEntries(Object.keys(globals).map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)]));
  for (const [key, value] of Object.entries(globals)) Object.defineProperty(globalThis, key, { configurable: true, writable: true, value });
  try {
    const cases = [
      ["overflowing by whole pixels", headline(240, 200, 208, 232), true],
      ["a fraction of a pixel too wide", headline(200, 200, 208.3, 200.6), true],
      ["fitting with a fraction to spare", headline(200, 200, 208.6, 200.3), false],
      ["only its hidden label overflowing", headline(200, 200, 208, 120), false],
    ];
    for (const [name, node, expected] of cases) {
      doc.nodes.row = node;
      assert.equal(isCut(node), expected, `upstream: ${name}`);
      assert.equal(await bridge({ recv: async () => ["cut", "row", ""] }, doc, {}), String(expected), `bridge: ${name}`);
    }
    assert.equal(await bridge({ recv: async () => ["cut", "gone", ""] }, doc, {}), "missing");
  } finally {
    for (const [key, descriptor] of Object.entries(previous)) {
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
  }
});

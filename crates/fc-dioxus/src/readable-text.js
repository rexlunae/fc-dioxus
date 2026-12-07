// Readable-text audit, run inside a real browser page.
//
// Every visible text node is measured against what is actually painted behind it:
// the text colour composited over the stack of ancestor backgrounds, including every
// colour along a gradient, with each ancestor's opacity fading its whole group. axe-core reports such text as
// "incomplete" rather than as a violation, which is how text on a coloured or
// gradient box went unnoticed (agent-206#187). Here an unmeasurable background is a
// failure, so a page passes only when every piece of text is known to be readable.
//
// The check errs one way only: it may fail readable text, never pass unreadable
// text. In particular, a gradient counts in full wherever its box is under the
// text; text is not mapped into the gradient's own coordinates, so a label at one
// end of a gradient must also read against the other end. Designs should keep text
// readable across the whole of any gradient it sits on.
//
// Defines `window.fcReadableText(root?)`, returning
// `{ checked, failures: [{ text, path, ratio, required, color, background, reason }] }`.
// Shipped as `fc_dioxus::testing::READABLE_TEXT_SCRIPT` so applications run the same
// check on their own pages.
//
// The walk is synchronous, so nothing on the page changes while it runs. It reads each
// element's styles, boxes and backgrounds once however many text nodes sit inside it,
// parses each colour string once, and paints the points under one set of boxes once,
// since they are painted alike. It measures exactly what reading everything again for
// every text node and point would; only the repeated work goes, which on gradient
// designs was most of a full page's cost.
(() => {
  const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  // Colours parsed during the current call, by CSS string; nothing changes them.
  let parsed = new Map();
  // Any CSS colour (oklch, color-mix, system colours) to sRGB bytes and alpha.
  const parse = (value) => {
    let color = parsed.get(value);
    if (color) return color;
    canvas.clearRect(0, 0, 1, 1);
    canvas.fillStyle = "#000";
    canvas.fillStyle = value;
    canvas.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = canvas.getImageData(0, 0, 1, 1).data;
    color = { r, g, b, a: a / 255 };
    parsed.set(value, color);
    return color;
  };
  const over = (top, bottom) => {
    const a = top.a + bottom.a * (1 - top.a);
    if (a === 0) return { r: 0, g: 0, b: 0, a: 0 };
    const mix = (t, b) => (t * top.a + b * bottom.a * (1 - top.a)) / a;
    return { r: mix(top.r, bottom.r), g: mix(top.g, bottom.g), b: mix(top.b, bottom.b), a };
  };
  const linear = (n) => {
    const v = n / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  const luminance = ({ r, g, b }) => 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
  const ratio = (a, b) => {
    const [x, y] = [luminance(a), luminance(b)];
    return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
  };
  // `top` at `amount` over an opaque `bottom`: a faded group over what is beneath it.
  const mix = (bottom, top, amount) => ({
    r: bottom.r + (top.r - bottom.r) * amount,
    g: bottom.g + (top.g - bottom.g) * amount,
    b: bottom.b + (top.b - bottom.b) * amount,
    a: 1,
  });
  const lerp = (from, to, t) => ({
    r: from.r + (to.r - from.r) * t,
    g: from.g + (to.g - from.g) * t,
    b: from.b + (to.b - from.b) * t,
    a: from.a + (to.a - from.a) * t,
  });
  // A gradient's colour at position p (0 to 1), approached from before p or after
  // it: the two differ only at a hard edge, where stops share a position.
  const colorAt = (list, p, after) => {
    const [first, last] = [list[0], list[list.length - 1]];
    if (after ? p < first.pos : p <= first.pos) return first.color;
    if (after ? p >= last.pos : p > last.pos) return last.color;
    for (let i = 0; i + 1 < list.length; i += 1) {
      const [a, b] = [list[i], list[i + 1]];
      if (b.pos <= a.pos) continue;
      if (after ? a.pos <= p && p < b.pos : a.pos < p && p <= b.pos) return lerp(a.color, b.color, (p - a.pos) / (b.pos - a.pos));
    }
    return last.color;
  };
  // The colours an element's gradient layers paint together. The text can sit
  // anywhere along them, and a colour between two stops can match the text where
  // neither stop does, so each is sampled along its length and within every
  // transition (in sRGB; fine enough to find the worst case within rounding
  // whatever space it interpolates in), and on both sides of every hard edge.
  // Layers whose geometry, size, position, origin, repeat and attachment all match
  // paint the same position at the same place, so they are sampled together, as
  // the browser paints them. Others cannot be lined up without layout, so every
  // combination is taken, which can only make the check stricter; past a work
  // budget the background is reported as unmeasurable rather than half-searched.
  // Each sample lists one colour per layer, top first; null when unmeasurable.
  const STEPS = 64, WITHIN = 16, BUDGET = 20000;
  // Colours that agree to a hundredth in every channel count as one.
  const key = (c) => `${c.r.toFixed(2)},${c.g.toFixed(2)},${c.b.toFixed(2)},${c.a.toFixed(2)}`;
  const at = (list) => {
    const points = new Set(list.map((stop) => stop.pos));
    for (let k = 0; k <= STEPS; k += 1) points.add(k / STEPS);
    list.forEach((a, i) => {
      const b = list[i + 1];
      if (b && b.pos > a.pos) for (let k = 1; k < WITHIN; k += 1) points.add(a.pos + ((b.pos - a.pos) * k) / WITHIN);
    });
    return [...points];
  };
  const samples = (gradients) => {
    if (!gradients.length) return [[]];
    if (gradients.every((g) => g.geometry === gradients[0].geometry)) {
      const points = new Set(gradients.flatMap((g) => at(g.list)));
      // Most samples repeat exactly (both sides of a point that is no edge, a band of
      // one colour), and a repeat can only paint a backdrop already painted.
      const distinct = new Map();
      for (const p of points) for (const after of [false, true]) {
        const sample = gradients.map((g) => colorAt(g.list, p, after));
        const exact = sample.map(({ r, g, b, a }) => `${r},${g},${b},${a}`).join(";");
        if (!distinct.has(exact)) distinct.set(exact, sample);
      }
      return [...distinct.values()];
    }
    const own = gradients.map((g) => {
      const seen = new Map();
      for (const p of at(g.list)) for (const after of [false, true]) {
        const color = colorAt(g.list, p, after);
        seen.set(key(color), color);
      }
      return [...seen.values()];
    });
    if (own.reduce((n, colors) => n * colors.length, 1) > BUDGET) return null;
    return own.reduce((combos, colors) => combos.flatMap((combo) => colors.map((color) => [...combo, color])), [[]]);
  };
  const hex = ({ r, g, b, a }) => `rgba(${Math.round(r)},${Math.round(g)},${Math.round(b)},${a.toFixed(2)})`;
  // Each gradient layer of a background-image as its colour stops with resolved
  // positions (0 to 1); null for a url() image, which cannot be read.
  const COLOR = /(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\([^()]*(?:\([^()]*\)[^()]*)*\)|#[0-9a-f]{3,8}\b|\btransparent\b/gi;
  const layersOf = (image) => {
    const out = [];
    let depth = 0, start = 0;
    for (let i = 0; i < image.length; i += 1) {
      if (image[i] === "(") depth += 1;
      else if (image[i] === ")") depth -= 1;
      else if (image[i] === "," && depth === 0) { out.push(image.slice(start, i)); start = i + 1; }
    }
    out.push(image.slice(start));
    return out;
  };
  const stops = (image, s) => {
    if (!image || image === "none") return [];
    if (/url\(/.test(image)) return null;
    // A layer's placement, from the comma-separated per-layer properties (a shorter
    // list repeats, as CSS does).
    const placement = (i) => ["backgroundSize", "backgroundPosition", "backgroundRepeat", "backgroundOrigin", "backgroundAttachment"]
      .map((name) => { const list = s ? layersOf(s[name] || "") : [""]; return list[i % list.length].trim(); }).join("|");
    return layersOf(image).map((layer, index) => ({ layer: layer.trim(), index })).filter(({ layer }) => layer !== "none").map(({ layer, index }) => {
      const list = [];
      let geometry = null;
      for (const match of layer.matchAll(COLOR)) {
        // What precedes the first stop (function, direction, shape) is the geometry.
        if (geometry === null) geometry = `${layer.slice(0, match.index).replace(/\s+/g, " ")}|${placement(index)}`;
        const color = parse(match[0]);
        // Up to two positions follow a stop; only percentages can be placed without layout.
        const after = layer.slice(match.index + match[0].length).match(/^\s*(-?[\d.]+%)?\s*(-?[\d.]+%)?/);
        const positions = [after?.[1], after?.[2]].filter(Boolean).map((p) => parseFloat(p) / 100);
        if (positions.length === 0) list.push({ color, pos: null });
        for (const pos of positions) list.push({ color, pos });
      }
      // As CSS resolves them: the first unplaced stop at 0 and the last at 1; each
      // placed stop no earlier than the placed ones before it; then each run of
      // unplaced stops evenly between its neighbours.
      if (list.length && list[0].pos === null) list[0].pos = 0;
      if (list.length && list[list.length - 1].pos === null) list[list.length - 1].pos = 1;
      let floor = -Infinity;
      for (const stop of list) if (stop.pos !== null) { stop.pos = Math.max(stop.pos, floor); floor = stop.pos; }
      for (let i = 0; i < list.length; i += 1) {
        if (list[i].pos !== null) continue;
        let j = i;
        while (list[j].pos === null) j += 1;
        const [a, b] = [list[i - 1].pos, list[j].pos];
        for (let k = i; k < j; k += 1) list[k].pos = a + ((b - a) * (k - i + 1)) / (j - i + 1);
      }
      return { geometry, list };
    }).filter((gradient) => gradient.list.length);
  };
  // The box an element's background paints, from background-clip.
  const paintedBox = (el, s) => {
    const box = el.getBoundingClientRect();
    const px = (v) => parseFloat(v) || 0;
    const clip = s.backgroundClip;
    let [top, right, bottom, left] = [box.top, box.right, box.bottom, box.left];
    if (clip === "padding-box" || clip === "content-box") {
      top += px(s.borderTopWidth); right -= px(s.borderRightWidth); bottom -= px(s.borderBottomWidth); left += px(s.borderLeftWidth);
    }
    if (clip === "content-box") {
      top += px(s.paddingTop); right -= px(s.paddingRight); bottom -= px(s.paddingBottom); left += px(s.paddingLeft);
    }
    return { top, right, bottom, left };
  };
  const contains = (box, [x, y]) => x >= box.left && x <= box.right && y >= box.top && y <= box.bottom;
  const path = (element) => {
    const parts = [];
    for (let node = element; node && node.nodeType === 1 && parts.length < 5; node = node.parentElement) {
      const id = node.id ? `#${node.id}` : "";
      const cls = [...node.classList].slice(0, 2).map((c) => `.${c}`).join("");
      parts.unshift(`${node.localName}${id}${cls}`);
      if (node.id) break;
    }
    return parts.join(" > ");
  };
  const fixture = (element) => element.closest("[data-fixture],[data-showcase]")?.getAttribute("data-fixture") ?? null;

  window.fcReadableText = (root = document.body) => {
    parsed = new Map();
    // What each element paints behind the text inside it, read once.
    const layers = new Map();
    const layerOf = (el) => {
      let layer = layers.get(el);
      if (layer) return layer;
      const s = getComputedStyle(el);
      const image = stops(s.backgroundImage, s);
      const painted = image && image.length ? samples(image) : null;
      layer = {
        element: el,
        color: parse(s.backgroundColor),
        // Gradient samples, each one colour per layer.
        painted,
        // An image that cannot be read, or gradients too many to search.
        unreadable: image === null || (image.length > 0 && painted === null),
        // <html> and <body> backgrounds fill the canvas, whatever their boxes.
        box: el === document.documentElement || el === document.body ? null : paintedBox(el, s),
        opacity: parseFloat(s.opacity),
      };
      layers.set(el, layer);
      return layer;
    };
    // How each element clips what is inside it, read once.
    const clips = new Map();
    const clipOf = (el) => {
      let clip = clips.get(el);
      if (clip) return clip;
      const s = getComputedStyle(el);
      clip = { x: s.overflowX !== "visible", y: s.overflowY !== "visible", topLayer: el.matches(":popover-open, :modal") };
      if (clip.x || clip.y) {
        const box = el.getBoundingClientRect();
        const px = (v) => parseFloat(v) || 0;
        clip.left = box.left + px(s.borderLeftWidth);
        clip.right = box.right - px(s.borderRightWidth);
        clip.top = box.top + px(s.borderTopWidth);
        clip.bottom = box.bottom - px(s.borderBottomWidth);
      }
      clips.set(el, clip);
      return clip;
    };
    const scheme = getComputedStyle(document.documentElement).colorScheme;
    // The UA canvas when nothing paints a background.
    const page = parse(/dark/.test(scheme) && !/light/.test(scheme) ? "#121212" : "#ffffff");
    const failures = [];
    let checked = 0;
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const text = node.textContent.replace(/\s+/g, " ").trim();
      if (!text) continue;
      const element = node.parentElement;
      if (!element || element.closest("script,style,noscript,template,svg,title")) continue;
      // Visible to sighted users at all: rendered, not clipped away, not transparent.
      if (!element.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true })) continue;
      if (element.closest(".fc-u-visually-hidden")) continue;
      const range = document.createRange();
      range.selectNodeContents(node);
      const box = range.getBoundingClientRect();
      if (box.width < 1 || box.height < 1) continue;
      // WCAG 1.4.3 exempts inactive controls.
      if (element.closest(":disabled,[aria-disabled='true'],[inert]")) continue;

      const style = getComputedStyle(element);
      let ink = [parse(style.color)];
      // Gradient text paints with its own background; that background is the ink.
      const clipped = style.webkitBackgroundClip === "text" || style.backgroundClip === "text";
      if (clipped) {
        const own = stops(style.backgroundImage);
        if (own && own.length) ink = samples(own).flat();
      }
      // Only the part of the text a clipping or scrolling ancestor lets show is
      // painted. A top-layer element (an open popover or modal) escapes the clips
      // of everything around it.
      let rects = [...range.getClientRects()].map((r) => ({ left: r.left, right: r.right, top: r.top, bottom: r.bottom }));
      for (let el = element; el; el = el.parentElement) {
        const clip = clipOf(el);
        if (clip.x || clip.y) {
          rects = rects.map((rect) => ({
            left: clip.x ? Math.max(rect.left, clip.left) : rect.left,
            right: clip.x ? Math.min(rect.right, clip.right) : rect.right,
            top: clip.y ? Math.max(rect.top, clip.top) : rect.top,
            bottom: clip.y ? Math.min(rect.bottom, clip.bottom) : rect.bottom,
          }));
        }
        if (clip.topLayer) break;
      }
      rects = rects.filter((r) => r.right - r.left >= 1 && r.bottom - r.top >= 1);
      // Clipped out of sight entirely: nobody can read it, so there is nothing to measure.
      if (!rects.length) continue;
      // Every ancestor up to the root: a background only matters above the first
      // opaque one under the text, but opacity anywhere fades the whole group beneath it.
      const chain = [];
      for (let el = element; el; el = el.parentElement) {
        // Gradient text's own background is its ink, not its backdrop.
        const own = el === element && clipped;
        chain.push(own ? { ...layerOf(el), color: { r: 0, g: 0, b: 0, a: 0 }, painted: null, unreadable: false } : layerOf(el));
      }
      chain.reverse();
      // Where to look: the ends of each piece of the text, and both sides of every
      // edge of a box that starts or stops under it, so each region where a
      // different set of boxes paints is looked at once.
      const points = [];
      for (const r of rects) {
        const xs = new Set([r.left + 0.5, r.right - 0.5]);
        const ys = new Set([(r.top + r.bottom) / 2]);
        for (const { box } of chain) {
          if (!box) continue;
          for (const x of [box.left - 0.5, box.left + 0.5, box.right - 0.5, box.right + 0.5]) if (x > r.left && x < r.right) xs.add(x);
          for (const y of [box.top - 0.5, box.top + 0.5, box.bottom - 0.5, box.bottom + 0.5]) if (y > r.top && y < r.bottom) ys.add(y);
        }
        for (const x of xs) for (const y of ys) points.push([x, y]);
      }
      // Points under the same boxes are painted alike: paint each such region once.
      const regions = new Map();
      for (const point of points) {
        const under = chain.map((layer) => (!layer.box || contains(layer.box, point) ? 1 : 0)).join("");
        if (!regions.has(under)) regions.set(under, point);
      }
      // Paint from the root down, at each point. Each candidate is one possible
      // backdrop: a point, and a choice of gradient sample. An element with opacity
      // below 1 remembers what was painted beneath it, so its whole group
      // (backgrounds inside it and the text) is faded over that. An unreadable image
      // leaves the backdrop unknown until an opaque fill covers it, and a group faded
      // over an unknown backdrop stays unknown. `faded` keys a candidate's groups.
      const candidates = [];
      for (const point of regions.values()) {
        let here = [{ bg: page, groups: [], faded: "", unknown: null }];
        for (const layer of chain) {
          if (layer.opacity < 1) {
            here = here.map((c) => ({
              ...c,
              groups: [...c.groups, { base: c.bg, unknown: c.unknown, opacity: layer.opacity }],
              faded: `${c.faded}|${key(c.bg)}/${layer.opacity}/${c.unknown ? 1 : 0}`,
            }));
          }
          if (layer.box && !contains(layer.box, point)) continue;
          // A box that paints nothing leaves every backdrop exactly as it was (the
          // backdrop is opaque, so a transparent fill composites to the same colour).
          if (layer.color.a === 0 && !layer.painted && !layer.unreadable) continue;
          here = here.flatMap((c) => {
            const next = { ...c, bg: over(layer.color, c.bg), unknown: layer.color.a === 1 ? null : c.unknown };
            if (layer.unreadable) return [{ ...next, unknown: layer.element }];
            if (!layer.painted) return [next];
            // Layers are listed top first and painted bottom first.
            return layer.painted.map((sample) => ({ ...next, bg: sample.reduceRight((bg, color) => over(color, bg), next.bg) }));
          });
          // Identical backdrops need measuring once.
          const seen = new Set();
          here = here.filter((c) => {
            const k = `${key(c.bg)}|${c.unknown ? 1 : 0}${c.faded}`;
            if (seen.has(k)) return false;
            seen.add(k);
            return true;
          });
        }
        for (const c of here) candidates.push(c);
      }
      const unknown = candidates.map((c) => c.unknown ?? c.groups.find((g) => g.unknown)?.unknown).find(Boolean);
      if (unknown) {
        failures.push({ text: text.slice(0, 60), path: path(element), fixture: fixture(element), reason: `background image on ${path(unknown)} cannot be measured` });
        continue;
      }
      const fade = (color, groups) => groups.reduceRight((painted, { base, opacity }) => mix(base, painted, opacity), color);
      const size = parseFloat(style.fontSize);
      const large = size >= 24 || (size >= 18.66 && parseInt(style.fontWeight, 10) >= 700);
      const required = large ? 3 : 4.5;
      let worst = Infinity, worstInk = ink[0], worstBg = candidates[0].bg;
      for (const { bg, groups } of candidates) for (const color of ink) {
        const painted = fade(over(color, bg), groups);
        const behind = fade(bg, groups);
        const r = ratio(painted, behind);
        if (r < worst) { worst = r; worstInk = painted; worstBg = behind; }
      }
      checked += 1;
      // A hundredth of slack for rounding in colour conversion.
      if (worst < required - 0.01) {
        failures.push({ text: text.slice(0, 60), path: path(element), fixture: fixture(element), ratio: Math.round(worst * 100) / 100, required, color: hex(worstInk), background: hex(worstBg) });
      }
    }
    return { checked, failures };
  };
})();

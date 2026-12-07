// Readable-text audit, run inside a real browser page.
//
// Every visible text node is measured against what is actually painted behind it:
// the text colour composited over the stack of ancestor backgrounds, including every
// colour along a gradient, with each ancestor's opacity fading its whole group. axe-core reports such text as
// "incomplete" rather than as a violation, which is how text on a coloured or
// gradient box went unnoticed (agent-206#187). Here an unmeasurable background is a
// failure, so a page passes only when every piece of text is known to be readable.
//
// Defines `window.fcReadableText(root?)`, returning
// `{ checked, failures: [{ text, path, ratio, required, color, background, reason }] }`.
// Shipped as `fc_dioxus::testing::READABLE_TEXT_SCRIPT` so applications run the same
// check on their own pages.
(() => {
  const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  // Any CSS colour (oklch, color-mix, system colours) to sRGB bytes and alpha.
  const parse = (value) => {
    canvas.clearRect(0, 0, 1, 1);
    canvas.fillStyle = "#000";
    canvas.fillStyle = value;
    canvas.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = canvas.getImageData(0, 0, 1, 1).data;
    return { r, g, b, a: a / 255 };
  };
  const over = (top, bottom) => {
    const a = top.a + bottom.a * (1 - top.a);
    if (a === 0) return { r: 0, g: 0, b: 0, a: 0 };
    const mix = (t, b) => (t * top.a + b * bottom.a * (1 - top.a)) / a;
    return { r: mix(top.r, bottom.r), g: mix(top.g, bottom.g), b: mix(top.b, bottom.b), a };
  };
  const luminance = ({ r, g, b }) => {
    const [R, G, B] = [r, g, b].map((n) => n / 255).map((n) => (n <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4));
    return 0.2126 * R + 0.7152 * G + 0.0722 * B;
  };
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
  // A gradient's colours between its stops too: the text can sit anywhere along it,
  // and a colour between two stops can match the text where neither stop does.
  // Sampled in sRGB; the steps are fine enough that the worst case is found to
  // within rounding whatever space the gradient interpolates in.
  const STEPS = 32;
  const spread = (colors) => {
    if (colors.length < 2) return colors;
    const out = [];
    for (let i = 0; i + 1 < colors.length; i += 1) {
      const [from, to] = [colors[i], colors[i + 1]];
      for (let step = 0; step < STEPS; step += 1) {
        const t = step / STEPS;
        out.push({
          r: from.r + (to.r - from.r) * t,
          g: from.g + (to.g - from.g) * t,
          b: from.b + (to.b - from.b) * t,
          a: from.a + (to.a - from.a) * t,
        });
      }
    }
    out.push(colors[colors.length - 1]);
    return out;
  };
  const hex = ({ r, g, b, a }) => `rgba(${Math.round(r)},${Math.round(g)},${Math.round(b)},${a.toFixed(2)})`;
  // Colour stops of every gradient layer; null for a url() image, which cannot be read.
  const stops = (image) => {
    if (!image || image === "none") return [];
    if (/url\(/.test(image)) return null;
    const found = image.match(/(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\([^()]*(?:\([^()]*\)[^()]*)*\)|#[0-9a-f]{3,8}\b|\btransparent\b/gi) || [];
    return found.map(parse);
  };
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
        if (own && own.length) ink = spread(own);
      }
      // Every ancestor up to the root: a background only matters above the first
      // opaque one, but opacity anywhere fades the whole group beneath it.
      const chain = [];
      let unmeasurable = null;
      for (let el = element; el; el = el.parentElement) {
        const s = getComputedStyle(el);
        const image = el === element && clipped ? [] : stops(s.backgroundImage);
        if (image === null) { unmeasurable = el; break; }
        const color = el === element && clipped ? { r: 0, g: 0, b: 0, a: 0 } : parse(s.backgroundColor);
        chain.push({ color, image: spread(image), opacity: parseFloat(s.opacity) });
      }
      if (unmeasurable) {
        failures.push({ text: text.slice(0, 60), path: path(element), fixture: fixture(element), reason: `background image on ${path(unmeasurable)} cannot be measured` });
        continue;
      }
      // Paint from the root down. Each candidate is one choice of gradient colour per
      // layer; an element with opacity below 1 remembers what was painted beneath it,
      // so its whole group (backgrounds inside it and the text) is faded over that.
      let candidates = [{ bg: page, groups: [] }];
      for (const layer of chain.reverse()) {
        candidates = candidates.map(({ bg, groups }) => ({
          bg,
          groups: layer.opacity < 1 ? [...groups, { base: bg, opacity: layer.opacity }] : groups,
        }));
        candidates = candidates.map((c) => ({ ...c, bg: over(layer.color, c.bg) }));
        if (layer.image.length) {
          candidates = candidates.flatMap((c) => layer.image.map((stop) => ({ ...c, bg: over(stop, c.bg) })));
        }
        // An opaque fill hides every choice beneath it, unless a fading group spans it.
        if (layer.color.a === 1 && !layer.image.length && candidates.every((c) => !c.groups.length)) {
          candidates = [candidates[0]];
        }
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

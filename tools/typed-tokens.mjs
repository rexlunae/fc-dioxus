// Turns upstream's token values into typed Rust data for fc-tokens' `Value`.
//
// Every value upstream ships must match one of these shapes. Anything else fails the
// sync, so new CSS syntax upstream is noticed here instead of reaching a renderer that
// cannot read CSS as an unparsed string.

export const variantName = name => name.replace(/^--fc-/, "").split("-").map(s => s[0].toUpperCase() + s.slice(1)).join("");

export const rustFloat = text => {
  const parsed = Number(text);
  if (!Number.isFinite(parsed) || String(text).trim() === "") throw new Error(`not a number: ${text}`);
  const n = parsed === 0 ? 0 : parsed;
  const s = String(n);
  return /[.e]/.test(s) ? s : `${s}.0`;
};

const NUM = String.raw`-?(?:\d+\.?\d*|\.\d+)`;

export function findMatchingParen(text, openIndex) {
  let depth = 0;
  let quote = null;
  for (let i = openIndex; i < text.length; i++) {
    const ch = text[i];
    if (quote) {
      if (ch === "\\" && i + 1 < text.length) {
        i++;
      } else if (ch === quote) {
        quote = null;
      }
      continue;
    }
    if (ch === "\"" || ch === "'") {
      quote = ch;
    } else if (ch === "(") {
      depth++;
    } else if (ch === ")") {
      depth--;
      if (depth === 0) return i;
    }
  }
  throw new Error(`unbalanced parentheses in: ${text}`);
}

export function splitTopLevel(text, delimiter = ",") {
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quote) {
      if (ch === "\\" && i + 1 < text.length) i++;
      else if (ch === quote) quote = null;
      continue;
    }
    if (ch === "\"" || ch === "'") quote = ch;
    else if (ch === "(") depth++;
    else if (ch === ")") depth--;
    else if (depth === 0 && ch === delimiter) {
      out.push(text.slice(start, i).trim());
      start = i + 1;
    }
  }
  const tail = text.slice(start).trim();
  if (tail.length > 0 || out.length > 0) out.push(tail);
  return out;
}

export function splitWhitespaceTopLevel(text) {
  const out = [];
  let depth = 0;
  let quote = null;
  let start = -1;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quote) {
      if (ch === "\\" && i + 1 < text.length) i++;
      else if (ch === quote) quote = null;
      continue;
    }
    if (ch === "\"" || ch === "'") {
      if (start === -1) start = i;
      quote = ch;
    } else if (ch === "(") {
      if (start === -1) start = i;
      depth++;
    } else if (ch === ")") {
      depth--;
    } else if (depth === 0 && /\s/.test(ch)) {
      if (start !== -1) {
        out.push(text.slice(start, i));
        start = -1;
      }
    } else if (start === -1) {
      start = i;
    }
  }
  if (start !== -1) out.push(text.slice(start));
  return out;
}

/** Expand CSS `light-dark(a, b)` expressions into `{ light, dark }`, or `null` if absent. */
export function splitLightDark(text) {
  if (!text.includes("light-dark(")) return null;
  const pick = index => {
    let current = text;
    for (let guard = 0; guard < 16 && current.includes("light-dark("); guard++) {
      let out = "";
      let pos = 0;
      while (pos < current.length) {
        const start = current.indexOf("light-dark(", pos);
        if (start === -1) {
          out += current.slice(pos);
          break;
        }
        out += current.slice(pos, start);
        const open = start + "light-dark".length;
        const close = findMatchingParen(current, open);
        const parts = splitTopLevel(current.slice(open + 1, close), ",");
        if (parts.length !== 2) throw new Error(`invalid light-dark(): ${text}`);
        out += parts[index];
        pos = close + 1;
      }
      current = out.trim();
    }
    if (current.includes("light-dark(")) throw new Error(`deeply nested light-dark(): ${text}`);
    return current;
  };
  return { light: pick(0), dark: pick(1) };
}

function hexColor(text) {
  const m = /^#([0-9a-f]{3,8})$/i.exec(text);
  if (!m || ![3, 4, 6, 8].includes(m[1].length)) return null;
  let h = m[1];
  if (h.length <= 4) h = [...h].map(c => c + c).join("");
  const byte = i => parseInt(h.slice(i, i + 2), 16);
  const a = h.length === 8 ? byte(6) / 255 : 1.0;
  return { r: byte(0), g: byte(2), b: byte(4), a };
}

function rgbColor(text) {
  const space = new RegExp(String.raw`^rgba?\(\s*(\d+)\s+(\d+)\s+(\d+)\s*(?:/\s*(${NUM})(%?)\s*)?\)$`, "i").exec(text);
  const comma = space ? null : new RegExp(String.raw`^rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*(?:,\s*(${NUM})(%?)\s*)?\)$`, "i").exec(text);
  const m = space ?? comma;
  if (!m) return null;
  for (const c of m.slice(1, 4)) if (Number(c) > 255) throw new Error(`colour channel out of range: ${text}`);
  let a = m[4] !== undefined ? Number(m[4]) : 1.0;
  if (m[5] === "%") a /= 100;
  return { r: Number(m[1]), g: Number(m[2]), b: Number(m[3]), a };
}

export function rustRgba(c) {
  return `Rgba { r: ${c.r}, g: ${c.g}, b: ${c.b}, a: ${rustFloat(c.a)} }`;
}

function srgbToLinear(byte) {
  const s = byte / 255.0;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function linearToSrgb(linear) {
  const c = Math.min(1.0, Math.max(0.0, linear));
  return c <= 0.0031308 ? 12.92 * c : 1.055 * (c ** (1.0 / 2.4)) - 0.055;
}

export function evalColorMixConcrete(linear, ca, weightA, cb, weightB, alphaScale) {
  const aa = Math.min(1.0, Math.max(0.0, ca.a));
  const ab = Math.min(1.0, Math.max(0.0, cb.a));
  const alphaInterp = aa * weightA + ab * weightB;
  if (alphaInterp <= 0.0) return { r: 0, g: 0, b: 0, a: 0.0 };
  const conv = ch => (linear ? srgbToLinear(ch) : ch / 255.0);
  const mixCh = (xa, xb) => {
    const interp = (conv(xa) * aa * weightA + conv(xb) * ab * weightB) / alphaInterp;
    const unit = linear ? linearToSrgb(interp) : interp;
    return Math.round(Math.min(1.0, Math.max(0.0, unit)) * 255.0);
  };
  return {
    r: mixCh(ca.r, cb.r),
    g: mixCh(ca.g, cb.g),
    b: mixCh(ca.b, cb.b),
    a: Math.min(1.0, Math.max(0.0, alphaInterp * alphaScale)),
  };
}

function parsePercentage(token) {
  const m = new RegExp(`^(${NUM})%$`).exec(token);
  return m ? Number(m[1]) : null;
}

function parseColorAst(text, knownTokens, knownThemeTokens) {
  const value = text.trim();
  if (value === "transparent") return { kind: "rgba", rgba: { r: 0, g: 0, b: 0, a: 0.0 } };
  const concrete = hexColor(value) ?? rgbColor(value);
  if (concrete) return { kind: "rgba", rgba: concrete };

  const varMatch = /^var\((--fc-[a-z0-9-]+)\)$/.exec(value);
  if (varMatch) {
    const name = varMatch[1];
    if (knownTokens.has(name)) return { kind: "token", name };
    if (knownThemeTokens?.has(name)) return { kind: "theme", name };
    throw new Error(`token refers to an unknown token: ${value}`);
  }

  if (/^color-mix\(/i.test(value)) {
    const open = value.indexOf("(");
    const close = findMatchingParen(value, open);
    if (close !== value.length - 1) return null;
    const args = splitTopLevel(value.slice(open + 1, close), ",");
    if (args.length !== 3) throw new Error(`unsupported color-mix syntax: ${value}`);
    const spaceMatch = /^in\s+(srgb-linear|srgb)$/i.exec(args[0]);
    if (!spaceMatch) throw new Error(`unsupported color-mix color space: ${value}`);
    const linear = spaceMatch[1].toLowerCase() === "srgb-linear";

    const parseMixStop = stopText => {
      const tokens = splitWhitespaceTopLevel(stopText);
      if (tokens.length === 1) {
        const c = parseColorAst(tokens[0], knownTokens, knownThemeTokens);
        if (!c) throw new Error(`invalid color-mix color: ${stopText}`);
        return { color: c, pct: null };
      }
      if (tokens.length === 2) {
        const pFirst = parsePercentage(tokens[0]);
        const pLast = parsePercentage(tokens[1]);
        if (pFirst !== null && pLast === null) {
          const c = parseColorAst(tokens[1], knownTokens, knownThemeTokens);
          if (!c) throw new Error(`invalid color-mix color: ${stopText}`);
          return { color: c, pct: pFirst };
        }
        if (pLast !== null && pFirst === null) {
          const c = parseColorAst(tokens[0], knownTokens, knownThemeTokens);
          if (!c) throw new Error(`invalid color-mix color: ${stopText}`);
          return { color: c, pct: pLast };
        }
      }
      throw new Error(`unsupported color-mix stop: ${stopText}`);
    };

    const s1 = parseMixStop(args[1]);
    const s2 = parseMixStop(args[2]);
    let p1 = s1.pct;
    let p2 = s2.pct;
    if (p1 === null && p2 === null) {
      p1 = 50;
      p2 = 50;
    } else if (p1 !== null && p2 === null) {
      p2 = 100 - p1;
    } else if (p1 === null && p2 !== null) {
      p1 = 100 - p2;
    }
    const sum = p1 + p2;
    if (sum <= 0) throw new Error(`invalid color-mix percentages: ${value}`);
    const weightA = p1 / sum;
    const weightB = p2 / sum;
    const alphaScale = sum < 100 ? sum / 100 : 1.0;

    if (s1.color.kind === "rgba" && s2.color.kind === "rgba") {
      return {
        kind: "rgba",
        rgba: evalColorMixConcrete(linear, s1.color.rgba, weightA, s2.color.rgba, weightB, alphaScale),
      };
    }
    return { kind: "mix", linear, a: s1.color, weightA, b: s2.color, weightB, alphaScale };
  }

  return null;
}

function parseLengthConcrete(text) {
  const m = new RegExp(`^(${NUM})(rem|px|em|ch)$`).exec(text);
  if (m) return `Length::${{ rem: "Rem", px: "Px", em: "Em", ch: "Ch" }[m[2]]}(${rustFloat(m[1])})`;
  if (/^-?0$/.test(text)) return "Length::Px(0.0)";
  return null;
}

function parseLengthAst(text, knownTokens, knownThemeTokens) {
  const concrete = parseLengthConcrete(text);
  if (concrete) return { kind: "concrete", rust: concrete };
  const m = /^var\((--fc-[a-z0-9-]+)\)$/.exec(text);
  if (!m) return null;
  const name = m[1];
  if (knownTokens.has(name)) return { kind: "token", name };
  if (knownThemeTokens?.has(name)) return { kind: "theme", name };
  throw new Error(`token refers to an unknown token: ${text}`);
}

function reference(text, known) {
  const m = /^var\((--fc-[a-z0-9-]+)\)$/.exec(text);
  if (!m) return null;
  if (!known.has(m[1])) throw new Error(`token refers to an unknown token: ${text}`);
  return `Token::${variantName(m[1])}`;
}

function parseGradientAngle(kind, prelude) {
  if (kind === "radial-gradient") return 180.0;
  if (kind === "conic-gradient") {
    const m = new RegExp(String.raw`\bfrom\s+(${NUM})(deg|turn|rad|grad)\b`, "i").exec(prelude);
    if (!m) return 0.0;
    return convertAngle(Number(m[1]), m[2].toLowerCase());
  }
  const angleMatch = new RegExp(String.raw`(?:^|\s)(${NUM})(deg|turn|rad|grad)(?:\s|$)`, "i").exec(prelude);
  if (angleMatch) return convertAngle(Number(angleMatch[1]), angleMatch[2].toLowerCase());
  const dirMatch = /\bto\s+(top|bottom|left|right)(?:\s+(top|bottom|left|right))?/i.exec(prelude);
  if (dirMatch) {
    const parts = [dirMatch[1], dirMatch[2]].filter(Boolean).map(s => s.toLowerCase()).sort().join(" ");
    const table = {
      top: 0.0,
      right: 90.0,
      bottom: 180.0,
      left: 270.0,
      "right top": 45.0,
      "bottom right": 135.0,
      "bottom left": 225.0,
      "left top": 315.0,
    };
    if (parts in table) return table[parts];
  }
  return 180.0;
}

function convertAngle(value, unit) {
  if (unit === "deg") return value;
  if (unit === "turn") return value * 360.0;
  if (unit === "grad") return value * 0.9;
  if (unit === "rad") return (value * 180.0) / Math.PI;
  throw new Error(`unknown angle unit: ${unit}`);
}

const STOP_POS_RE = new RegExp(`^${NUM}(?:%|px|rem|em|ch|deg|rad|grad|turn)?$`, "i");

function parseGradientAst(text, knownTokens, knownThemeTokens) {
  const m = /^(linear-gradient|repeating-linear-gradient|radial-gradient|conic-gradient)\(/i.exec(text);
  if (!m) return null;
  const kind = m[1].toLowerCase();
  const open = text.indexOf("(");
  const close = findMatchingParen(text, open);
  if (close !== text.length - 1) return null;
  const args = splitTopLevel(text.slice(open + 1, close), ",");
  if (args.length < 2) throw new Error(`gradient needs at least two arguments: ${text}`);

  const looksLikeColor = s => /^(?:#|rgb\(|rgba\(|transparent\b|var\(|color-mix\()/i.test(s.trim());
  let angleDeg = kind === "conic-gradient" ? 0.0 : 180.0;
  let stopArgs = args;
  if (!looksLikeColor(args[0])) {
    angleDeg = parseGradientAngle(kind, args[0]);
    stopArgs = args.slice(1);
  }

  const parsedStops = [];
  for (const stop of stopArgs) {
    const tokens = splitWhitespaceTopLevel(stop);
    const colorTokens = tokens.filter(t => !STOP_POS_RE.test(t));
    if (colorTokens.length === 0) continue; // color hint
    if (colorTokens.length !== 1) throw new Error(`unsupported gradient stop: ${stop}`);
    const parsed = parseColorAst(colorTokens[0], knownTokens, knownThemeTokens);
    if (!parsed) throw new Error(`unsupported gradient color stop: ${stop}`);
    parsedStops.push(parsed);
  }
  if (parsedStops.length < 2) throw new Error(`gradient needs at least two color stops: ${text}`);
  return { kind: "gradient", angleDeg, start: parsedStops[0], end: parsedStops[parsedStops.length - 1] };
}

function parseShadowAst(text, knownTokens, knownThemeTokens) {
  const layers = splitTopLevel(text, ",");
  const parsed = layers.map(layer => {
    const parts = splitWhitespaceTopLevel(layer);
    if (parts.length !== 4 && parts.length !== 5) return null;
    const lengths = parts.slice(0, parts.length - 1).map(p => parseLengthAst(p, knownTokens, knownThemeTokens));
    if (!lengths.every(Boolean)) return null;
    const [x, y, blur] = lengths;
    const spread = lengths.length === 4 ? lengths[3] : { kind: "concrete", rust: "Length::Px(0.0)" };
    const colorAst = parseColorAst(parts[parts.length - 1], knownTokens, knownThemeTokens);
    if (!colorAst) return null;
    return { x, y, blur, spread, color: colorAst };
  });
  if (!parsed.every(Boolean)) return null;
  const concrete = parsed.every(
    l => l.x.kind === "concrete" && l.y.kind === "concrete" && l.blur.kind === "concrete" && l.spread.kind === "concrete" && l.color.kind === "rgba"
  );
  return { kind: "shadows", concrete, layers: parsed };
}

function shadowsRust(layers) {
  const items = layers.map(
    l => `Shadow { x: ${l.x.rust}, y: ${l.y.rust}, blur: ${l.blur.rust}, spread: ${l.spread.rust}, color: ${rustRgba(l.color.rgba)} }`
  );
  return `Value::Shadows(&[${items.join(", ")}])`;
}

/** The Rust `Value` expression for one upstream value (or `{ light, dark }` for `light-dark(...)`). */
export function typedValue(name, text, known) {
  const value = text.trim();
  const split = splitLightDark(value);
  if (split) {
    return {
      light: typedValue(name, split.light, known),
      dark: typedValue(name, split.dark, known),
    };
  }
  if (value === "none") return "Value::None";
  if (value === "solid") return "Value::BorderStyle(BorderStyle::Solid)";
  if (value === "dashed") return "Value::BorderStyle(BorderStyle::Dashed)";

  const parsedColor = parseColorAst(value, known, null);
  if (parsedColor?.kind === "rgba") return `Value::Color(${rustRgba(parsedColor.rgba)})`;
  if (parsedColor?.kind === "token") return `Value::Alias(Token::${variantName(parsedColor.name)})`;

  if (new RegExp(`^${NUM}$`).test(value)) return `Value::Number(${rustFloat(value)})`;
  let out;
  if ((out = parseLengthConcrete(value))) return `Value::Length(${out})`;
  let m;
  if ((m = new RegExp(`^(${NUM})ms$`).exec(value))) return `Value::Millis(${rustFloat(m[1])})`;
  if ((m = new RegExp(`^(${NUM})s$`).exec(value))) return `Value::Millis(${rustFloat(String(Number(m[1]) * 1000))})`;
  if (value === "linear") return "Value::Easing(Easing::Linear)";
  if ((m = new RegExp(String.raw`^cubic-bezier\(\s*(${NUM})\s*,\s*(${NUM})\s*,\s*(${NUM})\s*,\s*(${NUM})\s*\)$`).exec(value))) {
    return `Value::Easing(Easing::CubicBezier([${m.slice(1, 5).map(rustFloat).join(", ")}]))`;
  }
  if ((m = /^(var\([^)]+\))\s+(var\([^)]+\))\s*\/\s*(var\([^)]+\))\s+(var\([^)]+\))$/.exec(value))) {
    const [weight, size, lineHeight, family] = m.slice(1, 5).map(v => reference(v, known));
    return `Value::Font(Font { weight: ${weight}, size: ${size}, line_height: ${lineHeight}, family: ${family} })`;
  }
  const grad = parseGradientAst(value, known, null);
  if (grad) {
    if (grad.start.kind !== "rgba" || grad.end.kind !== "rgba") {
      throw new Error(`${name}: gradient references non-concrete colour without theme cascade: ${value}`);
    }
    return `Value::Gradient(LinearGradient { angle_deg: ${rustFloat(grad.angleDeg)}, start: ${rustRgba(grad.start.rgba)}, end: ${rustRgba(grad.end.rgba)} })`;
  }
  const sh = parseShadowAst(value, known, null);
  if (sh?.concrete) return shadowsRust(sh.layers);
  if (/^family/.test(name.replace(/^--fc-font-/, "")) || /font-family/.test(name)) {
    const families = splitTopLevel(value, ",").map(s => s.replace(/^["']|["']$/g, ""));
    return `Value::FontFamily(&[${families.map(f => JSON.stringify(f)).join(", ")}])`;
  }
  throw new Error(`${name}: upstream value has a shape fc-tokens cannot type yet: ${value}\nAdd it to tools/typed-tokens.mjs and fc-tokens' Value.`);
}

/** Parse a CSS custom property value from `themes.css` into a cascade expression AST. */
export function parseThemeExpr(name, text, knownTokens, knownThemeTokens) {
  const value = text.trim();
  const varMatch = /^var\((--fc-[a-z0-9-]+)\)$/.exec(value);
  if (varMatch) {
    const target = varMatch[1];
    if (knownTokens.has(target)) return { kind: "alias", isTheme: false, target };
    if (knownThemeTokens.has(target)) return { kind: "alias", isTheme: true, target };
    throw new Error(`${name}: theme token refers to an unknown token: ${value}`);
  }
  const grad = parseGradientAst(value, knownTokens, knownThemeTokens);
  if (grad) return grad;
  const sh = parseShadowAst(value, knownTokens, knownThemeTokens);
  if (sh) {
    if (sh.concrete) return { kind: "value", rust: shadowsRust(sh.layers) };
    return sh;
  }
  return { kind: "value", rust: typedValue(name, value, knownTokens) };
}

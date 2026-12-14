// Turns upstream's token values into typed Rust data for fc-tokens' `Value`.
//
// Every value upstream ships must match one of these shapes. Anything else fails the
// sync, so new CSS syntax upstream is noticed here instead of reaching a renderer that
// cannot read CSS as an unparsed string.

const variant = name => name.replace(/^--fc-/, "").split("-").map(s => s[0].toUpperCase() + s.slice(1)).join("");
const float = text => {
  const n = Number(text);
  if (!Number.isFinite(n) || text.trim() === "") throw new Error(`not a number: ${text}`);
  const s = String(n);
  return /[.e]/.test(s) ? s : `${s}.0`;
};
const NUM = String.raw`-?(?:\d+\.?\d*|\.\d+)`;

function hex(text) {
  const m = /^#([0-9a-f]{3,8})$/i.exec(text);
  if (!m || ![3, 4, 6, 8].includes(m[1].length)) return null;
  let h = m[1];
  if (h.length <= 4) h = [...h].map(c => c + c).join("");
  const byte = i => parseInt(h.slice(i, i + 2), 16);
  const a = h.length === 8 ? float(String(byte(6) / 255)) : "1.0";
  return `Rgba { r: ${byte(0)}, g: ${byte(2)}, b: ${byte(4)}, a: ${a} }`;
}

function rgb(text) {
  const m = new RegExp(String.raw`^rgb\(\s*(\d+)\s+(\d+)\s+(\d+)\s*(?:/\s*(${NUM})\s*)?\)$`).exec(text);
  if (!m) return null;
  for (const c of m.slice(1, 4)) if (Number(c) > 255) throw new Error(`colour channel out of range: ${text}`);
  return `Rgba { r: ${m[1]}, g: ${m[2]}, b: ${m[3]}, a: ${float(m[4] ?? "1")} }`;
}

const color = text => hex(text) ?? rgb(text);

function length(text) {
  const m = new RegExp(`^(${NUM})(rem|px|em|ch)$`).exec(text);
  if (m) return `Length::${{ rem: "Rem", px: "Px", em: "Em", ch: "Ch" }[m[2]]}(${float(m[1])})`;
  if (/^-?0$/.test(text)) return "Length::Px(0.0)";
  return null;
}

function reference(text, known) {
  const m = /^var\((--fc-[a-z0-9-]+)\)$/.exec(text);
  if (!m) return null;
  if (!known.has(m[1])) throw new Error(`token refers to an unknown token: ${text}`);
  return `Token::${variant(m[1])}`;
}

function shadows(text) {
  const layers = text.split(/,(?![^(]*\))/).map(s => s.trim());
  const parsed = layers.map(layer => {
    const m = /^(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(rgb\([^)]*\)|#[0-9a-f]+)$/i.exec(layer);
    if (!m) return null;
    const [x, y, blur, spread] = m.slice(1, 5).map(length);
    const c = color(m[5]);
    if (![x, y, blur, spread, c].every(Boolean)) return null;
    return `Shadow { x: ${x}, y: ${y}, blur: ${blur}, spread: ${spread}, color: ${c} }`;
  });
  return parsed.every(Boolean) ? `Value::Shadows(&[${parsed.join(", ")}])` : null;
}

/** The Rust `Value` expression for one upstream value. */
export function typedValue(name, text, known) {
  const value = text.trim();
  let out;
  if ((out = color(value))) return `Value::Color(${out})`;
  if ((out = reference(value, known))) return `Value::Alias(${out})`;
  if (new RegExp(`^${NUM}$`).test(value)) return `Value::Number(${float(value)})`;
  if ((out = length(value))) return `Value::Length(${out})`;
  let m;
  if ((m = new RegExp(`^(${NUM})ms$`).exec(value))) return `Value::Millis(${float(m[1])})`;
  if ((m = new RegExp(`^(${NUM})s$`).exec(value))) return `Value::Millis(${float(String(Number(m[1]) * 1000))})`;
  if (value === "linear") return "Value::Easing(Easing::Linear)";
  if ((m = new RegExp(String.raw`^cubic-bezier\(\s*(${NUM})\s*,\s*(${NUM})\s*,\s*(${NUM})\s*,\s*(${NUM})\s*\)$`).exec(value))) {
    return `Value::Easing(Easing::CubicBezier([${m.slice(1, 5).map(float).join(", ")}]))`;
  }
  if ((m = /^(var\([^)]+\))\s+(var\([^)]+\))\s*\/\s*(var\([^)]+\))\s+(var\([^)]+\))$/.exec(value))) {
    const [weight, size, lineHeight, family] = m.slice(1, 5).map(v => reference(v, known));
    return `Value::Font(Font { weight: ${weight}, size: ${size}, line_height: ${lineHeight}, family: ${family} })`;
  }
  if ((out = shadows(value))) return out;
  if (/^family/.test(name.replace(/^--fc-font-/, "")) || /font-family/.test(name)) {
    const families = value.split(",").map(s => s.trim().replace(/^["']|["']$/g, ""));
    return `Value::FontFamily(&[${families.map(f => JSON.stringify(f)).join(", ")}])`;
  }
  throw new Error(`${name}: upstream value has a shape fc-tokens cannot type yet: ${value}\nAdd it to tools/typed-tokens.mjs and fc-tokens' Value.`);
}

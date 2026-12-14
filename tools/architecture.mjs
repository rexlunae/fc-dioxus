import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { root, files, verifySnapshot } from "./sync-upstream.mjs";

verifySnapshot();
/** Each rsx element `pattern` opens, through its matching closing brace. */
function* rsxElements(source, pattern) {
  for (const match of source.matchAll(pattern)) {
    let depth = 0;
    let end = match.index + match[0].length - 1;
    for (; end < source.length; end++) {
      if (source[end] === "{") depth++;
      else if (source[end] === "}" && --depth === 0) break;
    }
    yield source.slice(match.index, end + 1);
  }
}

const sources = ["crates", "demo", "xtask"].flatMap(p => files(join(root, p))).filter(p => p.endsWith(".rs"));
for (const path of sources) {
  const source = readFileSync(path, "utf8");
  const name = relative(root, path);
  if (name.endsWith("/lib.rs") || name.endsWith("/main.rs")) assert.ok(source.includes("#![forbid(unsafe_code)]"), `${name}: unsafe must be forbidden`);
  if (!name.includes("/tests/")) {
    assert.doesNotMatch(source, /\b(?:panic|unreachable|todo|dbg)!\s*\(|\.(?:unwrap|expect)\s*\(/, `${name}: panicking consumer path`);
  }
  if (name.includes("/components/")) {
    assert.doesNotMatch(source, /\b(?:web_sys|document::eval)\b|"data-fc-/, `${name}: bypassed typed platform/attribute helper`);
    const withoutBem = source.replace(/Bem::new\("fc-[^"]+"\)/g, "");
    assert.doesNotMatch(withoutBem, /"fc-[^"]*"/, `${name}: class prefix belongs in the BEM declaration`);
    assert.doesNotMatch(source, /\bstyle\s*:/, `${name}: no local inline CSS`);
    // Dioxus diffs a spread as a name-sorted merge and never sorts it; `Spread` sorts on
    // the way in. A raw Vec spread mis-diffs when its membership changes.
    assert.doesNotMatch(source, /\.\.\s*vec!|-> Vec<Attribute>|let mut \w+(?:: Vec<Attribute>)? = Vec::new\(\);\s*\n[^\n]*\.attribute\(/, `${name}: build spread attributes as Spread, not Vec`);
  }
  if (!name.includes("/tests/")) {
    // Dioxus writes a volatile `value:` on every render, a frame late on desktop, over
    // whatever was typed since. Text fields spread `HostText::value` instead; a checkbox
    // or radio button, whose value is what it submits, keeps `value:` beside `checked`.
    for (const element of rsxElements(source, /\b(?:input|textarea)\s*\{/g)) {
      if (/(?:\bvalue|"value")\s*:/.test(element) && !/\bchecked\b/.test(element)) {
        assert.fail(`${name}: a text field takes its value from HostText (..host.value(&text)), never value:\n${element.split("\n")[0]}`);
      }
    }
  }
}
for (const path of files(root).filter(p => !p.includes("/target/") && !p.includes("/node_modules/") && !p.includes("/.git/"))) {
  if (path.endsWith(".css")) assert.ok(path.startsWith(join(root, "crates/fc-dioxus/assets/")), `authored CSS is forbidden: ${path}`);
}
for (const directory of ["crates/fc-dioxus", "crates/fc-a11y", "crates/fc-spec", "crates/fc-tokens", "demo", "xtask"]) {
  assert.match(readFileSync(join(root, directory, "Cargo.toml"), "utf8"), /\[lints\]\s*workspace = true/, `${directory}: inherit workspace lints`);
}
{
  // future-css-gpui is its own workspace, so it states the workspace lints itself.
  const manifest = readFileSync(join(root, "crates/future-css-gpui/Cargo.toml"), "utf8");
  const workspace = readFileSync(join(root, "Cargo.toml"), "utf8");
  for (const table of ["lints.rust", "lints.clippy"]) {
    const body = text => new RegExp(String.raw`^\[${table.replace(".", "\\.")}\]\n([\s\S]*?)(?=\n\[|(?![\s\S]))`, "m").exec(text)?.[1].trim();
    assert.ok(body(manifest)?.includes("\n"), `crates/future-css-gpui: missing [${table}]`);
    assert.equal(body(manifest), body(workspace.replace(/\[workspace\.lints\./g, "[lints.")), `crates/future-css-gpui: [${table}] must match the workspace lints`);
  }
  // Colours, lengths and durations come from fc-tokens through the Theme, never literals:
  // the gpui form of "never author CSS here".
  for (const path of files(join(root, "crates/future-css-gpui/src/components"))) {
    const source = readFileSync(path, "utf8");
    assert.doesNotMatch(source, /\b(?:rgb|rgba|hsla|px|rems|rems_px)\s*\(|\b(?:red|green|blue|black|white|transparent_black)\s*\(\)|\.(?:p|m|w|h|gap|rounded|text)_\d/, `${relative(root, path)}: style values come from the Theme, not literals`);
  }
}
// fc-spec is what both renderers share, so it may not depend on either framework.
assert.doesNotMatch(readFileSync(join(root, "crates/fc-spec/Cargo.toml"), "utf8"), /\[dependencies\]/, "crates/fc-spec: no dependencies; it is shared by every renderer");
console.log("Architecture: no local CSS, no bypassed component contracts, no text field given value:, all crates inherit safety lints.");

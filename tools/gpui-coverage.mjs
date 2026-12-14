// Keeps future-css-gpui in step with upstream and fc-dioxus.
//
// Every upstream stylesheet fc-dioxus wraps has a line in
// crates/future-css-gpui/coverage.toml: either done, with the hash of the CSS the
// port was reviewed against, or pending with a reason. A new upstream stylesheet,
// a missing line, or a done port whose CSS has changed since its review fails.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { root } from "./sync-upstream.mjs";

const assets = join(root, "crates/fc-dioxus/assets");
const sheets = [
  ...readdirSync(join(assets, "components")).filter(f => f.endsWith(".css")).map(f => `components/${f}`),
  "layout.css", "type.css", "utilities.css",
].sort();
// Line endings are normalised so a CRLF checkout (core.autocrlf) hashes the same.
export const reviewHash = sheet => createHash("sha256").update(readFileSync(join(assets, sheet), "utf8").replace(/\r\n/g, "\n")).digest("hex").slice(0, 16);

const manifestPath = join(root, "crates/future-css-gpui/coverage.toml");
const entries = new Map();
for (const [n, line] of readFileSync(manifestPath, "utf8").split("\n").entries()) {
  if (!line.trim() || line.trim().startsWith("#")) continue;
  const m = /^"([^"]+)"\s*=\s*\{\s*status\s*=\s*"(done|pending)"\s*,\s*(reviewed|reason)\s*=\s*"([^"]+)"\s*\}\s*$/.exec(line);
  assert.ok(m, `coverage.toml:${n + 1}: expected "<sheet>" = { status = "done", reviewed = "<hash>" } or { status = "pending", reason = "<why>" }`);
  assert.ok(!entries.has(m[1]), `coverage.toml: ${m[1]} listed twice`);
  assert.ok((m[2] === "done") === (m[3] === "reviewed"), `coverage.toml: ${m[1]}: done takes reviewed, pending takes reason`);
  entries.set(m[1], { status: m[2], value: m[4] });
}

const problems = [];
for (const sheet of sheets) {
  const entry = entries.get(sheet);
  if (!entry) { problems.push(`${sheet}: no entry; add it as pending with a reason`); continue; }
  if (entry.status === "done") {
    const module = sheet.replace(/^components\//, "").replace(/\.css$/, "").replace(/-/g, "_");
    const path = join(root, "crates/future-css-gpui/src/components", `${module}.rs`);
    if (sheet.startsWith("components/") && !existsSync(path)) problems.push(`${sheet}: done, but ${module}.rs does not exist`);
    const now = reviewHash(sheet);
    if (entry.value !== now) problems.push(`${sheet}: upstream CSS changed since the gpui port was reviewed (${entry.value} -> ${now}); update the port, then the hash`);
  }
}
for (const sheet of entries.keys()) if (!sheets.includes(sheet)) problems.push(`${sheet}: listed but upstream no longer ships it`);
assert.ok(!problems.length, `gpui coverage:\n${problems.join("\n")}`);
const done = [...entries.values()].filter(e => e.status === "done").length;
console.log(`gpui coverage: ${done} of ${sheets.length} upstream stylesheets ported, the rest pending with a reason.`);

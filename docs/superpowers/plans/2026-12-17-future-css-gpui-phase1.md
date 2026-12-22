# `future-css-gpui` Phase 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver Phase 1 of `future-css-gpui` in `/home/tserica/fc-dioxus`: full upstream theme/palette/contrast/icon token generation in `fc-tokens`, conflict-free shared types in `fc-spec`, `future-css-gpui` core foundations (`Theme`, `style`, `keys`, `icons`, `a11y`), and the first 17 upstream stylesheets (`layout`, `type`, `utilities`, `divider` RTL upgrade, and 13 visual/static components) passing `cargo xtask gpui` and `cargo xtask check`.

**Architecture:** Extend `tools/sync-upstream.mjs` and `tools/typed-tokens.mjs` to parse `themes.css`, `theme-presets.ts`, and `icons.json` into `crates/fc-tokens`, move zero-dependency accessibility/lifecycle/text types into `crates/fc-spec` (re-exported by `fc-dioxus` for `0.1.x` compatibility), and build `future-css-gpui`'s core helpers and first 17 stylesheets strictly over `Theme` and `fc-highlight` with AccessKit tests.

**Tech Stack:** Rust `1.88` (root workspace) + Rust `1.100.1` (`crates/future-css-gpui`), `gpui = "=0.3.0"`, `accesskit = "0.24"`, `fc-tokens`, `fc-spec`, `fc-highlight`, Node.js (`tools/*.mjs`).

**Spec:** `/home/tserica/fc-dioxus/docs/superpowers/specs/2026-12-17-future-css-gpui-design.md`

## Global Constraints

- `crates/future-css-gpui` remains an excluded workspace with its own `Cargo.lock` and `rust-toolchain.toml` (`1.100.1`); root workspace keeps MSRV `1.88` without `gpui`.
- `#![forbid(unsafe_code)]`, `missing_docs = "deny"`, `unreachable_pub = "warn"`, clippy `pedantic` + `unwrap_used`/`expect_used`/`panic`/`indexing_slicing`/`todo`/`dbg_macro` denied in all crates (`tools/architecture.mjs` verifies exact match).
- Zero literal `rgb(...)`, `rgba(...)`, `hsla(...)`, `px(...)`, `rems(...)`, `rems_px(...)`, named colors, or `.p_N`/`.m_N`/`.w_N`/`.h_N`/`.gap_N`/`.rounded_N`/`.text_N` helpers under `crates/future-css-gpui/src/components/`.
- `crates/fc-spec/Cargo.toml` must have zero `[dependencies]`.
- `fc-dioxus` stays strictly `0.1.x` backward-compatible (`fc-dioxus` re-exports any moved types under their existing paths).
- Every upstream model crate is depended on with `default-features = false` (bindgen-free).
- `future-css-gpui` must pass clippy both with `--features testing` and with `--no-default-features`.
- Every `done` stylesheet in `crates/future-css-gpui/coverage.toml` must match the current LF-normalized SHA-256 prefix checked by `node tools/gpui-coverage.mjs` and have its corresponding `src/components/<name>.rs` (for `components/*.css`).

## Review Focus

1. **Theme cascade & `themes.css` grammar**: Every `(Design, Palette, Scheme, Contrast)` tuple must resolve non-transparent foreground/background colors from `themes.css` (`light-dark(...)`, `none`, `transparent`, multi-stop gradients approximated as 2-stop `LinearGradient`) — pinned in Task 1.
2. **Icon SVG rendering & RTL mirroring**: Mirrored icons (`ArrowRight`, `ChevronRight`) flip under `Direction::Rtl`, and `Icon` builds cleanly under both `--features testing` and `--no-default-features` — pinned in Task 3 and Task 5.
3. **`accesskit::Node` states omitted from `gpui 0.3.0`'s `debug_a11y_tree_json()`**: Disabled/busy `Button` and live-region `Alert` populate `accesskit::Node` (`disabled`, `busy`, `live`) and disabled `Button` rejects click/keyboard activation — pinned in Task 3, Task 6, and Task 7.
4. **RTL logical spacing**: `Divider::inset(DividerInset::Inset)` and logical-start helpers mirror left↔right when `Theme::direction()` is `Direction::Rtl` — pinned in Task 3 and Task 4.
5. **Non-ASCII, empty, and unknown-language code in `CodeBlock`**: `fc-highlight` spans over multi-byte UTF-8 or empty text never panic under `clippy::indexing_slicing = "deny"` — pinned in Task 8.

---

## File Structure

### Modified in Root Workspace
- `tools/typed-tokens.mjs` — add `light-dark(...)`, `none`, `transparent`, and 2-stop `LinearGradient` parsing for `themes.css`.
- `tools/sync-upstream.mjs` — generate `crates/fc-tokens/src/themes.rs` (`Design`, `Palette`, `Contrast`, `ThemeToken`, cascade overrides) and `crates/fc-tokens/src/icons.rs` (`IconName`, SVG path data), re-export icons in `crates/fc-dioxus/src/core/icons.rs`, and sync `# BEGIN generated upstream models` into `crates/future-css-gpui/Cargo.toml`.
- `crates/fc-tokens/src/{lib.rs,value.rs,generated.rs,themes.rs,icons.rs}` + `crates/fc-tokens/tests/tokens.rs` — expose `Design`, `Palette`, `Contrast`, `ThemeToken`, `LinearGradient`, `Value::None`, `IconName`, `ICON_VIEWBOX`, `ICON_STROKE_WIDTH`, and cascade resolution.
- `crates/fc-spec/src/{lib.rs,text.rs,state.rs}` + `crates/fc-spec/tests/shared.rs` — host `AccessibleName`, `EmptyName`, `Alt`, `ClipMode`, `Clipped`, `HeadingLevel`, `Lifecycle`, `MessageRole`.
- `crates/fc-dioxus/src/{theme.rs,core/icons.rs,core/text.rs,core/state.rs}` — re-export moved types from `fc-tokens` and `fc-spec` without breaking `0.1.x` API.

### Created / Modified in `crates/future-css-gpui`
- `crates/future-css-gpui/Cargo.toml` (+ `Cargo.lock`) — add `accesskit = "0.24"`, generated upstream models block (`fc-core`..`fc-highlight` with `default-features = false`), and `[[test]]` entries.
- `crates/future-css-gpui/src/lib.rs` — expose `Theme`, `ActiveTheme`, `Design`, `Palette`, `Contrast`, `Scheme`, `Direction`, `Orientation`, `Token`, `ThemeToken`, `IconName`, `AccessibleName`, `Alt`, `HeadingLevel`, `Lifecycle`, `MessageRole`, `components`, and `testing`.
- `crates/future-css-gpui/src/theme.rs` — full `(Design, Palette, Scheme, Contrast, Direction)` theme resolution (colors, theme colors, lengths, em lengths, numbers, weights, font families, box shadows, 2-stop gradients, durations) and live setter methods.
- `crates/future-css-gpui/src/core/{mod.rs,style.rs,keys.rs,icons.rs,a11y.rs}` — internal GPUI bridges (outside `src/components/`).
- `crates/future-css-gpui/src/components/{mod.rs,layout.rs,typography.rs,utilities.rs,divider.rs,icon.rs,spinner.rs,badge.rs,avatar.rs,button.rs,card.rs,alert.rs,empty_state.rs,loading.rs,metric.rs,description_list.rs,citation.rs,code.rs}` — the 17 Phase 1 modules.
- `crates/future-css-gpui/coverage.toml` — mark all 17 Phase 1 stylesheets `done` with verified CSS SHA-256 hashes.
- `crates/future-css-gpui/tests/{theme_and_core.rs,layout_and_type.rs,visual_primitives.rs,actions_and_cards.rs,feedback_and_metrics.rs,content_and_code.rs}` — AccessKit, RTL, interaction, and `accesskit::Node` tests.

---

### Task 1: Generate Themes, Palettes, Contrast, Icons, and Model Pins in `fc-tokens`

**Files:**
- Modify: `tools/typed-tokens.mjs`
- Modify: `tools/sync-upstream.mjs`
- Modify: `crates/fc-tokens/src/value.rs`
- Modify: `crates/fc-tokens/src/lib.rs`
- Create (generated): `crates/fc-tokens/src/themes.rs`
- Create (generated): `crates/fc-tokens/src/icons.rs`
- Modify: `crates/fc-dioxus/src/core/icons.rs`
- Modify: `crates/fc-dioxus/src/theme.rs`
- Modify: `crates/future-css-gpui/Cargo.toml`
- Test: `crates/fc-tokens/tests/tokens.rs`

**Interfaces:**
- Produces (in `fc_tokens`):
  - `pub struct LinearGradient { pub angle_deg: f32, pub start: Rgba, pub end: Rgba }`
  - `Value::None`, `Value::Gradient(LinearGradient)`
  - `pub enum Contrast { Standard, High }`
  - `pub enum Design` (`ALL`, `as_str`, `name`, `description`, `palette`) matching `fc_dioxus::theme::Design`
  - `pub enum Palette` (`ALL`, `as_str`, `name`) matching `fc_dioxus::theme::Palette`
  - `pub enum ThemeToken` (`ALL`, `name`, `resolve(self, design: Design, palette: Palette, scheme: Scheme, contrast: Contrast) -> Option<Value>`)
  - `Token::resolve_in(self, design: Design, palette: Palette, scheme: Scheme, contrast: Contrast) -> Value`
  - `pub use icons::{IconName, ICON_STROKE_WIDTH, ICON_VIEWBOX};`

- [ ] **Step 1: Add failing tests in `crates/fc-tokens/tests/tokens.rs`**

Add tests asserting:
- `Design::ALL.len() == 21` and `Design::Helix.palette() == Palette::Helix`.
- `Token::ColorAccentBg.resolve_in(Design::Helix, Palette::Helix, Scheme::Dark, Contrast::Standard)` differs from `Design::Future, Palette::Default`.
- Every `(design, palette, scheme, contrast)` combination across `Design::ALL`, `[Palette::Default, design.palette()]`, `[Scheme::Light, Scheme::Dark]`, and `[Contrast::Standard, Contrast::High]` resolves `Token::ColorBgCanvas`, `Token::ColorBgSurface`, `Token::ColorTextDefault`, and `Token::ColorAccentBg` to `Value::Color(c)` with `c.a > 0.0`.
- `ThemeToken::ALL` is non-empty and `ThemeToken::CardBg.resolve(Design::Helix, Palette::Helix, Scheme::Dark, Contrast::Standard)` returns `Some(Value::Color(_))`.
- `IconName::ALL` is non-empty, `IconName::Copy.path()` is non-empty, and `IconName::ArrowRight.mirrored()` is `true`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus && cargo test -p fc-tokens --test tokens`
Expected: FAIL with unresolved `Design`, `Palette`, `Contrast`, `ThemeToken`, `IconName`.

- [ ] **Step 3: Extend `crates/fc-tokens/src/value.rs`, `tools/typed-tokens.mjs`, and `tools/sync-upstream.mjs`**

- In `crates/fc-tokens/src/value.rs`: add `pub struct LinearGradient { pub angle_deg: f32, pub start: Rgba, pub end: Rgba }` and `Value::None`, `Value::Gradient(LinearGradient)`.
- In `tools/typed-tokens.mjs`: support `light-dark(a, b)` (returning `{ light, dark }` for theme blocks), `none` -> `Value::None`, `transparent` -> `Value::Color(Rgba { r: 0, g: 0, b: 0, a: 0.0 })`, and CSS gradients (`linear-gradient`, `repeating-linear-gradient`, `radial-gradient`, `conic-gradient`) collapsed to `Value::Gradient(LinearGradient { angle_deg, start, end })` using the first and last parsed color stops (or `Value::None` for `none`).
- In `tools/sync-upstream.mjs`:
  - Parse `crates/fc-dioxus/assets/themes.css` and `upstream/theme-presets.ts` to emit `crates/fc-tokens/src/themes.rs` with `Design`, `Palette`, `Contrast`, `ThemeToken`, and sparse override tables for `(Design, Scheme)`, `(Palette, Scheme)`, and `(Contrast, Scheme)` (handling `[data-fc-contrast="high"]` and `@media (prefers-contrast: more)` blocks), plus `Token::resolve_in(...)` following aliases through the same cascade (`Contrast` -> `Palette` -> `Design` -> base `tokens.json`).
  - Emit `crates/fc-tokens/src/icons.rs` from `generateIcons(...)`, and make `crates/fc-dioxus/src/core/icons.rs` re-export `pub use fc_tokens::{ICON_STROKE_WIDTH, ICON_VIEWBOX, IconName};`.
  - Add `# BEGIN generated upstream models` / `# END generated upstream models` sync to `crates/future-css-gpui/Cargo.toml` (with `default-features = false`).
- In `crates/fc-dioxus/src/theme.rs`: re-export `pub use fc_tokens::{Design, Palette};` and remove the duplicate definitions so `fc-dioxus`'s public `0.1.x` API is preserved identically.
- Run `cd /home/tserica/fc-dioxus && cargo xtask sync-upstream` to generate `themes.rs`, `icons.rs`, `Cargo.toml`, and `upstream/manifest.json`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/tserica/fc-dioxus && cargo xtask sync-upstream --check && cargo test -p fc-tokens -p fc-dioxus --locked`
Expected: PASS; `fc-tokens` theme/icon tests and `fc-dioxus` `tests/themes.rs` all green.

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus && git checkout -b feat/gpui-phase-1
git add tools/ crates/fc-tokens/ crates/fc-dioxus/ crates/future-css-gpui/Cargo.toml upstream/manifest.json
git commit -m "feat(fc-tokens): generate upstream design themes, palettes, contrast, and icons"
```

---

### Task 2: Move Conflict-Free Shared Types into `crates/fc-spec`

**Files:**
- Create: `crates/fc-spec/src/text.rs`
- Create: `crates/fc-spec/src/state.rs`
- Modify: `crates/fc-spec/src/lib.rs`
- Modify: `crates/fc-dioxus/src/core/text.rs`
- Modify: `crates/fc-dioxus/src/core/state.rs`
- Test: `crates/fc-spec/tests/shared.rs`

**Interfaces:**
- Produces (in `fc_spec`):
  - `AccessibleName` (`from_checked_literal`, `as_str`, `TryFrom<&str>`, `TryFrom<String>`, `Display`), `EmptyName`, `Alt` (`Text(AccessibleName)`, `Decorative`), `ClipMode` (`Full`, `Lines(u8)`, `Chars(usize)`), `Clipped` (`full`, `lines`, `chars`, `full_text`, `shown`, `mode`, `is_truncated`).
  - `HeadingLevel` (`H1`..`H6`, default `H3`), `Lifecycle` (`Pending`, `Queued`, `Streaming`, `Running`, `Complete`, `Aborted`, `Denied`, `Error`; `ALL`, `is_settled`, `as_str`), `MessageRole` (`User`, `Assistant`, `System`, `Tool`; `as_str`).

- [ ] **Step 1: Write failing test in `crates/fc-spec/tests/shared.rs`**

Assert `AccessibleName::try_from("  ").is_err()`, `AccessibleName::try_from(" Close ").unwrap().as_str() == "Close"`, `Alt::Decorative`, `Clipped::chars("9f2c1e04b7a3", 7).shown() == "9f2c1e0…"`, `HeadingLevel::default() == HeadingLevel::H3`, `Lifecycle::Complete.is_settled()`, `!Lifecycle::Streaming.is_settled()`, and `MessageRole::Assistant.as_str() == "assistant"`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus && cargo test -p fc-spec --test shared`
Expected: FAIL with missing types in `fc_spec`.

- [ ] **Step 3: Move types to `crates/fc-spec/src/{text,state}.rs` and re-export in `fc-dioxus`**

- Copy the zero-dependency types verbatim from `crates/fc-dioxus/src/core/{text,state}.rs` into `crates/fc-spec/src/{text,state}.rs` and re-export them from `crates/fc-spec/src/lib.rs`.
- Replace the definitions in `crates/fc-dioxus/src/core/text.rs` and `crates/fc-dioxus/src/core/state.rs` with `pub use fc_spec::{...};`, keeping `Availability` (and its Dioxus `EventHandler::guard`) in `fc-dioxus`.
- Verify `crates/fc-spec/Cargo.toml` still has zero `[dependencies]`.

- [ ] **Step 4: Run tests and architecture check**

Run: `cd /home/tserica/fc-dioxus && node tools/architecture.mjs && cargo test -p fc-spec -p fc-dioxus --locked`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus
git add crates/fc-spec/ crates/fc-dioxus/src/core/
git commit -m "feat(fc-spec): share accessible text, heading, lifecycle, and message role types"
```

---

### Task 3: Upgrade `future-css-gpui::Theme` and Add `core::{style, keys, icons, a11y}`

**Files:**
- Modify: `crates/future-css-gpui/Cargo.toml` (add `accesskit = "0.24"`, update `Cargo.lock`)
- Modify: `crates/future-css-gpui/src/theme.rs`
- Modify: `crates/future-css-gpui/src/lib.rs`
- Create: `crates/future-css-gpui/src/core/mod.rs`
- Create: `crates/future-css-gpui/src/core/style.rs`
- Create: `crates/future-css-gpui/src/core/keys.rs`
- Create: `crates/future-css-gpui/src/core/icons.rs`
- Create: `crates/future-css-gpui/src/core/a11y.rs`
- Test: `crates/future-css-gpui/tests/theme_and_core.rs`

**Interfaces:**
- Consumes: `fc_tokens::{Contrast, Design, IconName, LinearGradient, Palette, Scheme, ThemeToken, Token, Value}`, `fc_spec::{AccessibleName, Alt, Direction, HeadingLevel, Key, Lifecycle, MessageRole, Orientation}`, `accesskit = "0.24"`.
- Produces (in `future_css_gpui`):
  - `Theme`: `new(Scheme)`, `with_config(Design, Palette, Scheme, Contrast, Direction)`, `install(cx, Scheme)`, `install_with(cx, Theme)`, `set_design`/`set_palette`/`set_scheme`/`set_contrast`/`set_direction`, `design()`, `palette()`, `scheme()`, `contrast()`, `direction()`, `color(Token) -> Hsla`, `theme_color(ThemeToken) -> Option<Hsla>`, `length(Token) -> Option<AbsoluteLength>`, `em_length(Token, Token) -> Option<AbsoluteLength>`, `number(Token) -> Option<f32>`, `font_weight(Token) -> FontWeight`, `font_family(Token) -> Option<SharedString>`, `shadows(Token) -> Vec<BoxShadow>`, `gradient(ThemeToken) -> Option<Background>`, `duration(Token) -> Option<Duration>`.
  - `pub(crate) mod core::style`: `pad_start`/`pad_end`/`margin_start`/`margin_end`/`border_start`/`border_end` (RTL-mirroring helpers over `Theme::direction()`), `mix(Hsla, Hsla, f32) -> Hsla`, `scaled_length(Theme, Token, f32) -> Option<AbsoluteLength>`, `surface_bg(Theme, SurfaceKind) -> Hsla`.
  - `pub(crate) mod core::keys`: `pub fn from_keystroke(keystroke: &gpui::Keystroke) -> Option<fc_spec::Key>`.
  - `pub(crate) mod core::icons`: `pub fn icon_svg(name: IconName, size: AbsoluteLength, color: Hsla, direction: Direction) -> impl IntoElement`.
  - `pub(crate) mod core::a11y`: `pub struct NodeExtras { pub disabled: bool, pub invalid: bool, pub read_only: bool, pub busy: bool, pub live: Option<accesskit::Live>, pub modal: bool }`, `pub fn apply_node_extras(node: &mut accesskit::Node, extras: &NodeExtras)`, and `pub fn with_node_extras(...)` attaching `NodeExtras` to an interactive element's `accesskit::Node`.

- [ ] **Step 1: Write failing tests in `crates/future-css-gpui/tests/theme_and_core.rs`**

Assert:
- `Theme::with_config(Design::Helix, Palette::Helix, Scheme::Dark, Contrast::Standard, Direction::Rtl)` returns distinct `color(Token::ColorAccentBg)` vs `Theme::new(Scheme::Light)`, non-empty `shadows(Token::ShadowMd)` (or `ShadowRaised`), valid `font_weight(Token::FontWeightSemibold)`, and `Direction::Rtl`.
- `Theme::install_with` + `Theme::set_design` updates `cx.fc_theme()` reactively.
- `core::a11y::apply_node_extras` sets `node.is_disabled()`, `node.is_busy()`, `node.live() == Some(accesskit::Live::Assertive)`, `node.is_modal()`, `node.is_read_only()`, and `node.invalid() == Some(accesskit::Invalid::True)`.
- `core::keys::from_keystroke` maps `"up"`, `"down"`, `"left"`, `"right"`, `"home"`, `"end"`, `"pageup"`, `"pagedown"`, `"enter"`, `"escape"`, `"space"`, `"tab"` to the matching `fc_spec::Key` variants.
- `core::icons` renders `IconName::ArrowRight` in both `Direction::Ltr` and `Direction::Rtl` without panicking.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus/crates/future-css-gpui && cargo test --features testing --test theme_and_core`
Expected: FAIL with missing `Theme::with_config` and `core` modules.

- [ ] **Step 3: Implement `Theme` extensions and `core::{style, keys, icons, a11y}`**

- Add `accesskit = "0.24"` to `crates/future-css-gpui/Cargo.toml` and register `[[test]] name = "theme_and_core" required-features = ["testing"]`.
- Implement `Theme` methods over `fc_tokens::Token::resolve_in` and `ThemeToken::resolve`.
- Implement `core::icons` rendering `IconName` via GPUI path/SVG drawing (`gpui::canvas` + `gpui::PathBuilder` or embedded SVG via `gpui::svg` — keep compatible with `--no-default-features` where platform SVG loaders may be absent, using a safe SVG-path-to-`PathBuilder` parser with zero indexing/slicing panics or `gpui::svg` behind safe fallback!).
- Implement `core::a11y::apply_node_extras` and GPUI `a11y_synthetic_children` / parent-node attachment.
- Re-export shared types from `crates/future-css-gpui/src/lib.rs`.

- [ ] **Step 4: Run `cargo xtask gpui` and architecture check**

Run: `cd /home/tserica/fc-dioxus && node tools/architecture.mjs && cargo xtask gpui`
Expected: PASS (both `--features testing` and `--no-default-features` clippy clean, all tests pass).

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus
git add crates/future-css-gpui/
git commit -m "feat(future-css-gpui): extend Theme cascade and add core style, key, icon, and a11y helpers"
```

---

### Task 4: Layout (`layout.css`), Typography (`type.css`), Utilities (`utilities.css`), and RTL `Divider`

**Files:**
- Create: `crates/future-css-gpui/src/components/layout.rs`
- Create: `crates/future-css-gpui/src/components/typography.rs`
- Create: `crates/future-css-gpui/src/components/utilities.rs`
- Modify: `crates/future-css-gpui/src/components/divider.rs`
- Modify: `crates/future-css-gpui/src/components/mod.rs`
- Modify: `crates/future-css-gpui/coverage.toml` (mark `layout.css`, `type.css`, `utilities.css` `done` with reviewed hashes)
- Test: `crates/future-css-gpui/tests/layout_and_type.rs`

**Interfaces:**
- Consumes: `Theme`, `core::style`, `fc_spec::{Direction, HeadingLevel, Orientation}`.
- Produces:
  - `components::layout`: `Stack`, `StackGap`, `Cluster`, `ClusterJustify`, `ClusterAlign`, `Inline`, `GridAuto`, `SidebarLayout`, `Center`, `Cover`, `Frame`, `SurfaceBox`.
  - `components::typography`: `Text`, `TextRole` (`Display`, `Heading1`, `Heading2`, `Heading3`, `Title`, `Body`, `Caption`, `Overline`, `Code`), `TextTone` (`Default`, `Muted`, `Subtle`, `Accent`, `Success`, `Warning`, `Danger`), `Heading` (taking `ElementId`, `HeadingLevel`, text — sets `Role::Heading` + level), `Prose`.
  - `components::utilities`: `VisuallyHidden`, `Truncate`, `Surface` (`Canvas`, `Surface`, `Subtle`, `Raised`, `Inset`).

- [ ] **Step 1: Write failing tests in `crates/future-css-gpui/tests/layout_and_type.rs`**

Assert:
- `Heading::new("h1", HeadingLevel::H1, "Workspace")` exposes `Role::Heading` with name `"Workspace"` in `a11y_snapshot`.
- `Stack`, `Cluster`, `GridAuto`, `SidebarLayout`, `Text`, and `VisuallyHidden` render cleanly in both `Direction::Ltr` and `Direction::Rtl`.
- `Divider::new("rtl-inset").inset(DividerInset::Inset)` uses right-side margin under `Direction::Rtl` and left-side margin under `Direction::Ltr` (verified via layout bounds in `VisualTestContext`).

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus/crates/future-css-gpui && cargo test --features testing --test layout_and_type`
Expected: FAIL with missing `layout`, `typography`, `utilities` modules.

- [ ] **Step 3: Implement `layout.rs`, `typography.rs`, `utilities.rs`, and update `divider.rs`**

- Read `crates/fc-dioxus/assets/{layout.css,type.css,utilities.css}` and mirror every layout primitive, gap/alignment enum, type role, and utility helper using `Theme` tokens and `core::style` logical-edge helpers.
- Update `divider.rs` to use `core::style::margin_start` / `border_start` so RTL mirrors automatically.
- Update `coverage.toml` with the SHA-256 hashes from `node -e 'import("./tools/gpui-coverage.mjs").then(m => console.log(["layout.css","type.css","utilities.css"].map(s => [s, m.reviewHash(s)])))'`.

- [ ] **Step 4: Run `cargo xtask gpui` and architecture check**

Run: `cd /home/tserica/fc-dioxus && node tools/architecture.mjs && cargo xtask gpui`
Expected: PASS (`gpui coverage: 4 of 66 upstream stylesheets ported`).

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus
git add crates/future-css-gpui/
git commit -m "feat(future-css-gpui): port layout, typography, utilities, and RTL divider"
```

---

### Task 5: Visual Primitives — `Icon`, `Spinner`, `Badge`, `Avatar`

**Files:**
- Create: `crates/future-css-gpui/src/components/icon.rs`
- Create: `crates/future-css-gpui/src/components/spinner.rs`
- Create: `crates/future-css-gpui/src/components/badge.rs`
- Create: `crates/future-css-gpui/src/components/avatar.rs`
- Modify: `crates/future-css-gpui/src/components/mod.rs`
- Modify: `crates/future-css-gpui/coverage.toml`
- Test: `crates/future-css-gpui/tests/visual_primitives.rs`

**Interfaces:**
- Consumes: `Theme`, `IconName`, `AccessibleName`, `Alt`, `core::{icons, style, a11y}`.
- Produces:
  - `Icon::new(id, IconName)` + `.size(IconSize)` + `.decorative()` / `.label(AccessibleName)`
  - `Spinner::new(id, AccessibleName)` + `.size(SpinnerSize)` (exposes `Role::ProgressIndicator`)
  - `Badge::new(id, label)` + `.tone(BadgeTone)` + `.dot(bool)` + `.subtle(bool)`
  - `Avatar::new(id, Alt)` + `.initials(str)` + `.size(AvatarSize)` + `.status(AvatarStatus)` + `AvatarGroup`

- [ ] **Step 1: Write failing tests in `crates/future-css-gpui/tests/visual_primitives.rs`**

Assert via `a11y_snapshot`:
- `Spinner` exposes `Role::ProgressIndicator` with its required `AccessibleName`.
- Meaningful `Icon` with `.label(AccessibleName)` exposes `Role::Image` + label; decorative `Icon` does not announce an unlabeled image.
- `Avatar` with `Alt::Text(name)` exposes `Role::Image` + name; `Alt::Decorative` omits image announcement.
- `Badge` renders all `BadgeTone` variants with text accessible to `a11y_snapshot`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus/crates/future-css-gpui && cargo test --features testing --test visual_primitives`
Expected: FAIL.

- [ ] **Step 3: Implement `icon.rs`, `spinner.rs`, `badge.rs`, `avatar.rs` against upstream CSS**

Read `crates/fc-dioxus/assets/components/{icon,spinner,badge,avatar}.css` and `crates/fc-dioxus/src/components/{icon,spinner,badge,avatar}.rs`, implement matching GPUI `RenderOnce` components using only `Theme` and `core::*`, and update `coverage.toml` hashes.

- [ ] **Step 4: Run `cargo xtask gpui` and architecture check**

Run: `cd /home/tserica/fc-dioxus && node tools/architecture.mjs && cargo xtask gpui`
Expected: PASS (`gpui coverage: 8 of 66 upstream stylesheets ported`).

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus
git add crates/future-css-gpui/
git commit -m "feat(future-css-gpui): port icon, spinner, badge, and avatar"
```

---

### Task 6: Interactive Actions & Surfaces — `Button` and `Card`

**Files:**
- Create: `crates/future-css-gpui/src/components/button.rs`
- Create: `crates/future-css-gpui/src/components/card.rs`
- Modify: `crates/future-css-gpui/src/components/mod.rs`
- Modify: `crates/future-css-gpui/coverage.toml`
- Test: `crates/future-css-gpui/tests/actions_and_cards.rs`

**Interfaces:**
- Consumes: `Theme`, `ThemeToken`, `AccessibleName`, `IconName`, `core::{style, icons, a11y}`.
- Produces:
  - `Button::new(id, label)` + `.variant(ButtonVariant)` (`Primary`, `Secondary`, `Ghost`, `Danger`, `Outline`) + `.size(ButtonSize)` (`Sm`, `Md`, `Lg`) + `.disabled(bool)` + `.busy(bool)` + `.leading_icon(IconName)` + `.trailing_icon(IconName)` + `.on_click(...)`.
  - `IconButton::new(id, IconName, AccessibleName)` (enforces accessible name at type level).
  - `Card::new(id)` + `.surface(CardSurface)` (`Default`, `Elevated`, `Feature`, `Subtle`, `Interactive`) + `.header(...)` + `.body(...)` + `.footer(...)` + `.on_click(...)`.

- [ ] **Step 1: Write failing tests in `crates/future-css-gpui/tests/actions_and_cards.rs`**

Assert:
- `Button` and `IconButton` expose `Role::Button` with their accessible name in `a11y_snapshot`.
- Clicking an enabled `Button` invokes its `on_click` callback once; clicking a `.disabled(true)` or `.busy(true)` `Button` invokes `on_click` zero times.
- Disabled/busy `Button` sets `NodeExtras { disabled: true, busy: ... }` verified via `core::a11y`.
- `Card` renders header/body/footer slots across all `CardSurface` variants (using `ThemeToken::CardBg` / `CardShadow` / `CardBorder`).

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus/crates/future-css-gpui && cargo test --features testing --test actions_and_cards`
Expected: FAIL.

- [ ] **Step 3: Implement `button.rs` and `card.rs` against upstream CSS**

Read `crates/fc-dioxus/assets/components/{button,card}.css` and `crates/fc-dioxus/src/components/{button,card}.rs`; implement matching GPUI components (including hover/active/focus-visible token states and `ThemeToken::BtnPrimary*`/`Card*` tokens); update `coverage.toml`.

- [ ] **Step 4: Run `cargo xtask gpui` and architecture check**

Run: `cd /home/tserica/fc-dioxus && node tools/architecture.mjs && cargo xtask gpui`
Expected: PASS (`gpui coverage: 10 of 66 upstream stylesheets ported`).

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus
git add crates/future-css-gpui/
git commit -m "feat(future-css-gpui): port button and card components"
```

---

### Task 7: Feedback, States & Metrics — `Alert`, `EmptyState`, `Loading`, `Metric`

**Files:**
- Create: `crates/future-css-gpui/src/components/alert.rs`
- Create: `crates/future-css-gpui/src/components/empty_state.rs`
- Create: `crates/future-css-gpui/src/components/loading.rs`
- Create: `crates/future-css-gpui/src/components/metric.rs`
- Modify: `crates/future-css-gpui/src/components/mod.rs`
- Modify: `crates/future-css-gpui/coverage.toml`
- Test: `crates/future-css-gpui/tests/feedback_and_metrics.rs`

**Interfaces:**
- Produces:
  - `Alert::new(id, title)` + `.tone(AlertTone)` (`Info`, `Success`, `Warning`, `Danger`) + `.body(...)` + `.on_dismiss(...)` (exposes `Role::Alert` for `Danger`/`Warning`, `Role::Status` for `Info`/`Success`, with matching `accesskit::Live` via `core::a11y`).
  - `EmptyState::new(id, heading)` + `.description(...)` + `.icon(IconName)` + `.action(...)`.
  - `Loading::new(id, AccessibleName)`, `Skeleton::new(id)` + `.shape(SkeletonShape)`, `Progress::new(id, AccessibleName)` + `.value(Option<f32>)` (exposes `Role::ProgressIndicator` + `aria_value_now`/`aria_value_min`/`aria_value_max` when determinate).
  - `Metric::new(id, label, value)` + `.delta(text, MetricTrend)` + `.meta(...)` + `.action(...)`.

- [ ] **Step 1: Write failing tests in `crates/future-css-gpui/tests/feedback_and_metrics.rs`**

Assert via `a11y_snapshot` and interaction:
- `Alert` exposes `Role::Alert` (danger) vs `Role::Status` (info), sets `accesskit::Live::Assertive`/`Polite`, and its dismiss button fires `on_dismiss`.
- `Progress` exposes `Role::ProgressIndicator` with `value_now` for determinate progress and no `value_now` when indeterminate.
- `EmptyState` and `Metric` render titles, descriptions/values, and actions cleanly.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus/crates/future-css-gpui && cargo test --features testing --test feedback_and_metrics`
Expected: FAIL.

- [ ] **Step 3: Implement `alert.rs`, `empty_state.rs`, `loading.rs`, `metric.rs`**

Read `crates/fc-dioxus/assets/components/{alert,empty-state,loading,metric}.css` and `crates/fc-dioxus/src/components/{alert,empty_state,loading,metric}.rs`, implement using `Theme` + `core::*`, and update `coverage.toml`.

- [ ] **Step 4: Run `cargo xtask gpui` and architecture check**

Run: `cd /home/tserica/fc-dioxus && node tools/architecture.mjs && cargo xtask gpui`
Expected: PASS (`gpui coverage: 14 of 66 upstream stylesheets ported`).

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus
git add crates/future-css-gpui/
git commit -m "feat(future-css-gpui): port alert, empty-state, loading, and metric"
```

---

### Task 8: Content & Code — `DescriptionList`, `Citation`, `Code` (with `fc-highlight`)

**Files:**
- Create: `crates/future-css-gpui/src/components/description_list.rs`
- Create: `crates/future-css-gpui/src/components/citation.rs`
- Create: `crates/future-css-gpui/src/components/code.rs`
- Modify: `crates/future-css-gpui/src/components/mod.rs`
- Modify: `crates/future-css-gpui/coverage.toml`
- Test: `crates/future-css-gpui/tests/content_and_code.rs`

**Interfaces:**
- Consumes: `fc_highlight` (upstream syntax highlighter, `default-features = false`), `Theme`, `core::{style, icons, a11y}`.
- Produces:
  - `DescriptionList::new(id)` + `.layout(DescriptionLayout)` + `.item(DescriptionItem::new(term, detail))`.
  - `Citation::new(id, index, label)` + `.source(...)` + `.on_click(...)` + `CitationList`.
  - `Code::new(id, text)` (inline code) and `CodeBlock::new(id, code)` + `.language(Option<str>)` + `.show_line_numbers(bool)` + `.copyable(bool)` (copies via `cx.write_to_clipboard(...)` on click, highlights spans using `fc_highlight` mapped to `Theme` syntax tokens).

- [ ] **Step 1: Write failing tests in `crates/future-css-gpui/tests/content_and_code.rs`**

Assert:
- `DescriptionList` exposes terms and details in `a11y_snapshot`.
- `Citation` exposes its index/label and triggers `on_click`.
- `CodeBlock` renders highlighted Rust code, empty string `""`, unknown language `"nonexistent-lang"`, and multi-byte UTF-8 (`"let s = \"日本語 🚀\";"`) without panicking, and its copy button writes the exact code text to the test clipboard.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/tserica/fc-dioxus/crates/future-css-gpui && cargo test --features testing --test content_and_code`
Expected: FAIL.

- [ ] **Step 3: Implement `description_list.rs`, `citation.rs`, and `code.rs`**

Read `crates/fc-dioxus/assets/components/{description-list,citation,code}.css` and `crates/fc-dioxus/src/components/{description_list,citation,code}.rs`; implement `CodeBlock` using `fc_highlight` with safe `.get(start..end)` slicing (zero indexing/slicing panics) and `StyledText` highlight runs colored via `Theme`; update `coverage.toml`.

- [ ] **Step 4: Run `cargo xtask gpui` and architecture check**

Run: `cd /home/tserica/fc-dioxus && node tools/architecture.mjs && cargo xtask gpui`
Expected: PASS (`gpui coverage: 17 of 66 upstream stylesheets ported`).

- [ ] **Step 5: Commit**

```bash
cd /home/tserica/fc-dioxus
git add crates/future-css-gpui/
git commit -m "feat(future-css-gpui): port description-list, citation, and fc-highlight code block"
```

---

### Task 9: Phase 1 Full Verification Gate & PR Preparation

**Files:**
- Verify only (no new features): `crates/future-css-gpui/coverage.toml`, root workspace, GPUI workspace.

- [ ] **Step 1: Run full `cargo xtask gpui` and root `cargo xtask check` checks**

Run:
```bash
cd /home/tserica/fc-dioxus
cargo xtask sync-upstream --check
node tools/architecture.mjs
cargo xtask models
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p fc-dioxus --features testing --locked
cargo build --workspace --target wasm32-unknown-unknown --locked
cargo xtask gpui
```
Expected: ALL pass with zero warnings; `gpui coverage: 17 of 66 upstream stylesheets ported, the rest pending with a reason.`

- [ ] **Step 2: Push `feat/gpui-phase-1` and open PR #1 in `rexlunae/fc-dioxus`**

Push the branch and create a focused Phase 1 PR on GitHub, then move directly to writing and executing Phase 2's plan (`TextInputState` + 12 form controls).

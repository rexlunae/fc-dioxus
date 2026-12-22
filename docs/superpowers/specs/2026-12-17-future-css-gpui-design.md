# Design: Completing and Publishing `future-css-gpui`

Date: 2026-12-17
Repository: `rexlunae/fc-dioxus` (`crates/future-css-gpui`, `crates/fc-tokens`, `crates/fc-spec`)
Follow-on project: Project 2 — migrating `agent-206`'s desktop client from `dioxus/desktop` to `future-css-gpui` (separate design doc after Project 1 lands).

## 1. Intent and Why

`fc-dioxus` currently renders desktop applications (such as Agent 206) inside an OS WebView via `dioxus/desktop`, which looks and feels like a webapp. The repository already added Phase 0 foundations for a native GPU renderer (`crates/future-css-gpui`, built on `gpui 0.3.0`) alongside `fc-tokens` and `fc-spec`, with only `Divider` implemented (`1` of `66` stylesheets in `coverage.toml`).

Project 1 completes `future-css-gpui` to full upstream `future-css` parity (`66/66` stylesheets in `coverage.toml`), establishes full theme/preset/token support, adds interactive GPUI text editing and overlay primitives, verifies AccessKit accessibility parity against `fc-dioxus`, and prepares `fc-tokens`, `fc-spec`, `fc-a11y`, `fc-dioxus`, and `future-css-gpui` for crates.io publication.

## 2. Goals, Non-Goals, and Anti-Goals

### Goals
- **Complete `coverage.toml` parity (66/66 `done`)**: Port all 63 `components/*.css` stylesheets plus `layout.css`, `type.css`, and `utilities.css` into `crates/future-css-gpui`, each reviewed against its upstream CSS hash.
- **Full `future-css` theming in GPUI**: Resolve all 21 upstream design themes (`Future`, `Clarity`, `Helix`, `Forest`, `Editorial`, `Graphite`, `Ocean`, `Ember`, `Blueprint`, `Bloom`, `Aurora`, `Candy`, `Solar`, `Nocturne`, `Arcade`, `Parchment`, `Bubble`, `Garnet`, `Origami`, `Sundown`, `Pride`), color palettes, Light/Dark schemes, and high-contrast overrides purely from generated upstream data in `fc-tokens`.
- **Single source of truth for logic and behavior**: Reuse all 9 upstream pure-Rust model crates (`fc-core`, `fc-model`, `fc-rich-text`, `fc-select`, `fc-context-menu`, `fc-grid`, `fc-diff`, `fc-git`, `fc-highlight`, all with `default-features = false`) and `fc-spec` (zero-dependency shared behavior & types) rather than duplicating logic.
- **Native GPUI ergonomics with AccessKit parity**: Every component accepts an `ElementId`, exposes matching AccessKit roles/names/states, enforces required accessible names (`AccessibleName`, `Alt`) at the type level, and never hardcodes literal colors, lengths, or Tailwind-style spacing helpers inside `src/components/`.
- **Publishable crate set**: Every PR passes `cargo xtask gpui` and `cargo xtask check`; the final phase adds an interactive GPUI showcase (`examples/showcase.rs`), passes `cargo publish --dry-run`, and publishes the crates in dependency order.

### Non-Goals
- Turning `future-css-gpui` into a Dioxus RSX renderer (GPUI has its own `Render`/`RenderOnce`/`Entity` component model; `fc-dioxus` stays for web/SSR/TUI).
- Migrating `agent-206` in this project (that is Project 2, using the published `future-css-gpui`).
- Modifying upstream `future-css` CSS or inventing new non-upstream components/classes unless an upstream bug or missing model function genuinely blocks parity.
- Embedding a full browser engine inside `Webview` or a full PTY emulator inside `Terminal` (see Section 5.5 for their GPUI contracts).
- Reproducing CSS `radial-gradient`, `conic-gradient`, `repeating-linear-gradient`, multi-stop rainbow ribbons, or `text-shadow` via custom canvas shaders (see Section 5.1).

### Anti-Goals
- Breaking root workspace MSRV (`1.88`) or leaking `gpui` into the root `Cargo.lock` (`crates/future-css-gpui` stays an excluded workspace pinned to Rust `1.100.1`).
- Breaking SemVer compatibility on `fc-dioxus 0.1.x` (`fc-dioxus` ships as `0.1.6`, not a breaking `0.2.0`).
- Weakening `tools/architecture.mjs`, `tools/gpui-coverage.mjs`, `#![forbid(unsafe_code)]`, `missing_docs = "deny"`, or pedantic/no-panic clippy lints.
- Introducing a third-party GPUI widget library whose styling/accessibility semantics fight `future-css` tokens and AccessKit parity.
- Shipping stub or placeholder components that mark `coverage.toml` `done` without real styling, keyboard interaction, and accessibility tests.

## 3. Constraints

1. **Workspace isolation & toolchain**: `crates/future-css-gpui` keeps its own `[workspace]`, `Cargo.lock`, and `rust-toolchain.toml` (`1.100.1`), excluded from the root workspace (`1.88` MSRV). All commands run via `cargo xtask gpui` or inside `crates/future-css-gpui` without `RUSTUP_TOOLCHAIN` leakage. `gpui` stays pinned at `=0.3.0`.
2. **Safety & lint parity**: `#![forbid(unsafe_code)]`, `missing_docs = "deny"`, `unreachable_pub = "warn"`, clippy `pedantic` + `unwrap_used`/`expect_used`/`panic`/`indexing_slicing`/`todo`/`dbg_macro` denied. `tools/architecture.mjs` enforces that `crates/future-css-gpui/Cargo.toml` lint tables match the root workspace verbatim.
3. **Tokens-only styling**: `tools/architecture.mjs` rejects literal `rgb(...)`, `rgba(...)`, `hsla(...)`, `px(...)`, `rems(...)`, `rems_px(...)`, `red()`..`transparent_black()`, and `.p_N`/`.m_N`/`.w_N`/`.h_N`/`.gap_N`/`.rounded_N`/`.text_N` helpers anywhere under `crates/future-css-gpui/src/components/`. Every style value flows from `fc-tokens` through `Theme` and typed helpers under `src/core/style.rs`.
4. **Upstream model crates stay bindgen-free**: Every upstream model crate is depended on with `default-features = false` (matching the generated `# BEGIN generated upstream models` block in `crates/fc-dioxus/Cargo.toml`), synced via `cargo xtask sync-upstream`.
5. **No dependencies in `fc-spec`**: `tools/architecture.mjs` forbids `[dependencies]` in `crates/fc-spec/Cargo.toml`.
6. **Coverage & drift guard**: `tools/gpui-coverage.mjs` requires every stylesheet in `crates/fc-dioxus/assets/components/*.css` plus `layout.css`, `type.css`, `utilities.css` to appear in `coverage.toml`; every `done` entry for `components/<name>.css` must have `src/components/<name>.rs` (hyphens -> underscores) and match the current LF-normalized SHA-256 prefix of the CSS file.
7. **Feature matrix**: `future-css-gpui` must pass clippy both with `--features testing` (default `platform` + `testing`) and with `--no-default-features` (no platform backends, no `serde_json`).

## 4. Approaches Considered

1. **Approach A (Chosen) — Pure GPUI primitives + `fc-tokens`/`fc-spec` + upstream `future-css` model crates, delivered in 6 phased PRs**:
   - Build directly on `gpui 0.3.0`, extend `fc-tokens` and `Theme` to cover all generated upstream tokens/themes/palettes/contrast/icons, share conflict-free renderer-neutral vocabulary/behavior in `fc-spec`, reuse all 9 upstream model crates, and build safe GPUI `TextInputState` and `FcRoot` overlay/focus layers in-crate.
   - *Why chosen*: Full control over tokens-only styling, `#![forbid(unsafe_code)]`, AccessKit parity, and zero version/semantics friction with upstream `future-css`. Aligns with completing and publishing `future-css-gpui` cleanly before Project 2.
2. **Approach B (Rejected) — Wrap an external GPUI widget crate (e.g. `gpui-component`)**:
   - Reuses external GPUI inputs/tables/overlays internally and skins them.
   - *Why rejected*: External GPUI widget crates pin divergent GPUI commits, use `unsafe` or relaxed lints, duplicate selection/grid/rich-text logic that must live in upstream `future-css` model crates, and diverge on AccessKit roles and token semantics.
3. **Approach C (Rejected) — Partial 0.1.0 subset (only the ~40 components Agent 206 uses)**:
   - Same architecture as Approach A, leaving unused components (`carousel`, `datepicker`, `webview`, `masthead`, etc.) `pending` until after Project 2.
   - *Why rejected*: User selected completing and publishing full `future-css-gpui` first (Option 2, then Option 1).

## 5. Architecture

### 5.1 Token, Theme, and Icon Generation (`fc-tokens` + `tools/sync-upstream.mjs`)

Currently `fc-tokens` generates only base Light/Dark values from `upstream/tokens.json`. To render all `future-css` themes faithfully without authored values:

- **Extend `tools/sync-upstream.mjs` and `tools/typed-tokens.mjs`**:
  - Parse `crates/fc-dioxus/assets/themes.css` and `upstream/theme-presets.ts` during `cargo xtask sync-upstream` to generate in `fc-tokens`:
    - `Design` enum (all 21 upstream design themes, with `as_str()`, `name()`, `description()`, `default_palette()`, `Design::ALL` — matching `fc-dioxus::theme::Design` naming so `fc-dioxus` can re-export it without breaking `0.1.x`).
    - `Palette` enum (all upstream color palettes, with `as_str()`, `name()`, `Palette::ALL` — matching `fc-dioxus::theme::Palette`).
    - `Contrast` enum (`Standard`, `High`) — kept distinct from `fc-dioxus::components::theme_picker::Contrast` which carries `System` (no breaking change to `fc-dioxus`).
    - **Theme-only tokens *(builder call)***: Model the 31 custom properties defined in `themes.css` but absent from `tokens.json` (`--fc-btn-primary-*`, `--fc-card-*`, `--fc-masthead-*`, `--fc-composer-bg`, `--fc-nav-selected-*`, `--fc-elevation-*`, `--fc-border-width-control/surface`, etc.) in a dedicated `ThemeToken` enum (resolving to `Option<Value>` with fallback to base `Token` via CSS cascade) rather than bloating `Token::ALL`, so existing `fc-tokens/tests/tokens.rs` invariants remain exact and non-breaking.
    - Generated sparse override tables for `(Design, Scheme)`, `(Palette, Scheme)`, and `(Contrast, Scheme)` applied in CSS cascade order: base `tokens.json` -> `Design` -> `Palette` -> `Contrast`.
    - Support `light-dark(a, b)`, `none`, `transparent`, and `var(--fc-...)` in `tools/typed-tokens.mjs`.
  - **Decorative CSS theme backgrounds *(user decision 2A)***: For the 11 themes whose `themes.css` defines `radial-gradient`, `conic-gradient`, `repeating-linear-gradient`, multi-stop gradients (e.g., Pride's 6-band rainbow), or `text-shadow`, represent each theme's canvas/feature background in `fc-tokens` as solid surface colors or a 2-stop `LinearGradient { angle_deg, start: Rgba, end: Rgba }` derived from the theme's own upstream colors (no custom procedural canvas shader, no `text-shadow`).
  - **Icons**: Parse `upstream/icons.json` during `cargo xtask sync-upstream` to generate `fc_tokens::IconName` and static SVG path data (`d`, `view_box`, `stroke_width`, `mirror`), shared by both renderers.
  - **Upstream model sync**: Sync `# BEGIN generated upstream models` into `crates/future-css-gpui/Cargo.toml` alongside `crates/fc-dioxus/Cargo.toml` so both crates stay pinned to the exact same `future-css` revision (`default-features = false`).
- **Extend `future-css-gpui::Theme`** (`crates/future-css-gpui/src/theme.rs`):
  - Hold `{ design: Design, palette: Palette, scheme: Scheme, contrast: Contrast, direction: Direction }`.
  - Typed accessors: `color(Token) -> Hsla`, `theme_color(ThemeToken) -> Option<Hsla>`, `length(Token) -> Option<AbsoluteLength>`, `em_length(Token, font_size: Token) -> Option<AbsoluteLength>`, `number(Token) -> Option<f32>`, `font_weight(Token) -> FontWeight`, `font_family(Token) -> Option<SharedString>`, `shadows(Token) -> Vec<BoxShadow>`, `gradient(ThemeToken) -> Option<gpui::Background>`, `duration(Token) -> Option<Duration>`.
  - Reactive global updates: `Theme::install_with(cx, theme)`, `Theme::set_design`, `set_palette`, `set_scheme`, `set_contrast`, `set_direction`.
  - Keep `Theme::new(Scheme)` and `Theme::install(cx, Scheme)` backward-compatible.

### 5.2 Shared Types, SemVer Compatibility, and Behavior (`crates/fc-spec`)

- **SemVer boundary *(builder call)***: Keep `fc-dioxus` strictly `0.1.x` backward-compatible (`0.1.6`). Only move conflict-free types into zero-dep `fc-spec` (`AccessibleName`, `Alt`, `HeadingLevel`, `Lifecycle`, `MessageRole`, plus existing `Direction`, `Orientation`, `Key`, `context`, `date`, `roving`, `sort`, `splitter`, `url`) and re-export them from `fc-dioxus`. Keep Dioxus-coupled types (`Availability` with its `EventHandler` guard, `theme_picker::{Scheme, Contrast}` with `System`, and per-component CSS modifier enums) intact in `fc-dioxus`.
- **Additional pure-Rust behavior in `fc-spec`**: Add zero-dep state helpers shared by both renderers as phases need them: `toast` queue/dedup/dismissal, `steps` progression, `pagination` windowing, `slider` clamping/stepping/percentage math, `carousel` slide index wrapping.

### 5.3 Public State-Ownership & Window-Overlay Model *(user decision 1A)*

- **Hybrid state ownership**:
  - **Stateless / simple components** (`Divider`, `Badge`, `Avatar`, `Button`, `IconButton`, `Card`, `Alert`, `EmptyState`, `Loading`, `Spinner`, `Metric`, `DescriptionList`, `Citation`, `Code`, `Checkbox`, `Radio`, `Switch`, `List`, `Breadcrumb`, `Steps`, `Pagination`, `Badge`, `AgentStatus`, `ContextStrip`, `ToolCall`, `Approval`, `Reasoning`, `Transfer`, `Suggestion`, `DeviceAuth`, `UserPrompt`, `Table`, `DiffViewer`, `GitStatus`, `Terminal`, `WebviewFrame`) are `RenderOnce` + `#[derive(IntoElement)]` taking props and optional callbacks.
  - **Stateful interactive widgets** requiring persistent `FocusHandle`, `ScrollHandle`, keyboard/IME editing, pointer drag, or open/filter/selection state (`TextInput`, `Textarea`, `SearchInput`, `Select`, `Multiselect`, `DatePicker`, `Slider`, `Splitter`, `DataGrid`, `Tabs`, `Disclosure`, `Dialog`, `Popover`, `Menu`, `Carousel`, `Composer`, `RichEditor`) take a paired `Entity<XState>` (e.g., `Entity<TextInputState>`, `Entity<SelectState>`, `Entity<SplitterState>`, `Entity<DataGridState>`).
- **Window overlay host (`FcRoot`)**:
  - Provide a thin `FcRoot` wrapper component installed at the root of each GPUI window.
  - `FcRoot` owns the window-level modal `Dialog` slot (backdrop, Escape-to-dismiss, click-outside dismissal, focus capture on open and focus restore on close, Tab/Shift+Tab focus cycle) and the `Toaster` stack (enabling imperative `Toaster::push(cx, ...)` from anywhere in the app).
  - Local anchored overlays (`Popover`, `Menu`/`ContextMenu`, `Select`, `Multiselect`, `DatePicker`) render via `gpui::deferred()` + `gpui::anchored()` (working both inside `FcRoot` and standalone in tests).

### 5.4 GPUI Core Foundations (`crates/future-css-gpui/src/core/`)

Internal shared modules outside `src/components/`:

1. **`style.rs`** *(builder call)*: Reusable style builders over `Theme` — surface fills, borders, logical-edge padding/margin helpers mirroring `ml`/`mr` and `pl`/`pr` under `Direction::Rtl`, focus ring styling, typography role helpers (`type.css`), utility helpers (`utilities.css`), plus CSS `color-mix` color blending and scaled-token/component dimension helpers matching `components/*.css` so `src/components/` contains zero literal values (`tools/architecture.mjs`).
2. **`keys.rs`**: Converts `gpui::Keystroke` to `fc_spec::Key` for shared navigation across `fc-spec::roving`, menus, tabs, select, grid, and splitter.
3. **`icons.rs`**: Renders `fc_tokens::IconName` via `gpui::svg` / embedded SVG assets generated from `upstream/icons.json`, honoring `mirror` under `Direction::Rtl` and sizing/coloring strictly from `Theme`.
4. **`text_input.rs`**: Safe (`#![forbid(unsafe_code)]`, zero indexing/slicing panics) GPUI text editing engine (`Entity<TextInputState>`) implementing `gpui::EntityInputHandler`:
   - Single-line, masked/password, and multiline (auto-growing for `Textarea`/`Composer`).
   - Safe UTF-8 char-boundary editing, grapheme/word navigation, shift-selection, double/triple-click selection, IME preedit (`marked_range`), system clipboard cut/copy/paste, undo/redo history, placeholder, read-only/disabled/invalid states.
5. **`overlay.rs`**: `FcRoot`, `OverlayHost`, imperative `Toaster` global/window state, anchored positioning (`Top`/`Bottom`/`Start`/`End`), and modal focus trapping/restoration.
6. **`a11y.rs`** *(builder call — `gpui 0.3.0` AccessKit bridge)*:
   - `gpui = "=0.3.0"` exposes `role`, `aria_label`, `aria_orientation`, `aria_checked`, `aria_selected`, `aria_expanded`, and value attributes on `Div`, and serializes those in `Window::debug_a11y_tree_json()`. It does **not** expose `aria_disabled`, `aria_invalid`, `aria_readonly`, `aria_live`, `aria_modal`, or `aria_busy` on `Div`, nor does `debug_a11y_tree_json()` serialize them.
   - Add `accesskit = "0.24"` as a direct dependency of `future-css-gpui` (already in `crates/future-css-gpui/Cargo.lock`) and expose `core::a11y` helpers that populate real `accesskit::Node` fields (`set_disabled`, `set_invalid`, `set_read_only`, `set_live`, `set_modal`, `set_busy`) via GPUI's `a11y_synthetic_children` / custom `Element` hooks so real screen readers receive full semantics today.
   - In tests, assert all `debug_a11y_tree_json()`-visible attributes (`role`, `label`, `orientation`, `checked`, `selected`, `expanded`, value) through `testing::a11y_snapshot`, and assert the `debug_a11y_tree_json()`-omitted states (`disabled`, `invalid`, `read_only`, `live`, `modal`) directly via `core::a11y` unit tests and interaction tests (e.g., disabled controls reject clicks/keys).

### 5.5 Component Delivery Phases (6 Shippable PRs)

Each PR implements its modules under `src/components/`, updates `coverage.toml` with the verified CSS SHA-256 hashes, adds AccessKit & interaction tests under `tests/`, and passes `cargo xtask gpui` + `cargo xtask check`.

#### Phase 1 — Theme/Tokens Engine & Static/Visual Primitives (17 stylesheets)
- **Foundations**: `fc-tokens` theme/palette/contrast/icon generation; `fc-spec` conflict-free shared types; `future-css-gpui::Theme` full accessors; `core::{style, keys, icons, a11y}`.
- **Stylesheets (17)**:
  - `layout.css` (`components::layout`: `Stack`, `Cluster`, `Inline`, `GridAuto`, `SidebarLayout`, `Center`, `Cover`, `Frame`, `Box`)
  - `type.css` (`components::typography`: `Text`, `Heading`, `Prose`, type roles)
  - `utilities.css` (`components::utilities`: `VisuallyHidden`, `Truncate`, `Surface`, `Utility` helpers)
  - `components/icon.css` (`Icon`)
  - `components/spinner.css` (`Spinner`)
  - `components/badge.css` (`Badge`)
  - `components/avatar.css` (`Avatar`, `AvatarGroup`)
  - `components/button.css` (`Button`, `IconButton`, `LinkButton`, variants, sizes, busy/disabled states)
  - `components/card.css` (`Card`, header/body/footer, raised/feature/subtle surfaces)
  - `components/alert.css` (`Alert`, status/alert live regions, dismiss action)
  - `components/empty-state.css` (`EmptyState`)
  - `components/loading.css` (`Loading`, `Skeleton`, `Progress`)
  - `components/metric.css` (`Metric`)
  - `components/description-list.css` (`DescriptionList`, `DescriptionItem`)
  - `components/citation.css` (`Citation`, `CitationList`)
  - `components/code.css` (`Code`, `CodeBlock` with `fc-highlight` syntax spans and copy button)
  - `components/divider.css` (already `done`; upgrade to honor `Theme::direction()`)

#### Phase 2 — Text Editing Core & Form Controls (12 stylesheets)
- **Foundations**: `core::text_input::TextInputState` (`EntityInputHandler`, single-line/password/multiline, selection, IME, clipboard, undo/redo).
- **Stylesheets (12)**:
  - `components/field.css` (`Field`, `Fieldset`, `TextInput`, `Textarea`, `FileButton` via `cx.prompt_for_paths(...)`)
  - `components/form-variants.css` (compact/inline/filled/ghost form density and surface variants)
  - `components/check.css` (`Checkbox`, `Radio`, `RadioGroup`, `Switch`)
  - `components/slider.css` (`Slider` with `Entity<SliderState>`, pointer drag + keyboard stepping via `fc-spec`)
  - `components/search.css` (`SearchInput` with `Entity<TextInputState>`, clear button, submit/live query)
  - `components/segmented.css` (`SegmentedControl` with `fc-spec::roving`)
  - `components/button-group.css` (`ButtonGroup`)
  - `components/control-group.css` (`ControlGroup`)
  - `components/split-button.css` (`SplitButton`)
  - `components/fab.css` (`Fab`)
  - `components/toolbar.css` (`Toolbar` with `fc-spec::roving`)
  - `components/theme-picker.css` (`ThemePicker` driving live `Theme` design/palette/scheme/contrast switching, with preview swatches built from `fc-tokens`)

#### Phase 3 — Navigation, App Shell & Overlays (19 stylesheets)
- **Foundations**: `core::overlay` (`FcRoot`, imperative `Toaster`, deferred anchored popovers, modal dialogs, focus trapping/restoration).
- **Stylesheets (19)**:
  - `components/app.css` (`AppShell`, `Page`, `PageHeader`, `PageBody`, `PageContent`)
  - `components/nav.css` (`Nav`, `NavGroup`, `NavItem`, collapsible compact rail)
  - `components/navbar.css` (`Navbar`)
  - `components/masthead.css` (`Masthead`)
  - `components/breadcrumb.css` (`Breadcrumb`)
  - `components/tabs.css` (`Tabs`, `TabList`, `TabPanel` with `Entity<TabsState>` + `fc-spec::roving`)
  - `components/steps.css` (`Steps`, horizontal/vertical step indicators)
  - `components/disclosure.css` (`Disclosure`, `Accordion` with `Entity<DisclosureState>`)
  - `components/list.css` (`List`, `ListItem`, divided/interactive/selectable rows)
  - `components/pagination.css` (`Pagination` backed by `fc-spec`)
  - `components/splitter.css` (`Splitter`, `Entity<SplitterState>`, draggable horizontal/vertical split panes backed by `fc-spec::splitter`)
  - `components/dialog.css` (`Dialog`, `Entity<DialogState>`, modal sizes `sm`/`md`/`lg`/`xl`, Escape/backdrop dismiss, focus trap/restore via `FcRoot`)
  - `components/popover.css` (`Popover`, `Entity<PopoverState>`, anchored floating surface)
  - `components/menu.css` (`Menu`, `ContextMenu`, `Entity<MenuState>` backed by `fc-context-menu`)
  - `components/select.css` (`Select`, `Entity<SelectState>` backed by `fc-select`, typeahead & keyboard navigation)
  - `components/multiselect.css` (`Multiselect`, `Entity<MultiselectState>` backed by `fc-select`, chips & filtering)
  - `components/toast.css` (`Toaster`, `Toast`, status/alert regions & auto-dismiss timers via `FcRoot`)
  - `components/datepicker.css` (`DatePicker`, `Calendar`, `Entity<DatePickerState>` backed by `fc-spec::date`)
  - `components/carousel.css` (`Carousel`, `Entity<CarouselState>`, keyboard/button slide navigation)

#### Phase 4 — Agent & Workspace Components (11 stylesheets)
- **Stylesheets (11)**:
  - `components/chat.css` (`ChatTranscript`, `ChatMessage`, role/grouping/streaming presentation, scrollable list)
  - `components/composer.css` (`Composer`, `Entity<ComposerState>` wrapping multiline auto-growing `TextInputState`, bottom toolbar slot, attachment chips, Enter-to-send / Shift+Enter newline)
  - `components/reasoning.css` (`Reasoning`, collapsible thought summary block)
  - `components/tool-call.css` (`ToolCall`, status/timing/input/output trace)
  - `components/approval.css` (`Approval`, structured permission request card with approve/deny actions)
  - `components/agent-status.css` (`AgentStatus`, live status pill/panel)
  - `components/context-strip.css` (`ContextStrip`, backed by `fc-spec::context`)
  - `components/suggestion.css` (`Suggestion`, `SuggestionList`, prompt chips)
  - `components/transfer.css` (`Transfer`, download/upload progress & cancel/retry lifecycle)
  - `components/user-prompt.css` (`UserPrompt`, agent-initiated question/choice prompt)
  - `components/device-auth.css` (`DeviceAuth`, device verification code / pairing flow display)

#### Phase 5 — Heavy Data & Developer Components (7 stylesheets)
- **Stylesheets (7)**:
  - `components/table.css` (`Table`, sortable columns backed by `fc-spec::sort`)
  - `components/grid.css` (`DataGrid`, `Entity<DataGridState>`, virtualized rows/columns, sorting, selection & keyboard navigation backed by `fc-grid`)
  - `components/diff.css` (`DiffViewer`, unified/split hunks backed by `fc-diff`)
  - `components/git.css` (`GitStatus`, branch/change-list/commit views backed by `fc-git`)
  - `components/editor.css` *(user decision 3A)* (`RichEditor`, `Entity<RichEditorState>`, single-block inline-marked editor directly over `fc_rich_text::Block` with `Bold`/`Italic`/`Underline`/`Strike`/`Code`/`Link` toolbar commands and keyboard shortcuts)
  - `components/terminal.css` (`Terminal`, structured scrollable monospace transcript/output viewer with ANSI color mapping via `Theme` tokens, copy/clear/follow-tail — matching `fc-dioxus::components::terminal`)
  - `components/webview.css` (`WebviewFrame`, safe URL validation via `fc-spec::url`, navigation/origin bar, security status badge, and host slot for platform webview embedding or fallback notice — GPUI itself has no built-in HTML engine)

#### Phase 6 — Full Parity Verification, GPUI Showcase & Publishing
- Confirm `tools/gpui-coverage.mjs` reports `66 of 66 upstream stylesheets ported`.
- Add `crates/future-css-gpui/examples/showcase.rs` exercising theme switching (all 21 designs, palettes, Light/Dark, High Contrast, LTR/RTL), forms, dialogs/popovers, chat/composer, and data views in a real GPUI window.
- Add contrast/token smoke tests verifying every `(Design, Palette, Scheme, Contrast)` combination resolves non-transparent foreground/background pairs for core surface/text/accent tokens.
- Verify `cargo xtask check` (full root + GPUI gate) and `cargo publish --dry-run` for all crates being released.
- Publish in dependency order *(builder call)*: `fc-tokens` (`0.1.6`) -> `fc-spec` (`0.1.6`) -> `fc-a11y` (`0.1.6`, if workspace version bumped) -> `fc-dioxus` (`0.1.6`) -> `future-css-gpui` (`0.1.0`).

## 6. Testing & Verification Strategy

- **AccessKit & interaction tests (`crates/future-css-gpui/tests/`)**: Integration test suites using `#[gpui::test]` and `testing::a11y_snapshot` asserting roles, accessible names, orientations, states (`checked`, `selected`, `expanded`, values), keyboard/pointer interactions, and unit tests verifying `accesskit::Node` properties not exposed in `debug_a11y_tree_json()`.
- **Architecture & coverage gates**: `node tools/architecture.mjs` (no literal styles in `src/components/`, no `unsafe`, no panicking calls, matching lints, zero deps in `fc-spec`) and `node tools/gpui-coverage.mjs` (every `done` module exists and matches upstream CSS SHA-256).
- **Dual feature builds**: Every PR passes `cargo clippy --all-targets --features testing --locked -- -D warnings` and `cargo clippy --all-targets --no-default-features --locked -- -D warnings`.
- **Root regression gate**: `cargo xtask check` verifies `fc-tokens`/`fc-spec` extensions keep `fc-dioxus`, `fc-a11y`, `demo`, `wasm32`, and the Chrome browser suite green.

## 7. Decisions Left to the Builder

- Exact internal module decomposition under `crates/future-css-gpui/src/core/` and test file grouping under `crates/future-css-gpui/tests/`.
- Builder method naming nuances where GPUI's `RenderOnce` + `#[derive(IntoElement)]` idioms differ from Dioxus props, provided every upstream class/modifier/state is reachable and documented.
- Exact visual preview arrangement inside `examples/showcase.rs`.

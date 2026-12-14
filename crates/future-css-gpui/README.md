# future-css-gpui

[future-css](https://github.com/rexlunae/future-css) components for
[gpui](https://gpui.rs), maintained alongside [fc-dioxus](https://crates.io/crates/fc-dioxus)
and kept in parity with it.

gpui draws with the GPU and has no CSS engine, so each component restates its upstream
stylesheet as gpui style calls. Colours, lengths and durations come from
[fc-tokens](https://crates.io/crates/fc-tokens) through `Theme`, never literals, and
each component exposes the same accessibility role and states as its fc-dioxus
counterpart.

```rust,no_run
use future_css_gpui::{Scheme, Theme, components::{Divider, Orientation}};

fn setup(cx: &mut gpui::App) {
    Theme::install(cx, Scheme::Light);
    let _rule = Divider::new("toolbar-break").orientation(Orientation::Vertical);
}
```

Status: early. `coverage.toml` lists every upstream stylesheet and whether its gpui port
is done. gpui keeps no minimum supported Rust version, so this crate builds with the
toolchain in `rust-toolchain.toml` (currently 1.100.1).

Licensed under MIT.

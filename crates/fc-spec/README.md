# fc-spec

The framework-neutral half of the [future-css](https://github.com/rexlunae/future-css)
Rust components: shared enums (orientation, reading direction, navigation keys) and the
small behaviours ported from upstream's TypeScript (calendar arithmetic, table sorting,
splitter values, roving focus, frame URL checks, the context strip's state).

[fc-dioxus](https://crates.io/crates/fc-dioxus) and `future-css-gpui` both build on it, so
a keyboard or sorting rule cannot drift between the two renderers. It has no
dependencies.

Licensed under MIT.

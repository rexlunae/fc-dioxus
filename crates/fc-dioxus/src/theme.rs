//! Root theme, stylesheet policy, and deterministic context.

use crate::core::{
    assets,
    attrs::{theme_attributes, theme_pairs},
    field_text::FieldText,
    id::IdAllocator,
    platform::{Capabilities, DomBridge},
};
use dioxus::prelude::*;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

// Design and Palette are generated from upstream into `fc-tokens` and re-exported here
// so `fc-dioxus` preserves its `0.1.x` public API without duplicate definitions.
pub use fc_tokens::{Design, Palette};

/// Upstream's supported schemes. System inherits the user's preference.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Theme {
    /// Follow the surrounding theme and system preference.
    #[default]
    System,
    /// Light scheme.
    Light,
    /// Dark scheme.
    Dark,
    /// High-contrast light scheme.
    HighContrastLight,
    /// High-contrast dark scheme.
    HighContrastDark,
    /// Follow the user's system preference even inside a root that sets a scheme;
    /// [`Theme::System`] inherits the surrounding one instead.
    FollowSystem,
}
impl Theme {
    /// The upstream attribute, absent in system mode.
    #[must_use]
    pub const fn attribute(self) -> Option<&'static str> {
        match self {
            Self::System => None,
            Self::Light => Some("light"),
            Self::Dark => Some("dark"),
            Self::HighContrastLight => Some("high-contrast-light"),
            Self::HighContrastDark => Some("high-contrast-dark"),
            Self::FollowSystem => Some("system"),
        }
    }
}
/// Upstream's optional brand palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Brand {
    /// The forest palette.
    Forest,
}
pub use fc_spec::Direction;
/// Whether components inject their generated upstream stylesheet assets.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stylesheets {
    /// Root foundation files plus the stylesheets of rendered components.
    #[default]
    Automatic,
    /// Embed the generated upstream bundle for hosts without stylesheet asset loading.
    /// Includes every component stylesheet and the designs and palettes; the host's CSP
    /// must permit inline styles.
    Inline,
    /// The application already loads the upstream bundle, and `themes.css` for any
    /// design or palette.
    External,
}

/// The reading direction in effect, from the nearest [`FutureCss`] that set one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DirectionContext(Direction);

/// The reading direction components should use for arrow keys. Left-to-right unless a
/// [`FutureCss`] root above sets `direction`.
#[must_use]
pub fn use_direction() -> Direction {
    try_consume_context::<Signal<DirectionContext>>()
        .map_or(Direction::Ltr, |direction| direction.read().0)
}

pub(crate) fn use_stylesheets() -> bool {
    try_consume_context::<ReadSignal<Stylesheets>>()
        .is_none_or(|policy| *policy.read() == Stylesheets::Automatic)
}

/// What [`Stylesheets::Inline`] embeds: upstream's bundle, then its themes stylesheet,
/// which the bundle leaves out and [`Stylesheets::Automatic`] links separately.
const INLINE_CSS: &str = concat!(
    include_str!("../assets/future-css.css"),
    "\n",
    include_str!("../assets/themes.css")
);

/// Props for the root theme and CSS provider.
#[derive(Props, Clone, PartialEq)]
pub struct FutureCssProps {
    /// Optional stock visual preset; absence inherits the surrounding design.
    #[props(default)]
    pub design: Option<Design>,
    /// Optional color palette. When omitted, a set `design` applies its own paired
    /// palette, and with neither the surrounding palette is inherited.
    #[props(default)]
    pub palette: Option<Palette>,
    /// Scheme, inherited when omitted.
    #[props(default)]
    pub theme: Theme,
    /// Optional upstream brand.
    #[props(default)]
    pub brand: Option<Brand>,
    /// Inline direction, inherited when omitted.
    #[props(default)]
    pub direction: Option<Direction>,
    /// Set to external if the app already loads the CSS bundle, or inline for
    /// hosts without an asset resource provider.
    #[props(default)]
    pub stylesheets: Stylesheets,
    /// How the host shows typed text: echoed only for a host that paints a field from
    /// its `value` attribute, such as the terminal renderer.
    #[props(default)]
    pub field_text: FieldText,
    /// The application's component tree.
    pub children: Element,
}

// Names each outermost root to the document-side theme owner.
static NEXT_ROOT: AtomicU64 = AtomicU64::new(0);

/// Provide the pinned stylesheets and theme without changing pre-mount structure.
#[component]
pub fn FutureCss(props: FutureCssProps) -> Element {
    // Only the outermost root reaches <html>; checked before this root provides its own
    // direction context, which is what a nested root finds.
    let outermost = use_hook(|| try_consume_context::<Signal<DirectionContext>>().is_none());
    use_context_provider(IdAllocator::new);
    // A root without a direction inherits the one around it.
    let inherited = use_direction();
    let effective = DirectionContext(props.direction.unwrap_or(inherited));
    let mut direction = use_context_provider(|| Signal::new(effective));
    if *direction.peek() != effective {
        direction.set(effective);
    }
    let mut policy = use_signal(|| props.stylesheets);
    if *policy.peek() != props.stylesheets {
        policy.set(props.stylesheets);
    }
    use_context_provider(|| ReadSignal::from(policy));
    let mut field_text = use_signal(|| props.field_text);
    if *field_text.peek() != props.field_text {
        field_text.set(props.field_text);
    }
    use_context_provider(|| ReadSignal::from(field_text));
    let capabilities = use_signal(Capabilities::default);
    use_context_provider(|| capabilities);
    let mut capabilities = capabilities;
    let pairs = theme_pairs(
        props.theme.attribute(),
        props.brand.map(|brand| match brand {
            Brand::Forest => "forest",
        }),
        props.design.map(Design::as_str),
        // A design without its palette restyles shapes but leaves every color at the
        // default, which reads as the theme failing to apply.
        props
            .palette
            .or(props.design.map(Design::palette))
            .map(Palette::as_str),
    );
    let attrs = theme_attributes(&pairs);
    // The scheme on this root's element cannot reach <html> and <body>, whose canvas
    // background then stays on the OS scheme around and beyond the content. Upstream
    // expects these attributes on <html>, as its own theme picker sets them.
    // Tokens are unique per process, which covers every document a process hosts.
    let token = use_hook(|| NEXT_ROOT.fetch_add(1, Ordering::Relaxed));
    let generation = use_hook(|| Rc::new(Cell::new(0_u64)));
    let next = generation.clone();
    use_effect(use_reactive!(|pairs| {
        if !outermost {
            return;
        }
        next.set(next.get() + 1);
        let generation = next.get();
        spawn(async move {
            let _ = DomBridge
                .mirror_document_theme(token, generation, Some(&pairs))
                .await;
        });
    }));
    use_drop(move || {
        if outermost {
            DomBridge.release_document_theme(token, generation.get() + 1);
        }
    });
    rsx! {
        if props.stylesheets == Stylesheets::Inline {
            // Text children also work on hosts without an HTML parser provider.
            // Only the pinned, generated bundle is embedded; never consumer CSS. Upstream's
            // bundle leaves the designs and palettes out, so they follow it: without them
            // every design and palette paints the default tokens.
            style { {INLINE_CSS} }
        }
        if props.stylesheets == Stylesheets::Automatic {
            document::Stylesheet { href: assets::LAYERS_CSS }
            document::Stylesheet { href: assets::TOKENS_CSS }
            document::Stylesheet { href: assets::RESET_CSS }
            document::Stylesheet { href: assets::BASE_CSS }
            document::Stylesheet { href: assets::LAYOUT_CSS }
            document::Stylesheet { href: assets::TYPE_CSS }
            document::Stylesheet { href: assets::UTILITIES_CSS }
            document::Stylesheet { href: assets::THEMES_CSS }
        }
        div {
            dir: props.direction.map(Direction::as_str),
            onmounted: move |_| async move { capabilities.set(DomBridge.capabilities().await); },
            ..attrs,
            {props.children}
        }
    }
}

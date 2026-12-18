//! Interactive buttons and icon-only actions matching upstream's `button.css`.

use crate::{
    AccessibleName, ActiveTheme, IconName, Theme, ThemeToken, Token,
    components::spinner::{Spinner, SpinnerSize, SpinnerTone},
    core::{
        a11y::{NodeExtras, with_node_extras},
        icons::icon_svg_colored,
        keys::activation_button,
        styling::{
            BUTTON_SECONDARY_HOVER_BORDER_MIX, BUTTON_SUBTLE_ACTIVE_OVERLAY_SCALE, ICON_SIZE_MD_EM,
            focus_ring_shadows, hover_overlay_opacity, line_height, mix, pad_block, pad_inline,
            pressed_overlay_opacity, row_direction, scaled_length, transparent_color, zero_length,
        },
    },
};
use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, BoxShadow, ClickEvent, Div, ElementId, FocusHandle,
    Hsla, IntoElement, KeyboardClickEvent, MouseButton, Refineable, RenderOnce, Role, SharedString,
    Stateful, StyleRefinement, Styled, Window, div, prelude::*,
};
use std::rc::Rc;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Visual styles for [`Button`] and [`IconButton`], matching `.fc-btn--*` in `button.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ButtonVariant {
    /// Main call to action (`--fc-btn-primary-*` / `--fc-color-accent-*`).
    Primary,
    /// Outlined supporting action filled with the default surface (`--fc-color-bg-surface`).
    #[default]
    Secondary,
    /// Borderless action that tints on hover and press.
    Ghost,
    /// Destructive action (`--fc-color-danger-*`).
    Danger,
    /// Transparent outlined action (`--fc-color-border-interactive`) that tints on interaction.
    Outline,
    /// Gently tinted low-emphasis action (`.fc-btn--subtle`).
    Subtle,
}

/// Resolved token colours and elevation for a [`ButtonVariant`] in a [`Theme`].
#[derive(Debug, Clone, PartialEq)]
pub struct ButtonPalette {
    /// Resting background fill.
    pub bg: Hsla,
    /// Resting label and icon colour.
    pub fg: Hsla,
    /// Resting border colour.
    pub border: Hsla,
    /// Resting drop shadows (e.g. `--fc-shadow-raised` for primary and danger).
    pub shadows: Vec<BoxShadow>,
    /// Hovered background fill.
    pub hover_bg: Hsla,
    /// Hovered foreground colour.
    pub hover_fg: Hsla,
    /// Hovered border colour.
    pub hover_border: Hsla,
    /// Active (pressed) background fill.
    pub active_bg: Hsla,
    /// Active (pressed) foreground colour.
    pub active_fg: Hsla,
    /// Active (pressed) border colour.
    pub active_border: Hsla,
    /// Active (pressed) drop shadows (`none` for raised variants).
    pub active_shadows: Vec<BoxShadow>,
}

impl ButtonVariant {
    /// Every button visual variant.
    pub const ALL: &'static [Self] = &[
        Self::Primary,
        Self::Secondary,
        Self::Ghost,
        Self::Danger,
        Self::Outline,
        Self::Subtle,
    ];

    /// Resolves rest, hover, and active token colours and shadows in `theme`.
    #[must_use]
    pub fn palette(self, theme: Theme) -> ButtonPalette {
        let hover_alpha = hover_overlay_opacity(theme);
        let pressed_alpha = pressed_overlay_opacity(theme);
        let clear = transparent_color();

        match self {
            Self::Primary => primary_palette(theme),
            Self::Secondary => {
                let bg = theme.color(Token::ColorBgSurface);
                let fg = theme.color(Token::ColorTextDefault);
                let border = theme.color(Token::ColorBorderInteractive);
                let hover_border = mix(border, fg, BUTTON_SECONDARY_HOVER_BORDER_MIX);
                ButtonPalette {
                    bg,
                    fg,
                    border,
                    shadows: Vec::new(),
                    hover_bg: mix(bg, fg, hover_alpha),
                    hover_fg: fg,
                    hover_border,
                    active_bg: mix(bg, fg, pressed_alpha),
                    active_fg: fg,
                    active_border: hover_border,
                    active_shadows: Vec::new(),
                }
            }
            Self::Ghost => {
                let fg = theme.color(Token::ColorTextDefault);
                ButtonPalette {
                    bg: clear,
                    fg,
                    border: clear,
                    shadows: Vec::new(),
                    hover_bg: mix(clear, fg, hover_alpha),
                    hover_fg: fg,
                    hover_border: clear,
                    active_bg: mix(clear, fg, pressed_alpha),
                    active_fg: fg,
                    active_border: clear,
                    active_shadows: Vec::new(),
                }
            }
            Self::Danger => {
                let bg = theme.color(Token::ColorDangerBg);
                let fg = theme.color(Token::ColorTextOnDanger);
                let border = theme.color(Token::ColorDangerBorder);
                let hover_bg = theme.color(Token::ColorDangerBgHover);
                let active_bg = theme.color(Token::ColorDangerBgActive);
                ButtonPalette {
                    bg,
                    fg,
                    border,
                    shadows: theme.shadows(Token::ShadowRaised),
                    hover_bg,
                    hover_fg: fg,
                    hover_border: hover_bg,
                    active_bg,
                    active_fg: fg,
                    active_border: active_bg,
                    active_shadows: Vec::new(),
                }
            }
            Self::Outline => {
                let fg = theme.color(Token::ColorTextDefault);
                let border = theme.color(Token::ColorBorderInteractive);
                let hover_border = mix(border, fg, BUTTON_SECONDARY_HOVER_BORDER_MIX);
                ButtonPalette {
                    bg: clear,
                    fg,
                    border,
                    shadows: Vec::new(),
                    hover_bg: mix(clear, fg, hover_alpha),
                    hover_fg: fg,
                    hover_border,
                    active_bg: mix(clear, fg, pressed_alpha),
                    active_fg: fg,
                    active_border: hover_border,
                    active_shadows: Vec::new(),
                }
            }
            Self::Subtle => {
                let fg = theme.color(Token::ColorTextDefault);
                let active_alpha =
                    (pressed_alpha * BUTTON_SUBTLE_ACTIVE_OVERLAY_SCALE).clamp(0.0, 1.0);
                ButtonPalette {
                    bg: mix(clear, fg, hover_alpha),
                    fg,
                    border: clear,
                    shadows: Vec::new(),
                    hover_bg: mix(clear, fg, pressed_alpha),
                    hover_fg: fg,
                    hover_border: clear,
                    active_bg: mix(clear, fg, active_alpha),
                    active_fg: fg,
                    active_border: clear,
                    active_shadows: Vec::new(),
                }
            }
        }
    }
}

fn primary_palette(theme: Theme) -> ButtonPalette {
    let bg = theme
        .theme_color(ThemeToken::BtnPrimaryBg)
        .unwrap_or_else(|| theme.color(Token::ColorAccentBg));
    let fg = theme
        .theme_color(ThemeToken::BtnPrimaryFg)
        .unwrap_or_else(|| theme.color(Token::ColorTextOnAccent));
    let border = theme
        .theme_color(ThemeToken::BtnPrimaryBorder)
        .unwrap_or_else(|| theme.color(Token::ColorAccentBorder));
    let hover_bg = theme
        .theme_color(ThemeToken::BtnPrimaryBgHover)
        .unwrap_or_else(|| theme.color(Token::ColorAccentBgHover));
    let active_bg = theme
        .theme_color(ThemeToken::BtnPrimaryBgActive)
        .unwrap_or_else(|| theme.color(Token::ColorAccentBgActive));
    ButtonPalette {
        bg,
        fg,
        border,
        shadows: theme.shadows(Token::ShadowRaised),
        hover_bg,
        hover_fg: fg,
        hover_border: border,
        active_bg,
        active_fg: fg,
        active_border: border,
        active_shadows: Vec::new(),
    }
}

/// Target size for [`Button`] and [`IconButton`], matching `.fc-btn--sm` and `.fc-btn--lg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ButtonSize {
    /// Compact control (`2rem` minimum height, `--fc-font-size-xs`).
    Sm,
    /// Standard control (`--fc-size-target-comfortable`, `--fc-font-size-sm`).
    #[default]
    Md,
    /// Large control (`3rem` minimum height, `--fc-font-size-md`).
    Lg,
}

impl ButtonSize {
    /// Every button size step.
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Md, Self::Lg];

    const fn min_height_token(self) -> Token {
        match self {
            Self::Sm => Token::Space8,
            Self::Md => Token::SizeTargetComfortable,
            Self::Lg => Token::Space12,
        }
    }

    const fn pad_block_token(self) -> Token {
        match self {
            Self::Sm => Token::Space1,
            Self::Md => Token::Space2,
            Self::Lg => Token::Space3,
        }
    }

    const fn pad_inline_token(self) -> Token {
        match self {
            Self::Sm => Token::Space3,
            Self::Md => Token::Space4,
            Self::Lg => Token::Space6,
        }
    }

    const fn radius_token(self) -> Token {
        match self {
            Self::Sm => Token::RadiusMd,
            Self::Md | Self::Lg => Token::RadiusLg,
        }
    }

    const fn font_size_token(self) -> Token {
        match self {
            Self::Sm => Token::FontSizeXs,
            Self::Md => Token::FontSizeSm,
            Self::Lg => Token::FontSizeMd,
        }
    }

    const fn spinner_size(self) -> SpinnerSize {
        match self {
            Self::Sm => SpinnerSize::Xs,
            Self::Md | Self::Lg => SpinnerSize::Sm,
        }
    }

    /// Resolves the glyph size (`1.25em` relative to the button's font size) in `theme`.
    #[must_use]
    pub fn icon_length(self, theme: Theme) -> Option<AbsoluteLength> {
        scaled_length(theme, self.font_size_token(), ICON_SIZE_MD_EM)
    }
}

enum ButtonContent {
    Text {
        label: SharedString,
        leading_icon: Option<IconName>,
        trailing_icon: Option<IconName>,
        block: bool,
    },
    Icon(IconName),
}

struct ButtonRenderSpec {
    id: ElementId,
    accessible_label: SharedString,
    content: ButtonContent,
    variant: ButtonVariant,
    size: ButtonSize,
    extras: NodeExtras,
    pressed: Option<bool>,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
    refinement: StyleRefinement,
}

impl ButtonRenderSpec {
    fn build_chrome(&self, theme: Theme, palette: &ButtonPalette) -> (Div, Hsla) {
        let direction = theme.direction();
        let (bg, fg, border_color, shadows) = if self.extras.disabled {
            (
                theme.color(Token::ColorDisabledBg),
                theme.color(Token::ColorDisabledFg),
                theme.color(Token::ColorDisabledBorder),
                Vec::new(),
            )
        } else {
            (
                palette.bg,
                palette.fg,
                palette.border,
                palette.shadows.clone(),
            )
        };

        let mut el = row_direction(div().flex().items_center().justify_center(), direction)
            .bg(bg)
            .text_color(fg)
            .border_color(border_color)
            .font_weight(theme.font_weight(Token::FontWeightMedium))
            .whitespace_nowrap();

        if !shadows.is_empty() {
            el = el.shadow(shadows);
        }
        if let Some(gap) = theme.length(Token::Space2) {
            el = el.gap(gap);
        }
        let min_height = theme.length(self.size.min_height_token());
        if let Some(min_h) = min_height {
            el = el.min_h(min_h);
        }
        match &self.content {
            ButtonContent::Icon(_) => {
                if let Some(side) = min_height {
                    el = el.w(side).h(side);
                }
                if let Some(pad_x) = theme.length(Token::Space2) {
                    el = pad_inline(el, pad_x);
                }
            }
            ButtonContent::Text { block, .. } => {
                if let Some(min_w) = theme.length(Token::SizeTargetMin) {
                    el = el.min_w(min_w);
                }
                if let Some(pad_y) = theme.length(self.size.pad_block_token()) {
                    el = pad_block(el, pad_y);
                }
                if let Some(pad_x) = theme.length(self.size.pad_inline_token()) {
                    el = pad_inline(el, pad_x);
                }
                if *block {
                    el = el.w_full();
                }
            }
        }
        if let Some(border_w) = theme
            .theme_length(ThemeToken::BorderWidthControl)
            .or_else(|| theme.length(Token::BorderWidthThin))
        {
            el = el.border(border_w);
        }
        if let Some(radius) = theme.length(self.size.radius_token()) {
            el = el.rounded(radius);
        }
        if let Some(font_size) = theme.length(self.size.font_size_token()) {
            el = el.text_size(font_size);
        }
        if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
            el = el.line_height(lh);
        }
        el = if self.extras.disabled {
            el.cursor_not_allowed()
        } else if self.extras.busy {
            el.cursor_default()
        } else {
            el.cursor_pointer()
        };
        (el, fg)
    }

    fn populate_children(
        mut el: Div,
        id: &ElementId,
        content: ButtonContent,
        size: ButtonSize,
        busy: bool,
        fg: Hsla,
        theme: Theme,
    ) -> Div {
        let direction = theme.direction();
        let icon_len = size
            .icon_length(theme)
            .unwrap_or_else(|| zero_length(theme));
        let (leading_icon, visible_label, trailing_icon) = match content {
            ButtonContent::Text {
                label,
                leading_icon,
                trailing_icon,
                ..
            } => (leading_icon, Some(label), trailing_icon),
            ButtonContent::Icon(icon) => (Some(icon), None, None),
        };

        if busy {
            el = el.child(
                Spinner::decorative((id.clone(), "spinner"))
                    .size(size.spinner_size())
                    .tone(SpinnerTone::Current),
            );
        } else if let Some(icon) = leading_icon {
            el = el.child(button_icon_slot(
                (id.clone(), "leading-icon").into(),
                icon,
                icon_len,
                fg,
                direction,
            ));
        }
        if let Some(visible_label) = visible_label {
            el = el.child(visible_label);
        }
        if let Some(icon) = trailing_icon {
            el = el.child(button_icon_slot(
                (id.clone(), "trailing-icon").into(),
                icon,
                icon_len,
                fg,
                direction,
            ));
        }
        el
    }

    fn attach_interactions(
        mut interactive_el: Stateful<Div>,
        palette: ButtonPalette,
        on_click: Option<ClickHandler>,
    ) -> Stateful<Div> {
        let hover_surface = palette.hover_bg;
        let hover_ink = palette.hover_fg;
        let hover_border = palette.hover_border;
        let active_surface = palette.active_bg;
        let active_ink = palette.active_fg;
        let active_border = palette.active_border;
        let active_shadows = palette.active_shadows;

        interactive_el = interactive_el
            .hover(move |s| {
                s.bg(hover_surface)
                    .text_color(hover_ink)
                    .border_color(hover_border)
            })
            .active(move |s| {
                let s = s
                    .bg(active_surface)
                    .text_color(active_ink)
                    .border_color(active_border);
                if active_shadows.is_empty() {
                    s.shadow_none()
                } else {
                    s.shadow(active_shadows)
                }
            });

        if let Some(handler) = on_click {
            let click_handler = Rc::clone(&handler);
            let key_handler = handler;
            interactive_el
                .on_click(move |event, window, cx| {
                    // Keyboard activation is handled via `on_key_down` + `core::keys`
                    // so key-down + key-up never double-fires.
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        return;
                    }
                    cx.stop_propagation();
                    click_handler(event, window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    if let Some(button) = activation_button(event) {
                        window.prevent_default();
                        cx.stop_propagation();
                        let click = ClickEvent::Keyboard(KeyboardClickEvent {
                            button,
                            bounds: Bounds::default(),
                        });
                        key_handler(&click, window, cx);
                    }
                })
        } else {
            interactive_el
                .on_click(|event, _, cx| {
                    if !matches!(event, ClickEvent::Keyboard(_)) {
                        cx.stop_propagation();
                    }
                })
                .on_key_down(|event, window, cx| {
                    if activation_button(event).is_some() {
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                })
        }
    }

    fn attach_blocked_guards(mut interactive_el: Stateful<Div>, disabled: bool) -> Stateful<Div> {
        if disabled {
            // Disabled controls are not focusable; swallow mouse-down too so clicking
            // one inside an interactive Card neither focuses nor presses the card.
            interactive_el = interactive_el.on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            });
        }
        interactive_el
            .on_mouse_up(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_key_down(|event, window, cx| {
                if activation_button(event).is_some() {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
    }

    fn render_element(self, cx: &mut App) -> AnyElement {
        let theme = cx.fc_theme();
        let focusable = !self.extras.disabled;
        let interactive = !self.extras.disabled && !self.extras.busy;
        let palette = self.variant.palette(theme);
        let extras = self.extras;

        let (el, fg) = self.build_chrome(theme, &palette);
        let mut el = Self::populate_children(
            el,
            &self.id,
            self.content,
            self.size,
            extras.busy,
            fg,
            theme,
        );
        el.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        let mut interactive_el = el
            .id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Button)
            .aria_label(self.accessible_label);

        if let Some(pressed) = self.pressed {
            interactive_el = interactive_el.aria_toggled(if pressed {
                accesskit::Toggled::True
            } else {
                accesskit::Toggled::False
            });
        }
        if let Some(handle) = self.focus_handle.as_ref() {
            interactive_el = interactive_el.track_focus(handle);
        } else if focusable {
            interactive_el = interactive_el.focusable().tab_stop(true);
        }
        if focusable {
            let focus_ring = focus_ring_shadows(theme);
            let focus_border = theme.color(Token::ColorFocusRing);
            interactive_el = interactive_el
                .focus_visible(move |s| s.border_color(focus_border).shadow(focus_ring));
        }
        interactive_el = if interactive {
            Self::attach_interactions(interactive_el, palette, self.on_click)
        } else {
            Self::attach_blocked_guards(interactive_el, extras.disabled)
        };

        with_node_extras(interactive_el, extras).into_any_element()
    }
}

fn button_icon_slot(
    id: ElementId,
    icon: IconName,
    size: AbsoluteLength,
    color: Hsla,
    direction: crate::Direction,
) -> Stateful<Div> {
    let id_for_debug = id.clone();
    div()
        .id(id)
        .debug_selector(move || id_for_debug.to_string())
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon_svg_colored(icon, size, Some(color), direction))
}

/// An interactive button with label, optional icons, busy indicator, and full
/// keyboard and pointer support, matching `button.css`.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    block: bool,
    disabled: bool,
    busy: bool,
    pressed: Option<bool>,
    leading_icon: Option<IconName>,
    trailing_icon: Option<IconName>,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
    refinement: StyleRefinement,
}

impl Button {
    /// Creates a [`ButtonVariant::Secondary`], [`ButtonSize::Md`] button with
    /// visible `label`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
            block: false,
            disabled: false,
            busy: false,
            pressed: None,
            leading_icon: None,
            trailing_icon: None,
            focus_handle: None,
            on_click: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the visual style variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the target size.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Stretches the button to fill its container width (`.fc-btn--block`).
    #[must_use]
    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    /// Disables pointer and keyboard activation and applies disabled tokens.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the button busy: keeps its accessible label, shows a decorative
    /// spinner, and blocks duplicate activation.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Exposes a toggle `aria-pressed` state on the accessibility node.
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// Adds a decorative icon at the inline-start edge (mirrored in RTL).
    #[must_use]
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Adds a decorative icon at the inline-end edge (mirrored in RTL).
    #[must_use]
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Tracks an explicit [`FocusHandle`] for programmatic focus control.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Registers a click and keyboard (`Enter`/`Space`) activation callback.
    /// Ignored while `.disabled(true)` or `.busy(true)`.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub(crate) const fn node_extras(&self) -> NodeExtras {
        NodeExtras {
            disabled: self.disabled,
            busy: self.busy,
            invalid: false,
            read_only: false,
            live: None,
            modal: false,
        }
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let extras = self.node_extras();
        let accessible_label = self.label.clone();
        ButtonRenderSpec {
            id: self.id,
            accessible_label,
            content: ButtonContent::Text {
                label: self.label,
                leading_icon: self.leading_icon,
                trailing_icon: self.trailing_icon,
                block: self.block,
            },
            variant: self.variant,
            size: self.size,
            extras,
            pressed: self.pressed,
            focus_handle: self.focus_handle,
            on_click: self.on_click,
            refinement: self.refinement,
        }
        .render_element(cx)
    }
}

/// A square icon-only button matching `.fc-btn.fc-btn--icon` in `button.css`.
///
/// Requires an [`AccessibleName`] at construction so an unlabelled icon button
/// cannot compile.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: IconName,
    label: AccessibleName,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    busy: bool,
    pressed: Option<bool>,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
    refinement: StyleRefinement,
}

impl IconButton {
    /// Creates an icon-only button with a required [`AccessibleName`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>, icon: IconName, label: AccessibleName) -> Self {
        Self {
            id: id.into(),
            icon,
            label,
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
            disabled: false,
            busy: false,
            pressed: None,
            focus_handle: None,
            on_click: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the visual style variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the square button target size.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Disables pointer and keyboard activation and applies disabled tokens.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the icon button busy: keeps its accessible name, shows a decorative
    /// spinner, and blocks duplicate activation.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Exposes a toggle `aria-pressed` state on the accessibility node.
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// Tracks an explicit [`FocusHandle`] for programmatic focus control.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Registers a click and keyboard (`Enter`/`Space`) activation callback.
    /// Ignored while `.disabled(true)` or `.busy(true)`.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub(crate) const fn node_extras(&self) -> NodeExtras {
        NodeExtras {
            disabled: self.disabled,
            busy: self.busy,
            invalid: false,
            read_only: false,
            live: None,
            modal: false,
        }
    }
}

impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for IconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let extras = self.node_extras();
        ButtonRenderSpec {
            id: self.id,
            accessible_label: self.label.to_string().into(),
            content: ButtonContent::Icon(self.icon),
            variant: self.variant,
            size: self.size,
            extras,
            pressed: self.pressed,
            focus_handle: self.focus_handle,
            on_click: self.on_click,
            refinement: self.refinement,
        }
        .render_element(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::a11y::apply_node_extras;

    #[test]
    fn disabled_and_busy_buttons_set_expected_accesskit_node_extras() {
        let enabled = Button::new("b-enabled", "Save");
        let disabled = Button::new("b-disabled", "Save").disabled(true);
        let busy = Button::new("b-busy", "Save").busy(true);
        let both = Button::new("b-both", "Save").disabled(true).busy(true);

        let mut node = accesskit::Node::new(accesskit::Role::Button);

        apply_node_extras(&mut node, &enabled.node_extras());
        assert!(!node.is_disabled());
        assert!(!node.is_busy());

        apply_node_extras(&mut node, &disabled.node_extras());
        assert!(node.is_disabled());
        assert!(!node.is_busy());

        apply_node_extras(&mut node, &busy.node_extras());
        assert!(!node.is_disabled());
        assert!(node.is_busy());

        apply_node_extras(&mut node, &both.node_extras());
        assert!(node.is_disabled());
        assert!(node.is_busy());

        if let Ok(name) = AccessibleName::try_from("Refresh") {
            let icon_both = IconButton::new("ib", IconName::Refresh, name)
                .disabled(true)
                .busy(true);
            let mut icon_node = accesskit::Node::new(accesskit::Role::Button);
            apply_node_extras(&mut icon_node, &icon_both.node_extras());
            assert!(icon_node.is_disabled());
            assert!(icon_node.is_busy());
        }
    }

    #[test]
    fn every_button_variant_resolves_hover_and_active_tokens() {
        let theme = Theme::new(crate::Scheme::Light);
        for &variant in ButtonVariant::ALL {
            let palette = variant.palette(theme);
            assert_ne!(
                palette.hover_bg, palette.bg,
                "variant {variant:?} should visually respond to hover"
            );
            assert_ne!(
                palette.active_bg, palette.bg,
                "variant {variant:?} should visually respond to press"
            );
            assert!(
                palette.active_shadows.is_empty(),
                "pressed variant {variant:?} clears resting elevation"
            );
        }
        assert!(ButtonVariant::Ghost.palette(theme).bg.is_transparent());
        assert!(ButtonVariant::Outline.palette(theme).bg.is_transparent());
        assert!(
            !ButtonVariant::Outline
                .palette(theme)
                .border
                .is_transparent()
        );
        assert_ne!(ButtonVariant::Primary.palette(theme).shadows, Vec::new());
        assert_ne!(ButtonVariant::Danger.palette(theme).shadows, Vec::new());
    }
}

//! Scoped surface context propagation for `--fc-content-*` and `--fc-btn-*`
//! semantics across GPUI's element tree.

use crate::{
    Theme, ThemeToken, Token,
    core::styling::{hover_overlay_opacity, mix, pressed_overlay_opacity, transparent_color},
};
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, Window,
};
use std::{cell::RefCell, rc::Rc};

/// Contextual text and neutral-button palette active inside a painted surface,
/// matching `--fc-content-*` and `--fc-btn-*` in `card.css` and `alert.css`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SurfaceContext {
    /// Primary foreground (`--fc-content-fg`).
    pub(crate) fg: Hsla,
    /// Muted foreground (`--fc-content-muted`).
    pub(crate) muted: Hsla,
    /// Subtle foreground (`--fc-color-text-subtle`, or feature/alert ink).
    pub(crate) subtle: Hsla,
    /// Link / accent foreground (`--fc-content-link`).
    pub(crate) accent: Hsla,
    /// Success foreground (`--fc-color-success-text`, or feature/alert ink).
    pub(crate) success: Hsla,
    /// Warning foreground (`--fc-color-warning-text`, or feature/alert ink).
    pub(crate) warning: Hsla,
    /// Danger foreground (`--fc-content-danger`).
    pub(crate) danger: Hsla,
    /// Override for `--fc-btn-ghost-bg-hover` (`None` = `initial`).
    pub(crate) btn_ghost_hover_bg: Option<Hsla>,
    /// Override for `--fc-btn-ghost-fg-hover` (`None` = `initial`).
    pub(crate) btn_ghost_hover_fg: Option<Hsla>,
    /// Override for `--fc-btn-ghost-bg-active` (`None` = `initial`).
    pub(crate) btn_ghost_active_bg: Option<Hsla>,
    /// Override for `--fc-btn-subtle-bg` (`None` = `initial`).
    pub(crate) btn_subtle_bg: Option<Hsla>,
    /// Override for `--fc-btn-subtle-bg-hover` (`None` = `initial`).
    pub(crate) btn_subtle_hover_bg: Option<Hsla>,
    /// Override for `--fc-btn-subtle-bg-active` (`None` = `initial`).
    pub(crate) btn_subtle_active_bg: Option<Hsla>,
    /// Override for `--fc-btn-subtle-fg` (`None` = `initial`).
    pub(crate) btn_subtle_fg: Option<Hsla>,
}

/// Resolved state colours for [`ButtonVariant::Ghost`](crate::components::button::ButtonVariant::Ghost).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GhostButtonColors {
    pub(crate) hover_surface: Hsla,
    pub(crate) hover_ink: Hsla,
    pub(crate) active_surface: Hsla,
    pub(crate) active_ink: Hsla,
    pub(crate) rest_ink: Hsla,
}

/// Resolved state colours for [`ButtonVariant::Subtle`](crate::components::button::ButtonVariant::Subtle).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SubtleButtonColors {
    pub(crate) surface: Hsla,
    pub(crate) ink: Hsla,
    pub(crate) hover_surface: Hsla,
    pub(crate) active_surface: Hsla,
}

impl SurfaceContext {
    /// Standard painted surface context matching `.fc-card` (`card.css:26-37`).
    #[must_use]
    pub(crate) fn default_for(theme: Theme) -> Self {
        Self {
            fg: theme.color(Token::ColorTextDefault),
            muted: theme.color(Token::ColorTextMuted),
            subtle: theme.color(Token::ColorTextSubtle),
            accent: theme.color(Token::ColorAccentText),
            success: theme.color(Token::ColorSuccessText),
            warning: theme.color(Token::ColorWarningText),
            danger: theme.color(Token::ColorDangerText),
            btn_ghost_hover_bg: None,
            btn_ghost_hover_fg: None,
            btn_ghost_active_bg: None,
            btn_subtle_bg: None,
            btn_subtle_hover_bg: None,
            btn_subtle_active_bg: None,
            btn_subtle_fg: None,
        }
    }

    /// Feature card context matching `.fc-card--feature` (`card.css:64-74`).
    #[must_use]
    pub(crate) fn feature(theme: Theme) -> Self {
        let base = Self::default_for(theme);
        let feature_fg = theme.theme_color(ThemeToken::ThemeFeatureFg);
        let default_ink = base.fg;
        Self {
            fg: feature_fg.unwrap_or(base.fg),
            muted: feature_fg.unwrap_or(base.muted),
            subtle: feature_fg.unwrap_or(base.subtle),
            accent: feature_fg.unwrap_or(base.accent),
            success: feature_fg.unwrap_or(base.success),
            warning: feature_fg.unwrap_or(base.warning),
            danger: feature_fg.unwrap_or(base.danger),
            btn_ghost_hover_bg: Some(theme.color(Token::ColorBgMuted)),
            btn_ghost_hover_fg: Some(default_ink),
            btn_ghost_active_bg: Some(theme.color(Token::ColorBgSubtle)),
            btn_subtle_bg: Some(theme.color(Token::ColorBgMuted)),
            btn_subtle_hover_bg: Some(theme.color(Token::ColorSubtleHoverBg)),
            btn_subtle_active_bg: Some(theme.color(Token::ColorBgSunken)),
            btn_subtle_fg: Some(default_ink),
        }
    }

    /// Alert surface context matching `.fc-alert` (`alert.css:32-42`).
    #[must_use]
    pub(crate) fn for_alert(fg: Hsla) -> Self {
        Self {
            fg,
            muted: fg,
            subtle: fg,
            accent: fg,
            success: fg,
            warning: fg,
            danger: fg,
            btn_ghost_hover_bg: None,
            btn_ghost_hover_fg: None,
            btn_ghost_active_bg: None,
            btn_subtle_bg: None,
            btn_subtle_hover_bg: None,
            btn_subtle_active_bg: None,
            btn_subtle_fg: None,
        }
    }

    /// Resolves rest, hover, and active colours for ghost buttons.
    #[must_use]
    pub(crate) fn ghost_button_colors(self, theme: Theme) -> GhostButtonColors {
        let clear = transparent_color();
        let hover_alpha = hover_overlay_opacity(theme);
        let pressed_alpha = pressed_overlay_opacity(theme);
        let rest_ink = self.fg;
        let hover_surface = self
            .btn_ghost_hover_bg
            .unwrap_or_else(|| mix(clear, rest_ink, hover_alpha));
        let hover_ink = self.btn_ghost_hover_fg.unwrap_or(rest_ink);
        let active_surface = self
            .btn_ghost_active_bg
            .unwrap_or_else(|| mix(clear, rest_ink, pressed_alpha));
        GhostButtonColors {
            hover_surface,
            hover_ink,
            active_surface,
            active_ink: hover_ink,
            rest_ink,
        }
    }

    /// Resolves rest, hover, and active colours for subtle buttons.
    #[must_use]
    pub(crate) fn subtle_button_colors(
        self,
        theme: Theme,
        active_overlay_scale: f32,
    ) -> SubtleButtonColors {
        let clear = transparent_color();
        let hover_alpha = hover_overlay_opacity(theme);
        let pressed_alpha = pressed_overlay_opacity(theme);
        let active_alpha = (pressed_alpha * active_overlay_scale).clamp(0.0, 1.0);
        let ink = self.btn_subtle_fg.unwrap_or(self.fg);
        let surface = self
            .btn_subtle_bg
            .unwrap_or_else(|| mix(clear, ink, hover_alpha));
        let hover_surface = self
            .btn_subtle_hover_bg
            .unwrap_or_else(|| mix(clear, ink, pressed_alpha));
        let active_surface = self
            .btn_subtle_active_bg
            .unwrap_or_else(|| mix(clear, ink, active_alpha));
        SubtleButtonColors {
            surface,
            ink,
            hover_surface,
            active_surface,
        }
    }
}

#[derive(Clone, Default)]
struct SurfaceContextStack(Rc<RefCell<Vec<SurfaceContext>>>);

impl Global for SurfaceContextStack {}

fn ensure_surface_stack(cx: &mut App) -> Rc<RefCell<Vec<SurfaceContext>>> {
    if let Some(stack) = cx.try_global::<SurfaceContextStack>() {
        return Rc::clone(&stack.0);
    }
    let stack = SurfaceContextStack::default();
    let handle = Rc::clone(&stack.0);
    cx.set_global(stack);
    handle
}

struct SurfacePopGuard {
    stack: Rc<RefCell<Vec<SurfaceContext>>>,
    pushed: bool,
}

impl Drop for SurfacePopGuard {
    fn drop(&mut self) {
        if self.pushed
            && let Ok(mut stack) = self.stack.try_borrow_mut()
        {
            stack.pop();
        }
    }
}

/// Returns the active [`SurfaceContext`] from the enclosing painted surface, or
/// [`SurfaceContext::default_for`] when rendering directly on the page canvas.
#[must_use]
pub(crate) fn active_surface(cx: &App, theme: Theme) -> SurfaceContext {
    cx.try_global::<SurfaceContextStack>()
        .and_then(|stack| stack.0.try_borrow().ok()?.last().copied())
        .unwrap_or_else(|| SurfaceContext::default_for(theme))
}

/// Transparent wrapper [`Element`] that scopes a [`SurfaceContext`] around
/// `child` during GPUI's `request_layout` and `prepaint` passes without adding
/// any layout box or accessibility node.
pub(crate) struct SurfaceScope {
    context: SurfaceContext,
    child: AnyElement,
}

impl SurfaceScope {
    /// Wraps `child` so descendant components read `context` when rendered.
    #[must_use]
    pub(crate) fn new(context: SurfaceContext, child: impl gpui::IntoElement) -> Self {
        Self {
            context,
            child: child.into_any_element(),
        }
    }

    fn push_guard(&self, cx: &mut App) -> SurfacePopGuard {
        let stack = ensure_surface_stack(cx);
        let pushed = if let Ok(mut entries) = stack.try_borrow_mut() {
            entries.push(self.context);
            true
        } else {
            false
        };
        SurfacePopGuard { stack, pushed }
    }
}

impl Element for SurfaceScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let _guard = self.push_guard(cx);
        let layout_id = self.child.request_layout(window, cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<gpui::Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let _guard = self.push_guard(cx);
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<gpui::Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(feature = "testing")]
#[derive(Clone, Default)]
pub(crate) struct ResolvedTextColorLog(pub(crate) Rc<RefCell<Vec<(ElementId, Hsla)>>>);

#[cfg(feature = "testing")]
impl Global for ResolvedTextColorLog {}

#[cfg(feature = "testing")]
pub(crate) fn record_resolved_text_color(cx: &mut App, id: &ElementId, color: Hsla) {
    let entries = if let Some(log) = cx.try_global::<ResolvedTextColorLog>() {
        Rc::clone(&log.0)
    } else {
        let log = ResolvedTextColorLog::default();
        let handle = Rc::clone(&log.0);
        cx.set_global(log);
        handle
    };
    if let Ok(mut list) = entries.try_borrow_mut() {
        if let Some((_, existing)) = list.iter_mut().find(|(entry_id, _)| entry_id == id) {
            *existing = color;
        } else {
            list.push((id.clone(), color));
        }
    }
}

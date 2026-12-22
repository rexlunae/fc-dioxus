//! Theme cascade resolution, reactive updates, and shared re-exports.
#![forbid(unsafe_code)]

use fc_tokens::BorderStyle;
use future_css_gpui::{
    AccessibleName, ActiveTheme, Alt, ClipMode, Clipped, Contrast, Design, Direction, EmptyName,
    HeadingLevel, IconName, Lifecycle, MessageRole, Orientation, Palette, Scheme, Theme,
    ThemeToken, Token,
};
use gpui::{
    BoxShadow, Context, FontWeight, IntoElement, Render, TestAppContext, Window, div, prelude::*,
    px, rems,
};
use std::{cell::Cell, rc::Rc, time::Duration};

struct ObservedThemeView {
    observed_design: Rc<Cell<Design>>,
}

impl Render for ObservedThemeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.fc_theme();
        self.observed_design.set(theme.design());
        div()
            .id("theme-probe")
            .role(gpui::Role::Region)
            .aria_label(theme.design().name())
            .child(theme.design().as_str())
    }
}

#[test]
fn theme_with_config_resolves_cascade_colors_shadows_and_borders() {
    let light = Theme::new(Scheme::Light);
    let helix_dark_rtl = Theme::with_config(
        Design::Helix,
        Palette::Helix,
        Scheme::Dark,
        Contrast::Standard,
        Direction::Rtl,
    );

    assert_eq!(helix_dark_rtl.design(), Design::Helix);
    assert_eq!(helix_dark_rtl.palette(), Palette::Helix);
    assert_eq!(helix_dark_rtl.scheme(), Scheme::Dark);
    assert_eq!(helix_dark_rtl.contrast(), Contrast::Standard);
    assert_eq!(helix_dark_rtl.direction(), Direction::Rtl);

    assert_ne!(
        helix_dark_rtl.color(Token::ColorAccentBg),
        light.color(Token::ColorAccentBg)
    );
    assert_ne!(
        helix_dark_rtl.shadows(Token::ShadowRaised),
        Vec::<BoxShadow>::new()
    );
    assert_ne!(
        helix_dark_rtl.theme_shadows(ThemeToken::CardShadow),
        Vec::<BoxShadow>::new()
    );

    let clarity = Theme::with_config(
        Design::Clarity,
        Palette::Default,
        Scheme::Light,
        Contrast::Standard,
        Direction::Ltr,
    );
    assert_eq!(
        clarity.shadows(Token::ShadowRaised),
        Vec::<BoxShadow>::new()
    );
    assert_eq!(
        clarity.theme_shadows(ThemeToken::CardShadow),
        Vec::<BoxShadow>::new()
    );
    assert_ne!(
        clarity.theme_length(ThemeToken::BorderWidthControl),
        light.theme_length(ThemeToken::BorderWidthControl)
    );

    let blueprint = Theme::with_config(
        Design::Blueprint,
        Palette::Blue,
        Scheme::Light,
        Contrast::Standard,
        Direction::Ltr,
    );
    assert_eq!(
        blueprint.theme_border_style(ThemeToken::CardBorderStyle),
        Some(BorderStyle::Dashed)
    );
    assert_eq!(
        light.theme_border_style(ThemeToken::CardBorderStyle),
        Some(BorderStyle::Solid)
    );

    let helix_high_contrast = Theme::with_config(
        Design::Helix,
        Palette::Helix,
        Scheme::Dark,
        Contrast::High,
        Direction::Ltr,
    );
    assert_ne!(
        helix_high_contrast.color(Token::ColorBgCanvas),
        helix_dark_rtl.color(Token::ColorBgCanvas)
    );
    assert_eq!(
        helix_high_contrast.length(Token::BorderWidthThin),
        Some(px(1.0).into())
    );
}

#[test]
fn theme_resolves_typography_lengths_gradients_and_durations() {
    let light = Theme::new(Scheme::Light);
    let helix_dark = Theme::with_config(
        Design::Helix,
        Palette::Helix,
        Scheme::Dark,
        Contrast::Standard,
        Direction::Ltr,
    );
    let editorial = Theme::with_config(
        Design::Editorial,
        Palette::Ink,
        Scheme::Light,
        Contrast::Standard,
        Direction::Ltr,
    );

    assert_eq!(
        helix_dark.font_weight(Token::FontWeightSemibold),
        FontWeight::SEMIBOLD
    );
    assert_eq!(
        helix_dark.font_weight(Token::ColorAccentBg),
        FontWeight::NORMAL
    );

    assert!(light.font_family(Token::FontFamilySans).is_some());
    assert!(light.font_family(Token::FontFamilyMono).is_some());
    assert_ne!(
        editorial.font_family(Token::FontFamilySans),
        light.font_family(Token::FontFamilySans)
    );
    assert_eq!(light.font_family(Token::ColorAccentBg), None);

    assert_eq!(light.number(Token::OpacityDisabled), Some(0.55));
    assert_eq!(light.number(Token::ColorAccentBg), None);

    assert_eq!(
        light.em_length(Token::TrackingWide, Token::FontSizeMd),
        Some(rems(0.04).into())
    );
    assert_eq!(
        light.em_length(Token::TrackingTight, Token::FontSizeLg),
        Some(rems(-0.01 * 1.125).into())
    );
    assert_eq!(
        light.em_length(Token::Space2, Token::FontSizeMd),
        Some(rems(0.5).into())
    );
    assert_eq!(light.em_length(Token::SizeMeasure, Token::FontSizeMd), None);

    assert!(helix_dark.theme_color(ThemeToken::CardBg).is_some());
    assert_eq!(helix_dark.theme_color(ThemeToken::ThemeFeatureImage), None);
    assert!(helix_dark.gradient(ThemeToken::ThemeFeatureImage).is_some());
    assert_eq!(light.gradient(ThemeToken::ThemeFeatureImage), None);

    assert_eq!(
        helix_dark.duration(Token::DurationFast),
        Some(Duration::from_millis(120))
    );
}

#[gpui::test]
fn install_with_and_setters_update_theme_reactively(cx: &mut TestAppContext) {
    let observed_design = Rc::new(Cell::new(Design::Future));
    let notifications = Rc::new(Cell::new(0_usize));

    cx.update(|cx| {
        Theme::install_with(
            cx,
            Theme::with_config(
                Design::Future,
                Palette::Default,
                Scheme::Light,
                Contrast::Standard,
                Direction::Ltr,
            ),
        );
    });

    let view_design = observed_design.clone();
    let view_notifications = notifications.clone();
    let (_view, cx) = cx.add_window_view(|_window, cx| {
        let count = view_notifications.clone();
        cx.observe_global::<Theme>(move |_view, cx| {
            count.set(count.get() + 1);
            cx.notify();
        })
        .detach();
        ObservedThemeView {
            observed_design: view_design,
        }
    });
    cx.run_until_parked();
    assert_eq!(observed_design.get(), Design::Future);
    assert_eq!(notifications.get(), 0);

    cx.update(|_window, cx| Theme::set_design(cx, Design::Helix));
    cx.run_until_parked();
    assert_eq!(cx.read(ActiveTheme::fc_theme).design(), Design::Helix);
    assert_eq!(observed_design.get(), Design::Helix);
    assert_eq!(notifications.get(), 1);

    cx.update(|_window, cx| {
        Theme::set_palette(cx, Palette::Helix);
        Theme::set_scheme(cx, Scheme::Dark);
        Theme::set_contrast(cx, Contrast::High);
        Theme::set_direction(cx, Direction::Rtl);
    });
    cx.run_until_parked();
    let updated = cx.read(ActiveTheme::fc_theme);
    assert_eq!(
        updated,
        Theme::with_config(
            Design::Helix,
            Palette::Helix,
            Scheme::Dark,
            Contrast::High,
            Direction::Rtl,
        )
    );
    assert!(notifications.get() >= 2);
}

#[test]
fn root_reexports_shared_vocabulary() {
    let parsed = AccessibleName::try_from(" Close ");
    assert_eq!(parsed.as_ref().map(AccessibleName::as_str), Ok("Close"));
    assert_eq!(EmptyName.to_string(), "accessible names must contain text");
    if let Ok(name) = parsed {
        let alt = Alt::Text(name);
        assert!(matches!(alt, Alt::Text(_)));
    }
    let clipped = Clipped::lines("hello", 2);
    assert_eq!(clipped.mode(), ClipMode::Lines(2));
    assert_eq!(HeadingLevel::default(), HeadingLevel::H3);
    assert!(Lifecycle::Complete.is_settled());
    assert_eq!(MessageRole::Assistant.as_str(), "assistant");
    assert_eq!(Orientation::default(), Orientation::Horizontal);
    assert_ne!(IconName::ArrowEnd.path(), "");
}

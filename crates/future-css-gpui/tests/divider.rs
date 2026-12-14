//! Divider exposes the same semantics as fc-dioxus's: a separator with an orientation.
#![forbid(unsafe_code)]

use future_css_gpui::{
    Scheme, Theme,
    components::{Divider, Orientation},
    testing::a11y_snapshot,
};
use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};

struct Fixture;

impl Render for Fixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(Divider::new("horizontal"))
            .child(Divider::new("vertical").orientation(Orientation::Vertical))
    }
}

#[gpui::test]
fn dividers_are_separators_with_an_orientation(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, cx) = cx.add_window_view(|_, _| Fixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let summary: Vec<_> = tree
        .iter()
        .map(|node| (node.role.as_str(), node.properties.clone()))
        .collect();
    assert_eq!(
        summary,
        [
            ("Splitter", vec!["orientation=Horizontal".to_owned()]),
            ("Splitter", vec!["orientation=Vertical".to_owned()]),
        ]
    );
}

#[test]
fn theme_maps_tokens_to_gpui_values() {
    use future_css_gpui::Token;
    let light = Theme::new(Scheme::Light);
    let dark = Theme::new(Scheme::Dark);
    assert_ne!(
        light.color(Token::ColorBorderSubtle),
        dark.color(Token::ColorBorderSubtle)
    );
    assert_eq!(light.color(Token::Space2), gpui::transparent_black());
    assert_eq!(light.length(Token::Space2), Some(gpui::rems(0.5).into()));
    assert_eq!(light.length(Token::ColorAccentBg), None);
    assert_eq!(
        light.duration(Token::DurationFast),
        Some(std::time::Duration::from_millis(120))
    );
}

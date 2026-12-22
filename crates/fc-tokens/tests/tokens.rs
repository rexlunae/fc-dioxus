//! Generated tables must have an entry for every enum variant.
#![forbid(unsafe_code)]

use fc_tokens::{
    BorderStyle, Contrast, Design, IconName, LinearGradient, Palette, Rgba, Scheme, ThemeToken,
    Token, Value,
};

#[test]
fn every_token_has_a_unique_name_and_both_scheme_values() {
    let mut names = std::collections::BTreeSet::new();
    for token in Token::ALL {
        assert!(token.name().starts_with("--fc-"));
        assert!(names.insert(token.name()), "duplicate token name");
        assert_eq!(token.css_var(), format!("var({})", token.name()));
        assert!(!token.value(Scheme::Light).is_empty());
        assert!(!token.value(Scheme::Dark).is_empty());
    }
    assert!(!names.is_empty());
}

#[test]
fn every_token_resolves_to_concrete_typed_data() {
    use fc_tokens::Value;
    for token in Token::ALL {
        for scheme in [Scheme::Light, Scheme::Dark] {
            assert!(
                !matches!(token.resolve(scheme), Value::Alias(_)),
                "{} does not resolve",
                token.name()
            );
        }
    }
}

#[test]
fn typed_values_match_their_css_text() {
    use fc_tokens::{Easing, Length, Rgba, Value};
    assert_eq!(
        Token::ColorAccentBg.typed(Scheme::Light),
        Value::Color(Rgba {
            r: 0x00,
            g: 0x63,
            b: 0xd7,
            a: 1.0
        })
    );
    assert_eq!(Token::ColorAccentBg.value(Scheme::Light), "#0063d7");
    assert_eq!(
        Token::FontSize2xl.typed(Scheme::Light),
        Value::Length(Length::Rem(1.5))
    );
    assert_eq!(
        Token::EasingAccelerate.typed(Scheme::Dark),
        Value::Easing(Easing::CubicBezier([0.3, 0.0, 1.0, 1.0]))
    );
    assert_eq!(
        Token::TypeBodySmallTracking.typed(Scheme::Light),
        Value::Alias(Token::TrackingNormal)
    );
    assert_eq!(
        Token::TypeBodySmallTracking.resolve(Scheme::Light),
        Token::TrackingNormal.typed(Scheme::Light)
    );
}

#[test]
fn designs_and_palettes_match_expected_catalog() {
    assert_eq!(Design::ALL.len(), 21);
    assert_eq!(Design::Helix.palette(), Palette::Helix);
    assert_eq!(Design::Future.palette(), Palette::Default);
    assert!(!Palette::ALL.is_empty());
}

#[test]
fn resolve_in_applies_cascade_and_resolves_core_colors() {
    let helix = Token::ColorAccentBg.resolve_in(
        Design::Helix,
        Palette::Helix,
        Scheme::Dark,
        Contrast::Standard,
    );
    let future = Token::ColorAccentBg.resolve_in(
        Design::Future,
        Palette::Default,
        Scheme::Dark,
        Contrast::Standard,
    );
    assert_ne!(helix, future);

    for design in Design::ALL {
        for palette in [Palette::Default, design.palette()] {
            for scheme in [Scheme::Light, Scheme::Dark] {
                for contrast in [Contrast::Standard, Contrast::High] {
                    for token in [
                        Token::ColorBgCanvas,
                        Token::ColorBgSurface,
                        Token::ColorTextDefault,
                        Token::ColorAccentBg,
                    ] {
                        let resolved = token.resolve_in(*design, palette, scheme, contrast);
                        assert!(
                            matches!(resolved, Value::Color(c) if c.a > 0.0),
                            "{} resolved to {resolved:?} in ({design:?}, {palette:?}, {scheme:?}, {contrast:?})",
                            token.name()
                        );
                    }
                }
            }
        }
    }

    assert_eq!(
        Token::ColorBgCanvas.resolve_in(
            Design::Helix,
            Palette::Helix,
            Scheme::Dark,
            Contrast::High,
        ),
        Value::Color(Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 1.0,
        })
    );
    assert_eq!(
        Token::ColorBgCanvas.resolve_in(
            Design::Helix,
            Palette::Helix,
            Scheme::Light,
            Contrast::High,
        ),
        Value::Color(Rgba {
            r: 255,
            g: 255,
            b: 255,
            a: 1.0,
        })
    );
    assert_eq!(
        Token::ShadowRaised.resolve_in(
            Design::Clarity,
            Palette::Default,
            Scheme::Light,
            Contrast::Standard,
        ),
        Value::None
    );
    assert!(matches!(
        Token::ShadowRaised.resolve_in(
            Design::Solar,
            Palette::Amber,
            Scheme::Light,
            Contrast::High,
        ),
        Value::Shadows(layers) if matches!(
            layers.first().map(|s| s.color),
            Some(Rgba { r: 0, g: 0, b: 0, .. })
        )
    ));
}

#[test]
fn theme_tokens_resolve_across_themes() {
    assert!(!ThemeToken::ALL.is_empty());
    assert!(matches!(
        ThemeToken::CardBg.resolve(
            Design::Helix,
            Palette::Helix,
            Scheme::Dark,
            Contrast::Standard,
        ),
        Some(Value::Color(_))
    ));
    assert!(matches!(
        ThemeToken::ThemeFeatureImage.resolve(
            Design::Helix,
            Palette::Helix,
            Scheme::Dark,
            Contrast::Standard,
        ),
        Some(Value::Gradient(LinearGradient { .. }))
    ));
    assert!(matches!(
        ThemeToken::ThemeFeatureImage.resolve(
            Design::Candy,
            Palette::Rose,
            Scheme::Light,
            Contrast::Standard,
        ),
        Some(Value::Gradient(LinearGradient { .. }))
    ));
    assert_eq!(
        ThemeToken::ThemeFeatureImage.resolve(
            Design::Future,
            Palette::Default,
            Scheme::Light,
            Contrast::Standard,
        ),
        Some(Value::None)
    );
    assert_eq!(
        ThemeToken::CardShadow.resolve(
            Design::Clarity,
            Palette::Default,
            Scheme::Light,
            Contrast::Standard,
        ),
        Some(Value::None)
    );
    assert!(matches!(
        ThemeToken::CardShadow.resolve(
            Design::Helix,
            Palette::Helix,
            Scheme::Dark,
            Contrast::Standard,
        ),
        Some(Value::Shadows(layers)) if !layers.is_empty()
    ));
    assert_eq!(
        ThemeToken::CardBorderStyle.resolve(
            Design::Blueprint,
            Palette::Blue,
            Scheme::Light,
            Contrast::Standard,
        ),
        Some(Value::BorderStyle(BorderStyle::Dashed))
    );
    assert_eq!(
        ThemeToken::CardBorderStyle.resolve(
            Design::Future,
            Palette::Default,
            Scheme::Light,
            Contrast::Standard,
        ),
        Some(Value::BorderStyle(BorderStyle::Solid))
    );

    for design in Design::ALL {
        for scheme in [Scheme::Light, Scheme::Dark] {
            for contrast in Contrast::ALL {
                for token in ThemeToken::ALL {
                    let resolved = token.resolve(*design, design.palette(), scheme, *contrast);
                    assert!(
                        resolved.is_some() && !matches!(resolved, Some(Value::Alias(_))),
                        "{} did not resolve concretely in ({design:?}, {scheme:?}, {contrast:?})",
                        token.name()
                    );
                }
            }
        }
    }
}

#[test]
fn icons_are_exposed_with_paths_and_mirror_flags() {
    assert!(!IconName::ALL.is_empty());
    assert!(!IconName::Copy.path().is_empty());
    assert!(!IconName::Copy.mirrored());
    assert!(IconName::ArrowEnd.mirrored());
    assert!(IconName::ArrowStart.mirrored());
    for icon in IconName::ALL {
        assert_eq!(IconName::from_name(icon.as_str()), Some(*icon));
    }
}

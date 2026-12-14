//! Generated tables must have an entry for every enum variant.
#![forbid(unsafe_code)]

use fc_tokens::{Scheme, Token};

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

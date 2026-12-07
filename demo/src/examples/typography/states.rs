use fc_dioxus::prelude::*;

// example:start
/// Type roles, text tones, and the text utilities, on a page and on a feature card.
#[component]
pub fn States() -> Element {
    rsx! {
        Stack {
            for role in TypeRole::ALL.iter().copied() {
                Text { type_role: Some(role), "{role:?}" }
            }
            Text { overline: true, tone: TextTone::Muted, "Permissions" }
            Text { tone: TextTone::Default, "Default text" }
            Text { tone: TextTone::Muted, "Muted text" }
            Text { tone: TextTone::Accent, "Accent text" }
            Text { tone: TextTone::Danger, "Danger text" }
            Text { tag: HtmlTag::Code, mono: true, break_anywhere: true, select_all: true, "JBSWY3DPEHPK3PXP" }
            Text { mono: true, tabular: true, "1,024 tokens" }
            Text { prewrap: true, break_anywhere: true, "Preserved\n  white space and a/very/long/path/without/any/break/opportunities" }
            Card { variant: CardVariant::Feature,
                CardBody {
                    Text { overline: true, tone: TextTone::Muted, "On a feature card" }
                    Text { tone: TextTone::Muted, "Muted text follows the card's own colours." }
                    Text { tone: TextTone::Accent, "Accent text follows them too." }
                    Text { tone: TextTone::Danger, "So does danger text." }
                }
            }
            for utility in [Utility::TextStart, Utility::TextCenter, Utility::TextEnd] {
                Text { utilities: vec![utility], "Aligned {utility:?}" }
            }
            Text { tag: HtmlTag::Span, utilities: vec![Utility::Bidi], "feature/new-composer" }
            div { class: utility_classes(&[Utility::BgCanvas, Utility::P2, Utility::M0]), "Canvas" }
            div { class: utility_classes(&[Utility::BgSurface, Utility::ShadowRaised, Utility::P6, Utility::Mt4, Utility::Mb4]), "Raised surface" }
            div { class: utility_classes(&[Utility::Px4, Utility::Py2, Utility::P0, Utility::ScrollSmooth]), "Spacing" }
            // 100vw counts a classic scrollbar, so contain the escape (future-css#69).
            ScrollX { label: name!("Full-bleed band"), div { class: utility_classes(&[Utility::FullBleed]), "Full bleed" } }
            div { class: utility_classes(&[Utility::Hidden]), "Hidden from everyone" }
        }
    }
}

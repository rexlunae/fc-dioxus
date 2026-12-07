//! Every shipped component has a live source example and a fixture entry.
#![forbid(unsafe_code)]

use fc_a11y::{Audit, Document};
use fc_demo::{Demo, DemoOptions, COMPONENTS, COMPONENT_EXAMPLES, DIVIDER_EXAMPLES};
use fc_dioxus::prelude::*;

fn page(fixtures: bool) -> String {
    dioxus_ssr::render_element(
        rsx! { Demo { options: DemoOptions { fixtures, ..DemoOptions::default() }, stylesheets: Stylesheets::External } },
    )
}

#[test]
fn every_public_component_is_registered_and_shown() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/fc-dioxus/src");
    let mut paths = vec![root.join("theme.rs")];
    for entry in std::fs::read_dir(root.join("components"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            paths.push(path);
        }
    }
    for path in paths {
        let source = std::fs::read_to_string(path)?;
        for segment in source.split("#[component]").skip(1) {
            if let Some(name) = segment
                .trim_start()
                .strip_prefix("pub fn ")
                .and_then(|s| s.split('(').next())
            {
                assert!(
                    COMPONENTS.iter().any(|(component, _)| *component == name),
                    "public component {name} has no demo registration"
                );
            }
        }
    }
    let showcase = Document::parse(&page(false));
    let fixture = Document::parse(&page(true));
    for (_, section) in COMPONENTS {
        assert!(
            showcase
                .nodes
                .iter()
                .any(|node| node.attr("data-showcase") == Some(section)),
            "missing showcase {section}"
        );
        assert!(
            fixture
                .nodes
                .iter()
                .any(|node| node.attr("data-fixture") == Some(section)),
            "missing fixture {section}"
        );
    }
    for example in DIVIDER_EXAMPLES.iter().chain(COMPONENT_EXAMPLES) {
        assert!(example.source.contains("// example:start"));
        assert!(example.source.contains("#[component]"));
        let rendered = dioxus_ssr::render_element((example.render)());
        assert!(rendered.contains("fc-"));
        assert_eq!(Audit.run(&Document::parse(&rendered)).errors(), 0);
    }
    Ok(())
}

#[test]
fn both_pages_pass_all_implemented_static_rules() {
    for fixtures in [false, true] {
        let report = Audit.run(&Document::parse(&page(fixtures)));
        assert_eq!(report.errors(), 0, "{:#?}", report.findings);
    }
}

#[test]
fn query_inputs_select_only_known_theme_and_direction_values() {
    let options = DemoOptions::from_query("?fixtures=true&theme=dark&dir=rtl");
    assert_eq!(
        options,
        DemoOptions {
            fixtures: true,
            theme: Theme::Dark,
            direction: Direction::Rtl,
            design: Design::Helix,
            palette: None,
        }
    );
    assert_eq!(
        DemoOptions::from_query("?design=ocean&palette=rose").palette,
        Some(Palette::Rose)
    );
    assert_eq!(DemoOptions::from_query("?palette=nope").palette, None);
    assert_eq!(
        DemoOptions::from_query("?theme=garbage&dir=sideways&token=secret"),
        DemoOptions::default()
    );
}

#[test]
fn stock_preset_values_match_the_entire_upstream_vocabulary() {
    let css = include_str!("../../crates/fc-dioxus/assets/themes.css");
    let names: std::collections::BTreeSet<_> = css
        .split("[data-fc-design=\"")
        .skip(1)
        .filter_map(|part| part.split_once('"').map(|(name, _)| name))
        .collect();
    let supported: std::collections::BTreeSet<_> =
        Design::ALL.iter().map(|preset| preset.as_str()).collect();
    assert_eq!(names, supported);
    for preset in Design::ALL {
        let query = format!("?design={}", preset.as_str());
        assert_eq!(DemoOptions::from_query(&query).design, *preset);
    }
}

#[test]
fn text_keeps_role_for_the_aria_attribute() {
    let html = dioxus_ssr::render_element(rsx! {
        Text { type_role: Some(TypeRole::Title), role: "status", tone: TextTone::Muted, "Saved" }
    });
    assert!(html.contains(r#"role="status""#), "{html}");
    assert!(html.contains(TypeRole::Title.class()), "{html}");
    assert!(html.contains("fc-u-text-muted"), "{html}");
}

#[test]
fn looks_match_the_components_they_stand_in_for() {
    let button = dioxus_ssr::render_element(rsx! {
        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, icon_label: AccessibleName::try_from("Attach").ok(), "+" }
    });
    let look = ButtonLook {
        variant: ButtonVariant::Ghost,
        size: ButtonSize::Sm,
        icon_only: true,
    }
    .class();
    assert!(
        button.contains(&format!(r#"class="{look}""#)),
        "{look} vs {button}"
    );
    let input = dioxus_ssr::render_element(rsx! {
        Input { size: InputSize::Sm, variant: InputVariant::Filled }
    });
    let look = InputLook {
        size: InputSize::Sm,
        variant: InputVariant::Filled,
    }
    .class();
    assert!(
        input.contains(&format!(r#"class="{look}""#)),
        "{look} vs {input}"
    );
}

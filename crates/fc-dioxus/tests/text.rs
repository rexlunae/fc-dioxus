//! Text keeps its element's meaning while a type role sets its look.
#![forbid(unsafe_code)]

use fc_dioxus::prelude::*;

fn render(element: Element) -> String {
    dioxus_ssr::render_element(rsx! { FutureCss { stylesheets: Stylesheets::External, {element} } })
}

/// A heading keeps its rank in the outline while a type role gives it a smaller look.
#[test]
fn text_renders_a_heading_rank_with_another_type_role() {
    for (tag, element) in [
        (HtmlTag::H1, "h1"),
        (HtmlTag::H2, "h2"),
        (HtmlTag::H3, "h3"),
        (HtmlTag::H4, "h4"),
        (HtmlTag::H5, "h5"),
        (HtmlTag::H6, "h6"),
    ] {
        let html =
            render(rsx! { Text { tag, type_role: Some(TypeRole::Label), "Project instructions" } });
        assert!(
            html.contains(&format!(
                r#"<{element} class="fc-type-label">Project instructions</{element}>"#
            )),
            "{html}"
        );
    }
}

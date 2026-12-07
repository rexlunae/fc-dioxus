use fc_dioxus::prelude::*;

// example:start
/// Every layout primitive, with each gap, alignment and width modifier.
#[component]
pub fn States() -> Element {
    rsx! {
        Stack {
            Stack { gap: StackGap::S2, tag: HtmlTag::Ul,
                li { "A stack" } li { "spaces its children" } li { "on the block axis" }
            }
            for gap in [StackGap::S0, StackGap::S1, StackGap::S3, StackGap::S4, StackGap::S6, StackGap::S8] {
                Stack { gap, inline: true, span { "Inline stack" } span { "{gap:?}" } }
            }
            Cluster { justify: ClusterJustify::Between,
                Text { tag: HtmlTag::Span, "Start" } Text { tag: HtmlTag::Span, tone: TextTone::Muted, "End" }
            }
            for gap in [ClusterGap::S0, ClusterGap::S1, ClusterGap::S2, ClusterGap::S3, ClusterGap::S4, ClusterGap::S6] {
                Cluster { gap, span { "Cluster" } span { "{gap:?}" } }
            }
            for justify in [ClusterJustify::Center, ClusterJustify::End] {
                Cluster { justify, span { "Placed" } span { "{justify:?}" } }
            }
            for align in [ClusterAlign::Top, ClusterAlign::Stretch] {
                Cluster { align, span { "Aligned" } span { "{align:?}" } }
            }
            h3 { Cluster { gap: ClusterGap::S2, inline: true, tag: HtmlTag::Span,
                Icon { name: IconName::Info, size: IconSize::Sm } "An icon and its label"
            } }
            GridAuto { Card { CardBody { "Auto grid" } } Card { CardBody { "follows" } } Card { CardBody { "the width" } } }
            for gap in [GridAutoGap::S0, GridAutoGap::S2, GridAutoGap::S4, GridAutoGap::S6] {
                GridAuto { gap, span { "Grid gap" } span { "{gap:?}" } }
            }
            for min in [GridAutoMin::Dense, GridAutoMin::Wide] {
                GridAuto { min, span { "Cell minimum" } span { "{min:?}" } }
            }
            Center { utilities: vec![Utility::BgSubtle, Utility::P4], "Centred" }
            for width in [ContainerWidth::Default, ContainerWidth::Narrow, ContainerWidth::Wide] {
                Container { width, Text { "Container {width:?}" } }
            }
            Sidebar {
                Text { tone: TextTone::Muted, "Side column" }
                SidebarMain { Text { "Main column takes the remaining space." } }
            }
            ScrollX { label: name!("Scrolling tags"), Badge { "One" } Badge { "Two" } Badge { "Three" } }
            ScrollX { label: name!("Scrolling tags, no scrollbar"), hide_scrollbar: true, Badge { "One" } Badge { "Two" } }
            Truncate { text: Clipped::lines("A long single line that the CSS cuts with an ellipsis when it no longer fits", 1) }
            Clamp { text: "Two lines at most. ".repeat(12) }
            Clamp { lines: ClampLines::Three, text: "Three lines at most. ".repeat(12) }
        }
    }
}

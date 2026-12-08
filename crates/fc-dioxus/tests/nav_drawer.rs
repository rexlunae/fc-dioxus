//! A frame's own sidebar brings the scrim a narrow frame lays under it as a drawer.
use dioxus::prelude::*;
use fc_dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn the_frames_own_sidebar_brings_a_scrim_just_before_it() {
    fn app() -> Element {
        rsx! { AppFrame {
            NavSidebar { label: name!("Main"), title: rsx! { "Workspace" },
                NavList { NavLink { label: "Projects", href: "#projects" } }
            }
            AppMain { "Page" }
        } }
    }
    let html = render(app);
    let scrim = html.find("class=\"fc-app__scrim\"");
    let nav = html.find("<nav");
    assert!(
        scrim.is_some() && nav.is_some(),
        "a frame's own sidebar brings a scrim: {html}"
    );
    let (Some(scrim), Some(nav)) = (scrim, nav) else {
        return;
    };
    assert!(
        scrim < nav,
        "the scrim comes just before the sidebar: {html}"
    );
    assert_eq!(html.matches("fc-app__scrim").count(), 1, "{html}");
    let tag = &html[html[..scrim].rfind('<').unwrap_or(0)..nav];
    assert!(
        tag.contains("aria-hidden=\"true\""),
        "the scrim is hidden from assistive technology: {tag}"
    );
}

#[test]
fn a_second_navigation_or_a_fixed_sidebar_brings_none() {
    fn columns() -> Element {
        rsx! { AppFrame {
            AppMain { AppView { AppColumns {
                NavSidebar { label: name!("Settings pages"), collapsible: false, title: rsx! { "Settings" },
                    NavList { NavLink { label: "General", href: "#general" } }
                }
                AppMain { "Page" }
            } } }
        } }
    }
    fn fixed() -> Element {
        rsx! { AppFrame {
            NavSidebar { label: name!("Main"), collapsible: false, title: rsx! { "Workspace" },
                NavList { NavLink { label: "Projects", href: "#projects" } }
            }
            AppMain { "Page" }
        } }
    }
    fn alone() -> Element {
        rsx! { NavSidebar { label: name!("Main"), title: rsx! { "Workspace" },
            NavList { NavLink { label: "Projects", href: "#projects" } }
        } }
    }
    for (name, app) in [
        ("columns", columns as fn() -> Element),
        ("fixed", fixed),
        ("alone", alone),
    ] {
        let html = render(app);
        assert!(!html.contains("fc-app__scrim"), "{name}: {html}");
    }
}

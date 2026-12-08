//! A frame's own sidebar brings the scrim a narrow frame lays under it as a drawer,
//! once mounted; the browser suite covers the mounted sidebar.
use dioxus::prelude::*;
use fc_dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn server_rendered_markup_keeps_the_sidebar_beside_the_page() {
    // The scrim opts the frame into the drawer, and only a mounted sidebar can close
    // one, so markup rendered before the app is live has none. The browser suite
    // checks the scrim a mounted sidebar brings.
    fn app() -> Element {
        rsx! { AppFrame {
            NavSidebar { label: name!("Main"), title: rsx! { "Workspace" },
                NavList { NavLink { label: "Projects", href: "#projects" } }
            }
            AppMain { "Page" }
        } }
    }
    let html = render(app);
    assert!(html.contains("<nav"), "{html}");
    assert!(!html.contains("fc-app__scrim"), "{html}");
}

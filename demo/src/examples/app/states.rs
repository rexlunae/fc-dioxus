use fc_dioxus::prelude::*;

// example:start
/// A destination in the sidebar that is not a `NavLink`: choosing it closes the
/// sidebar when it is a drawer, as a `NavLink` does. In the rail the dot alone says
/// it, named in words; with room, the words show.
#[component]
fn SyncStatus() -> Element {
    let dismiss = use_nav_dismiss();
    let rail = use_nav_rail();
    rsx! {
        LinkButton { href: "#app", size: ButtonSize::Sm, variant: ButtonVariant::Ghost,
            aria_label: rail.then_some("Synced"), title: rail.then_some("Synced"),
            onclick: move |_| dismiss(()),
            Badge { tone: BadgeTone::Success, dot: true, if !rail { "Synced" } }
        }
    }
}

/// A frame with navigation, a banner and a page; a page whose body is a split with a
/// details pane; and a fixed pane beside a plain column. Each frame is given a height
/// here, where an application's frame takes the viewport's.
#[component]
pub fn States() -> Element {
    const STACK: Bem = Bem::new("fc-stack");
    let icon = || rsx! { NavIcon { path { d: "M3 4h14v9H8l-4 3v-3H3z" } } };
    rsx! {
        div { class: STACK.block(),
            AppFrame { block_size: "20rem",
                NavSidebar { label: name!("Frame fixture"), default_expanded: false, compact: true, title: rsx! { "Workspace" },
                    NavList {
                        NavLink { label: "Projects", href: "#app", current: NavCurrent::Page, icon: icon() }
                        NavLink { label: "Activity", href: "#app", icon: icon() }
                    }
                }
                AppMain {
                    Alert { tone: AlertTone::Warning, urgency: Urgency::Polite, "Offline. Changes are kept here." }
                    AppView { tag: HtmlTag::Div,
                        Page { title: Clipped::full("Projects"), accent: true,
                            mark: rsx! { Icon { name: IconName::Folder, size: IconSize::Sm } },
                            detail: rsx! { "3 open" },
                            nav: rsx! {
                                IconButton { icon: IconName::ChevronStart, label: name!("Back"), variant: ButtonVariant::Ghost, size: ButtonSize::Sm }
                                IconButton { icon: IconName::ChevronEnd, label: name!("Forward"), variant: ButtonVariant::Ghost, size: ButtonSize::Sm, availability: Availability::Disabled }
                            },
                            actions: rsx! { Button { variant: ButtonVariant::Primary, size: ButtonSize::Sm, "New" } },
                            PageContent {
                                PageLead { "Everything the workspace is building, newest first." }
                                Card { CardBody { "The body scrolls under the bar; the frame itself never does." } }
                                Card { CardBody { "A second section, far enough down to need the scroll." } }
                                Card { CardBody { "A third section." } }
                            }
                        }
                    }
                }
            }
            AppFrame { block_size: "20rem",
                AppMain {
                    Page { fill: true,
                        title: Clipped::lines("A conversation whose first message was long enough to outgrow any title bar", 1),
                        mark: rsx! { Icon { name: IconName::File, size: IconSize::Sm } },
                        actions: rsx! { Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, "Details" } },
                        Split { label: name!("Document"), fill: true, default_value: 60.0, min: 30.0, max: 80.0,
                            primary: rsx! { "A filling body hands its whole area to one layout." },
                            secondary: rsx! {
                                Pane { title: "Details", side: PaneSide::End,
                                    actions: rsx! { IconButton { icon: IconName::Close, label: name!("Close details"), variant: ButtonVariant::Ghost, size: ButtonSize::Sm } },
                                    PaneBody { "An end pane." }
                                }
                            },
                        }
                    }
                }
            }
            AppFrame { block_size: "20rem",
                AppColumns {
                    Pane { title: "Conversations", fixed: true,
                        actions: rsx! { IconButton { icon: IconName::Plus, label: name!("New conversation"), variant: ButtonVariant::Ghost, size: ButtonSize::Sm } },
                        tools: rsx! { Input { aria_label: "Search conversations", r#type: InputType::Search, size: InputSize::Sm, placeholder: "Search" } },
                        PaneBody {
                            List {
                                ListItem { headline: rsx! { "Release notes" }, action: ListAction::Link("#app".into()), current: true }
                                ListItem { headline: rsx! { "Flaky test" }, action: ListAction::Link("#app".into()) }
                                ListItem { headline: rsx! { "Migration plan" }, action: ListAction::Link("#app".into()) }
                                ListItem { headline: rsx! { "Onboarding" }, action: ListAction::Link("#app".into()) }
                                ListItem { headline: rsx! { "Budget review" }, action: ListAction::Link("#app".into()) }
                            }
                        }
                    }
                    AppMain {
                        Pane { title: "Release notes", plain: true, compact: true, tag: HtmlTag::Section,
                            PaneBody { "A plain pane is a column of the content itself, under a compact label." }
                        }
                    }
                }
            }
            AppFrame { block_size: "12rem",
                NavSidebar { label: name!("Status fixture"), default_expanded: false, compact: true, title: rsx! { "Workspace" },
                    SyncStatus {}
                    NavList {
                        NavLink { label: "Projects", href: "#app", current: NavCurrent::Page, icon: icon() }
                    }
                }
                AppMain {
                    Page { title: Clipped::full("Status"),
                        PageContent { "Choosing the status in a drawer closes it, as a link does." }
                    }
                }
            }
        }
    }
}

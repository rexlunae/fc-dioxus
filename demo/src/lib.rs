//! The same compiled examples feed the showcase, fixture page, and parity tests.
#![forbid(unsafe_code)]

use fc_dioxus::{
    core::{
        assets,
        platform::{self, DomBridge},
    },
    prelude::*,
};

pub mod examples;

const CONTAINER: Bem = Bem::new("fc-container");
const STACK: Bem = Bem::new("fc-stack");
const CLUSTER: Bem = Bem::new("fc-cluster");
const PAD: Bem = Bem::new("fc-u-p-6");
const GRID: Bem = Bem::new("fc-grid-auto");
const WIDE_GRID: Bem = Bem::new("fc-grid-auto--wide");
const SPACED: Bem = Bem::new("fc-stack--8");
const BETWEEN: Bem = Bem::new("fc-cluster--between");

/// A compiled example and the exact source that defines it.
#[derive(Clone, Copy)]
pub struct Example {
    /// Stable identifier used by the browser tests.
    pub id: &'static str,
    /// Human-readable example title.
    pub title: &'static str,
    /// Compiled render function.
    pub render: fn() -> Element,
    /// Source included from that function's file.
    pub source: &'static str,
}

/// Every implemented public component is represented here.
pub const COMPONENTS: &[(&str, &str)] = &[
    ("FutureCss", "future-css"),
    ("Divider", "divider"),
    ("Stack", "layout"),
    ("Cluster", "layout"),
    ("GridAuto", "layout"),
    ("Center", "layout"),
    ("Container", "layout"),
    ("Sidebar", "layout"),
    ("SidebarMain", "layout"),
    ("ScrollX", "layout"),
    ("Truncate", "layout"),
    ("Clamp", "layout"),
    ("Text", "typography"),
    ("Button", "button"),
    ("Icon", "icon"),
    ("IconButton", "icon"),
    ("LinkButton", "routing"),
    ("Badge", "badge"),
    ("Tag", "badge"),
    ("Kbd", "badge"),
    ("Alert", "alert"),
    ("Card", "card"),
    ("CardHeader", "card"),
    ("CardHeading", "card"),
    ("CardTitle", "card"),
    ("CardSubtitle", "card"),
    ("CardMedia", "card"),
    ("CardBody", "card"),
    ("CardLayout", "card"),
    ("CardFooter", "card"),
    ("CardLink", "card"),
    ("Avatar", "avatar"),
    ("AvatarGroup", "avatar"),
    ("Spinner", "spinner"),
    ("ShimmerText", "spinner"),
    ("Loading", "loading"),
    ("Skeleton", "loading"),
    ("Progress", "loading"),
    ("ProgressRing", "loading"),
    ("Breadcrumb", "breadcrumb"),
    ("Crumb", "breadcrumb"),
    ("EmptyState", "empty-state"),
    ("DescriptionList", "description-list"),
    ("DescriptionItem", "description-list"),
    ("List", "list"),
    ("ListItem", "list"),
    ("Checkbox", "check"),
    ("CheckGroup", "check"),
    ("Radio", "check"),
    ("Switch", "check"),
    ("SwitchRow", "check"),
    ("Field", "field"),
    ("Input", "field"),
    ("Textarea", "field"),
    ("NativeSelect", "field"),
    ("InputGroup", "field"),
    ("InputAddon", "field"),
    ("ErrorSummary", "field"),
    ("Fieldset", "field"),
    ("FileButton", "field"),
    ("Choice", "field"),
    ("Disclosure", "disclosure"),
    ("ButtonGroup", "button-group"),
    ("ControlGroup", "control-group"),
    ("ControlLabel", "control-group"),
    ("Segmented", "segmented"),
    ("Segment", "segmented"),
    ("SplitButton", "split-button"),
    ("Fab", "fab"),
    ("FabMenu", "fab"),
    ("FabMenuItem", "fab"),
    ("AppFrame", "app"),
    ("AppMain", "app"),
    ("AppView", "app"),
    ("AppColumns", "app"),
    ("Page", "app"),
    ("PageContent", "app"),
    ("PageLead", "app"),
    ("Pane", "app"),
    ("PaneBody", "app"),
    ("Masthead", "masthead"),
    ("MastheadLink", "masthead"),
    ("Navbar", "navbar"),
    ("NavbarItem", "navbar"),
    ("Pagination", "pagination"),
    ("Steps", "steps"),
    ("Step", "steps"),
    ("Search", "search"),
    ("SearchView", "search"),
    ("Dialog", "dialog"),
    ("RadioScope", "dialog"),
    ("Popover", "popover"),
    ("Tooltip", "popover"),
    ("Toast", "toast"),
    ("ToastList", "toast"),
    ("Toaster", "toast"),
    ("AgentStatus", "agent-status"),
    ("Metric", "metric"),
    ("Transfer", "transfer"),
    ("Approval", "approval"),
    ("UserPrompt", "user-prompt"),
    ("DeviceAuth", "device-auth"),
    ("Reasoning", "reasoning"),
    ("Cite", "citation"),
    ("Sources", "citation"),
    ("Source", "citation"),
    ("Suggestions", "suggestion"),
    ("Suggestion", "suggestion"),
    ("ToolCall", "tool-call"),
    ("Chat", "chat"),
    ("ChatGroup", "chat"),
    ("Message", "chat"),
    ("MessageAction", "chat"),
    ("MessagePart", "chat"),
    ("Tabs", "tabs"),
    ("Tab", "tabs"),
    ("TabPanel", "tabs"),
    ("Toolbar", "toolbar"),
    ("ToolbarItem", "toolbar"),
    ("ToolbarDivider", "toolbar"),
    ("ToolbarLabel", "toolbar"),
    ("Slider", "slider"),
    ("Carousel", "carousel"),
    ("Slide", "carousel"),
    ("Table", "table"),
    ("NavSidebar", "nav"),
    ("NavHeading", "nav"),
    ("NavList", "nav"),
    ("NavLink", "nav"),
    ("NavIcon", "nav"),
    ("NavGroup", "nav"),
    ("NavFooter", "nav"),
    ("MultiSelect", "multiselect"),
    ("Split", "splitter"),
    ("Resizable", "splitter"),
    ("DatePicker", "datepicker"),
    ("TimePicker", "datepicker"),
    ("Select", "select"),
    ("Menu", "menu"),
    ("MenuButton", "menu"),
    ("ContextMenuArea", "menu"),
    ("ContextStrip", "context-strip"),
    ("Composer", "composer"),
    ("CodeBlock", "code"),
    ("DiffView", "diff"),
    ("GitSurface", "git"),
    ("DataGrid", "grid"),
    ("Terminal", "terminal"),
    ("Webview", "webview"),
    ("ThemePicker", "theme-picker"),
    ("Editor", "editor"),
    ("Prose", "editor"),
];

/// The examples that render every Divider state.
pub const DIVIDER_EXAMPLES: &[Example] = &[
    Example {
        id: "horizontal",
        title: "Full, inset, and middle",
        render: || rsx! { examples::divider::Horizontal {} },
        source: include_str!("examples/divider/horizontal.rs"),
    },
    Example {
        id: "vertical",
        title: "A separator in a row",
        render: || rsx! { examples::divider::Vertical {} },
        source: include_str!("examples/divider/vertical.rs"),
    },
    Example {
        id: "vertical-insets",
        title: "Vertical inset variants",
        render: || rsx! { examples::divider::VerticalInsets {} },
        source: include_str!("examples/divider/vertical_insets.rs"),
    },
];

/// Styled component sections, rendered from the same files shown as Rust source.
pub const COMPONENT_EXAMPLES: &[Example] = &[
    Example {
        id: "layout",
        title: "Layout primitives",
        render: || rsx! { examples::layout::States {} },
        source: include_str!("examples/layout/states.rs"),
    },
    Example {
        id: "typography",
        title: "Text, type roles & utilities",
        render: || rsx! { examples::typography::States {} },
        source: include_str!("examples/typography/states.rs"),
    },
    Example {
        id: "button",
        title: "Buttons & actions",
        render: || rsx! { examples::button::States {} },
        source: include_str!("examples/button/states.rs"),
    },
    Example {
        id: "icon",
        title: "Icons & icon buttons",
        render: || rsx! { examples::icon::States {} },
        source: include_str!("examples/icon/states.rs"),
    },
    Example {
        id: "card",
        title: "Cards & surfaces",
        render: || rsx! { examples::card::States {} },
        source: include_str!("examples/card/states.rs"),
    },
    Example {
        id: "badge",
        title: "Badges, tags & keys",
        render: || rsx! { examples::badge::States {} },
        source: include_str!("examples/badge/states.rs"),
    },
    Example {
        id: "alert",
        title: "Alerts & feedback",
        render: || rsx! { examples::alert::States {} },
        source: include_str!("examples/alert/states.rs"),
    },
    Example {
        id: "avatar",
        title: "Avatars",
        render: || rsx! { examples::avatar::States {} },
        source: include_str!("examples/avatar/states.rs"),
    },
    Example {
        id: "spinner",
        title: "Spinners",
        render: || rsx! { examples::spinner::States {} },
        source: include_str!("examples/spinner/states.rs"),
    },
    Example {
        id: "loading",
        title: "Skeletons & progress",
        render: || rsx! { examples::loading::States {} },
        source: include_str!("examples/loading/states.rs"),
    },
    Example {
        id: "breadcrumb",
        title: "Breadcrumbs",
        render: || rsx! { examples::breadcrumb::States {} },
        source: include_str!("examples/breadcrumb/states.rs"),
    },
    Example {
        id: "empty-state",
        title: "Empty states",
        render: || rsx! { examples::empty_state::States {} },
        source: include_str!("examples/empty_state/states.rs"),
    },
    Example {
        id: "description-list",
        title: "Description lists",
        render: || rsx! { examples::description_list::States {} },
        source: include_str!("examples/description_list/states.rs"),
    },
    Example {
        id: "list",
        title: "Lists",
        render: || rsx! { examples::list::States {} },
        source: include_str!("examples/list/states.rs"),
    },
    Example {
        id: "check",
        title: "Checkboxes, radios & switches",
        render: || rsx! { examples::check::States {} },
        source: include_str!("examples/check/states.rs"),
    },
    Example {
        id: "field",
        title: "Fields & inputs",
        render: || rsx! { examples::field::States {} },
        source: include_str!("examples/field/states.rs"),
    },
    Example {
        id: "disclosure",
        title: "Disclosures",
        render: || rsx! { examples::disclosure::States {} },
        source: include_str!("examples/disclosure/states.rs"),
    },
    Example {
        id: "button-group",
        title: "Button groups",
        render: || rsx! { examples::button_group::States {} },
        source: include_str!("examples/button_group/states.rs"),
    },
    Example {
        id: "control-group",
        title: "Control groups",
        render: || rsx! { examples::control_group::States {} },
        source: include_str!("examples/control_group/states.rs"),
    },
    Example {
        id: "segmented",
        title: "Segmented controls",
        render: || rsx! { examples::segmented::States {} },
        source: include_str!("examples/segmented/states.rs"),
    },
    Example {
        id: "split-button",
        title: "Split buttons",
        render: || rsx! { examples::split_button::States {} },
        source: include_str!("examples/split_button/states.rs"),
    },
    Example {
        id: "fab",
        title: "Floating action buttons",
        render: || rsx! { examples::fab::States {} },
        source: include_str!("examples/fab/states.rs"),
    },
    Example {
        id: "app",
        title: "Application frame",
        render: || rsx! { examples::app::States {} },
        source: include_str!("examples/app/states.rs"),
    },
    Example {
        id: "masthead",
        title: "Masthead",
        render: || rsx! { examples::masthead::States {} },
        source: include_str!("examples/masthead/states.rs"),
    },
    Example {
        id: "navbar",
        title: "Navigation bar",
        render: || rsx! { examples::navbar::States {} },
        source: include_str!("examples/navbar/states.rs"),
    },
    Example {
        id: "pagination",
        title: "Pagination",
        render: || rsx! { examples::pagination::States {} },
        source: include_str!("examples/pagination/states.rs"),
    },
    Example {
        id: "steps",
        title: "Steps",
        render: || rsx! { examples::steps::States {} },
        source: include_str!("examples/steps/states.rs"),
    },
    Example {
        id: "search",
        title: "Search",
        render: || rsx! { examples::search::States {} },
        source: include_str!("examples/search/states.rs"),
    },
    Example {
        id: "dialog",
        title: "Dialogs & sheets",
        render: || rsx! { examples::dialog::States {} },
        source: include_str!("examples/dialog/states.rs"),
    },
    Example {
        id: "popover",
        title: "Popovers & tooltips",
        render: || rsx! { examples::popover::States {} },
        source: include_str!("examples/popover/states.rs"),
    },
    Example {
        id: "toast",
        title: "Toasts",
        render: || rsx! { examples::toast::States {} },
        source: include_str!("examples/toast/states.rs"),
    },
    Example {
        id: "agent-status",
        title: "Agent status",
        render: || rsx! { examples::agent_status::States {} },
        source: include_str!("examples/agent_status/states.rs"),
    },
    Example {
        id: "metric",
        title: "Metrics",
        render: || rsx! { examples::metric::States {} },
        source: include_str!("examples/metric/states.rs"),
    },
    Example {
        id: "transfer",
        title: "Transfers",
        render: || rsx! { examples::transfer::States {} },
        source: include_str!("examples/transfer/states.rs"),
    },
    Example {
        id: "approval",
        title: "Approvals",
        render: || rsx! { examples::approval::States {} },
        source: include_str!("examples/approval/states.rs"),
    },
    Example {
        id: "user-prompt",
        title: "User prompts",
        render: || rsx! { examples::user_prompt::States {} },
        source: include_str!("examples/user_prompt/states.rs"),
    },
    Example {
        id: "device-auth",
        title: "Device sign-in",
        render: || rsx! { examples::device_auth::States {} },
        source: include_str!("examples/device_auth/states.rs"),
    },
    Example {
        id: "reasoning",
        title: "Reasoning traces",
        render: || rsx! { examples::reasoning::States {} },
        source: include_str!("examples/reasoning/states.rs"),
    },
    Example {
        id: "citation",
        title: "Citations & sources",
        render: || rsx! { examples::citation::States {} },
        source: include_str!("examples/citation/states.rs"),
    },
    Example {
        id: "suggestion",
        title: "Suggested prompts",
        render: || rsx! { examples::suggestion::States {} },
        source: include_str!("examples/suggestion/states.rs"),
    },
    Example {
        id: "tool-call",
        title: "Tool calls",
        render: || rsx! { examples::tool_call::States {} },
        source: include_str!("examples/tool_call/states.rs"),
    },
    Example {
        id: "chat",
        title: "Chat",
        render: || rsx! { examples::chat::States {} },
        source: include_str!("examples/chat/states.rs"),
    },
    Example {
        id: "tabs",
        title: "Tabs",
        render: || rsx! { examples::tabs::States {} },
        source: include_str!("examples/tabs/states.rs"),
    },
    Example {
        id: "toolbar",
        title: "Toolbars",
        render: || rsx! { examples::toolbar::States {} },
        source: include_str!("examples/toolbar/states.rs"),
    },
    Example {
        id: "slider",
        title: "Sliders",
        render: || rsx! { examples::slider::States {} },
        source: include_str!("examples/slider/states.rs"),
    },
    Example {
        id: "carousel",
        title: "Carousels",
        render: || rsx! { examples::carousel::States {} },
        source: include_str!("examples/carousel/states.rs"),
    },
    Example {
        id: "table",
        title: "Tables",
        render: || rsx! { examples::table::States {} },
        source: include_str!("examples/table/states.rs"),
    },
    Example {
        id: "nav",
        title: "Navigation sidebar",
        render: || rsx! { examples::nav::States {} },
        source: include_str!("examples/nav/states.rs"),
    },
    Example {
        id: "multiselect",
        title: "Multiselect",
        render: || rsx! { examples::multiselect::States {} },
        source: include_str!("examples/multiselect/states.rs"),
    },
    Example {
        id: "splitter",
        title: "Splitters",
        render: || rsx! { examples::splitter::States {} },
        source: include_str!("examples/splitter/states.rs"),
    },
    Example {
        id: "datepicker",
        title: "Date and time pickers",
        render: || rsx! { examples::datepicker::States {} },
        source: include_str!("examples/datepicker/states.rs"),
    },
    Example {
        id: "routing",
        title: "Routing",
        render: || rsx! { examples::routing::States {} },
        source: include_str!("examples/routing/states.rs"),
    },
    Example {
        id: "select",
        title: "Select",
        render: || rsx! { examples::select::States {} },
        source: include_str!("examples/select/states.rs"),
    },
    Example {
        id: "menu",
        title: "Menus",
        render: || rsx! { examples::menu::States {} },
        source: include_str!("examples/menu/states.rs"),
    },
    Example {
        id: "context-strip",
        title: "Context strip",
        render: || rsx! { examples::context_strip::States {} },
        source: include_str!("examples/context_strip/states.rs"),
    },
    Example {
        id: "composer",
        title: "Composer",
        render: || rsx! { examples::composer::States {} },
        source: include_str!("examples/composer/states.rs"),
    },
    Example {
        id: "code",
        title: "Code blocks",
        render: || rsx! { examples::code::States {} },
        source: include_str!("examples/code/states.rs"),
    },
    Example {
        id: "diff",
        title: "Diffs",
        render: || rsx! { examples::diff::States {} },
        source: include_str!("examples/diff/states.rs"),
    },
    Example {
        id: "git",
        title: "Git surface",
        render: || rsx! { examples::git::States {} },
        source: include_str!("examples/git/states.rs"),
    },
    Example {
        id: "grid",
        title: "Data grid",
        render: || rsx! { examples::grid::States {} },
        source: include_str!("examples/grid/states.rs"),
    },
    Example {
        id: "terminal",
        title: "Terminal",
        render: || rsx! { examples::terminal::States {} },
        source: include_str!("examples/terminal/states.rs"),
    },
    Example {
        id: "webview",
        title: "Embedded browser",
        render: || rsx! { examples::webview::States {} },
        source: include_str!("examples/webview/states.rs"),
    },
    Example {
        id: "theme-picker",
        title: "Theme picker",
        render: || rsx! { examples::theme_picker::States {} },
        source: include_str!("examples/theme_picker/states.rs"),
    },
    Example {
        id: "editor",
        title: "Rich text editor",
        render: || rsx! { examples::editor::States {} },
        source: include_str!("examples/editor/states.rs"),
    },
];

/// Initial application inputs, shared by SSR and client rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DemoOptions {
    /// Render every static state rather than the showcase.
    pub fixtures: bool,
    /// Initial scheme.
    pub theme: Theme,
    /// Initial stock visual preset.
    pub design: Design,
    /// Initial palette; `None` follows the design's paired palette.
    pub palette: Option<Palette>,
    /// Initial direction.
    pub direction: Direction,
}
impl Default for DemoOptions {
    fn default() -> Self {
        Self {
            fixtures: false,
            theme: Theme::System,
            design: Design::Helix,
            palette: None,
            direction: Direction::Ltr,
        }
    }
}
impl DemoOptions {
    /// Read only known query keys and enum values, ignoring arbitrary input.
    #[must_use]
    pub fn from_query(query: &str) -> Self {
        let mut options = Self::default();
        for (key, value) in query
            .trim_start_matches('?')
            .split('&')
            .filter_map(|part| part.split_once('='))
        {
            match key {
                "fixtures" => options.fixtures = value == "true",
                "theme" => options.theme = parse_theme(value),
                "design" => options.design = parse_design(value),
                "palette" => options.palette = Palette::from_attribute(value),
                "dir" => {
                    options.direction = if value == "rtl" {
                        Direction::Rtl
                    } else {
                        Direction::Ltr
                    }
                }
                _ => {}
            }
        }
        options
    }
}
fn parse_design(value: &str) -> Design {
    Design::from_attribute(value).unwrap_or(Design::Helix)
}
fn parse_theme(value: &str) -> Theme {
    match value {
        "light" => Theme::Light,
        "dark" => Theme::Dark,
        "high-contrast-light" => Theme::HighContrastLight,
        "high-contrast-dark" => Theme::HighContrastDark,
        _ => Theme::System,
    }
}

/// Webview/native entrypoint. SSR passes the same inputs to `Demo` explicitly.
#[component]
pub fn App() -> Element {
    let options = use_hook(|| {
        if cfg!(feature = "fullstack") {
            // A hydrated app starts from identical inputs on both sides. Request-aware
            // routing will supply these props when the fullstack demo is expanded.
            DemoOptions::default()
        } else {
            platform::location_query().map_or_else(DemoOptions::default, |query| {
                DemoOptions::from_query(&query)
            })
        }
    });
    rsx! { Demo { options } }
}

/// Props for the shared demo root.
#[derive(Props, Clone, PartialEq)]
pub struct DemoProps {
    /// Initial query inputs; the server and client must supply the same values.
    #[props(default)]
    pub options: DemoOptions,
    /// External stylesheet policy is useful for standalone SSR exports.
    #[props(default)]
    pub stylesheets: Stylesheets,
}

/// The renderer-independent showcase and fixture application.
#[component]
pub fn Demo(props: DemoProps) -> Element {
    let mut theme = use_signal(|| props.options.theme);
    let mut design = use_signal(|| props.options.design);
    let mut direction = use_signal(|| props.options.direction);
    let mut palette = use_signal(|| props.options.palette);
    let fixtures = props.options.fixtures;
    let docked_label = AccessibleName::try_from("Demo pages").ok();
    rsx! {
        FutureCss { theme: theme(), design: design(), palette: palette(), direction: direction(), stylesheets: props.stylesheets,
            if props.stylesheets == Stylesheets::Automatic { document::Stylesheet { href: assets::COMPONENTS_CHECK_CSS } }
            div { class: PAD.block(),
                main { class: ClassList::new(CONTAINER.block()).with(STACK.block()).with(SPACED.block()).to_string(),
                    header { id: "top", class: ClassList::new(CLUSTER.block()).with(BETWEEN.block()).to_string(),
                        div { strong { "future-css" } " / Dioxus" }
                        nav { aria_label: "Demo pages", class: CLUSTER.block(),
                            a { href: "?fixtures=false", "Showcase" }
                            a { href: "?fixtures=true", "All fixture states" }
                            a { href: "https://github.com/rexlunae/future-css", "Upstream ↗" }
                        }
                    }
                    div { class: ClassList::new(GRID.block()).with(WIDE_GRID.block()).to_string(),
                        Card { variant: CardVariant::Feature,
                            p { "FUTURE CSS / DIOXUS" }
                            h1 { if fixtures { "Every state. Every detail." } else { "One library. Your kind of interface." } }
                            p { "Expressive surfaces, purposeful color, and accessible controls. Built with Rust. Styled entirely by future-css." }
                            div { class: CLUSTER.block(),
                                Button { variant: ButtonVariant::Secondary, onclick: move |_| {
                                    let index = Design::ALL.iter().position(|item| *item == design()).unwrap_or(0);
                                    if let Some(next) = Design::ALL.get((index + 1) % Design::ALL.len()) { design.set(*next); palette.set(None); }
                                }, "Try another design" }
                                Badge { tone: BadgeTone::Solid, "21 stock themes" }
                            }
                            p { "Current design: " strong { "{design().name()}" } " · palette: " strong { "{palette().unwrap_or(design().palette()).name()}" } }
                        }
                        section { "data-showcase": "future-css", aria_labelledby: "appearance-title",
                            Card {
                                CardHeader { CardHeading {
                                    CardTitle { level: Some(HeadingLevel::H2), id: "appearance-title", "Design studio" }
                                    CardSubtitle { "Change the system. Every component follows." }
                                } }
                                CardBody {
                                    div { class: GRID.block(),
                                        div { label { r#for: "design", "Visual preset" }
                                            // Picking a design brings its own palette, as upstream's picker does;
                                            // an explicit palette is a choice made after the design.
                                            select { id: "design", value: design().as_str(), onchange: move |event| { design.set(parse_design(&event.value())); palette.set(None); },
                                                for preset in Design::ALL { option { value: preset.as_str(), selected: *preset == design(), "{preset.name()}" } }
                                            }
                                        }
                                        div { label { r#for: "palette", "Color palette" }
                                            select { id: "palette", value: palette().map_or("", Palette::as_str), onchange: move |event| palette.set(Palette::from_attribute(&event.value())),
                                                option { value: "", selected: palette().is_none(), "Match design ({design().palette().name()})" }
                                                for choice in Palette::ALL { option { value: choice.as_str(), selected: palette() == Some(*choice), "{choice.name()}" } }
                                            }
                                        }
                                        div { label { r#for: "theme", "Color scheme" }
                                            select { id: "theme", value: theme().attribute().unwrap_or("system"), onchange: move |event| theme.set(parse_theme(&event.value())),
                                                option { value: "system", selected: theme() == Theme::System, "System" }
                                                option { value: "light", selected: theme() == Theme::Light, "Light" }
                                                option { value: "dark", selected: theme() == Theme::Dark, "Dark" }
                                                option { value: "high-contrast-light", selected: theme() == Theme::HighContrastLight, "High contrast · light" }
                                                option { value: "high-contrast-dark", selected: theme() == Theme::HighContrastDark, "High contrast · dark" }
                                            }
                                        }
                                        div { label { r#for: "direction", "Reading direction" }
                                            select { id: "direction", value: direction().as_str(), onchange: move |event| direction.set(if event.value() == "rtl" { Direction::Rtl } else { Direction::Ltr }),
                                                option { value: "ltr", selected: direction() == Direction::Ltr, "Left to right" }
                                                option { value: "rtl", selected: direction() == Direction::Rtl, "Right to left" }
                                            }
                                        }
                                    }
                                }
                                CardFooter { divided: true, Badge { tone: BadgeTone::Success, dot: true, "Upstream styles" } Badge { tone: BadgeTone::Info, "Native semantics" } }
                            }
                            if !fixtures { Source { text: include_str!("examples/future_css/themes.rs"), name: "theme-source" } }
                        }
                    }
                    if fixtures {
                        section { "data-fixture": "future-css", aria_label: "Every root scheme and stock preset", examples::future_css::Themes {} }
                    }
                    for example in COMPONENT_EXAMPLES {
                        section { key: "{example.id}", id: example.id, "data-showcase": example.id, "data-fixture": fixtures.then_some(example.id),
                            aria_labelledby: "{example.id}-title", class: STACK.block(),
                            h2 { id: "{example.id}-title", "{example.title}" }
                            {(example.render)()}
                            if !fixtures { Source { text: example.source, name: example.id } }
                        }
                    }
                    section { "data-showcase": "divider", "data-fixture": fixtures.then_some("divider"), aria_labelledby: "divider-title", class: STACK.block(),
                        h2 { id: "divider-title", "Dividers" }
                        for example in DIVIDER_EXAMPLES {
                            article { key: "{example.id}", "data-example": example.id, class: STACK.block(),
                                h3 { "{example.title}" }
                                {(example.render)()}
                                if !fixtures { Source { text: example.source, name: example.id } }
                            }
                        }
                    }
                    if let (true, Some(label)) = (fixtures, docked_label) {
                        // The docked state of the navigation bar, pinned for real on this page.
                        Navbar { label, fixed: true,
                            NavbarItem { href: "?fixtures=false", icon: rsx! { "◧" }, label: rsx! { "Showcase" } }
                            NavbarItem { href: "?fixtures=true", current: true, icon: rsx! { "☰" }, label: rsx! { "Fixtures" } }
                            NavbarItem { href: "https://github.com/rexlunae/future-css", icon: rsx! { "↗" }, label: rsx! { "Upstream" } }
                        }
                    }
                    footer { p { "future-css {assets::CSS_VERSION} · Dioxus 0.7 · Semantic HTML, shared design tokens, no local CSS." } }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct SourceProps {
    text: &'static str,
    name: &'static str,
}

#[component]
fn Source(props: SourceProps) -> Element {
    let mut message = use_signal(String::new);
    let mut copied = use_signal(|| None::<bool>);
    let source = props
        .text
        .split_once("// example:start\n")
        .map_or(props.text, |(_, shown)| shown)
        .trim();
    rsx! {
        details {
            summary { "Rust source" }
            CodeBlock { source: CodeSource::highlighted(source, "rust"), lang: "rust" }
            // The icon confirms the outcome; the status line below announces it.
            IconButton { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, "data-copy": props.name,
                icon: match copied() { Some(true) => IconName::Check, Some(false) => IconName::Close, None => IconName::Copy },
                label: name!("Copy source"),
                onclick: move |_| async move {
                    let result = DomBridge.copy_text(source).await;
                    copied.set(Some(result.is_ok()));
                    message.set(match result {
                        Ok(()) => "Copied Rust source.".to_owned(),
                        Err(_) => "Copy is unavailable here. Select the source above to copy it.".to_owned(),
                    });
                },
            }
            p { role: "status", "{message}" }
        }
    }
}

/// Render a complete HTML document with external assets for static auditing.
#[cfg(feature = "ssr")]
#[must_use]
pub fn render_page(options: DemoOptions) -> String {
    let content =
        dioxus_ssr::render_element(rsx! { Demo { options, stylesheets: Stylesheets::External } });
    format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>future-css · Dioxus</title><link rel=\"stylesheet\" href=\"/future-css.css\"></head><body class=\"fc-container fc-container--wide fc-u-p-0\">{content}</body></html>")
}

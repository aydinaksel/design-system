use codee::string::FromToStringCodec;
use leptos::context::Provider;
use leptos::ev::Event;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;
use leptos_use_cookie::{use_cookie_with_options, SameSite, UseCookieOptions};
use leptos_use_event_listener::use_event_listener;

use crate::brand::brand;
use crate::button::{icon_button_class, ButtonSize, ButtonTone};
use crate::dialog::{closes_on_backdrop_click, show_modal_while_mounted};
use crate::element_key::ElementKey;
use crate::icons::{self, LucideGlyph};
use crate::menu::{menu, MenuEntry};
use crate::tooltip::{Tooltip, TooltipSide};

const COOKIE_PATH: &str = "/";
const COOKIE_MAX_AGE_MILLISECONDS: i64 = 365 * 24 * 60 * 60 * 1000;
const CLOSED_SECTION_SEPARATOR: char = ',';
const UNNAMED_USER_LABEL: &str = "Account";
const UNTIL_FOUND: &str = "until-found";
const BEFORE_MATCH_EVENT: &str = "beforematch";

const LABEL_CLASS: &str =
    "truncate transition-opacity duration-200 sm:group-data-[rail=true]/sidebar:opacity-0";

#[derive(Clone, Copy)]
struct SidebarState {
    rail: Signal<bool>,
    closed_sections: Signal<Option<String>>,
    set_closed_sections: WriteSignal<Option<String>>,
    drawer_open: RwSignal<bool>,
}

impl SidebarState {
    fn section_closed(self, key: &str) -> bool {
        self.closed_sections.get().is_some_and(|closed_keys| {
            closed_keys
                .split(CLOSED_SECTION_SEPARATOR)
                .any(|closed_key| closed_key == key)
        })
    }

    fn toggle_section(self, key: &str) {
        let mut closed_keys: Vec<String> = self
            .closed_sections
            .get_untracked()
            .unwrap_or_default()
            .split(CLOSED_SECTION_SEPARATOR)
            .filter(|closed_key| !closed_key.is_empty())
            .map(str::to_owned)
            .collect();
        let was_closed = closed_keys.iter().any(|closed_key| closed_key == key);
        closed_keys.retain(|closed_key| closed_key != key);
        if !was_closed {
            closed_keys.push(key.to_owned());
        }
        self.set_closed_sections.set(Some(
            closed_keys.join(&CLOSED_SECTION_SEPARATOR.to_string()),
        ));
    }

    fn close_drawer(self) {
        self.drawer_open.set(false);
    }
}

#[must_use]
pub fn is_active(pathname: &str, href: &str) -> bool {
    if href == "/" {
        return pathname == "/";
    }
    pathname == href
        || pathname
            .strip_prefix(href)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn aside_class(rail: bool) -> String {
    let width = if rail { "sm:w-12" } else { "" };
    format!("group/sidebar w-52 shrink-0 overflow-hidden bg-surface duration-200 motion-reduce:duration-0 max-sm:hidden sm:h-full sm:transition-[width] {width}")
}

fn sidebar_id(key: ElementKey) -> String {
    format!("sidebar-{key}")
}

#[component]
fn PhoneTopBar(drawer_open: RwSignal<bool>, drawer_key: ElementKey) -> impl IntoView {
    let brand = brand();
    view! {
        <div class="flex fixed inset-x-0 top-0 z-30 gap-3 items-center px-3 h-12 border-b sm:hidden border-edge bg-surface">
            <button
                type="button"
                aria-label="Open Navigation"
                aria-haspopup="dialog"
                aria-expanded=move || drawer_open.get().to_string()
                aria-controls=move || drawer_open.get().then(|| sidebar_id(drawer_key))
                class=icon_button_class(ButtonTone::Ghost, ButtonSize::Dense)
                on:click=move |_| drawer_open.set(true)
            >
                {icons::icon(LucideGlyph::Menu, icons::IconSize::Standard)}
            </button>
            <A
                href=brand.home_href
                attr:class="whitespace-nowrap text-sm font-semibold tracking-tight text-gray-900"
            >
                {brand.name}
            </A>
        </div>
    }
    .into_any()
}

#[component]
fn PanelHeader(
    state: SidebarState,
    collapsed: Signal<bool>,
    set_collapsed_cookie: WriteSignal<Option<bool>>,
    aside_key: ElementKey,
) -> impl IntoView {
    let brand = brand();
    let ghost_button_class = icon_button_class(ButtonTone::Ghost, ButtonSize::Dense);
    view! {
        <div class="flex relative items-center px-2.5 h-12 border-b shrink-0 border-edge">
            <A
                href=brand.home_href
                attr:class="absolute left-4 whitespace-nowrap text-sm font-semibold tracking-tight text-gray-900 transition-opacity duration-200 sm:group-data-[rail=true]/sidebar:pointer-events-none sm:group-data-[rail=true]/sidebar:opacity-0"
                attr:tabindex=move || state.rail.get().then_some("-1")
                on:click=move |_| state.close_drawer()
            >
                {brand.name}
            </A>
            <button
                type="button"
                aria-label="Toggle Navigation"
                aria-expanded=move || (!collapsed.get()).to_string()
                aria-controls=sidebar_id(aside_key)
                class=format!("ml-auto max-sm:hidden {ghost_button_class}")
                on:click=move |_| set_collapsed_cookie.set(Some(!collapsed.get_untracked()))
            >
                {move || {
                    let glyph = if collapsed.get() {
                        LucideGlyph::PanelLeftOpen
                    } else {
                        LucideGlyph::PanelLeftClose
                    };
                    icons::icon(glyph, icons::IconSize::Standard)
                }}
            </button>
            <button
                type="button"
                data-autofocus=""
                aria-label="Close Navigation"
                class=format!("ml-auto sm:hidden {ghost_button_class}")
                on:click=move |_| state.close_drawer()
            >
                {icons::icon(LucideGlyph::X, icons::IconSize::Standard)}
            </button>
        </div>
    }
    .into_any()
}

#[component]
pub fn Sidebar(
    cookie_prefix: &'static str,
    children: ChildrenFn,
    #[prop(optional, into)] footer: Option<ViewFn>,
) -> impl IntoView {
    let (collapsed_cookie, set_collapsed_cookie) = use_cookie_with_options::<bool, FromToStringCodec>(
        &format!("{cookie_prefix}_collapsed"),
        UseCookieOptions::default()
            .path(COOKIE_PATH)
            .same_site(SameSite::Lax)
            .max_age(COOKIE_MAX_AGE_MILLISECONDS),
    );
    let (closed_sections, set_closed_sections) = use_cookie_with_options::<String, FromToStringCodec>(
        &format!("{cookie_prefix}_closed_sections"),
        UseCookieOptions::default()
            .path(COOKIE_PATH)
            .same_site(SameSite::Lax)
            .max_age(COOKIE_MAX_AGE_MILLISECONDS),
    );
    let collapsed = Signal::derive(move || collapsed_cookie.get().unwrap_or(false));
    let drawer_open = RwSignal::new(false);
    let state = SidebarState {
        rail: collapsed,
        closed_sections,
        set_closed_sections,
        drawer_open,
    };
    let drawer_state = SidebarState {
        rail: Signal::stored(false),
        ..state
    };
    let aside_key = ElementKey::next();
    let drawer_key = ElementKey::next();

    let panel = move |state: SidebarState| {
        let children = children.clone();
        let footer = footer.clone();
        view! {
            <Provider value=state>
                <div class="flex flex-col w-full h-full border-r border-edge bg-surface">
                    <PanelHeader state collapsed set_collapsed_cookie aside_key />
                    <nav class="flex overflow-y-auto overflow-x-hidden flex-col flex-1 gap-1 p-2 min-h-0">
                        {children()}
                    </nav>
                    {footer
                        .map(|footer| {
                            view! {
                                <div class="p-2 border-t shrink-0 border-edge">{footer.run()}</div>
                            }
                        })}
                </div>
            </Provider>
        }
        .into_any()
    };
    let desktop_panel = panel.clone();
    let drawer = move || {
        drawer_open.get().then(|| {
            let dialog: NodeRef<leptos::html::Dialog> = NodeRef::new();
            show_modal_while_mounted(dialog);
            view! {
                <dialog
                    node_ref=dialog
                    id=sidebar_id(drawer_key)
                    closedby="any"
                    aria-label="Navigation"
                    data-rail="false"
                    class="p-0 m-0 w-52 max-w-none border-0 shadow-lg duration-150 ease-in -translate-x-full group/sidebar h-dvh max-h-none bg-surface transition-[translate,display,overlay] transition-discrete backdrop:bg-black/40 open:translate-x-0 open:duration-200 open:ease-out starting:open:-translate-x-full motion-reduce:transition-none"
                    on:cancel=move |event: Event| {
                        event.prevent_default();
                        drawer_open.set(false);
                    }
                    on:click=closes_on_backdrop_click(dialog, move || drawer_open.set(false))
                >
                    {panel(drawer_state)}
                </dialog>
            }
            .into_any()
        })
    };

    view! {
        <PhoneTopBar drawer_open drawer_key />
        {drawer}
        <aside
            id=sidebar_id(aside_key)
            aria-label="Navigation"
            data-rail=move || collapsed.get().to_string()
            class=move || aside_class(collapsed.get())
        >
            {desktop_panel(state)}
        </aside>
    }
    .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn NavigationSection(
    key: &'static str,
    title: &'static str,
    children: Children,
) -> impl IntoView {
    let Some(state) = use_context::<SidebarState>() else {
        return children().into_any();
    };
    let open = move || state.rail.get() || !state.section_closed(key);
    let section_items: NodeRef<leptos::html::Div> = NodeRef::new();
    drop(use_event_listener(
        section_items,
        leptos::ev::Custom::<Event>::new(BEFORE_MATCH_EVENT),
        move |_| state.toggle_section(key),
    ));

    view! {
        <div role="group" aria-label=title class="flex flex-col mt-3">
            <div class="relative">
                <button
                    type="button"
                    class="flex justify-between items-center px-2 w-full h-7 text-xs font-medium text-gray-500 whitespace-nowrap rounded-lg transition-opacity duration-200 cursor-pointer hover:text-gray-900 focus-ring-inset sm:group-data-[rail=true]/sidebar:pointer-events-none sm:group-data-[rail=true]/sidebar:opacity-0"
                    aria-expanded=move || open().to_string()
                    tabindex=move || state.rail.get().then_some("-1")
                    on:click=move |_| state.toggle_section(key)
                >
                    <span>{title}</span>
                    <span class=move || {
                        if open() {
                            "transition-transform duration-200"
                        } else {
                            "-rotate-90 transition-transform duration-200"
                        }
                    }>{icons::icon(LucideGlyph::ChevronDown, "block h-3.5 w-3.5")}</span>
                </button>
                <div
                    class="absolute inset-x-1 top-1/2 h-px opacity-0 transition-opacity duration-200 pointer-events-none bg-edge sm:group-data-[rail=true]/sidebar:opacity-100"
                    aria-hidden="true"
                ></div>
            </div>
            <div
                class="grid duration-200 transition-[grid-template-rows]"
                style=move || {
                    format!("grid-template-rows:{}", if open() { "1fr" } else { "0fr" })
                }
            >
                <div
                    node_ref=section_items
                    class="flex overflow-hidden flex-col gap-1 min-h-0"
                    hidden=move || (!open()).then_some(UNTIL_FOUND)
                >
                    {children()}
                </div>
            </div>
        </div>
    }
    .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn NavigationItem(
    href: &'static str,
    label: &'static str,
    glyph: LucideGlyph,
) -> impl IntoView {
    let state = use_context::<SidebarState>();
    let pathname = use_location().pathname;
    let class = move || {
        if is_active(&pathname.get(), href) {
            "flex items-center gap-3 overflow-hidden whitespace-nowrap rounded-lg p-2 text-sm font-medium bg-gray-100 text-gray-900 focus-ring-inset"
        } else {
            "flex items-center gap-3 overflow-hidden whitespace-nowrap rounded-lg p-2 text-sm text-gray-600 hover:bg-gray-100 hover:text-gray-900 focus-ring-inset"
        }
    };

    let in_rail = Signal::derive(move || state.is_some_and(|state| state.rail.get()));
    view! {
        <Tooltip label=label side=TooltipSide::Beside enabled=in_rail>
            <A
                href=href
                attr:class=class
                on:click=move |_| {
                    if let Some(state) = state {
                        state.close_drawer();
                    }
                }
            >
                {icons::icon(glyph, icons::IconSize::Standard)}
                <span class=LABEL_CLASS>{label}</span>
            </A>
        </Tooltip>
    }
    .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn SidebarUser(
    #[prop(optional, into)] name: MaybeProp<String>,
    entries: Vec<MenuEntry>,
) -> impl IntoView {
    let name = name.get_untracked().filter(|name| !name.trim().is_empty());
    let label = name.unwrap_or_else(|| UNNAMED_USER_LABEL.to_owned());
    let tooltip_label = label.clone();
    let content = view! {
        {icons::icon(LucideGlyph::CircleUserRound, icons::IconSize::Standard)}
        <span class=LABEL_CLASS>{label}</span>
    }
    .into_any();

    let state = use_context::<SidebarState>();
    let in_rail = Signal::derive(move || state.is_some_and(|state| state.rail.get()));
    view! {
        <Tooltip label=tooltip_label side=TooltipSide::Beside enabled=in_rail>
            {menu(
                "flex w-full cursor-pointer items-center gap-3 overflow-hidden whitespace-nowrap rounded-lg p-2 text-left text-sm text-gray-600 hover:bg-gray-100 hover:text-gray-900 focus-ring-inset",
                None,
                content,
                entries,
            )}
        </Tooltip>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::is_active;

    #[test]
    fn the_home_link_is_active_only_on_the_home_page() {
        assert!(is_active("/", "/"));
        assert!(!is_active("/quotes", "/"));
    }

    #[test]
    fn a_link_is_active_on_its_own_page_and_the_pages_beneath_it() {
        assert!(is_active("/quotes", "/quotes"));
        assert!(is_active("/quotes/12", "/quotes"));
        assert!(!is_active("/quotes-archive", "/quotes"));
    }
}

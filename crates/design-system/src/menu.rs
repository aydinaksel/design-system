use std::sync::Arc;

use leptos::ev::{FocusEvent, KeyboardEvent, MouseEvent};
use leptos::html::Button;
use leptos::prelude::*;

use crate::focus_loss::while_mounted;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use leptos_use_timeout_fn::use_timeout_fn;

use crate::button::{button_class, icon_button_class, ButtonSize, ButtonTone};
use crate::confirm_dialog::ConfirmDialog;
use crate::editing::focus_is_within_or_lost;
use crate::element_key::ElementKey;
use crate::icons;
use crate::native_popover::{LightDismiss, NativePopover, PanelAlignment, PANEL_MOTION_CLASS};
use crate::tooltip::{focus_is_visible, Tooltip, TooltipControl, TooltipPosition};

const DEFAULT_DELETE_QUESTION: &str = "This cannot be undone.";
pub(crate) const DESTRUCTIVE_BUTTON_CLASS: &str = "group hover:bg-red-50";
pub(crate) const DESTRUCTIVE_ICON_CLASS: &str = "h-4 w-4 text-red-400 group-hover:text-red-600";
const fn item_class(danger: bool) -> &'static str {
    if danger {
        "menu-item group flex w-full cursor-pointer items-center gap-2 whitespace-nowrap rounded-lg px-3 py-1.5 text-left text-red-700 focus:bg-red-50 focus:text-red-800 focus:outline-none"
    } else {
        "menu-item group flex w-full cursor-pointer items-center gap-2 whitespace-nowrap rounded-lg px-3 py-1.5 text-left text-gray-700 focus:bg-gray-100 focus:text-gray-900 focus:outline-none"
    }
}

const fn item_icon_class(danger: bool) -> &'static str {
    if danger {
        "h-4 w-4 shrink-0 text-red-500 group-focus:text-red-600"
    } else {
        "h-4 w-4 shrink-0 text-gray-400 group-focus:text-gray-600"
    }
}

pub(crate) fn menu_button(
    glyph: icons::LucideGlyph,
    label: impl IntoView + 'static,
    on_click: impl Fn() + 'static,
) -> AnyView {
    view! {
        <button
            type="button"
            class=item_class(false)
            on:mousemove=|event: MouseEvent| focus_on_hover(&event)
            on:click=move |_| on_click()
        >
            {icons::icon(glyph, item_icon_class(false))}
            {label}
        </button>
    }
    .into_any()
}
const PANEL_GAP_PIXELS: u32 = 4;
const LIGHT_DISMISS: LightDismiss = LightDismiss::ClosesAndBlocksThePage;
pub(crate) const TYPEAHEAD_RESET_DELAY_MILLISECONDS: f64 = 350.0;

#[derive(Clone)]
pub struct MenuItem {
    label: &'static str,
    glyph: icons::LucideGlyph,
    target: MenuTarget,
    shortcut: Option<&'static str>,
    disabled: Signal<bool>,
    reason_unavailable: Signal<Option<String>>,
    danger: bool,
}

#[derive(Clone)]
enum MenuTarget {
    Action(Arc<dyn Fn() + Send + Sync>),
    Download(Signal<String>),
    Link(String),
    ExternalLink(String),
}

impl MenuItem {
    #[must_use]
    pub fn action(
        label: &'static str,
        glyph: icons::LucideGlyph,
        on_select: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        Self::new(label, glyph, MenuTarget::Action(Arc::new(on_select)))
    }

    #[must_use]
    pub fn download(
        label: &'static str,
        glyph: icons::LucideGlyph,
        href: impl Into<Signal<String>>,
    ) -> Self {
        Self::new(label, glyph, MenuTarget::Download(href.into()))
    }

    #[must_use]
    pub fn link(label: &'static str, glyph: icons::LucideGlyph, href: impl Into<String>) -> Self {
        Self::new(label, glyph, MenuTarget::Link(href.into()))
    }

    #[must_use]
    pub fn external_link(
        label: &'static str,
        glyph: icons::LucideGlyph,
        href: impl Into<String>,
    ) -> Self {
        Self::new(label, glyph, MenuTarget::ExternalLink(href.into()))
    }

    #[must_use]
    pub fn shortcut(self, keys: &'static str) -> Self {
        Self {
            shortcut: Some(keys),
            ..self
        }
    }

    #[must_use]
    pub fn disabled(self, disabled: impl Into<Signal<bool>>) -> Self {
        Self {
            disabled: disabled.into(),
            ..self
        }
    }

    /// Disables the item while there is a reason, and shows the reason
    /// beneath it so the user knows what would make it available.
    #[must_use]
    pub fn unavailable_while(self, reason: impl Into<Signal<Option<String>>>) -> Self {
        Self {
            reason_unavailable: reason.into(),
            ..self
        }
    }

    fn is_disabled(&self) -> bool {
        self.disabled.get() || self.reason_unavailable.with(Option::is_some)
    }

    #[must_use]
    pub fn danger(self) -> Self {
        Self {
            danger: true,
            ..self
        }
    }

    const fn class(&self) -> &'static str {
        item_class(self.danger)
    }

    fn new(label: &'static str, glyph: icons::LucideGlyph, target: MenuTarget) -> Self {
        Self {
            label,
            glyph,
            target,
            shortcut: None,
            disabled: Signal::stored(false),
            reason_unavailable: Signal::stored(None),
            danger: false,
        }
    }
}

pub enum MenuEntry {
    Item(MenuItem),
    Separator,
    Section {
        heading: &'static str,
        items: Vec<MenuItem>,
    },
}

impl From<MenuItem> for MenuEntry {
    fn from(item: MenuItem) -> Self {
        Self::Item(item)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Movement {
    First,
    Last,
    Next,
    Previous,
}

pub(crate) fn moved_position(
    current: Option<usize>,
    count: usize,
    movement: Movement,
) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (movement, current) {
        (Movement::First, _) | (Movement::Next, None) => 0,
        (Movement::Last, _) | (Movement::Previous, None) => last,
        (Movement::Next, Some(index)) => index.saturating_add(1).min(last),
        (Movement::Previous, Some(index)) => index.saturating_sub(1),
    })
}

pub(crate) fn typeahead_position(
    labels: &[String],
    current: Option<usize>,
    query: &str,
) -> Option<usize> {
    let query = query.to_lowercase();
    let is_extending_query = query.chars().count() > 1;
    let start = match current {
        Some(index) if is_extending_query => index,
        Some(index) => index.saturating_add(1),
        None => 0,
    };
    (0..labels.len())
        .filter_map(|offset| start.saturating_add(offset).checked_rem(labels.len()))
        .find(|&position| {
            labels
                .get(position)
                .is_some_and(|label| label.to_lowercase().starts_with(&query))
        })
}

fn menu_items(panel: &HtmlElement) -> Vec<HtmlElement> {
    let collection = panel.get_elements_by_class_name("menu-item");
    (0..collection.length())
        .filter_map(|index| collection.item(index))
        .filter_map(|element| element.dyn_into::<HtmlElement>().ok())
        .collect()
}

fn focused_position(items: &[HtmlElement]) -> Option<usize> {
    let active = document().active_element()?;
    items
        .iter()
        .position(|item| active.is_same_node(Some(item.as_ref())))
}

fn focus_element(element: &HtmlElement) {
    element.focus().unwrap_or_default();
}

fn focus_item(panel: &HtmlElement, movement: Movement) {
    let items = menu_items(panel);
    let target = moved_position(focused_position(&items), items.len(), movement);
    if let Some(item) = target.and_then(|position| items.get(position)) {
        focus_element(item);
    }
}

fn focus_typeahead_match(panel: &HtmlElement, query: &str) {
    let items = menu_items(panel);
    let labels: Vec<String> = items
        .iter()
        .map(|item| item.text_content().unwrap_or_default().trim().to_owned())
        .collect();
    let target = typeahead_position(&labels, focused_position(&items), query);
    if let Some(item) = target.and_then(|position| items.get(position)) {
        focus_element(item);
    }
}

fn activate_focused_item(panel: &HtmlElement) {
    let items = menu_items(panel);
    if let Some(item) = focused_position(&items).and_then(|position| items.get(position)) {
        item.click();
    }
}

pub(crate) fn is_typeahead_key(event: &KeyboardEvent, query_in_progress: bool) -> bool {
    let key = event.key();
    let is_single_character = key.chars().count() == 1;
    let has_modifier = event.ctrl_key() || event.meta_key() || event.alt_key();
    is_single_character && !has_modifier && (key != " " || query_in_progress)
}

#[derive(Clone, Copy)]
struct MenuState {
    popover: NativePopover,
    trigger: NodeRef<Button>,
}

impl MenuState {
    fn open_and_focus(self, movement: Option<Movement>) {
        self.popover.open.set(true);
        request_animation_frame(move || {
            let Some(panel) = self.popover.panel.try_get_untracked().flatten() else {
                return;
            };
            match movement {
                Some(movement) => focus_item(&panel, movement),
                None => focus_element(&panel),
            }
        });
    }

    fn close(self) {
        self.popover.open.set(false);
    }

    fn is_open(self) -> bool {
        self.popover.open.get_untracked()
    }

    fn close_and_refocus(self) {
        self.close();
        if let Some(trigger) = self.trigger.get_untracked() {
            focus_element(&trigger);
        }
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn OverflowMenu(entries: Vec<MenuEntry>) -> impl IntoView {
    menu(
        &icon_button_class(ButtonTone::Secondary, ButtonSize::Standard),
        Some("More Actions"),
        icons::icon(icons::LucideGlyph::Ellipsis, icons::IconSize::Large),
        entries,
    )
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn DropdownMenu(label: &'static str, entries: Vec<MenuEntry>) -> impl IntoView {
    let content = view! {
        {label}
        {icons::icon(
            icons::LucideGlyph::ChevronDown,
            icons::IconSize::Standard.with(icons::IconTone::Faded),
        )}
    }
    .into_any();
    menu(
        &button_class(ButtonTone::Secondary, ButtonSize::Standard),
        None,
        content,
        entries,
    )
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn RowActions(
    #[prop(optional)] on_edit: Option<Callback<()>>,
    #[prop(default = "Edit")] edit_label: &'static str,
    #[prop(optional_no_strip)] on_more: Option<Callback<()>>,
    #[prop(default = "More")] more_label: &'static str,
    #[prop(optional)] on_delete: Option<Callback<()>>,
    #[prop(default = "Delete")] delete_label: &'static str,
    #[prop(optional, into)] delete_question: Option<String>,
    #[prop(optional)] entries: Vec<MenuEntry>,
) -> impl IntoView {
    let compact_ghost = icon_button_class(ButtonTone::Ghost, ButtonSize::Compact);
    let edit_class = compact_ghost.clone();
    let more_class = compact_ghost.clone();
    let more_button = on_more.map(|on_more| {
        view! {
            <Tooltip label=more_label>
                <button
                    type="button"
                    class=more_class
                    aria-label=more_label
                    on:click=move |_| on_more.run(())
                >
                    {icons::icon(
                        icons::LucideGlyph::Ellipsis,
                        icons::IconSize::Standard.with(icons::IconTone::Subdued),
                    )}
                </button>
            </Tooltip>
        }
    });
    let edit_button = on_edit.map(|on_edit| {
        view! {
            <Tooltip label=edit_label>
                <button
                    type="button"
                    class=edit_class
                    aria-label=edit_label
                    on:click=move |_| on_edit.run(())
                >
                    {icons::icon(
                        icons::LucideGlyph::Pencil,
                        icons::IconSize::Standard.with(icons::IconTone::Subdued),
                    )}
                </button>
            </Tooltip>
        }
    });
    let delete_class = format!("{compact_ghost} {DESTRUCTIVE_BUTTON_CLASS}");
    let delete_button = on_delete.map(|on_delete| {
        let confirming = RwSignal::new(false);
        let question = delete_question.unwrap_or_else(|| DEFAULT_DELETE_QUESTION.to_owned());
        view! {
            <Tooltip label=delete_label>
                <button
                    type="button"
                    class=delete_class
                    aria-label=delete_label
                    on:click=move |_| confirming.set(true)
                >
                    {icons::icon(icons::LucideGlyph::Trash, DESTRUCTIVE_ICON_CLASS)}
                </button>
            </Tooltip>
            <ConfirmDialog
                open=confirming
                title=format!("{delete_label}?")
                body=question
                confirm_label=delete_label
                tone=ButtonTone::Danger
                on_confirm=on_delete
            />
        }
    });
    let overflow = (!entries.is_empty()).then(|| {
        menu(
            &compact_ghost,
            Some("More Actions"),
            icons::icon(
                icons::LucideGlyph::Ellipsis,
                icons::IconSize::Standard.with(icons::IconTone::Subdued),
            ),
            entries,
        )
    });
    view! {
        <div
            class="flex gap-0.5 justify-end items-center -my-1.5"
            on:click=|event: MouseEvent| event.stop_propagation()
        >
            {edit_button}
            {more_button}
            {delete_button}
            {overflow}
        </div>
    }
    .into_any()
}

/// Follows the WAI-ARIA menu button pattern
/// (<https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/>) with roving
/// focus, so the highlighted item is the focused element.
#[expect(
    clippy::too_many_lines,
    reason = "one widget: the trigger, the panel, and their key handling belong together"
)]
pub(crate) fn menu(
    trigger_class: &str,
    accessible_label: Option<&'static str>,
    trigger_content: AnyView,
    entries: Vec<MenuEntry>,
) -> AnyView {
    let state = MenuState {
        popover: NativePopover::new(RwSignal::new(false)),
        trigger: NodeRef::new(),
    };
    let typeahead_query = StoredValue::new(String::new());
    let reset_typeahead = use_timeout_fn(
        move |()| typeahead_query.set_value(String::new()),
        TYPEAHEAD_RESET_DELAY_MILLISECONDS,
    )
    .start;

    let on_trigger_keydown = move |event: KeyboardEvent| {
        let movement = match event.key().as_str() {
            "Enter" | " " | "ArrowDown" => Movement::First,
            "ArrowUp" => Movement::Last,
            _ => return,
        };
        event.prevent_default();
        state.open_and_focus(Some(movement));
    };

    let on_trigger_click = move |_: MouseEvent| {
        if state.is_open() {
            state.close_and_refocus();
        } else {
            state.open_and_focus(None);
        }
    };

    let extend_typeahead = move |panel: &HtmlElement, key: &str| {
        typeahead_query.update_value(|query| query.push_str(key));
        focus_typeahead_match(panel, &typeahead_query.get_value());
        reset_typeahead(());
    };

    let on_panel_keydown = move |event: KeyboardEvent| {
        let Some(panel) = state.popover.panel.get_untracked() else {
            return;
        };
        let query_in_progress = typeahead_query.with_value(|query| !query.is_empty());
        let movement = match event.key().as_str() {
            "ArrowDown" => Some(Movement::Next),
            "ArrowUp" => Some(Movement::Previous),
            "Home" | "PageUp" => Some(Movement::First),
            "End" | "PageDown" => Some(Movement::Last),
            _ => None,
        };
        if let Some(movement) = movement {
            event.prevent_default();
            focus_item(&panel, movement);
            return;
        }
        if is_typeahead_key(&event, query_in_progress) {
            event.prevent_default();
            extend_typeahead(&panel, &event.key());
            return;
        }
        match event.key().as_str() {
            "Enter" | " " => {
                event.prevent_default();
                activate_focused_item(&panel);
            }
            "Escape" => {
                event.prevent_default();
                event.stop_propagation();
                state.close_and_refocus();
            }
            "Tab" => state.close_and_refocus(),
            _ => {}
        }
    };

    let on_panel_toggle = move |_| {
        let focus_was_inside = state
            .popover
            .panel
            .get_untracked()
            .is_none_or(|panel| focus_is_within_or_lost(&panel));
        if state.popover.closed_by_the_browser() && focus_was_inside {
            if let Some(trigger) = state.trigger.get_untracked() {
                focus_element(&trigger);
            }
        }
    };

    let on_panel_mouseleave = move |_: MouseEvent| {
        if let Some(panel) = state.popover.panel.get_untracked() {
            if state.is_open() {
                focus_element(&panel);
            }
        }
    };

    let entries = entries
        .into_iter()
        .map(|entry| menu_entry(state, entry))
        .collect_view();

    let trigger_tooltip = TooltipControl::enabled_when(Signal::derive(move || {
        accessible_label.is_some() && !state.popover.open.get()
    }));
    let trigger = state.trigger;
    view! {
        <div class="relative">
            <button
                type="button"
                node_ref=state.trigger
                style=state.popover.trigger_style()
                aria-haspopup="menu"
                aria-label=accessible_label
                on:mouseenter=move |_| trigger_tooltip.show_after_delay()
                on:mouseleave=move |_| trigger_tooltip.hide()
                on:pointerdown=move |_| trigger_tooltip.hide()
                on:focusin=move |event: FocusEvent| {
                    if focus_is_visible(&event) {
                        trigger_tooltip.show_now();
                    }
                }
                on:focusout=while_mounted(move |_| trigger_tooltip.hide())
                aria-expanded=move || state.popover.open.get().to_string()
                class=format!("{trigger_class} aria-expanded:bg-gray-100")
                on:keydown=on_trigger_keydown
                on:keyup=|event: KeyboardEvent| {
                    if event.key() == " " {
                        event.prevent_default();
                    }
                }
                on:click=on_trigger_click
            >
                {trigger_content}
            </button>
            {trigger_tooltip
                .bubble(
                    Signal::stored(accessible_label.unwrap_or_default().to_owned()),
                    move || trigger.get_untracked().map(Into::into),
                    TooltipPosition::default(),
                )}
            <div
                role="menu"
                tabindex="-1"
                node_ref=state.popover.panel
                popover=LIGHT_DISMISS.popover_attribute()
                data-blocks-page=LIGHT_DISMISS.blocks_page_attribute()
                data-popover-panel=PanelAlignment::End.attribute()
                class=format!(
                    "w-max min-w-48 max-w-[calc(100vw-1rem)] rounded-xl border border-edge bg-surface p-1 text-sm/6 shadow-lg focus:outline-none {PANEL_MOTION_CLASS}",
                )
                style=state.popover.panel_style(PANEL_GAP_PIXELS)
                on:toggle=on_panel_toggle
                on:keydown=on_panel_keydown
                on:mousedown=|event: MouseEvent| event.prevent_default()
                on:mouseleave=on_panel_mouseleave
            >
                {entries}
            </div>
        </div>
    }
    .into_any()
}

fn menu_entry(state: MenuState, entry: MenuEntry) -> AnyView {
    match entry {
        MenuEntry::Item(item) => menu_item(state, item),
        MenuEntry::Separator => {
            view! { <div role="separator" class="my-1 h-px bg-edge"></div> }.into_any()
        }
        MenuEntry::Section { heading, items } => {
            let items = items
                .into_iter()
                .map(|item| menu_item(state, item))
                .collect_view();
            view! {
                <div role="group" aria-label=heading>
                    <div
                        aria-hidden="true"
                        class="px-3 pt-1.5 pb-1 text-xs font-medium text-gray-500"
                    >
                        {heading}
                    </div>
                    {items}
                </div>
            }
            .into_any()
        }
    }
}

fn item_content(item: &MenuItem) -> AnyView {
    view! {
        {icons::icon(item.glyph, item_icon_class(item.danger))}
        {item.label}
        {item
            .shortcut
            .map(|keys| {
                view! {
                    <kbd class="invisible pl-6 ml-auto font-sans text-xs text-gray-500 group-focus:visible">
                        {keys}
                    </kbd>
                }
            })}
    }
    .into_any()
}

pub(crate) fn focus_on_hover(event: &MouseEvent) {
    let hovered = event
        .current_target()
        .and_then(|target| target.dyn_into::<HtmlElement>().ok());
    let Some(hovered) = hovered else {
        return;
    };
    let already_focused = document()
        .active_element()
        .is_some_and(|active| active.is_same_node(Some(hovered.as_ref())));
    if !already_focused {
        focus_element(&hovered);
    }
}

fn menu_item(state: MenuState, item: MenuItem) -> AnyView {
    (move || {
        if item.is_disabled() {
            disabled_menu_item(&item)
        } else {
            enabled_menu_item(state, item.clone())
        }
    })
    .into_any()
}

fn disabled_menu_item(item: &MenuItem) -> AnyView {
    let reason_id = format!("menu-item-{}-reason", ElementKey::next());
    let reason = item.reason_unavailable.get();
    let described_by = reason.as_ref().map(|_| reason_id.clone());
    let reason = reason.map(|reason| {
        view! {
            <p
                id=reason_id
                class="px-3 pb-1.5 pl-9 text-xs text-gray-500 whitespace-normal max-w-64"
            >
                {reason}
            </p>
        }
    });
    view! {
        <div role="none">
            <div
                role="menuitem"
                aria-disabled="true"
                aria-describedby=described_by
                tabindex="-1"
                class="flex gap-2 items-center py-1.5 px-3 w-full text-left text-gray-700 whitespace-nowrap rounded-lg opacity-50 cursor-not-allowed focus:bg-gray-100 focus:outline-none menu-item"
                on:mousemove=|event: MouseEvent| focus_on_hover(&event)
            >
                {item_content(item)}
            </div>
            {reason}
        </div>
    }
    .into_any()
}

fn enabled_menu_item(state: MenuState, item: MenuItem) -> AnyView {
    let content = item_content(&item);
    let class = item.class();
    match item.target {
        MenuTarget::Action(on_select) => view! {
            <button
                type="button"
                role="menuitem"
                tabindex="-1"
                class=class
                on:mousemove=|event: MouseEvent| focus_on_hover(&event)
                on:click=move |_| {
                    state.close_and_refocus();
                    on_select();
                }
            >
                {content}
            </button>
        }
        .into_any(),
        MenuTarget::Download(href) => view! {
            <a
                href=move || href.get()
                download
                role="menuitem"
                tabindex="-1"
                class=class
                on:mousemove=|event: MouseEvent| focus_on_hover(&event)
                on:click=move |_| state.close_and_refocus()
            >
                {content}
            </a>
        }
        .into_any(),
        MenuTarget::Link(href) => view! {
            <a
                href=href
                role="menuitem"
                tabindex="-1"
                class=class
                on:mousemove=|event: MouseEvent| focus_on_hover(&event)
                on:click=move |_| state.close()
            >
                {content}
            </a>
        }
        .into_any(),
        MenuTarget::ExternalLink(href) => view! {
            <a
                href=href
                target="_blank"
                rel="noopener noreferrer"
                role="menuitem"
                tabindex="-1"
                class=class
                on:mousemove=|event: MouseEvent| focus_on_hover(&event)
                on:click=move |_| state.close()
            >
                {content}
            </a>
        }
        .into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn moves_down_from_nothing_to_the_first_item() {
        assert_eq!(moved_position(None, 3, Movement::Next), Some(0));
    }

    #[test]
    fn moves_up_from_nothing_to_the_last_item() {
        assert_eq!(moved_position(None, 3, Movement::Previous), Some(2));
    }

    #[test]
    fn stops_at_either_end_of_the_menu() {
        assert_eq!(moved_position(Some(2), 3, Movement::Next), Some(2));
        assert_eq!(moved_position(Some(0), 3, Movement::Previous), Some(0));
    }

    #[test]
    fn jumps_to_either_end_from_anywhere() {
        assert_eq!(moved_position(Some(1), 3, Movement::First), Some(0));
        assert_eq!(moved_position(Some(1), 3, Movement::Last), Some(2));
    }

    #[test]
    fn moves_nowhere_in_an_empty_menu() {
        assert_eq!(moved_position(None, 0, Movement::Next), None);
    }

    #[test]
    fn typeahead_finds_the_first_item_starting_with_the_letter() {
        let names = labels(&["Edit", "Duplicate", "Delete"]);
        assert_eq!(typeahead_position(&names, None, "d"), Some(1));
    }

    #[test]
    fn repeating_a_letter_cycles_through_its_matches() {
        let names = labels(&["Edit", "Duplicate", "Delete"]);
        assert_eq!(typeahead_position(&names, Some(1), "d"), Some(2));
        assert_eq!(typeahead_position(&names, Some(2), "d"), Some(1));
    }

    #[test]
    fn typing_more_letters_narrows_from_the_current_item() {
        let names = labels(&["Edit", "Duplicate", "Delete"]);
        assert_eq!(typeahead_position(&names, Some(1), "du"), Some(1));
        assert_eq!(typeahead_position(&names, Some(1), "de"), Some(2));
    }

    #[test]
    fn typeahead_ignores_case_and_misses_cleanly() {
        let names = labels(&["Edit", "Duplicate"]);
        assert_eq!(typeahead_position(&names, None, "E"), Some(0));
        assert_eq!(typeahead_position(&names, None, "x"), None);
    }
}

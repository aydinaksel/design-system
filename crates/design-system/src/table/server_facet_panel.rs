use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use crate::button::{button_class, ButtonSize, ButtonTone};
use crate::dialog::show_modal_while_mounted;
use crate::filter_chip::SELECTED_COUNT_CLASS;
use crate::icons;
use crate::layout_motion::SlidingHeight;
use crate::multi_select_list::{
    loading_options, MultiSelectList, MultiSelectOption, OPTION_END_INSET_CLASS,
    SCROLLBAR_GUTTER_CLASS,
};
use crate::tooltip::Tooltip;

use super::data_table::{BODY_MAX_HEIGHT_CLASS, HEADER_RULE_CLASS};
use super::url_query::UrlTableQuery;
use table_query::LoadedFacetValues;
use table_query::TableQuery;

#[derive(Clone, Copy)]
pub struct ServerFacet {
    pub column_key: &'static str,
    pub label: &'static str,
}

impl ServerFacet {
    #[must_use]
    pub const fn new(column_key: &'static str, label: &'static str) -> Self {
        Self { column_key, label }
    }
}

const CLEAR_ALL_SIZE: ButtonSize = ButtonSize::Dense;

fn selected_count(query: UrlTableQuery, column_key: &str) -> usize {
    query.with(|query| {
        query
            .selected_filter_values(column_key)
            .map_or(0, BTreeSet::len)
    })
}

fn count_badge(count: usize) -> AnyView {
    if count == 0 {
        return ().into_any();
    }
    view! { <span class=SELECTED_COUNT_CLASS>{count}</span> }.into_any()
}

fn clear_all_button(query: UrlTableQuery) -> AnyView {
    let button = move || {
        view! {
            <button
                type="button"
                class=button_class(ButtonTone::Subtle, CLEAR_ALL_SIZE)
                on:click=move |_| query.update(TableQuery::clear_all_column_filters)
            >
                {icons::contained(icons::LucideGlyph::X)}
                "Clear All"
            </button>
        }
    };
    (move || (query.with(TableQuery::filtered_column_count) > 0).then(button)).into_any()
}

fn facet_groups(
    facets: StoredValue<Vec<ServerFacet>>,
    query: UrlTableQuery,
    facet_values: Signal<LoadedFacetValues>,
) -> AnyView {
    let groups = move || {
        facets.with_value(|all| {
            all.iter()
                .map(|facet| {
                    view! { <ServerFacetGroup facet=*facet query=query facet_values=facet_values /> }
                })
                .collect_view()
        })
    };
    view! {
        <div class="overflow-y-auto overscroll-contain flex-1 min-h-0 divide-y divide-divider [scrollbar-width:thin]">
            {groups}
        </div>
    }
    .into_any()
}

#[cfg(feature = "hydrate")]
fn narrow_viewport() -> bool {
    const PHONE_BREAKPOINT: &str = "(max-width: 639px)";
    web_sys::window()
        .and_then(|window| window.match_media(PHONE_BREAKPOINT).ok().flatten())
        .is_some_and(|query| query.matches())
}

#[cfg(not(feature = "hydrate"))]
fn narrow_viewport() -> bool {
    false
}

#[derive(Clone, Copy)]
pub struct FacetControls {
    facets: StoredValue<Vec<ServerFacet>>,
    query: UrlTableQuery,
    facet_values: Signal<LoadedFacetValues>,
    matching_rows: Option<Signal<Option<u64>>>,
    collapsed: RwSignal<bool>,
    sheet_open: RwSignal<bool>,
}

impl FacetControls {
    #[must_use]
    pub fn new(
        facets: Vec<ServerFacet>,
        query: UrlTableQuery,
        facet_values: Signal<LoadedFacetValues>,
        matching_rows: Option<Signal<Option<u64>>>,
    ) -> Self {
        Self {
            facets: StoredValue::new(facets),
            query,
            facet_values,
            matching_rows,
            collapsed: RwSignal::new(false),
            sheet_open: RwSignal::new(false),
        }
    }

    #[must_use]
    pub fn hidden_until_opened(self) -> Self {
        self.collapsed.set(true);
        self
    }

    fn groups(self) -> AnyView {
        facet_groups(self.facets, self.query, self.facet_values)
    }

    fn active_filter_count(self) -> usize {
        self.query.with(TableQuery::filtered_column_count)
    }

    #[must_use]
    pub fn toggle_button(self, extra_class: &'static str) -> AnyView {
        let wrapper_class = move || {
            let visibility = if self.collapsed.get() {
                "flex"
            } else {
                "flex sm:hidden"
            };
            format!("{visibility} {extra_class}")
        };
        view! {
            <div class=wrapper_class>
                <button
                    type="button"
                    class=button_class(ButtonTone::Secondary, ButtonSize::Standard)
                    aria-haspopup="dialog"
                    on:click=move |_| {
                        if narrow_viewport() {
                            self.sheet_open.set(true);
                        } else {
                            self.collapsed.set(false);
                        }
                    }
                >
                    {icons::contained(icons::LucideGlyph::Funnel)}
                    "Filters"
                    {move || count_badge(self.active_filter_count())}
                </button>
            </div>
        }
        .into_any()
    }

    #[must_use]
    pub fn rail(self, fill_height: bool) -> AnyView {
        view! {
            {move || {
                if self.collapsed.get() { ().into_any() } else { self.expanded_rail(fill_height) }
            }}
            {self.phone_sheet()}
        }
        .into_any()
    }

    fn expanded_rail(self, fill_height: bool) -> AnyView {
        let (rail_class, panel_height_class) = if fill_height {
            (
                "hidden sm:flex sm:w-64 sm:shrink-0 sm:min-h-0 sm:flex-col",
                "sm:min-h-0 sm:flex-initial",
            )
        } else {
            ("hidden sm:block sm:w-64 sm:shrink-0", BODY_MAX_HEIGHT_CLASS)
        };
        let panel_class = format!(
            "flex {panel_height_class} flex-col overflow-hidden rounded-xl border border-edge bg-surface"
        );
        let header_class = format!(
            "flex h-table-header shrink-0 items-center justify-between gap-2 bg-gray-50 pl-3 pr-2 {HEADER_RULE_CLASS}"
        );
        view! {
            <div class=rail_class>
                <div class=panel_class>
                    <div class=header_class>
                        <h2 class="text-label">"Filters"</h2>
                        <div class="flex gap-2 items-center">
                            {clear_all_button(self.query)} <Tooltip label="Hide Filters">
                                <button
                                    type="button"
                                    class="p-1 text-gray-400 rounded cursor-pointer hover:text-gray-700 hover:bg-gray-200"
                                    aria-label="Hide Filters"
                                    on:click=move |_| self.collapsed.set(true)
                                >
                                    {icons::icon(
                                        icons::LucideGlyph::PanelLeftClose,
                                        icons::IconSize::Standard,
                                    )}
                                </button>
                            </Tooltip>
                        </div>
                    </div>
                    {self.groups()}
                </div>
            </div>
        }
        .into_any()
    }

    fn phone_sheet(self) -> AnyView {
        let sheet_open = self.sheet_open;

        let close_button: NodeRef<leptos::html::Button> = NodeRef::new();
        Effect::new(move |_| {
            if let Some(button) = close_button.get() {
                button.focus().unwrap_or_default();
            }
        });

        let show_results_label = move || match self.matching_rows.and_then(|rows| rows.get()) {
            Some(count) => format!("Show {count} results"),
            None => "Show Results".to_string(),
        };

        (move || {
            if !sheet_open.get() {
                return ().into_any();
            }
            let sheet: NodeRef<leptos::html::Dialog> = NodeRef::new();
            show_modal_while_mounted(sheet);
            view! {
                <dialog
                    node_ref=sheet
                    aria-label="Filters"
                    class="flex-col p-0 m-0 w-screen max-w-none text-gray-900 border-0 h-dvh max-h-none bg-surface open:flex"
                    on:cancel=move |event: leptos::ev::Event| {
                        event.prevent_default();
                        sheet_open.set(false);
                    }
                >
                    <div class="flex gap-2 justify-between items-center py-3 px-4 border-b shrink-0 border-edge">
                        <h2 class="text-base font-semibold text-gray-900">"Filters"</h2>
                        <div class="flex gap-3 items-center">
                            {clear_all_button(self.query)}
                            <button
                                type="button"
                                node_ref=close_button
                                class="p-1.5 text-gray-500 rounded cursor-pointer hover:text-gray-800 hover:bg-gray-100"
                                aria-label="Close Filters"
                                on:click=move |_| sheet_open.set(false)
                            >
                                {icons::icon(icons::LucideGlyph::X, icons::IconSize::Large)}
                            </button>
                        </div>
                    </div>
                    {self.groups()}
                    <div class="p-4 border-t shrink-0 border-edge">
                        <button
                            type="button"
                            class=format!(
                                "{} w-full",
                                button_class(ButtonTone::Primary, ButtonSize::Standard),
                            )
                            on:click=move |_| sheet_open.set(false)
                        >
                            {show_results_label}
                        </button>
                    </div>
                </dialog>
            }
            .into_any()
        })
        .into_any()
    }
}

fn offered_options(facet_values: &LoadedFacetValues, column_key: &str) -> Vec<MultiSelectOption> {
    let Some(Ok(all)) = facet_values else {
        return Vec::new();
    };
    all.iter()
        .find(|values| values.column_key == column_key)
        .map(|values| {
            values
                .values
                .iter()
                .map(|offered| MultiSelectOption {
                    value: offered.value.clone(),
                    label: offered.label().to_string(),
                    row_count: Some(offered.row_count),
                })
                .collect()
        })
        .unwrap_or_default()
}

#[component]
fn ServerFacetGroup(
    facet: ServerFacet,
    query: UrlTableQuery,
    facet_values: Signal<LoadedFacetValues>,
) -> impl IntoView {
    let column_key = facet.column_key;
    let open = RwSignal::new(query.with_untracked(|query| query.is_column_filtered(column_key)));
    let loaded = Memo::new(move |_| facet_values.with(Option::is_some));
    let options =
        Memo::new(move |_| facet_values.with(|values| offered_options(values, column_key)));
    let selected = Signal::derive(move || {
        query.with(|query| {
            query
                .selected_filter_values(column_key)
                .cloned()
                .unwrap_or_default()
        })
    });
    let on_toggle = Callback::new(move |value: String| {
        let every_value: BTreeSet<String> =
            options.with_untracked(|all| all.iter().map(|option| option.value.clone()).collect());
        let mut chosen = selected.get_untracked();
        if !chosen.remove(&value) {
            chosen.insert(value);
        }
        query.update(|query| {
            if chosen.is_empty() || chosen == every_value {
                query.clear_column_filter(column_key);
            } else {
                query.set_column_filter(column_key, chosen);
            }
        });
    });
    let on_clear =
        Callback::new(move |()| query.update(|query| query.clear_column_filter(column_key)));

    let body = move || {
        if !open.get() {
            return ().into_any();
        }
        if !loaded.get() {
            return view! { <div class="pb-1">{loading_options()}</div> }.into_any();
        }
        view! {
            <div class="pb-1">
                <MultiSelectList
                    options=options
                    selected=selected
                    on_toggle=on_toggle
                    on_clear=on_clear
                    label=facet.label
                />
            </div>
        }
        .into_any()
    };

    let on_toggle_details = move |event: leptos::ev::Event| {
        let opened = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|details| details.has_attribute("open"));
        if open.get_untracked() != opened {
            open.set(opened);
        }
    };

    view! {
        <details
            class="group/expander details-motion"
            prop:open=move || open.get()
            on:toggle=on_toggle_details
        >
            <summary class=format!(
                "flex h-table-row w-full cursor-pointer list-none items-center gap-1.5 overflow-hidden pl-2 {OPTION_END_INSET_CLASS} {SCROLLBAR_GUTTER_CLASS} text-left text-sm font-medium text-gray-800 hover:bg-gray-50 [&::-webkit-details-marker]:hidden",
            )>
                {icons::expand_indicator(icons::ExpandMotion::TurnsDown, icons::IconSize::Standard)}
                <span class="flex-1 min-w-0 truncate">{facet.label}</span>
                {move || count_badge(selected_count(query, column_key))}
            </summary>
            <SlidingHeight>{body}</SlidingHeight>
        </details>
    }
    .into_any()
}

pub fn facet_values_loader<LoadFn, LoadFuture, LoadError>(
    load: LoadFn,
    query: UrlTableQuery,
) -> Signal<LoadedFacetValues>
where
    LoadFn: Fn(TableQuery) -> LoadFuture + Clone + Send + Sync + 'static,
    LoadFuture: std::future::Future<Output = Result<Vec<table_query::FacetValues>, LoadError>>
        + Send
        + 'static,
    LoadError: ToString,
{
    let values = LocalResource::new(move || {
        let load = load.clone();
        let filters = query.with(TableQuery::filters_only);
        async move { load(filters).await.map_err(|error| error.to_string()) }
    });
    let latest: RwSignal<LoadedFacetValues> = RwSignal::new(None);
    Effect::new(move |_| {
        latest.set(values.try_get().flatten());
    });
    latest.into()
}

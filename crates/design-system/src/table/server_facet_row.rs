use std::collections::BTreeSet;
use std::sync::Arc;

use leptos::prelude::*;
use table_query::{FilterValue, TableQuery};

use crate::icons;
use crate::layout_motion::SlidingHeight;
use crate::multi_select_list::{loading_options, MultiSelectList, MultiSelectOption};
use crate::popover::{use_popover, Popover, PopoverContent, PopoverTrigger};

use super::facet_row::MENU_WIDTH_CLASS;
use super::facet_row::{clear_all_facets_button, facet_trigger_class, selected_count_badge};
use super::layout::ServerFiltering;
use super::url_query::UrlTableQuery;

#[derive(Clone, Copy)]
pub(super) struct FacetColumn {
    pub key: &'static str,
    pub header: &'static str,
}

#[derive(Clone)]
pub(super) struct ServerFacetRow {
    pub columns: Arc<[FacetColumn]>,
    pub query: UrlTableQuery,
    pub filtering: ServerFiltering,
}

fn selected_values(query: UrlTableQuery, column_key: &str) -> BTreeSet<String> {
    query.with(|query| {
        query
            .selected_filter_values(column_key)
            .cloned()
            .unwrap_or_default()
    })
}

fn toggle_value(query: UrlTableQuery, column_key: &str, value: String) {
    let mut selected = selected_values(query, column_key);
    if !selected.remove(&value) {
        selected.insert(value);
    }
    query.update(|query| {
        if selected.is_empty() {
            query.clear_column_filter(column_key);
        } else {
            query.set_column_filter(column_key, selected);
        }
    });
}

impl ServerFacetRow {
    pub(super) fn render(&self) -> Option<AnyView> {
        if self.columns.is_empty() {
            return None;
        }
        let buttons = self
            .columns
            .iter()
            .map(|column| self.facet_button(*column))
            .collect_view();
        let query = self.query;
        let any_selected =
            Signal::derive(move || query.with(|query| query.filtered_column_count() > 0));
        let clear_all = clear_all_facets_button(any_selected, move || {
            query.update(TableQuery::clear_all_column_filters);
        });
        Some(
            view! { <div class="flex flex-wrap gap-2 items-center">{buttons} {clear_all}</div> }
                .into_any(),
        )
    }

    fn facet_button(&self, column: FacetColumn) -> AnyView {
        let query = self.query;
        let filtering = self.filtering;
        let selected_count = Signal::derive(move || selected_values(query, column.key).len());
        let menu = move || facet_menu(query, filtering, column);
        view! {
            <Popover>
                <PopoverTrigger class=Signal::derive(move || {
                    facet_trigger_class(selected_count.get())
                })>
                    {column.header} {move || selected_count_badge(selected_count.get())}
                    {icons::contained(icons::LucideGlyph::ChevronDown)}
                </PopoverTrigger>
                <PopoverContent class=MENU_WIDTH_CLASS unpadded=true>
                    {menu}
                </PopoverContent>
            </Popover>
        }
        .into_any()
    }
}

fn other_filters(query: UrlTableQuery, column_key: &str) -> TableQuery {
    query.with(|query| {
        let mut other_filters = query.filters_only();
        other_filters.clear_column_filter(column_key);
        other_filters
    })
}

fn offered_options(values: Vec<FilterValue>) -> Vec<MultiSelectOption> {
    values
        .into_iter()
        .map(|value| MultiSelectOption {
            label: value.label().to_owned(),
            row_count: Some(value.row_count),
            value: value.value,
        })
        .collect()
}

fn value_list(query: UrlTableQuery, column: FacetColumn, values: Vec<FilterValue>) -> AnyView {
    let selected = Signal::derive(move || selected_values(query, column.key));
    let on_toggle = Callback::new(move |value: String| toggle_value(query, column.key, value));
    let on_clear = Callback::new(move |()| {
        query.update(|query| query.clear_column_filter(column.key));
    });
    view! {
        <MultiSelectList
            options=Signal::stored(offered_options(values))
            selected=selected
            on_toggle=on_toggle
            on_clear=on_clear
            label=column.header
        />
    }
    .into_any()
}

fn facet_menu(query: UrlTableQuery, filtering: ServerFiltering, column: FacetColumn) -> AnyView {
    let popover = use_popover();
    let offered = LocalResource::new(move || {
        let load_values = filtering.load_values.get_value();
        let other_filters = other_filters(query, column.key);
        async move { load_values(column.key.to_owned(), other_filters).await }
    });
    let loaded_menu = move || {
        Suspend::new(async move {
            match offered.await {
                Ok(values) => {
                    if let Some(popover) = popover {
                        popover.focus_arrived_content();
                    }
                    value_list(query, column, values)
                }
                Err(message) => {
                    view! { <p class="py-2 px-3 text-xs text-red-600">{message}</p> }.into_any()
                }
            }
        })
    };
    view! {
        <SlidingHeight>
            <Transition fallback=loading_options>{loaded_menu}</Transition>
        </SlidingHeight>
    }
    .into_any()
}

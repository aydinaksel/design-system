use std::future::Future;

use leptos::prelude::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use table_query::Page;

use super::calendar_view::month_query;
use super::column::Column;
use super::data_table::{DataTable, RowAttribute, RowReplacement, Search};
use super::layout::{ServerFiltering, ServerLayout, ServerRows};
use super::line_items::{EditedTable, RowEditing};
use super::row_selection::RowSelection;
use super::server_facet_panel::{FacetControls, ServerFacet};
use super::url_query::UrlTableQuery;
use crate::tabs::PageView;
use table_query::TableQuery;
use table_query::{FilterValue, LoadedFacetValues, LoadedFilterValues};

type LoadedRows<Row> = Signal<Option<Result<Vec<Row>, String>>>;

type FilterValuesFuture =
    std::pin::Pin<Box<dyn Future<Output = Result<Vec<FilterValue>, String>> + Send>>;

pub type FilterValuesLoader =
    std::sync::Arc<dyn Fn(String, TableQuery) -> FilterValuesFuture + Send + Sync>;

pub fn filter_values_loader<LoadFn, LoadFuture, LoadError>(load: LoadFn) -> FilterValuesLoader
where
    LoadFn: Fn(String, TableQuery) -> LoadFuture + Clone + Send + Sync + 'static,
    LoadFuture: Future<Output = Result<Vec<FilterValue>, LoadError>> + Send + 'static,
    LoadError: ToString,
{
    std::sync::Arc::new(move |column_key, query| {
        let load = load.clone();
        Box::pin(async move {
            load(column_key, query)
                .await
                .map_err(|error| error.to_string())
        })
    })
}

fn requested_filter_values(
    load_filter_values: Option<FilterValuesLoader>,
    table_query: UrlTableQuery,
    filter_column_request: RwSignal<Option<String>>,
) -> Signal<LoadedFilterValues> {
    let Some(loader) = load_filter_values else {
        return Signal::derive(|| None);
    };
    let requested = Resource::new(
        move || {
            let column_key = filter_column_request.get();
            let mut query = table_query.with(TableQuery::filters_only);
            if let Some(open_column) = column_key.as_deref() {
                query.column_filters.remove(open_column);
            }
            (column_key, query)
        },
        move |(column_key, query)| {
            let loader = loader.clone();
            async move {
                match column_key {
                    Some(column_key) => Some(loader(column_key, query).await),
                    None => None,
                }
            }
        },
    );
    Signal::derive(move || requested.try_get().flatten().flatten())
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "component props arrive by value"
)]
#[component]
pub fn ServerTable<Row, LoadFn, LoadFuture, LoadError>(
    columns: Vec<Column<Row>>,
    load: LoadFn,
    rows_per_page: u32,
    #[prop(optional, into)] search_placeholder: String,
    #[prop(optional, into)] empty_message: String,
    #[prop(optional)] row_href: Option<RowAttribute<Row>>,
    #[prop(optional)] row_class: Option<RowAttribute<Row>>,
    #[prop(optional)] sticky_first_column: bool,
    #[prop(optional)] fill_height: bool,
    #[prop(optional, into)] column_choices: MaybeProp<String>,
    /// The page's own controls that narrow the rows, such as a date, drawn
    /// beside the search.
    #[prop(optional, into)]
    filters: Option<ViewFn>,
    #[prop(optional, into)] toolbar: ViewFn,
    #[prop(optional)] views: Option<&'static [PageView]>,
    #[prop(optional)] load_filter_values: Option<FilterValuesLoader>,
    #[prop(optional)] facets: Option<Vec<ServerFacet>>,
    #[prop(optional, into)] facet_values: Option<Signal<LoadedFacetValues>>,
    #[prop(optional)] query: Option<UrlTableQuery>,
    #[prop(optional)] reload: Option<RwSignal<u32>>,
    #[prop(optional)] layout: ServerLayout<Row>,
    #[prop(optional, into)] editing: Option<RowEditing<Row>>,
    #[prop(optional_no_strip, into)] selection: Option<RowSelection<Row>>,
) -> impl IntoView
where
    Row: Clone + Send + Sync + Serialize + DeserializeOwned + 'static,
    LoadFn: Fn(TableQuery) -> LoadFuture + Clone + Send + Sync + 'static,
    LoadFuture: Future<Output = Result<Page<Row>, LoadError>> + Send + 'static,
    LoadError: ToString,
{
    let table_query =
        query.unwrap_or_else(|| super::url_query::url_synced_table_query(rows_per_page));

    let calendar_date_column = layout.calendar_date_column_key();
    let loaded_query = move || {
        let query = table_query.get();
        match calendar_date_column {
            Some(date_column_key) => month_query(query, date_column_key),
            None => query,
        }
    };
    let current_page = Resource::new_blocking(
        move || (loaded_query(), reload.map(|reload| reload.get())),
        move |(query, _)| {
            let load = load.clone();
            async move { load(query).await.map_err(|error| error.to_string()) }
        },
    );

    let page_rows: LoadedRows<Row> = Signal::derive(move || {
        current_page
            .try_get()
            .flatten()
            .map(|result| result.map(|page| page.rows))
    });

    let total_rows = Signal::derive(move || {
        current_page
            .try_get()
            .flatten()
            .and_then(Result::ok)
            .map(|page| page.total_rows)
    });

    let row_href = row_href.unwrap_or_else(|| std::sync::Arc::new(|_| String::new()));
    let row_class = row_class.unwrap_or_else(|| std::sync::Arc::new(|_| String::new()));

    let requested_column: RwSignal<Option<String>> = RwSignal::new(None);
    let filtering_is_enabled = load_filter_values.is_some();
    let filter_values = requested_filter_values(load_filter_values, table_query, requested_column);
    let server = ServerRows {
        query: table_query,
        rows_per_page,
        total_rows,
        filtering: filtering_is_enabled.then_some(ServerFiltering {
            requested_column,
            values: filter_values,
        }),
        calendar_date_column_key: calendar_date_column,
    };

    let facet_controls = facets
        .filter(|facets| !facets.is_empty())
        .zip(facet_values)
        .map(|(facets, facet_values)| {
            FacetControls::new(facets, table_query, facet_values, Some(total_rows))
        });
    let filter_toggle = facet_controls.map(|controls| controls.toggle_button(""));
    let edited_table = EditedTable {
        sticky_first_column,
        selectable: selection.is_some(),
    };
    let (columns, row_replacement, overlays, line_open) = match editing {
        Some(editing) => {
            let editable = editing.editable_rows(columns, page_rows, edited_table);
            (
                editable.columns,
                Some(editable.row_replacement),
                Some(editable.overlays),
                editable.line_open,
            )
        }
        None => (columns, None, None, Signal::stored(false)),
    };
    let row_replacement: RowReplacement<Row> =
        row_replacement.unwrap_or_else(|| std::sync::Arc::new(|_: &Row| None));

    view! {
        <DataTable
            rows=page_rows
            columns=columns
            search=Search::OnServer
            search_placeholder=search_placeholder
            empty_message=empty_message
            row_href=row_href
            row_class=row_class
            sticky_first_column=sticky_first_column
            fill_height=fill_height
            column_choices=column_choices
            on_retry=Callback::new(move |()| current_page.refetch())
            filters=filters.map(|filters| filters.run())
            toolbar=Some(toolbar.run())
            filter_toggle=filter_toggle
            views=views
            sidebar=facet_controls.map(|controls| controls.rail(fill_height))
            server=server
            layout=layout.row_layout()
            row_replacement=row_replacement
            selection=selection.map(|selection| selection.paused_while(line_open))
        />
        {overlays}
    }
    .into_any()
}

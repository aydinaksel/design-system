use std::sync::Arc;

use design_system::table::{Column, DataTable, RowAttribute, Search};
use design_system::ArrivingPage;
use design_system::{notify_success, PageHeader, RowActions, Tone};
use leptos::prelude::*;

use crate::fake_data::Stone;

#[cfg(feature = "ssr")]
const CLIENT_SIDE_TABLE_ROW_COUNT: usize = 200;

#[server]
pub async fn load_all_stones() -> Result<Vec<Stone>, ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(
        super::SIMULATED_LATENCY_MILLISECONDS,
    ))
    .await;
    Ok(crate::fake_data::generated::stones()
        .into_iter()
        .take(CLIENT_SIDE_TABLE_ROW_COUNT)
        .collect())
}

fn stone_columns() -> Vec<Column<Stone>> {
    vec![
        Column::text("code", "Code", |stone: &Stone| stone.code.clone())
            .sortable()
            .searchable(),
        Column::text("name", "Name", |stone: &Stone| stone.name.clone())
            .sortable()
            .searchable()
            .name_width(),
        Column::text("material", "Material", |stone: &Stone| {
            stone.material.clone()
        })
        .sortable()
        .filterable(),
        Column::text("finish", "Finish", |stone: &Stone| stone.finish.clone())
            .sortable()
            .filterable(),
        Column::text("warehouse", "Warehouse", |stone: &Stone| {
            stone.warehouse.clone()
        })
        .filterable()
        .hidden_by_default(),
        Column::quantity("on_hand", "On Hand", |stone: &Stone| Some(stone.on_hand)).sortable(),
        Column::badge("availability", "Availability", stone_availability)
            .sortable()
            .filterable(),
        Column::actions(stone_actions),
    ]
}

fn stone_actions(stone: &Stone) -> AnyView {
    let name = StoredValue::new(stone.name.clone());
    let announce = move |verb: &'static str| {
        Callback::new(move |()| notify_success(format!("{verb} {}", name.get_value())))
    };
    view! {
        <RowActions
            on_edit=announce("Editing")
            edit_label="Edit Stone"
            on_more=Some(announce("Pricing"))
            more_label="Edit Prices"
            on_delete=announce("Deleted")
            delete_label="Delete Stone"
        />
    }
    .into_any()
}

fn stone_availability(stone: &Stone) -> (&'static str, Tone) {
    if stone.on_hand > 0.0 {
        ("In Stock", Tone::Positive)
    } else {
        ("Out of Stock", Tone::Critical)
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn ClientSideTablePage() -> impl IntoView {
    let stones = Resource::new(|| (), |()| load_all_stones());
    let row_key: RowAttribute<Stone> = Arc::new(|stone: &Stone| stone.code.clone());
    let rows = Signal::derive(move || {
        stones
            .get()
            .map(|result| result.map_err(|error| error.to_string()))
    });

    view! {
        <ArrivingPage class="py-8 px-6 mx-auto max-w-screen-2xl sm:flex sm:flex-col sm:h-full">
            <PageHeader title="Client-Side Table" />
            <DataTable
                rows=rows
                columns=stone_columns()
                row_key=row_key
                fill_height=true
                search=Search::InMemory
                search_placeholder="Search Stones"
                empty_message="No stones found."
                column_choices="stones"
            />
        </ArrivingPage>
    }
    .into_any()
}

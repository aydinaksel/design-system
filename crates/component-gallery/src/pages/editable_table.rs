use std::collections::BTreeSet;
use std::sync::Arc;

use design_system::table::{
    url_synced_table_query, Column, LineCell, LineForm, LineIssue, LineSave, Page, RowAttribute,
    RowEditing, RowEditingSetup, RowSelection, ServerTable, TableQuery,
};
use design_system::ContentPage;
use design_system::{
    Combobox, ComboboxDisplay, ComboboxOption, ConfirmationQuestion, DatePicker, Input, InputKind,
    Listbox, ListboxOption,
};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::ROWS_PER_PAGE;
use crate::fake_data::Stone;

const FINISH_KEY: &str = "finish";
const WAREHOUSE_KEY: &str = "warehouse";
const ARRIVAL_KEY: &str = "arrival";
const ON_HAND_KEY: &str = "on_hand";
const FINISH_CHOICES: [&str; 4] = ["Polished", "Honed", "Tumbled", "Brushed"];
const WAREHOUSE_CHOICES: [&str; 3] = ["Paramount, CA", "Houston, TX", "Savannah, GA"];
const ARRIVAL_FORMAT: &str = "%Y-%m-%d";
const ARRIVAL_EDITING_WIDTH_CHARACTERS: u16 = 23;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StoneEdit {
    finish: String,
    warehouse: String,
    arrival: String,
    on_hand: String,
}

impl StoneEdit {
    fn of(stone: &Stone) -> Self {
        Self {
            finish: stone.finish.clone(),
            warehouse: stone.warehouse.clone(),
            arrival: stone.arrival.clone(),
            on_hand: stone.on_hand.to_string(),
        }
    }

    fn on_hand(&self) -> Option<f64> {
        self.on_hand
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|quantity| quantity.is_finite() && *quantity >= 0.0)
    }

    fn issues(&self) -> Vec<LineIssue<Self>> {
        let mut issues = Vec::new();
        if !FINISH_CHOICES.contains(&self.finish.as_str()) {
            issues.push(LineIssue {
                field: FINISH_KEY,
                message: "Choose a finish.".to_owned(),
                fixes: Vec::new(),
            });
        }
        if !WAREHOUSE_CHOICES.contains(&self.warehouse.as_str()) {
            issues.push(LineIssue {
                field: WAREHOUSE_KEY,
                message: "Choose a warehouse.".to_owned(),
                fixes: Vec::new(),
            });
        }
        if chrono::NaiveDate::parse_from_str(&self.arrival, ARRIVAL_FORMAT).is_err() {
            issues.push(LineIssue {
                field: ARRIVAL_KEY,
                message: "Choose an arrival date.".to_owned(),
                fixes: Vec::new(),
            });
        }
        if self.on_hand().is_none() {
            issues.push(LineIssue {
                field: ON_HAND_KEY,
                message: "Enter a quantity of zero or more.".to_owned(),
                fixes: Vec::new(),
            });
        }
        issues
    }
}

#[cfg(feature = "ssr")]
mod saved_edits {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex, PoisonError};

    use super::StoneEdit;
    use crate::fake_data::Stone;

    static EDITS: LazyLock<Mutex<HashMap<String, StoneEdit>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));

    pub(super) fn keep(code: String, edit: StoneEdit) {
        EDITS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(code, edit);
    }

    pub(super) fn apply(stone: &mut Stone) {
        let edits = EDITS.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(edit) = edits.get(&stone.code) else {
            return;
        };
        stone.finish.clone_from(&edit.finish);
        stone.warehouse.clone_from(&edit.warehouse);
        stone.arrival.clone_from(&edit.arrival);
        stone.on_hand = edit.on_hand().unwrap_or(stone.on_hand);
    }
}

#[server]
pub async fn load_editable_stone_page(
    table_query: TableQuery,
) -> Result<Page<Stone>, ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(
        super::SIMULATED_LATENCY_MILLISECONDS,
    ))
    .await;
    let mut page =
        crate::fake_data::generated::page(crate::fake_data::StoneView::All, &table_query);
    page.rows.iter_mut().for_each(saved_edits::apply);
    Ok(page)
}

#[server]
pub async fn save_stone_edit(code: String, edit: StoneEdit) -> Result<(), ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(
        super::SIMULATED_LATENCY_MILLISECONDS,
    ))
    .await;
    if let Some(issue) = edit.issues().into_iter().next() {
        return Err(ServerFnError::new(issue.message));
    }
    saved_edits::keep(code, edit);
    Ok(())
}

fn ask_before_clearing_stock(
    saved: &StoneEdit,
    edited: &StoneEdit,
) -> Option<ConfirmationQuestion> {
    let clears_stock =
        saved.on_hand().is_some_and(|quantity| quantity > 0.0) && edited.on_hand() == Some(0.0);
    clears_stock.then(|| {
        ConfirmationQuestion::destructive(
            "Clear the Stock?",
            "This stone will show nothing on hand.",
            "Clear Stock",
        )
    })
}

fn finish_options() -> Vec<ListboxOption> {
    FINISH_CHOICES
        .iter()
        .map(|finish| ListboxOption::new(*finish, *finish))
        .collect()
}

fn warehouse_options() -> Vec<ComboboxOption> {
    WAREHOUSE_CHOICES
        .iter()
        .map(|warehouse| ComboboxOption::new(*warehouse, *warehouse))
        .collect()
}

fn edit_cells(form: &LineForm<StoneEdit>) -> Vec<LineCell> {
    let finish = form.bind(
        |edit| edit.finish.clone(),
        |edit, chosen| edit.finish = chosen,
    );
    let warehouse = form.bind(
        |edit| edit.warehouse.clone(),
        |edit, chosen| edit.warehouse = chosen,
    );
    let arrival = form.bind(
        |edit| edit.arrival.clone(),
        |edit, chosen| edit.arrival = chosen,
    );
    let on_hand = form.bind(
        |edit| edit.on_hand.clone(),
        |edit, typed| edit.on_hand = typed,
    );
    vec![
        form.cell(FINISH_KEY, move || {
            view! { <Listbox options=finish_options() selected=finish /> }
        }),
        form.cell(WAREHOUSE_KEY, move || {
            let warehouse_label = RwSignal::new(warehouse.get_untracked());
            view! {
                <Combobox
                    selected_value=warehouse
                    selected_label=warehouse_label
                    source=warehouse_options()
                    placeholder="Search Warehouses"
                    empty_message="No warehouse matches."
                    clear_label="Clear Warehouse"
                    display=ComboboxDisplay::Label
                />
            }
        }),
        form.cell(ARRIVAL_KEY, move || {
            view! { <DatePicker value=arrival clearable=true clear_label="Clear Arrival" /> }
        }),
        form.cell(ON_HAND_KEY, move || {
            view! { <Input value=on_hand kind=InputKind::Decimal /> }
        }),
    ]
}

fn stone_columns() -> Vec<Column<Stone>> {
    vec![
        Column::text("code", "Code", |stone: &Stone| stone.code.clone()).sortable(),
        Column::text("name", "Name", |stone: &Stone| stone.name.clone()).sortable(),
        Column::text("material", "Material", |stone: &Stone| {
            stone.material.clone()
        })
        .filterable(),
        Column::text(FINISH_KEY, "Finish", |stone: &Stone| stone.finish.clone()),
        Column::text(WAREHOUSE_KEY, "Warehouse", |stone: &Stone| {
            stone.warehouse.clone()
        }),
        Column::text(ARRIVAL_KEY, "Arrival", |stone: &Stone| {
            stone.arrival.clone()
        })
        .editing_width_characters(ARRIVAL_EDITING_WIDTH_CHARACTERS),
        Column::quantity(ON_HAND_KEY, "On Hand", |stone: &Stone| Some(stone.on_hand)),
    ]
}

fn save(key: Option<String>, edit: StoneEdit, save: LineSave<StoneEdit>, reload: RwSignal<u32>) {
    let Some(code) = key else {
        save.failed("Only existing stones can be edited here.");
        return;
    };
    leptos::task::spawn_local(async move {
        match save_stone_edit(code, edit).await {
            Ok(()) => {
                reload.update(|count| *count = count.wrapping_add(1));
                save.succeeded();
            }
            Err(error) => save.failed(error.to_string()),
        }
    });
}

#[component]
pub fn EditableTablePage() -> impl IntoView {
    let table_query = url_synced_table_query(ROWS_PER_PAGE);
    let reload = RwSignal::new(0_u32);
    let picked = RwSignal::new(BTreeSet::<String>::new());
    let selection = RowSelection::multiple(picked, |stone: &Stone| stone.code.clone());
    let row_key: RowAttribute<Stone> = Arc::new(|stone: &Stone| stone.code.clone());
    let editing: RowEditing<Stone> = RowEditingSetup {
        row_key,
        draft_of: Arc::new(StoneEdit::of),
        form: Arc::new(edit_cells),
        check: Arc::new(StoneEdit::issues),
        on_save: Callback::new(
            move |(key, edit, line_save): (Option<String>, StoneEdit, LineSave<StoneEdit>)| {
                save(key, edit, line_save, reload);
            },
        ),
        details: None,
        editable: Signal::stored(true),
        ask_before_saving: Some(Arc::new(ask_before_clearing_stock)),
    }
    .into();
    view! {
        <ContentPage
            title="Editable Table"
            description="Rows of a paged server table picked with a checkbox and edited in place, saved one row at a time. Picking pauses while a row is open."
            fill_height=true
        >
            <ServerTable
                columns=stone_columns()
                load=load_editable_stone_page
                query=table_query
                reload=reload
                rows_per_page=ROWS_PER_PAGE
                search_placeholder="Search Stones"
                empty_message="No stones match."
                fill_height=true
                editing=editing
                selection=selection
            />
        </ContentPage>
    }
    .into_any()
}

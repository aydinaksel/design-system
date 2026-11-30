use std::sync::Arc;

use design_system::formatting::format_money;
use design_system::table::{Column, DataTable, RowAttribute};
use design_system::{
    button_class, Button, ButtonGroup, ButtonSize, ButtonTone, Currency, FieldGrid, FieldRow,
    FieldSection, FilterChip, Loaded, LoadedView,
};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use serde::{Deserialize, Serialize};

const ORDER_NUMBERS: [u32; 3] = [1001, 1002, 1003];
const ORDER_PARAMETER: &str = "order";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DemoLine {
    line_number: u32,
    item: String,
    quantity: f64,
    unit_price: f64,
}

impl DemoLine {
    fn total(&self) -> f64 {
        self.quantity * self.unit_price
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DemoOrder {
    number: u32,
    customer: String,
    due_date: String,
    lines: Vec<DemoLine>,
}

impl DemoOrder {
    fn total(&self) -> f64 {
        self.lines.iter().map(DemoLine::total).sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoadSpeed {
    Fast,
    Normal,
    Slow,
}

impl LoadSpeed {
    const ALL: [Self; 3] = [Self::Fast, Self::Normal, Self::Slow];

    const fn label(self) -> &'static str {
        match self {
            Self::Fast => "Fast, 100ms",
            Self::Normal => "Normal, 600ms",
            Self::Slow => "Slow, 2s",
        }
    }

    #[cfg(feature = "ssr")]
    const fn milliseconds(self) -> u64 {
        match self {
            Self::Fast => 100,
            Self::Normal => 600,
            Self::Slow => 2000,
        }
    }
}

#[cfg(feature = "ssr")]
mod orders {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex, PoisonError};

    use super::{DemoLine, DemoOrder};

    static ADDED_QUANTITIES: LazyLock<Mutex<HashMap<(u32, u32), f64>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    static CHANGES_MADE: LazyLock<Mutex<u32>> = LazyLock::new(|| Mutex::new(0));

    const CUSTOMERS: [(&str, &str); 3] = [
        ("Coastal Stone Supply", "2026-12-18"),
        ("Granite Works of Tampa", "2027-01-08"),
        ("Harbor Tile and Marble", "2027-01-22"),
    ];
    const ITEMS: [(&str, f64, f64); 3] = [
        ("Carrara Honed 12x24", 120.0, 6.85),
        ("Calacatta Gold Slab", 2.0, 1480.0),
        ("Travertine Paver 16x24", 340.0, 4.2),
    ];

    fn added(number: u32, line_number: u32) -> f64 {
        ADDED_QUANTITIES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(number, line_number))
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn order(number: u32) -> Option<DemoOrder> {
        let position = super::ORDER_NUMBERS
            .iter()
            .position(|known| *known == number)?;
        let (customer, due_date) = CUSTOMERS.get(position)?;
        let lines = (0_u32..)
            .zip(ITEMS)
            .map(|(line_number, (item, quantity, unit_price))| DemoLine {
                line_number,
                item: (*item).to_owned(),
                quantity: quantity + added(number, line_number),
                unit_price,
            })
            .collect();
        Some(DemoOrder {
            number,
            customer: (*customer).to_owned(),
            due_date: (*due_date).to_owned(),
            lines,
        })
    }

    pub(super) fn change_a_quantity(number: u32) {
        let mut changes = CHANGES_MADE.lock().unwrap_or_else(PoisonError::into_inner);
        let line_count = u32::try_from(ITEMS.len()).unwrap_or(1);
        let line_number = changes.checked_rem(line_count).unwrap_or_default();
        *changes = changes.wrapping_add(1);
        *ADDED_QUANTITIES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry((number, line_number))
            .or_default() += 1.0;
    }
}

#[server]
pub async fn load_demo_order(number: u32, speed: LoadSpeed) -> Result<DemoOrder, ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(speed.milliseconds())).await;
    orders::order(number)
        .ok_or_else(|| ServerFnError::new(format!("Order {number} does not exist.")))
}

#[server]
pub async fn change_demo_quantity(number: u32) -> Result<(), ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(
        super::SIMULATED_LATENCY_MILLISECONDS,
    ))
    .await;
    orders::change_a_quantity(number);
    Ok(())
}

fn line_columns() -> Vec<Column<DemoLine>> {
    vec![
        Column::text("item", "Item", |line: &DemoLine| line.item.clone()),
        Column::quantity("quantity", "Quantity", |line: &DemoLine| {
            Some(line.quantity)
        }),
        Column::money(
            "unit_price",
            "Unit Price",
            |line: &DemoLine| Some(line.unit_price),
            |_| Currency::UsDollar,
        ),
        Column::money(
            "total",
            "Total",
            |line: &DemoLine| Some(line.total()),
            |_| Currency::UsDollar,
        ),
    ]
}

fn order_view() -> LoadedView<DemoOrder> {
    Arc::new(|order: Signal<DemoOrder>| {
        let lines = Signal::derive(move || Some(Ok(order.with(|order| order.lines.clone()))));
        let row_key: RowAttribute<DemoLine> =
            Arc::new(|line: &DemoLine| line.line_number.to_string());
        view! {
            <div class="space-y-6">
                <FieldGrid>
                    <FieldSection title="Details">
                        <FieldRow label="Order">
                            {move || order.with(|order| order.number.to_string())}
                        </FieldRow>
                        <FieldRow label="Customer">
                            {move || order.with(|order| order.customer.clone())}
                        </FieldRow>
                        <FieldRow label="Due Date">
                            {move || order.with(|order| order.due_date.clone())}
                        </FieldRow>
                        <FieldRow label="Total">
                            {move || {
                                order
                                    .with(|order| format_money(
                                        Some(order.total()),
                                        Currency::UsDollar,
                                    ))
                            }}
                        </FieldRow>
                    </FieldSection>
                </FieldGrid>
                <DataTable rows=lines columns=line_columns() row_key=row_key />
            </div>
        }
        .into_any()
    })
}

fn order_links(shown: Memo<u32>) -> AnyView {
    ORDER_NUMBERS
        .into_iter()
        .map(|number| {
            let class = move || {
                let tone = if shown.get() == number {
                    ButtonTone::Primary
                } else {
                    ButtonTone::Secondary
                };
                button_class(tone, ButtonSize::Compact)
            };
            view! {
                <a href=format!("?{ORDER_PARAMETER}={number}") class=class>
                    {format!("Order {number}")}
                </a>
            }
        })
        .collect_view()
        .into_any()
}

const CHANGE_STYLES: [(&str, &str); 4] = [
    ("highlight", "Highlight"),
    ("rise", "Highlight and Rise"),
    ("text", "Text Colour"),
    ("text-rise", "Text Colour and Rise"),
];

fn change_style_chips(style: RwSignal<&'static str>) -> AnyView {
    CHANGE_STYLES
        .into_iter()
        .map(|(value, label)| {
            view! {
                <FilterChip
                    label=label
                    size=ButtonSize::Compact
                    selected=Signal::derive(move || style.get() == value)
                    on_toggle=move |()| style.set(value)
                />
            }
        })
        .collect_view()
        .into_any()
}

fn speed_chips(speed: RwSignal<LoadSpeed>) -> AnyView {
    LoadSpeed::ALL
        .into_iter()
        .map(|choice| {
            view! {
                <FilterChip
                    label=choice.label()
                    size=ButtonSize::Compact
                    selected=Signal::derive(move || speed.get() == choice)
                    on_toggle=move |()| speed.set(choice)
                />
            }
        })
        .collect_view()
        .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn PageLoadingPage() -> impl IntoView {
    let query = use_query_map();
    let order_number = Memo::new(move |_| {
        query
            .read()
            .get(ORDER_PARAMETER)
            .and_then(|number| number.parse::<u32>().ok())
            .unwrap_or(ORDER_NUMBERS[0])
    });
    let speed = RwSignal::new(LoadSpeed::Normal);
    let change_style = RwSignal::new(CHANGE_STYLES[0].0);
    let reload = RwSignal::new(0_u32);
    let order = Resource::new(
        move || (order_number.get(), reload.get()),
        move |(number, _)| async move {
            load_demo_order(number, speed.get_untracked())
                .await
                .map_err(|error| error.to_string())
        },
    );
    let refresh = move || reload.update(|count| *count = count.wrapping_add(1));
    let change = Action::new(move |number: &u32| {
        let number = *number;
        async move {
            if change_demo_quantity(number).await.is_ok() {
                refresh();
            }
        }
    });
    view! {
        <main class="py-8 px-6 mx-auto space-y-6 max-w-screen-2xl">
            <design_system::PageHeader
                title="Page Loading"
                description="Open another order to fade to the spinner. Change a quantity to see only the changed values light up."
            />
            <div class="flex flex-wrap gap-6 items-center">
                <ButtonGroup>{order_links(order_number)}</ButtonGroup>
                <div role="group" aria-label="Load Speed" class="flex flex-wrap gap-2">
                    {speed_chips(speed)}
                </div>
                <div role="group" aria-label="Change Style" class="flex flex-wrap gap-2">
                    {change_style_chips(change_style)}
                </div>
                <div class="flex flex-wrap gap-2">
                    <Button
                        size=ButtonSize::Compact
                        tone=ButtonTone::Primary
                        disabled=change.pending()
                        on_click=move |_| {
                            change.dispatch(order_number.get_untracked());
                        }
                    >
                        "Change a Quantity"
                    </Button>
                    <Button size=ButtonSize::Compact on_click=move |_| refresh()>
                        "Reload Without Changes"
                    </Button>
                </div>
            </div>
            <div data-change-style=move || change_style.get()>
                <Loaded
                    data=Signal::derive(move || order.get())
                    view=order_view()
                    identity=Signal::derive(move || Some(order_number.get().to_string()))
                    identity_of=Arc::new(|order: &DemoOrder| order.number.to_string())
                />
            </div>
        </main>
    }
    .into_any()
}

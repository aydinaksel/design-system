use chrono::NaiveDate;
use design_system::{
    AxisLabel, BarEntry, Button, ButtonSize, ButtonTone, CalendarHeatMap, ChartArrival, ChartColor,
    ChartSeries, ColumnChart, Currency, HorizontalBarChart, LineChart, StackMode, StackedBarChart,
    ValueFormat,
};
use leptos::prelude::*;

use super::section;

const DOLLARS: ValueFormat = ValueFormat::Money(Currency::UsDollar);
const MONTHS: [(&str, &str); 12] = [
    ("Jan", "January"),
    ("Feb", "February"),
    ("Mar", "March"),
    ("Apr", "April"),
    ("May", "May"),
    ("Jun", "June"),
    ("Jul", "July"),
    ("Aug", "August"),
    ("Sep", "September"),
    ("Oct", "October"),
    ("Nov", "November"),
    ("Dec", "December"),
];
const INVOICED_THIS_YEAR: [Option<f64>; 12] = [
    Some(1_391_850.0),
    Some(1_402_110.0),
    Some(1_598_470.0),
    Some(1_744_320.0),
    Some(1_812_900.0),
    None,
    Some(1_633_480.0),
    Some(1_690_050.0),
    Some(1_801_760.0),
    Some(1_956_300.0),
    Some(2_104_870.0),
    Some(1_878_440.0),
];
const INVOICED_LAST_YEAR: [Option<f64>; 12] = [
    Some(1_204_330.0),
    Some(1_298_750.0),
    Some(1_356_020.0),
    Some(1_512_640.0),
    Some(1_486_210.0),
    Some(1_602_980.0),
    Some(1_544_100.0),
    Some(1_498_370.0),
    Some(1_655_820.0),
    Some(1_712_090.0),
    Some(1_801_550.0),
    Some(1_640_210.0),
];
const TOP_CUSTOMERS: [(&str, f64); 6] = [
    ("Coastal Tile & Marble Distributors", 412_880.0),
    ("Brightline Interiors", 356_120.0),
    ("Dunmore Builders", 298_440.0),
    ("Acme Stone Supply", 241_975.0),
    ("Harbor View Kitchens", 188_300.0),
    ("Northfield Renovation Group", 152_610.0),
];
const OTHER_CUSTOMERS_TOTAL: f64 = 611_240.0;
const REGIONS: [&str; 5] = ["North", "South", "East", "West", "Central"];
const REGION_MATERIALS: [(&str, ChartColor, [f64; 5]); 3] = [
    (
        "Marble",
        ChartColor::Blue,
        [1_412_000.0, 1_204_500.0, 980_300.0, 702_100.0, 433_900.0],
    ),
    (
        "Granite",
        ChartColor::Orange,
        [1_102_800.0, 1_088_200.0, 701_400.0, 655_000.0, 401_700.0],
    ),
    (
        "Quartzite",
        ChartColor::Aqua,
        [898_100.0, 694_600.0, 574_400.0, 517_400.0, 368_200.0],
    ),
];
const HEAT_MAP_YEAR: i32 = 2026;
const HEAT_MAP_FIRST_MONTH: u32 = 7;
const HEAT_MAP_LAST_MONTH: u32 = 9;
const HEAT_MAP_LAST_DAY: u32 = 30;
const DAILY_ORDERS_BASE: f64 = 18_000.0;
const DAILY_ORDERS_SWING: f64 = 14_000.0;
const DAYS_PER_WEEK: u32 = 7;
const WEEKEND_FIRST_DAY: u32 = 5;

fn month_labels() -> Vec<AxisLabel> {
    MONTHS
        .iter()
        .map(|(short, long)| AxisLabel {
            short: (*short).to_owned(),
            long: format!("{long} 2026"),
        })
        .collect()
}

fn invoiced_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries {
            label: "2026".to_owned(),
            color: ChartColor::Blue,
            values: INVOICED_THIS_YEAR.to_vec(),
        },
        ChartSeries {
            label: "2025".to_owned(),
            color: ChartColor::Muted,
            values: INVOICED_LAST_YEAR.to_vec(),
        },
    ]
}

fn line_chart() -> AnyView {
    view! {
        <LineChart
            labels=month_labels()
            series=invoiced_series()
            format=DOLLARS
            description="Invoiced by month, traced along each line"
            arrival=ChartArrival::Drawn
        />
    }
    .into_any()
}

fn column_chart() -> AnyView {
    let series = vec![ChartSeries {
        label: "Invoiced".to_owned(),
        color: ChartColor::Blue,
        values: INVOICED_LAST_YEAR.to_vec(),
    }];
    view! {
        <ColumnChart
            labels=month_labels()
            series=series
            format=DOLLARS
            description="Invoiced by month in 2025, growing from the baseline"
            arrival=ChartArrival::Drawn
        />
    }
    .into_any()
}

fn bar_chart() -> AnyView {
    let entries: Vec<BarEntry> = TOP_CUSTOMERS
        .iter()
        .map(|(name, value)| BarEntry {
            label: (*name).to_owned(),
            value: *value,
            href: None,
        })
        .collect();
    let remainder = Some(BarEntry {
        label: "All other customers".to_owned(),
        value: OTHER_CUSTOMERS_TOTAL,
        href: None,
    });
    view! {
        <HorizontalBarChart
            entries=entries
            remainder=remainder
            format=DOLLARS
            description="Invoiced by customer, growing in rank order"
            arrival=ChartArrival::Drawn
        />
    }
    .into_any()
}

fn stacked_chart() -> AnyView {
    let labels: Vec<AxisLabel> = REGIONS
        .iter()
        .map(|region| AxisLabel {
            short: (*region).to_owned(),
            long: format!("{region} region"),
        })
        .collect();
    let series: Vec<ChartSeries> = REGION_MATERIALS
        .iter()
        .map(|(material, color, values)| ChartSeries {
            label: (*material).to_owned(),
            color: *color,
            values: values.iter().copied().map(Some).collect(),
        })
        .collect();
    view! {
        <StackedBarChart
            labels=labels
            series=series
            format=DOLLARS
            mode=StackMode::Total
            description="Sales by region and material, built segment by segment"
            arrival=ChartArrival::Drawn
        />
    }
    .into_any()
}

fn daily_orders() -> Vec<(NaiveDate, f64)> {
    (HEAT_MAP_FIRST_MONTH..=HEAT_MAP_LAST_MONTH)
        .flat_map(|month| (1..=31).map(move |day| (month, day)))
        .filter_map(|(month, day)| NaiveDate::from_ymd_opt(HEAT_MAP_YEAR, month, day))
        .enumerate()
        .filter(|(position, _)| {
            u32::try_from(*position).is_ok_and(|order| order % DAYS_PER_WEEK < WEEKEND_FIRST_DAY)
        })
        .map(|(position, day)| {
            let wave = f64::from(u32::try_from(position).unwrap_or_default()).sin();
            (day, DAILY_ORDERS_BASE + DAILY_ORDERS_SWING * wave.abs())
        })
        .collect()
}

fn heat_map() -> AnyView {
    let range = NaiveDate::from_ymd_opt(HEAT_MAP_YEAR, HEAT_MAP_FIRST_MONTH, 1).zip(
        NaiveDate::from_ymd_opt(HEAT_MAP_YEAR, HEAT_MAP_LAST_MONTH, HEAT_MAP_LAST_DAY),
    );
    let Some((first, last)) = range else {
        return ().into_any();
    };
    view! {
        <CalendarHeatMap
            days=daily_orders()
            range=first..=last
            format=DOLLARS
            description="Orders by day, fading in through the quarter"
            arrival=ChartArrival::Drawn
        />
    }
    .into_any()
}

fn replayable(chart: fn() -> AnyView) -> AnyView {
    let showing = RwSignal::new(0_u32);
    let shown = move || {
        showing.track();
        chart()
    };
    view! {
        <div class="space-y-4">
            <div class="flex justify-end">
                <Button
                    tone=ButtonTone::Secondary
                    size=ButtonSize::Compact
                    on_click=move |_| showing.update(|count| *count = count.wrapping_add(1))
                >
                    "Replay"
                </Button>
            </div>
            {shown}
        </div>
    }
    .into_any()
}

pub(crate) fn chart_arrival() -> AnyView {
    view! {
        <div class="space-y-10">
            <p class="max-w-2xl text-sm text-gray-600">
                "A chart given ChartArrival::Drawn draws its data when it first comes into view: lines trace, columns and bars grow from the baseline, stacks build segment by segment and the heat map fades in through its days. Charts further down wait until most of them is on screen. The axes are there at once, a change to the data afterwards switches instantly, and visitors who prefer reduced motion see the finished chart."
            </p>
            {section("Line Chart", replayable(line_chart))}
            {section("Column Chart", replayable(column_chart))}
            {section("Horizontal Bar Chart", replayable(bar_chart))}
            {section("Stacked Bar Chart", replayable(stacked_chart))}
            {section("Calendar Heat Map", replayable(heat_map))}
        </div>
    }
    .into_any()
}

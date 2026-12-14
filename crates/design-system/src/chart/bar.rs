use leptos::prelude::*;

use crate::focus_loss::while_mounted;
use leptos_router::components::A;

use super::arrival::{Arrival, ChartArrival, TimelineSpan};
use super::frame::chart_name;
use super::hover_card::{HoverCard, HoverSide};
use super::scale::ValueFormat;
use super::ChartColor;

const LONGEST_BAR_PERCENT: f64 = 82.0;
const ROW_CLASS: &str = "group/bar block rounded-sm py-1 outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus";

#[derive(Clone, Debug, PartialEq)]
pub struct BarEntry {
    pub label: String,
    pub value: f64,
    pub href: Option<String>,
}

fn share_of(value: f64, total: f64) -> String {
    if total <= 0.0 {
        return String::new();
    }
    format!("{:.0}% of total", value / total * 100.0)
}

fn bar_row(
    entry: BarEntry,
    fill_class: &'static str,
    longest: f64,
    total: f64,
    format: ValueFormat,
    timeline: TimelineSpan,
) -> AnyView {
    let width_percent = if longest > 0.0 {
        (entry.value / longest * LONGEST_BAR_PERCENT).max(0.0)
    } else {
        0.0
    };
    let share = share_of(entry.value, total);
    let hover = HoverCard::new();
    let heading = entry.label.clone();
    let value = entry.value;
    let card = hover.card(HoverSide::Above, move || {
        view! {
            <div class="font-medium text-gray-900">{heading.clone()}</div>
            <div class="font-semibold tabular-nums text-gray-900">{format.full(value)}</div>
            <div class="text-gray-500">{share.clone()}</div>
        }
        .into_any()
    });
    let content = view! {
        <div class="grid relative gap-3 items-center grid-cols-[minmax(0,11rem)_1fr]">
            <span class="text-sm text-gray-700 truncate" title=entry.label.clone()>
                {entry.label.clone()}
            </span>
            <div node_ref=hover.anchor class="flex items-center h-8">
                <span
                    data-chart-grow="across"
                    class=format!(
                        "h-full rounded-r-[4px] transition-opacity group-hover/bar:opacity-80 group-focus-visible/bar:opacity-80 {fill_class}",
                    )
                    style=format!("width: {width_percent:.3}%; {}", timeline.style())
                ></span>
                <span
                    data-chart-label=""
                    class="ml-2 text-sm font-medium tabular-nums text-gray-900"
                    style=timeline.style()
                >
                    {format.compact(entry.value)}
                </span>
            </div>
            {card}
        </div>
    };
    match entry.href {
        Some(href) => view! {
            <A
                href=href
                scroll=false
                attr:class=format!("{ROW_CLASS} cursor-pointer")
                on:pointerenter=move |_| hover.show()
                on:pointerleave=move |_| hover.hide()
                on:focus=move |_| hover.show()
                on:blur=while_mounted(move |_| hover.hide())
            >
                {content}
            </A>
        }
        .into_any(),
        None => view! {
            <div
                class=ROW_CLASS
                tabindex="0"
                on:pointerenter=move |_| hover.show()
                on:pointerleave=move |_| hover.hide()
                on:focus=move |_| hover.show()
                on:blur=while_mounted(move |_| hover.hide())
            >
                {content}
            </div>
        }
        .into_any(),
    }
}

#[component]
pub fn HorizontalBarChart(
    #[prop(into)] entries: Signal<Vec<BarEntry>>,
    #[prop(optional, into)] description: Option<String>,
    #[prop(default = ChartColor::Blue)] color: ChartColor,
    #[prop(optional, into)] remainder: Signal<Option<BarEntry>>,
    format: ValueFormat,
    #[prop(default = "No data in this range.")] empty_message: &'static str,
    #[prop(optional)] arrival: ChartArrival,
) -> impl IntoView {
    let arrival = Arrival::new(arrival);
    let name = chart_name(description);
    let rows = move || {
        let mut bars = entries.get();
        let other = remainder.get();
        if bars.is_empty() {
            return view! { <p class="py-8 text-sm text-center text-gray-500">{empty_message}</p> }
                .into_any();
        }
        let total: f64 = bars
            .iter()
            .chain(other.iter())
            .map(|entry| entry.value)
            .sum();
        let longest = bars
            .iter()
            .chain(other.iter())
            .map(|entry| entry.value)
            .fold(0.0, f64::max);
        bars.sort_by(|left, right| right.value.total_cmp(&left.value));
        let row_count = bars.len().saturating_add(usize::from(other.is_some()));
        let ranked_count = bars.len();
        let ranked = bars
            .into_iter()
            .enumerate()
            .map(|(rank, entry)| {
                let timeline = TimelineSpan::staggered(rank, row_count);
                bar_row(
                    entry,
                    color.background_class(),
                    longest,
                    total,
                    format,
                    timeline,
                )
            })
            .collect_view();
        let remainder_row = other.map(|entry| {
            let timeline = TimelineSpan::staggered(ranked_count, row_count);
            bar_row(entry, "bg-gray-300", longest, total, format, timeline)
        });
        view! {
            {ranked}
            {remainder_row}
        }
        .into_any()
    };
    view! {
        <figure
            node_ref=arrival.figure
            data-chart-arrival=arrival.kind()
            data-arrival-state=arrival.state()
            style=arrival.style()
            aria-label=name.label
            aria-labelledby=name.labelled_by
            class="space-y-1"
        >
            {rows}
        </figure>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::share_of;

    #[test]
    fn share_rounds_to_a_whole_percent() {
        assert_eq!(share_of(1.0, 3.0), "33% of total");
    }

    #[test]
    fn an_empty_total_has_no_share() {
        assert_eq!(share_of(0.0, 0.0), "");
    }
}

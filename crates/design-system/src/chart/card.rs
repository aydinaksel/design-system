use leptos::context::Provider;
use leptos::prelude::*;

use super::frame::ChartFrame;
use super::{line_key, ChartColor};
use crate::element_key::ElementKey;
use crate::typography::{heading_element, HeadingLevel};

#[derive(Clone, Debug, PartialEq)]
pub struct ChartMetric {
    pub label: String,
    pub value: String,
    pub color: ChartColor,
}

fn metric_button(index: usize, metric: ChartMetric, selected: RwSignal<usize>) -> impl IntoView {
    view! {
        <button
            type="button"
            class="flex flex-col flex-1 gap-1 justify-center py-4 px-6 text-left border-t transition-colors cursor-pointer sm:py-6 sm:px-8 sm:border-t-0 sm:border-l even:border-l hover:bg-gray-50 border-edge aria-pressed:bg-gray-50 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-focus"
            aria-pressed=move || (selected.get() == index).to_string()
            on:click=move |_| selected.set(index)
        >
            <span class="flex gap-2 items-center text-xs text-gray-500">
                {line_key(metric.color)} {metric.label}
            </span>
            <span class="text-lg font-bold leading-none text-gray-900 sm:text-3xl">
                {metric.value}
            </span>
        </button>
    }
}

fn spoken_name(title: &str, subtitle: Option<&String>) -> String {
    subtitle.map_or_else(|| title.to_owned(), |text| format!("{title}, {text}"))
}

fn source_line(source: Option<String>, source_href: Option<String>) -> Option<AnyView> {
    let text = source?;
    let named = match source_href {
        Some(href) => view! {
            <a href=href class="underline hover:text-gray-900 underline-offset-2">
                {text}
            </a>
        }
        .into_any(),
        None => text.into_any(),
    };
    Some(view! { <p>"Source: " {named}</p> }.into_any())
}

fn notes_list(notes: Vec<String>) -> Option<AnyView> {
    if notes.is_empty() {
        return None;
    }
    Some(
        view! {
            <ul class="space-y-0.5">
                {notes.into_iter().map(|note| view! { <li>{note}</li> }).collect_view()}
            </ul>
        }
        .into_any(),
    )
}

#[component]
pub fn ChartCard(
    #[prop(into)] title: String,
    #[prop(optional, into)] subtitle: Option<String>,
    #[prop(optional)] heading_level: HeadingLevel,
    #[prop(optional, into)] source: Option<String>,
    #[prop(optional, into)] source_href: Option<String>,
    #[prop(optional)] notes: Vec<String>,
    #[prop(optional)] metrics: Vec<ChartMetric>,
    #[prop(optional)] selected_metric: Option<RwSignal<usize>>,
    children: Children,
) -> impl IntoView {
    let card_number = ElementKey::next();
    let heading_id = format!("chart-card-{card_number}-title");
    let subtitle_id = format!("chart-card-{card_number}-subtitle");
    let labelled_by = if subtitle.is_some() {
        format!("{heading_id} {subtitle_id}")
    } else {
        heading_id.clone()
    };
    let frame = ChartFrame {
        heading_level,
        labelled_by,
        name: spoken_name(&title, subtitle.as_ref()),
    };
    let metric_row = selected_metric
        .filter(|_| !metrics.is_empty())
        .map(|selected| {
            view! {
                <div class="flex">
                    {metrics
                        .into_iter()
                        .enumerate()
                        .map(|(index, metric)| metric_button(index, metric, selected))
                        .collect_view()}
                </div>
            }
        });
    let footer_lines = [source_line(source, source_href), notes_list(notes)];
    let footer = footer_lines.iter().any(Option::is_some).then(|| {
        view! {
            <footer class="py-3 px-6 space-y-1 text-xs text-gray-500 border-t border-edge">
                {footer_lines}
            </footer>
        }
    });
    let section_labelled_by = heading_id.clone();
    view! {
        <section
            aria-labelledby=section_labelled_by
            class="overflow-hidden rounded-xl border border-edge bg-surface shadow-xs"
        >
            <header class="flex flex-col items-stretch border-b sm:flex-row border-edge">
                <div class="flex flex-col flex-1 gap-1 justify-center py-4 px-6">
                    {heading_element(
                        heading_level,
                        Some(heading_id),
                        "text-base font-semibold text-gray-900",
                        title,
                    )}
                    {subtitle
                        .map(|text| {
                            view! {
                                <p id=subtitle_id class="text-sm text-gray-500">
                                    {text}
                                </p>
                            }
                        })}
                </div>
                {metric_row}
            </header>
            <div class="py-4 px-2 sm:p-6">
                <Provider value=frame>{children()}</Provider>
            </div>
            {footer}
        </section>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::spoken_name;

    #[test]
    fn the_spoken_name_joins_title_and_subtitle() {
        assert_eq!(
            spoken_name("Sales by Day", Some(&"Jul 1 to Sep 30, 2026".to_owned())),
            "Sales by Day, Jul 1 to Sep 30, 2026"
        );
        assert_eq!(spoken_name("Sales by Day", None), "Sales by Day");
    }
}

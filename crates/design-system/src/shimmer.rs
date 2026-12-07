use leptos::prelude::*;

use crate::waiting_spinner::LOADING_LABEL;

const LOADING_ROW_LABEL_WIDTHS: [&str; 4] = ["w-28", "w-20", "w-32", "w-24"];

pub(crate) fn shimmer_bar(width_class: &'static str) -> AnyView {
    view! {
        <span class=format!(
            "inline-block h-[0.6lh] align-middle rounded-sm bg-linear-to-r from-gray-100 via-gray-200 to-gray-100 bg-size-[200%_100%] motion-safe:animate-shimmer {width_class}",
        )></span>
    }
    .into_any()
}

pub(crate) fn loading_rows(class: String, row: fn(&'static str) -> AnyView) -> AnyView {
    let rows = LOADING_ROW_LABEL_WIDTHS
        .iter()
        .copied()
        .map(row)
        .collect_view();
    view! {
        <div role="status" aria-label=LOADING_LABEL class=class>
            {rows}
        </div>
    }
    .into_any()
}

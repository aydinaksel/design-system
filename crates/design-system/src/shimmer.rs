use leptos::prelude::*;

pub(crate) fn shimmer_bar(width_class: &'static str) -> AnyView {
    view! {
        <span class=format!(
            "inline-block h-[0.6lh] align-middle rounded-sm bg-linear-to-r from-gray-100 via-gray-200 to-gray-100 bg-size-[200%_100%] motion-safe:animate-shimmer {width_class}",
        )></span>
    }
    .into_any()
}

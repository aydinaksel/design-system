use leptos::prelude::*;
use leptos_router::components::A;

use crate::icons::{self, LucideGlyph};

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn LinkCardGrid(children: Children) -> impl IntoView {
    view! { <ul class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3">{children()}</ul> }
        .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn LinkCard(
    #[prop(into)] href: String,
    glyph: LucideGlyph,
    #[prop(into)] title: String,
    #[prop(into)] summary: String,
) -> impl IntoView {
    view! {
        <li>
            <A
                href=href
                attr:class="flex gap-3 items-center p-4 h-full rounded-xl border transition-colors border-edge bg-surface focus-ring hover:border-edge-hover hover:bg-row-hover"
            >
                <span class="flex justify-center items-center text-gray-600 bg-gray-100 rounded-lg size-9 shrink-0">
                    {icons::icon(glyph, "size-4")}
                </span>
                <span class="min-w-0">
                    <span class="block text-sm font-medium text-gray-900 truncate">{title}</span>
                    <span class="block text-sm text-gray-500">{summary}</span>
                </span>
            </A>
        </li>
    }
    .into_any()
}

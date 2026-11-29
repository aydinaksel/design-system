use leptos::prelude::*;

use crate::icons;

#[component]
pub fn Disclosure(
    #[prop(into)] summary: ViewFn,
    #[prop(optional)] open_at_start: bool,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <details class="group/disclosure details-motion" open=open_at_start>
            <summary class="flex gap-2 justify-between items-start w-full list-none text-left rounded-md cursor-pointer focus-ring [&::-webkit-details-marker]:hidden">
                <span class="flex-1 min-w-0">{move || summary.run()}</span>
                {icons::icon(
                    icons::LucideGlyph::ChevronDown,
                    "mt-0.5 h-4 w-4 shrink-0 text-gray-400 transition-transform group-hover/disclosure:text-gray-600 group-open/disclosure:rotate-180",
                )}
            </summary>
            <div class="pt-2">{move || children()}</div>
        </details>
    }
    .into_any()
}

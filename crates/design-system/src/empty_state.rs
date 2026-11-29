use leptos::prelude::*;

use crate::icons::{self, LucideGlyph};

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn EmptyState(
    #[prop(into)] title: String,
    #[prop(optional, into)] description: Option<String>,
    #[prop(default = LucideGlyph::Inbox)] glyph: LucideGlyph,
    #[prop(optional)] action: Option<AnyView>,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 justify-center items-center py-16 px-4 text-center rounded-xl border border-gray-300 border-dashed bg-surface">
            {icons::icon(glyph, icons::IconSize::Illustration.with(icons::IconTone::Muted))}
            <div class="space-y-1">
                <p class="text-sm font-medium text-gray-900">{title}</p>
                {description
                    .map(|description| {
                        view! { <p class="text-sm text-gray-500">{description}</p> }
                    })}
            </div> {action}
        </div>
    }
    .into_any()
}

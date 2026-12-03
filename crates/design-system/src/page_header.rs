use leptos::prelude::*;

use crate::button::{ButtonSize, ButtonTone};
use crate::clipboard::CopyButton;

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn PageHeader(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] document_number: Option<Signal<String>>,
    #[prop(optional)] status: Option<AnyView>,
    #[prop(optional, into)] description: Option<Signal<String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="flex relative flex-wrap gap-3 justify-between items-start mb-4">
            <div class="space-y-1 min-w-0">
                <div class="flex flex-wrap gap-2 items-center min-h-9">
                    <h1 class="inline-flex gap-2 items-center text-xl font-bold tracking-tight">
                        <span>{move || title.get()}</span>
                        {document_number
                            .map(|document_number| {
                                view! {
                                    <span>{move || document_number.get()}</span>
                                    <CopyButton
                                        value=document_number
                                        tone=ButtonTone::Ghost
                                        size=ButtonSize::Dense
                                    />
                                }
                            })}
                    </h1>
                    {status}
                </div>
                {description
                    .map(|description| {
                        view! { <p class="text-sm text-gray-500">{move || description.get()}</p> }
                    })}
            </div>
            {children
                .map(|actions| view! { <div class="flex gap-2 items-center">{actions()}</div> })}
        </div>
    }
    .into_any()
}

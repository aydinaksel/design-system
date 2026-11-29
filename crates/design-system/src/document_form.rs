use leptos::context::Provider;
use leptos::prelude::*;

use crate::button::{Button, ButtonTone, LinkButton};
use crate::fieldset::FormErrors;

const CANCEL_LABEL: &str = "Cancel";

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn DocumentForm(
    #[prop(into)] submit_label: Signal<String>,
    #[prop(into)] on_submit: Callback<()>,
    #[prop(optional, into)] submitting: Signal<bool>,
    #[prop(optional, into)] cancel_href: Option<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    children: Children,
) -> impl IntoView {
    let form_errors = FormErrors::new();
    let cancel =
        cancel_href.map(|href| view! { <LinkButton href=href>{CANCEL_LABEL}</LinkButton> });
    let error_text = move || {
        error.get().map(|message| {
            view! {
                <p role="alert" class="text-sm text-red-600">
                    {message}
                </p>
            }
        })
    };
    view! {
        <div class="space-y-8">
            <Provider value=form_errors>{children()}</Provider>
            <div class="flex sticky bottom-0 z-10 flex-wrap gap-3 justify-between items-center py-3 border-t border-edge bg-canvas">
                <div aria-live="polite">{error_text}</div>
                <div class="flex gap-2 ml-auto">
                    {cancel}
                    <Button
                        tone=ButtonTone::Primary
                        busy=submitting
                        on_click=move |_| form_errors.submit_when_valid(|| on_submit.run(()))
                    >
                        {move || submit_label.get()}
                    </Button>
                </div>
            </div>
        </div>
    }
    .into_any()
}

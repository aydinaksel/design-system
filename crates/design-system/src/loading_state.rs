use leptos::prelude::*;

use crate::waiting_spinner::{spinner_icon, WaitingSpinner, FADE_CLASS, LOADING_LABEL};

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn LoadingState(#[prop(optional, into)] class: String) -> impl IntoView {
    let spinner = WaitingSpinner::follow(Signal::stored(true));
    let mut class = class;
    class.insert_str(0, "flex items-center justify-center ");
    view! {
        <div role="status" aria-label=LOADING_LABEL class=class>
            <span class=move || {
                format!("{FADE_CLASS} {}", spinner.opacity_class())
            }>{spinner_icon()}</span>
        </div>
    }
}

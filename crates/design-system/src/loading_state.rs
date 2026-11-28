use leptos::prelude::*;

use crate::icons;

const LOADING_STATE_CLASS: &str =
    "flex items-center justify-center rounded-xl border border-edge bg-gray-50 ";

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn LoadingState(#[prop(optional, into)] class: String) -> impl IntoView {
    let mut class = class;
    class.insert_str(0, LOADING_STATE_CLASS);
    view! {
        <div role="status" aria-label="Loading" class=class>
            {icons::spinner("h-6 w-6 text-gray-400")}
        </div>
    }
}

use leptos::prelude::*;

use crate::icons;

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn LoadingState(#[prop(optional, into)] class: String) -> impl IntoView {
    let mut class = class;
    class.insert_str(
        0,
        "flex items-center justify-center rounded-xl border border-edge bg-gray-50 ",
    );
    view! {
        <div role="status" aria-label="Loading" class=class>
            {icons::spinner(icons::IconSize::ExtraLarge.with(icons::IconTone::Muted))}
        </div>
    }
}

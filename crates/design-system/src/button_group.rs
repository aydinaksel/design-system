use leptos::prelude::*;

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn ButtonGroup(children: Children) -> impl IntoView {
    view! {
        <div
            role="group"
            class="inline-flex flex-wrap items-stretch [&>*]:rounded-none [&>*:first-child]:rounded-l-lg [&>*:last-child]:rounded-r-lg [&>*:not(:first-child)]:-ml-px [&>:is(a,button):hover]:z-10 [&>:is(a,button):focus-visible]:z-10"
        >
            {children()}
        </div>
    }
    .into_any()
}

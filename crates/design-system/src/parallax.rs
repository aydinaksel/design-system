use leptos::prelude::*;

#[component]
pub fn ParallaxFrame(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class=format!("overflow-clip {class}")>
            <div class="size-full parallax">{children()}</div>
        </div>
    }
    .into_any()
}

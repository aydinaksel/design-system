use leptos::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Widening {
    #[default]
    OnArrival,
    OnArrivalThenNarrowing,
}

fn frame_class(widening: Widening) -> &'static str {
    match widening {
        Widening::OnArrival => "overflow-clip widening",
        Widening::OnArrivalThenNarrowing => "overflow-clip widening-then-narrowing",
    }
}

#[component]
pub fn WideningFrame(
    #[prop(optional)] widening: Widening,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("{} {class}", frame_class(widening))>
            <div class="size-full widening-content">{children()}</div>
        </div>
    }
    .into_any()
}

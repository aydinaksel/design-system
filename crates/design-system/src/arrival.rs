use leptos::prelude::*;

#[expect(
    clippy::needless_pass_by_value,
    reason = "component props arrive by value"
)]
#[component]
pub fn ArrivingWords(#[prop(into)] text: String) -> impl IntoView {
    text.split_whitespace()
        .enumerate()
        .map(|(order, word)| {
            view! {
                <span class="inline-block arrive" style=format!("--arrival-order: {order}")>
                    {word.to_owned()}
                </span>
                " "
            }
        })
        .collect_view()
        .into_any()
}

use design_system::{Button, ButtonGroup, ButtonSize, ButtonTone};
use leptos::prelude::*;

fn choice_tone(chosen: bool) -> ButtonTone {
    if chosen {
        ButtonTone::Primary
    } else {
        ButtonTone::Secondary
    }
}

pub(crate) fn choices<Choice: Copy + PartialEq + Send + Sync + 'static>(
    options: Vec<(Choice, &'static str)>,
    chosen: RwSignal<Choice>,
) -> AnyView {
    let buttons = options
        .into_iter()
        .map(|(choice, label)| {
            view! {
                <Button
                    tone=choice_tone(chosen.get() == choice)
                    size=ButtonSize::Compact
                    on_click=move |_| chosen.set(choice)
                >
                    {label}
                </Button>
            }
        })
        .collect_view();
    view! { <ButtonGroup>{buttons}</ButtonGroup> }.into_any()
}

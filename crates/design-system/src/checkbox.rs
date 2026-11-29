use lepticons::{Icon, LucideGlyph};
use leptos::prelude::*;

const TICK_STROKE_WIDTH: &str = "3.5";
fn mark_box(state: Signal<CheckState>) -> AnyView {
    view! {
        <span aria-hidden="true" class=move || state.get().mark_class()>
            {move || state.get().mark()}
        </span>
    }
    .into_any()
}

pub(crate) fn checkbox_mark(checked: Signal<bool>) -> AnyView {
    mark_box(Signal::derive(move || CheckState::of(checked.get())))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CheckState {
    Unchecked,
    Mixed,
    Checked,
}

impl CheckState {
    pub(crate) fn of(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }

    fn spoken(self) -> &'static str {
        match self {
            Self::Unchecked => "false",
            Self::Mixed => "mixed",
            Self::Checked => "true",
        }
    }

    fn mark_class(self) -> &'static str {
        match self {
            Self::Unchecked => "pointer-events-none inline-flex size-4 shrink-0 items-center justify-center rounded border border-control-edge bg-surface transition-colors",
            Self::Mixed | Self::Checked => "pointer-events-none inline-flex size-4 shrink-0 items-center justify-center rounded border border-accent-600 bg-accent-600 transition-colors",
        }
    }

    fn mark(self) -> Option<AnyView> {
        match self {
            Self::Unchecked => None,
            Self::Mixed => Some(view! { <span class="w-2 h-0.5 bg-white rounded-full"></span> }.into_any()),
            Self::Checked => Some(
                view! { <Icon glyph=LucideGlyph::Check class="text-white size-3" stroke_width=TICK_STROKE_WIDTH /> }
                    .into_any(),
            ),
        }
    }
}

pub(crate) fn check_button(
    state: Signal<CheckState>,
    label: &'static str,
    on_click: impl Fn(leptos::ev::MouseEvent) + 'static,
) -> AnyView {
    view! {
        <button
            type="button"
            role="checkbox"
            aria-checked=move || state.get().spoken()
            aria-label=label
            class="inline-flex justify-center items-center align-middle rounded cursor-pointer focus-ring size-4"
            on:click=on_click
        >
            {mark_box(state)}
        </button>
    }
    .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn Checkbox(
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_toggle: Callback<()>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <span class="inline-flex relative justify-center items-center size-4 shrink-0">
            <input
                type="checkbox"
                class="rounded border transition-colors appearance-none cursor-pointer focus-ring disabled:bg-gray-100 disabled:border-gray-200 disabled:cursor-not-allowed peer size-4 border-control-edge bg-surface checked:border-accent-600 checked:bg-accent-600 checked:hover:border-accent-700 checked:hover:bg-accent-700 hover:border-control-edge-hover disabled:checked:border-control-edge disabled:checked:bg-gray-300"
                prop:checked=move || checked.get()
                prop:disabled=move || disabled.get()
                on:change=move |_| on_toggle.run(())
            />
            <Icon
                glyph=LucideGlyph::Check
                class="absolute invisible text-white pointer-events-none size-3 peer-checked:visible"
                stroke_width=TICK_STROKE_WIDTH
            />
        </span>
    }
    .into_any()
}

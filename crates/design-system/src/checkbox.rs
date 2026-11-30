use lepticons::{Icon, LucideGlyph};
use leptos::prelude::*;

use crate::controls::{field_control_id, field_description_id};
use crate::element_key::ElementKey;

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
    disabled: Signal<bool>,
    on_click: impl Fn(leptos::ev::MouseEvent) + 'static,
) -> AnyView {
    view! {
        <button
            type="button"
            role="checkbox"
            aria-checked=move || state.get().spoken()
            aria-label=label
            disabled=move || disabled.get()
            class="inline-flex justify-center items-center align-middle rounded cursor-pointer focus-ring disabled:opacity-50 disabled:cursor-not-allowed size-4"
            on:click=on_click
        >
            {mark_box(state)}
        </button>
    }
    .into_any()
}

pub(crate) fn checkbox_input(
    checked: Signal<bool>,
    on_toggle: Callback<()>,
    disabled: Signal<bool>,
    described_by: Signal<Option<String>>,
    spoken_label: Option<String>,
) -> AnyView {
    view! {
        <span class="inline-flex relative justify-center items-center size-4 shrink-0">
            <input
                type="checkbox"
                id=field_control_id()
                aria-label=spoken_label
                aria-describedby=move || described_by.get().or_else(field_description_id)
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

pub(crate) struct CheckboxText {
    pub(crate) label: String,
    pub(crate) description: Signal<Option<String>>,
    pub(crate) description_id: String,
}

pub(crate) fn labelled_checkbox(control: AnyView, text: CheckboxText) -> AnyView {
    let description_id = text.description_id;
    let shown_description = text.description;
    let description = move || {
        shown_description.get().map(|description| {
            view! {
                <span id=description_id.clone() class="block text-xs text-gray-500">
                    {description}
                </span>
            }
        })
    };
    view! {
        <label class="flex gap-3 items-start cursor-pointer has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50">
            <span class="flex pt-0.5">{control}</span>
            <span class="min-w-0">
                <span class="block text-sm font-medium text-gray-900">{text.label}</span>
                {description}
            </span>
        </label>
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
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional)] label_hidden: bool,
    #[prop(optional, into)] description: MaybeProp<String>,
) -> impl IntoView {
    let shown_label = label.clone().filter(|_| !label_hidden);
    let Some(shown_label) = shown_label else {
        return checkbox_input(checked, on_toggle, disabled, Signal::default(), label);
    };
    let description_id = format!("checkbox-{}-description", ElementKey::next());
    let shown_description = Signal::derive(move || description.get());
    let described_by = {
        let description_id = description_id.clone();
        Signal::derive(move || {
            shown_description
                .with(Option::is_some)
                .then(|| description_id.clone())
        })
    };
    let control = checkbox_input(checked, on_toggle, disabled, described_by, None);
    labelled_checkbox(
        control,
        CheckboxText {
            label: shown_label,
            description: shown_description,
            description_id,
        },
    )
}

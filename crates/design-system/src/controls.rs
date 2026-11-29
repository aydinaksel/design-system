use leptos::ev::Event;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

use crate::focus_loss::while_mounted;

pub(crate) const CONTROL_CLASS: &str = "block w-full rounded-lg border border-control-edge bg-surface px-3 py-[var(--control-padding-block,0.4375rem)] text-sm text-gray-900 shadow-sm transition-colors placeholder:text-gray-400 hover:border-control-edge-hover focus:border-focus focus:outline-none focus:ring-1 focus:ring-focus disabled:cursor-not-allowed disabled:border-gray-200 disabled:bg-gray-50 disabled:text-gray-500 aria-[invalid=true]:border-red-400 aria-[invalid=true]:focus:border-red-500 aria-[invalid=true]:focus:ring-red-500";

#[derive(Clone, Debug)]
pub(crate) struct FieldElementIds {
    pub(crate) control: String,
    pub(crate) label: String,
    pub(crate) description: Option<String>,
    pub(crate) invalid: Signal<bool>,
    pub(crate) interacted: Option<RwSignal<bool>>,
}

const USER_VALIDITY_SELECTOR: &str = ":user-valid, :user-invalid";

pub(crate) fn field_control_id() -> Option<String> {
    use_context::<FieldElementIds>().map(|ids| ids.control)
}

pub(crate) fn field_label_id() -> Option<String> {
    use_context::<FieldElementIds>().map(|ids| ids.label)
}

pub(crate) fn field_description_id() -> Option<String> {
    use_context::<FieldElementIds>().and_then(|ids| ids.description)
}

pub(crate) fn field_interaction() -> Option<RwSignal<bool>> {
    use_context::<FieldElementIds>().and_then(|ids| ids.interacted)
}

pub(crate) fn mark_interacted(interacted: Option<RwSignal<bool>>) {
    if let Some(interacted) = interacted {
        interacted.try_set(true);
    }
}

fn follow_user_validity(interacted: Option<RwSignal<bool>>, event: &Event) {
    let has_user_validity = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .is_some_and(|element| element.matches(USER_VALIDITY_SELECTOR).unwrap_or(false));
    if has_user_validity {
        mark_interacted(interacted);
    }
}

pub(crate) fn user_validity_handler(
    interacted: Option<RwSignal<bool>>,
) -> impl Fn(&Event) + Clone + 'static {
    move |event: &Event| follow_user_validity(interacted, event)
}

pub(crate) fn with_field_error(invalid: Signal<bool>) -> Signal<bool> {
    let field_invalid = use_context::<FieldElementIds>().map(|ids| ids.invalid);
    Signal::derive(move || {
        invalid.get() || field_invalid.is_some_and(|field_invalid| field_invalid.get())
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputKind {
    #[default]
    Text,
    Decimal,
    Integer,
    Email,
    Telephone,
    WebAddress,
}

impl InputKind {
    fn input_type(self) -> &'static str {
        match self {
            Self::Text | Self::Decimal | Self::Integer => "text",
            Self::Email => "email",
            Self::Telephone => "tel",
            Self::WebAddress => "url",
        }
    }

    fn input_mode(self) -> Option<&'static str> {
        match self {
            Self::Decimal => Some("decimal"),
            Self::Integer => Some("numeric"),
            Self::Text | Self::Email | Self::Telephone | Self::WebAddress => None,
        }
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn Input(
    value: RwSignal<String>,
    #[prop(optional)] kind: InputKind,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional_no_strip)] max_characters: Option<usize>,
    #[prop(optional)] autofocus: bool,
    #[prop(optional, into)] invalid: Signal<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let invalid = with_field_error(invalid);
    let on_user_validity = user_validity_handler(field_interaction());
    let on_leave = on_user_validity.clone();
    view! {
        <input
            data-autofocus=autofocus.then_some("")
            type=kind.input_type()
            inputmode=kind.input_mode()
            maxlength=max_characters.map(|limit| limit.to_string())
            id=field_control_id()
            aria-describedby=field_description_id()
            aria-invalid=move || invalid.get().to_string()
            placeholder=placeholder
            autocomplete="off"
            class=CONTROL_CLASS
            prop:value=move || value.get()
            prop:disabled=move || disabled.get()
            on:input=move |event| value.set(event_target_value(&event))
            on:change=move |event: Event| on_user_validity(&event)
            on:blur=while_mounted(move |event: leptos::ev::FocusEvent| on_leave(&event))
        />
    }
    .into_any()
}

const DEFAULT_TEXTAREA_ROWS: u32 = 3;
const GROWING_TEXTAREA_CLASS: &str =
    "field-sizing-content max-h-80 resize-y supports-[field-sizing:content]:resize-none";
const TEXTAREA_PADDING_AND_BORDER: &str = "0.875rem + 2px";

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn Textarea(
    value: RwSignal<String>,
    #[prop(default = DEFAULT_TEXTAREA_ROWS)] rows: u32,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional, into)] invalid: Signal<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let invalid = with_field_error(invalid);
    let on_user_validity = user_validity_handler(field_interaction());
    let on_leave = on_user_validity.clone();
    view! {
        <textarea
            id=field_control_id()
            aria-describedby=field_description_id()
            aria-invalid=move || invalid.get().to_string()
            placeholder=placeholder
            rows=rows
            class=format!("{CONTROL_CLASS} {GROWING_TEXTAREA_CLASS}")
            style=format!("min-height: calc({rows}lh + {TEXTAREA_PADDING_AND_BORDER})")
            prop:value=move || value.get()
            prop:disabled=move || disabled.get()
            on:input=move |event| value.set(event_target_value(&event))
            on:change=move |event: Event| on_user_validity(&event)
            on:blur=while_mounted(move |event: leptos::ev::FocusEvent| on_leave(&event))
        ></textarea>
    }
    .into_any()
}

const SWITCH_TRACK_CLASS: &str = "group relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full bg-gray-200 transition-colors duration-200 ease-in-out hover:bg-gray-300 aria-checked:bg-accent-600 aria-checked:hover:bg-accent-700 focus-ring disabled:cursor-not-allowed disabled:opacity-50 motion-reduce:transition-none";
const SWITCH_KNOB_CLASS: &str = "pointer-events-none inline-block size-4 translate-x-1 rounded-full bg-surface shadow transition-transform duration-200 ease-in-out group-aria-checked:translate-x-6 motion-reduce:transition-none";

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn Switch(
    #[prop(into)] checked: Signal<bool>,
    #[prop(into)] on_toggle: Callback<()>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            id=field_control_id()
            aria-describedby=field_description_id()
            aria-label=label
            aria-checked=move || checked.get().to_string()
            class=SWITCH_TRACK_CLASS
            prop:disabled=move || disabled.get()
            on:click=move |_| on_toggle.run(())
        >
            <span aria-hidden="true" class=SWITCH_KNOB_CLASS></span>
        </button>
    }
    .into_any()
}

use leptos::context::Provider;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use crate::button::{button_class, ButtonSize, ButtonTone};
use crate::controls::FieldElementIds;
use crate::editing::submit_without_reloading;
use crate::element_key::ElementKey;
use crate::fields::{
    ALIGNED_WITH_CONTROL_TEXT_CLASS, LABEL_COLUMN_CLASS, ROW_CLASS, SECTION_WIDTH_CLASS,
};
use crate::fieldset::{error_view, FieldError, FormErrors, ShownError};
use crate::tooltip::HelpTerm;
use crate::typography::{heading_element, HeadingLevel, SECTION_HEADING_ROW_CLASS};

const SUBMITTING_LABEL: &str = "Saving\u{2026}";
const CANCEL_LABEL: &str = "Cancel";
const FOOTER_BUTTON_SIZE: ButtonSize = ButtonSize::Compact;

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn FormSection(
    #[prop(optional, into)] title: Option<String>,
    #[prop(optional)] heading_level: HeadingLevel,
    #[prop(into)] submit_label: String,
    #[prop(into)] on_submit: Callback<()>,
    #[prop(optional, into)] submitting: Signal<bool>,
    #[prop(optional, into)] incomplete: Signal<bool>,
    #[prop(optional, into)] cancel_href: Option<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    children: Children,
) -> impl IntoView {
    let form_errors = FormErrors::new();
    let section_number = ElementKey::next();
    let heading_id = title
        .as_ref()
        .map(|_| format!("form-section-{section_number}-heading"));
    let heading = title.zip(heading_id.clone()).map(|(title, id)| {
        view! {
            <div class=SECTION_HEADING_ROW_CLASS>
                {heading_element(heading_level, Some(id), "text-label", title)}
            </div>
        }
    });
    let cancel = cancel_href.map(|href| {
        view! {
            <a href=href class=button_class(ButtonTone::Secondary, FOOTER_BUTTON_SIZE)>
                {CANCEL_LABEL}
            </a>
        }
    });
    let error_text = move || {
        error.get().map(|message| {
            view! {
                <p role="alert" class="text-sm text-red-600">
                    {message}
                </p>
            }
        })
    };
    let submit_text = move || {
        if submitting.get() {
            SUBMITTING_LABEL.to_owned()
        } else {
            submit_label.clone()
        }
    };
    view! {
        <section aria-labelledby=heading_id class=SECTION_WIDTH_CLASS>
            {heading}
            <form
                class="rounded-xl border border-edge bg-surface"
                novalidate
                on:submit=move |event: SubmitEvent| {
                    submit_without_reloading(
                        &event,
                        || form_errors.submit_when_valid(|| on_submit.run(())),
                    );
                }
            >
                <div>
                    <Provider value=form_errors>{children()}</Provider>
                </div>
                <div class="flex flex-wrap gap-y-2 gap-x-3 justify-between items-center py-2 px-4 bg-gray-50 border-t rounded-b-[calc(var(--radius-xl)-1px)] border-edge">
                    <div aria-live="polite">{error_text}</div>
                    <div class="flex gap-2 ml-auto">
                        {cancel}
                        <button
                            type="submit"
                            class=button_class(ButtonTone::Primary, FOOTER_BUTTON_SIZE)
                            disabled=move || incomplete.get() || submitting.get()
                        >
                            {submit_text}
                        </button>
                    </div>
                </div>
            </form>
        </section>
    }
    .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn FormRow(
    #[prop(into)] label: String,
    #[prop(optional, into)] help: Option<String>,
    #[prop(optional, into)] error: Signal<Option<FieldError>>,
    children: Children,
) -> impl IntoView {
    let row_number = ElementKey::next();
    let error_id = format!("form-row-{row_number}-error");
    let shown = ShownError::new(row_number, error);
    let control_id = format!("form-row-{row_number}");
    let label_id = format!("form-row-{row_number}-label");
    let help_id = help.as_ref().map(|_| format!("form-row-{row_number}-help"));
    let element_ids = FieldElementIds {
        control: control_id.clone(),
        label: label_id.clone(),
        description: Some(
            help_id
                .as_ref()
                .map_or_else(|| error_id.clone(), |id| format!("{id} {error_id}")),
        ),
        invalid: shown.invalid(),
        interacted: Some(shown.interacted),
    };
    let label_text = match help.zip(help_id) {
        Some((help, help_id)) => view! {
            <HelpTerm help help_id>
                {label}
            </HelpTerm>
        }
        .into_any(),
        None => label.into_any(),
    };
    view! {
        <div class=ROW_CLASS>
            <label
                id=label_id
                for=control_id
                class=format!("{LABEL_COLUMN_CLASS} {ALIGNED_WITH_CONTROL_TEXT_CLASS}")
            >
                {label_text}
            </label>
            <div class="flex flex-1 pt-1 pb-1.5 min-w-0 text-sm @sm:justify-end @sm:py-0">
                <div class="flex-1 min-w-0 max-w-sm text-left">
                    <Provider value=element_ids>{children()}</Provider>
                    {error_view(error_id, shown.visible)}
                </div>
            </div>
        </div>
    }
    .into_any()
}

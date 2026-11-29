use leptos::context::Provider;
use leptos::prelude::*;

use crate::button::{Button, ButtonSize, ButtonTone};
use crate::controls::FieldElementIds;
use crate::element_key::ElementKey;

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn Fieldset(
    #[prop(optional, into)] legend: Option<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] columns: FieldsetColumns,
    children: Children,
) -> impl IntoView {
    let fieldset_number = ElementKey::next();
    let legend_id = legend
        .as_ref()
        .map(|_| format!("fieldset-{fieldset_number}-legend"));
    let data_disabled = move || disabled.get().then_some("");
    let legend_view = legend.map(|legend| {
        view! {
            <div
                id=legend_id.clone()
                data-disabled=data_disabled
                class="text-sm font-semibold text-gray-900 data-disabled:opacity-50"
            >
                {legend}
            </div>
        }
    });
    view! {
        <fieldset
            aria-labelledby=legend_id.clone()
            prop:disabled=move || disabled.get()
            data-disabled=data_disabled
            class="space-y-5 min-w-0 motion-safe:transition-opacity data-disabled:opacity-60"
        >
            {legend_view}
            <div class=columns.class()>{children()}</div>
        </fieldset>
    }
    .into_any()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldsetColumns {
    #[default]
    One,
    Two,
}

impl FieldsetColumns {
    const fn class(self) -> &'static str {
        match self {
            Self::One => "space-y-5",
            Self::Two => "grid gap-5 sm:grid-cols-2",
        }
    }
}

#[derive(Clone)]
pub struct FieldFix {
    pub label: String,
    pub apply: Callback<()>,
}

#[derive(Clone)]
pub struct FieldError {
    pub message: String,
    pub fixes: Vec<FieldFix>,
}

impl FieldError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            fixes: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_fix(
        mut self,
        label: impl Into<String>,
        apply: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        self.fixes.push(FieldFix {
            label: label.into(),
            apply: Callback::new(move |()| apply()),
        });
        self
    }
}

impl From<String> for FieldError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

impl From<&str> for FieldError {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FormErrors {
    revealed: RwSignal<bool>,
    fields: RwSignal<Vec<(ElementKey, Signal<bool>)>>,
}

impl FormErrors {
    pub(crate) fn new() -> Self {
        Self {
            revealed: RwSignal::new(false),
            fields: RwSignal::new(Vec::new()),
        }
    }

    pub(crate) fn submit_when_valid(self, submit: impl FnOnce()) {
        self.revealed.set(true);
        let any_invalid = self
            .fields
            .with_untracked(|fields| fields.iter().any(|(_, invalid)| invalid.get_untracked()));
        if !any_invalid {
            submit();
        }
    }

    pub(crate) fn revealed(self) -> Signal<bool> {
        self.revealed.into()
    }

    pub(crate) fn register(self, key: ElementKey, invalid: Signal<bool>) {
        self.fields.update(|fields| fields.push((key, invalid)));
        on_cleanup(move || {
            self.fields
                .try_update(|fields| fields.retain(|(registered, _)| *registered != key));
        });
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ShownError {
    pub(crate) visible: Signal<Option<FieldError>>,
    pub(crate) interacted: RwSignal<bool>,
}

impl ShownError {
    pub(crate) fn new(key: ElementKey, error: Signal<Option<FieldError>>) -> Self {
        let form_errors = use_context::<FormErrors>();
        let revealed =
            form_errors.map_or_else(|| Signal::stored(false), |errors| errors.revealed.into());
        let interacted = RwSignal::new(false);
        if let Some(form_errors) = form_errors {
            form_errors.register(key, Signal::derive(move || error.with(Option::is_some)));
        }
        Self {
            visible: Signal::derive(move || {
                if revealed.get() || interacted.get() {
                    error.get()
                } else {
                    None
                }
            }),
            interacted,
        }
    }

    pub(crate) fn invalid(self) -> Signal<bool> {
        let visible = self.visible;
        Signal::derive(move || visible.with(Option::is_some))
    }
}

fn fix_button(fix: FieldFix) -> AnyView {
    view! {
        <Button tone=ButtonTone::Subtle size=ButtonSize::Dense on_click=move |_| fix.apply.run(())>
            {fix.label}
        </Button>
    }
    .into_any()
}

pub(crate) fn error_view(error_id: String, visible_error: Signal<Option<FieldError>>) -> AnyView {
    view! {
        <div
            id=error_id
            class=move || {
                if visible_error.with(Option::is_some) { "mt-1.5 space-y-1" } else { "hidden" }
            }
        >
            {move || {
                visible_error
                    .get()
                    .map(|error| {
                        let fixes = error.fixes.into_iter().map(fix_button).collect_view();
                        view! {
                            <p class="text-xs text-red-600">{error.message}</p>
                            <div class="flex flex-wrap gap-1 empty:hidden">{fixes}</div>
                        }
                    })
            }}
        </div>
    }
    .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn Field(
    #[prop(into)] label: String,
    #[prop(optional, into)] description: Option<ViewFn>,
    #[prop(optional, into)] error: Signal<Option<FieldError>>,
    #[prop(optional)] wide: bool,
    children: Children,
) -> impl IntoView {
    let field_number = ElementKey::next();
    let control_id = format!("fieldset-field-{field_number}");
    let label_id = format!("fieldset-field-{field_number}-label");
    let error_id = format!("fieldset-field-{field_number}-error");
    let description_id = description
        .as_ref()
        .map(|_| format!("fieldset-field-{field_number}-description"));
    let described_by = description_id
        .as_ref()
        .map_or_else(|| error_id.clone(), |id| format!("{id} {error_id}"));
    let shown = ShownError::new(field_number, error);
    let element_ids = FieldElementIds {
        control: control_id.clone(),
        label: label_id.clone(),
        description: Some(described_by),
        invalid: shown.invalid(),
        interacted: Some(shown.interacted),
    };
    let description_view = description.map(|description| {
        view! {
            <div id=description_id class="mt-1.5 text-xs text-gray-500">
                {description.run()}
            </div>
        }
    });
    view! {
        <div class=wide.then_some("sm:col-span-2")>
            <label id=label_id for=control_id class="block text-sm font-medium text-gray-900">
                {label}
            </label>
            <div class="mt-1.5">
                <Provider value=element_ids>{children()}</Provider>
            </div>
            {error_view(error_id, shown.visible)}
            {description_view}
        </div>
    }
    .into_any()
}

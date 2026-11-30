use std::collections::BTreeSet;

use leptos::prelude::*;

use crate::checkbox::{checkbox_input, labelled_checkbox, CheckboxText};
use crate::controls::{field_control_id, field_description_id, field_label_id};
use crate::element_key::ElementKey;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckboxOption {
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub disabled: bool,
}

impl CheckboxOption {
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    #[must_use]
    pub fn with_description(self, description: impl Into<String>) -> Self {
        Self {
            description: Some(description.into()),
            ..self
        }
    }

    #[must_use]
    pub fn disabled(self) -> Self {
        Self {
            disabled: true,
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxLayout {
    #[default]
    List,
    Inline,
}

impl CheckboxLayout {
    const fn group_class(self) -> &'static str {
        match self {
            Self::List => "space-y-3",
            Self::Inline => "flex flex-wrap items-start gap-x-6 gap-y-2",
        }
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn CheckboxGroup(
    #[prop(into)] options: Signal<Vec<CheckboxOption>>,
    #[prop(into)] selected: Signal<BTreeSet<String>>,
    #[prop(into)] on_toggle: Callback<String>,
    #[prop(optional)] layout: CheckboxLayout,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    let group_number = ElementKey::next();
    let labelled_by = field_label_id();
    let label = label.filter(|_| labelled_by.is_none());

    let rows = move || {
        options
            .get()
            .into_iter()
            .enumerate()
            .map(|(index, option)| {
                let description_id =
                    format!("checkbox-group-{group_number}-option-{index}-description");
                let described_by = option.description.as_ref().map(|_| description_id.clone());
                let checked_value = option.value.clone();
                let toggled_value = option.value;
                let option_disabled = option.disabled;
                let control = checkbox_input(
                    Signal::derive(move || selected.with(|chosen| chosen.contains(&checked_value))),
                    Callback::new(move |()| on_toggle.run(toggled_value.clone())),
                    Signal::derive(move || disabled.get() || option_disabled),
                    Signal::stored(described_by),
                    None,
                );
                labelled_checkbox(
                    control,
                    CheckboxText {
                        label: option.label,
                        description: Signal::stored(option.description),
                        description_id,
                    },
                )
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div
            role="group"
            id=field_control_id()
            aria-labelledby=labelled_by
            aria-label=label
            aria-describedby=field_description_id()
            aria-disabled=move || disabled.get().then_some("true")
            class=layout.group_class()
        >
            {rows}
        </div>
    }
    .into_any()
}

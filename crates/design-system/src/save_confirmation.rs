use leptos::prelude::*;

use crate::button::ButtonTone;
use crate::confirm_dialog::ConfirmDialog;
use crate::editing::FieldSave;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmationQuestion {
    pub title: String,
    pub body: String,
    pub confirm_label: String,
    pub tone: ButtonTone,
}

impl ConfirmationQuestion {
    #[must_use]
    pub fn destructive(
        title: impl Into<String>,
        body: impl Into<String>,
        confirm_label: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            confirm_label: confirm_label.into(),
            tone: ButtonTone::Danger,
        }
    }
}

type AwaitedSave = (FieldSave, Box<dyn FnOnce(FieldSave) + Send + Sync>);

#[derive(Clone, Copy)]
pub struct SaveConfirmation {
    open: RwSignal<bool>,
    question: RwSignal<Option<ConfirmationQuestion>>,
    awaited: StoredValue<Option<AwaitedSave>>,
}

impl Default for SaveConfirmation {
    fn default() -> Self {
        Self::new()
    }
}

impl SaveConfirmation {
    #[must_use]
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            question: RwSignal::new(None),
            awaited: StoredValue::new(None),
        }
    }

    pub fn save_or_ask(
        self,
        question: Option<ConfirmationQuestion>,
        save: FieldSave,
        store: impl FnOnce(FieldSave) + Send + Sync + 'static,
    ) {
        let Some(question) = question else {
            store(save);
            return;
        };
        self.cancel();
        self.awaited.set_value(Some((save, Box::new(store))));
        self.question.set(Some(question));
        self.open.set(true);
    }

    fn take(self) -> Option<AwaitedSave> {
        self.awaited.try_update_value(Option::take).flatten()
    }

    fn confirm(self) {
        if let Some((save, store)) = self.take() {
            store(save);
        }
    }

    fn cancel(self) {
        if let Some((save, _)) = self.take() {
            save.invalid();
        }
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn SaveConfirmationDialog(confirmation: SaveConfirmation) -> impl IntoView {
    move || {
        confirmation.question.get().map(|question| {
            view! {
                <ConfirmDialog
                    open=confirmation.open
                    title=question.title
                    body=question.body
                    confirm_label=question.confirm_label
                    tone=question.tone
                    on_confirm=Callback::new(move |()| confirmation.confirm())
                    on_cancel=Callback::new(move |()| confirmation.cancel())
                />
            }
        })
    }
}

use std::fmt::Display;

use leptos::context::Provider;
use leptos::ev::{
    AnimationEvent, BeforeUnloadEvent, FocusEvent, KeyboardEvent, MouseEvent, SubmitEvent,
};
use leptos::html::{Button, Div, Section};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlAnchorElement, ScrollIntoViewOptions, ScrollLogicalPosition};
use leptos_use_event_listener::{
    use_event_listener, use_event_listener_with_options, UseEventListenerOptions,
};
use leptos_use_window::use_window;
use send_wrapper::SendWrapper;

use crate::alert::Alert;
use crate::button::{button_class, icon_button_class, ButtonSize, ButtonTone};
use crate::confirm_dialog::ConfirmDialog;
use crate::controls::FieldElementIds;
use crate::editing::{
    focus_first, focus_is_within_or_lost, pressed_in_a_single_line_field, pressed_on_a_select,
    submit_without_reloading, timer, FieldSave, PendingSave, SaveOutcome, ATTENTION_MILLISECONDS,
    FIRST_CONTROL_SELECTOR, FIRST_INVALID_CONTROL_SELECTOR, SAVED_HIGHLIGHT_MILLISECONDS,
};
use crate::element_key::ElementKey;
use crate::field_actions::{field_actions_view, FieldAction};
use crate::focus_loss::while_mounted;
use crate::icons;
use crate::shimmer::shimmer_bar;
use crate::tone::Tone;
use crate::tooltip::{HelpTerm, OverflowTooltip, Tooltip};
use crate::typography::{heading_element, SECTION_HEADING_ROW_CLASS};

type PendingNavigation = StoredValue<Option<SendWrapper<HtmlAnchorElement>>>;
type AfterDiscard = StoredValue<Option<Callback<()>>>;

pub(crate) const SECTION_WIDTH_CLASS: &str = "@container w-full max-w-xl";
pub(crate) const LABEL_COLUMN_CLASS: &str = "pt-1.5 text-sm text-gray-500 @sm:w-40 @sm:shrink-0";
pub(crate) const ALIGNED_WITH_CONTROL_TEXT_CLASS: &str = "@sm:py-2";
pub(crate) const ROW_CLASS: &str = "relative flex flex-col px-4 py-1.5 first:rounded-t-[calc(var(--radius-xl)-1px)] after:pointer-events-none after:absolute after:inset-x-4 after:bottom-0 after:h-px after:bg-divider last:after:hidden @sm:flex-row @sm:items-center @sm:gap-4 motion-safe:transition-colors";

pub use crate::typography::HeadingLevel;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SectionState {
    #[default]
    Viewing,
    Editing,
    Saving,
    Saved,
}

impl SectionState {
    fn is_open(self) -> bool {
        matches!(self, Self::Editing | Self::Saving)
    }
}

pub struct SectionEditing {
    allowed: bool,
    on_save: Callback<FieldSave>,
    on_editing_change: Option<Callback<bool>>,
}

impl SectionEditing {
    #[must_use]
    pub fn new(on_save: impl Fn(FieldSave) + Send + Sync + 'static) -> Self {
        Self {
            allowed: true,
            on_save: Callback::new(on_save),
            on_editing_change: None,
        }
    }

    #[must_use]
    pub fn allowed(self, allowed: bool) -> Self {
        Self { allowed, ..self }
    }

    #[must_use]
    pub fn action<Input, Output, Error>(
        action: Action<Input, Result<Output, Error>>,
        request: impl Fn() -> Result<Input, SaveRejection> + Send + Sync + 'static,
    ) -> Self
    where
        Input: Send + Sync + 'static,
        Output: Send + Sync + 'static,
        Error: Display + Send + Sync + 'static,
    {
        let pending_save = StoredValue::new(None::<FieldSave>);
        Effect::new(move |_| {
            let Some(failure) = action
                .value()
                .with(|result| result.as_ref().map(failure_message))
            else {
                return;
            };
            let Some(save) = pending_save.try_update_value(Option::take).flatten() else {
                return;
            };
            match failure {
                None => save.succeeded(),
                Some(message) => save.failed(message),
            }
        });
        Self::new(move |save: FieldSave| match request() {
            Ok(input) => {
                pending_save.set_value(Some(save));
                action.dispatch(input);
            }
            Err(SaveRejection::Failed(message)) => save.failed(message),
            Err(SaveRejection::Invalid) => save.invalid(),
        })
    }

    #[must_use]
    pub fn on_editing_change(self, on_change: impl Fn(bool) + Send + Sync + 'static) -> Self {
        Self {
            on_editing_change: Some(Callback::new(on_change)),
            ..self
        }
    }
}

fn failure_message<Output, Error: Display>(result: &Result<Output, Error>) -> Option<String> {
    result.as_ref().err().map(ToString::to_string)
}

pub enum SaveRejection {
    Failed(String),
    Invalid,
}

impl From<&str> for SaveRejection {
    fn from(message: &str) -> Self {
        Self::Failed(message.to_owned())
    }
}

pub struct FieldEditor {
    view: ViewFn,
    changed: Signal<bool>,
    revert: Callback<()>,
    error: Signal<Option<String>>,
}

impl FieldEditor {
    #[must_use]
    pub fn new<Value>(
        draft: RwSignal<Value>,
        saved: impl Into<Signal<Value>>,
        view: impl Into<ViewFn>,
    ) -> Self
    where
        Value: Clone + PartialEq + Send + Sync + 'static,
    {
        let saved = saved.into();
        Self {
            view: view.into(),
            changed: Signal::derive(move || draft.with(|draft| saved.with(|saved| draft != saved))),
            revert: Callback::new(move |()| draft.set(saved.get_untracked())),
            error: Signal::default(),
        }
    }

    #[must_use]
    pub fn tracked(
        changed: impl Into<Signal<bool>>,
        revert: impl Fn() + Send + Sync + 'static,
        view: impl Into<ViewFn>,
    ) -> Self {
        Self {
            view: view.into(),
            changed: changed.into(),
            revert: Callback::new(move |()| revert()),
            error: Signal::default(),
        }
    }

    #[must_use]
    pub fn error(self, error: impl Fn() -> Option<String> + Send + Sync + 'static) -> Self {
        Self {
            error: Signal::derive(error),
            ..self
        }
    }
}

#[derive(Clone, Copy)]
struct RowStatus {
    number: ElementKey,
    changed: Signal<bool>,
    invalid: Signal<bool>,
    revert: Callback<()>,
}

#[derive(Clone, Copy)]
struct SectionContext {
    state: Signal<SectionState>,
    errors_revealed: Signal<bool>,
    rows: RwSignal<Vec<RowStatus>>,
    loading: Signal<bool>,
}

#[derive(Clone, Copy)]
struct ActiveEditor {
    section_number: ElementKey,
    has_changes: Signal<bool>,
    discard: Callback<()>,
    ask_to_discard_then: Callback<Callback<()>>,
}

#[derive(Clone, Copy)]
struct EditingScope(RwSignal<Option<ActiveEditor>>);

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn FieldGrid(children: Children) -> impl IntoView {
    let grid = move || {
        view! {
            <div class="grid gap-6 items-start grid-cols-[repeat(auto-fit,minmax(min(100%,24rem),1fr))]">
                {children()}
            </div>
        }
    };
    if use_context::<EditingScope>().is_some() {
        return grid().into_any();
    }
    view! { <Provider value=EditingScope(RwSignal::new(None))>{grid()}</Provider> }.into_any()
}

fn saved_announcement(title: Option<&str>) -> String {
    title.map_or_else(
        || "Changes saved.".to_owned(),
        |title| format!("{title} saved."),
    )
}

fn discard_warning(count: usize, title: Option<&str>) -> String {
    let changes = if count == 1 {
        "unsaved change".to_owned()
    } else {
        format!("{count} unsaved changes")
    };
    let subject = if count == 1 { "Your" } else { "All" };
    let verb = if count == 1 { "is" } else { "are" };
    match title {
        Some(title) => format!("{subject} {changes} to {title} {verb} lost if you continue."),
        None => format!("{subject} {changes} {verb} lost if you continue."),
    }
}

fn is_same_document(anchor: &HtmlAnchorElement) -> bool {
    let location = window().location();
    anchor.host() == location.host().unwrap_or_default()
        && anchor.pathname() == location.pathname().unwrap_or_default()
        && anchor.search() == location.search().unwrap_or_default()
}

fn navigating_anchor(event: &MouseEvent) -> Option<HtmlAnchorElement> {
    let modified = event.meta_key() || event.ctrl_key() || event.shift_key() || event.alt_key();
    if event.default_prevented() || event.button() != 0 || modified {
        return None;
    }
    let anchor = event
        .target()?
        .dyn_into::<Element>()
        .ok()?
        .closest("a[href]")
        .ok()??
        .dyn_into::<HtmlAnchorElement>()
        .ok()?;
    let opens_elsewhere = !matches!(anchor.target().as_str(), "" | "_self");
    let leaves_page = !opens_elsewhere && !anchor.has_attribute("download");
    (leaves_page && !is_same_document(&anchor)).then_some(anchor)
}

#[derive(Clone, Copy)]
struct EditSession {
    number: ElementKey,
    state: RwSignal<SectionState>,
    error: RwSignal<Option<String>>,
    errors_revealed: RwSignal<bool>,
    pending: PendingSave,
    attention: RwSignal<bool>,
    discard_prompt_open: RwSignal<bool>,
    rows: RwSignal<Vec<RowStatus>>,
    scope: Option<EditingScope>,
    section: NodeRef<Section>,
    edit_button: NodeRef<Button>,
    on_save: Callback<FieldSave>,
    start_highlight_timer: Callback<()>,
    start_attention_timer: Callback<()>,
}

impl EditSession {
    fn changed_count(self) -> usize {
        self.rows
            .with(|rows| rows.iter().filter(|row| row.changed.get()).count())
    }

    fn changed_count_untracked(self) -> usize {
        self.rows.with_untracked(|rows| {
            rows.iter()
                .filter(|row| row.changed.get_untracked())
                .count()
        })
    }

    fn has_unsaved_changes_untracked(self) -> bool {
        self.state.get_untracked().is_open() && self.changed_count_untracked() > 0
    }

    fn has_invalid_rows_untracked(self) -> bool {
        self.rows
            .with_untracked(|rows| rows.iter().any(|row| row.invalid.get_untracked()))
    }

    fn revert_rows(self) {
        let reverts: Vec<Callback<()>> = self
            .rows
            .with_untracked(|rows| rows.iter().map(|row| row.revert).collect());
        for revert in reverts {
            revert.run(());
        }
    }

    fn claim_scope(self, entry: ActiveEditor) -> bool {
        let Some(EditingScope(active)) = self.scope else {
            return true;
        };
        let other = active
            .get_untracked()
            .filter(|editor| editor.section_number != self.number);
        match other {
            Some(other) if other.has_changes.get_untracked() => {
                other
                    .ask_to_discard_then
                    .run(Callback::new(move |()| self.start(entry)));
                return false;
            }
            Some(other) => other.discard.run(()),
            None => {}
        }
        active.set(Some(entry));
        true
    }

    fn release(self) {
        let Some(EditingScope(active)) = self.scope else {
            return;
        };
        let holds_scope = active
            .try_get_untracked()
            .flatten()
            .is_some_and(|editor| editor.section_number == self.number);
        if holds_scope {
            active.set(None);
        }
    }

    fn focus_after_render(self, selector: &'static str) {
        let section = self.section;
        request_animation_frame(move || {
            if let Some(element) = section.try_get_untracked().flatten() {
                focus_first(&element, selector);
            }
        });
    }

    fn return_focus_to_edit_button(self) {
        let (section, edit_button) = (self.section, self.edit_button);
        request_animation_frame(move || {
            let (Some(section), Some(edit_button)) = (
                section.try_get_untracked().flatten(),
                edit_button.try_get_untracked().flatten(),
            ) else {
                return;
            };
            if focus_is_within_or_lost(&section) {
                edit_button.focus().unwrap_or_default();
            }
        });
    }

    fn start(self, entry: ActiveEditor) {
        if !self.claim_scope(entry) {
            return;
        }
        self.revert_rows();
        self.error.set(None);
        self.errors_revealed.set(false);
        self.state.set(SectionState::Editing);
        self.focus_after_render(FIRST_CONTROL_SELECTOR);
    }

    fn close(self, state: SectionState) {
        self.state.set(state);
        self.release();
        self.return_focus_to_edit_button();
    }

    fn discard(self) {
        self.revert_rows();
        self.error.set(None);
        self.errors_revealed.set(false);
        self.close(SectionState::Viewing);
    }

    fn request_discard(self) {
        if self.changed_count_untracked() > 0 {
            self.discard_prompt_open.set(true);
        } else {
            self.discard();
        }
    }

    fn save(self) {
        if self.state.get_untracked() != SectionState::Editing {
            return;
        }
        self.error.set(None);
        self.errors_revealed.set(true);
        if self.has_invalid_rows_untracked() {
            self.focus_after_render(FIRST_INVALID_CONTROL_SELECTOR);
            return;
        }
        if self.changed_count_untracked() == 0 {
            self.close(SectionState::Viewing);
            return;
        }
        self.state.set(SectionState::Saving);
        self.on_save.run(self.pending.begin());
    }

    fn resolve(self, result: SaveOutcome) {
        match result {
            SaveOutcome::Succeeded => {
                self.close(SectionState::Saved);
                self.start_highlight_timer.run(());
            }
            SaveOutcome::Unchanged => self.close(SectionState::Viewing),
            SaveOutcome::Invalid => {
                self.errors_revealed.set(true);
                self.state.set(SectionState::Editing);
                self.focus_after_render(FIRST_INVALID_CONTROL_SELECTOR);
            }
            SaveOutcome::Failed(message) => {
                self.error.set(Some(message));
                self.state.set(SectionState::Editing);
            }
        }
    }

    fn draw_attention(self) {
        let Some(element) = self.section.get_untracked() else {
            return;
        };
        focus_first(&element, FIRST_CONTROL_SELECTOR);
        let scrolling = ScrollIntoViewOptions::new();
        scrolling.set_block(ScrollLogicalPosition::Center);
        element.scroll_into_view_with_scroll_into_view_options(&scrolling);
        self.attention.set(true);
        self.start_attention_timer.run(());
    }

    fn on_keydown(self, event: &KeyboardEvent) {
        if event.default_prevented() || self.state.get_untracked() != SectionState::Editing {
            return;
        }
        match event.key().as_str() {
            "Enter" if pressed_on_a_select(event) || pressed_in_a_single_line_field(event) => {
                event.prevent_default();
                self.save();
            }
            "Escape" => {
                event.prevent_default();
                self.request_discard();
            }
            _ => {}
        }
    }
}

fn guard_navigation(session: EditSession, pending_navigation: PendingNavigation) {
    drop(use_event_listener_with_options(
        use_window(),
        leptos::ev::click,
        move |event: MouseEvent| {
            if !session.has_unsaved_changes_untracked() {
                return;
            }
            let Some(anchor) = navigating_anchor(&event) else {
                return;
            };
            event.prevent_default();
            event.stop_propagation();
            pending_navigation.set_value(Some(SendWrapper::new(anchor)));
            session.discard_prompt_open.set(true);
        },
        UseEventListenerOptions::default().capture(true),
    ));
    drop(use_event_listener(
        use_window(),
        leptos::ev::beforeunload,
        move |event: BeforeUnloadEvent| {
            if session.has_unsaved_changes_untracked() {
                event.prevent_default();
                event.set_return_value("");
            }
        },
    ));
}

fn discard_dialog(
    session: EditSession,
    title: Option<String>,
    pending_navigation: PendingNavigation,
    after_discard: AfterDiscard,
) -> AnyView {
    let warning =
        Signal::derive(move || discard_warning(session.changed_count(), title.as_deref()));
    let on_confirm = Callback::new(move |()| {
        session.discard();
        let navigation = pending_navigation.try_update_value(Option::take).flatten();
        if let Some(anchor) = navigation {
            anchor.click();
        }
        if let Some(next) = after_discard.try_update_value(Option::take).flatten() {
            next.run(());
        }
    });
    let on_cancel = Callback::new(move |()| {
        pending_navigation.try_set_value(None);
        let was_asked_by_another_section = after_discard
            .try_update_value(Option::take)
            .flatten()
            .is_some();
        if was_asked_by_another_section {
            session.draw_attention();
        }
    });
    view! {
        <ConfirmDialog
            open=session.discard_prompt_open
            title="Discard Changes?"
            body=warning
            confirm_label="Discard Changes"
            cancel_label="Keep Editing"
            tone=ButtonTone::Danger
            on_confirm=on_confirm
            on_cancel=on_cancel
        />
    }
    .into_any()
}

fn fading_in(button: AnyView) -> AnyView {
    view! {
        <span class="flex transition-opacity duration-200 ease-out motion-reduce:transition-none starting:opacity-0">
            {button}
        </span>
    }
    .into_any()
}

fn section_controls(session: EditSession, entry: ActiveEditor, label: String) -> AnyView {
    let saving = move || session.state.get() == SectionState::Saving;
    let editing_buttons = move || {
        view! {
            <span class="flex duration-200 ease-out transition-[translate,opacity] motion-reduce:transition-none starting:translate-x-[calc(100%+0.5rem)] starting:opacity-0">
                <button
                    type="button"
                    class=button_class(ButtonTone::Primary, ButtonSize::Dense)
                    aria-disabled=move || saving().to_string()
                    on:click=move |_| {
                        if !saving() {
                            session.save();
                        }
                    }
                >
                    "Save"
                </button>
            </span>
            {fading_in(
                view! {
                    <button
                        type="button"
                        class=button_class(ButtonTone::Subtle, ButtonSize::Dense)
                        aria-disabled=move || saving().to_string()
                        on:click=move |_| {
                            if !saving() {
                                session.discard();
                            }
                        }
                    >
                        "Cancel"
                    </button>
                }
                    .into_any(),
            )}
        }
        .into_any()
    };
    let edit_button = move || {
        fading_in(
            view! {
                <button
                    node_ref=session.edit_button
                    type="button"
                    class=button_class(ButtonTone::Subtle, ButtonSize::Dense)
                    aria-label=label.clone()
                    on:click=move |_| session.start(entry)
                >
                    "Edit"
                </button>
            }
            .into_any(),
        )
    };
    (move || {
        if session.state.get().is_open() {
            editing_buttons()
        } else {
            edit_button()
        }
    })
    .into_any()
}

fn status_view(state: RwSignal<SectionState>, announcement: String) -> impl IntoView {
    move || match state.get() {
        SectionState::Saving => Some(
            view! {
                {icons::spinner(icons::IconSize::Large.with(icons::IconTone::Accent))}
                "Saving\u{2026}"
            }
            .into_any(),
        ),
        SectionState::Saved => {
            Some(view! { <span class="sr-only">{announcement.clone()}</span> }.into_any())
        }
        SectionState::Viewing | SectionState::Editing => None,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one widget: the header, the rows and the saving overlay share the edit state"
)]
#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn FieldSection(
    #[prop(optional, into)] title: Option<String>,
    #[prop(optional)] heading_level: HeadingLevel,
    #[prop(optional)] actions: Option<AnyView>,
    #[prop(optional)] editing: Option<SectionEditing>,
    #[prop(optional, into)] loading: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let section_number = ElementKey::next();
    let heading_id = title
        .as_ref()
        .map(|_| format!("field-section-{section_number}-heading"));
    let state = RwSignal::new(SectionState::Viewing);
    let errors_revealed = RwSignal::new(false);
    let rows: RwSignal<Vec<RowStatus>> = RwSignal::new(Vec::new());
    let error: RwSignal<Option<String>> = RwSignal::new(None);
    let attention = RwSignal::new(false);
    let section: NodeRef<Section> = NodeRef::new();
    let section_context = SectionContext {
        state: state.into(),
        errors_revealed: errors_revealed.into(),
        rows,
        loading,
    };

    let editing = editing.filter(|editing| editing.allowed);
    let session = editing.as_ref().map(|editing| EditSession {
        number: section_number,
        state,
        error,
        errors_revealed,
        pending: PendingSave::new(),
        attention,
        discard_prompt_open: RwSignal::new(false),
        rows,
        scope: use_context::<EditingScope>(),
        section,
        edit_button: NodeRef::new(),
        on_save: editing.on_save,
        start_highlight_timer: timer(
            move || {
                if state.get_untracked() == SectionState::Saved {
                    state.set(SectionState::Viewing);
                }
            },
            SAVED_HIGHLIGHT_MILLISECONDS,
        ),
        start_attention_timer: timer(move || attention.set(false), ATTENTION_MILLISECONDS),
    });

    if let Some(session) = session {
        session.pending.resolve_with(
            move || state.get() == SectionState::Saving,
            move |result| session.resolve(result),
        );
        on_cleanup(move || session.release());
    }

    if let Some(on_change) = editing.and_then(|editing| editing.on_editing_change) {
        Effect::new(move |previous: Option<bool>| {
            let open = state.get().is_open();
            if previous.is_some_and(|previous| previous != open) {
                on_change.run(open);
            }
            open
        });
    }

    let pending_navigation: PendingNavigation = StoredValue::new(None);
    let after_discard: AfterDiscard = StoredValue::new(None);
    let edit_controls = session.map(|session| {
        guard_navigation(session, pending_navigation);
        let entry = ActiveEditor {
            section_number,
            has_changes: Signal::derive(move || session.changed_count() > 0),
            discard: Callback::new(move |()| session.discard()),
            ask_to_discard_then: Callback::new(move |next| {
                after_discard.set_value(Some(next));
                session.discard_prompt_open.set(true);
            }),
        };
        let label = title
            .as_ref()
            .map_or_else(|| "Edit".to_owned(), |title| format!("Edit {title}"));
        section_controls(session, entry, label)
    });
    let dialog = session
        .map(|session| discard_dialog(session, title.clone(), pending_navigation, after_discard));

    let announcement = saved_announcement(title.as_deref());
    let heading = (title.is_some() || actions.is_some() || edit_controls.is_some()).then(|| {
        let heading = title
            .zip(heading_id.clone())
            .map(|(title, id)| heading_element(heading_level, Some(id), "text-label", title));
        view! {
            <div class=SECTION_HEADING_ROW_CLASS>
                {heading}
                <div class="flex gap-2 items-center ml-auto" class:invisible=move || loading.get()>
                    {actions}
                    {edit_controls}
                </div>
            </div>
        }
    });
    let saving = move || state.get() == SectionState::Saving;
    let card_class = move || {
        format!(
            "rounded-xl border border-edge bg-surface motion-safe:transition-shadow motion-safe:duration-300 {}",
            if attention.get() { "ring-2 ring-focus ring-offset-2" } else { "" },
        )
    };
    let on_submit = move |event: SubmitEvent| {
        submit_without_reloading(&event, || {
            if let Some(session) = session {
                session.save();
            }
        });
    };
    let on_keydown = move |event: KeyboardEvent| {
        if let Some(session) = session {
            session.on_keydown(&event);
        }
    };

    view! {
        <section
            node_ref=section
            aria-labelledby=heading_id
            class=SECTION_WIDTH_CLASS
            on:keydown=on_keydown
        >
            {heading}
            <form class=card_class novalidate on:submit=on_submit>
                <div class="relative">
                    <dl
                        aria-busy=move || saving().to_string()
                        inert=move || saving().then_some("")
                        class=move || {
                            format!(
                                "motion-safe:transition-opacity motion-safe:duration-200 {}",
                                if saving() { "opacity-40" } else { "opacity-100" },
                            )
                        }
                    >
                        <Provider value=section_context>{children()}</Provider>
                    </dl>
                    <div
                        role="status"
                        aria-live="polite"
                        class=move || {
                            format!(
                                "absolute inset-0 flex items-center justify-center gap-2 text-sm font-medium text-gray-700 motion-safe:transition-opacity motion-safe:duration-200 {}",
                                if saving() {
                                    "opacity-100"
                                } else {
                                    "pointer-events-none opacity-0"
                                },
                            )
                        }
                    >
                        {status_view(state, announcement)}
                    </div>
                </div>
            </form>
            {move || {
                error
                    .get()
                    .map(|message| {
                        view! {
                            <div class="mt-2">
                                <Alert tone=Tone::Critical>{message}</Alert>
                            </div>
                        }
                    })
            }}
            {dialog}
        </section>
    }
    .into_any()
}

fn revert_button(
    label: String,
    revert: Callback<()>,
    unsaved: Signal<bool>,
    row: NodeRef<Div>,
) -> AnyView {
    let on_click = move |_| {
        revert.run(());
        if let Some(element) = row.get_untracked() {
            focus_first(&element, FIRST_CONTROL_SELECTOR);
        }
    };
    view! {
        <Tooltip label=label.clone()>
            <button
                type="button"
                class=move || {
                    format!(
                        "{} {}",
                        icon_button_class(ButtonTone::Ghost, ButtonSize::Compact),
                        if unsaved.get() { "" } else { "invisible" },
                    )
                }
                aria-label=label
                on:click=on_click
            >
                {icons::icon(icons::LucideGlyph::RotateCcw, icons::IconSize::Standard)}
            </button>
        </Tooltip>
    }
    .into_any()
}

#[derive(Clone)]
struct RowIds {
    control: String,
    label: String,
    help: Option<String>,
    error: Option<String>,
}

impl RowIds {
    fn new(number: ElementKey, has_help: bool, has_editor: bool) -> Self {
        Self {
            control: format!("field-{number}"),
            label: format!("field-{number}-label"),
            help: has_help.then(|| format!("field-{number}-help")),
            error: has_editor.then(|| format!("field-{number}-error")),
        }
    }

    fn description(&self) -> Option<String> {
        let ids: Vec<&str> = [self.help.as_deref(), self.error.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        (!ids.is_empty()).then(|| ids.join(" "))
    }
}

fn field_label(label: String, ids: &RowIds, help: Option<String>) -> AnyView {
    let label_element = if ids.error.is_some() {
        view! {
            <label id=ids.label.clone() for=ids.control.clone()>
                {label}
            </label>
        }
        .into_any()
    } else {
        view! { <span id=ids.label.clone()>{label}</span> }.into_any()
    };
    match (help, ids.help.clone()) {
        (Some(help), Some(help_id)) => view! {
            <HelpTerm help help_id>
                {label_element}
            </HelpTerm>
        }
        .into_any(),
        _ => label_element,
    }
}

fn register_row(rows: RwSignal<Vec<RowStatus>>, status: RowStatus) {
    rows.update(|rows| rows.push(status));
    on_cleanup(move || {
        rows.try_update(|rows| rows.retain(|row| row.number != status.number));
    });
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldRowLayout {
    #[default]
    Beside,
    Stacked,
    Paragraph,
    WholeSection,
}

impl FieldRowLayout {
    fn row_class(self) -> &'static str {
        match self {
            Self::Beside => ROW_CLASS,
            Self::Stacked => "relative flex flex-col px-4 py-1.5 first:rounded-t-[calc(var(--radius-xl)-1px)] after:pointer-events-none after:absolute after:inset-x-4 after:bottom-0 after:h-px after:bg-divider last:after:hidden motion-safe:transition-colors",
            Self::Paragraph | Self::WholeSection => "relative flex flex-col px-4 py-1.5 first:rounded-t-[calc(var(--radius-xl)-1px)] motion-safe:transition-colors",
        }
    }

    fn label_class(self) -> String {
        match self {
            Self::Beside => format!("{LABEL_COLUMN_CLASS} {ALIGNED_WITH_CONTROL_TEXT_CLASS}"),
            Self::Stacked => "pt-1.5 text-sm text-gray-500".to_owned(),
            Self::Paragraph | Self::WholeSection => "sr-only".to_owned(),
        }
    }

    fn shown_class(self) -> &'static str {
        match self {
            Self::Beside => "flex items-center gap-3 @sm:justify-end",
            Self::Stacked => "flex items-start gap-3",
            Self::Paragraph | Self::WholeSection => "flex items-start gap-3 py-1.5",
        }
    }

    fn value_class(self) -> String {
        match self {
            Self::Beside => format!(
                "min-w-0 -mx-1 rounded-md px-1 pb-1.5 pt-0.5 motion-safe:transition-opacity @sm:text-right {ALIGNED_WITH_CONTROL_TEXT_CLASS}"
            ),
            Self::Stacked => "min-w-0 flex-1 -mx-1 rounded-md px-1 pb-1.5 pt-0.5 motion-safe:transition-opacity".to_owned(),
            Self::Paragraph => "min-w-0 flex-1 mr-10 rounded-lg border border-transparent px-3 py-[var(--control-padding-block,0.4375rem)] min-h-[calc(3lh+0.875rem+2px)] motion-safe:transition-opacity".to_owned(),
            Self::WholeSection => "min-w-0 flex-1 -mx-1 rounded-md px-1 py-1 motion-safe:transition-opacity".to_owned(),
        }
    }

    fn editor_class(self) -> &'static str {
        match self {
            Self::Beside => "flex items-start gap-2 pb-1.5 pt-1 @sm:justify-end @sm:py-0",
            Self::Stacked => "flex items-start gap-2 pb-1.5 pt-1",
            Self::Paragraph | Self::WholeSection => "flex items-start gap-2 py-1.5",
        }
    }

    fn revert_class(self) -> &'static str {
        match self {
            Self::Beside => "order-last mt-0.5 @sm:order-none",
            Self::Stacked | Self::Paragraph | Self::WholeSection => "order-last",
        }
    }

    fn control_class(self) -> &'static str {
        match self {
            Self::Beside => "flex-1 min-w-0 max-w-sm text-left",
            Self::Stacked | Self::Paragraph | Self::WholeSection => "flex-1 min-w-0 text-left",
        }
    }
}

const ARRIVAL_ANIMATION_NAME: &str = "value-text";
const PLACEHOLDER_LINE_WIDTHS: [&str; 4] = ["w-32", "w-40", "w-36", "w-24"];

fn value_placeholder(value_lines: u8) -> AnyView {
    PLACEHOLDER_LINE_WIDTHS
        .iter()
        .copied()
        .cycle()
        .take(usize::from(value_lines))
        .map(|width| {
            view! { <span class="block h-lh">{shimmer_bar(width)}</span> }
        })
        .collect_view()
        .into_any()
}

fn value_fit_class(layout: FieldRowLayout, value_lines: u8) -> &'static str {
    if value_lines > 1 {
        "block h-[calc(var(--value-lines)*1lh)] line-clamp-(--value-lines)"
    } else if layout == FieldRowLayout::Paragraph {
        "block"
    } else {
        "block truncate"
    }
}

fn rises_after_loading(loading: Signal<bool>) -> RwSignal<bool> {
    let rising = RwSignal::new(false);
    Effect::new(move |was_loading: Option<bool>| {
        let is_loading = loading.get();
        if was_loading == Some(true)
            && !is_loading
            && !crate::layout_motion::prefers_reduced_motion()
        {
            rising.set(true);
        }
        is_loading
    });
    rising
}

#[expect(
    clippy::too_many_lines,
    reason = "one row: the label, the value, the editor and its error share the section state"
)]
#[component]
pub fn FieldRow(
    #[prop(into)] label: String,
    #[prop(optional, into)] help: Option<String>,
    #[prop(optional)] editor: Option<FieldEditor>,
    #[prop(optional, into)] actions: Signal<Vec<FieldAction>>,
    #[prop(optional)] layout: FieldRowLayout,
    #[prop(default = 1)] value_lines: u8,
    children: Children,
) -> impl IntoView {
    let row: NodeRef<Div> = NodeRef::new();
    let row_number = ElementKey::next();
    let ids = RowIds::new(row_number, help.is_some(), editor.is_some());
    let context = use_context::<SectionContext>();
    let state = context.map_or_else(
        || Signal::stored(SectionState::Viewing),
        |context| context.state,
    );
    let errors_revealed =
        context.map_or_else(|| Signal::stored(false), |context| context.errors_revealed);
    let loading = context.map_or_else(|| Signal::stored(false), |context| context.loading);
    let has_editor = editor.is_some();
    let section_open = move || state.get().is_open();
    let showing_editor = Signal::derive(move || has_editor && section_open());
    let changed = editor
        .as_ref()
        .map_or_else(Signal::default, |editor| editor.changed);
    let error = editor
        .as_ref()
        .map_or_else(Signal::default, |editor| editor.error);
    let interacted = RwSignal::new(false);
    Effect::new(move |_| {
        if showing_editor.get() {
            interacted.set(false);
        }
    });
    let visible_error = Signal::derive(move || {
        if showing_editor.get() && (errors_revealed.get() || interacted.get()) {
            error.get()
        } else {
            None
        }
    });
    if let (Some(context), Some(editor)) = (context, editor.as_ref()) {
        register_row(
            context.rows,
            RowStatus {
                number: row_number,
                changed: editor.changed,
                invalid: Signal::derive(move || error.with(Option::is_some)),
                revert: editor.revert,
            },
        );
    }
    let element_ids = FieldElementIds {
        control: ids.control.clone(),
        label: ids.label.clone(),
        description: ids.description(),
        invalid: Signal::derive(move || visible_error.with(Option::is_some)),
        interacted: Some(interacted),
    };

    let changed_when_saved = RwSignal::new(false);
    Effect::new(move |_| {
        if state.get() == SectionState::Saving {
            changed_when_saved.set(changed.get_untracked());
        }
    });
    let rising = rises_after_loading(loading);
    Effect::new(move |_| {
        if state.get() == SectionState::Saved
            && changed_when_saved.get_untracked()
            && !crate::layout_motion::prefers_reduced_motion()
        {
            rising.set(true);
        }
    });
    let unsaved = Signal::derive(move || showing_editor.get() && changed.get());
    let row_class = move || {
        let highlight = if unsaved.get() { "bg-amber-50" } else { "" };
        let bottom_corners = if section_open() {
            ""
        } else {
            "last:rounded-b-[calc(var(--radius-xl)-1px)]"
        };
        format!("{} {highlight} {bottom_corners}", layout.row_class())
    };
    let read_only_while_editing = move || !has_editor && section_open();

    let revert_label = format!("Revert {label}");
    let error_id = ids.error.clone();
    let editor_view = move || {
        editor.map(|editor| {
            let revert = revert_button(revert_label, editor.revert, unsaved, row);
            view! {
                <div class=move || {
                    if showing_editor.get() { layout.editor_class() } else { "hidden" }
                }>
                    <div class=layout.revert_class()>{revert}</div>
                    <div class=layout
                        .control_class()>
                        {move || showing_editor.get().then(|| editor.view.run())}
                        <p
                            id=error_id
                            class=move || {
                                if visible_error.with(Option::is_some) {
                                    "mt-1.5 text-xs text-red-600"
                                } else {
                                    "hidden"
                                }
                            }
                        >
                            {move || visible_error.get()}
                        </p>
                    </div>
                </div>
            }
        })
    };
    let value_container: NodeRef<Div> = NodeRef::new();
    crate::value_change::mark_text_changes(
        value_container,
        Signal::derive(move || {
            state.get() != SectionState::Viewing || loading.get() || rising.get()
        }),
    );
    let label_view = field_label(label, &ids, help);
    let reserved_lines_style = (value_lines > 1).then(|| format!("--value-lines: {value_lines}"));
    let value_tooltip = OverflowTooltip::new();
    let value_class = move || if loading.get() { "hidden" } else { "" };

    view! {
        <div node_ref=row class=row_class>
            <dt class=layout.label_class()>{label_view}</dt>
            <dd class="flex-1 min-w-0 text-sm text-gray-900">
                <Provider value=element_ids>
                    <div class=move || {
                        if showing_editor.get() { "hidden" } else { layout.shown_class() }
                    }>
                        <div
                            class=move || {
                                format!(
                                    "{} {}",
                                    layout.value_class(),
                                    if read_only_while_editing() { "opacity-60" } else { "" },
                                )
                            }
                            on:mouseover=move |event: MouseEvent| value_tooltip.pointer_over(&event)
                            on:mouseleave=move |_| value_tooltip.hide()
                            on:focusin=move |event: FocusEvent| value_tooltip.focused(&event)
                            on:focusout=while_mounted(move |_| value_tooltip.hide())
                        >
                            <span
                                aria-hidden="true"
                                data-value-placeholder=""
                                class:hidden=move || !loading.get()
                            >
                                {value_placeholder(value_lines)}
                            </span>
                            <div
                                node_ref=value_container
                                class=value_class
                                data-value-changed=move || rising.get().then_some("")
                                on:animationend=move |event: AnimationEvent| {
                                    if event.animation_name() == ARRIVAL_ANIMATION_NAME {
                                        rising.set(false);
                                    }
                                }
                            >
                                <span
                                    node_ref=value_tooltip.anchor
                                    class=value_fit_class(layout, value_lines)
                                    style=reserved_lines_style
                                >
                                    {children()}
                                </span>
                            </div>
                            {value_tooltip.bubble_showing_its_text()}
                        </div>
                        <div class="contents" class:invisible=move || loading.get()>
                            {move || field_actions_view(actions.get())}
                        </div>
                    </div>
                    {editor_view()}
                </Provider>
            </dd>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announces_the_saved_section() {
        assert_eq!(
            saved_announcement(Some("Classification")),
            "Classification saved."
        );
    }

    #[test]
    fn announces_a_save_without_a_title() {
        assert_eq!(saved_announcement(None), "Changes saved.");
    }

    #[test]
    fn warns_about_one_unsaved_change() {
        assert_eq!(
            discard_warning(1, Some("Classification")),
            "Your unsaved change to Classification is lost if you continue."
        );
    }

    #[test]
    fn warns_about_several_unsaved_changes() {
        assert_eq!(
            discard_warning(2, None),
            "All 2 unsaved changes are lost if you continue."
        );
    }

    #[test]
    fn describes_a_row_by_its_help_and_error() {
        let key = ElementKey::next();
        let ids = RowIds::new(key, true, true);
        assert_eq!(
            ids.description(),
            Some(format!("field-{key}-help field-{key}-error"))
        );
    }

    #[test]
    fn leaves_a_plain_row_undescribed() {
        assert_eq!(
            RowIds::new(ElementKey::next(), false, false).description(),
            None
        );
    }
}

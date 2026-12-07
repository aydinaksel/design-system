use std::collections::HashSet;
use std::sync::Arc;

use leptos::context::Provider;
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html::Tr;
use leptos::prelude::*;

use crate::focus_loss::while_mounted;

use crate::button::{button_class, icon_button_class, ButtonSize, ButtonTone};
use crate::confirm_dialog::ConfirmDialog;
use crate::controls::FieldElementIds;
use crate::dialog::DialogSize;
use crate::element_key::ElementKey;
use crate::field_values::missing_value;
use crate::fieldset::FormErrors;
use crate::form_dialog::FormDialog;
use crate::icons;
use crate::menu::RowActions;
use crate::save_confirmation::ConfirmationQuestion;
use crate::tooltip::Tooltip;
use crate::waiting_spinner::WaitingSpinner;

use super::cell_value::Align;
use super::column::Column;
use super::data_table::{
    DataTable, RowAttribute, RowReplacement, Search, ShownColumns, ACTION_BUTTON_GAP_WIDTH,
    ACTION_BUTTON_WIDTH,
};

const ACTIONS_KEY: &str = "actions";
const ISSUES_TINT_CLASS: &str =
    "bg-[color-mix(in_srgb,var(--color-accent-50)_40%,var(--color-surface))]";
const ISSUE_CLASS: &str = "flex items-start gap-1.5 text-xs text-red-600";
const ACTION_SIZE: ButtonSize = ButtonSize::Compact;
const FIX_SIZE: ButtonSize = ButtonSize::Dense;
const ADD_SIZE: ButtonSize = ButtonSize::Compact;
const SAVE_LABEL: &str = "Save Line";
const CANCEL_LABEL: &str = "Cancel";
const MORE_LABEL: &str = "More";
const EDIT_LINE_TITLE: &str = "Edit Line";
const OVERRIDE_LABEL: &str = "Override";
const USE_CALCULATED_LABEL: &str = "Use Calculated";
const CALCULATED_LABEL: &str = "Calculated";
const DISCARD_TITLE: &str = "Discard Changes?";
const OPEN_LINE_MESSAGE: &str = "Save or discard the line you are editing first.";
const DISCARD_QUESTION: &str = "The line you are editing has changes that are not saved.";
const DISCARD_LABEL: &str = "Discard Changes";
const DELETE_QUESTION: &str = "This removes the line from the order.";
const NOT_CALCULATED: &str = "\u{2014}";

pub struct LineFix<Draft> {
    pub label: String,
    pub apply: Arc<dyn Fn(&mut Draft) + Send + Sync>,
}

impl<Draft> Clone for LineFix<Draft> {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            apply: Arc::clone(&self.apply),
        }
    }
}

pub struct LineIssue<Draft> {
    pub field: &'static str,
    pub message: String,
    pub fixes: Vec<LineFix<Draft>>,
}

impl<Draft> Clone for LineIssue<Draft> {
    fn clone(&self) -> Self {
        Self {
            field: self.field,
            message: self.message.clone(),
            fixes: self.fixes.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum EditTarget {
    Existing(String),
    New,
}

pub struct LineSave<Draft: Send + Sync + 'static> {
    editing: RwSignal<Option<EditTarget>>,
    saving: RwSignal<bool>,
    error: RwSignal<Option<String>>,
    rejected: RwSignal<Vec<LineIssue<Draft>>>,
    revealed: RwSignal<bool>,
    next_line: StoredValue<Option<Callback<()>>>,
}

impl<Draft: Send + Sync + 'static> Clone for LineSave<Draft> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Draft: Send + Sync + 'static> Copy for LineSave<Draft> {}

impl<Draft: Send + Sync + 'static> LineSave<Draft> {
    pub fn succeeded(self) {
        let saved_new_line = self.editing.get_untracked() == Some(EditTarget::New);
        self.saving.set(false);
        self.editing.set(None);
        let next_line = self.next_line.get_value().filter(|_| saved_new_line);
        if let Some(next_line) = next_line {
            next_line.run(());
        }
    }

    pub fn failed(self, message: impl Into<String>) {
        self.saving.set(false);
        self.error.set(Some(message.into()));
    }

    pub fn rejected(self, issues: Vec<LineIssue<Draft>>) {
        self.saving.set(false);
        self.revealed.set(true);
        self.rejected.set(issues);
    }
}

#[derive(Clone, Copy)]
pub struct CalculatedField {
    pub calculated: Signal<Option<String>>,
    pub overridden: Signal<bool>,
    pub on_override: Callback<()>,
    pub on_use_calculated: Callback<()>,
}

pub type LineCell = (&'static str, AnyView);

pub struct LineForm<Draft: Send + Sync + 'static> {
    draft: RwSignal<Draft>,
    issues: Signal<Vec<LineIssue<Draft>>>,
    touched: RwSignal<HashSet<&'static str>>,
    calculated_keys: RwSignal<HashSet<&'static str>>,
    waits: RwSignal<Vec<Signal<bool>>>,
    headers: Arc<[(&'static str, &'static str)]>,
}

impl<Draft: Send + Sync + 'static> Clone for LineForm<Draft> {
    fn clone(&self) -> Self {
        Self {
            draft: self.draft,
            issues: self.issues,
            touched: self.touched,
            calculated_keys: self.calculated_keys,
            waits: self.waits,
            headers: Arc::clone(&self.headers),
        }
    }
}

impl<Draft: Clone + Send + Sync + 'static> LineForm<Draft> {
    #[must_use]
    pub fn draft(&self) -> RwSignal<Draft> {
        self.draft
    }

    pub fn wait_for(&self, waiting: Signal<bool>) {
        self.waits.update(|waits| waits.push(waiting));
    }

    pub fn bind(
        &self,
        read: impl Fn(&Draft) -> String + Send + Sync + Clone + 'static,
        write: impl Fn(&mut Draft, String) + Send + Sync + 'static,
    ) -> RwSignal<String> {
        let draft = self.draft;
        let part = RwSignal::new(draft.with_untracked(&read));
        Effect::watch(
            move || part.get(),
            move |text, _, _| draft.update(|value| write(value, text.clone())),
            false,
        );
        Effect::watch(
            move || draft.with(&read),
            move |text, _, _| {
                if part.with_untracked(|current| current != text) {
                    part.set(text.clone());
                }
            },
            false,
        );
        part
    }

    pub fn cell<Control: IntoView + 'static>(
        &self,
        key: &'static str,
        control: impl FnOnce() -> Control + Send + 'static,
    ) -> LineCell {
        (key, self.labelled(key, control, None))
    }

    /// A cell whose control has a note beneath it, such as what saving it
    /// empty will do. The note is announced with the control.
    pub fn hinted_cell<Control: IntoView + 'static>(
        &self,
        key: &'static str,
        control: impl FnOnce() -> Control + Send + 'static,
        hint: impl Fn() -> Option<AnyView> + Send + Sync + 'static,
    ) -> LineCell {
        (key, self.labelled(key, control, Some(ViewFn::from(hint))))
    }

    #[must_use]
    pub fn shown(&self, key: &'static str, value: Signal<String>) -> LineCell {
        let view = view! {
            <div class="flex items-center px-3 h-8 text-sm tabular-nums text-gray-900 line-shown">
                {move || value.get()}
            </div>
        };
        (key, view.into_any())
    }

    pub fn calculated<Control: IntoView + 'static>(
        &self,
        key: &'static str,
        field: CalculatedField,
        override_control: impl FnOnce() -> Control + Send + 'static,
    ) -> LineCell {
        let CalculatedField {
            calculated,
            overridden,
            on_override,
            on_use_calculated,
        } = field;
        self.calculated_keys.update(|keys| {
            keys.insert(key);
        });
        let control = self.labelled(key, override_control, None);
        let override_class = icon_button_class(ButtonTone::Ghost, ButtonSize::Dense);
        let reset_class = override_class.clone();
        let view = view! {
            <div
                class="flex gap-1 items-center line-overridden"
                class:hidden=move || !overridden.get()
            >
                <div class="flex-1 min-w-0">{control}</div>
                <Tooltip label=USE_CALCULATED_LABEL>
                    <button
                        type="button"
                        class=reset_class
                        aria-label=USE_CALCULATED_LABEL
                        on:click=move |_| on_use_calculated.run(())
                    >
                        {icons::icon(icons::LucideGlyph::RotateCcw, icons::IconSize::Standard)}
                    </button>
                </Tooltip>
            </div>
            <div
                class="flex gap-1 justify-between items-center px-3 h-8 text-sm tabular-nums line-calculated"
                class:hidden=move || overridden.get()
            >
                <Tooltip label=CALCULATED_LABEL>
                    <span class="text-gray-500">
                        {move || calculated.get().unwrap_or_else(|| NOT_CALCULATED.to_owned())}
                    </span>
                </Tooltip>
                <Tooltip label=OVERRIDE_LABEL>
                    <button
                        type="button"
                        class=override_class
                        aria-label=OVERRIDE_LABEL
                        on:click=move |_| on_override.run(())
                    >
                        {icons::icon(icons::LucideGlyph::Pencil, icons::IconSize::Standard)}
                    </button>
                </Tooltip>
            </div>
        };
        (key, view.into_any())
    }

    fn header_of(&self, key: &str) -> &'static str {
        header_in(&self.headers, key)
    }

    fn labelled<Control: IntoView + 'static>(
        &self,
        key: &'static str,
        control: impl FnOnce() -> Control + Send + 'static,
        hint: Option<ViewFn>,
    ) -> AnyView {
        let field_number = ElementKey::next();
        let control_id = format!("line-cell-{field_number}");
        let label_id = format!("line-cell-{field_number}-label");
        let hint_id = hint
            .as_ref()
            .map(|_| format!("line-cell-{field_number}-hint"));
        let touched = self.touched;
        let issues = self.issues;
        let invalid = Signal::derive(move || {
            issues.with(|issues| issues.iter().any(|issue| issue.field == key))
        });
        let element_ids = FieldElementIds {
            control: control_id.clone(),
            label: label_id.clone(),
            description: hint_id.clone(),
            invalid,
            interacted: None,
        };
        let hint_view = hint.zip(hint_id).map(|(hint, id)| {
            view! {
                <p id=id class="mt-1.5 text-xs text-gray-500 empty:hidden">
                    {move || hint.run()}
                </p>
            }
        });
        view! {
            <label id=label_id for=control_id class="sr-only">
                {self.header_of(key)}
            </label>
            <div
                class="contents"
                on:focusout=while_mounted(move |_| {
                    touched
                        .update(|keys| {
                            keys.insert(key);
                        });
                })
            >
                <Provider value=element_ids>{control()}</Provider>
                {hint_view}
            </div>
        }
        .into_any()
    }
}

fn header_in(headers: &[(&'static str, &'static str)], key: &str) -> &'static str {
    headers
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map_or("", |(_, header)| *header)
}

fn issue_view<Draft: Send + Sync + 'static>(
    issue: LineIssue<Draft>,
    header: &'static str,
    draft: RwSignal<Draft>,
) -> AnyView {
    let has_fixes = !issue.fixes.is_empty();
    let fixes = issue
        .fixes
        .into_iter()
        .map(|fix| {
            let apply = Arc::clone(&fix.apply);
            view! {
                <button
                    type="button"
                    class=button_class(ButtonTone::Secondary, FIX_SIZE)
                    on:click=move |_| draft.update(|value| apply(value))
                >
                    {fix.label}
                </button>
            }
        })
        .collect_view();
    let message = if header.is_empty() {
        issue.message
    } else {
        format!("{header}: {}", issue.message)
    };
    view! {
        <div class="space-y-1.5">
            <p class=ISSUE_CLASS>
                {icons::line_icon(icons::LucideGlyph::TriangleAlert, icons::IconSize::Small, "")}
                <span>{message}</span>
            </p>
            {has_fixes.then(|| view! { <div class="flex flex-wrap gap-1.5">{fixes}</div> })}
        </div>
    }
    .into_any()
}

pub type FormCells<Draft> = Arc<dyn Fn(&LineForm<Draft>) -> Vec<LineCell> + Send + Sync>;
pub type DraftCheck<Draft> = Arc<dyn Fn(&Draft) -> Vec<LineIssue<Draft>> + Send + Sync>;
pub type SaveQuestion<Draft> =
    Arc<dyn Fn(&Draft, &Draft) -> Option<ConfirmationQuestion> + Send + Sync>;
pub type DraftOf<Row, Draft> = Arc<dyn Fn(&Row) -> Draft + Send + Sync>;
pub type LineDetails<Draft> = Arc<dyn Fn(&LineForm<Draft>) -> AnyView + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditPlace {
    Row,
    Dialog,
}

#[cfg(feature = "hydrate")]
fn focus_first_control(row: &web_sys::HtmlTableRowElement) {
    use leptos::wasm_bindgen::JsCast;
    let first = row
        .query_selector(crate::editing::FIRST_CONTROL_SELECTOR)
        .ok()
        .flatten()
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    let Some(control) = first else {
        return;
    };
    let focusing = web_sys::FocusOptions::new();
    focusing.set_prevent_scroll(true);
    control.focus_with_options(&focusing).unwrap_or_default();
    let scrolling = web_sys::ScrollIntoViewOptions::new();
    scrolling.set_block(web_sys::ScrollLogicalPosition::Nearest);
    scrolling.set_inline(web_sys::ScrollLogicalPosition::Nearest);
    let cell = control.closest("td").ok().flatten();
    cell.as_ref()
        .unwrap_or(&control)
        .scroll_into_view_with_scroll_into_view_options(&scrolling);
}

#[derive(Clone, Copy)]
struct ActionSlots {
    row_buttons: u16,
    editing_buttons: u16,
}

impl ActionSlots {
    fn reserved(self) -> u16 {
        self.row_buttons.max(self.editing_buttons)
    }

    fn half_slots_from_row(self, row_index: u16, editing_index: u16) -> i32 {
        let reserved = i32::from(self.reserved());
        let row_start_half_slots = reserved.saturating_sub(i32::from(self.row_buttons));
        let row_half_slots =
            row_start_half_slots.saturating_add(i32::from(row_index).saturating_mul(2));
        let editing_half_slots = reserved
            .saturating_sub(i32::from(self.editing_buttons))
            .saturating_add(i32::from(editing_index))
            .saturating_mul(2);
        row_half_slots.saturating_sub(editing_half_slots)
    }
}

fn arriving_from_the_row(half_slots: i32, button: AnyView) -> AnyView {
    let style = format!(
        "--split-offset: calc({half_slots} * ({ACTION_BUTTON_WIDTH} + {ACTION_BUTTON_GAP_WIDTH}) / 2)"
    );
    view! {
        <span
            class="flex duration-200 ease-out transition-[translate,opacity] motion-reduce:transition-none starting:translate-x-(--split-offset) starting:opacity-0"
            style=style
        >
            {button}
        </span>
    }
    .into_any()
}

struct LineEditor<Row: Send + Sync + 'static, Draft: Send + Sync + 'static> {
    columns: Arc<[Column<Row>]>,
    editing: RwSignal<Option<EditTarget>>,
    draft: RwSignal<Draft>,
    baseline: RwSignal<Option<Draft>>,
    switching: RwSignal<Option<(EditTarget, Draft, EditPlace)>>,
    place: RwSignal<EditPlace>,
    details: Option<LineDetails<Draft>>,
    confirming: RwSignal<bool>,
    save_state: LineSave<Draft>,
    issues: Signal<Vec<LineIssue<Draft>>>,
    shown_issues: Signal<Vec<LineIssue<Draft>>>,
    touched: RwSignal<HashSet<&'static str>>,
    calculated_keys: RwSignal<HashSet<&'static str>>,
    waits: RwSignal<Vec<Signal<bool>>>,
    save_held: RwSignal<bool>,
    form: FormCells<Draft>,
    on_save: Callback<(Option<String>, Draft, LineSave<Draft>)>,
    deletable: bool,
    frozen_first_column: bool,
    selectable: bool,
    open_line_blocks_form: Signal<bool>,
    ask_before_saving: Option<SaveQuestion<Draft>>,
    question: RwSignal<Option<ConfirmationQuestion>>,
    asking: RwSignal<bool>,
}

impl<Row: Send + Sync + 'static, Draft: Send + Sync + 'static> Clone for LineEditor<Row, Draft> {
    fn clone(&self) -> Self {
        Self {
            columns: Arc::clone(&self.columns),
            editing: self.editing,
            draft: self.draft,
            baseline: self.baseline,
            switching: self.switching,
            place: self.place,
            details: self.details.clone(),
            confirming: self.confirming,
            save_state: self.save_state,
            issues: self.issues,
            shown_issues: self.shown_issues,
            touched: self.touched,
            calculated_keys: self.calculated_keys,
            waits: self.waits,
            save_held: self.save_held,
            form: Arc::clone(&self.form),
            on_save: self.on_save,
            open_line_blocks_form: self.open_line_blocks_form,
            ask_before_saving: self.ask_before_saving.clone(),
            question: self.question,
            asking: self.asking,
            deletable: self.deletable,
            frozen_first_column: self.frozen_first_column,
            selectable: self.selectable,
        }
    }
}

impl<Row, Draft> LineEditor<Row, Draft>
where
    Row: Clone + Send + Sync + 'static,
    Draft: Clone + PartialEq + Send + Sync + 'static,
{
    fn has_changes(&self) -> bool {
        let baseline = self.baseline.get_untracked();
        self.draft
            .with_untracked(|draft| baseline.as_ref().is_some_and(|baseline| draft != baseline))
    }

    fn start(&self, target: EditTarget, draft: Draft, place: EditPlace) {
        if self.save_state.saving.get_untracked() {
            return;
        }
        let switching_away = self
            .editing
            .with_untracked(|current| current.as_ref().is_some_and(|current| *current != target));
        if switching_away && self.has_changes() {
            self.switching.set(Some((target, draft, place)));
            self.confirming.set(true);
            return;
        }
        self.open(target, draft, place);
    }

    fn discard_and_switch(&self) {
        let waiting = self.switching.get_untracked();
        self.switching.set(None);
        if let Some((target, draft, place)) = waiting {
            self.open(target, draft, place);
        }
    }

    fn move_to_dialog(&self) {
        if !self.save_state.saving.get_untracked() {
            self.place.set(EditPlace::Dialog);
        }
    }

    fn waiting(&self) -> Signal<bool> {
        let waits = self.waits;
        Signal::derive(move || {
            waits.with(|waits| {
                waits
                    .iter()
                    .any(|waiting| waiting.try_get().unwrap_or(false))
            })
        })
    }

    fn save_once_loaded(&self) {
        let editor = self.clone();
        let waiting = self.waiting();
        let held = self.save_held;
        Effect::new(move |_| {
            if held.get() && !waiting.get() {
                held.set(false);
                editor.save();
            }
        });
    }

    fn open(&self, target: EditTarget, draft: Draft, place: EditPlace) {
        self.place.set(place);
        self.waits.set(Vec::new());
        self.save_held.set(false);
        self.touched.set(HashSet::new());
        self.save_state
            .revealed
            .set(matches!(target, EditTarget::Existing(_)));
        self.baseline.set(Some(draft.clone()));
        self.draft.set(draft);
        self.save_state.error.set(None);
        self.save_state.rejected.set(Vec::new());
        self.editing.set(Some(target));
    }

    fn cancel(&self) {
        if !self.save_state.saving.get_untracked() {
            self.editing.set(None);
        }
    }

    fn save(&self) {
        if self.save_state.saving.get_untracked() {
            return;
        }
        if self.waiting().get_untracked() {
            self.save_held.set(true);
            return;
        }
        if self.issues.with_untracked(|issues| !issues.is_empty()) {
            self.save_state.revealed.set(true);
            return;
        }
        let question = self.ask_before_saving.as_ref().and_then(|ask| {
            self.baseline.with_untracked(|saved| {
                let saved = saved.as_ref()?;
                self.draft.with_untracked(|edited| ask(saved, edited))
            })
        });
        match question {
            Some(question) => {
                self.question.set(Some(question));
                self.asking.set(true);
            }
            None => self.send(),
        }
    }

    fn send(&self) {
        let key = match self.editing.get_untracked() {
            Some(EditTarget::Existing(key)) => Some(key),
            Some(EditTarget::New) => None,
            None => return,
        };
        self.save_state.saving.set(true);
        self.save_state.error.set(None);
        self.on_save
            .run((key, self.draft.get_untracked(), self.save_state));
    }

    fn headers(&self) -> Arc<[(&'static str, &'static str)]> {
        self.columns
            .iter()
            .map(|column| (column.key, column.header))
            .collect()
    }

    fn save_controls(&self) -> AnyView {
        let saving = self.save_state.saving;
        let saver = self.clone();
        let canceller = self.clone();
        let save_class = icon_button_class(ButtonTone::Ghost, ACTION_SIZE);
        let cancel_class = save_class.clone();
        let slots = self.action_slots();
        let more_button = self.details.is_some().then(|| {
            let mover = self.clone();
            let more_class = save_class.clone();
            let button = view! {
                <Tooltip label=MORE_LABEL>
                    <button
                        type="button"
                        class=more_class
                        aria-label=MORE_LABEL
                        on:mousedown=|event: MouseEvent| event.prevent_default()
                        on:click=move |_| mover.move_to_dialog()
                    >
                        {icons::icon(icons::LucideGlyph::Ellipsis, icons::IconSize::Standard)}
                    </button>
                </Tooltip>
            };
            arriving_from_the_row(slots.half_slots_from_row(1, 1), button.into_any())
        });
        let blocked = move || saving.get();
        let loading = WaitingSpinner::follow(self.waiting());
        let busy = move || saving.get() || loading.is_shown();
        let save_icon = move || {
            if busy() {
                icons::spinner(icons::IconSize::Standard)
            } else {
                icons::icon(
                    icons::LucideGlyph::Check,
                    icons::IconSize::Standard.with(icons::IconTone::Accent),
                )
            }
        };
        let save_button = view! {
            <Tooltip label=SAVE_LABEL>
                <button
                    type="button"
                    class=save_class
                    aria-label=SAVE_LABEL
                    aria-busy=move || busy().to_string()
                    disabled=blocked
                    on:click=move |_| saver.save()
                >
                    {save_icon}
                </button>
            </Tooltip>
        };
        let cancel_button = view! {
            <Tooltip label=CANCEL_LABEL>
                <button
                    type="button"
                    class=cancel_class
                    aria-label=CANCEL_LABEL
                    on:mousedown=|event: MouseEvent| event.prevent_default()
                    on:click=move |_| canceller.cancel()
                >
                    {icons::icon(icons::LucideGlyph::X, icons::IconSize::Standard)}
                </button>
            </Tooltip>
        };
        let last_editing_index = slots.editing_buttons.saturating_sub(1);
        let cancel_replaces = if self.deletable {
            slots.row_buttons.saturating_sub(1)
        } else {
            0
        };
        view! {
            <div class="flex gap-0.5 justify-end items-center h-8">
                {arriving_from_the_row(slots.half_slots_from_row(0, 0), save_button.into_any())}
                {more_button}
                {arriving_from_the_row(
                    slots.half_slots_from_row(cancel_replaces, last_editing_index),
                    cancel_button.into_any(),
                )}
            </div>
        }
        .into_any()
    }

    fn editing_cell(
        &self,
        column: &Column<Row>,
        cells: &mut Vec<LineCell>,
        saved: Option<&Row>,
    ) -> AnyView {
        if column.key == ACTIONS_KEY {
            return view! { <td class="py-1 px-2 align-top">{self.save_controls()}</td> }
                .into_any();
        }
        let position = cells.iter().position(|(key, _)| *key == column.key);
        if let Some((_, cell)) = position.map(|index| cells.swap_remove(index)) {
            let alignment = match column.align {
                Align::Right => "[&_input]:text-right [&_.line-shown]:justify-end [&_.line-calculated]:flex-row-reverse [&_.line-calculated]:justify-start [&_.line-overridden]:flex-row-reverse",
                Align::Left | Align::Center => "",
            };
            let class = format!("px-1 py-1 align-top {alignment}");
            return view! { <td class=class>{cell}</td> }.into_any();
        }
        let content = saved.map_or_else(missing_value, |row| (column.render)(row));
        let class = format!(
            "truncate px-4 py-2.5 align-top text-gray-700 {}",
            column.align.text_class()
        );
        view! { <td class=class>{content}</td> }.into_any()
    }

    fn line_form(&self) -> LineForm<Draft> {
        LineForm {
            draft: self.draft,
            issues: self.shown_issues,
            touched: self.touched,
            calculated_keys: self.calculated_keys,
            waits: self.waits,
            headers: self.headers(),
        }
    }

    fn editing_cells(&self, saved: Option<&Row>) -> AnyView {
        let form = self.line_form();
        let mut cells = (self.form)(&form);
        let shown = use_context::<ShownColumns>().map(|shown| shown.0.get_untracked());
        self.columns
            .iter()
            .enumerate()
            .filter(|(index, _)| shown.as_ref().is_none_or(|shown| shown.contains(index)))
            .map(|(_, column)| self.editing_cell(column, &mut cells, saved))
            .collect_view()
            .into_any()
    }

    fn dialog_fields(&self, form: &LineForm<Draft>) -> AnyView {
        let mut cells = (self.form)(form);
        self.columns
            .iter()
            .filter_map(|column| {
                let index = cells.iter().position(|(key, _)| *key == column.key)?;
                let (_, cell) = cells.swap_remove(index);
                Some(view! {
                    <div>
                        <p aria-hidden="true" class="block text-sm font-medium text-gray-900">
                            {column.header}
                        </p>
                        <div class="mt-1.5">{cell}</div>
                    </div>
                })
            })
            .collect_view()
            .into_any()
    }

    fn dialog_issues(&self) -> impl IntoView {
        let issues = self.shown_issues;
        let draft = self.draft;
        let headers = self.headers();
        move || {
            let listed = issues.get();
            (!listed.is_empty()).then(|| {
                let issue_views = listed
                    .into_iter()
                    .map(|issue| {
                        let header = header_in(&headers, issue.field);
                        issue_view(issue, header, draft)
                    })
                    .collect_view();
                view! {
                    <div role="alert" class="p-3 space-y-2 rounded-lg bg-accent-50/40">
                        {issue_views}
                    </div>
                }
            })
        }
    }

    fn open_next_line_after_saving(&self, new_draft: Arc<dyn Fn() -> Draft + Send + Sync>) {
        let editor = self.clone();
        self.save_state
            .next_line
            .set_value(Some(Callback::new(move |()| {
                editor.start(EditTarget::New, new_draft(), EditPlace::Row);
            })));
    }

    fn overlays(&self, new_line_title: String) -> AnyView {
        let line_dialog = self.dialog_slot(new_line_title);
        let discarding_editor = self.clone();
        let on_discard = Callback::new(move |()| discarding_editor.discard_and_switch());
        view! {
            {line_dialog}
            <ConfirmDialog
                open=self.confirming
                title=DISCARD_TITLE
                body=DISCARD_QUESTION
                confirm_label=DISCARD_LABEL
                tone=ButtonTone::Danger
                on_confirm=on_discard
            />
            {self.question_dialog()}
        }
        .into_any()
    }

    fn question_dialog(&self) -> impl Fn() -> Option<AnyView> + Send + Sync + 'static {
        let question = self.question;
        let asking = self.asking;
        let sending_editor = self.clone();
        move || {
            let sending_editor = sending_editor.clone();
            question.get().map(|question| {
                view! {
                    <ConfirmDialog
                        open=asking
                        title=question.title
                        body=question.body
                        confirm_label=question.confirm_label
                        tone=question.tone
                        on_confirm=Callback::new(move |()| sending_editor.send())
                    />
                }
                .into_any()
            })
        }
    }

    fn adding_in_row(&self) -> Signal<bool> {
        let editing = self.editing;
        let place = self.place;
        Signal::derive(move || {
            editing.get() == Some(EditTarget::New) && place.get() == EditPlace::Row
        })
    }

    fn row_slots(&self, row_key: RowAttribute<Row>) -> (RowReplacement<Row>, ViewFn) {
        let editing = self.editing;
        let place = self.place;
        let editing_in_row = move || place.get() == EditPlace::Row;
        let replacing_editor = self.clone();
        let row_replacement: RowReplacement<Row> = Arc::new(move |row: &Row| {
            let editing_this_row = editing.get() == Some(EditTarget::Existing(row_key(row)));
            (editing_this_row && editing_in_row()).then(|| replacing_editor.editing_rows(Some(row)))
        });
        let new_line_editor = self.clone();
        let adding_in_row = self.adding_in_row();
        let trailing_rows = ViewFn::from(move || {
            adding_in_row
                .get()
                .then(|| new_line_editor.editing_rows(None))
        });
        (row_replacement, trailing_rows)
    }

    fn dialog_slot(&self, new_line_title: String) -> impl Fn() -> Option<AnyView> + Send + Sync {
        let editing = self.editing;
        let place = self.place;
        let dialog_editor = self.clone();
        move || {
            let editing_in_dialog =
                editing.with(Option::is_some) && place.get() == EditPlace::Dialog;
            editing_in_dialog.then(|| dialog_editor.line_dialog(new_line_title.clone()))
        }
    }

    fn line_dialog(&self, new_line_title: String) -> AnyView {
        let form = self.line_form();
        let fields = self.dialog_fields(&form);
        let details = self.details.as_ref().map(|details| details(&form));
        let issues = self.dialog_issues();
        let title = match self.editing.get_untracked() {
            Some(EditTarget::New) => new_line_title,
            _ => EDIT_LINE_TITLE.to_owned(),
        };
        let saver = self.clone();
        let canceller = self.clone();
        let save_state = self.save_state;
        view! {
            <FormDialog
                title=title
                size=DialogSize::Large
                on_close=Callback::new(move |()| canceller.cancel())
                on_submit=Callback::new(move |()| saver.save())
                saving=save_state.saving
                error=save_state.error
                submit_label=SAVE_LABEL
            >
                <div class="grid gap-4 sm:grid-cols-2">{fields}</div>
                {details}
                {issues}
            </FormDialog>
        }
        .into_any()
    }

    fn issues_row(&self) -> impl IntoView {
        let issues = self.shown_issues;
        let error = self.save_state.error;
        let draft = self.draft;
        let headers = self.headers();
        let frozen = self.frozen_first_column;
        let selectable = self.selectable;
        let spanned_columns = if frozen {
            self.columns.len().saturating_sub(1)
        } else {
            self.columns.len()
        };
        let column_count = spanned_columns.to_string();
        let issues_class = if frozen {
            "sticky left-(--sticky-column-width) max-w-[calc(100cqw-var(--sticky-column-width))] space-y-2 pl-8 pr-[calc(2rem+var(--sticky-actions-width,0px))] pb-4 pt-3"
        } else {
            "sticky left-0 max-w-[100cqw] space-y-2 pl-8 pr-[calc(2rem+var(--sticky-actions-width,0px))] pb-4 pt-3"
        };
        move || {
            let listed = issues.get();
            let failure = error.get();
            if listed.is_empty() && failure.is_none() {
                return None;
            }
            let issue_views = listed
                .into_iter()
                .map(|issue| {
                    let header = header_in(&headers, issue.field);
                    issue_view(issue, header, draft)
                })
                .collect_view();
            let failure_view = failure.map(|message| view! { <p class=ISSUE_CLASS>{message}</p> });
            Some(view! {
                <tr>
                    {selectable.then(|| view! { <td class=ISSUES_TINT_CLASS></td> })}
                    {frozen.then(|| view! { <td class=ISSUES_TINT_CLASS></td> })}
                    <td colspan=column_count.clone() class=ISSUES_TINT_CLASS>
                        <div role="alert" class=issues_class>
                            {issue_views}
                            {failure_view}
                        </div>
                    </td>
                </tr>
            })
        }
    }

    fn editing_rows(&self, saved: Option<&Row>) -> AnyView {
        let row: NodeRef<Tr> = NodeRef::new();
        #[cfg(feature = "hydrate")]
        Effect::new(move |_| {
            if let Some(element) = row.get() {
                focus_first_control(&element);
            }
        });
        let save_editor = self.clone();
        let cancel_editor = self.clone();
        let on_keydown = move |event: KeyboardEvent| {
            if event.default_prevented() {
                return;
            }
            match event.key().as_str() {
                "Enter" => {
                    event.prevent_default();
                    save_editor.save();
                }
                "Escape" => {
                    event.prevent_default();
                    cancel_editor.cancel();
                }
                _ => {}
            }
        };
        let cells = untrack(|| self.editing_cells(saved));
        let selection_cell = self.selectable.then(|| view! { <td></td> });
        view! {
            <tr
                node_ref=row
                class="bg-accent-50/40 [--control-padding-block:0.3125rem] [--control-height:2rem]"
                data-line-editor=""
                on:keydown=on_keydown
            >
                {selection_cell}
                {cells}
            </tr>
            {self.issues_row()}
        }
        .into_any()
    }

    fn add_button(
        &self,
        editable: Signal<bool>,
        new_draft: Arc<dyn Fn() -> Draft + Send + Sync>,
        add_label: String,
    ) -> impl Fn() -> Option<AnyView> + Send + Sync + 'static {
        let editor = self.clone();
        let editing = self.editing;
        move || {
            let adding = editing.get() == Some(EditTarget::New);
            (editable.get() && !adding).then(|| {
                let add_editor = editor.clone();
                let new_draft = Arc::clone(&new_draft);
                view! {
                    <button
                        type="button"
                        class=button_class(ButtonTone::Secondary, ADD_SIZE)
                        on:click=move |_| {
                            add_editor.start(EditTarget::New, new_draft(), EditPlace::Row);
                        }
                    >
                        {icons::contained(icons::LucideGlyph::Plus)}
                        {add_label.clone()}
                    </button>
                }
                .into_any()
            })
        }
    }

    fn action_slots(&self) -> ActionSlots {
        let more = u16::from(self.details.is_some());
        ActionSlots {
            row_buttons: 1_u16
                .saturating_add(more)
                .saturating_add(u16::from(self.deletable)),
            editing_buttons: 2_u16.saturating_add(more),
        }
    }

    fn actions_column(
        &self,
        row_key: RowAttribute<Row>,
        draft_of: DraftOf<Row, Draft>,
        rows: Signal<Option<Result<Vec<Row>, String>>>,
        on_delete: Option<Callback<String>>,
        editable: Signal<bool>,
    ) -> Column<Row> {
        let editor = self.clone();
        let editing = self.editing;
        let has_details = self.details.is_some();
        let buttons = self.action_slots().reserved();
        Column::actions(move |row: &Row| {
            if !editable.get_untracked() {
                return ().into_any();
            }
            let key = row_key(row);
            let rendered_draft = draft_of(row);
            let start_in = |place: EditPlace| {
                let start_editor = editor.clone();
                let target = EditTarget::Existing(key.clone());
                let rendered_draft = rendered_draft.clone();
                let row_key = Arc::clone(&row_key);
                let draft_of = Arc::clone(&draft_of);
                let key = key.clone();
                Callback::new(move |()| {
                    let current_draft = current_row_draft(rows, &row_key, &draft_of, &key);
                    let draft = current_draft.unwrap_or_else(|| rendered_draft.clone());
                    start_editor.start(target.clone(), draft, place);
                })
            };
            let on_edit = start_in(EditPlace::Row);
            let on_more = has_details.then(|| start_in(EditPlace::Dialog));
            let Some(on_delete) = on_delete else {
                return view! { <RowActions on_edit=on_edit edit_label="Edit Line" on_more=on_more centered=true /> }
                    .into_any();
            };
            let on_delete = Callback::new(move |()| {
                if editing.get_untracked() == Some(EditTarget::Existing(key.clone())) {
                    editing.set(None);
                }
                on_delete.run(key.clone());
            });
            view! {
                <RowActions
                    on_edit=on_edit
                    edit_label="Edit Line"
                    on_more=on_more
                    on_delete=on_delete
                    delete_label="Delete Line"
                    delete_question=DELETE_QUESTION
                    centered=true
                />
            }
            .into_any()
        })
        .action_buttons(buttons)
        .minimum_width_characters(0)
    }
}

struct EditorSetup<Row: Send + Sync + 'static, Draft: Send + Sync + 'static> {
    initial_draft: Draft,
    row_key: RowAttribute<Row>,
    draft_of: DraftOf<Row, Draft>,
    form: FormCells<Draft>,
    check: DraftCheck<Draft>,
    on_save: Callback<(Option<String>, Draft, LineSave<Draft>)>,
    on_delete: Option<Callback<String>>,
    editable: Signal<bool>,
    details: Option<LineDetails<Draft>>,
    sticky_first_column: bool,
    selectable: bool,
    ask_before_saving: Option<SaveQuestion<Draft>>,
}

fn build_editor<Row, Draft>(
    setup: EditorSetup<Row, Draft>,
    columns: Vec<Column<Row>>,
    rows: Signal<Option<Result<Vec<Row>, String>>>,
) -> LineEditor<Row, Draft>
where
    Row: Clone + Send + Sync + 'static,
    Draft: Clone + PartialEq + Send + Sync + 'static,
{
    let EditorSetup {
        initial_draft,
        row_key,
        draft_of,
        form,
        check,
        on_save,
        on_delete,
        editable,
        details,
        sticky_first_column,
        selectable,
        ask_before_saving,
    } = setup;
    let draft = RwSignal::new(initial_draft);
    let rejected: RwSignal<Vec<LineIssue<Draft>>> = RwSignal::new(Vec::new());
    let save_state = LineSave {
        editing: RwSignal::new(None),
        saving: RwSignal::new(false),
        error: RwSignal::new(None),
        rejected,
        revealed: RwSignal::new(false),
        next_line: StoredValue::new(None),
    };
    let editing = save_state.editing;
    Effect::watch(
        move || draft.track(),
        move |(), _, _| rejected.set(Vec::new()),
        false,
    );
    let issues = Signal::derive(move || {
        let mut found = draft.with(|value| check(value));
        found.extend(rejected.get());
        found
    });
    let touched: RwSignal<HashSet<&'static str>> = RwSignal::new(HashSet::new());
    let calculated_keys: RwSignal<HashSet<&'static str>> = RwSignal::new(HashSet::new());
    let revealed = save_state.revealed;
    let baseline: RwSignal<Option<Draft>> = RwSignal::new(None);
    let open_line_blocks_form = join_enclosing_form(editing, draft, baseline);
    let reveal_issues = Signal::derive(move || revealed.get() || open_line_blocks_form.get());
    let shown_issues = visible_issues(issues, reveal_issues, touched, calculated_keys);
    let without_columns: LineEditor<Row, Draft> = LineEditor {
        columns: Arc::from(Vec::new()),
        editing,
        draft,
        baseline,
        switching: RwSignal::new(None),
        place: RwSignal::new(EditPlace::Row),
        details,
        confirming: RwSignal::new(false),
        save_state,
        issues,
        shown_issues,
        touched,
        calculated_keys,
        waits: RwSignal::new(Vec::new()),
        save_held: RwSignal::new(false),
        form,
        on_save,
        deletable: on_delete.is_some(),
        frozen_first_column: sticky_first_column,
        selectable,
        open_line_blocks_form,
        ask_before_saving,
        question: RwSignal::new(None),
        asking: RwSignal::new(false),
    };
    let actions = without_columns.actions_column(row_key, draft_of, rows, on_delete, editable);
    let columns: Arc<[Column<Row>]> = columns
        .into_iter()
        .map(Column::wide_enough_to_edit)
        .chain([actions])
        .collect();
    let editor = LineEditor {
        columns,
        ..without_columns
    };
    editor.save_once_loaded();
    editor
}

pub struct RowEditingSetup<Row: Send + Sync + 'static, Draft: Send + Sync + 'static> {
    pub row_key: RowAttribute<Row>,
    pub draft_of: DraftOf<Row, Draft>,
    pub form: FormCells<Draft>,
    pub check: DraftCheck<Draft>,
    pub on_save: Callback<(Option<String>, Draft, LineSave<Draft>)>,
    pub details: Option<LineDetails<Draft>>,
    pub editable: Signal<bool>,
    pub ask_before_saving: Option<SaveQuestion<Draft>>,
}

pub(super) struct EditableRows<Row: Send + Sync + 'static> {
    pub(super) columns: Vec<Column<Row>>,
    pub(super) row_replacement: RowReplacement<Row>,
    pub(super) overlays: AnyView,
    pub(super) line_open: Signal<bool>,
}

#[derive(Clone, Copy)]
pub(super) struct EditedTable {
    pub(super) sticky_first_column: bool,
    pub(super) selectable: bool,
}

type BuildEditableRows<Row> = Arc<
    dyn Fn(
            Vec<Column<Row>>,
            Signal<Option<Result<Vec<Row>, String>>>,
            EditedTable,
        ) -> EditableRows<Row>
        + Send
        + Sync,
>;

pub struct RowEditing<Row: Send + Sync + 'static> {
    build: BuildEditableRows<Row>,
}

impl<Row: Send + Sync + 'static> RowEditing<Row> {
    pub(super) fn editable_rows(
        &self,
        columns: Vec<Column<Row>>,
        rows: Signal<Option<Result<Vec<Row>, String>>>,
        table: EditedTable,
    ) -> EditableRows<Row> {
        (self.build)(columns, rows, table)
    }
}

impl<Row, Draft> From<RowEditingSetup<Row, Draft>> for RowEditing<Row>
where
    Row: Clone + Send + Sync + 'static,
    Draft: Clone + Default + PartialEq + Send + Sync + 'static,
{
    fn from(setup: RowEditingSetup<Row, Draft>) -> Self {
        let RowEditingSetup {
            row_key,
            draft_of,
            form,
            check,
            on_save,
            details,
            editable,
            ask_before_saving,
        } = setup;
        Self {
            build: Arc::new(move |columns, rows, table: EditedTable| {
                let editor = build_editor(
                    EditorSetup {
                        initial_draft: Draft::default(),
                        row_key: Arc::clone(&row_key),
                        draft_of: Arc::clone(&draft_of),
                        form: Arc::clone(&form),
                        check: Arc::clone(&check),
                        on_save,
                        on_delete: None,
                        editable,
                        details: details.clone(),
                        sticky_first_column: table.sticky_first_column,
                        selectable: table.selectable,
                        ask_before_saving: ask_before_saving.clone(),
                    },
                    columns,
                    rows,
                );
                let editing = editor.editing;
                let (row_replacement, _) = editor.row_slots(Arc::clone(&row_key));
                EditableRows {
                    columns: editor.columns.to_vec(),
                    row_replacement,
                    overlays: editor.overlays(String::new()),
                    line_open: Signal::derive(move || editing.with(Option::is_some)),
                }
            }),
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "a component's props are its arguments; each one is a separate concern of the line table"
)]
#[component]
pub fn LineItems<Row, Draft>(
    #[prop(into)] rows: Signal<Option<Result<Vec<Row>, String>>>,
    columns: Vec<Column<Row>>,
    row_key: RowAttribute<Row>,
    draft_of: DraftOf<Row, Draft>,
    new_draft: Arc<dyn Fn() -> Draft + Send + Sync>,
    form: FormCells<Draft>,
    check: DraftCheck<Draft>,
    #[prop(into)] on_save: Callback<(Option<String>, Draft, LineSave<Draft>)>,
    #[prop(optional, into)] on_delete: Option<Callback<String>>,
    #[prop(into, default = Signal::stored(true))] editable: Signal<bool>,
    #[prop(optional, into)] locked_message: Option<String>,
    #[prop(into, default = "Add Line".to_owned())] add_label: String,
    /// For the lines of a document that is already posted: each line can be
    /// edited but none can be added.
    #[prop(optional)]
    existing_lines_only: bool,
    #[prop(optional)] opens_next_line: bool,
    #[prop(optional, into)] empty_message: Signal<String>,
    #[prop(optional)] sticky_first_column: bool,
    #[prop(optional)] search: Search,
    #[prop(optional, into)] search_placeholder: String,
    #[prop(optional)] details: Option<LineDetails<Draft>>,
    #[prop(optional)] ask_before_saving: Option<SaveQuestion<Draft>>,
) -> impl IntoView
where
    Row: Clone + Send + Sync + 'static,
    Draft: Clone + PartialEq + Send + Sync + 'static,
{
    let editor = build_editor(
        EditorSetup {
            initial_draft: new_draft(),
            row_key: Arc::clone(&row_key),
            draft_of,
            form,
            check,
            on_save,
            on_delete,
            editable,
            details,
            sticky_first_column,
            selectable: false,
            ask_before_saving,
        },
        columns,
        rows,
    );
    let columns = Arc::clone(&editor.columns);
    let open_line_blocks_form = editor.open_line_blocks_form;

    let (row_replacement, trailing_rows) = editor.row_slots(Arc::clone(&row_key));
    let overlays = editor.overlays(add_label.clone());
    if opens_next_line {
        editor.open_next_line_after_saving(Arc::clone(&new_draft));
    }
    let add_button =
        (!existing_lines_only).then(|| editor.add_button(editable, new_draft, add_label));
    let notes = line_notes(editable, locked_message, open_line_blocks_form);

    view! {
        <div>
            <DataTable
                rows=rows
                columns=columns.to_vec()
                row_key=row_key
                row_replacement=row_replacement
                trailing_rows=trailing_rows
                trailing_rows_shown=editor.adding_in_row()
                empty_message=empty_message
                hides_row_count=true
                sticky_first_column=sticky_first_column
                search=search
                search_placeholder=search_placeholder
            />
            <div class="flex gap-3 items-center mt-3 empty:hidden">{add_button} {notes}</div>
            {overlays}
        </div>
    }
    .into_any()
}

fn join_enclosing_form<Draft: PartialEq + Send + Sync + 'static>(
    editing: RwSignal<Option<EditTarget>>,
    draft: RwSignal<Draft>,
    baseline: RwSignal<Option<Draft>>,
) -> Signal<bool> {
    let form_errors = use_context::<FormErrors>();
    let form_revealed = form_errors.map_or_else(|| Signal::stored(false), FormErrors::revealed);
    let line_changed = Signal::derive(move || {
        editing.with(Option::is_some)
            && baseline.with(|baseline| draft.with(|draft| baseline.as_ref() != Some(draft)))
    });
    if let Some(form_errors) = form_errors {
        form_errors.register(ElementKey::next(), line_changed);
    }
    Signal::derive(move || form_revealed.get() && line_changed.get())
}

fn line_notes(
    editable: Signal<bool>,
    locked_message: Option<String>,
    open_line_blocks_form: Signal<bool>,
) -> AnyView {
    let locked_note = move || {
        (!editable.get())
            .then(|| locked_message.clone())
            .flatten()
            .map(|message| view! { <p class="text-sm text-gray-500">{message}</p> })
    };
    let open_line_note = move || {
        open_line_blocks_form.get().then(|| {
            view! {
                <p role="alert" class="text-sm text-red-600">
                    {OPEN_LINE_MESSAGE}
                </p>
            }
        })
    };
    view! {
        {locked_note}
        {open_line_note}
    }
    .into_any()
}

fn current_row_draft<Row: Send + Sync + 'static, Draft>(
    rows: Signal<Option<Result<Vec<Row>, String>>>,
    row_key: &RowAttribute<Row>,
    draft_of: &DraftOf<Row, Draft>,
    key: &str,
) -> Option<Draft> {
    rows.with_untracked(|rows| {
        rows.as_ref()?
            .as_ref()
            .ok()?
            .iter()
            .find(|row| row_key(row) == key)
            .map(|row| draft_of(row))
    })
}

fn visible_issues<Draft: Send + Sync + 'static>(
    issues: Signal<Vec<LineIssue<Draft>>>,
    revealed: Signal<bool>,
    touched: RwSignal<HashSet<&'static str>>,
    calculated_keys: RwSignal<HashSet<&'static str>>,
) -> Signal<Vec<LineIssue<Draft>>> {
    Signal::derive(move || {
        let all = issues.get();
        if revealed.get() {
            return all;
        }
        let anything_touched = touched.with(|touched| !touched.is_empty());
        all.into_iter()
            .filter(|issue| {
                touched.with(|touched| touched.contains(issue.field))
                    || (anything_touched && calculated_keys.with(|keys| keys.contains(issue.field)))
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::ActionSlots;

    const LONE_EDIT: ActionSlots = ActionSlots {
        row_buttons: 1,
        editing_buttons: 2,
    };
    const EDIT_AND_MORE: ActionSlots = ActionSlots {
        row_buttons: 2,
        editing_buttons: 3,
    };
    const EDIT_AND_DELETE: ActionSlots = ActionSlots {
        row_buttons: 2,
        editing_buttons: 2,
    };

    #[test]
    fn save_and_cancel_split_from_a_lone_centred_pencil() {
        assert_eq!(LONE_EDIT.half_slots_from_row(0, 0), 1);
        assert_eq!(LONE_EDIT.half_slots_from_row(0, 1), -1);
    }

    #[test]
    fn more_slides_half_a_slot_while_cancel_crosses_it() {
        assert_eq!(EDIT_AND_MORE.half_slots_from_row(0, 0), 1);
        assert_eq!(EDIT_AND_MORE.half_slots_from_row(1, 1), 1);
        assert_eq!(EDIT_AND_MORE.half_slots_from_row(0, 2), -3);
    }

    #[test]
    fn buttons_that_fill_the_row_stay_in_place() {
        assert_eq!(EDIT_AND_DELETE.half_slots_from_row(0, 0), 0);
        assert_eq!(EDIT_AND_DELETE.half_slots_from_row(1, 1), 0);
    }
}

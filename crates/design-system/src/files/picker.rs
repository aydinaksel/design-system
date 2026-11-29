use std::future::Future;

use leptos::ev::{ClipboardEvent, DragEvent};
use leptos::prelude::*;
use send_wrapper::SendWrapper;

use super::drop_target::{offer_drop, pasted_files, DropTarget};
use super::section::{hidden_picker, Picker};
use super::toolbar::drop_zone;
use super::upload::UploadRules;
use super::upload_queue::byte_count;
use super::FileKind;
use crate::button::{Button, ButtonSize, IconButton};
use crate::formatting::format_file_size;
use crate::icons::{self, IconSize, IconTone, LucideGlyph};

const DROP_ONE_FILE_PROMPT: &str = "Drop a File Here, or Browse";
const DROP_FILES_PROMPT: &str = "Drop Files Here, or Browse";
const REPLACE_LABEL: &str = "Replace";
const ADD_FILES_LABEL: &str = "Add Files";
#[cfg(not(feature = "hydrate"))]
const READ_OUTSIDE_BROWSER: &str = "Files can only be read in the browser.";

#[derive(Clone, Debug)]
pub struct PickedFile {
    file: SendWrapper<web_sys::File>,
}

impl PickedFile {
    pub(crate) fn new(file: web_sys::File) -> Self {
        Self {
            file: SendWrapper::new(file),
        }
    }

    #[must_use]
    pub fn name(&self) -> String {
        self.file.name()
    }

    #[must_use]
    pub fn size_bytes(&self) -> u64 {
        byte_count(self.file.size()).unwrap_or_default()
    }

    #[must_use]
    pub fn content_type(&self) -> Option<String> {
        Some(self.file.type_()).filter(|content_type| !content_type.is_empty())
    }

    #[must_use]
    pub fn kind(&self) -> FileKind {
        FileKind::of(&self.name(), self.content_type().as_deref())
    }

    #[must_use]
    pub fn blob(&self) -> web_sys::Blob {
        let file: &web_sys::Blob = self.file.as_ref();
        file.clone()
    }

    #[cfg(feature = "hydrate")]
    pub fn text(&self) -> impl Future<Output = Result<String, String>> + 'static {
        let promise = self.file.text();
        async move {
            wasm_bindgen_futures::JsFuture::from(promise)
                .await
                .map_err(|error| format!("{error:?}"))?
                .as_string()
                .ok_or_else(|| "The file could not be read as text.".to_owned())
        }
    }

    #[cfg(feature = "hydrate")]
    pub fn bytes(&self) -> impl Future<Output = Result<Vec<u8>, String>> + 'static {
        let promise = self.file.array_buffer();
        async move {
            let buffer = wasm_bindgen_futures::JsFuture::from(promise)
                .await
                .map_err(|error| format!("{error:?}"))?;
            Ok(js_sys::Uint8Array::new(&buffer).to_vec())
        }
    }

    #[cfg(not(feature = "hydrate"))]
    pub fn text(&self) -> impl Future<Output = Result<String, String>> + 'static {
        std::future::ready(Err(READ_OUTSIDE_BROWSER.to_owned()))
    }

    #[cfg(not(feature = "hydrate"))]
    pub fn bytes(&self) -> impl Future<Output = Result<Vec<u8>, String>> + 'static {
        std::future::ready(Err(READ_OUTSIDE_BROWSER.to_owned()))
    }
}

struct FileFacts {
    name: String,
    content_type: Option<String>,
    size_bytes: u64,
}

impl FileFacts {
    fn of(file: &PickedFile) -> Self {
        Self {
            name: file.name(),
            content_type: file.content_type(),
            size_bytes: file.size_bytes(),
        }
    }
}

fn rejections(rules: &UploadRules, candidates: &[FileFacts]) -> Vec<Option<String>> {
    let mut accepted_any = false;
    candidates
        .iter()
        .map(|candidate| {
            let rejection = if accepted_any && !rules.multiple() {
                Some(UploadRules::too_many_message().to_owned())
            } else {
                rules.rejection(
                    &candidate.name,
                    candidate.content_type.as_deref(),
                    candidate.size_bytes,
                )
            };
            accepted_any = accepted_any || rejection.is_none();
            rejection
        })
        .collect()
}

struct Sorted {
    accepted: Vec<PickedFile>,
    first_rejection: Option<String>,
}

fn sort(rules: &UploadRules, files: Vec<web_sys::File>) -> Sorted {
    let picked: Vec<PickedFile> = files.into_iter().map(PickedFile::new).collect();
    let facts: Vec<FileFacts> = picked.iter().map(FileFacts::of).collect();
    let verdicts = rejections(rules, &facts);
    let first_rejection = verdicts.iter().flatten().next().cloned();
    let accepted = picked
        .into_iter()
        .zip(verdicts)
        .filter_map(|(file, rejection)| rejection.is_none().then_some(file))
        .collect();
    Sorted {
        accepted,
        first_rejection,
    }
}

fn picked_row(file: &PickedFile, action: AnyView) -> AnyView {
    view! {
        <li class="flex gap-3 items-center py-2 px-3 text-sm rounded-lg border border-edge bg-surface">
            {icons::icon(file.kind().glyph(), IconSize::Standard.with(IconTone::Muted))}
            <span class="flex-1 min-w-0 font-medium text-gray-900 truncate">{file.name()}</span>
            <span class="tabular-nums text-gray-500 shrink-0">
                {format_file_size(file.size_bytes())}
            </span> {action}
        </li>
    }
    .into_any()
}

fn picked_list(
    picked: Signal<Vec<PickedFile>>,
    on_change: Callback<Vec<PickedFile>>,
    multiple: bool,
    disabled: Signal<bool>,
    open_picker: Callback<()>,
) -> AnyView {
    let rows = picked
        .get()
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let action = if multiple {
                view! {
                    <IconButton
                        glyph=LucideGlyph::X
                        label=format!("Remove {}", file.name())
                        size=ButtonSize::Dense
                        disabled=disabled
                        on_click=move |_| {
                            let remaining = picked
                                .get_untracked()
                                .into_iter()
                                .enumerate()
                                .filter_map(|(position, file)| (position != index).then_some(file))
                                .collect();
                            on_change.run(remaining);
                        }
                    />
                }
                .into_any()
            } else {
                view! {
                    <Button
                        size=ButtonSize::Compact
                        disabled=disabled
                        on_click=move |_| open_picker.run(())
                    >
                        {REPLACE_LABEL}
                    </Button>
                }
                .into_any()
            };
            picked_row(file, action)
        })
        .collect_view();
    let add_more = multiple.then(|| {
        view! {
            <Button
                size=ButtonSize::Compact
                glyph=Some(LucideGlyph::Upload)
                disabled=disabled
                on_click=move |_| open_picker.run(())
            >
                {ADD_FILES_LABEL}
            </Button>
        }
    });
    view! {
        <ul class="space-y-2">{rows}</ul>
        {add_more}
    }
    .into_any()
}

#[component]
pub fn FilePicker(
    #[prop(into)] picked: Signal<Vec<PickedFile>>,
    #[prop(into)] on_change: Callback<Vec<PickedFile>>,
    #[prop(optional)] rules: UploadRules,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let hint = rules.hint();
    let multiple = rules.multiple();
    let prompt = if multiple {
        DROP_FILES_PROMPT
    } else {
        DROP_ONE_FILE_PROMPT
    };
    let file_input = Picker {
        input: NodeRef::new(),
        accept: rules.accept_attribute(),
        multiple,
        capture: None,
    };
    let open_picker = file_input.opener();
    let rules = StoredValue::new(rules);
    let problem: RwSignal<Option<String>> = RwSignal::new(None);
    let drop_target = DropTarget::new();

    let deliver = move |files: Vec<web_sys::File>| {
        if files.is_empty() || disabled.get_untracked() {
            return;
        }
        let sorted = rules.with_value(|rules| sort(rules, files));
        problem.set(sorted.first_rejection);
        if sorted.accepted.is_empty() {
            return;
        }
        let mut changed = if multiple {
            picked.get_untracked()
        } else {
            Vec::new()
        };
        changed.extend(sorted.accepted);
        on_change.run(changed);
    };
    let accepting = move || !disabled.get();
    let dragging_over = move || drop_target.files_over_section() && accepting();
    let section_class = move || {
        let highlight = drop_target.files_elsewhere_on_page() && accepting();
        format!(
            "relative space-y-3 rounded-xl transition-shadow {}",
            if highlight {
                "ring-2 ring-accent-200 ring-offset-4"
            } else {
                ""
            }
        )
    };
    let content = move || {
        if picked.with(Vec::is_empty) {
            return drop_zone(prompt, hint.clone(), disabled, open_picker);
        }
        picked_list(picked, on_change, multiple, disabled, open_picker)
    };
    let problem_view = move || {
        problem.get().map(|message| {
            view! {
                <p role="alert" class="text-xs text-red-600">
                    {message}
                </p>
            }
        })
    };

    view! {
        <div
            class=section_class
            on:dragenter=move |event: DragEvent| drop_target.enter(&event)
            on:dragover=move |event: DragEvent| offer_drop(&event, accepting())
            on:dragleave=move |event: DragEvent| drop_target.leave(&event)
            on:drop=move |event: DragEvent| deliver(drop_target.dropped(&event))
            on:paste=move |event: ClipboardEvent| {
                let pasted = pasted_files(&event);
                if !pasted.is_empty() {
                    event.prevent_default();
                    deliver(pasted);
                }
            }
        >
            {content}
            {problem_view}
            <Show when=dragging_over>
                <div class="flex absolute inset-0 z-20 justify-center items-center text-sm font-medium rounded-xl border-2 border-dashed pointer-events-none border-accent-500 bg-accent-50/90 text-accent-700">
                    "Drop to Choose"
                </div>
            </Show>
            {hidden_picker(file_input, deliver)}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEN_MEGABYTES: u64 = 10_485_760;

    fn facts(name: &str, size_bytes: u64) -> FileFacts {
        FileFacts {
            name: name.to_owned(),
            content_type: None,
            size_bytes,
        }
    }

    #[test]
    fn a_single_file_picker_keeps_the_first_acceptable_file() {
        let rules = UploadRules::accepting([FileKind::Spreadsheet]).one_file();
        let verdicts = rejections(
            &rules,
            &[
                facts("notes.docx", 10),
                facts("statement.csv", 10),
                facts("second.csv", 10),
            ],
        );
        assert_eq!(
            verdicts,
            vec![
                Some("Only spreadsheets can be attached here.".to_owned()),
                None,
                Some(UploadRules::too_many_message().to_owned()),
            ]
        );
    }

    #[test]
    fn a_multiple_file_picker_rejects_only_what_breaks_a_rule() {
        let rules = UploadRules::any_file().up_to(TEN_MEGABYTES);
        let verdicts = rejections(
            &rules,
            &[facts("small.pdf", 10), facts("huge.pdf", TEN_MEGABYTES * 2)],
        );
        assert_eq!(verdicts.first(), Some(&None));
        assert!(verdicts.get(1).is_some_and(Option::is_some));
    }
}

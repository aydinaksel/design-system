use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use chrono::NaiveDate;
use design_system::table::{CellValue, Column, DataTable};
use design_system::ArrivingPage;
use design_system::{
    file_arranger, file_cell, file_remover, file_uploader, Arrangement, FileArranger, FileCategory,
    FileGrid, FileKind, FileLayout, FileList, FilePicker, FileRemover, FileSection, FileUploader,
    PageHeader, PendingUpload, PickedFile, StoredFile, UploadFailure, UploadRules,
};
use leptos::prelude::*;

use super::section;
use crate::fake_data::swatch;

pub const SAMPLE_PDF_PATH: &str = "/gallery-files/sample-delivery-note.pdf";
pub const MISSING_IMAGE_PATH: &str = "/gallery-files/missing-photo.jpg";
const SAMPLE_CSV_URL: &str = "data:text/csv,crate,sku,pieces%0A1,TRVT-024,48%0A2,GRNT-076,32";

fn added(file: StoredFile, size_bytes: u64, added_by: &str, day: u32) -> StoredFile {
    StoredFile {
        size_bytes: Some(size_bytes),
        added_by: Some(added_by.to_owned()),
        added_on: NaiveDate::from_ymd_opt(2026, 11, day),
        ..file
    }
}

fn swatch_photo(key: &str, name: &str, color_hex: &str) -> StoredFile {
    StoredFile {
        content_type: Some("image/jpeg".to_owned()),
        ..StoredFile::new(key, name, swatch(color_hex).display_url)
    }
}

fn sample_documents() -> Vec<StoredFile> {
    vec![
        added(
            StoredFile::new(
                "delivery-note",
                "delivery-note-DN-10482.pdf",
                SAMPLE_PDF_PATH,
            ),
            1094,
            "Aydin",
            3,
        ),
        added(
            StoredFile::new(
                "bill-of-lading",
                "bill-of-lading-MSKU-4471029-ashworth-interiors-final-signed-copy.pdf",
                SAMPLE_PDF_PATH,
            ),
            2_516_582,
            "Stephanie",
            2,
        ),
        added(
            StoredFile::new("packing-list", "packing-list.csv", SAMPLE_CSV_URL),
            48_230,
            "Aydin",
            2,
        ),
        added(
            StoredFile::new("supplier-email", "Re: revised ETA for MSKU4471029.eml", "#"),
            182_004,
            "Mailbox",
            1,
        ),
        StoredFile::new("site-drawing", "kitchen-elevation.dwg", "#"),
        added(
            swatch_photo("crate-photo", "crate-3-loaded.jpg", "8b9a7a"),
            3_840_112,
            "Warehouse",
            3,
        ),
    ]
}

fn sample_photos() -> Vec<StoredFile> {
    vec![
        swatch_photo("travertine", "ivory-honed-travertine.jpg", "e8e0d0"),
        swatch_photo("granite", "black-polished-granite.jpg", "3a3a3a"),
        swatch_photo("slate", "green-brushed-slate.jpg", "8b9a7a"),
        StoredFile {
            content_type: Some("image/jpeg".to_owned()),
            ..StoredFile::new(
                "missing",
                "photo-that-failed-to-load.jpg",
                MISSING_IMAGE_PATH,
            )
        },
        swatch_photo("limestone", "beige-tumbled-limestone.jpg", "d8c4a4"),
        StoredFile::new("specification", "specification-sheet.pdf", SAMPLE_PDF_PATH),
    ]
}

fn file_columns() -> Vec<Column<StoredFile>> {
    vec![
        Column::view(
            "name",
            "File",
            |file: &StoredFile| CellValue::Text(file.name.clone()),
            file_cell,
        )
        .minimum_width_characters(36)
        .sortable()
        .searchable(),
        Column::text("kind", "Type", |file: &StoredFile| file.type_label())
            .minimum_width_characters(12)
            .filterable(),
        Column::text("added_by", "Added By", |file: &StoredFile| {
            file.added_by.clone().unwrap_or_default()
        })
        .filterable(),
        Column::text("added_on", "Added On", |file: &StoredFile| {
            file.added_on
                .map(|date| date.to_string())
                .unwrap_or_default()
        })
        .minimum_width_characters(10)
        .sortable(),
    ]
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn FilesPage() -> impl IntoView {
    let documents = Signal::stored(sample_documents());
    let photos = Signal::stored(sample_photos());
    let no_files = Signal::stored(Vec::<StoredFile>::new());
    let table_rows = Signal::stored(Some(Ok::<_, String>(sample_documents())));

    view! {
        <ArrivingPage class="py-8 px-6 mx-auto space-y-10 max-w-screen-2xl">
            <PageHeader title="Files" />
            {arranging_section()}
            {picking_sections()}
            {uploading_sections()}
            {section(
                "Documents on a Record",
                view! {
                    <div class="max-w-xl">
                        <FileList files=documents label="Delivery Documents" />
                    </div>
                }
                    .into_any(),
            )}
            {section(
                "Images",
                view! { <FileGrid files=photos label="Product Photos" /> }.into_any(),
            )}
            {section(
                "No Files Yet",
                view! {
                    <div class="max-w-xl">
                        <FileList files=no_files label="Delivery Documents" />
                    </div>
                }
                    .into_any(),
            )}
            {section(
                "Files in a Table",
                view! {
                    <DataTable
                        rows=table_rows
                        columns=file_columns()
                        empty_message="No files found."
                    />
                }
                    .into_any(),
            )}
        </ArrivingPage>
    }
    .into_any()
}

#[cfg(feature = "ssr")]
const SIMULATED_UPLOAD_MILLISECONDS: u64 = 1200;
#[cfg(feature = "ssr")]
const SIMULATED_REMOVAL_MILLISECONDS: u64 = 600;
pub(crate) const TEN_MEGABYTES: u64 = 10_485_760;
const PHOTO_LONGEST_EDGE_PIXELS: u32 = 2048;
const FLAKY_ATTEMPTS_PER_SUCCESS: u64 = 3;
const DROPPED_ATTEMPTS_PER_SUCCESS: u64 = 2;
const DROPPED_CONNECTION_MESSAGE: &str = "The connection dropped.";

static NEXT_UPLOADED_NUMBER: AtomicU64 = AtomicU64::new(0);
static FLAKY_CONNECTION: AtomicBool = AtomicBool::new(false);
static UPLOAD_ATTEMPTS: AtomicU64 = AtomicU64::new(0);

fn connection_drops() -> bool {
    let attempt = UPLOAD_ATTEMPTS.fetch_add(1, Ordering::Relaxed);
    FLAKY_CONNECTION.load(Ordering::Relaxed)
        && attempt
            .checked_rem(FLAKY_ATTEMPTS_PER_SUCCESS)
            .is_some_and(|remainder| remainder < DROPPED_ATTEMPTS_PER_SUCCESS)
}

#[server]
pub async fn simulate_upload(name: String) -> Result<(), ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(
        SIMULATED_UPLOAD_MILLISECONDS,
    ))
    .await;
    if name.contains("fail") {
        return Err(ServerFnError::new("The server turned this file away."));
    }
    Ok(())
}

#[server]
pub async fn simulate_removal(name: String) -> Result<(), ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(
        SIMULATED_REMOVAL_MILLISECONDS,
    ))
    .await;
    if name.contains("locked") {
        crate::deliberate_failure::mark_response_as_deliberate_failure();
        return Err(ServerFnError::new("It is attached to an open invoice."));
    }
    Ok(())
}

fn server_message(error: ServerFnError) -> String {
    match error {
        ServerFnError::ServerError(message) => message,
        other => other.to_string(),
    }
}

fn uploaded_copy(file: &PickedFile) -> StoredFile {
    let number = NEXT_UPLOADED_NUMBER.fetch_add(1, Ordering::Relaxed);
    let url = web_sys::Url::create_object_url_with_blob(&file.blob()).unwrap_or_default();
    StoredFile {
        content_type: file.content_type(),
        size_bytes: Some(file.size_bytes()),
        added_by: Some("You".to_owned()),
        added_on: Some(chrono::Local::now().date_naive()),
        ..StoredFile::new(format!("uploaded-{number}"), file.name(), url)
    }
}

pub(crate) fn gallery_uploader() -> FileUploader {
    file_uploader(|pending: PendingUpload| async move {
        if connection_drops() {
            return Err(UploadFailure::Interrupted(
                DROPPED_CONNECTION_MESSAGE.to_owned(),
            ));
        }
        simulate_upload(pending.file.name()).await?;
        Ok(uploaded_copy(&pending.file))
    })
}

pub(crate) fn gallery_remover() -> FileRemover {
    file_remover(|file: StoredFile| async move {
        simulate_removal(file.name).await.map_err(server_message)
    })
}

pub(crate) fn attached_documents() -> Vec<StoredFile> {
    vec![
        added(
            StoredFile::new(
                "attached-delivery-note",
                "delivery-note-DN-10482.pdf",
                SAMPLE_PDF_PATH,
            ),
            1094,
            "Aydin",
            3,
        ),
        added(
            StoredFile::new(
                "attached-locked",
                "locked-supplier-invoice.pdf",
                SAMPLE_PDF_PATH,
            ),
            48_230,
            "Stephanie",
            2,
        ),
    ]
}

fn statement_summary(picked: RwSignal<Vec<PickedFile>>) -> impl Fn() -> AnyView {
    let summary = LocalResource::new(move || {
        let file = picked.get().into_iter().next();
        async move {
            let file = file?;
            Some(file.text().await.map(|text| text.lines().count()))
        }
    });
    move || {
        match summary.get().flatten() {
        Some(Ok(line_count)) => view! { <p class="text-sm text-gray-600">{format!("Read {line_count} lines in the browser.")}</p> }
        .into_any(),
        Some(Err(message)) => view! { <p class="text-sm text-red-600">{message}</p> }.into_any(),
        None => ().into_any(),
    }
    }
}

fn picking_sections() -> AnyView {
    let statement = RwSignal::new(Vec::<PickedFile>::new());
    let attachments = RwSignal::new(Vec::<PickedFile>::new());
    view! {
        {section(
            "Pick a File to Read",
            view! {
                <div class="space-y-3 max-w-xl">
                    <p class="text-sm text-gray-600">
                        "The file stays in the browser. The page reads it, as bank reconciliation reads a statement."
                    </p>
                    <FilePicker
                        picked=statement
                        on_change=move |files| statement.set(files)
                        rules=UploadRules::accepting([FileKind::Spreadsheet]).one_file()
                    />
                    {statement_summary(statement)}
                </div>
            }
                .into_any(),
        )}
        {section(
            "Pick Several Files",
            view! {
                <div class="max-w-xl">
                    <FilePicker
                        picked=attachments
                        on_change=move |files| attachments.set(files)
                        rules=UploadRules::accepting([FileKind::Pdf, FileKind::Image])
                            .up_to(TEN_MEGABYTES)
                    />
                </div>
            }
                .into_any(),
        )}
    }
    .into_any()
}

fn uploading_sections() -> AnyView {
    let documents = Signal::stored(attached_documents());
    let no_photos = Signal::stored(Vec::<StoredFile>::new());
    let no_statement = Signal::stored(Vec::<StoredFile>::new());
    let locked = Signal::stored(true);
    let flaky = RwSignal::new(false);
    let toggle_connection = move |_| {
        let now_flaky = !flaky.get_untracked();
        FLAKY_CONNECTION.store(now_flaky, Ordering::Relaxed);
        flaky.set(now_flaky);
    };
    let connection_label = move || {
        if flaky.get() {
            "Restore the Connection"
        } else {
            "Simulate a Flaky Connection"
        }
    };
    view! {
        {section(
            "Upload Documents",
            view! {
                <div class="max-w-xl">
                    <FileSection
                        files=documents
                        label="Delivery Documents"
                        rules=UploadRules::accepting([FileKind::Pdf, FileKind::Image])
                            .up_to(TEN_MEGABYTES)
                        upload=gallery_uploader()
                        remove=gallery_remover()
                    />
                </div>
            }
                .into_any(),
        )}
        {section(
            "Upload Photos",
            view! {
                <p class="mb-2 max-w-xl text-sm text-gray-600">
                    "On a phone, Take Photo opens the camera. Photos shrink to 2048 pixels on their longest side before they upload, and a dropped connection retries on its own."
                </p>
                <button
                    type="button"
                    class="mb-4 text-xs cursor-pointer hover:underline text-accent-600"
                    aria-pressed=move || flaky.get().to_string()
                    on:click=toggle_connection
                >
                    {connection_label}
                </button>
                <FileSection
                    files=no_photos
                    label="Delivery Photos"
                    layout=FileLayout::Grid
                    rules=UploadRules::accepting([FileKind::Image])
                        .up_to(TEN_MEGABYTES)
                        .shrinking_photos_to(PHOTO_LONGEST_EDGE_PIXELS)
                    upload=gallery_uploader()
                    remove=gallery_remover()
                    camera=true
                />
            }
                .into_any(),
        )}
        {section(
            "Upload One File",
            view! {
                <div class="max-w-xl">
                    <FileSection
                        files=no_statement
                        label="Bank Statement"
                        rules=UploadRules::accepting([FileKind::Spreadsheet]).one_file()
                        upload=gallery_uploader()
                    />
                </div>
            }
                .into_any(),
        )}
        {section(
            "Uploads Disabled",
            view! {
                <div class="max-w-xl">
                    <FileSection
                        files=no_statement
                        label="Locked Documents"
                        upload=gallery_uploader()
                        disabled=locked
                    />
                </div>
            }
                .into_any(),
        )}
    }
    .into_any()
}

#[cfg(feature = "ssr")]
const SIMULATED_ARRANGEMENT_MILLISECONDS: u64 = 700;

#[server]
pub async fn simulate_arrangement(primary_name: String) -> Result<(), ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(
        SIMULATED_ARRANGEMENT_MILLISECONDS,
    ))
    .await;
    if primary_name.contains("locked") {
        return Err(ServerFnError::new(
            "A locked photo can't become the primary one.",
        ));
    }
    Ok(())
}

fn stone_categories() -> Vec<FileCategory> {
    vec![
        FileCategory::new("swatch", "Swatch"),
        FileCategory::new("slab", "Full Slab"),
        FileCategory::new("close-up", "Close-up"),
        FileCategory::new("installed", "Installed"),
    ]
}

fn categorized(file: StoredFile, category: &str) -> StoredFile {
    StoredFile {
        category: Some(category.to_owned()),
        ..file
    }
}

fn product_photos() -> Vec<StoredFile> {
    vec![
        categorized(
            swatch_photo("travertine-swatch", "travertine-swatch.jpg", "e8e0d0"),
            "swatch",
        ),
        categorized(
            swatch_photo("travertine-slab", "travertine-full-slab.jpg", "ddd2bd"),
            "slab",
        ),
        categorized(
            swatch_photo("travertine-detail", "travertine-close-up.jpg", "cfc3a8"),
            "close-up",
        ),
        categorized(
            swatch_photo("travertine-kitchen", "travertine-kitchen.jpg", "b9ab8f"),
            "installed",
        ),
        swatch_photo("locked-photo", "locked-photo.jpg", "8b9a7a"),
    ]
}

fn gallery_arranger(photos: StoredValue<Vec<StoredFile>>) -> FileArranger {
    file_arranger(move |arrangement: Vec<Arrangement>| {
        let primary_name = arrangement
            .first()
            .and_then(|placed| {
                photos.with_value(|photos| {
                    photos
                        .iter()
                        .find(|photo| photo.key == placed.key)
                        .map(|photo| photo.name.clone())
                })
            })
            .unwrap_or_default();
        async move {
            simulate_arrangement(primary_name)
                .await
                .map_err(server_message)
        }
    })
}

fn arranging_section() -> AnyView {
    let photos = product_photos();
    let photo_lookup = StoredValue::new(photos.clone());
    let server_photos = RwSignal::new(photos);
    let colleague_reorders = move |_| server_photos.update(|photos| photos.reverse());
    view! {
        {section(
            "Arrange Product Photos",
            view! {
                <button
                    type="button"
                    class="mb-4 text-xs cursor-pointer hover:underline text-accent-600"
                    on:click=colleague_reorders
                >
                    "Simulate a Colleague's Reorder"
                </button>
                <FileSection
                    files=server_photos
                    label="Product Photos"
                    layout=FileLayout::Grid
                    rules=UploadRules::accepting([FileKind::Image]).up_to(TEN_MEGABYTES)
                    upload=gallery_uploader()
                    remove=gallery_remover()
                    arrange=gallery_arranger(photo_lookup)
                    primary=true
                    categories=stone_categories()
                />
            }
                .into_any(),
        )}
    }
    .into_any()
}

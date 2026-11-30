use std::time::Duration;

use design_system::ArrivingPage;
use design_system::{
    notify_success, Combobox, ComboboxOption, ComboboxSearch, DatePicker, DetailPage, DocumentForm,
    Field, FieldError, Fieldset, FieldsetColumns, Input, Listbox, ListboxOption, PageHeader,
    PageSection, Textarea,
};
use leptos::prelude::*;

use super::forms::{matching_customers, COMBOBOX_CHOICES};
use super::line_items::{line_items_editor, StoneLine};

const FAKE_CREATE_MILLISECONDS: u64 = 900;
const SUGGESTED_CUSTOMERS: usize = 3;
const ADDRESSES: [(&str, &str); 2] = [
    ("MAIN", "Main (Miami, FL)"),
    ("YARD", "Stone Yard (Doral, FL)"),
];

fn address_options() -> Vec<ListboxOption> {
    ADDRESSES
        .iter()
        .map(|(value, label)| ListboxOption::new(*value, *label))
        .collect()
}

fn customer_picker(code: RwSignal<String>, name: RwSignal<String>) -> AnyView {
    let search = ComboboxSearch::new(|search: String| async move {
        Ok::<Vec<ComboboxOption>, String>(matching_customers(&search))
    })
    .with_suggestions("Recently Used", || async {
        Ok::<Vec<ComboboxOption>, String>(
            COMBOBOX_CHOICES
                .iter()
                .take(SUGGESTED_CUSTOMERS)
                .map(|(code, name)| ComboboxOption::new(*code, *name))
                .collect(),
        )
    });
    view! {
        <Combobox
            selected_value=code
            selected_label=name
            source=search
            placeholder="Search by Code or Name"
            empty_message="No customers match."
            clear_label="Clear Customer"
        />
    }
    .into_any()
}

pub(crate) fn new_document_page() -> AnyView {
    let customer_code = RwSignal::new(String::new());
    let customer_name = RwSignal::new(String::new());
    let due_date = RwSignal::new(String::new());
    let customer_order = RwSignal::new(String::new());
    let ship_to = RwSignal::new(String::new());
    let bill_to = RwSignal::new(String::new());
    let comments = RwSignal::new(String::new());
    let lines = RwSignal::new(Vec::<StoneLine>::new());
    let submitting = RwSignal::new(false);
    let error: RwSignal<Option<String>> = RwSignal::new(None);
    let has_customer = Signal::derive(move || customer_code.with(|code| !code.is_empty()));
    let customer_error = Signal::derive(move || {
        (!has_customer.get()).then(|| FieldError::new("Choose a customer."))
    });
    let create = Callback::new(move |()| {
        if lines.with(Vec::is_empty) {
            error.set(Some("Add at least one line.".to_owned()));
            return;
        }
        error.set(None);
        submitting.set(true);
        set_timeout(
            move || {
                submitting.set(false);
                notify_success("Sales Order 24818 created.");
            },
            Duration::from_millis(FAKE_CREATE_MILLISECONDS),
        );
    });

    view! {
        <ArrivingPage>
            <DetailPage header=|| view! { <PageHeader title="New Sales Order" /> }>
                <DocumentForm
                    submit_label="Create Sales Order"
                    on_submit=create
                    submitting=submitting
                    cancel_href="/detail-page"
                    error=error
                >
                    <PageSection title="Details">
                        <Fieldset columns=FieldsetColumns::Two>
                            <Field label="Customer" error=customer_error wide=true>
                                {customer_picker(customer_code, customer_name)}
                            </Field>
                            <Field label="Due Date">
                                <DatePicker value=due_date />
                            </Field>
                            <Field label="Customer PO">
                                <Input value=customer_order />
                            </Field>
                            <Field label="Ship To">
                                <Listbox options=address_options() selected=ship_to />
                            </Field>
                            <Field label="Bill To">
                                <Listbox options=address_options() selected=bill_to />
                            </Field>
                            <Field label="Comments" wide=true>
                                <Textarea value=comments rows=2 />
                            </Field>
                        </Fieldset>
                    </PageSection>
                    <PageSection title="Lines">
                        {line_items_editor(lines, has_customer, true)}
                    </PageSection>
                </DocumentForm>
            </DetailPage>
        </ArrivingPage>
    }
    .into_any()
}

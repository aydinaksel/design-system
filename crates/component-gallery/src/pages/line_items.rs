use std::sync::Arc;
use std::time::Duration;

use design_system::formatting::format_with_thousands;
use design_system::table::{
    Align, CalculatedField, Column, LineCell, LineFix, LineForm, LineIssue, LineItems, LineSave,
    RowAttribute,
};
use design_system::{Field, Fieldset, Input, InputKind, Listbox, ListboxOption, Textarea};
use leptos::prelude::*;

const FAKE_SAVE_MILLISECONDS: u64 = 700;
const FAKE_LOOKUP_MILLISECONDS: u64 = 900;
const LOCKED_MESSAGE: &str = "Choose a customer before adding lines.";
const THOUSANDTHS_PER_UNIT: u64 = 1000;
const PENCE_PER_POUND: u64 = 100;
const DISCONTINUED_STONE: &str = "Discontinued Blue Limestone";
const STONES: [&str; 4] = [
    "Ivory Honed Travertine 18x18",
    "Black Polished Granite 12x24",
    "Green Brushed Slate 16x16",
    DISCONTINUED_STONE,
];
const CRATE_AREAS: [(&str, &str); 4] = [
    ("Ivory Honed Travertine 18x18", "9.6"),
    ("Black Polished Granite 12x24", "9.6"),
    ("Green Brushed Slate 16x16", "7.2"),
    (DISCONTINUED_STONE, "8"),
];

fn crate_area_of(stone: &str) -> Option<&'static str> {
    CRATE_AREAS
        .iter()
        .find(|(name, _)| *name == stone)
        .map(|(_, area)| *area)
}

fn look_up_crate_area(form: &LineForm<StoneLineDraft>) {
    let draft = form.draft();
    let lookups_in_flight = RwSignal::new(0_u32);
    form.wait_for(Signal::derive(move || lookups_in_flight.get() > 0));
    let stone = Memo::new(move |_| draft.with(|line| line.stone.clone()));
    Effect::watch(
        move || stone.get(),
        move |stone, _, _| {
            let stone = stone.clone();
            lookups_in_flight.update(|count| *count = count.saturating_add(1));
            set_timeout(
                move || {
                    let still_chosen = draft
                        .try_with_untracked(|line| line.stone == stone)
                        .unwrap_or(false);
                    if let Some(area) = crate_area_of(&stone).filter(|_| still_chosen) {
                        draft.update(|line| area.clone_into(&mut line.area_per_crate));
                    }
                    let _ = lookups_in_flight.try_update(|count| *count = count.saturating_sub(1));
                },
                Duration::from_millis(FAKE_LOOKUP_MILLISECONDS),
            );
        },
        false,
    );
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StoneLine {
    letter: char,
    stone: String,
    quantity_thousandths: u64,
    area_per_crate_thousandths: u64,
    crates: u64,
    unit_price_pence: u64,
    batch: String,
    notes: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct StoneLineDraft {
    stone: String,
    quantity: String,
    area_per_crate: String,
    crates: Option<String>,
    unit_price: String,
    batch: String,
    notes: String,
}

fn thousandths(text: &str) -> Option<u64> {
    let trimmed = text.trim();
    let (whole, fraction) = trimmed.split_once('.').unwrap_or((trimmed, ""));
    if fraction.len() > 3 || !fraction.chars().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let padded = format!("{fraction:0<3}");
    whole
        .parse::<u64>()
        .ok()?
        .checked_mul(THOUSANDTHS_PER_UNIT)?
        .checked_add(padded.parse::<u64>().ok()?)
}

fn decimal_text(thousandths: u64) -> String {
    let whole = thousandths / THOUSANDTHS_PER_UNIT;
    let fraction = thousandths % THOUSANDTHS_PER_UNIT;
    if fraction == 0 {
        return whole.to_string();
    }
    format!("{whole}.{fraction:03}")
        .trim_end_matches('0')
        .to_owned()
}

fn shown_decimal(thousandths: u64) -> String {
    let plain = decimal_text(thousandths);
    match plain.split_once('.') {
        Some((whole, fraction)) => format!("{}.{fraction}", format_with_thousands(whole)),
        None => format_with_thousands(&plain),
    }
}

fn shown_count(count: u64) -> String {
    format_with_thousands(&count.to_string())
}

fn pence(text: &str) -> Option<u64> {
    thousandths(text)
        .filter(|value| value % 10 == 0)
        .map(|value| value / 10)
}

pub(crate) fn pounds(pence: u64) -> String {
    format!(
        "£{}.{:02}",
        format_with_thousands(&(pence / PENCE_PER_POUND).to_string()),
        pence % PENCE_PER_POUND
    )
}

fn positive_thousandths(text: &str) -> Option<u64> {
    thousandths(text).filter(|value| *value > 0)
}

fn quantity_fix(crates: u64, area_per_crate: u64) -> Option<LineFix<StoneLineDraft>> {
    let quantity = crates.checked_mul(area_per_crate)?;
    Some(LineFix {
        label: format!("Use {} m²", shown_decimal(quantity)),
        apply: Arc::new(move |draft: &mut StoneLineDraft| {
            draft.quantity = decimal_text(quantity);
            draft.crates = None;
        }),
    })
}

fn crate_count_fix(crates: u64) -> LineFix<StoneLineDraft> {
    LineFix {
        label: format!("Count {crates} Crates"),
        apply: Arc::new(move |draft: &mut StoneLineDraft| {
            draft.crates = Some(crates.to_string());
        }),
    }
}

fn part_crate_issue(quantity: u64, area_per_crate: u64) -> LineIssue<StoneLineDraft> {
    let fewer = quantity.checked_div(area_per_crate).unwrap_or_default();
    let more = fewer.saturating_add(1);
    let fixes = [
        (fewer > 0)
            .then(|| quantity_fix(fewer, area_per_crate))
            .flatten(),
        quantity_fix(more, area_per_crate),
        Some(crate_count_fix(more)),
    ];
    LineIssue {
        field: "crates",
        message: format!(
            "{} m² does not fill a whole number of crates at {} m² per crate. The number of crates must be whole.",
            shown_decimal(quantity),
            shown_decimal(area_per_crate),
        ),
        fixes: fixes.into_iter().flatten().collect(),
    }
}

fn issue(field: &'static str, message: &str) -> LineIssue<StoneLineDraft> {
    LineIssue {
        field,
        message: message.to_owned(),
        fixes: Vec::new(),
    }
}

fn crates_issue(draft: &StoneLineDraft) -> Option<LineIssue<StoneLineDraft>> {
    if let Some(typed) = &draft.crates {
        let whole = typed
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|crates| *crates > 0);
        return whole
            .is_none()
            .then(|| issue("crates", "Enter a whole number of crates above zero."));
    }
    let quantity = positive_thousandths(&draft.quantity)?;
    let area_per_crate = positive_thousandths(&draft.area_per_crate)?;
    (quantity.checked_rem(area_per_crate) != Some(0))
        .then(|| part_crate_issue(quantity, area_per_crate))
}

fn check(draft: &StoneLineDraft) -> Vec<LineIssue<StoneLineDraft>> {
    let stone = draft
        .stone
        .trim()
        .is_empty()
        .then(|| issue("stone", "Choose a stone."));
    let quantity = positive_thousandths(&draft.quantity).is_none().then(|| {
        issue(
            "quantity",
            "Enter a quantity above zero, to at most 3 decimal places.",
        )
    });
    let area = positive_thousandths(&draft.area_per_crate)
        .is_none()
        .then(|| issue("area_per_crate", "Enter the area each crate holds."));
    let price = (!draft.unit_price.trim().is_empty() && pence(&draft.unit_price).is_none())
        .then(|| issue("unit_price", "Enter a price in pounds and pence."));
    [stone, quantity, area, crates_issue(draft), price]
        .into_iter()
        .flatten()
        .collect()
}

fn calculated_crates(draft: &StoneLineDraft) -> Option<String> {
    let quantity = positive_thousandths(&draft.quantity)?;
    let area_per_crate = positive_thousandths(&draft.area_per_crate)?;
    let thousandths_of_crates = quantity
        .checked_mul(THOUSANDTHS_PER_UNIT)?
        .checked_div(area_per_crate)?;
    Some(decimal_text(thousandths_of_crates))
}

fn line_total_pence(quantity_thousandths: u64, unit_price_pence: u64) -> u64 {
    quantity_thousandths.saturating_mul(unit_price_pence) / THOUSANDTHS_PER_UNIT
}

fn stone_line(letter: char, draft: &StoneLineDraft) -> Option<StoneLine> {
    let quantity_thousandths = positive_thousandths(&draft.quantity)?;
    let area_per_crate_thousandths = positive_thousandths(&draft.area_per_crate)?;
    let crates = match &draft.crates {
        Some(typed) => typed.trim().parse().ok()?,
        None => quantity_thousandths.checked_div(area_per_crate_thousandths)?,
    };
    Some(StoneLine {
        letter,
        stone: draft.stone.clone(),
        quantity_thousandths,
        area_per_crate_thousandths,
        crates,
        unit_price_pence: pence(&draft.unit_price).unwrap_or_default(),
        batch: draft.batch.trim().to_owned(),
        notes: draft.notes.trim().to_owned(),
    })
}

fn draft_of(line: &StoneLine) -> StoneLineDraft {
    let calculated = line
        .quantity_thousandths
        .checked_div(line.area_per_crate_thousandths)
        .unwrap_or_default();
    let exact = line
        .quantity_thousandths
        .checked_rem(line.area_per_crate_thousandths)
        == Some(0);
    let overridden = !exact || calculated != line.crates;
    StoneLineDraft {
        stone: line.stone.clone(),
        quantity: decimal_text(line.quantity_thousandths),
        area_per_crate: decimal_text(line.area_per_crate_thousandths),
        crates: overridden.then(|| line.crates.to_string()),
        unit_price: format!(
            "{}.{:02}",
            line.unit_price_pence / PENCE_PER_POUND,
            line.unit_price_pence % PENCE_PER_POUND
        ),
        batch: line.batch.clone(),
        notes: line.notes.clone(),
    }
}

pub(crate) fn first_lines() -> Vec<StoneLine> {
    [
        ("Ivory Honed Travertine 18x18", "115.2", "9.6", "18.40"),
        ("Black Polished Granite 12x24", "48", "9.6", "22.10"),
    ]
    .into_iter()
    .zip('A'..)
    .filter_map(|((stone, quantity, area, price), letter)| {
        stone_line(
            letter,
            &StoneLineDraft {
                stone: stone.to_owned(),
                quantity: quantity.to_owned(),
                area_per_crate: area.to_owned(),
                crates: None,
                unit_price: price.to_owned(),
                ..StoneLineDraft::default()
            },
        )
    })
    .collect()
}

fn line_cells(form: &LineForm<StoneLineDraft>) -> Vec<LineCell> {
    look_up_crate_area(form);
    let draft = form.draft();
    let stone = form.bind(|line| line.stone.clone(), |line, text| line.stone = text);
    let quantity = form.bind(
        |line| line.quantity.clone(),
        |line, text| line.quantity = text,
    );
    let area = form.bind(
        |line| line.area_per_crate.clone(),
        |line, text| line.area_per_crate = text,
    );
    let crates = form.bind(
        |line| line.crates.clone().unwrap_or_default(),
        |line, text| {
            if line.crates.is_some() {
                line.crates = Some(text);
            }
        },
    );
    let price = form.bind(
        |line| line.unit_price.clone(),
        |line, text| line.unit_price = text,
    );
    let stone_options = Signal::stored(
        STONES
            .iter()
            .map(|stone| ListboxOption::new(*stone, *stone))
            .collect::<Vec<_>>(),
    );
    let crates_field = CalculatedField {
        calculated: Signal::derive(move || draft.with(calculated_crates)),
        overridden: Signal::derive(move || draft.with(|line| line.crates.is_some())),
        on_override: Callback::new(move |()| {
            draft.update(|line| line.crates = Some(calculated_crates(line).unwrap_or_default()));
        }),
        on_use_calculated: Callback::new(move |()| draft.update(|line| line.crates = None)),
    };
    let live_total = Signal::derive(move || {
        draft.with(|line| {
            positive_thousandths(&line.quantity)
                .zip(pence(&line.unit_price))
                .map(|(quantity, price)| pounds(line_total_pence(quantity, price)))
                .unwrap_or_default()
        })
    });
    vec![
        form.cell("stone", move || {
            view! { <Listbox options=stone_options selected=stone placeholder="Choose a Stone" /> }
        }),
        form.cell(
            "quantity",
            move || view! { <Input value=quantity kind=InputKind::Decimal /> },
        ),
        form.cell(
            "area_per_crate",
            move || view! { <Input value=area kind=InputKind::Decimal /> },
        ),
        form.calculated("crates", crates_field, move || {
            view! { <Input value=crates kind=InputKind::Integer /> }
        }),
        form.cell(
            "unit_price",
            move || view! { <Input value=price kind=InputKind::Decimal /> },
        ),
        form.shown("total", live_total),
    ]
}

fn line_details(form: &LineForm<StoneLineDraft>) -> AnyView {
    let batch = form.bind(|line| line.batch.clone(), |line, text| line.batch = text);
    let notes = form.bind(|line| line.notes.clone(), |line, text| line.notes = text);
    view! {
        <Fieldset legend="Dispatch">
            <Field label="Batch">
                <Input value=batch />
            </Field>
            <Field label="Notes">
                <Textarea value=notes />
            </Field>
        </Fieldset>
    }
    .into_any()
}

fn fake_save(
    lines: RwSignal<Vec<StoneLine>>,
    key: Option<String>,
    draft: StoneLineDraft,
    save: LineSave<StoneLineDraft>,
) {
    set_timeout(
        move || {
            if draft.stone == DISCONTINUED_STONE {
                save.rejected(vec![issue(
                    "stone",
                    "The server refused this line: the stone is discontinued.",
                )]);
                return;
            }
            let letter = key
                .and_then(|key| key.chars().next())
                .unwrap_or_else(|| next_letter(lines));
            let Some(line) = stone_line(letter, &draft) else {
                save.failed("The server could not read the line.");
                return;
            };
            lines.update(
                |all| match all.iter_mut().find(|existing| existing.letter == letter) {
                    Some(existing) => *existing = line,
                    None => all.push(line),
                },
            );
            save.succeeded();
        },
        Duration::from_millis(FAKE_SAVE_MILLISECONDS),
    );
}

fn next_letter(lines: RwSignal<Vec<StoneLine>>) -> char {
    lines.with_untracked(|all| {
        ('A'..='Z')
            .find(|letter| all.iter().all(|line| line.letter != *letter))
            .unwrap_or('Z')
    })
}

pub(crate) fn total_pence(lines: &[StoneLine]) -> u64 {
    lines
        .iter()
        .map(|line| line_total_pence(line.quantity_thousandths, line.unit_price_pence))
        .sum()
}

fn columns() -> Vec<Column<StoneLine>> {
    vec![
        Column::text("letter", "Line", |line: &StoneLine| line.letter.to_string())
            .minimum_width_characters(4),
        Column::text("stone", "Stone", |line: &StoneLine| line.stone.clone())
            .minimum_width_characters(28),
        Column::text("quantity", "Quantity (m²)", |line: &StoneLine| {
            shown_decimal(line.quantity_thousandths)
        })
        .align(Align::Right)
        .minimum_width_characters(12)
        .total(|lines| shown_decimal(lines.iter().map(|line| line.quantity_thousandths).sum())),
        Column::text(
            "area_per_crate",
            "Area per Crate (m²)",
            |line: &StoneLine| shown_decimal(line.area_per_crate_thousandths),
        )
        .align(Align::Right)
        .minimum_width_characters(12),
        Column::text("crates", "Crates", |line: &StoneLine| {
            shown_count(line.crates)
        })
        .align(Align::Right)
        .minimum_width_characters(10)
        .total(|lines| shown_count(lines.iter().map(|line| line.crates).sum())),
        Column::text("unit_price", "Unit Price", |line: &StoneLine| {
            pounds(line.unit_price_pence)
        })
        .align(Align::Right)
        .minimum_width_characters(10),
        Column::text("total", "Total", |line: &StoneLine| {
            pounds(line_total_pence(
                line.quantity_thousandths,
                line.unit_price_pence,
            ))
        })
        .align(Align::Right)
        .minimum_width_characters(12)
        .total(|lines| pounds(total_pence(lines))),
    ]
}

pub(crate) fn line_items() -> AnyView {
    line_items_editor(RwSignal::new(first_lines()), Signal::stored(true), false)
}

pub(crate) fn line_items_editor(
    lines: RwSignal<Vec<StoneLine>>,
    editable: Signal<bool>,
    opens_next_line: bool,
) -> AnyView {
    let rows = Signal::derive(move || Some(Ok(lines.get())));
    let row_key: RowAttribute<StoneLine> = Arc::new(|line: &StoneLine| line.letter.to_string());
    let on_save = Callback::new(
        move |(key, draft, save): (Option<String>, StoneLineDraft, LineSave<StoneLineDraft>)| {
            fake_save(lines, key, draft, save);
        },
    );
    let on_delete = Callback::new(move |key: String| {
        lines.update(|all| all.retain(|line| line.letter.to_string() != key));
    });
    view! {
        <LineItems
            rows=rows
            columns=columns()
            row_key=row_key
            draft_of=Arc::new(draft_of)
            new_draft=Arc::new(StoneLineDraft::default)
            form=Arc::new(line_cells)
            check=Arc::new(check)
            details=Arc::new(line_details)
            on_save=on_save
            on_delete=on_delete
            editable=editable
            opens_next_line=opens_next_line
            locked_message=LOCKED_MESSAGE
            sticky_first_column=true
        />
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(quantity: &str, area: &str) -> StoneLineDraft {
        StoneLineDraft {
            stone: STONES[0].to_owned(),
            quantity: quantity.to_owned(),
            area_per_crate: area.to_owned(),
            crates: None,
            unit_price: String::new(),
            ..StoneLineDraft::default()
        }
    }

    #[test]
    fn shows_quantities_with_thousands_separators() {
        assert_eq!(shown_decimal(1_152_500), "1,152.5");
        assert_eq!(shown_decimal(9_600), "9.6");
        assert_eq!(shown_count(1_200), "1,200");
    }

    #[test]
    fn shows_pounds_with_thousands_separators() {
        assert_eq!(pounds(318_048), "£3,180.48");
        assert_eq!(pounds(5), "£0.05");
    }

    #[test]
    fn reads_decimals_as_exact_thousandths() {
        assert_eq!(thousandths("115.2"), Some(115_200));
        assert_eq!(thousandths("9.6"), Some(9_600));
        assert_eq!(thousandths("1.2345"), None);
        assert_eq!(decimal_text(124_800), "124.8");
    }

    #[test]
    fn blocks_part_crates_and_offers_whole_ones() {
        let issues = check(&draft("120", "9.6"));
        let labels: Vec<String> = issues
            .iter()
            .flat_map(|issue| issue.fixes.iter().map(|fix| fix.label.clone()))
            .collect();
        assert_eq!(labels, ["Use 115.2 m²", "Use 124.8 m²", "Count 13 Crates"]);
        assert!(check(&draft("115.2", "9.6")).is_empty());
    }
}

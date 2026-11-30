use std::sync::Arc;

use leptos::prelude::*;

use super::cell_value::{Align, CellValue};
use crate::badge::badge;
use crate::currency::Currency;
use crate::field_values::missing_value;
use crate::tone::Tone;

const TEXT_WIDTH_CHARACTERS: u16 = 16;
const INTEGER_WIDTH_CHARACTERS: u16 = 8;
const QUANTITY_WIDTH_CHARACTERS: u16 = 10;
const QUANTITY_IN_UNIT_WIDTH_CHARACTERS: u16 = 13;
const MONEY_WIDTH_CHARACTERS: u16 = 12;
const CUSTOM_WIDTH_CHARACTERS: u16 = 12;
const ACTIONS_WIDTH_CHARACTERS: u16 = 4;
const DEFAULT_ACTION_BUTTONS: u16 = 1;
const BADGE_WIDTH_CHARACTERS: u16 = 12;
const DESCRIPTION_WIDTH_CHARACTERS: u16 = 60;
const NAME_WIDTH_CHARACTERS: u16 = 40;
const EDITING_FITS_DISPLAY_WIDTH: u16 = 0;
const ACTIONS_KEY: &str = "actions";
use crate::link::LINK_CLASS;
const HEADER_ICONS_WIDTH_CHARACTERS: u16 = 5;
const UPPERCASE_LETTER_WIDTH_FIFTHS: u16 = 6;
const FIFTHS_PER_CHARACTER: u16 = 5;

pub type ColumnTotal<Row> = Arc<dyn Fn(&[Row]) -> String + Send + Sync>;
pub type PlainText<Row> = Arc<dyn Fn(&Row) -> Option<String> + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DefaultVisibility {
    #[default]
    Shown,
    Hidden,
}

impl DefaultVisibility {
    #[must_use]
    pub fn is_shown(self) -> bool {
        self == DefaultVisibility::Shown
    }
}

pub struct Column<Row: Send + Sync + 'static> {
    pub key: &'static str,
    pub header: &'static str,
    pub align: Align,
    pub minimum_width_characters: u16,
    pub editing_width_characters: u16,
    pub action_buttons: u16,
    pub sortable: bool,
    pub searchable: bool,
    pub filterable: bool,
    pub default_visibility: DefaultVisibility,
    pub value: Arc<dyn Fn(&Row) -> CellValue + Send + Sync>,
    pub render: Arc<dyn Fn(&Row) -> AnyView + Send + Sync>,
    pub plain_text: Option<PlainText<Row>>,
    pub total: Option<ColumnTotal<Row>>,
}

impl<Row: Send + Sync + 'static> Clone for Column<Row> {
    fn clone(&self) -> Self {
        Self {
            key: self.key,
            header: self.header,
            align: self.align,
            minimum_width_characters: self.minimum_width_characters,
            editing_width_characters: self.editing_width_characters,
            action_buttons: self.action_buttons,
            sortable: self.sortable,
            searchable: self.searchable,
            filterable: self.filterable,
            default_visibility: self.default_visibility,
            value: Arc::clone(&self.value),
            render: Arc::clone(&self.render),
            plain_text: self.plain_text.clone(),
            total: self.total.clone(),
        }
    }
}

impl<Row: Send + Sync + 'static> Column<Row> {
    pub fn text<Text>(
        key: &'static str,
        header: &'static str,
        accessor: impl Fn(&Row) -> Text + Send + Sync + Clone + 'static,
    ) -> Self
    where
        Text: Into<Option<String>>,
    {
        let present = move |row: &Row| {
            let text: Option<String> = accessor(row).into();
            text.filter(|text| !text.trim().is_empty())
        };
        let value_accessor = present.clone();
        Self {
            key,
            header,
            align: Align::Left,
            minimum_width_characters: TEXT_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: None,
            value: Arc::new(move |row| CellValue::optional_text(value_accessor(row).as_ref())),
            render: Arc::new(move |row| match present(row) {
                Some(text) => text.into_any(),
                None => missing_value(),
            }),
        }
    }

    pub fn badge<Label>(
        key: &'static str,
        header: &'static str,
        accessor: impl Fn(&Row) -> (Label, Tone) + Send + Sync + Clone + 'static,
    ) -> Self
    where
        Label: Into<String>,
    {
        let value_accessor = accessor.clone();
        Self {
            key,
            header,
            align: Align::Left,
            minimum_width_characters: BADGE_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: None,
            value: Arc::new(move |row| CellValue::Text(value_accessor(row).0.into())),
            render: Arc::new(move |row| {
                let (label, tone) = accessor(row);
                badge(label, tone)
            }),
        }
    }

    pub fn integer<Number>(
        key: &'static str,
        header: &'static str,
        accessor: impl Fn(&Row) -> Number + Send + Sync + Clone + 'static,
    ) -> Self
    where
        Number: Into<Option<i64>>,
    {
        let number = move |row: &Row| -> Option<i64> { accessor(row).into() };
        let value_accessor = number.clone();
        let text_accessor = number.clone();
        Self {
            key,
            header,
            align: Align::Right,
            minimum_width_characters: INTEGER_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: Some(Arc::new(move |row| {
                text_accessor(row).map(|integer| crate::formatting::format_integer(Some(integer)))
            })),
            value: Arc::new(move |row| {
                value_accessor(row).map_or(CellValue::Empty, CellValue::Int)
            }),
            render: Arc::new(move |row| crate::formatting::format_integer(number(row)).into_any()),
        }
    }

    pub fn quantity(
        key: &'static str,
        header: &'static str,
        accessor: impl Fn(&Row) -> Option<f64> + Send + Sync + Clone + 'static,
    ) -> Self {
        let value_accessor = accessor.clone();
        Self {
            key,
            header,
            align: Align::Right,
            minimum_width_characters: QUANTITY_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: None,
            value: Arc::new(move |row| match value_accessor(row) {
                Some(quantity) => CellValue::Number(quantity),
                None => CellValue::Empty,
            }),
            render: Arc::new(move |row| {
                accessor(row)
                    .map(crate::formatting::format_quantity)
                    .unwrap_or_default()
                    .into_any()
            }),
        }
    }

    pub fn quantity_in_unit(
        key: &'static str,
        header: &'static str,
        accessor: impl Fn(&Row) -> Option<f64> + Send + Sync + Clone + 'static,
        unit: Signal<String>,
    ) -> Self {
        let render_accessor = accessor.clone();
        Self {
            render: Arc::new(move |row| {
                render_accessor(row).map_or_else(
                    || ().into_any(),
                    |quantity| {
                        view! {
                            {crate::formatting::format_quantity(quantity)}
                            <span class="ml-1 text-gray-500">{move || unit.get()}</span>
                        }
                        .into_any()
                    },
                )
            }),
            minimum_width_characters: QUANTITY_IN_UNIT_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            ..Self::quantity(key, header, accessor)
        }
    }

    pub fn money(
        key: &'static str,
        header: &'static str,
        accessor: impl Fn(&Row) -> Option<f64> + Send + Sync + Clone + 'static,
        currency: impl Fn(&Row) -> Currency + Send + Sync + 'static,
    ) -> Self {
        let value_accessor = accessor.clone();
        let formatted =
            move |row: &Row| crate::formatting::format_money(accessor(row), currency(row));
        Self::money_column(
            key,
            header,
            Arc::new(move |row| match value_accessor(row) {
                Some(amount) => CellValue::Number(amount),
                None => CellValue::Empty,
            }),
            Arc::new(formatted),
        )
    }

    fn money_column(
        key: &'static str,
        header: &'static str,
        value: Arc<dyn Fn(&Row) -> CellValue + Send + Sync>,
        formatted: Arc<dyn Fn(&Row) -> String + Send + Sync>,
    ) -> Self {
        let rendered = Arc::clone(&formatted);
        Self {
            key,
            header,
            align: Align::Right,
            minimum_width_characters: MONEY_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: Some(Arc::new(move |row| {
                Some(formatted(row)).filter(|text| !text.is_empty())
            })),
            value,
            render: Arc::new(move |row| rendered(row).into_any()),
        }
    }

    pub fn money_decimal(
        key: &'static str,
        header: &'static str,
        accessor: impl Fn(&Row) -> Option<rust_decimal::Decimal> + Send + Sync + Clone + 'static,
        currency: impl Fn(&Row) -> Currency + Send + Sync + 'static,
    ) -> Self {
        let value_accessor = accessor.clone();
        let formatted =
            move |row: &Row| crate::formatting::format_money_decimal(accessor(row), currency(row));
        Self::money_column(
            key,
            header,
            Arc::new(move |row| {
                use rust_decimal::prelude::ToPrimitive;
                match value_accessor(row).and_then(|amount| amount.to_f64()) {
                    Some(amount) => CellValue::Number(amount),
                    None => CellValue::Empty,
                }
            }),
            Arc::new(formatted),
        )
    }

    pub fn link<Text, Href>(
        key: &'static str,
        header: &'static str,
        text: impl Fn(&Row) -> Text + Send + Sync + Clone + 'static,
        href: impl Fn(&Row) -> Href + Send + Sync + Clone + 'static,
    ) -> Self
    where
        Text: Into<Option<String>>,
        Href: Into<Option<String>>,
    {
        let present = move |row: &Row| {
            let text: Option<String> = text(row).into();
            text.filter(|text| !text.trim().is_empty())
        };
        let value_accessor = present.clone();
        Self {
            key,
            header,
            align: Align::Left,
            minimum_width_characters: TEXT_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: None,
            value: Arc::new(move |row| CellValue::optional_text(value_accessor(row).as_ref())),
            render: Arc::new(move |row| {
                let Some(label) = present(row) else {
                    return missing_value();
                };
                let target: Option<String> = href(row).into();
                match target {
                    Some(target) => view! {
                        <a href=target class=LINK_CLASS>
                            {label}
                        </a>
                    }
                    .into_any(),
                    None => label.into_any(),
                }
            }),
        }
    }

    pub(crate) fn is_actions(&self) -> bool {
        self.key == ACTIONS_KEY
    }

    pub fn actions(render: impl Fn(&Row) -> AnyView + Send + Sync + 'static) -> Self {
        Self {
            key: ACTIONS_KEY,
            header: "",
            align: Align::Right,
            minimum_width_characters: ACTIONS_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: DEFAULT_ACTION_BUTTONS,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: None,
            value: Arc::new(|_| CellValue::Empty),
            render: Arc::new(render),
        }
    }

    pub fn view(
        key: &'static str,
        header: &'static str,
        value: impl Fn(&Row) -> CellValue + Send + Sync + 'static,
        render: impl Fn(&Row) -> AnyView + Send + Sync + 'static,
    ) -> Self {
        Self {
            key,
            header,
            align: Align::Left,
            minimum_width_characters: CUSTOM_WIDTH_CHARACTERS,
            editing_width_characters: EDITING_FITS_DISPLAY_WIDTH,
            action_buttons: 0,
            sortable: false,
            searchable: false,
            filterable: false,
            total: None,
            default_visibility: DefaultVisibility::Shown,
            plain_text: None,
            value: Arc::new(value),
            render: Arc::new(render),
        }
    }

    #[must_use]
    pub fn with_value(mut self, value: impl Fn(&Row) -> CellValue + Send + Sync + 'static) -> Self {
        self.value = Arc::new(value);
        self
    }

    #[must_use]
    pub fn total(mut self, total: impl Fn(&[Row]) -> String + Send + Sync + 'static) -> Self {
        self.total = Some(Arc::new(total));
        self
    }

    #[must_use]
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    #[must_use]
    pub fn with_plain_text(
        mut self,
        plain_text: impl Fn(&Row) -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        self.plain_text = Some(Arc::new(plain_text));
        self
    }

    #[must_use]
    pub fn plain_text_of(&self, row: &Row) -> Option<String> {
        match &self.plain_text {
            Some(plain_text) => plain_text(row),
            None => (self.value)(row).display_text(),
        }
    }

    #[must_use]
    pub fn action_buttons(mut self, count: u16) -> Self {
        self.action_buttons = count;
        self
    }

    #[must_use]
    pub fn minimum_width_characters(mut self, minimum_width_characters: u16) -> Self {
        self.minimum_width_characters = minimum_width_characters;
        self
    }

    #[must_use]
    pub fn description_width(self) -> Self {
        self.minimum_width_characters(DESCRIPTION_WIDTH_CHARACTERS)
    }

    #[must_use]
    pub fn name_width(self) -> Self {
        self.minimum_width_characters(NAME_WIDTH_CHARACTERS)
    }

    #[must_use]
    pub fn editing_width_characters(mut self, editing_width_characters: u16) -> Self {
        self.editing_width_characters = editing_width_characters;
        self
    }

    #[must_use]
    pub(super) fn wide_enough_to_edit(mut self) -> Self {
        self.minimum_width_characters = self
            .minimum_width_characters
            .max(self.editing_width_characters);
        self
    }

    #[must_use]
    pub fn hidden_by_default(mut self) -> Self {
        self.default_visibility = DefaultVisibility::Hidden;
        self
    }

    #[must_use]
    pub fn rendered_width_characters(&self) -> u16 {
        let header_letters = u16::try_from(self.header.chars().count()).unwrap_or(u16::MAX);
        let header_width = header_letters
            .saturating_mul(UPPERCASE_LETTER_WIDTH_FIFTHS)
            .div_ceil(FIFTHS_PER_CHARACTER)
            .saturating_add(self.header_icons_width_characters());
        self.minimum_width_characters.max(header_width)
    }

    fn header_icons_width_characters(&self) -> u16 {
        if self.sortable || self.filterable {
            HEADER_ICONS_WIDTH_CHARACTERS
        } else {
            0
        }
    }

    #[must_use]
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    #[must_use]
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    #[must_use]
    pub fn filterable(mut self) -> Self {
        self.filterable = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Line {
        code: String,
    }

    fn code_column() -> Column<Line> {
        Column::text("code", "Code", |line: &Line| Some(line.code.clone()))
            .minimum_width_characters(7)
    }

    #[test]
    fn an_edited_column_widens_to_fit_its_control() {
        let column = code_column()
            .editing_width_characters(12)
            .wide_enough_to_edit();

        assert_eq!(column.minimum_width_characters, 12);
    }

    #[test]
    fn a_column_wider_than_its_control_keeps_its_width() {
        let column = code_column()
            .editing_width_characters(4)
            .wide_enough_to_edit();

        assert_eq!(column.minimum_width_characters, 7);
    }

    #[test]
    fn a_column_without_an_editing_width_keeps_its_width() {
        let column = code_column().wide_enough_to_edit();

        assert_eq!(column.minimum_width_characters, 7);
    }
}

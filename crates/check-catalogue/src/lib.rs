#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenWidth {
    Phone,
    Desktop,
    Wide,
}

impl ScreenWidth {
    #[must_use]
    pub const fn width_pixels(self) -> u32 {
        match self {
            Self::Phone => 390,
            Self::Desktop => 1280,
            Self::Wide => 1920,
        }
    }

    #[must_use]
    pub const fn height_pixels(self) -> u32 {
        match self {
            Self::Phone => 844,
            Self::Desktop => 900,
            Self::Wide => 1080,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Phone => "Phone",
            Self::Desktop => "Desktop",
            Self::Wide => "Wide Screen",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CheckDescription {
    pub key: CheckKey,
    pub name: &'static str,
    pub path: &'static str,
    pub width: ScreenWidth,
    pub how: &'static str,
}

#[must_use]
pub fn page_slug(path: &str) -> &str {
    let without_query = path.split('?').next().unwrap_or(path);
    without_query
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default()
}

macro_rules! catalogue {
    ($($key:ident { $name:literal, $path:literal, $width:ident, $how:literal },)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum CheckKey {
            $($key,)*
        }

        pub const CHECKS: &[CheckDescription] = &[
            $(CheckDescription {
                key: CheckKey::$key,
                name: $name,
                path: $path,
                width: ScreenWidth::$width,
                how: $how,
            },)*
        ];
    };
}

catalogue! {
    MenuOpensBelowItsTrigger {
        "A menu opens below its trigger",
        "/menus", Desktop,
        "Opens the first menu and measures it: its top sits 4px under the button and its right edge lines up with the button's."
    },
    MenuFlipsAboveNearTheBottom {
        "A menu flips above near the bottom",
        "/menus", Desktop,
        "Pushes the menu button 650px down the page, opens it, and expects the menu above the button instead of running off the window."
    },
    OutsideClickClosesAMenuWithoutNavigating {
        "An outside click closes a menu without navigating",
        "/menus", Desktop,
        "Opens a menu, then clicks a sidebar link. The click only closes the menu: the address stays the same and focus returns to the menu button."
    },
    KeyboardOpensAndEscapeClosesAMenu {
        "The keyboard opens a menu and Escape closes it",
        "/menus", Desktop,
        "Focuses the menu button and presses Down, which must focus the first item. Escape must close the menu and put focus back on the button."
    },
    DisabledMenuItemsAreReachableWithTheirReason {
        "Disabled menu items are reachable with their reason",
        "/menus", Desktop,
        "Walks the menu with the arrow keys to a disabled item, which must still take focus and announce why it is disabled. Enter on it must leave the menu open."
    },
    PopoverOpensBelowAndEscapeReturnsFocus {
        "A popover opens below and Escape returns focus",
        "/popovers", Desktop,
        "Opens the popover and measures it 6px under its button, left edges aligned. Escape must return focus to the button."
    },
    ListboxMatchesItsTriggerAndChoosingClosesIt {
        "A listbox matches its trigger and choosing closes it",
        "/form-controls", Desktop,
        "Opens a select and compares widths: the list must be as wide as its button. Choosing the second option must show it on the button and close the list."
    },
    DialogIsModalAndEscapeReturnsFocus {
        "A dialog is modal and Escape returns focus",
        "/dialogs", Desktop,
        "Opens a dialog and checks it is modal, holds focus and stops the page behind from scrolling. Escape must close it and return focus to Rename Item."
    },
    PhoneDrawerIsBuiltOnlyWhileOpen {
        "The phone drawer is built only while open",
        "/sidebar/dashboard", Phone,
        "Counts the navigation drawer's links: none before it opens, some while open, none again after Escape, with focus back on Open Navigation."
    },
    FieldErrorWaitsUntilTheFieldIsLeft {
        "A field's error waits until the field is left",
        "/field-sections", Desktop,
        "Types letters into the Thickness field. The field must not turn invalid while typing, must turn invalid on Tab, and must clear once a number is typed."
    },
    FieldValuesStayOnOneLine {
        "A single-line field value never wraps",
        "/field-sections", Desktop,
        "Measures every single-line field value: none may be taller than one line. Long values are cut off with an ellipsis and show in full in a tooltip instead."
    },
    TableHeightFollowsItsRows {
        "A table that sizes to its rows changes height smoothly",
        "/quick-filters", Desktop,
        "Searches for something no stone matches and reads the table's own animations: its height must slide to the empty state instead of jumping."
    },
    ScrollShadowsFollowTheScroll {
        "Scroll shadows show only where there is more to scroll",
        "/client-side-table", Phone,
        "Scrolls the table to its start, middle and end and reads both edge shadows: right only at the start, both in the middle, left only at the end."
    },
    PageTitlesLineUp {
        "Page titles sit in the same place on every page",
        "/tables", Desktop,
        "Measures the title on Tables, which has an actions menu, then follows the sidebar to three pages without one. Every title must start at the same height."
    },
    ListTableKeepsItsPlaceWhileLoading {
        "A list page's table keeps its place and size while it first loads",
        "/menus", Desktop,
        "Follows the Tables link and measures the table's frame as soon as it shows, while its rows are still shimmer, then again once they arrive. Its position and size must not change, filter rail included."
    },
    ClientTableKeepsItsPlaceWhileLoading {
        "A client table keeps its place and size while it first loads",
        "/menus", Desktop,
        "Follows the Client-Side Table link and measures the table's frame as soon as it shows, then again once its rows arrive. A table that fills the window must fill it from the start."
    },
    EditingASectionKeepsItsSize {
        "Editing a field section keeps its size",
        "/field-sections", Desktop,
        "Measures the Identity section, clicks its Edit button, and expects the same size and position with Save and Cancel where Edit was."
    },
    SaveSlidesOutFromBehindCancel {
        "Save slides out from behind Cancel when a section opens",
        "/field-sections", Desktop,
        "Clicks Edit Identity and reads the animations the browser starts: Save must start to the right, behind Cancel, and slide left as it fades in, and Cancel must fade in where Edit was."
    },
    SavedValuesTintAndRise {
        "Saved values tint and rise like any changed value",
        "/field-sections", Desktop,
        "Edits Item Name in the Identity section and saves. Once the save lands, the new value must tint and rise, with no background flash on its row."
    },
    EnterSavesASection {
        "Enter in a text field saves its section",
        "/field-sections", Desktop,
        "Edits Item Name in the Identity section and presses Enter. The section must save and close, showing the new name and its Edit button again."
    },
    ViewTabsAreLinksToTheirViews {
        "View tabs are links to their views",
        "/tables", Desktop,
        "Reads the view tabs: each must be a real link, exactly one marked current. Clicking the second must change the address to its view."
    },
    TextareaGrowsUpToItsMaximum {
        "A textarea grows up to its maximum",
        "/form-sections", Desktop,
        "Types 40 lines into a textarea and measures it: it must grow, and stop at 320px."
    },
    DisclosureOpensAndCloses {
        "A disclosure opens and closes",
        "/disclosures", Desktop,
        "Reads which disclosures start open (first yes, second no), clicks the second summary, and expects both open."
    },
    DialogClosesOnItsBackdropAndLeavesNothingBehind {
        "A dialog closes on its backdrop and leaves nothing behind",
        "/dialogs", Desktop,
        "Opens a dialog and clicks the backdrop's corner. The dialog must close with an exit animation, leave no dialog elements behind and return focus."
    },
    ControlsWaitForHydration {
        "Controls wait for hydration",
        "/buttons", Desktop,
        "Fetches the page's raw HTML, which must mark it as still hydrating so buttons ignore clicks. Once loaded, the mark must be gone and buttons clickable."
    },
    TableSearchHighlightsItsMatches {
        "Table search highlights its matches",
        "/client-side-table", Desktop,
        "Searches for \"gr\" and reads the page's highlights: every highlight must cover exactly the term. Clearing the search must remove them all."
    },
    CollapsedNavigationStaysFindable {
        "A collapsed navigation section stays findable",
        "/sidebar/dashboard", Desktop,
        "Collapses the People section, whose items must be hidden in a way the browser's find can still reach. A find match must open the section again."
    },
    SortingAClientTableReordersItsRows {
        "Sorting a client table reorders its rows",
        "/client-side-table", Desktop,
        "Sorts by code descending from the header menu, waits for the rows to come back in that order, then for the reorder animation to tidy up."
    },
    ClosingDisclosureMovesWhatFollowsInOneMotion {
        "A closing disclosure moves what follows in one motion",
        "/disclosures", Desktop,
        "Closes the first disclosure and tracks the next one's position every frame for 0.7s. It must move up smoothly, never settling and then jumping."
    },
    SortMenuOpensJustBelowTheHeaderRow {
        "The sort menu opens just below the header row",
        "/client-side-table", Desktop,
        "Opens a column's sort menu and measures its top 6px under the table's header row."
    },
    SortMenuKeepsItsOwnLook {
        "A sort menu does not take its header's look",
        "/client-side-table", Desktop,
        "Opens a column's sort menu. Its items must be in normal weight, not the header's bold, and must not carry the header's tooltip."
    },
    ChoosingAFilterLeavesTheSearchInPlace {
        "Choosing a filter leaves the search in place",
        "/client-side-table", Desktop,
        "Notes where the search field sits, picks a Material filter, and expects the search field in exactly the same place and size."
    },
    AnotherFilterNeverShowsTheLastOnesValues {
        "Another filter never shows the last one's values",
        "/quick-filters", Desktop,
        "Opens the Material filter until its values load, closes it, then opens Finish and watches every frame. Every value Finish offers while it loads must be one of its own."
    },
    ArrivingFilterValuesTakeTheFocus {
        "Arriving filter values take the focus",
        "/quick-filters", Desktop,
        "Opens the Finish filter and waits for its values. The focus must move from the menu's panel onto the values, so the arrow keys move through them."
    },
    FilterMenuSlidesToItsValues {
        "A filter menu slides from its loading rows to its values",
        "/quick-filters", Desktop,
        "Opens the Material filter, which offers five values, while they load and reads the menu's own animations: its height must slide from the four loading rows to the five values instead of jumping."
    },
    EditingRowControlsShareOneHeight {
        "Every control in an editing row is as tall as its text field",
        "/editable-table", Desktop,
        "Opens a row for editing and measures every control in its cells, the list, search, date and number fields alike, with the buttons beside them. Each must be as tall as the row's text field."
    },
    EditingALineKeepsItsHeight {
        "Editing a line keeps its height",
        "/line-items", Desktop,
        "Measures the first line's height, clicks Edit, and expects the editing row to be the same height."
    },
    LineActionsStayInViewOnANarrowScreen {
        "Line actions stay in view on a narrow screen",
        "/line-items", Phone,
        "On a phone the line table scrolls sideways. The Edit button must still end inside the table's visible edge."
    },
    RowActionsFitTheirCell {
        "Row actions fit their cell without declaring how many there are",
        "/client-side-table", Desktop,
        "The table's actions column never says it holds three buttons. The first button must still start inside its cell instead of being cut off."
    },
    SaveAndCancelSplitFromTheLonePencil {
        "Save and Cancel split from a lone pencil",
        "/editable-table", Desktop,
        "Clicks Edit and reads the slide-in animations the browser starts: Save from the right, Cancel from the left, by the same distance, so both come out of the pencil."
    },
    FrozenEdgeShowsWhenTheTableScrolls {
        "A frozen column keeps its edge when scrolled to the end",
        "/client-side-table", Phone,
        "Scrolls the table to its far right and reads the frozen actions column's dividing line, which must be visible."
    },
    FrozenEdgeHidesWhenTheTableFits {
        "A table that fits draws no frozen edge",
        "/client-side-table", Wide,
        "On a wide screen the table does not scroll sideways, so the frozen column's dividing line must stay hidden."
    },
    LineIssuesClearTheScrollShadows {
        "A line's issues sit beside the frozen column, clear of the shadows",
        "/line-items", Phone,
        "Saves an uneven quantity so the line shows its issues, then measures them: their text must clear both scroll shadows and start at the frozen column's edge."
    },
    MoreEditsTheWholeLineInADialog {
        "More edits the whole line in a dialog",
        "/line-items", Desktop,
        "Opens a line's More dialog and expects all its fields. Saves a batch number, reopens the dialog, and expects the number kept."
    },
    MoreMovesAnEditFromTheRowToTheDialog {
        "More moves an edit from the row to the dialog",
        "/line-items", Desktop,
        "Changes a quantity in the row, then presses More. The dialog must open with the changed quantity and the row must close its editor."
    },
    FillingTableEndsAtTheWindowBottom {
        "A filling table ends at the window's bottom",
        "/client-side-table", Desktop,
        "The page itself must not scroll, and the table's pager must end within 48px of the window's bottom."
    },
    FillingListTableSpansThePage {
        "A filling list page's table spans the page",
        "/tables", Desktop,
        "Compares widths: the table's page body must be as wide as the page header above it."
    },
    BusyButtonWidensSmoothly {
        "A busy button widens smoothly",
        "/buttons", Desktop,
        "Clicks Save and measures its width every frame for 0.4s. It must widen for its spinner and pass through widths in between rather than jumping."
    },
    ExpandIndicatorsFollowTheirState {
        "Expand indicators follow their state",
        "/disclosures", Desktop,
        "Reads the chevrons once their animations finish: the open disclosure's must be turned 180 degrees, the closed one's not at all."
    },
    ButtonsStyleTheirIcons {
        "Buttons style their icons",
        "/buttons", Desktop,
        "Measures one icon in a labelled button and one in an icon-only button: both 16px, the labelled one softened to 70% opacity."
    },
    EditedRowLinesUpUnderItsHeaders {
        "An edited row lines up under its headers when rows can be picked",
        "/editable-table", Desktop,
        "Opens a row for editing and compares each cell's left edge with its header's. They must match exactly, checkbox column included."
    },
    PickingPausesWhileARowIsOpen {
        "Picking pauses while a row is open",
        "/editable-table", Desktop,
        "Opens a row for editing. Every checkbox must be disabled and clicking another row must pick nothing. After Escape the checkboxes must work again."
    },
    EditingCommentsKeepsTheirBoxSize {
        "Editing the comments keeps their box the same size",
        "/detail-page", Desktop,
        "Measures the Comments row, clicks Edit Comments, and expects the row to keep its height with the text box open."
    },
    ArrivingPageShowsItsTitleAtOnce {
        "Arriving at a page shows its title at once",
        "/menus", Desktop,
        "Follows the Quick Filters link and samples every frame: the title must be fully shown while the table still has no rows, with at most one spinner and never a cover over the rows."
    },
    QuickTablePageSwapsWithoutASpinner {
        "A quick page of rows swaps with no spinner, dimmed once",
        "/editable-table", Desktop,
        "Clicks Next Page and samples every frame: no spinner for a load this fast, the rows dimmed once to 40%, then back at full strength."
    },
    SlowTableRefreshSpinsOverDimmedRows {
        "A slow refresh shows one spinner over rows dimmed once",
        "/quick-filters", Desktop,
        "Turns on Load Slowly and samples every frame: exactly one spinner, no cover, and the rows held at 40% the whole time it spins."
    },
    SpinnerSitsInTheMiddleOfItsArea {
        "The spinner sits in the middle of the area that waits",
        "/page-loading?order=1002", Desktop,
        "Makes loads take 2s, opens another order, and measures the spinner's centre against the centre of the waiting area."
    },
    RemovalAsksFirstAndCancellingKeepsEditing {
        "A removal asks first, and cancelling keeps the row open",
        "/editable-table", Desktop,
        "Sets a row's stock to 0 and saves, which must ask first. Escape must keep the row open without an error. Asking again and confirming must save."
    },
    OnlyChangedValuesLightUp {
        "Only the values that changed light up",
        "/page-loading?order=1002", Desktop,
        "Clicks Change a Quantity and counts what lights up: the line's quantity and total and the order total, nothing else."
    },
    OpeningAnotherOrderDimsTheOldOne {
        "Opening another order dims the old one at once",
        "/page-loading?order=1001", Desktop,
        "Makes loads take 2s and opens another order. The old order must dim at once and stop taking clicks, the spinner must show, then the new order must replace it."
    },
    AMissingOrderShowsItsError {
        "A missing order shows its error, not a spinner",
        "/page-loading?order=9999", Desktop,
        "Opens an order that does not exist and waits for the error, which must show with no spinner left over it."
    },
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{CHECKS, page_slug};

    #[test]
    fn every_check_has_its_own_name() {
        let names: HashSet<&str> = CHECKS.iter().map(|check| check.name).collect();
        assert_eq!(names.len(), CHECKS.len());
    }

    #[test]
    fn a_page_slug_drops_the_query_and_any_subpage() {
        assert_eq!(page_slug("/page-loading?order=1002"), "page-loading");
        assert_eq!(page_slug("/sidebar/dashboard"), "sidebar");
        assert_eq!(page_slug("/menus"), "menus");
    }
}

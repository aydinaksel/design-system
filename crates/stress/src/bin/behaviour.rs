use std::future::Future;
use std::pin::Pin;
use std::process::ExitCode;
use std::sync::Arc;

use check_catalogue::{CHECKS, CheckKey, ScreenWidth};
use chromiumoxide::Browser;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use stress::browser_input::{click, click_at, press_named, replace_text};
use stress::browser_pool::{BrowserWindow, Job, LaunchOptions, run_jobs};
use stress::page_session::{PageSession, Viewport};

const PARALLEL_BROWSERS: usize = 4;
const CHROMIUM_VARIABLE: &str = "STRESS_CHROMIUM";
const POSITION_TOLERANCE_PIXELS: f64 = 2.0;
const MENU_GAP_PIXELS: f64 = 4.0;
const POPOVER_GAP_PIXELS: f64 = 6.0;
const TEXTAREA_MAXIMUM_HEIGHT_PIXELS: f64 = 320.0;
const MENU_TRIGGER: &str = "[data-check-trigger]";
const OUTCOME_POLL_MILLISECONDS: u64 = 50;
const OUTCOME_TIMEOUT_MILLISECONDS: u64 = 5_000;
const CHECK_TIMEOUT_SECONDS: u64 = 60;
const MENU_PANEL: &str = "[data-check-panel]";
const BACKDROP_CORNER_PIXELS: f64 = 10.0;
const UNEVEN_QUANTITY: &str = "200";
const SAVE_SETTLE_MILLISECONDS: u64 = 800;
const STOCK_EDITOR_INPUT: &str = "tr[data-line-editor] input[inputmode=decimal]";
const MARK_A_STOCKED_ROW_SCRIPT: &str = "(() => { const row = [...document.querySelectorAll('table tbody tr')].find((candidate) => { const cells = candidate.querySelectorAll('td'); return cells.length > 6 && cells[5].textContent.trim() !== '0'; }); if (!row) { return false; } row.setAttribute('data-check-row', ''); return true; })()";
const BUTTON_ICON_PIXELS: f64 = 16.0;
const LABELLED_ICON_OPACITY: &str = "0.7";
const SAVE_WIDTHS_SCRIPT: &str = "(async () => { const save = [...document.querySelectorAll('main button')].find(button => button.textContent.trim() === 'Save'); const widths = [save.getBoundingClientRect().width]; save.click(); const started = performance.now(); while (performance.now() - started < 400) { await new Promise(resolve => requestAnimationFrame(resolve)); widths.push(save.getBoundingClientRect().width); } return widths; })()";
const ISSUES_PLACEMENT_SCRIPT: &str = "(async () => { const scroller = document.querySelector('main [data-sticky-actions]'); scroller.scrollTo({left: scroller.scrollWidth, behavior: 'instant'}); await new Promise(resolve => setTimeout(resolve, 50)); const issues = scroller.querySelector('tbody [role=alert]').getBoundingClientRect(); const frozen = scroller.querySelector('tbody tr td:first-child').getBoundingClientRect(); return [issues.left, issues.right, frozen.right, scroller.getBoundingClientRect().right]; })()";
const SPLIT_STARTS_SCRIPT: &str = "(async () => { document.querySelector(\"main tbody tr button[aria-label='Edit Line']\").click(); const find = label => document.querySelector(`main tr[data-line-editor] button[aria-label='${label}']`); for (let attempt = 0; attempt < 100 && !(find('Save Line') && find('Cancel')); attempt++) { await new Promise(resolve => setTimeout(resolve, 10)); } const start = label => { const button = find(label); const slot = button && button.closest('[style*=\"--split-offset\"]'); const transition = slot && slot.getAnimations().find(animation => animation.transitionProperty === 'translate'); return transition ? parseFloat(transition.effect.getKeyframes()[0].translate) : null; }; return [start('Save Line'), start('Cancel')]; })()";
const FROZEN_EDGE_SCRIPT: &str = "(async () => { const scroller = document.querySelector('main [data-sticky-actions]'); scroller.scrollTo({left: scroller.scrollWidth, behavior: 'instant'}); await new Promise(resolve => setTimeout(resolve, 50)); const cell = scroller.querySelector('tbody tr > td:last-child'); return [scroller.scrollWidth > scroller.clientWidth, getComputedStyle(cell, '::after').opacity]; })()";
const WRAPPED_FIELD_VALUES_SCRIPT: &str = "(() => { const values = [...document.querySelectorAll('main dd span.truncate')]; return [values.length, values.filter(value => value.getBoundingClientRect().height > parseFloat(getComputedStyle(value).lineHeight) + 1).map(value => value.textContent.trim())]; })()";
const WATCH_FOR_HEIGHT_SLIDE_SCRIPT: &str = "(() => { window.heightSlid = false; const frame = document.querySelector('main [data-sized-by-rows]'); if (!frame) return false; const started = performance.now(); const look = () => { if (frame.getAnimations().some(animation => animation.transitionProperty === 'height')) { window.heightSlid = true; } else if (performance.now() - started < 6000) { setTimeout(look, 10); } }; look(); return true; })()";
const WATCH_FOR_MENU_HEIGHT_SLIDE_SCRIPT: &str = "(() => { window.menuHeightSlid = false; const started = performance.now(); const look = () => { if (document.getAnimations().some(animation => animation.transitionProperty === 'height' && animation.effect?.target?.closest('[role=dialog]'))) { window.menuHeightSlid = true; } else if (performance.now() - started < 6000) { setTimeout(look, 10); } }; look(); return true; })()";
const UNMATCHED_SEARCH: &str = "zzzz";
const SHADOWS_AT_SCROLL_POSITIONS_SCRIPT: &str = "(async () => { const scroller = document.querySelector('main .table-scroller'); const edges = scroller.parentElement.querySelector('.table-edges'); const shown = pseudo => Number(getComputedStyle(edges, pseudo).opacity) > 0.5; const reading = async left => { scroller.scrollTo({left, behavior: 'instant'}); await new Promise(resolve => setTimeout(resolve, 300)); return [shown('::before'), shown('::after')]; }; const end = scroller.scrollWidth - scroller.clientWidth; return [await reading(0), await reading(end / 2), await reading(end)]; })()";
const TITLED_PAGES: [(&str, &str); 3] = [
    ("/quick-filters", "Quick Filters"),
    ("/client-side-table", "Client-Side Table"),
    ("/behaviour-checks", "Behaviour Checks"),
];
const TITLE_TOP_SCRIPT: &str =
    "Math.round(document.querySelector('main h1').getBoundingClientRect().top)";
const TABLE_FRAME_WHILE_LOADING_SCRIPT: &str = "(link => new Promise(resolve => { const frame = () => document.querySelector('main .table-frame'); const box = element => { const bounds = element.getBoundingClientRect(); return [Math.round(bounds.left), Math.round(bounds.top), Math.round(bounds.width), Math.round(bounds.height)]; }; const loaded = () => [...document.querySelectorAll('main tbody tr')].some(row => !row.closest('[aria-busy=true]')); document.querySelector(`nav a[href=\"${link}\"]`).click(); const started = performance.now(); let first = null; const look = () => { if (!first && frame() && !loaded()) first = box(frame()); if (first && loaded()) { setTimeout(() => resolve([first, box(frame())]), 400); return; } if (performance.now() - started < 8000) setTimeout(look, 10); else resolve([first || [], []]); }; look(); }))";
const IDENTITY_SECTION_BOX_SCRIPT: &str = "(() => { const identity =[...document.querySelectorAll('main section')].find(candidate => candidate.querySelector('h2, h3')?.textContent.trim() === 'Identity'); const bounds = identity.getBoundingClientRect(); const shown = name => [...identity.querySelectorAll('button')].filter(button => button.textContent.trim() === name && button.getBoundingClientRect().height > 0).map(button => button.textContent.trim()); return [Math.round(bounds.top), Math.round(bounds.height), [...shown('Edit'), ...shown('Save'), ...shown('Cancel')]]; })()";
const HEADER_BUTTON_ARRIVALS_SCRIPT: &str = "(async () => { document.querySelector('button[aria-label=\"Edit Identity\"]').click(); const named = name => [...document.querySelectorAll('main section button')].find(button => button.textContent.trim() === name); for (let attempt = 0; attempt < 100 && !(named('Save') && named('Cancel')); attempt++) { await new Promise(resolve => setTimeout(resolve, 10)); } const transition = (name, property) => named(name)?.parentElement.getAnimations().find(animation => animation.transitionProperty === property); const firstLeft = named('Save').getBoundingClientRect().left; const fades = [!!transition('Save', 'opacity'), !!transition('Cancel', 'opacity')]; await new Promise(resolve => setTimeout(resolve, 400)); return [firstLeft, named('Save').getBoundingClientRect().left, ...fades]; })()";
const SAVED_VALUE_ANIMATIONS_SCRIPT: &str = "[...document.querySelectorAll('main section [data-value-changed]')].flatMap(value => value.getAnimations().map(animation => animation.animationName))";
const SAVED_ITEM_NAME: &str = "Travertine Versailles Set";
const ISSUES_CLEAR_OF_SHADOWS_SCRIPT: &str = "(() => { const edges = document.querySelector('main .table-edges'); const issues = document.querySelector('main tbody [role=alert]'); const frame = edges.getBoundingClientRect(); const box = issues.getBoundingClientRect(); const style = getComputedStyle(issues); const before = getComputedStyle(edges, '::before'); const after = getComputedStyle(edges, '::after'); return [getComputedStyle(edges).visibility, box.left + parseFloat(style.paddingLeft), frame.left + parseFloat(before.left) + parseFloat(before.width), box.right - parseFloat(style.paddingRight), frame.right - parseFloat(after.right) - parseFloat(after.width)]; })()";
const EDITED_QUANTITY: &str = "124.8";
const BATCH_NUMBER: &str = "B-2041";
const DIALOG_BATCH_FIELD: &str = "[data-check-batch]";
const MARK_BATCH_FIELD_SCRIPT: &str = "(() => { const label = [...document.querySelectorAll('dialog:modal label')].find(label => label.textContent.trim() === 'Batch'); document.getElementById(label.htmlFor).setAttribute('data-check-batch', ''); return true; })()";
const FILLED_PAGE_BOTTOM_GAP_PIXELS: f64 = 48.0;
const STILL_PIXELS: f64 = 0.5;
const CLOSE_FIRST_DISCLOSURE_SCRIPT: &str = "(async () => { const [first, next] = document.querySelectorAll('main details'); first.querySelector('summary').click(); const positions = []; const started = performance.now(); while (performance.now() - started < 700) { await new Promise(resolve => requestAnimationFrame(resolve)); positions.push(next.getBoundingClientRect().top); } return positions; })()";
const WATCH_FOR_DEPARTING_DIALOG_SCRIPT: &str = "(() => { window.departingDialogSeen = false; new MutationObserver(records => { if (records.some(record => [...record.addedNodes].some(node => node.matches?.('dialog[inert]')))) window.departingDialogSeen = true; }).observe(document.body, { childList: true }); return true; })()";
const MARK_FILTER_CHIPS_SCRIPT: &str = "(() => { const chips = ['Material', 'Finish'].map(name => [name, [...document.querySelectorAll('main button')].find(button => button.textContent.trim().startsWith(name))]); chips.forEach(([name, chip]) => chip?.setAttribute('data-check-chip', name)); return chips.every(([, chip]) => !!chip); })()";
const OFFERED_VALUES_SHOWN: &str =
    "document.querySelectorAll('[role=dialog]:popover-open [role=option]').length > 0";
const OFFERED_FINISH_FRAMES_SCRIPT: &str = "(async () => { const offered = () => [...document.querySelectorAll('[role=dialog]:popover-open [role=option]')].map(option => option.textContent.trim()); document.querySelector('[data-check-chip=Finish]').click(); const frames = []; const started = performance.now(); let loadedAt = null; while (performance.now() - started < 4000) { await new Promise(resolve => requestAnimationFrame(resolve)); const current = offered(); frames.push(current); if (current.length > 0 && loadedAt === null) loadedAt = performance.now(); if (loadedAt !== null && performance.now() - loadedAt > 300) break; } return frames; })()";
const FOCUS_ON_THE_VALUES_SCRIPT: &str = "(() => { const panel = document.querySelector('[role=dialog]:popover-open'); const active = document.activeElement; return !!panel && panel !== active && panel.contains(active); })()";
const SORT_ITEM_LOOK_SCRIPT: &str = "(() => { const item = [...document.querySelectorAll('[role=dialog]:popover-open button')].find(button => button.textContent.trim() === 'Sort Ascending'); return [getComputedStyle(item).fontWeight, item.closest('[title]')?.title ?? null]; })()";
const NORMAL_FONT_WEIGHT: &str = "400";
const EDITING_ROW_CONTROL_HEIGHTS_SCRIPT: &str = "(() => { const row = document.querySelector('main tr[data-line-editor]'); const name = control => control.getAttribute('aria-label') || control.textContent.trim() || control.tagName; const editingCells = [...row.children].filter(cell => ![...cell.querySelectorAll('button')].some(button => name(button) === 'Save Line')); const shown = control => control.getClientRects().length > 0 && getComputedStyle(control).visibility !== 'hidden'; const controls = editingCells.flatMap(cell => [...cell.querySelectorAll('.form-control, button')]).filter(shown); const height = control => control.getBoundingClientRect().height; return [height(row.querySelector('input.form-control')), controls.map(control => [name(control), height(control)])]; })()";
const SEARCH_FIELD: &str = "input[aria-label='Search Stones']";
const SEARCH_TERM: &str = "gr";
const PEOPLE_SECTION_TOGGLE: &str = "aside [role=group][aria-label=People] button";
const PEOPLE_SECTION_ITEMS: &str = "aside [role=group][aria-label=People] > div:last-child > div";

type CheckOutcome = Result<(), String>;
type RunningCheck = Pin<Box<dyn Future<Output = CheckOutcome> + Send>>;

#[derive(Deserialize)]
struct Geometry {
    open: bool,
    trigger_top: f64,
    trigger_bottom: f64,
    trigger_left: f64,
    trigger_right: f64,
    panel_top: f64,
    panel_bottom: f64,
    panel_left: f64,
    panel_right: f64,
}

const GEOMETRY_SCRIPT: &str = "(async ([trigger, panel]) => { const element = document.querySelector(panel); await Promise.all(element.getAnimations().map(animation => animation.finished.catch(() => null))); const t = document.querySelector(trigger).getBoundingClientRect(); const p = element.getBoundingClientRect(); return {open: element.matches(':popover-open'), trigger_top: t.top, trigger_bottom: t.bottom, trigger_left: t.left, trigger_right: t.right, panel_top: p.top, panel_bottom: p.bottom, panel_left: p.left, panel_right: p.right}; })";
const ACTIVE_ELEMENT_SCRIPT: &str = "(() => { const active = document.activeElement; return active ? (active.getAttribute('aria-label') || active.textContent || active.tagName).trim().slice(0, 40) : ''; })()";
const MARK_MENU_SCRIPT: &str = "(() => { document.querySelector('button[aria-haspopup=menu]').setAttribute('data-check-trigger', ''); document.querySelector('[role=menu][popover]').setAttribute('data-check-panel', ''); return true; })()";

fn ensure(condition: bool, failure: impl FnOnce() -> String) -> CheckOutcome {
    if condition { Ok(()) } else { Err(failure()) }
}

fn ensure_close(actual: f64, expected: f64, what: &str) -> CheckOutcome {
    ensure(
        (actual - expected).abs() <= POSITION_TOLERANCE_PIXELS,
        || format!("{what} was {actual:.0}px, expected {expected:.0}px"),
    )
}

async fn value<Value: DeserializeOwned>(
    session: &PageSession,
    script: &str,
) -> Result<Value, String> {
    session.evaluate(script).await
}

async fn wait_until(session: &PageSession, condition: &str, what: &str) -> CheckOutcome {
    let deadline = std::time::Instant::now().checked_add(std::time::Duration::from_millis(
        OUTCOME_TIMEOUT_MILLISECONDS,
    ));
    loop {
        if value::<bool>(session, condition).await? {
            return Ok(());
        }
        if deadline.is_none_or(|deadline| std::time::Instant::now() >= deadline) {
            return Err(format!("timed out waiting for {what}"));
        }
        tokio::time::sleep(std::time::Duration::from_millis(OUTCOME_POLL_MILLISECONDS)).await;
    }
}

async fn focused(session: &PageSession) -> Result<String, String> {
    value(session, ACTIVE_ELEMENT_SCRIPT).await
}

async fn geometry(session: &PageSession, trigger: &str, panel: &str) -> Result<Geometry, String> {
    let arguments = serde_json::to_string(&[trigger, panel]).map_err(|error| error.to_string())?;
    value(session, &format!("{GEOMETRY_SCRIPT}({arguments})")).await
}

async fn mark_the_first_menu(session: &PageSession) -> CheckOutcome {
    let marked: bool = value(session, MARK_MENU_SCRIPT).await?;
    ensure(marked, || "the page has no menu".to_owned())
}

fn menu_opens_below_its_trigger(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        mark_the_first_menu(&session).await?;
        click(&session, MENU_TRIGGER).await?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure(placed.open, || "the menu did not open".to_owned())?;
        ensure_close(
            placed.panel_top,
            placed.trigger_bottom + MENU_GAP_PIXELS,
            "the menu's top",
        )?;
        ensure_close(
            placed.panel_right,
            placed.trigger_right,
            "the menu's right edge",
        )
    })
}

fn menu_flips_above_near_the_bottom(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        mark_the_first_menu(&session).await?;
        let _: bool = value(&session, "(() => { document.querySelector('[data-check-trigger]').parentElement.style.marginTop = '650px'; return true; })()").await?;
        click(&session, MENU_TRIGGER).await?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure(placed.open, || "the menu did not open".to_owned())?;
        ensure_close(
            placed.panel_bottom,
            placed.trigger_top - MENU_GAP_PIXELS,
            "the menu's bottom",
        )
    })
}

fn outside_click_closes_a_menu_without_navigating(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        mark_the_first_menu(&session).await?;
        click(&session, MENU_TRIGGER).await?;
        let before: String = value(&session, "location.pathname").await?;
        click(&session, "nav a[href='/tables']").await?;
        let after: String = value(&session, "location.pathname").await?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure(!placed.open, || "the menu stayed open".to_owned())?;
        ensure(before == after, || {
            format!("the click navigated from {before} to {after}")
        })?;
        let focus = focused(&session).await?;
        ensure(focus == "Actions", || {
            format!("focus went to {focus:?}, not the menu button")
        })
    })
}

fn keyboard_opens_and_escape_closes_a_menu(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        mark_the_first_menu(&session).await?;
        let _: bool = value(
            &session,
            "(() => { document.querySelector('[data-check-trigger]').focus(); return true; })()",
        )
        .await?;
        press_named(&session, "ArrowDown").await?;
        let first = focused(&session).await?;
        ensure(first.starts_with("Edit"), || {
            format!("ArrowDown focused {first:?}, not the first item")
        })?;
        press_named(&session, "Escape").await?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure(!placed.open, || "Escape left the menu open".to_owned())?;
        let focus = focused(&session).await?;
        ensure(focus == "Actions", || {
            format!("Escape left focus on {focus:?}")
        })
    })
}

fn disabled_menu_items_are_reachable_with_their_reason(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        mark_the_first_menu(&session).await?;
        let _: bool = value(
            &session,
            "(() => { document.querySelector('[data-check-trigger]').focus(); return true; })()",
        )
        .await?;
        press_named(&session, "ArrowDown").await?;
        for _ in 0..4 {
            press_named(&session, "ArrowDown").await?;
        }
        let described: String = value(&session, "(() => { const active = document.activeElement; const reason = document.getElementById(active.getAttribute('aria-describedby') || ''); return active.getAttribute('aria-disabled') === 'true' && reason ? reason.textContent.trim() : ''; })()").await?;
        ensure(described.contains("Narrow the list"), || {
            format!("the fifth item was not a disabled item announcing its reason ({described:?})")
        })?;
        press_named(&session, "Enter").await?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure(placed.open, || {
            "Enter on a disabled item closed the menu".to_owned()
        })
    })
}

fn popover_opens_below_and_escape_returns_focus(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let trigger: String = value(&session, "(() => { const trigger = [...document.querySelectorAll('main button[aria-haspopup=dialog]')].find(button => button.textContent.trim() === 'Open Popover'); if (!trigger) return 'none'; trigger.setAttribute('data-check-trigger', ''); return trigger.textContent.trim(); })()").await?;
        ensure(trigger == "Open Popover", || {
            "no Open Popover button".to_owned()
        })?;
        click(&session, MENU_TRIGGER).await?;
        let panel: String = value(&session, "(() => { const panel = document.querySelector('[role=dialog][popover]:popover-open'); if (!panel) return 'none open'; panel.setAttribute('data-check-panel', ''); return 'open'; })()").await?;
        ensure(panel == "open", || {
            "clicking Open Popover opened nothing".to_owned()
        })?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure_close(
            placed.panel_top,
            placed.trigger_bottom + POPOVER_GAP_PIXELS,
            "the popover's top",
        )?;
        ensure_close(
            placed.panel_left,
            placed.trigger_left,
            "the popover's left edge",
        )?;
        press_named(&session, "Escape").await?;
        let focus = focused(&session).await?;
        ensure(focus == "Open Popover", || {
            format!("Escape left focus on {focus:?}")
        })
    })
}

fn listbox_matches_its_trigger_and_choosing_closes_it(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let _: bool = value(&session, "(() => { const trigger = document.querySelector('button[role=combobox]'); trigger.setAttribute('data-check-trigger', ''); trigger.parentElement.querySelector('[role=listbox][popover]').setAttribute('data-check-panel', ''); return true; })()").await?;
        click(&session, MENU_TRIGGER).await?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure_close(
            placed.panel_right - placed.panel_left,
            placed.trigger_right - placed.trigger_left,
            "the list's width",
        )?;
        click(&session, "[data-check-panel] [role=option]:nth-child(2)").await?;
        let chosen: String = value(
            &session,
            "document.querySelector('[data-check-trigger]').textContent.trim()",
        )
        .await?;
        ensure(chosen == "Polished", || {
            format!("choosing the second option showed {chosen:?}")
        })?;
        let placed = geometry(&session, MENU_TRIGGER, MENU_PANEL).await?;
        ensure(!placed.open, || {
            "the list stayed open after choosing".to_owned()
        })
    })
}

fn dialog_is_modal_and_escape_returns_focus(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main button").await?;
        let modal: bool = value(&session, "!!document.querySelector('dialog:modal')").await?;
        ensure(modal, || "the dialog did not open as a modal".to_owned())?;
        let inside: bool = value(
            &session,
            "document.querySelector('dialog:modal').contains(document.activeElement)",
        )
        .await?;
        ensure(inside, || "focus did not move into the dialog".to_owned())?;
        let locked: String = value(
            &session,
            "getComputedStyle(document.documentElement).overflow",
        )
        .await?;
        ensure(locked == "hidden", || {
            "the page behind still scrolls".to_owned()
        })?;
        press_named(&session, "Escape").await?;
        let closed: bool = value(&session, "!document.querySelector('dialog[open]')").await?;
        ensure(closed, || "Escape left the dialog open".to_owned())?;
        let focus = focused(&session).await?;
        ensure(focus == "Rename Item", || {
            format!("focus returned to {focus:?}")
        })
    })
}

fn phone_drawer_is_built_only_while_open(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let before: u32 =
            value(&session, "document.querySelectorAll('dialog nav a').length").await?;
        ensure(before == 0, || {
            "the drawer's links exist before it opens".to_owned()
        })?;
        click(&session, "button[aria-label='Open Navigation']").await?;
        let open: u32 = value(
            &session,
            "document.querySelectorAll('dialog:modal nav a').length",
        )
        .await?;
        ensure(open > 0, || {
            "the drawer did not open as a modal with links".to_owned()
        })?;
        press_named(&session, "Escape").await?;
        let after: u32 = value(
            &session,
            "document.querySelectorAll('dialog:not([inert]) nav a').length",
        )
        .await?;
        ensure(after == 0, || {
            "the drawer's links remain after closing".to_owned()
        })?;
        let focus = focused(&session).await?;
        ensure(focus == "Open Navigation", || {
            format!("focus returned to {focus:?}")
        })
    })
}

fn field_error_waits_until_the_field_is_left(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "button[aria-label='Edit Classification']").await?;
        let field: String = value(&session, "(() => { const row = [...document.querySelectorAll('dl > div')].find(candidate => candidate.querySelector('dt')?.textContent.includes('Thickness')); row.querySelector('input').setAttribute('data-check-field', ''); return 'marked'; })()").await?;
        ensure(field == "marked", || "no Thickness field".to_owned())?;
        replace_text(&session, "[data-check-field]", "abc").await?;
        let while_typing: String = value(
            &session,
            "document.querySelector('[data-check-field]').getAttribute('aria-invalid')",
        )
        .await?;
        ensure(while_typing == "false", || {
            "the error showed while still typing".to_owned()
        })?;
        press_named(&session, "Tab").await?;
        let after_leaving: String = value(
            &session,
            "document.querySelector('[data-check-field]').getAttribute('aria-invalid')",
        )
        .await?;
        ensure(after_leaving == "true", || {
            "leaving an invalid field showed no error".to_owned()
        })?;
        replace_text(&session, "[data-check-field]", "2.5").await?;
        let fixed: String = value(
            &session,
            "document.querySelector('[data-check-field]').getAttribute('aria-invalid')",
        )
        .await?;
        ensure(fixed == "false", || {
            "fixing the value kept the error".to_owned()
        })
    })
}

fn view_tabs_are_links_to_their_views(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let links: Vec<(String, Option<String>)> = value(&session, "[...document.querySelectorAll('nav[aria-label=Views] a')].map(link => [link.getAttribute('href'), link.getAttribute('aria-current')])").await?;
        ensure(links.len() > 1, || "no view tabs".to_owned())?;
        ensure(
            links.iter().all(|(href, _)| href.starts_with("/tables")),
            || format!("a view tab has no link: {links:?}"),
        )?;
        ensure(
            links
                .iter()
                .filter(|(_, current)| current.as_deref() == Some("page"))
                .count()
                == 1,
            || "not exactly one tab is marked current".to_owned(),
        )?;
        click(&session, "nav[aria-label=Views] a:nth-child(2)").await?;
        let path: String = value(&session, "location.pathname + location.search").await?;
        ensure(path.contains("view="), || {
            format!("clicking a view tab went to {path}")
        })
    })
}

fn textarea_grows_up_to_its_maximum(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let empty: f64 = value(
            &session,
            "document.querySelector('main textarea').getBoundingClientRect().height",
        )
        .await?;
        let long_text = (1..=40)
            .map(|line| format!("line {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        replace_text(&session, "main textarea", &long_text).await?;
        let full: f64 = value(
            &session,
            "document.querySelector('main textarea').getBoundingClientRect().height",
        )
        .await?;
        ensure(full > empty, || "the textarea did not grow".to_owned())?;
        ensure_close(
            full,
            TEXTAREA_MAXIMUM_HEIGHT_PIXELS,
            "the full textarea's height",
        )
    })
}

fn dialog_closes_on_its_backdrop_and_leaves_nothing_behind(
    session: Arc<PageSession>,
) -> RunningCheck {
    Box::pin(async move {
        let before: u32 = value(&session, "document.querySelectorAll('dialog').length").await?;
        click(&session, "main button").await?;
        let modal: bool = value(&session, "!!document.querySelector('dialog:modal')").await?;
        ensure(modal, || "the dialog did not open as a modal".to_owned())?;
        let _: bool = value(&session, WATCH_FOR_DEPARTING_DIALOG_SCRIPT).await?;
        click_at(&session, BACKDROP_CORNER_PIXELS, BACKDROP_CORNER_PIXELS).await?;
        wait_until(
            &session,
            "!document.querySelector('dialog[open]:not([inert])')",
            "the backdrop click to close the dialog",
        )
        .await?;
        wait_until(
            &session,
            &format!("document.querySelectorAll('dialog').length === {before}"),
            "the closing dialog to leave the page",
        )
        .await?;
        let departed: bool = value(&session, "window.departingDialogSeen === true").await?;
        ensure(departed, || {
            "the dialog closed without an exit animation".to_owned()
        })?;
        let focus = focused(&session).await?;
        ensure(focus == "Rename Item", || {
            format!("focus returned to {focus:?}")
        })
    })
}

fn controls_wait_for_hydration(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let served: bool = value(
            &session,
            "fetch(location.href).then(response => response.text()).then(html => /<html[^>]*data-hydrating/.test(html))",
        )
        .await?;
        ensure(served, || {
            "the server did not mark the page as hydrating".to_owned()
        })?;
        let state: (bool, bool, String) = value(
            &session,
            "[document.documentElement.hasAttribute('data-hydrating'), document.documentElement.hasAttribute('data-hydrated'), getComputedStyle(document.querySelector('main button')).pointerEvents]",
        )
        .await?;
        ensure(state == (false, true, "auto".to_owned()), || {
            format!("after hydration the page was {state:?}")
        })
    })
}

fn table_search_highlights_its_matches(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        replace_text(&session, SEARCH_FIELD, SEARCH_TERM).await?;
        wait_until(
            &session,
            "(CSS.highlights.get('search-match')?.size ?? 0) > 0",
            "matches to be highlighted",
        )
        .await?;
        let exact: bool = value(
            &session,
            &format!("[...CSS.highlights.get('search-match')].every(range => range.toString().toLowerCase() === '{SEARCH_TERM}')"),
        )
        .await?;
        ensure(exact, || {
            "a highlight covers something other than the term".to_owned()
        })?;
        replace_text(&session, SEARCH_FIELD, "").await?;
        wait_until(
            &session,
            "CSS.highlights.get('search-match').size === 0",
            "clearing the search to remove the highlights",
        )
        .await
    })
}

fn collapsed_navigation_stays_findable(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, PEOPLE_SECTION_TOGGLE).await?;
        let hidden: Option<String> = value(
            &session,
            &format!("document.querySelector('{PEOPLE_SECTION_ITEMS}').getAttribute('hidden')"),
        )
        .await?;
        ensure(hidden.as_deref() == Some("until-found"), || {
            format!("the collapsed section's items were hidden as {hidden:?}")
        })?;
        let _: bool = value(
            &session,
            &format!("document.querySelector('{PEOPLE_SECTION_ITEMS}').dispatchEvent(new Event('beforematch'))"),
        )
        .await?;
        wait_until(
            &session,
            &format!("!document.querySelector('{PEOPLE_SECTION_ITEMS}').hasAttribute('hidden')"),
            "a find match to open the section",
        )
        .await
    })
}

fn sorting_a_client_table_reorders_its_rows(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main thead th:first-child button").await?;
        click(&session, "[role=dialog]:popover-open button:nth-child(2)").await?;
        wait_until(
            &session,
            "(() => { const codes = [...document.querySelectorAll('main tbody tr td:first-child')].map(cell => cell.textContent.trim()); return codes.length > 1 && codes.every((code, index) => index === 0 || codes[index - 1].localeCompare(code) >= 0); })()",
            "the rows to sort descending by code",
        )
        .await?;
        wait_until(
            &session,
            "!document.querySelector('main tbody tr[style*=view-transition-name]')",
            "the view transition to tidy its row names",
        )
        .await
    })
}

fn jump_after_settling(positions: &[f64]) -> Option<(f64, f64)> {
    positions.windows(3).find_map(|frames| match *frames {
        [before, settling, after]
            if (settling - before).abs() < STILL_PIXELS
                && (after - settling).abs() > POSITION_TOLERANCE_PIXELS =>
        {
            Some((settling, after))
        }
        _ => None,
    })
}

fn closing_disclosure_moves_what_follows_in_one_motion(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let positions: Vec<f64> = value(&session, CLOSE_FIRST_DISCLOSURE_SCRIPT).await?;
        match jump_after_settling(&positions) {
            Some((settled, landed)) => Err(format!(
                "the next disclosure settled at {settled:.0}px, then jumped to {landed:.0}px"
            )),
            None => Ok(()),
        }
    })
}

fn sort_menu_opens_just_below_the_header_row(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main thead th:first-child button").await?;
        let placed: (f64, f64) = value(
            &session,
            "(async () => { const panel = document.querySelector('[role=dialog]:popover-open'); await Promise.all(panel.getAnimations().map(animation => animation.finished.catch(() => null))); return [document.querySelector('main thead').getBoundingClientRect().bottom, panel.getBoundingClientRect().top]; })()",
        )
        .await?;
        let (header_bottom, panel_top) = placed;
        ensure_close(
            panel_top,
            header_bottom + POPOVER_GAP_PIXELS,
            "the sort menu's top",
        )
    })
}

fn sort_menu_keeps_its_own_look(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main thead th:first-child button").await?;
        let (weight, tooltip): (String, Option<String>) =
            value(&session, SORT_ITEM_LOOK_SCRIPT).await?;
        ensure(weight == NORMAL_FONT_WEIGHT, || {
            format!("Sort Ascending had font weight {weight}")
        })?;
        ensure(tooltip.is_none(), || {
            format!("Sort Ascending showed the tooltip {tooltip:?}")
        })
    })
}

fn search_position(
    session: &PageSession,
) -> impl Future<Output = Result<(f64, f64, f64), String>> + '_ {
    value(
        session,
        "(() => { const bounds = document.querySelector(\"input[aria-label='Search Stones']\").getBoundingClientRect(); return [bounds.top, bounds.left, bounds.width]; })()",
    )
}

fn choosing_a_filter_leaves_the_search_in_place(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let before = search_position(&session).await?;
        let marked: bool = value(
            &session,
            "(() => { const chip = [...document.querySelectorAll('main button')].find(button => button.textContent.trim().startsWith('Material')); chip?.setAttribute('data-check-chip', ''); return !!chip; })()",
        )
        .await?;
        ensure(marked, || "the page has no Material filter".to_owned())?;
        let chip_below_search: bool = value(
            &session,
            "document.querySelector('[data-check-chip]').getBoundingClientRect().top >= document.querySelector(\"input[aria-label='Search Stones']\").getBoundingClientRect().bottom",
        )
        .await?;
        ensure(chip_below_search, || {
            "the filters share the search's row".to_owned()
        })?;
        click(&session, "[data-check-chip]").await?;
        click(&session, "[role=dialog]:popover-open [role=option]").await?;
        press_named(&session, "Escape").await?;
        let after = search_position(&session).await?;
        ensure(before == after, || {
            format!("the search moved from {before:?} to {after:?}")
        })
    })
}

fn another_filter_never_shows_the_last_ones_values(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let marked: bool = value(&session, MARK_FILTER_CHIPS_SCRIPT).await?;
        ensure(marked, || {
            "the page has no Material or Finish filter".to_owned()
        })?;
        click(&session, "[data-check-chip=Material]").await?;
        wait_until(&session, OFFERED_VALUES_SHOWN, "the Material values").await?;
        press_named(&session, "Escape").await?;
        let frames: Vec<Vec<String>> = value(&session, OFFERED_FINISH_FRAMES_SCRIPT).await?;
        let Some(settled) = frames.last().filter(|settled| !settled.is_empty()) else {
            return Err("the Finish values never loaded".to_owned());
        };
        let foreign = frames
            .iter()
            .flatten()
            .find(|offered| !settled.contains(offered));
        ensure(foreign.is_none(), || {
            format!("Finish offered {foreign:?} before its own values loaded")
        })
    })
}

fn arriving_filter_values_take_the_focus(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let marked: bool = value(&session, MARK_FILTER_CHIPS_SCRIPT).await?;
        ensure(marked, || {
            "the page has no Material or Finish filter".to_owned()
        })?;
        click(&session, "[data-check-chip=Finish]").await?;
        wait_until(&session, OFFERED_VALUES_SHOWN, "the Finish values").await?;
        wait_until(
            &session,
            FOCUS_ON_THE_VALUES_SCRIPT,
            "the focus to reach the values",
        )
        .await
    })
}

fn editing_row_controls_share_one_height(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main tbody tr button[aria-label='Edit Line']").await?;
        wait_until(
            &session,
            "!!document.querySelector('main tr[data-line-editor] input.form-control')",
            "the row to open for editing",
        )
        .await?;
        let (field_height, controls): (f64, Vec<(String, f64)>) =
            value(&session, EDITING_ROW_CONTROL_HEIGHTS_SCRIPT).await?;
        let mismatched: Vec<&(String, f64)> = controls
            .iter()
            .filter(|(_, height)| (height - field_height).abs() > STILL_PIXELS)
            .collect();
        ensure(controls.len() > 1 && mismatched.is_empty(), || {
            format!("the text field is {field_height}px tall, but {mismatched:?} are not")
        })
    })
}

fn editing_a_line_keeps_its_height(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let before: f64 = value(
            &session,
            "document.querySelector('main tbody tr').getBoundingClientRect().height",
        )
        .await?;
        click(&session, "main tbody tr button[aria-label='Edit Line']").await?;
        let after: f64 = value(
            &session,
            "document.querySelector('main tbody tr[data-line-editor]').getBoundingClientRect().height",
        )
        .await?;
        ensure_close(after, before, "the editing row's height")
    })
}

fn line_actions_stay_in_view(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let placed: (f64, f64, bool) = value(
            &session,
            "(() => { const scroller = document.querySelector('main [data-sticky-actions]'); const button = scroller.querySelector(\"tbody tr button[aria-label='Edit Line']\"); return [button.getBoundingClientRect().right, scroller.getBoundingClientRect().right, scroller.scrollWidth > scroller.clientWidth]; })()",
        )
        .await?;
        let (button_right, scroller_right, scrolls_sideways) = placed;
        ensure(scrolls_sideways, || {
            "the line table does not scroll sideways at this width".to_owned()
        })?;
        ensure(button_right <= scroller_right, || {
            format!(
                "Edit Line ends at {button_right:.0}px, past the table's edge at {scroller_right:.0}px"
            )
        })
    })
}

fn row_actions_fit_their_cell(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main tbody [data-row-action-buttons]')",
            "the rows to show their actions",
        )
        .await?;
        let placed: (f64, f64) = value(
            &session,
            "(() => { const actions = document.querySelector('main tbody [data-row-action-buttons]'); return [actions.querySelector('button').getBoundingClientRect().left, actions.closest('td').getBoundingClientRect().left]; })()",
        )
        .await?;
        let (first_button_left, cell_left) = placed;
        ensure(first_button_left >= cell_left, || {
            format!(
                "the first row action starts at {first_button_left:.0}px, cut off by its cell at {cell_left:.0}px"
            )
        })
    })
}

fn save_and_cancel_split_from_the_pencil(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector(\"main tbody tr button[aria-label='Edit Line']\")",
            "the rows to show their pencils",
        )
        .await?;
        let starts: (Option<f64>, Option<f64>) = value(&session, SPLIT_STARTS_SCRIPT).await?;
        let (Some(save_start), Some(cancel_start)) = starts else {
            return Err(format!(
                "Save and Cancel did not both slide in, their starting offsets were {starts:?}"
            ));
        };
        ensure(
            save_start > POSITION_TOLERANCE_PIXELS
                && cancel_start < -POSITION_TOLERANCE_PIXELS
                && (save_start + cancel_start).abs() <= POSITION_TOLERANCE_PIXELS,
            || {
                format!(
                    "Save started {save_start:.1}px and Cancel {cancel_start:.1}px from their places, not evenly from the pencil between them"
                )
            },
        )
    })
}

async fn frozen_edge(session: &PageSession) -> Result<(bool, String), String> {
    wait_until(
        session,
        "!!document.querySelector('main [data-sticky-actions] tbody tr > td:last-child [data-row-action-buttons]')",
        "the rows to show their actions",
    )
    .await?;
    value(session, FROZEN_EDGE_SCRIPT).await
}

fn frozen_edge_shows_when_the_table_scrolls(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let (scrolls_sideways, opacity) = frozen_edge(&session).await?;
        ensure(scrolls_sideways, || {
            "the table does not scroll sideways at this width".to_owned()
        })?;
        ensure(opacity == "1", || {
            format!("scrolled to its end, the frozen actions column's edge has opacity {opacity}")
        })
    })
}

fn frozen_edge_hides_when_the_table_fits(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let (scrolls_sideways, opacity) = frozen_edge(&session).await?;
        ensure(!scrolls_sideways, || {
            "the table scrolls sideways at this width".to_owned()
        })?;
        ensure(opacity == "0", || {
            format!("a table that fits draws its frozen edge with opacity {opacity}")
        })
    })
}

fn field_values_stay_on_one_line(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let (checked, wrapped): (usize, Vec<String>) =
            value(&session, WRAPPED_FIELD_VALUES_SCRIPT).await?;
        ensure(checked > 0, || {
            "no single-line field values to measure".to_owned()
        })?;
        ensure(wrapped.is_empty(), || {
            format!("these single-line values wrapped: {wrapped:?}")
        })
    })
}

fn table_height_follows_its_rows(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main tbody tr td')",
            "the stones to load",
        )
        .await?;
        let watching: bool = value(&session, WATCH_FOR_HEIGHT_SLIDE_SCRIPT).await?;
        ensure(watching, || "the table is not sized by its rows".to_owned())?;
        replace_text(&session, SEARCH_FIELD, UNMATCHED_SEARCH).await?;
        wait_until(
            &session,
            "window.heightSlid === true",
            "the table's height to slide to its new rows",
        )
        .await
    })
}

fn filter_menu_slides_to_its_values(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let marked: bool = value(&session, MARK_FILTER_CHIPS_SCRIPT).await?;
        ensure(marked, || {
            "the page has no Material or Finish filter".to_owned()
        })?;
        let watching: bool = value(&session, WATCH_FOR_MENU_HEIGHT_SLIDE_SCRIPT).await?;
        ensure(watching, || {
            "could not watch the menu's animations".to_owned()
        })?;
        click(&session, "[data-check-chip=Material]").await?;
        wait_until(&session, OFFERED_VALUES_SHOWN, "the Material values").await?;
        wait_until(
            &session,
            "window.menuHeightSlid === true",
            "the menu's height to slide to its values",
        )
        .await
    })
}

fn scroll_shadows_follow_the_scroll(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main tbody tr td')",
            "the stones to load",
        )
        .await?;
        let readings: Vec<(bool, bool)> =
            value(&session, SHADOWS_AT_SCROLL_POSITIONS_SCRIPT).await?;
        ensure(
            readings == [(false, true), (true, true), (true, false)],
            || format!("the (left, right) shadows at the start, middle and end were {readings:?}"),
        )
    })
}

fn page_titles_line_up(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let first: f64 = value(&session, TITLE_TOP_SCRIPT).await?;
        for (href, title) in TITLED_PAGES {
            let followed: bool = value(
                &session,
                &format!("(link => {{ link?.click(); return !!link; }})(document.querySelector('nav a[href=\"{href}\"]'))"),
            )
            .await?;
            ensure(followed, || format!("the sidebar has no link to {href}"))?;
            wait_until(
                &session,
                &format!("document.querySelector('main h1')?.textContent.includes({title:?}) && !document.querySelector('main[aria-busy=true]')"),
                &format!("{title} to arrive"),
            )
            .await?;
            let top: f64 = value(&session, TITLE_TOP_SCRIPT).await?;
            ensure_close(top, first, &format!("the {title} title's top"))?;
        }
        Ok(())
    })
}

async fn table_frame_stays_put(session: &PageSession, link: &str) -> CheckOutcome {
    let arguments = serde_json::to_string(link).map_err(|error| error.to_string())?;
    let (loading, loaded): (Vec<f64>, Vec<f64>) = value(
        session,
        &format!("{TABLE_FRAME_WHILE_LOADING_SCRIPT}({arguments})"),
    )
    .await?;
    ensure(!loading.is_empty(), || {
        "the table never showed while its rows were loading".to_owned()
    })?;
    ensure(
        loading.len() == loaded.len()
            && loading
                .iter()
                .zip(&loaded)
                .all(|(before, after)| (before - after).abs() <= POSITION_TOLERANCE_PIXELS),
        || {
            format!(
                "the table moved from {loading:?} while loading to {loaded:?} once loaded (left, top, width, height)"
            )
        },
    )
}

fn list_table_keeps_its_place_while_loading(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move { table_frame_stays_put(&session, "/tables").await })
}

fn client_table_keeps_its_place_while_loading(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move { table_frame_stays_put(&session, "/client-side-table").await })
}

fn editing_a_section_keeps_its_size(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let (top, height, viewing_buttons): (f64, f64, Vec<String>) =
            value(&session, IDENTITY_SECTION_BOX_SCRIPT).await?;
        ensure(viewing_buttons == ["Edit"], || {
            format!("before editing, the header showed {viewing_buttons:?}")
        })?;
        click(&session, "button[aria-label='Edit Identity']").await?;
        wait_until(
            &session,
            "!!document.querySelector('main section input')",
            "the Identity section to open for editing",
        )
        .await?;
        let (editing_top, editing_height, editing_buttons): (f64, f64, Vec<String>) =
            value(&session, IDENTITY_SECTION_BOX_SCRIPT).await?;
        ensure(editing_buttons == ["Save", "Cancel"], || {
            format!("while editing, the header showed {editing_buttons:?}")
        })?;
        ensure_close(editing_top, top, "the editing section's top")?;
        ensure_close(editing_height, height, "the editing section's height")
    })
}

fn save_slides_out_from_behind_cancel(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let (first_left, settled_left, save_fades, cancel_fades): (f64, f64, bool, bool) =
            value(&session, HEADER_BUTTON_ARRIVALS_SCRIPT).await?;
        ensure(
            first_left > settled_left + POSITION_TOLERANCE_PIXELS && save_fades,
            || {
                format!(
                    "Save did not slide in from the right while fading in (it appeared at {first_left:.0}px and settled at {settled_left:.0}px)"
                )
            },
        )?;
        ensure(cancel_fades, || "Cancel did not fade in".to_owned())
    })
}

fn saved_values_tint_and_rise(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "button[aria-label='Edit Identity']").await?;
        let marked: bool = value(
            &session,
            "(() => { const row = [...document.querySelectorAll('main dl > div')].find(candidate => candidate.querySelector('dt')?.textContent.includes('Item Name')); const input = row?.querySelector('input'); input?.setAttribute('data-check-field', ''); return !!input; })()",
        )
        .await?;
        ensure(marked, || "Item Name has no input while editing".to_owned())?;
        replace_text(&session, "[data-check-field]", SAVED_ITEM_NAME).await?;
        click_button_named(&session, "Save").await?;
        wait_until(
            &session,
            "!!document.querySelector('main section [data-value-changed]')",
            "the saved value to tint and rise",
        )
        .await?;
        let animations: Vec<String> = value(&session, SAVED_VALUE_ANIMATIONS_SCRIPT).await?;
        ensure(
            animations.iter().any(|name| name == "value-text")
                && animations.iter().any(|name| name == "value-rise"),
            || format!("the saved value ran {animations:?}, not the tint and rise"),
        )?;
        let flashing: bool = value(
            &session,
            "document.getAnimations().some(animation => animation.animationName === 'field-saved')",
        )
        .await?;
        ensure(!flashing, || {
            "a saved row still flashed its background".to_owned()
        })
    })
}

fn enter_saves_a_section(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "button[aria-label='Edit Identity']").await?;
        let marked: bool = value(
            &session,
            "(() => { const row = [...document.querySelectorAll('main dl > div')].find(candidate => candidate.querySelector('dt')?.textContent.includes('Item Name')); const input = row?.querySelector('input'); input?.setAttribute('data-check-field', ''); return !!input; })()",
        )
        .await?;
        ensure(marked, || "Item Name has no input while editing".to_owned())?;
        replace_text(&session, "[data-check-field]", SAVED_ITEM_NAME).await?;
        press_named(&session, "Enter").await?;
        wait_until(
            &session,
            &format!("!!document.querySelector('button[aria-label=\"Edit Identity\"]') && !document.querySelector('main section input') && document.querySelector('main').textContent.includes({SAVED_ITEM_NAME:?})"),
            "Enter to save and close the section",
        )
        .await
    })
}

fn filling_table_ends_at_the_window_bottom(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let measured: (f64, f64, f64) = value(
            &session,
            "(() => { const page = document.querySelector('main').parentElement; const pager = [...document.querySelectorAll('main span')].find(span => span.textContent.startsWith('Showing')); return [page.scrollHeight - page.clientHeight, pager.getBoundingClientRect().bottom, window.innerHeight]; })()",
        )
        .await?;
        let (page_overflow, pager_bottom, window_height) = measured;
        ensure(page_overflow <= POSITION_TOLERANCE_PIXELS, || {
            format!("the page itself scrolls by {page_overflow:.0}px")
        })?;
        ensure(
            window_height - pager_bottom <= FILLED_PAGE_BOTTOM_GAP_PIXELS,
            || {
                format!(
                    "the table stops {:.0}px above the window's bottom",
                    window_height - pager_bottom
                )
            },
        )
    })
}

fn line_issues_clear_the_scroll_shadows(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main tbody tr button[aria-label='Edit Line']").await?;
        replace_text(&session, "main tr[data-line-editor] input", UNEVEN_QUANTITY).await?;
        click(
            &session,
            "main tr[data-line-editor] button[aria-label='Save Line']",
        )
        .await?;
        wait_until(
            &session,
            "!!document.querySelector('main tbody [role=alert]')",
            "the line's issues to show",
        )
        .await?;
        let (shadows, text_left, left_shadow_end, text_right, right_shadow_start): (
            String,
            f64,
            f64,
            f64,
            f64,
        ) = value(&session, ISSUES_CLEAR_OF_SHADOWS_SCRIPT).await?;
        ensure(shadows == "visible", || {
            format!("the scroll shadows were {shadows} beside the line's issues")
        })?;
        ensure(
            text_left + POSITION_TOLERANCE_PIXELS >= left_shadow_end
                && text_right <= right_shadow_start + POSITION_TOLERANCE_PIXELS,
            || {
                format!(
                    "the issues' text spans {text_left:.0}px to {text_right:.0}px, under the shadows ending at {left_shadow_end:.0}px and starting at {right_shadow_start:.0}px"
                )
            },
        )?;
        let placed: (f64, f64, f64, f64) = value(&session, ISSUES_PLACEMENT_SCRIPT).await?;
        let (issues_left, issues_right, frozen_right, table_right) = placed;
        ensure_close(
            issues_left,
            frozen_right,
            "the issues' left edge, against the frozen column's right edge,",
        )?;
        ensure(
            issues_right <= table_right + POSITION_TOLERANCE_PIXELS,
            || {
                format!(
                    "the issues end at {issues_right:.0}px, past the table's edge at {table_right:.0}px"
                )
            },
        )
    })
}

fn more_edits_the_whole_line_in_a_dialog(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main tbody tr button[aria-label='More']").await?;
        let labels: Vec<String> = value(
            &session,
            "[...document.querySelectorAll('dialog:modal p[aria-hidden], dialog:modal label:not(.sr-only)')].map(label => label.textContent.trim())",
        )
        .await?;
        ensure(
            ["Stone", "Quantity (m²)", "Batch", "Notes"]
                .iter()
                .all(|wanted| labels.iter().any(|label| label == wanted)),
            || format!("the dialog's fields were {labels:?}"),
        )?;
        let _: bool = value(&session, MARK_BATCH_FIELD_SCRIPT).await?;
        replace_text(&session, DIALOG_BATCH_FIELD, BATCH_NUMBER).await?;
        click(&session, "dialog:modal button[type=submit]").await?;
        wait_until(
            &session,
            "!document.querySelector('dialog:modal')",
            "saving to close the dialog",
        )
        .await?;
        click(&session, "main tbody tr button[aria-label='More']").await?;
        let _: bool = value(&session, MARK_BATCH_FIELD_SCRIPT).await?;
        let batch: String = value(
            &session,
            &format!("document.querySelector(\"{DIALOG_BATCH_FIELD}\").value"),
        )
        .await?;
        ensure(batch == BATCH_NUMBER, || {
            format!("the saved batch came back as {batch:?}")
        })
    })
}

fn more_moves_an_edit_from_the_row_to_the_dialog(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main tbody tr button[aria-label='Edit Line']").await?;
        replace_text(&session, "main tr[data-line-editor] input", EDITED_QUANTITY).await?;
        click(
            &session,
            "main tr[data-line-editor] button[aria-label='More']",
        )
        .await?;
        let quantity: String = value(
            &session,
            "document.querySelector('dialog:modal input').value",
        )
        .await?;
        ensure(quantity == EDITED_QUANTITY, || {
            format!("the dialog opened with quantity {quantity:?}")
        })?;
        let row_editor_left: bool = value(
            &session,
            "!document.querySelector('main tr[data-line-editor]')",
        )
        .await?;
        ensure(row_editor_left, || {
            "the row kept its editor behind the dialog".to_owned()
        })
    })
}

fn filling_list_table_spans_the_page(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let widths: (f64, f64) = value(
            &session,
            "[document.querySelector('main h1').parentElement.closest('[class*=max-w-screen-2xl]').getBoundingClientRect().width, document.querySelector('main .table-frame').closest('[class*=max-w-screen-2xl]').getBoundingClientRect().width]",
        )
        .await?;
        let (header_width, body_width) = widths;
        ensure_close(body_width, header_width, "the table's page body width")
    })
}

fn busy_button_widens_smoothly(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let widths: Vec<f64> = value(&session, SAVE_WIDTHS_SCRIPT).await?;
        let first = widths.first().copied().unwrap_or_default();
        let widest = widths.iter().copied().fold(first, f64::max);
        ensure(widest > first + POSITION_TOLERANCE_PIXELS, || {
            format!("Save did not widen while busy: {widths:?}")
        })?;
        let between = widths
            .iter()
            .filter(|width| **width > first + 1.0 && **width < widest - 1.0)
            .count();
        ensure(between > 0, || {
            format!("Save jumped from {first:.0}px to {widest:.0}px with no width in between")
        })
    })
}

fn expand_indicators_follow_their_state(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let rotations: Vec<String> = value(
            &session,
            "(async () => { const indicators = [...document.querySelectorAll('main details > summary > span[aria-hidden]')]; await Promise.all(indicators.flatMap(indicator => indicator.getAnimations()).map(animation => animation.finished.catch(() => null))); await new Promise(resolve => setTimeout(resolve, 250)); return indicators.map(indicator => getComputedStyle(indicator).rotate); })()",
        )
        .await?;
        ensure(rotations == ["180deg", "none"], || {
            format!("the open and closed disclosures' chevrons were turned {rotations:?}")
        })
    })
}

fn buttons_style_their_icons(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let styles: Vec<(f64, String)> = value(
            &session,
            "(() => { const icons = [...document.querySelectorAll('main button svg:not(.animate-spin)')]; const labelled = icons.find(icon => icon.closest('button').textContent.trim() !== ''); const bare = icons.find(icon => icon.closest('button').textContent.trim() === ''); return [labelled, bare].map(icon => [icon.getBoundingClientRect().width, getComputedStyle(icon).opacity]); })()",
        )
        .await?;
        ensure(
            styles
                == [
                    (BUTTON_ICON_PIXELS, LABELLED_ICON_OPACITY.to_owned()),
                    (BUTTON_ICON_PIXELS, "1".to_owned()),
                ],
            || format!("labelled and icon-only button icons were {styles:?}"),
        )
    })
}

async fn ask_to_clear_the_stock(session: &PageSession) -> CheckOutcome {
    replace_text(session, STOCK_EDITOR_INPUT, "0").await?;
    press_named(session, "Enter").await?;
    wait_until(
        session,
        "!!document.querySelector('dialog:modal')",
        "clearing the stock to ask first",
    )
    .await
}

fn edited_row_lines_up_under_its_headers(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main tbody tr button[aria-label='Edit Line']").await?;
        wait_until(
            &session,
            "!!document.querySelector('main tr[data-line-editor]')",
            "the row to open for editing",
        )
        .await?;
        let (headers, cells): (Vec<f64>, Vec<f64>) =
            value(&session, EDITED_ROW_ALIGNMENT_SCRIPT).await?;
        ensure(headers == cells, || {
            format!("the edited row's cells start at {cells:?}, under headers at {headers:?}")
        })
    })
}

fn picking_pauses_while_a_row_is_open(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        click(&session, "main tbody tr button[aria-label='Edit Line']").await?;
        wait_until(
            &session,
            "!!document.querySelector('main tr[data-line-editor]')",
            "the row to open for editing",
        )
        .await?;
        let paused: bool = value(&session, EVERY_PICK_PAUSED_SCRIPT).await?;
        ensure(paused, || {
            "a checkbox could still be picked while a row was open".to_owned()
        })?;
        let _: bool = value(&session, CLICK_A_ROW_THAT_IS_NOT_EDITED_SCRIPT).await?;
        let picked: usize = value(
            &session,
            "document.querySelectorAll('main tr[data-selected]').length",
        )
        .await?;
        ensure(picked == 0, || {
            format!("clicking a row picked {picked} rows while another was open")
        })?;
        press_named(&session, "Escape").await?;
        wait_until(
            &session,
            "!document.querySelector('main tr[data-line-editor]')",
            "Escape to close the row",
        )
        .await?;
        let resumed: bool = value(
            &session,
            "[...document.querySelectorAll('main [role=checkbox]')].every(box => !box.disabled)",
        )
        .await?;
        ensure(resumed, || {
            "picking stayed paused after the row closed".to_owned()
        })
    })
}

fn editing_comments_keeps_their_box_size(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let before: f64 = value(&session, COMMENTS_ROW_HEIGHT_SCRIPT).await?;
        click(&session, "main button[aria-label='Edit Comments']").await?;
        wait_until(
            &session,
            "!!document.querySelector('main textarea')",
            "the comments to open for editing",
        )
        .await?;
        let after: f64 = value(&session, COMMENTS_ROW_HEIGHT_SCRIPT).await?;
        ensure_close(after, before, "the comments row's height")
    })
}

fn removal_asks_first_and_cancelling_keeps_editing(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let marked: bool = value(&session, MARK_A_STOCKED_ROW_SCRIPT).await?;
        ensure(marked, || {
            "no row on the page has stock to clear".to_owned()
        })?;
        click(&session, "[data-check-row] button[aria-label='Edit Line']").await?;
        wait_until(
            &session,
            &format!("!!document.querySelector({STOCK_EDITOR_INPUT:?})"),
            "the row to open for editing",
        )
        .await?;
        ask_to_clear_the_stock(&session).await?;
        press_named(&session, "Escape").await?;
        wait_until(
            &session,
            "!document.querySelector('dialog:modal')",
            "Escape to close the question",
        )
        .await?;
        tokio::time::sleep(std::time::Duration::from_millis(SAVE_SETTLE_MILLISECONDS)).await;
        let still_editing: bool =
            value(&session, "!!document.querySelector('tr[data-line-editor]')").await?;
        ensure(still_editing, || {
            "cancelling the question closed the row instead of leaving it open".to_owned()
        })?;
        let reported_error: bool = value(
            &session,
            "!!document.querySelector('tr[data-line-editor] ~ tr [role=alert], tr[data-line-editor] [role=alert]')",
        )
        .await?;
        ensure(!reported_error, || {
            "cancelling reported an error".to_owned()
        })?;
        ask_to_clear_the_stock(&session).await?;
        click(&session, "dialog:modal button:last-child").await?;
        wait_until(
            &session,
            "!document.querySelector('tr[data-line-editor]')",
            "confirming to save the cleared stock",
        )
        .await
    })
}

const EDITED_ROW_ALIGNMENT_SCRIPT: &str = "[[...document.querySelectorAll('main thead th')].map(cell => Math.round(cell.getBoundingClientRect().left)), [...document.querySelectorAll('main tr[data-line-editor] > td')].map(cell => Math.round(cell.getBoundingClientRect().left))]";
const EVERY_PICK_PAUSED_SCRIPT: &str =
    "[...document.querySelectorAll('main [role=checkbox]')].every(box => box.disabled)";
const CLICK_A_ROW_THAT_IS_NOT_EDITED_SCRIPT: &str = "(() => { const row = document.querySelector('main tbody tr[data-selectable-row]'); row.querySelector('td:nth-child(3)').click(); return true; })()";
const COMMENTS_ROW_HEIGHT_SCRIPT: &str = "(() => { const section = [...document.querySelectorAll('main section')].find(candidate => candidate.querySelector('[id$=heading]')?.textContent.trim() === 'Comments'); return section.querySelector('dt').parentElement.getBoundingClientRect().height; })()";

const CLICK_BUTTON_NAMED_SCRIPT: &str = "(name => { const button = [...document.querySelectorAll('main button')].find(candidate => candidate.textContent.trim() === name); if (button) { button.click(); } return !!button; })";
const CHANGED_VALUES_SCRIPT: &str =
    "[...document.querySelectorAll('main [data-value-changed]')].map(element => element.tagName)";
const SPINNER_SHOWN_SCRIPT: &str =
    "!!document.querySelector('main [role=status][aria-label=Loading][aria-hidden=false]')";

async fn click_button_named(session: &PageSession, name: &str) -> Result<(), String> {
    let clicked: bool = value(session, &format!("{CLICK_BUTTON_NAMED_SCRIPT}({name:?})")).await?;
    ensure(clicked, || format!("no button is named {name}"))
}

fn only_changed_values_light_up(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main tbody tr td')",
            "the order to load",
        )
        .await?;
        let before: Vec<String> = value(&session, CHANGED_VALUES_SCRIPT).await?;
        ensure(before.is_empty(), || {
            format!("{before:?} were marked before anything changed")
        })?;
        click_button_named(&session, "Change a Quantity").await?;
        wait_until(
            &session,
            "document.querySelectorAll('main [data-value-changed]').length > 0",
            "a changed value to light up",
        )
        .await?;
        let marked: Vec<String> = value(&session, CHANGED_VALUES_SCRIPT).await?;
        let cells = marked.iter().filter(|tag| tag.as_str() == "TD").count();
        let fields = marked.iter().filter(|tag| tag.as_str() == "DIV").count();
        ensure(cells == 2 && fields == 1, || {
            format!("expected the line's quantity and total and the order total, marked {marked:?}")
        })
    })
}

fn a_missing_order_shows_its_error(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main [role=alert]') && !document.querySelector('main [aria-busy=true]')",
            "the error to show",
        )
        .await?;
        let spinner_shown: bool = value(&session, SPINNER_SHOWN_SCRIPT).await?;
        ensure(!spinner_shown, || {
            "the spinner stayed over the error".to_owned()
        })
    })
}

const LOADING_FRAMES_SCRIPT: &str = "(async (milliseconds, start, title) => { const opacityOf = element => { let opacity = 1; for (let node = element; node && node !== document.documentElement; node = node.parentElement) { opacity *= Number(getComputedStyle(node).opacity); } return opacity; }; const frames = []; const started = performance.now(); eval(start); while (performance.now() - started < milliseconds) { await new Promise(resolve => requestAnimationFrame(resolve)); const spinners = [...document.querySelectorAll('main [data-waiting-spinner][aria-hidden=false]')]; const heading = [...document.querySelectorAll('main h1')].find(candidate => candidate.textContent.includes(title)); const body = document.querySelector('main tbody'); frames.push({ spinners: spinners.length, coverBackground: spinners.some(spinner => getComputedStyle(spinner).backgroundColor !== 'rgba(0, 0, 0, 0)'), heading: heading ? opacityOf(heading) : 0, rows: [...document.querySelectorAll('main tbody tr')].filter(row => !row.closest('[aria-busy=true]')).length, body: body ? Number(getComputedStyle(body).opacity) : 1 }); } return frames; })";
const DIMMED_OPACITY: f64 = 0.4;
const OPACITY_TOLERANCE: f64 = 0.02;
const QUICK_LOAD_WATCH_MILLISECONDS: u64 = 900;
const SLOW_LOAD_WATCH_MILLISECONDS: u64 = 2200;
const SPINNER_PLACEMENT_SCRIPT: &str = "(() => { const spinner = document.querySelector('main [data-waiting-spinner][aria-hidden=false]'); const area = spinner.closest('[data-arriving-page]').getBoundingClientRect(); const icon = spinner.querySelector('svg').getBoundingClientRect(); const top = Math.max(area.top, 0); const bottom = Math.min(area.bottom, window.innerHeight); return [icon.left + icon.width / 2, icon.top + icon.height / 2, area.left + area.width / 2, (top + bottom) / 2]; })()";

#[derive(serde::Deserialize)]
struct LoadingFrame {
    spinners: usize,
    #[serde(rename = "coverBackground")]
    cover_background: bool,
    heading: f64,
    rows: usize,
    body: f64,
}

async fn loading_frames(
    session: &PageSession,
    watch_milliseconds: u64,
    start: &str,
    title: &str,
) -> Result<Vec<LoadingFrame>, String> {
    value(
        session,
        &format!("{LOADING_FRAMES_SCRIPT}({watch_milliseconds}, {start:?}, {title:?})"),
    )
    .await
}

fn ensure_one_spinner_without_a_cover(frames: &[LoadingFrame]) -> CheckOutcome {
    let most_spinners = frames.iter().map(|frame| frame.spinners).max().unwrap_or(0);
    ensure(most_spinners <= 1, || {
        format!("{most_spinners} spinners showed at once")
    })?;
    ensure(!frames.iter().any(|frame| frame.cover_background), || {
        "a spinner covered the rows with a background".to_owned()
    })
}

fn ensure_dimmed_once(frames: &[LoadingFrame]) -> CheckOutcome {
    let darkest = frames.iter().map(|frame| frame.body).fold(1.0, f64::min);
    ensure(
        (darkest - DIMMED_OPACITY).abs() <= OPACITY_TOLERANCE,
        || format!("the rows dimmed to {darkest:.2}, not {DIMMED_OPACITY}"),
    )
}

fn arriving_page_shows_its_title_at_once(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let frames = loading_frames(
            &session,
            QUICK_LOAD_WATCH_MILLISECONDS,
            "document.querySelector('nav a[href=\"/quick-filters\"]').click()",
            "Quick Filters",
        )
        .await?;
        ensure_one_spinner_without_a_cover(&frames)?;
        ensure(
            frames
                .iter()
                .any(|frame| frame.rows == 0 && frame.heading > 1.0 - OPACITY_TOLERANCE),
            || "the title waited for the table's rows".to_owned(),
        )?;
        ensure(
            frames
                .last()
                .is_some_and(|frame| frame.rows > 0 && frame.heading > 1.0 - OPACITY_TOLERANCE),
            || "the page had not fully arrived".to_owned(),
        )
    })
}

fn quick_table_page_swaps_without_a_spinner(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let frames = loading_frames(
            &session,
            QUICK_LOAD_WATCH_MILLISECONDS,
            "[...document.querySelectorAll('main button')].find(button => button.getAttribute('aria-label') === 'Next Page').click()",
            "",
        )
        .await?;
        ensure(frames.iter().all(|frame| frame.spinners == 0), || {
            "a spinner showed for a load faster than the spinner delay".to_owned()
        })?;
        ensure_dimmed_once(&frames)?;
        ensure(
            frames
                .last()
                .is_some_and(|frame| (frame.body - 1.0).abs() <= OPACITY_TOLERANCE),
            || "the new rows were not shown at full strength".to_owned(),
        )
    })
}

fn slow_table_refresh_spins_over_dimmed_rows(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main tbody tr td')",
            "the stones to load",
        )
        .await?;
        let frames = loading_frames(
            &session,
            SLOW_LOAD_WATCH_MILLISECONDS,
            "[...document.querySelectorAll('main [role=switch]')].find(toggle => toggle.closest('label')?.textContent.includes('Load Slowly')).click()",
            "",
        )
        .await?;
        ensure(frames.iter().any(|frame| frame.spinners == 1), || {
            "no spinner showed during a slow refresh".to_owned()
        })?;
        ensure_one_spinner_without_a_cover(&frames)?;
        ensure_dimmed_once(&frames)?;
        ensure(
            frames
                .iter()
                .filter(|frame| frame.spinners == 1)
                .all(|frame| (frame.body - DIMMED_OPACITY).abs() <= OPACITY_TOLERANCE),
            || "the rows changed their dim while the spinner showed".to_owned(),
        )
    })
}

fn spinner_sits_in_the_middle_of_its_area(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main tbody tr td')",
            "the order to load",
        )
        .await?;
        click_button_named(&session, "Slow, 2s").await?;
        let followed: bool = value(
            &session,
            "(link => { link?.click(); return !!link; })(document.querySelector('main a[href=\"?order=1003\"]'))",
        )
        .await?;
        ensure(followed, || "no link opens order 1003".to_owned())?;
        wait_until(&session, SPINNER_SHOWN_SCRIPT, "the spinner to fade in").await?;
        let (icon_x, icon_y, area_x, area_y): (f64, f64, f64, f64) =
            value(&session, SPINNER_PLACEMENT_SCRIPT).await?;
        ensure_close(icon_x, area_x, "the spinner's horizontal centre")?;
        ensure_close(icon_y, area_y, "the spinner's vertical centre")
    })
}

fn opening_another_order_dims_the_old_one(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        wait_until(
            &session,
            "!!document.querySelector('main tbody tr td')",
            "the order to load",
        )
        .await?;
        click_button_named(&session, "Slow, 2s").await?;
        let followed: bool = value(
            &session,
            "(link => { link?.click(); return !!link; })(document.querySelector('main a[href=\"?order=1003\"]'))",
        )
        .await?;
        ensure(followed, || "no link opens order 1003".to_owned())?;
        wait_until(
            &session,
            "!!document.querySelector('main [data-page-state=held][inert]')",
            "the old order to dim and stop taking clicks",
        )
        .await?;
        wait_until(&session, SPINNER_SHOWN_SCRIPT, "the spinner to fade in").await?;
        let content_hidden: bool = value(
            &session,
            "!!document.querySelector('main [aria-busy=true]')",
        )
        .await?;
        ensure(content_hidden, || {
            "the old order stayed on screen while the next loaded".to_owned()
        })?;
        wait_until(
            &session,
            &format!("!({SPINNER_SHOWN_SCRIPT}) && document.querySelector('main dl')?.textContent.includes('Harbor Tile')"),
            "the next order to replace the spinner",
        )
        .await
    })
}

fn disclosure_opens_and_closes(session: Arc<PageSession>) -> RunningCheck {
    Box::pin(async move {
        let start: Vec<bool> = value(
            &session,
            "[...document.querySelectorAll('main details')].map(details => details.open)",
        )
        .await?;
        ensure(start == [true, false], || {
            format!("disclosures started as {start:?}")
        })?;
        click(&session, "main details:nth-of-type(2) summary").await?;
        let after: Vec<bool> = value(
            &session,
            "[...document.querySelectorAll('main details')].map(details => details.open)",
        )
        .await?;
        ensure(after == [true, true], || {
            format!("clicking the second summary gave {after:?}")
        })
    })
}

const fn viewport(width: ScreenWidth) -> Viewport {
    Viewport {
        width_pixels: width.width_pixels(),
        height_pixels: width.height_pixels(),
    }
}

fn script_for(key: CheckKey) -> fn(Arc<PageSession>) -> RunningCheck {
    match key {
        CheckKey::MenuOpensBelowItsTrigger => menu_opens_below_its_trigger,
        CheckKey::MenuFlipsAboveNearTheBottom => menu_flips_above_near_the_bottom,
        CheckKey::OutsideClickClosesAMenuWithoutNavigating => {
            outside_click_closes_a_menu_without_navigating
        }
        CheckKey::KeyboardOpensAndEscapeClosesAMenu => keyboard_opens_and_escape_closes_a_menu,
        CheckKey::DisabledMenuItemsAreReachableWithTheirReason => {
            disabled_menu_items_are_reachable_with_their_reason
        }
        CheckKey::PopoverOpensBelowAndEscapeReturnsFocus => {
            popover_opens_below_and_escape_returns_focus
        }
        CheckKey::ListboxMatchesItsTriggerAndChoosingClosesIt => {
            listbox_matches_its_trigger_and_choosing_closes_it
        }
        CheckKey::DialogIsModalAndEscapeReturnsFocus => dialog_is_modal_and_escape_returns_focus,
        CheckKey::PhoneDrawerIsBuiltOnlyWhileOpen => phone_drawer_is_built_only_while_open,
        CheckKey::FieldErrorWaitsUntilTheFieldIsLeft => field_error_waits_until_the_field_is_left,
        CheckKey::FieldValuesStayOnOneLine => field_values_stay_on_one_line,
        CheckKey::TableHeightFollowsItsRows => table_height_follows_its_rows,
        CheckKey::FilterMenuSlidesToItsValues => filter_menu_slides_to_its_values,
        CheckKey::ScrollShadowsFollowTheScroll => scroll_shadows_follow_the_scroll,
        CheckKey::PageTitlesLineUp => page_titles_line_up,
        CheckKey::ListTableKeepsItsPlaceWhileLoading => list_table_keeps_its_place_while_loading,
        CheckKey::ClientTableKeepsItsPlaceWhileLoading => {
            client_table_keeps_its_place_while_loading
        }
        CheckKey::EditingASectionKeepsItsSize => editing_a_section_keeps_its_size,
        CheckKey::SaveSlidesOutFromBehindCancel => save_slides_out_from_behind_cancel,
        CheckKey::SavedValuesTintAndRise => saved_values_tint_and_rise,
        CheckKey::EnterSavesASection => enter_saves_a_section,
        CheckKey::ViewTabsAreLinksToTheirViews => view_tabs_are_links_to_their_views,
        CheckKey::TextareaGrowsUpToItsMaximum => textarea_grows_up_to_its_maximum,
        CheckKey::DisclosureOpensAndCloses => disclosure_opens_and_closes,
        CheckKey::DialogClosesOnItsBackdropAndLeavesNothingBehind => {
            dialog_closes_on_its_backdrop_and_leaves_nothing_behind
        }
        CheckKey::ControlsWaitForHydration => controls_wait_for_hydration,
        CheckKey::TableSearchHighlightsItsMatches => table_search_highlights_its_matches,
        CheckKey::CollapsedNavigationStaysFindable => collapsed_navigation_stays_findable,
        CheckKey::SortingAClientTableReordersItsRows => sorting_a_client_table_reorders_its_rows,
        CheckKey::ClosingDisclosureMovesWhatFollowsInOneMotion => {
            closing_disclosure_moves_what_follows_in_one_motion
        }
        CheckKey::SortMenuOpensJustBelowTheHeaderRow => sort_menu_opens_just_below_the_header_row,
        CheckKey::SortMenuKeepsItsOwnLook => sort_menu_keeps_its_own_look,
        CheckKey::ChoosingAFilterLeavesTheSearchInPlace => {
            choosing_a_filter_leaves_the_search_in_place
        }
        CheckKey::AnotherFilterNeverShowsTheLastOnesValues => {
            another_filter_never_shows_the_last_ones_values
        }
        CheckKey::ArrivingFilterValuesTakeTheFocus => arriving_filter_values_take_the_focus,
        CheckKey::EditingRowControlsShareOneHeight => editing_row_controls_share_one_height,
        CheckKey::EditingALineKeepsItsHeight => editing_a_line_keeps_its_height,
        CheckKey::LineActionsStayInViewOnANarrowScreen => line_actions_stay_in_view,
        CheckKey::RowActionsFitTheirCell => row_actions_fit_their_cell,
        CheckKey::SaveAndCancelSplitFromTheLonePencil => save_and_cancel_split_from_the_pencil,
        CheckKey::FrozenEdgeShowsWhenTheTableScrolls => frozen_edge_shows_when_the_table_scrolls,
        CheckKey::FrozenEdgeHidesWhenTheTableFits => frozen_edge_hides_when_the_table_fits,
        CheckKey::LineIssuesClearTheScrollShadows => line_issues_clear_the_scroll_shadows,
        CheckKey::MoreEditsTheWholeLineInADialog => more_edits_the_whole_line_in_a_dialog,
        CheckKey::MoreMovesAnEditFromTheRowToTheDialog => {
            more_moves_an_edit_from_the_row_to_the_dialog
        }
        CheckKey::FillingTableEndsAtTheWindowBottom => filling_table_ends_at_the_window_bottom,
        CheckKey::FillingListTableSpansThePage => filling_list_table_spans_the_page,
        CheckKey::BusyButtonWidensSmoothly => busy_button_widens_smoothly,
        CheckKey::ExpandIndicatorsFollowTheirState => expand_indicators_follow_their_state,
        CheckKey::ButtonsStyleTheirIcons => buttons_style_their_icons,
        CheckKey::EditedRowLinesUpUnderItsHeaders => edited_row_lines_up_under_its_headers,
        CheckKey::PickingPausesWhileARowIsOpen => picking_pauses_while_a_row_is_open,
        CheckKey::EditingCommentsKeepsTheirBoxSize => editing_comments_keeps_their_box_size,
        CheckKey::ArrivingPageShowsItsTitleAtOnce => arriving_page_shows_its_title_at_once,
        CheckKey::QuickTablePageSwapsWithoutASpinner => quick_table_page_swaps_without_a_spinner,
        CheckKey::SlowTableRefreshSpinsOverDimmedRows => slow_table_refresh_spins_over_dimmed_rows,
        CheckKey::SpinnerSitsInTheMiddleOfItsArea => spinner_sits_in_the_middle_of_its_area,
        CheckKey::RemovalAsksFirstAndCancellingKeepsEditing => {
            removal_asks_first_and_cancelling_keeps_editing
        }
        CheckKey::OnlyChangedValuesLightUp => only_changed_values_light_up,
        CheckKey::OpeningAnotherOrderDimsTheOldOne => opening_another_order_dims_the_old_one,
        CheckKey::AMissingOrderShowsItsError => a_missing_order_shows_its_error,
    }
}

async fn run_check(browser: Arc<Browser>, job: Job, base_url: String) -> Result<String, String> {
    let Some(check) = CHECKS.get(job.index) else {
        return Err(format!("no check number {}", job.index));
    };
    let url = format!("{base_url}{}", check.path);
    let session = Arc::new(PageSession::open(&browser, &url, viewport(check.width)).await?);
    let outcome = match session.first_error() {
        Some(error) => Err(format!("the page failed to load: {error}")),
        None => tokio::time::timeout(
            std::time::Duration::from_secs(CHECK_TIMEOUT_SECONDS),
            script_for(check.key)(Arc::clone(&session)),
        )
        .await
        .unwrap_or_else(|_elapsed| {
            Err(format!(
                "the check did not finish within {CHECK_TIMEOUT_SECONDS} seconds"
            ))
        }),
    };
    let console = session.first_error();
    if let Ok(session) = Arc::try_unwrap(session) {
        session.close().await;
    }
    let outcome = outcome.and_then(|()| {
        console.map_or(Ok(()), |error| {
            Err(format!("the page logged an error: {error}"))
        })
    });
    Ok(match outcome {
        Ok(()) => format!("pass  {}", check.name),
        Err(reason) => format!("FAIL  {}: {reason}", check.name),
    })
}

async fn behaviour(base_url: String, chromium_path: String) -> Result<Vec<String>, String> {
    let options = LaunchOptions {
        chromium_path,
        window: BrowserWindow::Hidden,
    };
    let jobs = CHECKS
        .iter()
        .enumerate()
        .map(|(index, check)| Job {
            index,
            route: check.path,
            viewport: viewport(check.width),
        })
        .collect();
    run_jobs(&options, jobs, PARALLEL_BROWSERS, move |browser, job| {
        run_check(browser, job, base_url.clone())
    })
    .await
}

#[tokio::main]
async fn main() -> ExitCode {
    let Some(base_url) = std::env::args().nth(1) else {
        eprintln!("usage: behaviour <base url>");
        return ExitCode::FAILURE;
    };
    let Ok(chromium_path) = std::env::var(CHROMIUM_VARIABLE) else {
        eprintln!("{CHROMIUM_VARIABLE} is not set: run this inside the dev shell on Linux.");
        return ExitCode::FAILURE;
    };
    match behaviour(base_url.trim_end_matches('/').to_owned(), chromium_path).await {
        Ok(lines) => {
            for line in &lines {
                println!("{line}");
            }
            let failures = lines.iter().filter(|line| line.starts_with("FAIL")).count();
            println!(
                "{} of {} checks passed",
                lines.len().saturating_sub(failures),
                lines.len()
            );
            if failures == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

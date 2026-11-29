use leptos::prelude::*;

use crate::icons::{self, LucideGlyph};
use crate::tabs::{choice_href, selected_key, ChoiceTransition};
use crate::tooltip::Tooltip;

pub const MODE_PARAMETER: &str = "mode";

#[derive(Clone, Copy)]
pub struct PageMode {
    pub key: &'static str,
    pub label: &'static str,
    pub glyph: LucideGlyph,
}

impl PageMode {
    #[must_use]
    pub const fn new(key: &'static str, label: &'static str, glyph: LucideGlyph) -> Self {
        Self { key, label, glyph }
    }
}

#[must_use]
pub fn selected_mode(modes: &'static [PageMode]) -> Memo<&'static str> {
    selected_key(MODE_PARAMETER, modes.iter().map(|mode| mode.key).collect())
}

fn corner_class(index: usize, count: usize) -> &'static str {
    let is_first = index == 0;
    let is_last = index.saturating_add(1) == count;
    match (is_first, is_last) {
        (true, true) => "rounded-[0.3rem]",
        (true, false) => "rounded-l-[calc(var(--radius-lg)-1px)]",
        (false, true) => "rounded-r-[calc(var(--radius-lg)-1px)]",
        (false, false) => "",
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn ModeSwitch(
    modes: &'static [PageMode],
    #[prop(optional)] transition: Option<ChoiceTransition>,
) -> impl IntoView {
    let selected = selected_mode(modes);
    let default_key = modes.first().map_or("", |mode| mode.key);
    let href = choice_href(MODE_PARAMETER, default_key, transition);
    let count = modes.len();

    let segments = modes
        .iter()
        .enumerate()
        .map(|(index, mode)| {
            let PageMode { key, label, glyph } = *mode;
            let href = href.clone();
            let corners = corner_class(index, count);
            let is_selected = move || selected.get() == key;
            view! {
                <Tooltip label=label>
                    <a
                        href=move || href(key)
                        data-noscroll=""
                        aria-label=label
                        aria-current=move || is_selected().then_some("true")
                        class=move || {
                            let tone = if is_selected() {
                                "bg-gray-100 text-gray-900"
                            } else {
                                "bg-surface text-gray-500 hover:bg-gray-50 hover:text-gray-900"
                            };
                            format!(
                                "inline-flex size-[2.125rem] cursor-pointer items-center justify-center transition-colors focus-ring-inset {corners} {tone}",
                            )
                        }
                    >
                        {icons::icon(glyph, icons::IconSize::Standard)}
                    </a>
                </Tooltip>
            }
        })
        .collect_view();

    view! {
        <div class="inline-flex rounded-lg border divide-x shadow-sm divide-control-edge border-control-edge">
            {segments}
        </div>
    }
    .into_any()
}

use std::collections::BTreeSet;

use design_system::icons::{self, LucideGlyph};
use design_system::layout_motion::animate_height_changes;
use design_system::{
    button_class, ButtonSize, ButtonTone, ContentPage, MultiSelectList, MultiSelectOption, Popover,
    PopoverContent, PopoverTrigger, Switch,
};
use leptos::html::Div;
use leptos::prelude::*;

use super::section;

const MENU_ITEMS: [(LucideGlyph, &str); 4] = [
    (LucideGlyph::ArrowUp, "Sort Ascending"),
    (LucideGlyph::ArrowDown, "Sort Descending"),
    (LucideGlyph::ListFilter, "Filter by Value"),
    (LucideGlyph::EyeOff, "Hide Column"),
];
const FINISHES: [(&str, u64); 8] = [
    ("Polished", 412),
    ("Honed", 268),
    ("Brushed", 131),
    ("Flamed", 97),
    ("Leathered", 64),
    ("Sandblasted", 38),
    ("Tumbled", 21),
    ("Bush-Hammered", 9),
];
const FEW_FINISHES: usize = 2;
const LOADING_ROW_LABEL_WIDTHS: [&str; 4] = ["w-28", "w-20", "w-32", "w-24"];
const LOAD_DELAY_MILLISECONDS: u64 = 700;
const POPOVER_GAP_PIXELS: u32 = 6;

#[derive(Clone, Copy)]
struct OpeningMotion {
    key: &'static str,
    title: &'static str,
    description: &'static str,
    class: &'static str,
}

const OPENING_MOTIONS: [OpeningMotion; 7] = [
    OpeningMotion {
        key: "previous",
        title: "Fade and Slide (Previous)",
        description: "Fades in and slides down 4px over 150ms, and leaves the same way.",
        class: "opacity-0 open:opacity-100 starting:open:opacity-0 -translate-y-1 open:translate-y-0 starting:open:-translate-y-1 transition-[opacity,translate,display,overlay] transition-discrete duration-150 ease-out motion-reduce:transition-none",
    },
    OpeningMotion {
        key: "grow",
        title: "Grow From the Trigger",
        description: "Scales up from the trigger's corner as it fades in, over 200ms. Closes faster, in 120ms.",
        class: "origin-top-left opacity-0 scale-95 -translate-y-1 open:opacity-100 open:scale-100 open:translate-y-0 starting:open:opacity-0 starting:open:scale-95 starting:open:-translate-y-1 transition-[opacity,scale,translate,display,overlay] transition-discrete duration-[120ms] ease-in open:duration-200 open:ease-out motion-reduce:transition-none",
    },
    OpeningMotion {
        key: "spring",
        title: "Spring",
        description: "Grows from the trigger on a spring curve written with linear(), which overshoots by 4% and settles. Closes in 120ms.",
        class: "origin-top-left opacity-0 scale-90 -translate-y-1 open:opacity-100 open:scale-100 open:translate-y-0 starting:open:opacity-0 starting:open:scale-90 starting:open:-translate-y-1 transition-[opacity,scale,translate,display,overlay] transition-discrete duration-[120ms] ease-in open:duration-[450ms] open:ease-spring motion-reduce:transition-none",
    },
    OpeningMotion {
        key: "unroll",
        title: "Unroll",
        description: "Opens from no height to its own height, which interpolate-size makes animatable. Nothing scales, so the text stays crisp. Only Chromium animates the height; other browsers just fade.",
        class: "h-0 open:h-auto starting:open:h-0 overflow-hidden opacity-0 open:opacity-100 starting:open:opacity-0 transition-[height,opacity,display,overlay] transition-discrete duration-[120ms] ease-in open:duration-[250ms] open:ease-[cubic-bezier(0.2,0,0,1)] motion-reduce:transition-none",
    },
    OpeningMotion {
        key: "clip",
        title: "Clip Reveal",
        description: "Wipes down from its top edge with clip-path, like a blind. Nothing moves or scales, so it feels anchored.",
        class: "[clip-path:inset(0_0_100%_0)] open:[clip-path:inset(-1rem)] starting:open:[clip-path:inset(0_0_100%_0)] opacity-0 open:opacity-100 starting:open:opacity-0 transition-[clip-path,opacity,display,overlay] transition-discrete duration-[120ms] ease-in open:duration-[250ms] open:ease-[cubic-bezier(0.2,0,0,1)] motion-reduce:transition-none",
    },
    OpeningMotion {
        key: "appear",
        title: "Appear, Then Fade",
        description: "Shows at once and only fades on the way out, the way macOS menus behave. Feels fastest, because nothing stands between the click and the menu.",
        class: "opacity-0 open:opacity-100 transition-[opacity,display,overlay] transition-discrete duration-200 ease-out open:duration-0 motion-reduce:transition-none",
    },
    OpeningMotion {
        key: "focus",
        title: "Focus In",
        description: "Fades in from a slight blur, as if coming into focus. Soft, though a blur on a large panel can drop frames on slow machines.",
        class: "[filter:blur(4px)] open:[filter:blur(0)] starting:open:[filter:blur(4px)] opacity-0 open:opacity-100 starting:open:opacity-0 transition-[filter,opacity,display,overlay] transition-discrete duration-[120ms] ease-in open:duration-[250ms] open:ease-out motion-reduce:transition-none",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum HeightMotion {
    Snaps,
    Slides,
}

impl HeightMotion {
    const ALL: [Self; 2] = [Self::Snaps, Self::Slides];

    const fn title(self) -> &'static str {
        match self {
            Self::Snaps => "Snaps (Current)",
            Self::Slides => "Slides",
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Snaps => "The menu jumps to its new height when the values arrive.",
            Self::Slides => "The way tables slide today: a ResizeObserver measures the new height after layout, pins the old one before paint, and animates between the two in pixels. Works in every browser.",
        }
    }
}

fn trigger_class() -> String {
    button_class(ButtonTone::Secondary, ButtonSize::Standard)
}

fn menu_items() -> AnyView {
    let items = MENU_ITEMS
        .iter()
        .map(|(glyph, label)| {
            view! {
                <button
                    type="button"
                    class="flex gap-2 items-center py-1.5 px-3 w-full text-left text-gray-700 rounded-lg hover:text-gray-900 hover:bg-gray-100 focus:outline-none"
                >
                    {icons::icon(*glyph, "h-4 w-4 shrink-0 text-gray-400")}
                    {*label}
                </button>
            }
        })
        .collect_view();
    view! { <div class="p-1">{items}</div> }.into_any()
}

fn motion_card(title: &'static str, description: &'static str, demo: AnyView) -> AnyView {
    view! {
        <div class="flex flex-col gap-3 p-4 rounded-xl border border-edge">
            <div class="space-y-1">
                <h3 class="text-sm font-medium text-gray-900">{title}</h3>
                <p class="text-xs text-gray-500">{description}</p>
            </div>
            <div class="mt-auto">{demo}</div>
        </div>
    }
    .into_any()
}

fn current_menu() -> AnyView {
    view! {
        <Popover>
            <PopoverTrigger class=trigger_class()>"Sort"</PopoverTrigger>
            <PopoverContent class="w-48" unpadded=true>
                {menu_items}
            </PopoverContent>
        </Popover>
    }
    .into_any()
}

fn variant_menu(motion: OpeningMotion) -> AnyView {
    let panel_id = format!("menu-motion-{}", motion.key);
    let anchor_name = format!("--menu-motion-{}", motion.key);
    view! {
        <button
            type="button"
            class=trigger_class()
            popovertarget=panel_id.clone()
            style=format!("anchor-name: {anchor_name}")
        >
            "Sort"
        </button>
        <div
            id=panel_id
            popover="auto"
            data-popover-panel="below-start"
            style=format!("position-anchor: {anchor_name}; --popover-gap: {POPOVER_GAP_PIXELS}px")
            class=format!(
                "w-48 max-w-[calc(100vw-1rem)] rounded-xl border border-edge bg-surface text-left text-sm font-normal text-gray-900 shadow-lg focus:outline-none {}",
                motion.class,
            )
        >
            {menu_items()}
        </div>
    }
    .into_any()
}

fn opening_motions() -> AnyView {
    let current = motion_card(
        "Fold Down (Current)",
        "Tips down from the trigger's edge in 3D over 300ms, and folds back in 120ms. A menu that opens above its trigger hinges on its bottom edge instead.",
        current_menu(),
    );
    let variants = OPENING_MOTIONS
        .iter()
        .map(|motion| motion_card(motion.title, motion.description, variant_menu(*motion)))
        .collect_view();
    view! { <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">{current} {variants}</div> }
        .into_any()
}

fn finish_options(many: bool) -> Vec<MultiSelectOption> {
    let count = if many { FINISHES.len() } else { FEW_FINISHES };
    FINISHES
        .iter()
        .take(count)
        .map(|(finish, row_count)| MultiSelectOption {
            value: (*finish).to_owned(),
            label: (*finish).to_owned(),
            row_count: Some(*row_count),
        })
        .collect()
}

fn loading_rows() -> AnyView {
    let rows = LOADING_ROW_LABEL_WIDTHS
        .iter()
        .map(|label_width| {
            view! {
                <div class="flex gap-2 items-center py-1.5 px-3">
                    <span class="bg-gray-100 rounded size-4 shrink-0"></span>
                    <span class="flex-1 h-lh">
                        <span class=format!(
                            "inline-block h-[0.6lh] align-middle rounded-sm bg-linear-to-r from-gray-100 via-gray-200 to-gray-100 bg-size-[200%_100%] motion-safe:animate-shimmer {label_width}",
                        )></span>
                    </span>
                </div>
            }
        })
        .collect_view();
    view! { <div class="p-1.5 text-sm">{rows}</div> }.into_any()
}

fn arriving_values(motion: HeightMotion, many: bool) -> AnyView {
    let wrapper = NodeRef::<Div>::new();
    let options: RwSignal<Option<Vec<MultiSelectOption>>> = RwSignal::new(None);
    let selected = RwSignal::new(BTreeSet::new());
    if motion == HeightMotion::Slides {
        animate_height_changes(wrapper);
    }
    set_timeout(
        move || {
            let _ = options.try_set(Some(finish_options(many)));
        },
        std::time::Duration::from_millis(LOAD_DELAY_MILLISECONDS),
    );
    let on_toggle = Callback::new(move |value: String| {
        selected.update(|chosen: &mut BTreeSet<String>| {
            if !chosen.remove(&value) {
                chosen.insert(value);
            }
        });
    });
    let body = move || match options.get() {
        None => loading_rows(),
        Some(values) => view! {
            <MultiSelectList
                options=Signal::stored(values)
                selected=selected
                on_toggle=on_toggle
                label="Finish"
            />
        }
        .into_any(),
    };
    view! { <div node_ref=wrapper>{body}</div> }.into_any()
}

fn arriving_values_menu(motion: HeightMotion, many: RwSignal<bool>) -> AnyView {
    view! {
        <Popover>
            <PopoverTrigger class=trigger_class()>
                "Finish" {icons::contained(LucideGlyph::ChevronDown)}
            </PopoverTrigger>
            <PopoverContent class="w-64" unpadded=true>
                {move || arriving_values(motion, many.get_untracked())}
            </PopoverContent>
        </Popover>
    }
    .into_any()
}

fn height_motions() -> AnyView {
    let many = RwSignal::new(true);
    let cards = HeightMotion::ALL
        .iter()
        .map(|motion| {
            motion_card(
                motion.title(),
                motion.description(),
                arriving_values_menu(*motion, many),
            )
        })
        .collect_view();
    view! {
        <div class="space-y-4">
            <Switch
                checked=many
                on_toggle=Callback::new(move |()| many.update(|many| *many = !*many))
                label="Many Values"
            />
            <div class="grid gap-4 sm:grid-cols-2">{cards}</div>
        </div>
    }
    .into_any()
}

pub(crate) fn menu_motion_page() -> AnyView {
    view! {
        <ContentPage
            title="Menu Motion"
            description="Ways a menu could open, close and change height, side by side. Chrome's Animations panel in DevTools can slow them down to compare."
        >
            <div class="space-y-8">
                {section("Opening and Closing", opening_motions())}
                {section("Values Arriving While Open", height_motions())}
            </div>
        </ContentPage>
    }
    .into_any()
}

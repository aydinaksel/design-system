use design_system::{
    ArrivingWords, Button, ButtonTone, HoverLink, LinkHover, LinkList, ListLink, Magnetic,
    MenuPresentation, ParallaxFrame, RisingLines, SiteMenu, SmoothScrolling,
};
use leptos::prelude::*;

use crate::pages::section;

struct Curve {
    name: &'static str,
    ease_class: &'static str,
    use_for: &'static str,
}

const CURVES: [Curve; 7] = [
    Curve {
        name: "Fade",
        ease_class: "ease-fade",
        use_for: "Opacity and colour crossfades.",
    },
    Curve {
        name: "Arrive",
        ease_class: "ease-arrive",
        use_for: "Something entering the page.",
    },
    Curve {
        name: "Answer",
        ease_class: "ease-answer",
        use_for: "A quick reply to a press or a close.",
    },
    Curve {
        name: "Settle",
        ease_class: "ease-settle",
        use_for: "Layout changing size or place.",
    },
    Curve {
        name: "Sweep",
        ease_class: "ease-sweep",
        use_for: "Long reveals where most of the travel happens at once.",
    },
    Curve {
        name: "Spring",
        ease_class: "ease-spring",
        use_for: "Panels and pills that land with a small bounce.",
    },
    Curve {
        name: "Spring Firm",
        ease_class: "ease-spring-firm",
        use_for: "Indicators that move between rows.",
    },
];

const STONES: [(&str, &str); 4] = [
    ("Travertine", "Honed, from Denizli"),
    ("Limestone", "Tumbled, from Burdur"),
    ("Marble", "Polished, from Afyon"),
    ("Basalt", "Flamed, from Diyarbakır"),
];

const SCROLL_CARDS: [&str; 5] = ["Quarried", "Cut to Slab", "Finished", "Crated", "Delivered"];

const READING_PARAGRAPHS: [&str; 8] = [
    "Every block arrives from the quarry with a number painted on its face, and that number follows each slab cut from it until the stone is fixed in place.",
    "Slabs from one block share their veining, so a wall laid in the order they were cut reads as one continuous surface rather than a patchwork.",
    "Honing leaves a matt face that hides scratches, which is why it suits floors that take heavy traffic, such as hotel lobbies and shop entrances.",
    "Polishing closes the surface and deepens the colour, but it shows every mark, so it belongs on walls, counters and furniture.",
    "Travertine is filled before it is honed, with a resin or cement tinted to match, because its natural holes would otherwise collect dirt.",
    "A crate holds slabs on edge, faces together with foam between them, and is braced so nothing shifts when a forklift lifts it.",
    "On site, slabs are checked against the cutting list before any are fixed, since a slab out of order breaks the run of veining.",
    "The last slab fixed is photographed with its block number, so a replacement can be cut from the same block years later.",
];

pub(crate) fn easing() -> AnyView {
    let moved = RwSignal::new(false);
    let rows = CURVES
        .iter()
        .map(|curve| {
            view! {
                <div class="grid gap-y-2 gap-x-6 items-center sm:grid-cols-[10rem_1fr]">
                    <div>
                        <p class="text-sm font-medium text-gray-900">{curve.name}</p>
                        <p class="text-xs text-gray-500">{curve.use_for}</p>
                    </div>
                    <div class="relative h-3 bg-gray-100 rounded-full">
                        <span class=format!(
                            "absolute top-0 left-0 rounded-full size-3 bg-gray-900 transition-[left,translate] duration-1000 group-data-moved:left-full group-data-moved:-translate-x-full motion-reduce:transition-none {}",
                            curve.ease_class,
                        )></span>
                    </div>
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="space-y-6 group" data-moved=move || moved.get().then_some("")>
            <Button on_click=Callback::new(move |_| {
                moved.update(|moved| *moved = !*moved);
            })>"Play"</Button>
            <div class="space-y-5">{rows}</div>
        </div>
    }
    .into_any()
}

fn arrivals() -> AnyView {
    let headline = "Stone chosen by the block, cut in order, fixed as one surface.";
    let word_count = headline.split_whitespace().count();
    let cards = STONES
        .iter()
        .enumerate()
        .map(|(position, (name, detail))| {
            let order = word_count.saturating_add(position);
            view! {
                <div
                    class="p-4 rounded-xl border arrive border-edge"
                    style=format!("--arrival-order: {order}")
                >
                    <p class="text-sm font-medium text-gray-900">{*name}</p>
                    <p class="text-xs text-gray-500">{*detail}</p>
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="space-y-8">
            <h2 class="max-w-xl text-3xl font-medium tracking-tight text-gray-900 text-balance">
                <ArrivingWords text=headline />
            </h2>
            <div class="grid grid-cols-2 gap-4 sm:grid-cols-4">{cards}</div>
        </div>
    }
    .into_any()
}

const RISING_HEADLINE: [&str; 3] = ["Stone chosen", "by the block,", "fixed as one."];

fn rising_lines() -> AnyView {
    let lines = RISING_HEADLINE
        .iter()
        .map(|line| (*line).to_owned())
        .collect();
    view! {
        <div class="font-serif text-6xl font-light tracking-tight text-gray-900 leading-[0.95]">
            <RisingLines lines=lines />
        </div>
    }
    .into_any()
}

pub(crate) fn entrances() -> AnyView {
    let showing = RwSignal::new(0_u32);
    let rising = RwSignal::new(0_u32);
    let scroll_cards = SCROLL_CARDS
        .iter()
        .map(|step| {
            view! {
                <div class="p-6 text-lg font-medium tracking-tight text-gray-900 rounded-xl border arrive-on-scroll border-edge">
                    {*step}
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="space-y-10">
            {section(
                "On Arrival",
                view! {
                    <div class="space-y-6">
                        <Button
                            tone=ButtonTone::Secondary
                            on_click=Callback::new(move |_| {
                                showing.update(|count| *count = count.wrapping_add(1));
                            })
                        >
                            "Replay"
                        </Button>
                        {move || {
                            showing.track();
                            arrivals()
                        }}
                    </div>
                }
                    .into_any(),
            )}
            {section(
                "Rising Lines",
                view! {
                    <div class="space-y-6">
                        <p class="text-sm text-gray-600">
                            "Capsul's headings. Each line rises out of a mask, tilting back from below, once it scrolls into view."
                        </p>
                        <Button
                            tone=ButtonTone::Secondary
                            on_click=Callback::new(move |_| {
                                rising.update(|count| *count = count.wrapping_add(1));
                            })
                        >
                            "Replay"
                        </Button>
                        {move || {
                            rising.track();
                            rising_lines()
                        }}
                    </div>
                }
                    .into_any(),
            )}
            {section(
                "On Scroll",
                view! {
                    <div class="space-y-4">
                        <p class="text-sm text-gray-600">
                            "Each card sharpens into place as it scrolls into view. Browsers without scroll-driven animations show the cards as they are."
                        </p>
                        <div class="space-y-24">{scroll_cards}</div>
                    </div>
                }
                    .into_any(),
            )}
        </div>
    }
    .into_any()
}

pub(crate) fn magnetic() -> AnyView {
    view! {
        <div class="flex flex-wrap gap-10 items-center p-6">
            <Magnetic>
                <Button>"View Projects"</Button>
            </Magnetic>
            <Magnetic>
                <Button tone=ButtonTone::Secondary>"Get in Touch"</Button>
            </Magnetic>
            <Magnetic>
                <span class="flex items-center px-5 h-11 text-sm font-medium text-gray-900 bg-gray-100 rounded-full">
                    "Approach"
                </span>
            </Magnetic>
        </div>
    }
    .into_any()
}

pub(crate) fn scrolling() -> AnyView {
    let paragraphs = READING_PARAGRAPHS
        .iter()
        .chain(READING_PARAGRAPHS.iter())
        .map(|paragraph| {
            view! { <p class="text-xl tracking-tight text-gray-900 soften-near-bottom">{*paragraph}</p> }
        })
        .collect_view();
    view! {
        <SmoothScrolling />
        <div class="space-y-8 max-w-xl">
            <p class="text-sm text-gray-600">
                "While this page is open, a mouse wheel glides the page instead of stepping it, and text softens and fades as it nears the bottom of the window. Keyboards, links and the scrollbar scroll as they always do."
            </p>
            {paragraphs}
        </div>
    }
    .into_any()
}

struct HoverChoice {
    name: &'static str,
    found_on: &'static str,
    hover: LinkHover,
}

const HOVER_CHOICES: [HoverChoice; 3] = [
    HoverChoice {
        name: "Underline Sweep",
        found_on: "McAlpine's footer links. The line draws in from the left and leaves to the right.",
        hover: LinkHover::UnderlineSweep,
    },
    HoverChoice {
        name: "Underline Draw",
        found_on: "Capsul's list rows. A faint line sits underneath and a solid one draws across it slowly.",
        hover: LinkHover::UnderlineDraw,
    },
    HoverChoice {
        name: "Letter Roll",
        found_on: "Capsul's Menu and Contact links. Each letter rolls up and is replaced, one after another.",
        hover: LinkHover::LetterRoll,
    },
];

const FOOTER_LINKS: [&str; 3] = ["Instagram", "Facebook", "Pinterest"];

const MENU_LINKS: [&str; 6] = [
    "Projects",
    "Philosophy",
    "Team",
    "Books and Press",
    "Furniture Lines",
    "Contact",
];

const DARK_PANEL_CLASS: &str = "p-8 rounded-xl text-white bg-[#3d3c44]";
const MENU_TEXT_CLASS: &str = "font-serif text-5xl font-light tracking-tight leading-[1.1]";

fn menu_links() -> Vec<ListLink> {
    MENU_LINKS
        .iter()
        .enumerate()
        .map(|(position, label)| ListLink {
            label: (*label).to_owned(),
            href: "#".to_owned(),
            current: position == 0,
        })
        .collect()
}

fn hover_choice(choice: &HoverChoice) -> AnyView {
    let hover = choice.hover;
    let footer_links = FOOTER_LINKS
        .iter()
        .map(|label| view! { <HoverLink href="#" label=*label hover=hover /> })
        .collect_view();
    section(
        choice.name,
        view! {
            <div class="space-y-4">
                <p class="text-sm text-gray-600">{choice.found_on}</p>
                <div class="grid gap-4 sm:grid-cols-2">
                    <div class="flex flex-wrap gap-6 items-end p-8 text-sm text-gray-900 rounded-xl border border-edge">
                        {footer_links}
                    </div>
                    <div class=DARK_PANEL_CLASS>
                        <span class=MENU_TEXT_CLASS>
                            <HoverLink href="#" label="Contact" hover=hover />
                        </span>
                    </div>
                </div>
            </div>
        }
            .into_any(),
    )
}

pub(crate) fn link_hovers() -> AnyView {
    let choices = HOVER_CHOICES.iter().map(hover_choice).collect_view();
    view! {
        <div class="space-y-10">
            {choices}
            {section(
                "Dim the Others",
                view! {
                    <div class="space-y-4">
                        <p class="text-sm text-gray-600">
                            "McAlpine's and Capsul's menus. Pointing at one link fades the rest, so the one you are on stands out."
                        </p>
                        <div class=DARK_PANEL_CLASS>
                            <div class=MENU_TEXT_CLASS>
                                <LinkList links=menu_links() hover=LinkHover::Plain />
                            </div>
                        </div>
                    </div>
                }
                    .into_any(),
            )}
            {section(
                "Dim the Others With a Marker",
                view! {
                    <div class="space-y-4">
                        <p class="text-sm text-gray-600">
                            "McAlpine's menu. A thin line grows out from the middle of the list to whichever link you point at, and returns to the middle when you move away. A dim line marks where it travels."
                        </p>
                        <div class=DARK_PANEL_CLASS>
                            <div class=MENU_TEXT_CLASS>
                                <LinkList links=menu_links() hover=LinkHover::Plain marker=true />
                            </div>
                        </div>
                    </div>
                }
                    .into_any(),
            )}
        </div>
    }
    .into_any()
}

const PARALLAX_FRAMES: [(&str, &str); 4] = [
    (
        "Travertine",
        "bg-[repeating-linear-gradient(0deg,#e9e2d0_0_24px,#d8cdb4_24px_48px)]",
    ),
    (
        "Basalt",
        "bg-[repeating-linear-gradient(0deg,#3b3b3b_0_24px,#505050_24px_48px)]",
    ),
    (
        "Slate",
        "bg-[repeating-linear-gradient(0deg,#8a9a7b_0_24px,#75866a_24px_48px)]",
    ),
    (
        "Limestone",
        "bg-[repeating-linear-gradient(0deg,#d8c3a5_0_24px,#c6ae8c_24px_48px)]",
    ),
];

pub(crate) fn parallax() -> AnyView {
    let frames = PARALLAX_FRAMES
        .iter()
        .map(|(name, pattern)| {
            view! {
                <figure class="space-y-3">
                    <ParallaxFrame class="h-80 rounded-xl">
                        <div class=format!("size-full {pattern}")></div>
                    </ParallaxFrame>
                    <figcaption class="text-sm text-gray-600">{*name}</figcaption>
                </figure>
            }
        })
        .collect_view();
    view! {
        <div class="space-y-24 max-w-3xl">
            <p class="text-sm text-gray-600">
                "McAlpine's image parallax, done in CSS. Each picture drifts against its frame as you scroll and is scaled up so its edges never show. Firefox and reduced motion show the pictures still."
            </p>
            {frames}
        </div>
    }
    .into_any()
}

fn menu_example(presentation: MenuPresentation, bar_class: &'static str) -> AnyView {
    view! {
        <div class=bar_class>
            <SiteMenu links=menu_links() presentation=presentation note="25 Broadway, New York" />
            <span class="font-serif text-xl">"Chichek"</span>
        </div>
    }
    .into_any()
}

pub(crate) fn site_menus() -> AnyView {
    view! {
        <div class="space-y-10">
            {section(
                "Drawer",
                view! {
                    <div class="space-y-4">
                        <p class="text-sm text-gray-600">
                            "McAlpine's menu. A panel slides in from the left, the links follow one after another, and the marker follows your pointer."
                        </p>
                        {menu_example(
                            MenuPresentation::Drawer,
                            "flex justify-between items-center py-4 px-6 rounded-xl text-gray-900 bg-gray-50",
                        )}
                    </div>
                }
                    .into_any(),
            )}
            {section(
                "Takeover",
                view! {
                    <div class="space-y-4">
                        <p class="text-sm text-gray-600">
                            "Capsul's menu. The screen fills with deep blue, numbered links rise and tilt into place in two columns, and the second column is drawn in outline."
                        </p>
                        {menu_example(
                            MenuPresentation::Takeover,
                            "flex justify-between items-center py-4 px-6 rounded-xl text-white bg-[#0a1b37]",
                        )}
                    </div>
                }
                    .into_any(),
            )}
        </div>
    }
    .into_any()
}

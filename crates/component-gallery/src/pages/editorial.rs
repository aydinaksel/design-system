use design_system::{
    EditorialLink, HighlightedText, ListLink, MenuPresentation, ProjectList, ProjectRow,
    ProjectThumbnail, SiteMenu, StoryBlock, TextMedia, VideoHero, Widening, WideningFrame,
};
use leptos::prelude::*;

use crate::fake_data::swatch;

const HERO_VIDEO: &str = "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4";
const HERO_POSTER_COLOUR: &str = "3b3b3b";
const PAGE_GUTTER_CLASS: &str = "px-5 lg:px-10";

const PROJECTS: [(&str, [&str; 4]); 6] = [
    ("Travertine", ["e9e2d0", "d8cdb4", "c9b99a", "e9e2d0"]),
    ("Basalt", ["3b3b3b", "505050", "2a2a2a", "636363"]),
    ("Calacatta", ["f2efe9", "e3ded3", "d4cdbf", "f2efe9"]),
    ("Green Slate", ["8a9a7b", "75866a", "9aab8b", "687a5d"]),
    ("Limestone", ["d8c3a5", "c6ae8c", "e4d3b9", "b89f7d"]),
    ("Onyx", ["c8b28a", "b39a6e", "d9c7a3", "a48b60"]),
];

const TEXT_MEDIA_PARAGRAPHS: [&str; 2] = [
    "Every slab is chosen by hand at the quarry, where the light shows the veining as it will look once it is laid. We follow a block from the face it was cut from to the room it is fixed in.",
    "Warm travertines, cool marbles and quiet limestones, finished by people who have worked stone for three generations. The result is a surface that feels calm yet expressive, minimal yet welcoming.",
];

fn projects() -> Vec<ProjectRow> {
    PROJECTS
        .iter()
        .map(|(title, colours)| ProjectRow {
            title: (*title).to_owned(),
            href: "#".to_owned(),
            thumbnails: colours
                .iter()
                .map(|colour| ProjectThumbnail {
                    url: swatch(colour).display_url,
                    description: format!("{title} sample"),
                })
                .collect(),
        })
        .collect()
}

fn stone_panel(colour: &str) -> AnyView {
    view! { <img src=swatch(colour).display_url alt="" class="object-cover size-full" /> }
        .into_any()
}

const SITE_LINKS: [(&str, &str); 4] = [
    ("Gallery", "/"),
    ("Editorial Page", "/editorial-page"),
    ("Site Menus", "/site-menus"),
    ("Link Hovers", "/link-hovers"),
];

fn site_links() -> Vec<ListLink> {
    SITE_LINKS
        .iter()
        .map(|(label, href)| ListLink {
            label: (*label).to_owned(),
            href: (*href).to_owned(),
            current: *href == "/editorial-page",
        })
        .collect()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn EditorialPage() -> impl IntoView {
    view! {
        <header class="flex fixed inset-x-0 top-0 z-30 justify-between items-center py-5 px-5 text-white lg:px-10 mix-blend-difference">
            <SiteMenu
                links=site_links()
                presentation=MenuPresentation::Drawer
                note="Every block chosen by hand."
            />
            <span class="text-lg font-bold font-wordmark">"Chichek"</span>
        </header>
        <main>{editorial_page()}</main>
    }
    .into_any()
}

fn editorial_page() -> AnyView {
    let about = EditorialLink {
        label: "About the Studio".to_owned(),
        href: "#".to_owned(),
    };
    let discover = EditorialLink {
        label: "Discover More".to_owned(),
        href: "#".to_owned(),
    };
    let paragraphs = TEXT_MEDIA_PARAGRAPHS
        .iter()
        .map(|paragraph| (*paragraph).to_owned())
        .collect();
    view! {
        <div class="text-gray-900 bg-white">
            <VideoHero
                video=HERO_VIDEO
                poster=swatch(HERO_POSTER_COLOUR).display_url
                title="Chichek"
                stays_behind=true
            />
            <div class=format!("relative z-10 bg-white {PAGE_GUTTER_CLASS}")>
                <HighlightedText
                    heading="Welcome to Chichek"
                    statement="Natural stone chosen by the block, cut in order and fixed as one surface, for homes that feel like how we feel inside."
                    link=about
                />
                <WideningFrame class="h-[70vh]">{stone_panel("c9b99a")}</WideningFrame>
                <StoryBlock
                    heading="Our story."
                    statement="Stone is the oldest material we build with, and the only one that gets better with age."
                    opening="Every block arrives from the quarry with a number painted on its face, and that number follows each slab cut from it until the stone is fixed in place."
                    left="Slabs from one block share their veining, so a wall laid in the order they were cut reads as one continuous surface rather than a patchwork."
                    right="Honing leaves a matt face that hides scratches, which is why it suits floors that take heavy traffic, such as hotel lobbies and shop entrances."
                >
                    <div class="w-full aspect-3/4">{stone_panel("8a9a7b")}</div>
                </StoryBlock>
                <section class="py-16">
                    <h2 class="mb-10 text-editorial">"Projects"</h2>
                    <ProjectList rows=projects() />
                </section>
                <WideningFrame widening=Widening::OnArrivalThenNarrowing class="h-[60vh]">
                    {stone_panel("3b3b3b")}
                </WideningFrame>
                <TextMedia
                    tagline="Chosen by hand.\nLaid by heart."
                    paragraphs=paragraphs
                    link=discover
                >
                    {stone_panel("d8c3a5")}
                </TextMedia>
            </div>
        </div>
    }
    .into_any()
}

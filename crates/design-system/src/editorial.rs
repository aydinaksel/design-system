use leptos::prelude::*;

use crate::link_hover::{HoverLink, LinkHover};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorialLink {
    pub label: String,
    pub href: String,
}

fn editorial_link(link: Option<EditorialLink>) -> Option<AnyView> {
    link.map(|link| {
        view! {
            <span class="text-editorial">
                <HoverLink href=link.href label=link.label hover=LinkHover::UnderlineDraw />
            </span>
        }
        .into_any()
    })
}

#[component]
pub fn HighlightedText(
    #[prop(into)] heading: String,
    #[prop(into)] statement: String,
    #[prop(optional)] link: Option<EditorialLink>,
) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-14 py-10 lg:py-16">
            <div class="flex flex-col gap-10">
                <h2 class="text-editorial">{heading}</h2>
                <p class="w-full font-light lg:w-11/12 text-statement font-display lg:text-headline lg:leading-[1.05]">
                    {statement}
                </p>
            </div>
            {editorial_link(link)}
        </section>
    }
    .into_any()
}

#[component]
pub fn StoryBlock(
    #[prop(into)] heading: String,
    #[prop(into)] statement: String,
    #[prop(into)] opening: String,
    #[prop(into)] left: String,
    #[prop(into)] right: String,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="py-24 lg:py-40">
            <div class="grid gap-8 md:grid-cols-2 md:gap-x-6">
                <h2 class="font-light text-statement font-display max-w-[23.75rem]">{heading}</h2>
                <p class="font-light text-statement font-display max-w-[23.75rem]">{statement}</p>
            </div>
            <div class="grid gap-y-8 mt-16 md:grid-cols-2 md:gap-x-6 lg:grid-cols-4 lg:mt-32 lg:grid-rows-[1fr_auto]">
                <div class="flex justify-center items-center md:col-span-2 md:row-start-2 lg:row-span-2 lg:row-start-1 py-[35%] px-[25%] bg-current/5 h-fit">
                    {children()}
                </div>
                <p class="md:col-start-2 md:row-start-1 lg:col-start-3 text-editorial">{opening}</p>
                <p class="md:row-start-3 lg:col-start-3 lg:row-start-2 text-editorial">{left}</p>
                <p class="md:row-start-3 lg:col-start-4 lg:row-start-2 text-editorial">{right}</p>
            </div>
        </section>
    }
    .into_any()
}

#[component]
pub fn TextMedia(
    #[prop(into)] tagline: String,
    paragraphs: Vec<String>,
    #[prop(optional)] link: Option<EditorialLink>,
    children: Children,
) -> impl IntoView {
    let paragraph_views = paragraphs
        .into_iter()
        .map(|paragraph| view! { <p class="last:mb-0 mb-[1.3em]">{paragraph}</p> })
        .collect_view();
    view! {
        <section class="grid gap-6 items-start py-10 lg:grid-cols-2 lg:py-16 text-editorial">
            <div class="flex flex-col order-2 gap-10 pt-10 lg:order-1 lg:gap-16 lg:pt-16">
                <p class="whitespace-pre-line lg:w-1/3">{tagline}</p>
                <div class="lg:w-1/2 lg:ml-[33.333%]">
                    {paragraph_views} <p class="mt-[1.3em]">{editorial_link(link)}</p>
                </div>
            </div>
            <div class="order-1 lg:sticky lg:top-20 lg:order-2 lg:self-start overflow-clip aspect-3/4">
                {children()}
            </div>
        </section>
    }
    .into_any()
}

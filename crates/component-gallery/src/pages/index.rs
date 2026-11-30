use design_system::ArrivingPage;
use design_system::{LinkCard, LinkCardGrid, PageHeader};
use leptos::prelude::*;

use crate::contents::{Entry, Group, GROUPS};

fn entry_link(entry: Entry) -> AnyView {
    view! { <LinkCard href=entry.href glyph=entry.glyph title=entry.title summary=entry.summary /> }
        .into_any()
}

fn group_view(group: &Group) -> AnyView {
    let links = group.entries.iter().copied().map(entry_link).collect_view();
    view! {
        <section class="space-y-3">
            <h2 class="text-label">{group.title}</h2>
            <LinkCardGrid>{links}</LinkCardGrid>
        </section>
    }
    .into_any()
}
#[component]
pub fn IndexPage() -> impl IntoView {
    let groups = GROUPS.iter().map(group_view).collect_view();
    view! {
        <ArrivingPage class="py-8 px-6 mx-auto space-y-8 max-w-screen-2xl">
            <PageHeader
                title="Component Gallery"
                description="Every component in the design system, drawn with fake data."
            />
            {groups}
        </ArrivingPage>
    }
    .into_any()
}

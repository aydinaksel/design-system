use design_system::ContentPage;
use design_system::NotFoundPage;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::contents::{entry_for, Entry, Presentation};

const SLUG_PARAMETER: &str = "slug";

fn showcase(entry: Entry, content: AnyView) -> AnyView {
    view! {
        <ContentPage title=entry.title description=entry.summary>
            <div class="p-6 rounded-xl border border-edge">{content}</div>
        </ContentPage>
    }
    .into_any()
}

fn entry_view(slug: Option<&str>) -> AnyView {
    let Some(entry) = slug.and_then(entry_for) else {
        return view! { <NotFoundPage /> }.into_any();
    };
    match entry.presentation {
        Presentation::Showcase(content) => showcase(entry, content()),
        Presentation::Page(page) => page(),
        Presentation::Standalone => view! { <NotFoundPage /> }.into_any(),
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn ComponentPage() -> impl IntoView {
    let parameters = use_params_map();
    let slug = Memo::new(move |_| parameters.read().get(SLUG_PARAMETER));
    move || entry_view(slug.get().as_deref())
}

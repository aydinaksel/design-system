use design_system::ContentPage;
use design_system::MarkdownArticle;
use leptos::prelude::*;

use super::section;

pub const RECEIVE_SCREEN_PATH: &str = "/gallery-files/receive-screen.svg";
const SAMPLE_ARTICLE: &str = include_str!("../../assets/receiving-a-delivery.md");

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn ArticlesPage() -> impl IntoView {
    view! {
        <ContentPage
            title="Articles"
            description="Help docs and how-tos written in plain CommonMark."
        >
            {section(
                "Help Article",
                view! { <MarkdownArticle text=SAMPLE_ARTICLE.to_owned() /> }.into_any(),
            )}
        </ContentPage>
    }
    .into_any()
}

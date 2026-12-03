use leptos::prelude::*;

use crate::page_arrival::ArrivingPage;
use crate::page_header::PageHeader;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageWidth {
    #[default]
    Wide,
    Standard,
    Reading,
}

impl PageWidth {
    const fn class(self) -> &'static str {
        match self {
            Self::Wide => "max-w-screen-2xl",
            Self::Standard => "max-w-screen-xl",
            Self::Reading => "max-w-4xl",
        }
    }
}

#[component]
pub fn ContentPage(
    #[prop(into)] title: String,
    #[prop(optional, into)] description: Option<String>,
    #[prop(optional)] width: PageWidth,
    #[prop(optional)] fill_height: bool,
    children: Children,
) -> impl IntoView {
    let (frame_class, body_class) = if fill_height {
        (
            "sm:flex sm:h-full sm:flex-col",
            "sm:flex sm:min-h-0 sm:flex-1 sm:flex-col",
        )
    } else {
        ("", "space-y-8")
    };
    let header = match description {
        Some(description) => {
            view! { <PageHeader title=title description=description /> }.into_any()
        }
        None => view! { <PageHeader title=title /> }.into_any(),
    };
    view! {
        <ArrivingPage class=format!(
            "mx-auto w-full px-6 py-8 {} {frame_class}",
            width.class(),
        )>{header} <div class=body_class>{children()}</div></ArrivingPage>
    }
    .into_any()
}

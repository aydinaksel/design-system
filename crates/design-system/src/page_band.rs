use leptos::context::Provider;
use leptos::prelude::*;

use crate::layout::PAGE_WIDTH_CLASS;
use crate::tabs::TabsOnSharedBorder;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BodyHeight {
    Natural,
    FillsThePage,
}

pub(crate) fn banded_page(
    header: AnyView,
    tabs: Option<ViewFn>,
    body: AnyView,
    body_height: BodyHeight,
) -> AnyView {
    let body_class = match body_height {
        BodyHeight::Natural => "py-6",
        BodyHeight::FillsThePage => "w-full py-6 sm:flex sm:min-h-0 sm:flex-1 sm:flex-col",
    };
    let tabs =
        tabs.map(|tabs| view! { <Provider value=TabsOnSharedBorder>{tabs.run()}</Provider> });
    view! {
        <div class="border-b shrink-0 border-edge">
            <div class=format!("{PAGE_WIDTH_CLASS} pt-8")>{header} {tabs}</div>
        </div>
        <div class=format!("{PAGE_WIDTH_CLASS} {body_class}")>{body}</div>
    }
    .into_any()
}

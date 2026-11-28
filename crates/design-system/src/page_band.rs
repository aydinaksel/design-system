use leptos::context::Provider;
use leptos::prelude::*;

use crate::layout::PAGE_WIDTH_CLASS;
use crate::tabs::TabsOnSharedBorder;

const BAND_CLASS: &str = "shrink-0 border-b border-edge";
const BAND_CONTENT_CLASS: &str = "pt-8";
const BODY_CLASS: &str = "py-6";
const FILLED_BODY_CLASS: &str = "py-6 sm:flex sm:min-h-0 sm:flex-1 sm:flex-col";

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
        BodyHeight::Natural => BODY_CLASS,
        BodyHeight::FillsThePage => FILLED_BODY_CLASS,
    };
    let tabs =
        tabs.map(|tabs| view! { <Provider value=TabsOnSharedBorder>{tabs.run()}</Provider> });
    view! {
        <div class=BAND_CLASS>
            <div class=format!("{PAGE_WIDTH_CLASS} {BAND_CONTENT_CLASS}")>{header} {tabs}</div>
        </div>
        <div class=format!("{PAGE_WIDTH_CLASS} {body_class}")>{body}</div>
    }
    .into_any()
}

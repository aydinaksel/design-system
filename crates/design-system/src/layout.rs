use leptos::prelude::*;
use leptos_router::components::{Outlet, A};

pub const PAGE_WIDTH_CLASS: &str = "mx-auto max-w-screen-2xl px-6";

use crate::brand::brand;

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn Layout() -> impl IntoView {
    let brand = brand();
    let header_action = brand.header_action.as_ref().map(|action| action());

    view! {
        <div class="min-h-screen bg-surface has-data-canvas:bg-canvas">
            <header class="border-b border-edge">
                <div class="flex justify-between items-center py-4 px-6 mx-auto max-w-screen-2xl">
                    <A href=brand.home_href>
                        <span class="text-sm font-semibold tracking-tight text-gray-900">
                            {brand.name}
                        </span>
                    </A>
                    {header_action}
                </div>
            </header>

            <Outlet />

            <footer class="mt-16 border-t border-edge">
                <div class="py-8 px-6 mx-auto max-w-screen-2xl text-xs text-gray-500">
                    {brand.footer_note}
                </div>
            </footer>
        </div>
    }
    .into_any()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrandLink {
    pub label: String,
    pub href: String,
}

impl BrandLink {
    #[must_use]
    pub fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
        }
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn BrandNavigation(#[prop(into)] links: Signal<Vec<BrandLink>>) -> impl IntoView {
    let entries = move || {
        links
            .get()
            .into_iter()
            .map(|link| {
                view! {
                    <A
                        href=link.href
                        attr:class="text-sm text-gray-600 hover:text-gray-900 aria-[current=page]:font-medium aria-[current=page]:text-gray-900"
                    >
                        {link.label}
                    </A>
                }
            })
            .collect_view()
    };
    move || {
        (!links.with(Vec::is_empty)).then(|| {
            view! {
                <nav aria-label="Main" class="bg-gray-50 border-b border-edge">
                    <div class=format!(
                        "{PAGE_WIDTH_CLASS} flex flex-wrap items-center gap-x-6 gap-y-2 py-3",
                    )>{entries}</div>
                </nav>
            }
        })
    }
}

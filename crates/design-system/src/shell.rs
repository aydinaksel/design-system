use leptos::prelude::*;
use leptos_meta::MetaTags;

#[derive(Clone, Copy, Debug)]
pub struct DocumentLinks {
    pub stylesheet_href: &'static str,
    pub icon_href: &'static str,
}

pub fn shell<AppView, AppComponent>(
    options: LeptosOptions,
    links: DocumentLinks,
    app: AppComponent,
) -> impl IntoView
where
    AppView: IntoView + 'static,
    AppComponent: Fn() -> AppView + Send + Sync + 'static,
{
    view! {
        <!DOCTYPE html>
        <html lang="en" data-hydrating="">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
                <link rel="stylesheet" id="leptos" href=links.stylesheet_href />
                <link rel="icon" href=links.icon_href />
            </head>
            <body>{app()}</body>
        </html>
    }
}

pub const HYDRATED_ATTRIBUTE: &str = "data-hydrated";
#[cfg(feature = "hydrate")]
const HYDRATING_ATTRIBUTE: &str = "data-hydrating";

#[cfg(feature = "hydrate")]
pub fn hydrate<AppView, AppComponent>(app: AppComponent)
where
    AppView: IntoView,
    AppComponent: FnOnce() -> AppView + 'static,
{
    hydrate_body(app);
    let marked = document().document_element().map(|root| {
        root.remove_attribute(HYDRATING_ATTRIBUTE)?;
        root.set_attribute(HYDRATED_ATTRIBUTE, "")
    });
    if !matches!(marked, Some(Ok(()))) {
        leptos::logging::warn!("could not mark the document as hydrated");
    }
}

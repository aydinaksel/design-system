use check_catalogue::{page_slug, CheckDescription, CHECKS};
use design_system::{badge, ArrivingPage, PageHeader, PageSection, Tone};
use leptos::prelude::*;

use crate::contents::{Entry, GROUPS};

fn checks_on(entry: &Entry) -> Vec<&'static CheckDescription> {
    let slug = page_slug(entry.href);
    CHECKS
        .iter()
        .filter(|check| page_slug(check.path) == slug)
        .collect()
}

fn check_row(check: &CheckDescription) -> AnyView {
    let width = format!("{} {}px", check.width.label(), check.width.width_pixels());
    view! {
        <li class="py-4 space-y-1.5">
            <div class="flex flex-wrap gap-y-1 gap-x-3 items-center">
                <p class="text-sm font-medium text-gray-900">{check.name}</p>
                {badge(width, Tone::Neutral)}
                <a
                    href=check.path
                    class="font-mono text-xs rounded-sm hover:underline focus-ring text-accent-600"
                >
                    {check.path}
                </a>
            </div>
            <p class="text-sm text-gray-600">{check.how}</p>
        </li>
    }
    .into_any()
}

fn page_checks(entry: &Entry) -> Option<AnyView> {
    let checks = checks_on(entry);
    if checks.is_empty() {
        return None;
    }
    let rows = checks.into_iter().map(check_row).collect_view();
    Some(
        view! {
            <PageSection title=entry.title>
                <ul class="divide-y divide-divider">{rows}</ul>
            </PageSection>
        }
        .into_any(),
    )
}

fn description() -> String {
    format!(
        "The {} checks that run in a real browser when you run just behaviour, grouped by the gallery page each one opens. Every check also fails if the page logs an error or a hydration warning.",
        CHECKS.len()
    )
}

#[must_use]
pub fn behaviour_checks_page() -> AnyView {
    let sections = GROUPS
        .iter()
        .flat_map(|group| group.entries.iter())
        .filter_map(page_checks)
        .collect_view();
    view! {
        <ArrivingPage class="py-8 px-6 mx-auto space-y-8 max-w-4xl">
            <PageHeader title="Behaviour Checks" description=description() />
            {sections}
        </ArrivingPage>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use check_catalogue::{page_slug, CHECKS};

    use crate::contents::GROUPS;

    #[test]
    fn every_check_runs_on_a_gallery_page() {
        let slugs: Vec<&str> = GROUPS
            .iter()
            .flat_map(|group| group.entries.iter())
            .map(|entry| page_slug(entry.href))
            .collect();
        for check in CHECKS {
            assert!(
                slugs.contains(&page_slug(check.path)),
                "{} runs on {}, which is not a gallery page",
                check.name,
                check.path
            );
        }
    }
}

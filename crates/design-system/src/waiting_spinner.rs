use leptos::prelude::*;

use crate::icons::{self, IconSize, IconTone};

const SPINNER_DELAY_MILLISECONDS: u64 = 200;
const SPINNER_MINIMUM_MILLISECONDS: u64 = 400;
pub(crate) const LOADING_LABEL: &str = "Loading";
pub(crate) const FADE_CLASS: &str = "motion-safe:transition-opacity motion-safe:duration-200";

#[derive(Clone, Copy)]
pub(crate) struct WaitingSpinner {
    pub(crate) shown: RwSignal<bool>,
    minimum_passed: RwSignal<bool>,
}

impl WaitingSpinner {
    pub(crate) fn follow(waiting: Signal<bool>) -> Self {
        let spinner = Self {
            shown: RwSignal::new(false),
            minimum_passed: RwSignal::new(true),
        };
        Effect::new(move |_| {
            if waiting.get() {
                spinner.show_after_delay(waiting);
            }
        });
        Effect::new(move |_| {
            if !waiting.get() && spinner.minimum_passed.get() {
                spinner.shown.set(false);
            }
        });
        spinner
    }

    fn show_after_delay(self, waiting: Signal<bool>) {
        set_timeout(
            move || {
                if !waiting.try_get_untracked().unwrap_or(false) {
                    return;
                }
                let _ = self.shown.try_set(true);
                let _ = self.minimum_passed.try_set(false);
                set_timeout(
                    move || {
                        let _ = self.minimum_passed.try_set(true);
                    },
                    std::time::Duration::from_millis(SPINNER_MINIMUM_MILLISECONDS),
                );
            },
            std::time::Duration::from_millis(SPINNER_DELAY_MILLISECONDS),
        );
    }

    pub(crate) fn opacity_class(self) -> &'static str {
        if self.shown.get() {
            "opacity-100"
        } else {
            "opacity-0"
        }
    }
}

pub(crate) fn spinner_icon() -> AnyView {
    icons::spinner(IconSize::Large.with(IconTone::Muted))
}

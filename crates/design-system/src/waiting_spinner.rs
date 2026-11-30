use leptos::prelude::*;

use crate::icons::{self, IconSize, IconTone};

const SPINNER_DELAY_MILLISECONDS: u64 = 500;
const SPINNER_MINIMUM_MILLISECONDS: u64 = 300;
pub(crate) const LOADING_LABEL: &str = "Loading";
pub(crate) const FADE_CLASS: &str = "motion-safe:transition-opacity motion-safe:duration-150";

#[derive(Clone, Copy)]
pub(crate) struct WaitingSpinner {
    shown: RwSignal<bool>,
    minimum_passed: RwSignal<bool>,
    waiting: RwSignal<bool>,
}

impl WaitingSpinner {
    pub(crate) fn follow(waiting: Signal<bool>) -> Self {
        let spinner = Self {
            shown: RwSignal::new(false),
            minimum_passed: RwSignal::new(true),
            waiting: RwSignal::new(false),
        };
        Effect::new(move |_| {
            let now_waiting = waiting.get();
            spinner.waiting.set(now_waiting);
            if now_waiting {
                spinner.show_after_delay();
            }
        });
        Effect::new(move |_| {
            if !spinner.waiting.get() && spinner.minimum_passed.get() {
                spinner.shown.set(false);
            }
        });
        spinner
    }

    pub(crate) fn is_shown(self) -> bool {
        self.shown.try_get().unwrap_or(false)
    }

    fn show_after_delay(self) {
        set_timeout(
            move || {
                if !self.waiting.try_get_untracked().unwrap_or(false) {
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
        if self.is_shown() {
            "opacity-100"
        } else {
            "opacity-0"
        }
    }
}

pub(crate) fn spinner_icon() -> AnyView {
    icons::spinner(IconSize::Large.with(IconTone::Muted))
}

pub(crate) fn centred_spinner(spinner: WaitingSpinner, placement_class: &'static str) -> AnyView {
    view! {
        <div
            role="status"
            aria-label=LOADING_LABEL
            aria-hidden=move || (!spinner.is_shown()).to_string()
            class=format!("pointer-events-none absolute z-20 {placement_class}")
            data-waiting-spinner=""
        >
            <div class=move || {
                format!(
                    "sticky top-0 flex h-[min(100%,100dvh)] items-center justify-center {FADE_CLASS} {}",
                    spinner.opacity_class(),
                )
            }>{spinner_icon()}</div>
        </div>
    }
    .into_any()
}

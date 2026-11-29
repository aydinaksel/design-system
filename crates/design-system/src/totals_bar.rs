use leptos::prelude::*;

use crate::tone::Tone;

pub struct Total {
    label: &'static str,
    value: String,
    tone: Tone,
}

impl Total {
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }
}

#[must_use]
pub fn total(label: &'static str, value: impl Into<String>) -> Total {
    Total {
        label,
        value: value.into(),
        tone: Tone::Neutral,
    }
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn TotalsBar(totals: Vec<Total>) -> impl IntoView {
    view! {
        <dl class="flex flex-col mt-4 text-sm rounded-xl border divide-y sm:flex-row sm:flex-wrap sm:gap-y-2 sm:gap-x-8 sm:justify-end sm:py-3 sm:px-5 sm:divide-y-0 divide-divider border-edge bg-surface">
            {totals
                .into_iter()
                .map(|Total { label, value, tone }| {
                    view! {
                        <div class="flex gap-4 justify-between items-baseline py-2 px-4 sm:gap-1.5 sm:p-0">
                            <dt class="text-gray-500">{label}</dt>
                            <dd class=format!(
                                "font-semibold tabular-nums {}",
                                tone.text_class(),
                            )>{value}</dd>
                        </div>
                    }
                })
                .collect::<Vec<_>>()}
        </dl>
    }
    .into_any()
}

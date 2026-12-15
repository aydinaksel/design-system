use design_system::effects::{MarbleSlab, SlabRecipe};
use design_system::{Button, ButtonTone};
use leptos::prelude::*;

const SEED_STEP: u16 = 7_919;

fn slider(label: &'static str, value: RwSignal<u8>) -> AnyView {
    view! {
        <label class="block space-y-1">
            <span class="flex justify-between text-xs font-medium text-gray-700">
                <span>{label}</span>
                <span class="tabular-nums text-gray-500">
                    {move || format!("{}%", value.get())}
                </span>
            </span>
            <input
                type="range"
                min="0"
                max="100"
                class="w-full accent-accent-600"
                prop:value=move || value.get().to_string()
                on:input=move |event| {
                    if let Ok(chosen) = event_target_value(&event).parse::<u8>() {
                        value.set(chosen);
                    }
                }
            />
        </label>
    }
    .into_any()
}

pub(crate) fn slab_generator() -> AnyView {
    let veins = RwSignal::new(45_u8);
    let sharpness = RwSignal::new(55_u8);
    let warmth = RwSignal::new(30_u8);
    let contrast = RwSignal::new(40_u8);
    let seed = RwSignal::new(1_u16);
    let recipe = Signal::derive(move || {
        SlabRecipe::new(
            veins.get(),
            sharpness.get(),
            warmth.get(),
            contrast.get(),
            seed.get(),
        )
    });
    view! {
        <div class="space-y-6">
            <p class="max-w-2xl text-sm text-gray-600">
                "Every slab of natural stone is one of a kind. Shape the veining, its warmth and contrast, then ask for a new slab cut from the same block."
            </p>
            <div class="grid gap-6 lg:grid-cols-[18rem_1fr]">
                <div class="space-y-5">
                    {slider("Veins", veins)} {slider("Sharpness", sharpness)}
                    {slider("Warmth", warmth)} {slider("Contrast", contrast)}
                    <Button
                        tone=ButtonTone::Primary
                        on_click=move |_| {
                            seed.update(|current| *current = current.wrapping_add(SEED_STEP));
                        }
                    >
                        "New Slab"
                    </Button>
                </div>
                <div class="overflow-hidden relative rounded-xl h-[65vh]">
                    <MarbleSlab recipe=recipe />
                </div>
            </div>
        </div>
    }
    .into_any()
}

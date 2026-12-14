use design_system::effects::{
    FlowingMarble, Glow, GlowingSpheres, MarblePalette, Rgb, ELECTRIC_BLUE, NIGHT_BACKGROUND,
};
use design_system::{Button, ButtonGroup, ButtonSize, ButtonTone};
use leptos::prelude::*;

const PALETTES: [(MarblePalette, &str); 4] = [
    (MarblePalette::Carrara, "Carrara"),
    (MarblePalette::Calacatta, "Calacatta"),
    (MarblePalette::NeroMarquina, "Nero Marquina"),
    (MarblePalette::VerdeAlpi, "Verde Alpi"),
];
const DARK_PALETTES: [MarblePalette; 2] = [MarblePalette::NeroMarquina, MarblePalette::VerdeAlpi];
const LIGHTS: [(Rgb, &str); 3] = [
    (ELECTRIC_BLUE, "Electric Blue"),
    (Rgb::new(255, 150, 40), "Amber"),
    (Rgb::new(255, 70, 140), "Rose"),
];
const GLOWS: [(Glow, &str); 2] = [(Glow::Bloom, "Bloom"), (Glow::Flat, "No Bloom")];

fn choice_tone(chosen: bool) -> ButtonTone {
    if chosen {
        ButtonTone::Primary
    } else {
        ButtonTone::Secondary
    }
}

fn choices<Choice: Copy + PartialEq + Send + Sync + 'static>(
    options: &'static [(Choice, &'static str)],
    chosen: RwSignal<Choice>,
) -> AnyView {
    let buttons = options
        .iter()
        .map(|(choice, label)| {
            let choice = *choice;
            view! {
                <Button
                    tone=choice_tone(chosen.get() == choice)
                    size=ButtonSize::Compact
                    on_click=move |_| chosen.set(choice)
                >
                    {*label}
                </Button>
            }
        })
        .collect_view();
    view! { <ButtonGroup>{buttons}</ButtonGroup> }.into_any()
}

pub(crate) fn flowing_marble() -> AnyView {
    let palette = RwSignal::new(MarblePalette::Carrara);
    let text_class = move || {
        if DARK_PALETTES.contains(&palette.get()) {
            "relative space-y-3 max-w-xl text-white"
        } else {
            "relative space-y-3 max-w-xl text-gray-900"
        }
    };
    let backdrop = move || {
        let chosen = palette.get();
        view! { <FlowingMarble palette=chosen /> }.into_any()
    };
    view! {
        <div class="space-y-6">
            <p class="max-w-2xl text-sm text-gray-600">
                "A stone surface drawn by a shader: warped noise makes the veins, they drift slowly, and the pointer swirls them and leaves a soft sheen. It fills its positioned parent, sits behind the content and costs one full-screen pass per frame. It pauses off screen and holds still for reduced motion."
            </p>
            {move || choices(&PALETTES, palette)}
            <div class="flex overflow-hidden relative items-end p-10 rounded-xl h-[70vh]">
                {backdrop} <div class=text_class>
                    <p class="text-xs font-semibold tracking-widest uppercase opacity-70">
                        "Natural Stone"
                    </p>
                    <h2 class="text-4xl font-semibold tracking-tight">"Every Slab Is Its Own"</h2>
                    <p class="text-sm opacity-80">
                        "Move the pointer across the stone to stir the veins."
                    </p>
                </div>
            </div>
        </div>
    }
    .into_any()
}

pub(crate) fn glowing_spheres() -> AnyView {
    let light = RwSignal::new(ELECTRIC_BLUE);
    let glow = RwSignal::new(Glow::Bloom);
    let backdrop = move || {
        let chosen_light = light.get();
        let chosen_glow = glow.get();
        view! { <GlowingSpheres background=NIGHT_BACKGROUND light=chosen_light glow=chosen_glow /> }
            .into_any()
    };
    view! {
        <div class="space-y-6">
            <p class="max-w-2xl text-sm text-gray-600">
                "A cluster of lit spheres that follows the pointer, drawn in one instanced call, with a light inside the leading sphere. Bloom spreads its brightest parts into a soft glow. Without a pointer, on a phone for instance, the cluster drifts on its own."
            </p>
            <div class="flex flex-wrap gap-3">
                {move || choices(&LIGHTS, light)} {move || choices(&GLOWS, glow)}
            </div>
            <div class="flex overflow-hidden relative justify-center items-center rounded-xl h-[75vh]">
                {backdrop} <div class="relative text-center pointer-events-none text-white/90">
                    <h2 class="text-2xl font-normal">"404"</h2>
                    <p class="mt-2 mb-6 text-xs tracking-wider uppercase opacity-60">
                        "This page could not be found"
                    </p>
                    <a
                        href="/"
                        class="py-2 px-4 text-sm rounded-full border pointer-events-auto border-white/20 hover:bg-white/10"
                    >
                        "Back to the Gallery"
                    </a>
                </div>
            </div>
        </div>
    }
    .into_any()
}

use design_system::effects::{
    EnvironmentMaps, Finish, MaterialMaps, MaterialSurface, SurfaceEffect,
};
use leptos::prelude::*;

use super::choices::choices;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scan {
    Marble,
    MarbleTiles,
    FloorTilesTwo,
    FloorTilesFour,
    Terrazzo,
    Granite,
    RusticStoneWall,
}

const SCANS: [(Scan, &str); 7] = [
    (Scan::Marble, "Marble"),
    (Scan::MarbleTiles, "Marble Tiles"),
    (Scan::FloorTilesTwo, "Floor Tiles 02"),
    (Scan::FloorTilesFour, "Floor Tiles 04"),
    (Scan::Terrazzo, "Terrazzo"),
    (Scan::Granite, "Granite"),
    (Scan::RusticStoneWall, "Rustic Stone Wall"),
];
const BATHROOM_FOLDER: &str = "/environments/modern-bathroom";
const BATHROOM_SKYLIGHT_TURNS: f32 = 0.47;
const REFLECTION_FINISHES: [(Finish, &str); 2] =
    [(Finish::Polished, "Polished"), (Finish::Honed, "Honed")];
const FINISHES: [(Finish, &str); 3] = [
    (Finish::Polished, "Polished"),
    (Finish::Honed, "Honed"),
    (Finish::Leathered, "Leathered"),
];

impl Scan {
    const fn folder(self) -> &'static str {
        match self {
            Self::Marble => "marble-01",
            Self::MarbleTiles => "marble-tiles-02",
            Self::FloorTilesTwo => "floor-tiles-02",
            Self::FloorTilesFour => "floor-tiles-04",
            Self::Terrazzo => "terrazzo-tiles",
            Self::Granite => "granite-tile-03",
            Self::RusticStoneWall => "rustic-stone-wall-02",
        }
    }

    const fn repeats_down(self) -> f32 {
        match self {
            Self::Marble => 0.7,
            Self::MarbleTiles
            | Self::FloorTilesTwo
            | Self::FloorTilesFour
            | Self::RusticStoneWall => 1.0,
            Self::Terrazzo | Self::Granite => 1.2,
        }
    }

    fn maps(self) -> MaterialMaps {
        let folder = self.folder();
        MaterialMaps {
            colour: format!("/textures/{folder}/colour.webp"),
            normal: format!("/textures/{folder}/normal.webp"),
            roughness: format!("/textures/{folder}/roughness.webp"),
            repeats_down: self.repeats_down(),
        }
    }
}

fn modern_bathroom() -> EnvironmentMaps {
    EnvironmentMaps {
        reflections: [0, 1, 2, 3, 4]
            .map(|level| format!("{BATHROOM_FOLDER}/reflection-{level}.webp")),
        irradiance: format!("{BATHROOM_FOLDER}/irradiance.webp"),
        rotation_turns: BATHROOM_SKYLIGHT_TURNS,
    }
}

fn panel(scan: RwSignal<Scan>, effect: Signal<SurfaceEffect>) -> AnyView {
    let surface = move || {
        let maps = scan.get().maps();
        let chosen = effect.get();
        view! { <MaterialSurface maps=maps effect=chosen /> }.into_any()
    };
    view! { <div class="overflow-hidden relative rounded-xl h-[60vh]">{surface}</div> }.into_any()
}

fn effect_section(
    title: &'static str,
    explanation: &'static str,
    controls: Option<AnyView>,
    body: AnyView,
) -> AnyView {
    view! {
        <section class="space-y-3">
            <div class="flex flex-wrap gap-4 justify-between items-end">
                <div>
                    <h2 class="text-base font-semibold text-gray-900">{title}</h2>
                    <p class="max-w-2xl text-sm text-gray-600">{explanation}</p>
                </div>
                {controls}
            </div>
            {body}
        </section>
    }
    .into_any()
}

pub(crate) fn surfaces() -> AnyView {
    let scan = RwSignal::new(Scan::Marble);
    let finish = RwSignal::new(Finish::Polished);
    let raking = Signal::derive(move || SurfaceEffect::RakingLight(finish.get()));
    let reflection_finish = RwSignal::new(Finish::Polished);
    let reflection = Signal::derive(move || {
        SurfaceEffect::Reflection(reflection_finish.get(), modern_bathroom())
    });
    view! {
        <div class="space-y-10">
            <div class="space-y-3">
                <p class="max-w-2xl text-sm text-gray-600">
                    "Real material scans from Poly Haven, lit as surfaces rather than shown as photos: a colour map, a normal map for the relief and a roughness map for where light glints. Pick a scan for every panel below."
                </p>
                {move || choices(SCANS.to_vec(), scan)}
            </div>
            {effect_section(
                "Raking Light",
                "A low light follows the pointer across the surface. Switch the finish to compare: polished glints, honed softens, leathered lifts the texture.",
                Some(view! { {move || choices(FINISHES.to_vec(), finish)} }.into_any()),
                panel(scan, raking),
            )}
            {effect_section(
                "Reflection",
                "The stone hangs in a sunlit bathroom and is lit only by the room around it. Move the pointer to tilt the slab and sweep the skylight across it. Polished stone mirrors the room, honed blurs it into a soft sheen.",
                Some(
                    view! { {move || choices(REFLECTION_FINISHES.to_vec(), reflection_finish)} }
                        .into_any(),
                ),
                panel(scan, reflection),
            )}
            {effect_section(
                "Wet Look",
                "Move the pointer to wipe the stone wet. It darkens and turns glossy, then dries back over a few seconds.",
                None,
                panel(scan, Signal::derive(|| SurfaceEffect::WetLook)),
            )}
            {effect_section(
                "Polishing",
                "The stone starts honed and matte. Rub it with the pointer to buff it to a lasting gloss.",
                None,
                panel(scan, Signal::derive(|| SurfaceEffect::Polishing)),
            )}
            {effect_section(
                "Bookmatching",
                "Two slabs cut one after the other open like a book and meet at a mirrored seam. Move the pointer to slide where the cut is taken and watch the figure change.",
                None,
                panel(scan, Signal::derive(|| SurfaceEffect::Bookmatch)),
            )}
            {effect_section(
                "Caustics",
                "Light through moving water plays over the floor of a pool or a wet room, and the surface ripples beneath it.",
                None,
                panel(scan, Signal::derive(|| SurfaceEffect::Caustics)),
            )}
            {effect_section(
                "Sunlit Dust",
                "A warm beam falls across the stone with dust drifting through it. Move the pointer through the beam to stir the dust.",
                None,
                panel(scan, Signal::derive(|| SurfaceEffect::SunlitDust)),
            )}
        </div>
    }
    .into_any()
}

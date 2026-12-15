use design_system::edge_profile::{EdgeProfile, EdgeProfileView, SlabThickness};
use design_system::effects::{StoneKind, StoneSurface};
use design_system::laying::{
    BondOffset, Laying, LayingPatternView, Measure, ModuleUnit, Plank, PlankProblem, SizeShare,
    TileColouring, WovenPlank,
};
use design_system::{
    Button, ButtonGroup, ButtonSize, ButtonTone, Field, FieldError, Fieldset, FieldsetColumns,
    Input, InputKind,
};
use leptos::prelude::*;

const SIZE_SWATCHES: [&str; 4] = ["bg-chart-1", "bg-chart-2", "bg-chart-3", "bg-chart-4"];
const GROUT_WIDTHS: [(u8, &str); 4] = [(2, "2 mm"), (3, "3 mm"), (5, "5 mm"), (8, "8 mm")];
const COLOURINGS: [(TileColouring, &str); 2] = [
    (TileColouring::Stone, "Stone"),
    (TileColouring::BySize, "Colour by Size"),
];
const THICKNESSES: [(SlabThickness, &str); 2] = [
    (SlabThickness::Twenty, "2 cm Slab"),
    (SlabThickness::Thirty, "3 cm Slab"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatternKind {
    French,
    Roman,
    Herringbone,
    DiagonalHerringbone,
    Chevron,
    Basketweave,
    HalfBond,
    ThirdBond,
    StackBond,
    Diagonal,
    Hexagon,
    Hopscotch,
}

const PATTERNS: [(PatternKind, &str); 12] = [
    (PatternKind::French, "French"),
    (PatternKind::Roman, "Roman"),
    (PatternKind::Herringbone, "Herringbone"),
    (PatternKind::DiagonalHerringbone, "Diagonal Herringbone"),
    (PatternKind::Chevron, "Chevron"),
    (PatternKind::Basketweave, "Basketweave"),
    (PatternKind::HalfBond, "Half Bond"),
    (PatternKind::ThirdBond, "Third Bond"),
    (PatternKind::StackBond, "Stack Bond"),
    (PatternKind::Diagonal, "Diagonal"),
    (PatternKind::Hexagon, "Hexagon"),
    (PatternKind::Hopscotch, "Hopscotch"),
];

const MODULE_UNITS: [(ModuleUnit, &str); 4] = [
    (ModuleUnit::EightInches, "8″ Module"),
    (ModuleUnit::TwentyCentimetres, "20 cm Module"),
    (ModuleUnit::Chateau, "Château"),
    (ModuleUnit::Grande, "Grande"),
];
const PLANKS: [(f64, f64, &str); 4] = [
    (400.0, 200.0, "40 × 20"),
    (600.0, 200.0, "60 × 20"),
    (600.0, 150.0, "60 × 15"),
    (900.0, 150.0, "90 × 15"),
];
const BOND_TILES: [(f64, f64, &str); 4] = [
    (600.0, 300.0, "60 × 30"),
    (900.0, 300.0, "90 × 30"),
    (300.0, 300.0, "30 × 30"),
    (600.0, 600.0, "60 × 60"),
];
const WOVEN_PLANKS: [(u16, u8, &str); 3] = [
    (200, 2, "40 × 20"),
    (200, 3, "60 × 20"),
    (100, 3, "30 × 10"),
];
const MEASURES: [(Measure, &str); 2] = [
    (Measure::Centimetres, "Centimetres"),
    (Measure::Inches, "Inches"),
];
const SQUARE_SIDES: [(u16, &str); 3] = [(300, "30 × 30"), (400, "40 × 40"), (600, "60 × 60")];
const HEXAGON_SIDES: [(u16, &str); 3] = [
    (100, "10 cm Sides"),
    (150, "15 cm Sides"),
    (200, "20 cm Sides"),
];
const HOPSCOTCH_SIZES: [(u16, u16, &str); 3] = [
    (400, 200, "40 + 20"),
    (600, 300, "60 + 30"),
    (450, 150, "45 + 15"),
];

fn plank_options(
    tiles: &[(f64, f64, &'static str)],
    lay: fn(Plank) -> Laying,
) -> Vec<(Laying, &'static str)> {
    tiles
        .iter()
        .filter_map(|(length, width, label)| {
            Plank::new(*length, *width, Measure::Centimetres)
                .ok()
                .map(|plank| (lay(plank), *label))
        })
        .collect()
}

fn plank_laying(kind: PatternKind) -> Option<fn(Plank) -> Laying> {
    match kind {
        PatternKind::Herringbone => Some(Laying::Herringbone),
        PatternKind::DiagonalHerringbone => Some(Laying::DiagonalHerringbone),
        PatternKind::Chevron => Some(Laying::Chevron),
        PatternKind::HalfBond => Some(|plank| Laying::Bond(plank, BondOffset::Half)),
        PatternKind::ThirdBond => Some(|plank| Laying::Bond(plank, BondOffset::Third)),
        PatternKind::StackBond => Some(|plank| Laying::Bond(plank, BondOffset::Stacked)),
        PatternKind::French
        | PatternKind::Roman
        | PatternKind::Basketweave
        | PatternKind::Diagonal
        | PatternKind::Hexagon
        | PatternKind::Hopscotch => None,
    }
}

fn size_options(kind: PatternKind) -> Vec<(Laying, &'static str)> {
    match kind {
        PatternKind::French => MODULE_UNITS
            .iter()
            .map(|(unit, label)| (Laying::French(*unit), *label))
            .collect(),
        PatternKind::Roman => MODULE_UNITS
            .iter()
            .map(|(unit, label)| (Laying::Roman(*unit), *label))
            .collect(),
        PatternKind::Herringbone => plank_options(&PLANKS, Laying::Herringbone),
        PatternKind::DiagonalHerringbone => plank_options(&PLANKS, Laying::DiagonalHerringbone),
        PatternKind::Chevron => plank_options(&PLANKS, Laying::Chevron),
        PatternKind::Basketweave => WOVEN_PLANKS
            .iter()
            .filter_map(|(width, planks, label)| {
                WovenPlank::new(*width, *planks).map(|woven| (Laying::Basketweave(woven), *label))
            })
            .collect(),
        PatternKind::HalfBond => {
            plank_options(&BOND_TILES, |plank| Laying::Bond(plank, BondOffset::Half))
        }
        PatternKind::ThirdBond => {
            plank_options(&BOND_TILES, |plank| Laying::Bond(plank, BondOffset::Third))
        }
        PatternKind::StackBond => plank_options(&BOND_TILES, |plank| {
            Laying::Bond(plank, BondOffset::Stacked)
        }),
        PatternKind::Diagonal => SQUARE_SIDES
            .iter()
            .map(|(side, label)| {
                (
                    Laying::Diagonal {
                        side_millimetres: *side,
                    },
                    *label,
                )
            })
            .collect(),
        PatternKind::Hexagon => HEXAGON_SIDES
            .iter()
            .map(|(side, label)| {
                (
                    Laying::Hexagon {
                        side_millimetres: *side,
                    },
                    *label,
                )
            })
            .collect(),
        PatternKind::Hopscotch => HOPSCOTCH_SIZES
            .iter()
            .map(|(large, small, label)| {
                (
                    Laying::Hopscotch {
                        large_millimetres: *large,
                        small_millimetres: *small,
                    },
                    *label,
                )
            })
            .collect(),
    }
}

fn choice_tone(chosen: bool) -> ButtonTone {
    if chosen {
        ButtonTone::Primary
    } else {
        ButtonTone::Secondary
    }
}

fn choices<Choice: Copy + PartialEq + Send + Sync + 'static>(
    options: Vec<(Choice, &'static str)>,
    chosen: RwSignal<Choice>,
) -> AnyView {
    let buttons = options
        .into_iter()
        .map(|(choice, label)| {
            view! {
                <Button
                    tone=choice_tone(chosen.get() == choice)
                    size=ButtonSize::Compact
                    on_click=move |_| chosen.set(choice)
                >
                    {label}
                </Button>
            }
        })
        .collect_view();
    view! { <ButtonGroup>{buttons}</ButtonGroup> }.into_any()
}

fn share_rows(shares: Vec<SizeShare>) -> AnyView {
    shares
        .into_iter()
        .zip(SIZE_SWATCHES)
        .map(|(share, swatch)| {
            view! {
                <tr class="border-t border-divider">
                    <td class="py-2 pr-4">
                        <span class="flex gap-2 items-center">
                            <span class=format!("inline-block size-3 rounded-sm {swatch}")></span>
                            {share.label}
                        </span>
                    </td>
                    <td class="py-2 pr-4 tabular-nums text-right">
                        {format!("{:.1}%", share.area_percent)}
                    </td>
                    <td class="py-2 tabular-nums text-right">
                        {format!("{:.2}", share.pieces_per_square_metre)}
                    </td>
                </tr>
            }
        })
        .collect_view()
        .into_any()
}

fn custom_plank(kind: RwSignal<PatternKind>, laying: RwSignal<Laying>) -> AnyView {
    let length = RwSignal::new(String::new());
    let width = RwSignal::new(String::new());
    let measure = RwSignal::new(Measure::Centimetres);
    let problem = RwSignal::new(None::<PlankProblem>);
    Effect::new(move |_| {
        let Some(lay) = plank_laying(kind.get()) else {
            return;
        };
        let (length_text, width_text) = (length.get(), width.get());
        if length_text.trim().is_empty() || width_text.trim().is_empty() {
            problem.set(None);
            return;
        }
        match Plank::parse(&length_text, &width_text, measure.get()) {
            Ok(plank) => {
                problem.set(None);
                laying.set(lay(plank));
            }
            Err(found) => problem.set(Some(found)),
        }
    });
    let error = Signal::derive(move || {
        problem
            .get()
            .map(|found| FieldError::new(found.to_string()))
    });
    let form = move || {
        plank_laying(kind.get()).is_some().then(|| {
            view! {
                <div class="space-y-3 max-w-md">
                    {move || choices(MEASURES.to_vec(), measure)}
                    <Fieldset legend="Your Own Size" columns=FieldsetColumns::Two>
                        <Field label="Length" error=error>
                            <Input value=length kind=InputKind::Decimal placeholder="70" />
                        </Field>
                        <Field label="Width">
                            <Input value=width kind=InputKind::Decimal placeholder="12.5" />
                        </Field>
                    </Fieldset>
                </div>
            }
        })
    };
    form.into_any()
}

pub(crate) fn laying_patterns() -> AnyView {
    let kind = RwSignal::new(PatternKind::French);
    let laying = RwSignal::new(Laying::French(ModuleUnit::EightInches));
    let grout = RwSignal::new(3_u8);
    let colouring = RwSignal::new(TileColouring::Stone);
    Effect::new(move |previous: Option<PatternKind>| {
        let chosen = kind.get();
        if previous.is_some_and(|before| before != chosen) {
            if let Some((first, _)) = size_options(chosen).first() {
                laying.set(*first);
            }
        }
        chosen
    });
    let grout_millimetres = Signal::derive(move || f64::from(grout.get()));
    view! {
        <div class="space-y-6">
            <p class="max-w-2xl text-sm text-gray-600">
                "Every pattern is laid from exact geometry: a set of stones and how that set repeats. The French and Roman layouts were chosen by searching every arrangement of their pieces for the one with no straight grout line longer than five small stones. The table gives each size's share of the floor and how many pieces a square metre takes."
            </p>
            <div class="space-y-3">
                {move || choices(PATTERNS.to_vec(), kind)}
                <div class="flex flex-wrap gap-3">
                    {move || choices(size_options(kind.get()), laying)}
                    {move || choices(GROUT_WIDTHS.to_vec(), grout)}
                    {move || choices(COLOURINGS.to_vec(), colouring)}
                </div> {custom_plank(kind, laying)}
            </div>
            <div class="grid gap-6 lg:grid-cols-[1fr_20rem]">
                <figure class="space-y-2">
                    <div class="overflow-hidden rounded-xl border border-edge">
                        <LayingPatternView
                            laying=laying
                            grout_millimetres=grout_millimetres
                            colouring=colouring
                        />
                    </div>
                    <figcaption class="text-xs text-gray-500">"A 3 m × 2 m floor"</figcaption>
                </figure>
                <table class="self-start w-full text-sm">
                    <thead>
                        <tr class="text-xs text-left text-gray-500">
                            <th class="pb-2 font-medium">"Size"</th>
                            <th class="pb-2 font-medium text-right">"Of the Floor"</th>
                            <th class="pb-2 font-medium text-right">"Pieces per m²"</th>
                        </tr>
                    </thead>
                    <tbody>{move || share_rows(laying.get().size_shares())}</tbody>
                </table>
            </div>
        </div>
    }
    .into_any()
}

pub(crate) fn edge_profiles() -> AnyView {
    let thickness = RwSignal::new(SlabThickness::Thirty);
    let cards = EdgeProfile::ALL
        .into_iter()
        .map(|profile| {
            view! {
                <div class="p-4 space-y-3 rounded-xl border border-edge">
                    <EdgeProfileView profile=profile thickness=thickness />
                    <div>
                        <h3 class="text-sm font-medium text-gray-900">{profile.name()}</h3>
                        <p class="text-xs text-gray-600">{profile.description()}</p>
                    </div>
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="space-y-6">
            <p class="max-w-2xl text-sm text-gray-600">
                "Each drawing is the true cross-section of the edge, extruded to show the slab's end. Every face is shaded by its angle to the light, so curves read as curves. The dashed line on the mitred edge is the 45° joint."
            </p>
            {move || choices(THICKNESSES.to_vec(), thickness)}
            <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">{cards}</div>
        </div>
    }
    .into_any()
}

pub(crate) fn stone_family() -> AnyView {
    let cards = StoneKind::ALL
        .into_iter()
        .map(|kind| {
            view! {
                <figure class="space-y-2">
                    <div class="overflow-hidden relative h-72 rounded-xl">
                        <StoneSurface kind=kind />
                    </div>
                    <figcaption>
                        <h3 class="text-sm font-medium text-gray-900">{kind.name()}</h3>
                        <p class="text-xs text-gray-600">{kind.description()}</p>
                    </figcaption>
                </figure>
            }
        })
        .collect_view();
    view! {
        <div class="space-y-6">
            <p class="max-w-2xl text-sm text-gray-600">
                "Each stone is drawn by one shader from the same building blocks: warped noise for clouds, bands and veins, and cellular noise for crystals, chips and pores. A soft light follows the pointer, or wanders by itself when there is none. Behind the onyx, that light shines through the stone."
            </p>
            <div class="grid gap-6 md:grid-cols-2 xl:grid-cols-3">{cards}</div>
        </div>
    }
    .into_any()
}

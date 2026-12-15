mod geometry;

use std::f64::consts::FRAC_PI_4;

use leptos::prelude::*;

use geometry::{
    basketweave, bond, chevron, herringbone, hexagon, hopscotch, module_motif, polygon_area,
    ModulePiece, Motif, MotifTile,
};

const MILLIMETRES_PER_INCH: f64 = 25.4;
const SQUARE_MILLIMETRES_PER_SQUARE_METRE: f64 = 1_000_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleUnit {
    EightInches,
    TwentyCentimetres,
    Chateau,
    Grande,
}

impl ModuleUnit {
    const fn millimetres(self) -> f64 {
        match self {
            Self::EightInches => 8.0 * MILLIMETRES_PER_INCH,
            Self::TwentyCentimetres => 200.0,
            Self::Chateau => 275.0,
            Self::Grande => 300.0,
        }
    }

    const fn measure(self) -> Measure {
        match self {
            Self::EightInches => Measure::Inches,
            Self::TwentyCentimetres | Self::Chateau | Self::Grande => Measure::Centimetres,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Inches,
    Centimetres,
}

impl Measure {
    const fn millimetres_per_unit(self) -> f64 {
        match self {
            Self::Inches => MILLIMETRES_PER_INCH,
            Self::Centimetres => 10.0,
        }
    }

    fn length(self, millimetres: f64) -> String {
        match self {
            Self::Inches => format!("{}″", trimmed(millimetres / MILLIMETRES_PER_INCH)),
            Self::Centimetres => trimmed(millimetres / 10.0),
        }
    }

    fn unit_suffix(self) -> &'static str {
        match self {
            Self::Inches => "",
            Self::Centimetres => " cm",
        }
    }
}

fn trimmed(value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.1}")
    }
}

const LARGEST_PLANK_MILLIMETRES: f64 = 5_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlankProblem {
    NotANumber,
    TooSmall,
    TooLarge,
    WiderThanLong,
}

impl std::fmt::Display for PlankProblem {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NotANumber => "Enter the length and width as numbers.",
            Self::TooSmall => "The length and width must be more than zero.",
            Self::TooLarge => "A tile longer than 5 metres cannot be laid in this preview.",
            Self::WiderThanLong => "The width cannot be more than the length.",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plank {
    length_millimetres: f64,
    width_millimetres: f64,
    measure: Measure,
}

impl Plank {
    pub fn new(
        length_millimetres: f64,
        width_millimetres: f64,
        measure: Measure,
    ) -> Result<Self, PlankProblem> {
        if !length_millimetres.is_finite() || !width_millimetres.is_finite() {
            return Err(PlankProblem::NotANumber);
        }
        if length_millimetres <= 0.0 || width_millimetres <= 0.0 {
            return Err(PlankProblem::TooSmall);
        }
        if length_millimetres > LARGEST_PLANK_MILLIMETRES {
            return Err(PlankProblem::TooLarge);
        }
        if width_millimetres > length_millimetres {
            return Err(PlankProblem::WiderThanLong);
        }
        Ok(Self {
            length_millimetres,
            width_millimetres,
            measure,
        })
    }

    pub fn parse(length: &str, width: &str, measure: Measure) -> Result<Self, PlankProblem> {
        let number = |text: &str| {
            text.trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .ok_or(PlankProblem::NotANumber)
        };
        let scale = measure.millimetres_per_unit();
        Self::new(number(length)? * scale, number(width)? * scale, measure)
    }

    fn width(self) -> f64 {
        self.width_millimetres
    }

    fn length(self) -> f64 {
        self.length_millimetres
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WovenPlank {
    width_millimetres: u16,
    planks: u8,
}

impl WovenPlank {
    #[must_use]
    pub const fn new(width_millimetres: u16, planks: u8) -> Option<Self> {
        if width_millimetres == 0 || planks == 0 {
            None
        } else {
            Some(Self {
                width_millimetres,
                planks,
            })
        }
    }

    fn width(self) -> f64 {
        f64::from(self.width_millimetres)
    }

    fn length(self) -> f64 {
        self.width() * f64::from(self.planks)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BondOffset {
    Stacked,
    Half,
    Third,
}

impl BondOffset {
    fn fraction(self) -> f64 {
        match self {
            Self::Stacked => 0.0,
            Self::Half => 0.5,
            Self::Third => 1.0 / 3.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Laying {
    French(ModuleUnit),
    Roman(ModuleUnit),
    Herringbone(Plank),
    DiagonalHerringbone(Plank),
    Chevron(Plank),
    Basketweave(WovenPlank),
    Bond(Plank, BondOffset),
    Diagonal {
        side_millimetres: u16,
    },
    Hexagon {
        side_millimetres: u16,
    },
    Hopscotch {
        large_millimetres: u16,
        small_millimetres: u16,
    },
}

const FRENCH_PIECES: [(usize, f64, f64, f64, f64); 6] = [
    (0, 0.0, 0.0, 2.0, 3.0),
    (1, 2.0, 0.0, 2.0, 2.0),
    (2, 4.0, 0.0, 2.0, 1.0),
    (1, 4.0, 1.0, 2.0, 2.0),
    (3, 2.0, 2.0, 1.0, 1.0),
    (3, 3.0, 2.0, 1.0, 1.0),
];
const ROMAN_PIECES: [(usize, f64, f64, f64, f64); 12] = [
    (0, 0.0, 0.0, 2.0, 3.0),
    (1, 2.0, 0.0, 2.0, 2.0),
    (2, 4.0, 0.0, 2.0, 1.0),
    (0, 6.0, 0.0, 2.0, 3.0),
    (1, 8.0, 0.0, 2.0, 2.0),
    (3, 10.0, 0.0, 1.0, 1.0),
    (3, 11.0, 0.0, 1.0, 1.0),
    (1, 4.0, 1.0, 2.0, 2.0),
    (1, 10.0, 1.0, 2.0, 2.0),
    (2, 2.0, 2.0, 2.0, 1.0),
    (3, 8.0, 2.0, 1.0, 1.0),
    (3, 9.0, 2.0, 1.0, 1.0),
];
const MODULE_SIZES_IN_UNITS: [(f64, f64); 4] = [(3.0, 2.0), (2.0, 2.0), (2.0, 1.0), (1.0, 1.0)];

fn module_pieces(pieces: &[(usize, f64, f64, f64, f64)]) -> Vec<ModulePiece> {
    pieces
        .iter()
        .map(|(size_index, across, down, width, height)| ModulePiece {
            size_index: *size_index,
            across: *across,
            down: *down,
            width: *width,
            height: *height,
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct SizeShare {
    pub label: String,
    pub pieces_per_square_metre: f64,
    pub area_percent: f64,
}

impl Laying {
    fn motif(self) -> Motif {
        match self {
            Self::French(unit) => module_motif(
                &module_pieces(&FRENCH_PIECES),
                unit.millimetres(),
                6.0,
                1.0,
                3.0,
            ),
            Self::Roman(unit) => module_motif(
                &module_pieces(&ROMAN_PIECES),
                unit.millimetres(),
                12.0,
                1.0,
                3.0,
            ),
            Self::Herringbone(plank) => herringbone(plank.length(), plank.width()),
            Self::DiagonalHerringbone(plank) => {
                herringbone(plank.length(), plank.width()).rotated(FRAC_PI_4)
            }
            Self::Chevron(plank) => chevron(plank.length(), plank.width()),
            Self::Basketweave(woven) => basketweave(woven.width(), woven.planks),
            Self::Bond(plank, offset) => bond(plank.length(), plank.width(), offset.fraction()),
            Self::Diagonal { side_millimetres } => {
                let side = f64::from(side_millimetres);
                bond(side, side, 0.0).rotated(FRAC_PI_4)
            }
            Self::Hexagon { side_millimetres } => hexagon(f64::from(side_millimetres)),
            Self::Hopscotch {
                large_millimetres,
                small_millimetres,
            } => hopscotch(f64::from(large_millimetres), f64::from(small_millimetres)),
        }
    }

    const fn measure(self) -> Measure {
        match self {
            Self::French(unit) | Self::Roman(unit) => unit.measure(),
            Self::Herringbone(plank)
            | Self::DiagonalHerringbone(plank)
            | Self::Chevron(plank)
            | Self::Bond(plank, _) => plank.measure,
            Self::Basketweave(_)
            | Self::Diagonal { .. }
            | Self::Hexagon { .. }
            | Self::Hopscotch { .. } => Measure::Centimetres,
        }
    }

    fn size_labels(self) -> Vec<String> {
        let measure = self.measure();
        let pair = |long: f64, short: f64| {
            format!(
                "{} × {}{}",
                measure.length(long),
                measure.length(short),
                measure.unit_suffix()
            )
        };
        match self {
            Self::French(unit) | Self::Roman(unit) => MODULE_SIZES_IN_UNITS
                .iter()
                .map(|(long, short)| pair(long * unit.millimetres(), short * unit.millimetres()))
                .collect(),
            Self::Herringbone(plank)
            | Self::DiagonalHerringbone(plank)
            | Self::Chevron(plank)
            | Self::Bond(plank, _) => vec![pair(plank.length(), plank.width())],
            Self::Basketweave(woven) => vec![pair(woven.length(), woven.width())],
            Self::Diagonal { side_millimetres } => {
                let side = f64::from(side_millimetres);
                vec![pair(side, side)]
            }
            Self::Hexagon { side_millimetres } => vec![format!(
                "{} sides{}",
                measure.length(f64::from(side_millimetres)),
                measure.unit_suffix()
            )],
            Self::Hopscotch {
                large_millimetres,
                small_millimetres,
            } => {
                let large = f64::from(large_millimetres);
                let small = f64::from(small_millimetres);
                vec![pair(large, large), pair(small, small)]
            }
        }
    }

    #[must_use]
    pub fn size_shares(self) -> Vec<SizeShare> {
        let motif = self.motif();
        let cell_area = motif.cell_area();
        self.size_labels()
            .into_iter()
            .enumerate()
            .map(|(size_index, label)| {
                let tiles: Vec<&MotifTile> = motif
                    .tiles
                    .iter()
                    .filter(|tile| tile.size_index == size_index)
                    .collect();
                let area: f64 = tiles.iter().map(|tile| polygon_area(&tile.corners)).sum();
                let count = f64::from(u32::try_from(tiles.len()).unwrap_or(u32::MAX));
                SizeShare {
                    label,
                    pieces_per_square_metre: count / cell_area
                        * SQUARE_MILLIMETRES_PER_SQUARE_METRE,
                    area_percent: area / cell_area * 100.0,
                }
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileColouring {
    #[default]
    Stone,
    BySize,
}

const STONE_TONES: [&str; 6] = [
    "#dccbab", "#d3bf9d", "#e3d4b8", "#cfb796", "#d8c4a3", "#e7dac1",
];
const SIZE_TONES: [&str; 4] = ["#2a78d6", "#eb6834", "#1baf7a", "#eda100"];
const GROUT_TONE: &str = "#b9ad99";

fn tile_fill(colouring: TileColouring, size_index: usize, tile_number: usize) -> &'static str {
    match colouring {
        TileColouring::Stone => {
            let scrambled = tile_number.wrapping_mul(2_654_435_761).wrapping_shr(7);
            STONE_TONES
                .get(scrambled.checked_rem(STONE_TONES.len()).unwrap_or_default())
                .copied()
                .unwrap_or(GROUT_TONE)
        }
        TileColouring::BySize => SIZE_TONES.get(size_index).copied().unwrap_or(GROUT_TONE),
    }
}

fn points_attribute(tile: &MotifTile) -> String {
    tile.corners
        .iter()
        .map(|corner| format!("{:.1},{:.1}", corner.across, corner.down))
        .collect::<Vec<_>>()
        .join(" ")
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn LayingPatternView(
    #[prop(into)] laying: Signal<Laying>,
    #[prop(into)] grout_millimetres: Signal<f64>,
    #[prop(into)] colouring: Signal<TileColouring>,
    #[prop(default = 3000.0)] width_millimetres: f64,
    #[prop(default = 2000.0)] height_millimetres: f64,
) -> impl IntoView {
    let tiles = move || {
        let chosen = colouring.get();
        let grout = grout_millimetres.get();
        laying
            .get()
            .motif()
            .lay(width_millimetres, height_millimetres)
            .iter()
            .enumerate()
            .map(|(tile_number, tile)| {
                view! {
                    <polygon
                        points=points_attribute(tile)
                        fill=tile_fill(chosen, tile.size_index, tile_number)
                        stroke=GROUT_TONE
                        stroke-width=format!("{grout:.1}")
                        stroke-linejoin="round"
                    />
                }
            })
            .collect_view()
    };
    view! {
        <svg
            role="img"
            aria-label="Laying pattern preview"
            class="block w-full h-auto"
            viewBox=format!("0 0 {width_millimetres} {height_millimetres}")
        >
            <rect width=width_millimetres height=height_millimetres fill=GROUT_TONE />
            {tiles}
        </svg>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::geometry::tests::assert_covers_once;
    use super::*;

    fn shares(laying: Laying) -> Vec<f64> {
        laying
            .size_shares()
            .iter()
            .map(|share| (share.area_percent * 10.0).round() / 10.0)
            .collect()
    }

    #[test]
    fn module_patterns_cover_the_floor_exactly_once() {
        assert_covers_once(
            "french",
            &Laying::French(ModuleUnit::TwentyCentimetres).motif(),
        );
        assert_covers_once("roman", &Laying::Roman(ModuleUnit::Chateau).motif());
    }

    #[test]
    fn the_french_kit_splits_its_area_a_third_and_four_ninths() {
        assert_eq!(
            shares(Laying::French(ModuleUnit::EightInches)),
            vec![33.3, 44.4, 11.1, 11.1]
        );
        assert_eq!(
            shares(Laying::Roman(ModuleUnit::Grande)),
            vec![33.3, 44.4, 11.1, 11.1]
        );
    }

    #[test]
    fn the_french_kit_names_its_sizes_in_inches() {
        let labels: Vec<String> = Laying::French(ModuleUnit::EightInches)
            .size_shares()
            .into_iter()
            .map(|share| share.label)
            .collect();
        assert_eq!(
            labels,
            vec!["24″ × 16″", "16″ × 16″", "16″ × 8″", "8″ × 8″"]
        );
    }

    #[test]
    fn a_grande_module_lays_six_large_stones_per_nine_square_metres() {
        let large = Laying::Roman(ModuleUnit::Grande)
            .size_shares()
            .first()
            .map(|share| share.pieces_per_square_metre)
            .unwrap_or_default();
        assert!((large - 2.0 / 3.24).abs() < 1e-9, "{large}");
    }

    #[test]
    fn a_woven_plank_needs_a_width_and_a_count() {
        assert!(WovenPlank::new(0, 3).is_none());
        assert!(WovenPlank::new(100, 0).is_none());
        assert!(WovenPlank::new(100, 3).is_some());
    }

    #[test]
    fn planks_parse_from_centimetres_and_inches() {
        let close = |parsed: Result<Plank, PlankProblem>, length: f64, width: f64| {
            parsed.is_ok_and(|plank| {
                (plank.length() - length).abs() < 1e-9 && (plank.width() - width).abs() < 1e-9
            })
        };
        assert!(close(
            Plank::parse("70", "12,5", Measure::Centimetres),
            700.0,
            125.0
        ));
        assert!(close(
            Plank::parse("24", "6", Measure::Inches),
            609.6,
            152.4
        ));
    }

    #[test]
    fn planks_name_their_problem() {
        assert_eq!(
            Plank::parse("seventy", "12", Measure::Centimetres),
            Err(PlankProblem::NotANumber)
        );
        assert_eq!(
            Plank::parse("0", "0", Measure::Centimetres),
            Err(PlankProblem::TooSmall)
        );
        assert_eq!(
            Plank::parse("12", "70", Measure::Centimetres),
            Err(PlankProblem::WiderThanLong)
        );
        assert_eq!(
            Plank::parse("900", "20", Measure::Centimetres),
            Err(PlankProblem::TooLarge)
        );
    }

    #[test]
    fn any_herringbone_plank_covers_the_floor_exactly_once() {
        for (length, width) in [
            (700.0, 125.0),
            (609.6, 152.4),
            (300.0, 175.0),
            (450.0, 450.0),
        ] {
            let plank = Plank::new(length, width, Measure::Centimetres);
            assert!(plank.is_ok(), "{length} x {width}");
            if let Ok(plank) = plank {
                assert_covers_once("herringbone", &Laying::Herringbone(plank).motif());
            }
        }
    }

    proptest::proptest! {
        #[test]
        fn a_plank_is_accepted_exactly_when_it_fits(
            length in -100.0_f64..6_000.0,
            width in -100.0_f64..6_000.0,
        ) {
            let fits = length > 0.0
                && width > 0.0
                && width <= length
                && length <= LARGEST_PLANK_MILLIMETRES;
            proptest::prop_assert_eq!(Plank::new(length, width, Measure::Centimetres).is_ok(), fits);
        }

        #[test]
        fn a_parsed_plank_keeps_the_sizes_it_was_given(
            length in 1.0_f64..400.0,
            share in 0.01_f64..1.0,
        ) {
            let width = length * share;
            let parsed = Plank::parse(&length.to_string(), &width.to_string(), Measure::Centimetres);
            proptest::prop_assert!(parsed.is_ok());
            if let Ok(plank) = parsed {
                proptest::prop_assert!((plank.length() - length * 10.0).abs() < 1e-9);
                proptest::prop_assert!((plank.width() - width * 10.0).abs() < 1e-9);
            }
        }
    }
}

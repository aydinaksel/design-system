use std::f64::consts::{FRAC_PI_2, PI};

use leptos::prelude::*;

const SECTION_WIDTH_MILLIMETRES: f64 = 110.0;
const EXTRUSION_MILLIMETRES: f64 = 150.0;
const RECEDE_ACROSS: f64 = 0.5;
const RECEDE_UP: f64 = 0.32;
const EASED_RADIUS_MILLIMETRES: f64 = 1.5;
const MITRED_APRON_MILLIMETRES: f64 = 60.0;
const ARC_STEPS: u8 = 14;
const CHISEL_STEPS: u8 = 9;
const MARGIN_MILLIMETRES: f64 = 8.0;
const LIGHT: (f64, f64, f64) = (0.35, 0.8, 0.48);
const AMBIENT: f64 = 0.42;
const DIFFUSE: f64 = 0.62;
const DIMENSION_GAP_MILLIMETRES: f64 = 10.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlabThickness {
    Twenty,
    #[default]
    Thirty,
}

impl SlabThickness {
    const fn millimetres(self) -> f64 {
        match self {
            Self::Twenty => 20.0,
            Self::Thirty => 30.0,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Twenty => "2 cm",
            Self::Thirty => "3 cm",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeProfile {
    Eased,
    PencilRound,
    Bevel,
    HalfBullnose,
    FullBullnose,
    Ogee,
    Mitred,
    Chiselled,
}

impl EdgeProfile {
    pub const ALL: [Self; 8] = [
        Self::Eased,
        Self::PencilRound,
        Self::Bevel,
        Self::HalfBullnose,
        Self::FullBullnose,
        Self::Ogee,
        Self::Mitred,
        Self::Chiselled,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Eased => "Eased",
            Self::PencilRound => "Pencil Round",
            Self::Bevel => "Bevel",
            Self::HalfBullnose => "Half Bullnose",
            Self::FullBullnose => "Full Bullnose",
            Self::Ogee => "Ogee",
            Self::Mitred => "Mitred",
            Self::Chiselled => "Chiselled",
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Eased => "Square, with the sharp arrises just softened. Clean and modern.",
            Self::PencilRound => "Both corners rounded a little more. Kind to hands and hips.",
            Self::Bevel => "A 45° cut along the top corner that catches the light.",
            Self::HalfBullnose => "The top corner rounded in a full curve, the bottom left square.",
            Self::FullBullnose => {
                "The whole edge rounded into a half circle. Soft and traditional."
            }
            Self::Ogee => "An S-shaped curve, hollow then round. Classic and ornate.",
            Self::Mitred => "A strip joined at 45° below the edge, so the slab looks far thicker.",
            Self::Chiselled => "Hand-broken, rough edge with a polished top. Rustic.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    across: f64,
    up: f64,
}

const fn point(across: f64, up: f64) -> Point {
    Point { across, up }
}

fn arc(centre: Point, radius: f64, from_radians: f64, to_radians: f64) -> Vec<Point> {
    (0..=ARC_STEPS)
        .map(|step| {
            let angle =
                from_radians + (to_radians - from_radians) * f64::from(step) / f64::from(ARC_STEPS);
            point(
                centre.across + radius * angle.cos(),
                centre.up + radius * angle.sin(),
            )
        })
        .collect()
}

fn eased_bottom(edge: f64) -> Vec<Point> {
    arc(
        point(edge - EASED_RADIUS_MILLIMETRES, EASED_RADIUS_MILLIMETRES),
        EASED_RADIUS_MILLIMETRES,
        -FRAC_PI_2,
        0.0,
    )
}

fn eased_top(edge: f64, top: f64) -> Vec<Point> {
    arc(
        point(
            edge - EASED_RADIUS_MILLIMETRES,
            top - EASED_RADIUS_MILLIMETRES,
        ),
        EASED_RADIUS_MILLIMETRES,
        0.0,
        FRAC_PI_2,
    )
}

fn chisel_offset(step: u8) -> f64 {
    let scrambled = u32::from(step).wrapping_mul(2_654_435_761).wrapping_shr(16) & 0xFF;
    f64::from(scrambled) / 255.0 * 4.0
}

impl EdgeProfile {
    fn right_edge(self, thickness: f64) -> Vec<Point> {
        let edge = SECTION_WIDTH_MILLIMETRES;
        let top = thickness;
        match self {
            Self::Eased => [eased_bottom(edge), eased_top(edge, top)].concat(),
            Self::PencilRound => {
                let radius = thickness * 0.3;
                [
                    arc(point(edge - radius, radius), radius, -FRAC_PI_2, 0.0),
                    arc(point(edge - radius, top - radius), radius, 0.0, FRAC_PI_2),
                ]
                .concat()
            }
            Self::Bevel => {
                let cut = thickness / 3.0;
                [
                    eased_bottom(edge),
                    vec![point(edge, top - cut), point(edge - cut, top)],
                ]
                .concat()
            }
            Self::HalfBullnose => {
                let radius = thickness - EASED_RADIUS_MILLIMETRES;
                [
                    eased_bottom(edge),
                    arc(point(edge - radius, top - radius), radius, 0.0, FRAC_PI_2),
                ]
                .concat()
            }
            Self::FullBullnose => {
                let radius = thickness / 2.0;
                arc(point(edge - radius, radius), radius, -FRAC_PI_2, FRAC_PI_2)
            }
            Self::Ogee => {
                let hollow = thickness * 0.28;
                let round = thickness * 0.4;
                let base = top - hollow - round;
                [
                    eased_bottom(edge),
                    arc(point(edge - round, base), round, 0.0, FRAC_PI_2),
                    arc(point(edge - round, top), hollow, 3.0 * FRAC_PI_2, PI),
                ]
                .concat()
            }
            Self::Mitred => {
                let apron = MITRED_APRON_MILLIMETRES;
                [
                    vec![point(edge - thickness, top - apron)],
                    vec![point(edge, top - apron)],
                    eased_top(edge, top),
                ]
                .concat()
            }
            Self::Chiselled => (0..=CHISEL_STEPS)
                .map(|step| {
                    let height = thickness * f64::from(step) / f64::from(CHISEL_STEPS);
                    point(edge - chisel_offset(step), height)
                })
                .collect(),
        }
    }

    fn section(self, thickness: f64) -> Vec<Point> {
        let edge = self.right_edge(thickness);
        let bottom_left = match self {
            Self::Mitred => vec![
                point(0.0, 0.0),
                point(SECTION_WIDTH_MILLIMETRES - thickness, 0.0),
            ],
            _ => vec![point(0.0, 0.0)],
        };
        let top_left = point(0.0, thickness);
        [bottom_left, edge, vec![top_left]].concat()
    }

    fn seam(self, thickness: f64) -> Option<(Point, Point)> {
        (self == Self::Mitred).then(|| {
            (
                point(SECTION_WIDTH_MILLIMETRES - thickness, 0.0),
                point(SECTION_WIDTH_MILLIMETRES, thickness),
            )
        })
    }
}

fn projected(at: Point, depth: f64) -> (f64, f64) {
    (
        at.across + depth * RECEDE_ACROSS,
        -(at.up + depth * RECEDE_UP),
    )
}

fn shade(base: (f64, f64, f64), brightness: f64) -> String {
    let channel = |value: f64| (value * brightness).clamp(0.0, 255.0).round();
    format!(
        "rgb({} {} {})",
        channel(base.0),
        channel(base.1),
        channel(base.2)
    )
}

struct Face {
    corners: [(f64, f64); 4],
    fill: String,
    nearness: f64,
}

fn faces(section: &[Point], base: (f64, f64, f64)) -> Vec<Face> {
    let light_length = (LIGHT.0 * LIGHT.0 + LIGHT.1 * LIGHT.1 + LIGHT.2 * LIGHT.2).sqrt();
    let mut faces: Vec<Face> = section
        .iter()
        .zip(section.iter().cycle().skip(1))
        .filter_map(|(from, to)| {
            let run = to.across - from.across;
            let rise = to.up - from.up;
            let length = run.hypot(rise);
            if length < 1e-9 {
                return None;
            }
            let normal = (rise / length, -run / length);
            if normal.0 * RECEDE_ACROSS + normal.1 * RECEDE_UP <= 0.0 {
                return None;
            }
            let lit = (normal.0 * LIGHT.0 + normal.1 * LIGHT.1) / light_length;
            Some(Face {
                corners: [
                    projected(*from, 0.0),
                    projected(*to, 0.0),
                    projected(*to, EXTRUSION_MILLIMETRES),
                    projected(*from, EXTRUSION_MILLIMETRES),
                ],
                fill: shade(base, AMBIENT + DIFFUSE * lit.max(0.0)),
                nearness: (from.across + to.across) * RECEDE_ACROSS + (from.up + to.up) * RECEDE_UP,
            })
        })
        .collect();
    faces.sort_by(|left, right| left.nearness.total_cmp(&right.nearness));
    faces
}

fn points_attribute(corners: impl Iterator<Item = (f64, f64)>) -> String {
    corners
        .map(|(across, down)| format!("{across:.2},{down:.2}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn bounds(section: &[Point]) -> (f64, f64, f64, f64) {
    section
        .iter()
        .flat_map(|at| [projected(*at, 0.0), projected(*at, EXTRUSION_MILLIMETRES)])
        .fold(
            (
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ),
            |(left, top, right, bottom), (across, down)| {
                (
                    left.min(across),
                    top.min(down),
                    right.max(across),
                    bottom.max(down),
                )
            },
        )
}

const STONE_BASE: (f64, f64, f64) = (226.0, 214.0, 192.0);
const SECTION_FILL: &str = "rgb(236 228 212)";
const SECTION_LINE: &str = "rgb(120 108 90)";

fn profile_drawing(profile: EdgeProfile, thickness: SlabThickness) -> AnyView {
    let millimetres = thickness.millimetres();
    let section = profile.section(millimetres);
    let (left, top, right, bottom) = bounds(&section);
    let view_box = format!(
        "{:.1} {:.1} {:.1} {:.1}",
        left - MARGIN_MILLIMETRES - DIMENSION_GAP_MILLIMETRES,
        top - MARGIN_MILLIMETRES,
        right - left + 2.0 * MARGIN_MILLIMETRES + DIMENSION_GAP_MILLIMETRES,
        bottom - top + 2.0 * MARGIN_MILLIMETRES,
    );
    let shaded = faces(&section, STONE_BASE)
        .into_iter()
        .map(|face| {
            view! {
                <polygon
                    points=points_attribute(face.corners.into_iter())
                    fill=face.fill.clone()
                    stroke=face.fill
                    stroke-width="0.3"
                    stroke-linejoin="round"
                />
            }
        })
        .collect_view();
    let front = points_attribute(section.iter().map(|at| projected(*at, 0.0)));
    let seam = profile.seam(millimetres).map(|(from, to)| {
        let (from_across, from_down) = projected(from, 0.0);
        let (to_across, to_down) = projected(to, 0.0);
        view! {
            <line
                x1=from_across
                y1=from_down
                x2=to_across
                y2=to_down
                stroke=SECTION_LINE
                stroke-width="0.5"
                stroke-dasharray="2 1.5"
            />
        }
    });
    let dimension_across = -DIMENSION_GAP_MILLIMETRES / 2.0;
    view! {
        <svg
            role="img"
            aria-label=format!("{} edge on a {} slab", profile.name(), thickness.label())
            class="block w-full h-auto"
            viewBox=view_box
        >
            {shaded}
            <polygon
                points=front
                fill=SECTION_FILL
                stroke=SECTION_LINE
                stroke-width="0.5"
                stroke-linejoin="round"
            />
            {seam}
            <line
                x1=dimension_across
                y1="0"
                x2=dimension_across
                y2=-millimetres
                stroke=SECTION_LINE
                stroke-width="0.4"
            />
            <text
                x=dimension_across - 1.5
                y=-millimetres / 2.0
                font-size="5"
                fill=SECTION_LINE
                text-anchor="end"
                dominant-baseline="middle"
            >
                {thickness.label()}
            </text>
        </svg>
    }
    .into_any()
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn EdgeProfileView(
    profile: EdgeProfile,
    #[prop(into)] thickness: Signal<SlabThickness>,
) -> impl IntoView {
    move || profile_drawing(profile, thickness.get())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(section: &[Point]) -> f64 {
        section
            .iter()
            .zip(section.iter().cycle().skip(1))
            .map(|(from, to)| from.across * to.up - to.across * from.up)
            .sum::<f64>()
            / 2.0
    }

    #[test]
    fn every_section_winds_anticlockwise_with_material_inside() {
        for profile in EdgeProfile::ALL {
            for thickness in [SlabThickness::Twenty, SlabThickness::Thirty] {
                let section = profile.section(thickness.millimetres());
                assert!(area(&section) > 0.0, "{}", profile.name());
            }
        }
    }

    #[test]
    fn every_edge_runs_from_the_bottom_to_the_top_surface() {
        for profile in EdgeProfile::ALL {
            let edge = profile.right_edge(30.0);
            let last = edge.last().copied().unwrap_or(point(0.0, 0.0));
            assert!(
                (last.up - 30.0).abs() < 1e-9,
                "{} ends at {last:?}",
                profile.name()
            );
            assert!(edge.windows(2).all(|pair| pair[1].up >= pair[0].up - 1e-9));
        }
    }

    #[test]
    fn a_bullnose_is_a_half_circle_of_the_slab_thickness() {
        let edge = EdgeProfile::FullBullnose.right_edge(30.0);
        let farthest = edge.iter().map(|at| at.across).fold(f64::MIN, f64::max);
        assert!((farthest - SECTION_WIDTH_MILLIMETRES).abs() < 1e-9);
        let leftmost = edge.iter().map(|at| at.across).fold(f64::MAX, f64::min);
        assert!((SECTION_WIDTH_MILLIMETRES - leftmost - 15.0).abs() < 1e-9);
    }

    #[test]
    fn only_the_top_and_the_edge_face_the_viewer_on_a_square_slab() {
        let square = vec![
            point(0.0, 0.0),
            point(SECTION_WIDTH_MILLIMETRES, 0.0),
            point(SECTION_WIDTH_MILLIMETRES, 30.0),
            point(0.0, 30.0),
        ];
        assert_eq!(faces(&square, STONE_BASE).len(), 2);
    }
}

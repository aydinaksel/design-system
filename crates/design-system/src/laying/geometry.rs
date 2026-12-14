use std::f64::consts::FRAC_PI_4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point {
    pub across: f64,
    pub down: f64,
}

impl Point {
    pub(crate) const fn new(across: f64, down: f64) -> Self {
        Self { across, down }
    }

    fn plus(self, other: Self) -> Self {
        Self::new(self.across + other.across, self.down + other.down)
    }

    fn scaled(self, factor: f64) -> Self {
        Self::new(self.across * factor, self.down * factor)
    }

    fn rotated(self, radians: f64) -> Self {
        let (sine, cosine) = radians.sin_cos();
        Self::new(
            self.across * cosine - self.down * sine,
            self.across * sine + self.down * cosine,
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MotifTile {
    pub corners: Vec<Point>,
    pub size_index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Motif {
    pub tiles: Vec<MotifTile>,
    pub first_step: Point,
    pub second_step: Point,
}

fn rectangle(across: f64, down: f64, width: f64, height: f64, size_index: usize) -> MotifTile {
    MotifTile {
        corners: vec![
            Point::new(across, down),
            Point::new(across + width, down),
            Point::new(across + width, down + height),
            Point::new(across, down + height),
        ],
        size_index,
    }
}

pub(crate) fn polygon_area(corners: &[Point]) -> f64 {
    let twice: f64 = corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .map(|(from, to)| from.across * to.down - to.across * from.down)
        .sum();
    twice.abs() / 2.0
}

impl Motif {
    pub(crate) fn rotated(self, radians: f64) -> Self {
        Self {
            tiles: self
                .tiles
                .into_iter()
                .map(|tile| MotifTile {
                    corners: tile
                        .corners
                        .into_iter()
                        .map(|corner| corner.rotated(radians))
                        .collect(),
                    size_index: tile.size_index,
                })
                .collect(),
            first_step: self.first_step.rotated(radians),
            second_step: self.second_step.rotated(radians),
        }
    }

    pub(crate) fn cell_area(&self) -> f64 {
        (self.first_step.across * self.second_step.down
            - self.first_step.down * self.second_step.across)
            .abs()
    }

    fn steps_to(&self, point: Point) -> (f64, f64) {
        let determinant = self.first_step.across * self.second_step.down
            - self.first_step.down * self.second_step.across;
        (
            (point.across * self.second_step.down - point.down * self.second_step.across)
                / determinant,
            (self.first_step.across * point.down - self.first_step.down * point.across)
                / determinant,
        )
    }

    fn reach(&self) -> f64 {
        let farthest_corner = self
            .tiles
            .iter()
            .flat_map(|tile| tile.corners.iter())
            .map(|corner| corner.across.hypot(corner.down))
            .fold(0.0, f64::max);
        farthest_corner
            + self.first_step.across.hypot(self.first_step.down)
            + self.second_step.across.hypot(self.second_step.down)
    }

    pub(crate) fn lay(&self, width: f64, height: f64) -> Vec<MotifTile> {
        let margin = self.reach();
        let corners = [
            Point::new(-margin, -margin),
            Point::new(width + margin, -margin),
            Point::new(-margin, height + margin),
            Point::new(width + margin, height + margin),
        ];
        let steps: Vec<(f64, f64)> = corners
            .iter()
            .map(|corner| self.steps_to(*corner))
            .collect();
        let range = |pick: fn(&(f64, f64)) -> f64| {
            let low = steps.iter().map(pick).fold(f64::INFINITY, f64::min).floor();
            let high = steps
                .iter()
                .map(pick)
                .fold(f64::NEG_INFINITY, f64::max)
                .ceil();
            (whole(low)..=whole(high)).map(f64::from)
        };
        let firsts: Vec<f64> = range(|step| step.0).collect();
        let seconds: Vec<f64> = range(|step| step.1).collect();
        firsts
            .iter()
            .flat_map(|first| seconds.iter().map(move |second| (*first, *second)))
            .flat_map(|(first, second)| {
                let shift = self
                    .first_step
                    .scaled(first)
                    .plus(self.second_step.scaled(second));
                self.tiles.iter().map(move |tile| MotifTile {
                    corners: tile
                        .corners
                        .iter()
                        .map(|corner| corner.plus(shift))
                        .collect(),
                    size_index: tile.size_index,
                })
            })
            .filter(|tile| overlaps_area(&tile.corners, width, height))
            .collect()
    }
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "the value is a whole number of repeats, clamped to a small range first"
)]
fn whole(value: f64) -> i32 {
    value.clamp(-10_000.0, 10_000.0) as i32
}

fn overlaps_area(corners: &[Point], width: f64, height: f64) -> bool {
    let fold = |pick: fn(&Point) -> f64, start: f64, choose: fn(f64, f64) -> f64| {
        corners.iter().map(pick).fold(start, choose)
    };
    let left = fold(|point| point.across, f64::INFINITY, f64::min);
    let right = fold(|point| point.across, f64::NEG_INFINITY, f64::max);
    let top = fold(|point| point.down, f64::INFINITY, f64::min);
    let bottom = fold(|point| point.down, f64::NEG_INFINITY, f64::max);
    right > 0.0 && left < width && bottom > 0.0 && top < height
}

pub(crate) struct ModulePiece {
    pub size_index: usize,
    pub across: f64,
    pub down: f64,
    pub width: f64,
    pub height: f64,
}

pub(crate) fn module_motif(
    pieces: &[ModulePiece],
    unit: f64,
    repeat_width: f64,
    row_shift: f64,
    repeat_height: f64,
) -> Motif {
    Motif {
        tiles: pieces
            .iter()
            .map(|piece| {
                rectangle(
                    piece.across * unit,
                    piece.down * unit,
                    piece.width * unit,
                    piece.height * unit,
                    piece.size_index,
                )
            })
            .collect(),
        first_step: Point::new(repeat_width * unit, 0.0),
        second_step: Point::new(row_shift * unit, repeat_height * unit),
    }
}

pub(crate) fn herringbone(length: f64, width: f64) -> Motif {
    Motif {
        tiles: vec![
            rectangle(0.0, 0.0, length, width, 0),
            rectangle(0.0, width, width, length, 0),
        ],
        first_step: Point::new(width, width),
        second_step: Point::new(2.0 * length, 0.0),
    }
}

pub(crate) fn chevron(length: f64, width: f64) -> Motif {
    let reach = length * FRAC_PI_4.cos();
    let thickness = width * std::f64::consts::SQRT_2;
    let arm = |start: f64, rise: f64, size_index: usize| MotifTile {
        corners: vec![
            Point::new(start, 0.0),
            Point::new(start + reach, rise),
            Point::new(start + reach, rise + thickness),
            Point::new(start, thickness),
        ],
        size_index,
    };
    let left = arm(0.0, -reach, 0);
    let right = MotifTile {
        corners: vec![
            Point::new(reach, -reach),
            Point::new(2.0 * reach, 0.0),
            Point::new(2.0 * reach, thickness),
            Point::new(reach, thickness - reach),
        ],
        size_index: 0,
    };
    Motif {
        tiles: vec![left, right],
        first_step: Point::new(2.0 * reach, 0.0),
        second_step: Point::new(0.0, thickness),
    }
}

pub(crate) fn basketweave(width: f64, planks: u8) -> Motif {
    let block = width * f64::from(planks);
    let lying = (0..planks).map(|plank| rectangle(0.0, f64::from(plank) * width, block, width, 0));
    let standing =
        (0..planks).map(|plank| rectangle(block + f64::from(plank) * width, 0.0, width, block, 0));
    Motif {
        tiles: lying.chain(standing).collect(),
        first_step: Point::new(2.0 * block, 0.0),
        second_step: Point::new(block, block),
    }
}

pub(crate) fn bond(length: f64, width: f64, offset_fraction: f64) -> Motif {
    Motif {
        tiles: vec![rectangle(0.0, 0.0, length, width, 0)],
        first_step: Point::new(length, 0.0),
        second_step: Point::new(length * offset_fraction, width),
    }
}

pub(crate) fn hexagon(side: f64) -> Motif {
    let corners = (0..6_u8)
        .map(|corner| {
            let angle =
                std::f64::consts::FRAC_PI_6 + std::f64::consts::FRAC_PI_3 * f64::from(corner);
            Point::new(side * angle.cos(), side * angle.sin())
        })
        .collect();
    let across = side * 3.0_f64.sqrt();
    Motif {
        tiles: vec![MotifTile {
            corners,
            size_index: 0,
        }],
        first_step: Point::new(across, 0.0),
        second_step: Point::new(across / 2.0, side * 1.5),
    }
}

pub(crate) fn hopscotch(large: f64, small: f64) -> Motif {
    Motif {
        tiles: vec![
            rectangle(0.0, 0.0, large, large, 0),
            rectangle(large, 0.0, small, small, 1),
        ],
        first_step: Point::new(large, small),
        second_step: Point::new(-small, large),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn contains(corners: &[Point], point: Point) -> bool {
        let mut inside = false;
        for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            let crosses = (from.down > point.down) != (to.down > point.down);
            if crosses {
                let meet = from.across
                    + (point.down - from.down) * (to.across - from.across) / (to.down - from.down);
                if point.across < meet {
                    inside = !inside;
                }
            }
        }
        inside
    }

    pub(crate) fn assert_covers_once(name: &str, motif: &Motif) {
        let tile_area: f64 = motif
            .tiles
            .iter()
            .map(|tile| polygon_area(&tile.corners))
            .sum();
        assert!(
            (tile_area - motif.cell_area()).abs() < 1e-6 * motif.cell_area(),
            "{name}: tiles cover {tile_area}, the repeat is {}",
            motif.cell_area()
        );
        let laid = motif.lay(1000.0, 800.0);
        for step_across in 0..40 {
            for step_down in 0..32 {
                let point = Point::new(
                    f64::from(step_across) * 24.7 + 3.1,
                    f64::from(step_down) * 24.3 + 2.9,
                );
                let covering = laid
                    .iter()
                    .filter(|tile| contains(&tile.corners, point))
                    .count();
                assert_eq!(covering, 1, "{name}: {point:?} is covered {covering} times");
            }
        }
    }

    #[test]
    fn simple_patterns_cover_the_floor_exactly_once() {
        let motifs = [
            ("herringbone", herringbone(600.0, 200.0)),
            ("long herringbone", herringbone(900.0, 150.0)),
            (
                "diagonal herringbone",
                herringbone(600.0, 150.0).rotated(FRAC_PI_4),
            ),
            ("chevron", chevron(600.0, 150.0)),
            ("basketweave", basketweave(100.0, 3)),
            ("half bond", bond(600.0, 300.0, 0.5)),
            ("third bond", bond(600.0, 300.0, 1.0 / 3.0)),
            ("diagonal", bond(400.0, 400.0, 0.0).rotated(FRAC_PI_4)),
            ("hexagon", hexagon(120.0)),
            ("hopscotch", hopscotch(400.0, 200.0)),
        ];
        for (name, motif) in motifs {
            assert_covers_once(name, &motif);
        }
    }
}

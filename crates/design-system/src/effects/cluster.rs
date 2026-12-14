use super::space::{add, length, rotate_about_vertical, scale, subtract, Vector};

pub(crate) const LEADER_RADIUS: f32 = 1.7;
const MEMBER_COUNT: usize = 46;
const SMALLEST_MEMBER_RADIUS: f32 = 0.45;
const LARGEST_MEMBER_RADIUS: f32 = 1.35;
const NEAREST_HOME_DISTANCE: f32 = 2.6;
const FARTHEST_HOME_DISTANCE: f32 = 6.0;
const LEADER_STIFFNESS: f32 = 26.0;
const LEADER_DAMPING: f32 = 9.0;
const LOOSEST_MEMBER_STIFFNESS: f32 = 3.0;
const TIGHTEST_MEMBER_STIFFNESS: f32 = 9.0;
const MEMBER_DAMPING: f32 = 2.6;
const SWIRL_RADIANS_PER_SECOND: f32 = 0.35;
const SEPARATION_ROUNDS: usize = 2;
const FIRST_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

struct Random(u64);

impl Random {
    fn fraction(&mut self) -> f32 {
        self.0 ^= self.0.wrapping_shl(13);
        self.0 ^= self.0.wrapping_shr(7);
        self.0 ^= self.0.wrapping_shl(17);
        f32::from(u16::try_from(self.0.wrapping_shr(48)).unwrap_or(u16::MAX)) / f32::from(u16::MAX)
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.fraction()
    }

    fn direction(&mut self) -> Vector {
        let height = self.between(-1.0, 1.0);
        let angle = self.between(0.0, std::f32::consts::TAU);
        let ring = (1.0 - height * height).max(0.0).sqrt();
        [ring * angle.cos(), height, ring * angle.sin()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Body {
    pub position: Vector,
    pub velocity: Vector,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
struct Member {
    body: Body,
    home: Vector,
    stiffness: f32,
}

pub(crate) struct Cluster {
    leader: Body,
    members: Vec<Member>,
}

fn spring(body: &mut Body, target: Vector, stiffness: f32, damping: f32, delta_seconds: f32) {
    let pull = scale(subtract(target, body.position), stiffness);
    let drag = scale(body.velocity, damping);
    body.velocity = add(body.velocity, scale(subtract(pull, drag), delta_seconds));
    body.position = add(body.position, scale(body.velocity, delta_seconds));
}

fn overlap(first: &Body, second: &Body) -> Option<(Vector, f32)> {
    let apart = subtract(second.position, first.position);
    let distance = length(apart);
    let depth = first.radius + second.radius - distance;
    if depth <= 0.0 {
        return None;
    }
    let normal = if distance > f32::EPSILON {
        scale(apart, 1.0 / distance)
    } else {
        [0.0, 1.0, 0.0]
    };
    Some((normal, depth))
}

impl Cluster {
    pub(crate) fn new() -> Self {
        let mut random = Random(FIRST_SEED);
        let members = (0..MEMBER_COUNT)
            .map(|_| {
                let home = scale(
                    random.direction(),
                    random.between(NEAREST_HOME_DISTANCE, FARTHEST_HOME_DISTANCE),
                );
                Member {
                    body: Body {
                        position: scale(home, 1.6),
                        velocity: [0.0; 3],
                        radius: random.between(SMALLEST_MEMBER_RADIUS, LARGEST_MEMBER_RADIUS),
                    },
                    home,
                    stiffness: random.between(LOOSEST_MEMBER_STIFFNESS, TIGHTEST_MEMBER_STIFFNESS),
                }
            })
            .collect();
        Self {
            leader: Body {
                position: [0.0; 3],
                velocity: [0.0; 3],
                radius: LEADER_RADIUS,
            },
            members,
        }
    }

    pub(crate) fn leader(&self) -> Body {
        self.leader
    }

    pub(crate) fn members(&self) -> impl Iterator<Item = Body> + '_ {
        self.members.iter().map(|member| member.body)
    }

    fn separate(&mut self) {
        let leader = self.leader;
        for member in &mut self.members {
            if let Some((normal, depth)) = overlap(&leader, &member.body) {
                member.body.position = add(member.body.position, scale(normal, depth));
            }
        }
        for first_index in 0..self.members.len() {
            let (earlier, later) = self.members.split_at_mut(first_index.saturating_add(1));
            let Some(first) = earlier.last_mut() else {
                continue;
            };
            for second in later {
                let Some((normal, depth)) = overlap(&first.body, &second.body) else {
                    continue;
                };
                let half = scale(normal, depth / 2.0);
                first.body.position = subtract(first.body.position, half);
                second.body.position = add(second.body.position, half);
            }
        }
    }

    pub(crate) fn step(&mut self, target: Vector, seconds: f32, delta_seconds: f32) {
        spring(
            &mut self.leader,
            target,
            LEADER_STIFFNESS,
            LEADER_DAMPING,
            delta_seconds,
        );
        let swirl = seconds * SWIRL_RADIANS_PER_SECOND;
        let centre = self.leader.position;
        for member in &mut self.members {
            let home = add(centre, rotate_about_vertical(member.home, swirl));
            spring(
                &mut member.body,
                home,
                member.stiffness,
                MEMBER_DAMPING,
                delta_seconds,
            );
        }
        for _ in 0..SEPARATION_ROUNDS {
            self.separate();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_SECONDS: f32 = 1.0 / 60.0;

    fn settle(cluster: &mut Cluster, target: Vector, frames: u16) {
        for frame in 0..frames {
            cluster.step(target, f32::from(frame) * FRAME_SECONDS, FRAME_SECONDS);
        }
    }

    #[test]
    fn the_leader_comes_to_rest_on_its_target() {
        let mut cluster = Cluster::new();
        let target = [4.0, -2.0, 0.0];
        settle(&mut cluster, target, 600);
        assert!(length(subtract(cluster.leader().position, target)) < 0.05);
    }

    #[test]
    fn members_gather_around_the_leader_without_overlapping_it() {
        let mut cluster = Cluster::new();
        let target = [-3.0, 1.0, 0.0];
        settle(&mut cluster, target, 900);
        let leader = cluster.leader();
        for member in cluster.members() {
            let distance = length(subtract(member.position, leader.position));
            assert!(distance < FARTHEST_HOME_DISTANCE * 2.0, "{distance}");
            assert!(
                distance >= leader.radius + member.radius - 0.05,
                "{distance}"
            );
        }
    }

    #[test]
    fn the_same_cluster_is_built_every_time() {
        let first: Vec<Body> = Cluster::new().members().collect();
        let second: Vec<Body> = Cluster::new().members().collect();
        assert_eq!(first, second);
    }

    #[test]
    fn random_fractions_stay_in_the_unit_range() {
        let mut random = Random(FIRST_SEED);
        assert!((0..1000)
            .map(|_| random.fraction())
            .all(|fraction| (0.0..=1.0).contains(&fraction)));
    }
}

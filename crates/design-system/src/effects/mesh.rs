use std::f32::consts::{PI, TAU};

pub(crate) struct SphereMesh {
    pub positions: Vec<f32>,
    pub indices: Vec<u16>,
}

fn fraction(step: u16, steps: u16) -> f32 {
    f32::from(step) / f32::from(steps.max(1))
}

pub(crate) fn unit_sphere(rings: u16, segments: u16) -> SphereMesh {
    let positions = (0..=rings)
        .flat_map(|ring| {
            let polar = fraction(ring, rings) * PI;
            (0..=segments).flat_map(move |segment| {
                let around = fraction(segment, segments) * TAU;
                [
                    polar.sin() * around.cos(),
                    polar.cos(),
                    polar.sin() * around.sin(),
                ]
            })
        })
        .collect();
    let row = segments.saturating_add(1);
    let corner = |ring: u16, segment: u16| ring.saturating_mul(row).saturating_add(segment);
    let indices = (0..rings)
        .flat_map(|ring| {
            (0..segments).flat_map(move |segment| {
                let top_left = corner(ring, segment);
                let top_right = corner(ring, segment.saturating_add(1));
                let bottom_left = corner(ring.saturating_add(1), segment);
                let bottom_right = corner(ring.saturating_add(1), segment.saturating_add(1));
                [
                    top_left,
                    top_right,
                    bottom_left,
                    top_right,
                    bottom_right,
                    bottom_left,
                ]
            })
        })
        .collect();
    SphereMesh { positions, indices }
}

#[cfg(test)]
mod tests {
    use super::unit_sphere;

    #[test]
    fn every_vertex_lies_on_the_unit_sphere() {
        let mesh = unit_sphere(12, 18);
        let (points, _remainder) = mesh.positions.as_chunks::<3>();
        for &[x, y, z] in points {
            let radius = (x * x + y * y + z * z).sqrt();
            assert!((radius - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn two_triangles_cover_each_cell_and_stay_in_range() {
        let mesh = unit_sphere(12, 18);
        assert_eq!(mesh.indices.len(), 12 * 18 * 6);
        let vertex_count = mesh.positions.len() / 3;
        assert!(mesh
            .indices
            .iter()
            .all(|index| usize::from(*index) < vertex_count));
    }

    #[test]
    fn triangles_face_outwards() {
        let mesh = unit_sphere(12, 18);
        let point = |index: u16| {
            let start = usize::from(index) * 3;
            [
                mesh.positions[start],
                mesh.positions[start + 1],
                mesh.positions[start + 2],
            ]
        };
        let triangle = &mesh.indices[18 * 6 * 5..18 * 6 * 5 + 3];
        let [first, second, third] = [point(triangle[0]), point(triangle[1]), point(triangle[2])];
        let edge_one = [
            second[0] - first[0],
            second[1] - first[1],
            second[2] - first[2],
        ];
        let edge_two = [
            third[0] - first[0],
            third[1] - first[1],
            third[2] - first[2],
        ];
        let normal = [
            edge_one[1] * edge_two[2] - edge_one[2] * edge_two[1],
            edge_one[2] * edge_two[0] - edge_one[0] * edge_two[2],
            edge_one[0] * edge_two[1] - edge_one[1] * edge_two[0],
        ];
        let outward = normal[0] * first[0] + normal[1] * first[1] + normal[2] * first[2];
        assert!(outward > 0.0, "{outward}");
    }
}

pub(crate) type Vector = [f32; 3];

pub(crate) fn add(left: Vector, right: Vector) -> Vector {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

pub(crate) fn subtract(left: Vector, right: Vector) -> Vector {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

pub(crate) fn scale(vector: Vector, factor: f32) -> Vector {
    vector.map(|component| component * factor)
}

pub(crate) fn length(vector: Vector) -> f32 {
    (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt()
}

pub(crate) fn rotate_about_vertical(vector: Vector, radians: f32) -> Vector {
    let (sine, cosine) = radians.sin_cos();
    [
        vector[0] * cosine + vector[2] * sine,
        vector[1],
        vector[2] * cosine - vector[0] * sine,
    ]
}

pub(crate) struct Camera {
    pub field_of_view_radians: f32,
    pub distance: f32,
}

impl Camera {
    pub(crate) fn half_extent(&self, aspect: f32) -> (f32, f32) {
        let half_height = self.distance * (self.field_of_view_radians / 2.0).tan();
        (half_height * aspect, half_height)
    }

    pub(crate) fn position(&self) -> Vector {
        [0.0, 0.0, self.distance]
    }

    pub(crate) fn view_projection(&self, aspect: f32) -> [f32; 16] {
        const NEAR: f32 = 0.5;
        const FAR: f32 = 200.0;
        let focal = 1.0 / (self.field_of_view_radians / 2.0).tan();
        let depth = 1.0 / (NEAR - FAR);
        let camera_z = -self.distance;
        [
            focal / aspect,
            0.0,
            0.0,
            0.0,
            0.0,
            focal,
            0.0,
            0.0,
            0.0,
            0.0,
            (FAR + NEAR) * depth,
            -1.0,
            0.0,
            0.0,
            (FAR + NEAR) * depth * camera_z + 2.0 * FAR * NEAR * depth,
            -camera_z,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(matrix: &[f32; 16], point: Vector) -> (f32, f32, f32) {
        let column = |index: usize| {
            matrix[index] * point[0]
                + matrix[index.wrapping_add(4)] * point[1]
                + matrix[index.wrapping_add(8)] * point[2]
                + matrix[index.wrapping_add(12)]
        };
        let homogeneous = column(3);
        (
            column(0) / homogeneous,
            column(1) / homogeneous,
            column(2) / homogeneous,
        )
    }

    #[test]
    fn the_point_in_front_of_the_camera_lands_in_the_middle() {
        let camera = Camera {
            field_of_view_radians: 0.8,
            distance: 30.0,
        };
        let (across, down, depth) = project(&camera.view_projection(1.5), [0.0, 0.0, 0.0]);
        assert!(across.abs() < 1e-5 && down.abs() < 1e-5);
        assert!(depth > -1.0 && depth < 1.0);
        assert!((camera.position()[2] - 30.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_visible_edge_projects_to_the_edge_of_the_screen() {
        let camera = Camera {
            field_of_view_radians: 0.8,
            distance: 30.0,
        };
        let aspect = 1.5;
        let (half_width, half_height) = camera.half_extent(aspect);
        let matrix = camera.view_projection(aspect);
        let (across, _, _) = project(&matrix, [half_width, 0.0, 0.0]);
        let (_, down, _) = project(&matrix, [0.0, half_height, 0.0]);
        assert!((across - 1.0).abs() < 1e-4, "{across}");
        assert!((down - 1.0).abs() < 1e-4, "{down}");
    }

    #[test]
    fn a_quarter_turn_swaps_the_horizontal_axes() {
        let turned = rotate_about_vertical([1.0, 2.0, 0.0], std::f32::consts::FRAC_PI_2);
        assert!(turned[0].abs() < 1e-6 && (turned[2] + 1.0).abs() < 1e-6);
        assert!((turned[1] - 2.0).abs() < 1e-6);
    }
}

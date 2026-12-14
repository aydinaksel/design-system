#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    red: u8,
    green: u8,
    blue: u8,
}

impl Rgb {
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    #[must_use]
    pub fn css(self) -> String {
        format!("rgb({} {} {})", self.red, self.green, self.blue)
    }

    #[cfg(any(test, feature = "hydrate"))]
    pub(crate) fn unit(self) -> [f32; 3] {
        [self.red, self.green, self.blue].map(|channel| f32::from(channel) / 255.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Rgb;

    #[test]
    fn channels_scale_to_the_unit_range() {
        let [red, green, blue] = Rgb::new(255, 0, 51).unit();
        assert!((red - 1.0).abs() < f32::EPSILON);
        assert!(green.abs() < f32::EPSILON);
        assert!((blue - 0.2).abs() < f32::EPSILON);
    }

    #[test]
    fn css_uses_the_space_separated_form() {
        assert_eq!(Rgb::new(16, 52, 43).css(), "rgb(16 52 43)");
    }
}

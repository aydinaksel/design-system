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

    #[must_use]
    pub fn mix(self, other: Self, amount: f32) -> Self {
        let blend = |from: u8, to: u8| {
            let mixed =
                f32::from(from) + (f32::from(to) - f32::from(from)) * amount.clamp(0.0, 1.0);
            channel(mixed)
        };
        Self::new(
            blend(self.red, other.red),
            blend(self.green, other.green),
            blend(self.blue, other.blue),
        )
    }

    #[cfg(any(test, feature = "hydrate"))]
    pub(crate) fn unit(self) -> [f32; 3] {
        [self.red, self.green, self.blue].map(|channel| f32::from(channel) / 255.0)
    }
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is rounded and clamped to a colour channel's range first"
)]
fn channel(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::Rgb;

    #[test]
    fn mixing_halfway_lands_between_the_two() {
        assert_eq!(
            Rgb::new(0, 100, 255).mix(Rgb::new(100, 200, 55), 0.5),
            Rgb::new(50, 150, 155)
        );
        assert_eq!(
            Rgb::new(10, 20, 30).mix(Rgb::new(90, 80, 70), 2.0),
            Rgb::new(90, 80, 70)
        );
    }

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

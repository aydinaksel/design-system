use super::surface::Frame;

const FOLLOW_RATE: f32 = 4.0;
const PRESENCE_RATE: f32 = 1.5;

fn approach(current: f32, target: f32, rate: f32, delta_seconds: f32) -> f32 {
    current + (target - current) * (1.0 - (-rate * delta_seconds).exp())
}

pub(crate) struct SmoothedPointer {
    pub across: f32,
    pub down: f32,
    pub presence: f32,
}

impl SmoothedPointer {
    pub(crate) const fn centred() -> Self {
        Self {
            across: 0.5,
            down: 0.5,
            presence: 0.0,
        }
    }

    pub(crate) fn follow(&mut self, frame: &Frame) {
        let presence_target = if frame.pointer.is_some() { 1.0 } else { 0.0 };
        self.presence = approach(
            self.presence,
            presence_target,
            PRESENCE_RATE,
            frame.delta_seconds,
        );
        if let Some(pointer) = frame.pointer {
            self.across = approach(
                self.across,
                pointer.across,
                FOLLOW_RATE,
                frame.delta_seconds,
            );
            self.down = approach(self.down, pointer.down, FOLLOW_RATE, frame.delta_seconds);
        }
    }
}

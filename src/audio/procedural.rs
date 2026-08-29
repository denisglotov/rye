//! Procedural audio helpers and sound wave synthesis utilities.

pub struct ProceduralTone {
    pub frequency: f32,
    pub amplitude: f32,
}

impl ProceduralTone {
    pub fn new(frequency: f32, amplitude: f32) -> Self {
        Self {
            frequency,
            amplitude,
        }
    }
}

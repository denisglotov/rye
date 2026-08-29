//! Environment module coordinating time-of-day, sky rendering, and weather dynamics.

pub mod sky;
pub mod time_of_day;
pub mod weather;

pub use sky::SkyRenderer;
pub use time_of_day::{sample_atmosphere, AtmosphereData, TimePreset};
pub use weather::WindState;

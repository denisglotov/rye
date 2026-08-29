//! Configuration constants and parameters for the Rye Zen Simulation.

/// Application title and version
pub const APP_NAME: &str = "Rye";
pub const APP_VERSION: &str = "0.1.0";

/// Default window dimensions
pub const DEFAULT_WINDOW_WIDTH: i32 = 1024;
pub const DEFAULT_WINDOW_HEIGHT: i32 = 768;

/// Rye field generation parameters (dense, realistic simulation)
pub const RYE_LAYERS: usize = 6;
pub const STALKS_PER_LAYER: usize = 1250;
pub const TOTAL_STALKS: usize = RYE_LAYERS * STALKS_PER_LAYER;

/// Maximum number of drifting particle instances (seeds/fireflies)
pub const MAX_PARTICLES: usize = 120;

/// Wind physics parameters
pub const BASE_WIND_SPEED_DEFAULT: f32 = 1.0;
pub const MIN_WIND_SPEED: f32 = 0.2;
pub const MAX_WIND_SPEED: f32 = 2.5;

/// UI auto-fade timeout in seconds
pub const UI_INACTIVITY_FADE_SECONDS: f32 = 3.0;

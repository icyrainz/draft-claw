use std::env;

use super::screen::ScreenRect;

/// Screen configuration for different resolutions.
/// Default is 1920x1080, but can be configured via environment variables.
pub struct ScreenConfig {
    pub card_positions: Vec<ScreenRect>,
    pub deck_positions: Vec<(ScreenRect, ScreenRect)>,
    pub pick_num_position: ScreenRect,
}

impl ScreenConfig {
    /// Creates a default configuration for 1920x1080 resolution
    pub fn default_1920x1080() -> Self {
        ScreenConfig {
            card_positions: vec![
                ScreenRect::new(393, 250, 160, 14),
                ScreenRect::new(615, 250, 160, 14),
                ScreenRect::new(839, 250, 160, 14),
                ScreenRect::new(1062, 250, 160, 14),
                ScreenRect::new(393, 565, 160, 14),
                ScreenRect::new(615, 565, 160, 14),
                ScreenRect::new(839, 565, 160, 14),
                ScreenRect::new(1062, 565, 160, 14),
                ScreenRect::new(393, 880, 160, 14),
                ScreenRect::new(615, 880, 160, 14),
                ScreenRect::new(839, 880, 160, 14),
                ScreenRect::new(1062, 880, 160, 14),
            ],
            deck_positions: vec![],
            pick_num_position: ScreenRect::new(1055, 1008, 185, 31),
        }
    }

    /// Loads configuration from environment variables or returns default.
    ///
    /// Environment variables:
    /// - SCREEN_WIDTH: Screen width (default: 1920)
    /// - SCREEN_HEIGHT: Screen height (default: 1080)
    ///
    /// Currently only 1920x1080 is fully supported. Other resolutions will scale
    /// from the 1920x1080 baseline.
    pub fn from_env() -> Self {
        let width: u32 = env::var("SCREEN_WIDTH")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1920);

        let height: u32 = env::var("SCREEN_HEIGHT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1080);

        if width == 1920 && height == 1080 {
            return Self::default_1920x1080();
        }

        // For other resolutions, scale from 1920x1080
        Self::scaled(width, height)
    }

    /// Creates a scaled configuration for different resolutions.
    /// Scales from the 1920x1080 baseline.
    fn scaled(target_width: u32, target_height: u32) -> Self {
        let base_config = Self::default_1920x1080();
        let scale_x = target_width as f64 / 1920.0;
        let scale_y = target_height as f64 / 1080.0;

        ScreenConfig {
            card_positions: base_config
                .card_positions
                .iter()
                .map(|rect| rect.scaled(scale_x, scale_y))
                .collect(),
            deck_positions: base_config
                .deck_positions
                .iter()
                .map(|(r1, r2)| (r1.scaled(scale_x, scale_y), r2.scaled(scale_x, scale_y)))
                .collect(),
            pick_num_position: base_config.pick_num_position.scaled(scale_x, scale_y),
        }
    }
}

impl ScreenRect {
    /// Creates a new scaled version of this rectangle
    fn scaled(&self, scale_x: f64, scale_y: f64) -> ScreenRect {
        ScreenRect::new(
            (self.x as f64 * scale_x).round() as i32,
            (self.y as f64 * scale_y).round() as i32,
            (self.width as f64 * scale_x).round() as i32,
            (self.height as f64 * scale_y).round() as i32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ScreenConfig::default_1920x1080();
        assert_eq!(config.card_positions.len(), 12);
        assert_eq!(config.pick_num_position.x, 1055);
    }

    #[test]
    fn test_scaling() {
        let config = ScreenConfig::scaled(1280, 720);
        // First card position should be scaled
        // Original: (393, 250, 160, 14)
        // Scaled by 2/3: (262, 167, 107, 9)
        assert_eq!(config.card_positions[0].x, 262);
        assert_eq!(config.card_positions[0].y, 167);
    }
}

use image::Rgb;
use serde::{Deserialize, Serialize};

/// Available visual effects for ASCII rendering
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    /// No effect, standard grayscale
    None,
    /// Rainbow colors based on pixel position
    Rainbow,
    /// Rainbow that pulses/shifts over time
    PulsingRainbow,
    /// Classic Matrix movie effect (green on black)
    Matrix,
    /// Heat map from blue (cold) to red (hot)
    HeatMap,
    /// Synthwave aesthetic (pink/purple/cyan)
    Synthwave,
}

impl Default for Effect {
    fn default() -> Self {
        Effect::None
    }
}

impl Effect {
    /// Convert from string for CLI/config parsing
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "none" => Some(Effect::None),
            "rainbow" => Some(Effect::Rainbow),
            "pulsing-rainbow" | "pulsing_rainbow" => Some(Effect::PulsingRainbow),
            "matrix" => Some(Effect::Matrix),
            "heatmap" | "heat-map" | "heat_map" => Some(Effect::HeatMap),
            "synthwave" => Some(Effect::Synthwave),
            _ => None,
        }
    }

    /// Get the background color for this effect
    pub fn background_color(&self, invert: bool) -> Rgb<u8> {
        match self {
            Effect::Matrix => Rgb([0, 0, 0]), // Black background for Matrix
            _ => {
                if invert {
                    Rgb([255, 255, 255])
                } else {
                    Rgb([40, 42, 54]) // Dark background
                }
            }
        }
    }

    /// Apply the effect to get a text color based on greyscale value, position, and frame
    ///
    /// # Arguments
    /// * `greyscale` - The greyscale value (0.0 - 1.0)
    /// * `x` - Horizontal position (normalized 0.0 - 1.0)
    /// * `y` - Vertical position (normalized 0.0 - 1.0)
    /// * `frame` - Frame number for temporal effects
    /// * `invert` - Whether colors are inverted
    pub fn apply_color(
        &self,
        greyscale: f32,
        x: f32,
        y: f32,
        frame: u64,
        invert: bool,
    ) -> Rgb<u8> {
        match self {
            Effect::None => {
                // Standard grayscale
                if invert {
                    Rgb([0, 0, 0])
                } else {
                    Rgb([255, 255, 255])
                }
            }
            Effect::Rainbow => {
                // Rainbow based on horizontal position
                let hue = x * 360.0;
                let rgb = hsv_to_rgb(hue, 1.0, greyscale);
                Rgb([rgb.0, rgb.1, rgb.2])
            }
            Effect::PulsingRainbow => {
                // Rainbow that shifts over time (slower animation for smoother terminal display)
                let time_offset = (frame as f32 * 0.5) % 360.0;  // Slowed from 2.0 to 0.5
                let hue = (x * 360.0 + time_offset) % 360.0;
                let saturation = 0.9;  // Fixed saturation - no pulse to reduce flicker
                let rgb = hsv_to_rgb(hue, saturation, greyscale);
                Rgb([rgb.0, rgb.1, rgb.2])
            }
            Effect::Matrix => {
                // Green on black, brighter green for brighter pixels
                let green = (greyscale * 255.0) as u8;
                Rgb([0, green, 0])
            }
            Effect::HeatMap => {
                // Blue (cold) to red (hot) heat map
                heat_map_color(greyscale)
            }
            Effect::Synthwave => {
                // Synthwave aesthetic: pink/purple/cyan
                synthwave_color(greyscale, y)
            }
        }
    }
}

/// Convert HSV to RGB
/// H: 0-360, S: 0-1, V: 0-1
/// Returns (R, G, B) in 0-255 range
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    (
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

/// Heat map color gradient (blue -> cyan -> green -> yellow -> red)
fn heat_map_color(value: f32) -> Rgb<u8> {
    let value = value.clamp(0.0, 1.0);

    if value < 0.25 {
        // Blue to cyan
        let t = value / 0.25;
        Rgb([0, (t * 255.0) as u8, 255])
    } else if value < 0.5 {
        // Cyan to green
        let t = (value - 0.25) / 0.25;
        Rgb([0, 255, ((1.0 - t) * 255.0) as u8])
    } else if value < 0.75 {
        // Green to yellow
        let t = (value - 0.5) / 0.25;
        Rgb([(t * 255.0) as u8, 255, 0])
    } else {
        // Yellow to red
        let t = (value - 0.75) / 0.25;
        Rgb([255, ((1.0 - t) * 255.0) as u8, 0])
    }
}

/// Synthwave color gradient (cyan -> purple -> pink)
fn synthwave_color(value: f32, y_pos: f32) -> Rgb<u8> {
    let value = value.clamp(0.0, 1.0);

    // Mix between cyan at top and pink at bottom
    let base_hue = 180.0 + (1.0 - y_pos) * 120.0; // 180 (cyan) to 300 (magenta)
    let hue = (base_hue + value * 30.0) % 360.0;
    let saturation = 0.8 + value * 0.2;
    let brightness = value;

    let rgb = hsv_to_rgb(hue, saturation, brightness);
    Rgb([rgb.0, rgb.1, rgb.2])
}

/// Quantize color values to reduce flickering in terminal
/// Rounds each RGB component to nearest multiple of step_size
fn quantize_color(r: u8, g: u8, b: u8, step_size: u8) -> (u8, u8, u8) {
    let quantize = |v: u8| -> u8 {
        ((v / step_size) * step_size).min(255)
    };
    (quantize(r), quantize(g), quantize(b))
}

/// Convert RGB color to ANSI 24-bit true color escape code
/// Colors are quantized to reduce terminal flickering
pub fn rgb_to_ansi(r: u8, g: u8, b: u8) -> String {
    // Quantize to steps of 32 (8 levels per channel = 512 colors)
    // This reduces ANSI code changes and terminal flicker
    let (r, g, b) = quantize_color(r, g, b, 32);
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

/// ANSI reset code
pub const ANSI_RESET: &str = "\x1b[0m";

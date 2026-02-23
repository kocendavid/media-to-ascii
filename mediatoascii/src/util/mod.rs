use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};

use image::{ImageBuffer, Rgb};
use opencv::core::{Mat, Size, Size_};

pub mod constants;
pub mod file_util;
pub mod banner_chars;
pub mod effects;

/// Wrapper around Mat that let's us bypass non-Sync since Mat uses *mut c_void ptr.  Tricks
/// compiler into letting us use this across threads even though it's unsafe.  Allows for
/// parallelization of some operations at very high performance.
pub struct UnsafeMat(pub Mat);
unsafe impl Sync for UnsafeMat {}
impl Deref for UnsafeMat {
    type Target = Mat;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for UnsafeMat {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Wrapper around ImageBuffer that bypasses non-Sync.  Tricks compiler into letting us use this
/// across threads even though it's unsafe.  Allows for parallelization of some operations at very
/// high performance.
pub struct UnsafeImageBuffer(pub UnsafeCell<Option<ImageBuffer<Rgb<u8>, Vec<u8>>>>);
unsafe impl Sync for UnsafeImageBuffer {}
impl Deref for UnsafeImageBuffer {
    type Target = UnsafeCell<Option<ImageBuffer<Rgb<u8>, Vec<u8>>>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for UnsafeImageBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[inline]
pub fn ascii_to_str(ascii: &[Vec<&str>]) -> String {
    let mut buffer = String::default();
    for row in ascii {
        for s in row {
            buffer.push_str(s);
        }
        buffer.push('\n');
    }
    buffer
}

pub fn print_ascii(ascii: &[Vec<&str>]) {
    print!("{}", ascii_to_str(ascii));
}

/// Convert ASCII to string with ANSI color codes based on effect
/// Optimized to only emit color codes when color changes
pub fn ascii_to_colored_str(
    ascii: &[Vec<&str>],
    effect: effects::Effect,
    frame_number: u64,
    invert: bool,
    greyscale_ramp: &[&str],
) -> String {
    use effects::{rgb_to_ansi, ANSI_RESET};

    if effect == effects::Effect::None {
        return ascii_to_str(ascii);
    }

    let mut buffer = String::default();
    let frame_height = ascii.len() as f32;
    let frame_width = if !ascii.is_empty() { ascii[0].len() as f32 } else { 1.0 };

    let mut last_color: Option<(u8, u8, u8)> = None;

    for (row, row_data) in ascii.iter().enumerate() {
        let y_pos = row as f32 / frame_height;

        for (col, char_str) in row_data.iter().enumerate() {
            if *char_str == " " {
                buffer.push(' ');
                continue;
            }

            let x_pos = col as f32 / frame_width;

            // Calculate greyscale value from character position in ramp
            let char_index = greyscale_ramp.iter().position(|&c| c == *char_str).unwrap_or(0);
            let greyscale = char_index as f32 / (greyscale_ramp.len() - 1) as f32;

            // Apply effect to get color
            let color = effect.apply_color(greyscale, x_pos, y_pos, frame_number, invert);
            let color_tuple = (color[0], color[1], color[2]);

            // Only emit color code if color changed
            if last_color != Some(color_tuple) {
                buffer.push_str(&rgb_to_ansi(color[0], color[1], color[2]));
                last_color = Some(color_tuple);
            }

            buffer.push_str(char_str);
        }
        buffer.push('\n');
        // Reset at end of line to prevent color bleeding
        if last_color.is_some() {
            buffer.push_str(ANSI_RESET);
            last_color = None;
        }
    }

    buffer
}

pub fn get_size_from_ascii(ascii: &[Vec<&str>], height_sample_scale: f32, font_size: f32) -> Size_<i32> {
    Size::new((ascii[0].len() as f32 * font_size / height_sample_scale) as i32, (ascii.len() as f32 * font_size) as i32)
}

/// Overlays large banner text centered on an ASCII frame
///
/// # Arguments
/// * `ascii` - The ASCII frame to overlay text on (will be modified in place)
/// * `text` - The text to display (supports A-Z, 0-9, space, colon, dash)
/// * `center_y` - The vertical center position for the text
/// * `color` - Optional ANSI color code (e.g., "32" for green, "31" for red, "33" for yellow)
///
/// Note: Text is automatically centered horizontally
pub fn overlay_banner_text(ascii: &mut Vec<Vec<&str>>, text: &str, center_y: usize, color: Option<&str>) {
    const CHAR_HEIGHT: usize = 7;
    const CHAR_WIDTH: usize = 5;
    const CHAR_SPACING: usize = 1; // Space between characters

    let frame_height = ascii.len();
    let frame_width = if frame_height > 0 { ascii[0].len() } else { 0 };

    if frame_height == 0 || frame_width == 0 {
        return;
    }

    // Calculate total width of the text
    let total_width = text.len() * (CHAR_WIDTH + CHAR_SPACING);
    if total_width == 0 {
        return;
    }

    // Calculate starting positions to center the text
    let start_x = frame_width.saturating_sub(total_width) / 2;
    let start_y = center_y.saturating_sub(CHAR_HEIGHT / 2);

    // Pre-compute colored block character
    let block_char: &str = if let Some(color_code) = color {
        // Use bright green by default for better visibility
        match color_code {
            "green" => "\x1b[92m█\x1b[0m",      // Bright green
            "red" => "\x1b[91m█\x1b[0m",        // Bright red
            "yellow" => "\x1b[93m█\x1b[0m",     // Bright yellow
            "blue" => "\x1b[94m█\x1b[0m",       // Bright blue
            "magenta" => "\x1b[95m█\x1b[0m",    // Bright magenta
            "cyan" => "\x1b[96m█\x1b[0m",       // Bright cyan
            "white" => "\x1b[97m█\x1b[0m",      // Bright white
            _ => "█",
        }
    } else {
        "█"
    };

    // Overlay each character
    let mut x_offset = start_x;
    for ch in text.chars() {
        if let Some(banner_char) = banner_chars::get_banner_char(ch) {
            // Overlay this character at (x_offset, start_y)
            for (dy, row) in banner_char.iter().enumerate() {
                let y = start_y + dy;
                if y >= frame_height {
                    continue;
                }

                for (dx, &pixel) in row.iter().enumerate() {
                    let x = x_offset + dx;
                    if x >= frame_width {
                        continue;
                    }

                    // Only overlay non-space characters
                    if pixel != ' ' {
                        ascii[y][x] = if pixel == '█' { block_char } else { " " };
                    }
                }
            }
        }

        x_offset += CHAR_WIDTH + CHAR_SPACING;
    }
}

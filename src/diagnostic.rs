use crate::{Color, Surface};

// Pre-rasterized IBM Plex Sans JP Medium coverage masks. Firmware only reads
// these glyphs. Neither a font parser nor an allocator is needed after exit.
include!("font/index.rs");

fn glyph(c: char) -> &'static [u8] {
    let i = CHARS.binary_search(&c).unwrap_or('?' as usize - 32);
    &DATA[OFFSETS[i] as usize..OFFSETS[i + 1] as usize]
}

fn text_width(text: &str) -> i32 {
    text.chars().map(|c| i32::from(glyph(c)[0])).sum()
}

fn line(s: &mut Surface<'_>, x: i32, y: i32, text: &str, limit: i32) {
    let text = text.get(..text.len().min(128)).unwrap_or("?");
    let width = text_width(text);
    let scale = limit.min(width).max(1);
    let units = width.max(1);
    let mut pen = 0;
    for c in text.chars() {
        let mask = glyph(c);
        let stride = usize::from(mask[1]);
        let left = pen * scale / units;
        let right = (pen + i32::from(mask[1])) * scale / units;
        for row in 0..(HEIGHT * scale / units) {
            for col in left..right {
                let offset = (row * units / scale) as usize * stride
                    + ((col - left) * units / scale) as usize;
                if let Some(&a) = mask[2..].get(offset).filter(|&&a| a != 0) {
                    s.blend_pixel(x + col, y + row, Color::WHITE, a);
                }
            }
        }
        pen += i32::from(mask[0]);
    }
}

/// Shared geometry for the initial screen and subsequent firmware diagnostics.
pub struct Diagnostic;

impl Diagnostic {
    fn bounds(s: &Surface<'_>) -> (i32, i32, i32) {
        let width = s.width().saturating_sub(32).clamp(1, 560);
        let x = s.width().saturating_sub(width) / 2;
        let y = s.height().saturating_sub(262) / 2;
        (x as i32, y as i32, width as i32)
    }

    fn heading(s: &mut Surface<'_>) {
        let (x, y, w) = Self::bounds(s);
        s.clear(Color::BLACK);
        let heading = include_bytes!("font/heading.bin");
        let stride = heading.len() / 40;
        if w as usize >= stride {
            let left = x + (w - stride as i32) / 2;
            for (row, pixels) in heading.chunks_exact(stride).enumerate() {
                for (column, &a) in pixels.iter().enumerate() {
                    if a != 0 {
                        s.blend_pixel(left + column as i32, y + row as i32, Color::WHITE, a);
                    }
                }
            }
        } else {
            Self::center(s, y + 7, "mochiOS を起動できませんでした");
        }
    }

    pub(crate) fn center(s: &mut Surface<'_>, top: i32, text: &str) {
        let (x, _, w) = Self::bounds(s);
        line(s, x + (w - text_width(text).min(w)) / 2, top, text, w);
    }

    fn status(s: &mut Surface<'_>, component: &str, status: &str) {
        let (x, y, w) = Self::bounds(s);
        let gap = if component.is_empty() || status.is_empty() { 0 } else { 14 };
        let left = text_width(component).min(w / 2);
        let right = text_width(status).min((w - left - gap).max(0));
        let start = x + (w - left - right - gap) / 2;
        line(s, start, y + 236, component, left);
        line(s, start + left + gap, y + 236, status, right);
    }

    pub fn paint(s: &mut Surface<'_>, component: &str, status: &str) {
        Self::heading(s);
        Self::status(s, component, status);
    }

    pub fn detail(s: &mut Surface<'_>, row: usize, label: &str, value: &str) {
        if row >= 5 {
            return;
        }
        let (x, y, w) = Self::bounds(s);
        let top = y + 62 + 32 * row as i32;
        if label.is_empty() {
            Self::center(s, top, value);
        } else {
            let indent = (w / 4).min(100);
            line(s, x, top, label, indent);
            line(s, x + indent, top, value, w - indent);
        }
    }

    pub fn failure(s: &mut Surface<'_>, status: &str, stage: &str, reason: &str, hint: &str) {
        Self::paint(s, "", status);
        Self::detail(s, 0, "", hint);
        Self::detail(s, 2, "", stage);
        Self::detail(s, 3, "", reason);
    }
}

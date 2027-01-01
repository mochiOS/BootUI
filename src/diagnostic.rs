use crate::{Color, Rect, Surface};

// Pre-rasterized IBM Plex Sans JP Medium coverage masks. Firmware only reads
// these glyphs. Neither a font parser nor an allocator is needed after exit.
include!("font/index.rs");

const DIM: Color = Color::rgb(167, 173, 183);
const WHITE: Color = Color::rgb(246, 247, 249);
const ALERT: Color = Color::rgb(255, 151, 137);

fn glyph(c: char) -> &'static [u8] {
    let i = CHARS.binary_search(&c).unwrap_or('?' as usize - 32);
    &DATA[OFFSETS[i] as usize..OFFSETS[i + 1] as usize]
}

fn line(s: &mut Surface<'_>, x: i32, y: i32, text: &str, color: Color, limit: i32) {
    let text = text.get(..text.len().min(128)).unwrap_or("?");
    let width = text.chars().map(|c| i32::from(glyph(c)[0])).sum::<i32>();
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
                    s.blend_pixel(x + col, y + row, color, a);
                }
            }
        }
        pen += i32::from(mask[0]);
    }
}

/// A compact six-line diagnostic for the firmware framebuffer.
pub struct Diagnostic;

impl Diagnostic {
    fn bounds(s: &Surface<'_>) -> (i32, i32, i32) {
        let w = i32::try_from(s.width()).unwrap_or(i32::MAX);
        let h = i32::try_from(s.height()).unwrap_or(i32::MAX);
        let width = (w - 40).clamp(1, 546);
        ((w - width) / 2, ((h - 300) / 2).max(0), width)
    }

    pub fn paint(s: &mut Surface<'_>, component: &str, status: &str) {
        let (x, y, w) = Self::bounds(s);
        s.clear(Color::BLACK);
        let split = (w / 3).min(120);
        line(s, x, y, component, ALERT, split);
        line(s, x + split, y, status, DIM, w - split);
        // Pre-rendered heading keeps the separate semibold face out of firmware.
        let heading = include_bytes!("font/heading.bin");
        let stride = heading.len() / 40;
        if w as usize >= stride {
            for (row, pixels) in heading.chunks_exact(stride).enumerate() {
                for (column, &a) in pixels.iter().enumerate() {
                    if a != 0 {
                        s.blend_pixel(x + column as i32, y + 34 + row as i32, WHITE, a);
                    }
                }
            }
        } else {
            line(s, x, y + 44, "mochiOS を起動できませんでした", WHITE, w);
        }
        s.fill_rect(Rect::new(x, y + 89, w as u32, 1), Color::rgb(60, 62, 67));
    }

    pub fn detail(s: &mut Surface<'_>, row: usize, label: &str, value: &str) {
        if row >= 5 {
            return;
        }
        let (x, y, w) = Self::bounds(s);
        let top = y + 110 + 36 * row as i32;
        let indent = if label.is_empty() {
            0
        } else {
            (w / 4).min(108)
        };
        line(s, x, top, label, DIM, indent);
        line(s, x + indent, top, value, WHITE, w - indent);
    }

    pub fn failure(s: &mut Surface<'_>, status: &str, stage: &str, reason: &str, hint: &str) {
        Self::paint(s, "mBoot", status);
        Self::detail(s, 0, "停止箇所", stage);
        Self::detail(s, 1, "詳細", reason);
        Self::detail(s, 3, "", hint);
        let (x, y, w) = Self::bounds(s);
        line(
            s,
            x,
            y + 254,
            "解決しない場合は、この画面を撮影してお知らせください。",
            DIM,
            w,
        );
    }
}

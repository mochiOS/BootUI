use crate::{Color, Rect, Surface};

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
                    s.blend_pixel(x + col, y + row, Color::BLACK, a);
                }
            }
        }
        pen += i32::from(mask[0]);
    }
}

/// Shared geometry for the initial screen and subsequent firmware diagnostics.
pub struct Diagnostic;

impl Diagnostic {
    fn card(s: &Surface<'_>) -> Rect {
        let width = s.width().saturating_sub(32).min(568);
        let height = s.height().saturating_sub(24).min(316);
        Rect::new(
            ((s.width() - width) / 2) as i32,
            ((s.height() - height) / 2) as i32,
            width,
            height,
        )
    }

    fn bounds(s: &Surface<'_>) -> (i32, i32, i32) {
        let card = Self::card(s);
        let inset = (card.size.width / 16).min(32) as i32;
        (
            card.origin.x + inset,
            card.origin.y + 24,
            (card.size.width as i32 - 2 * inset).max(1),
        )
    }

    pub fn paint(s: &mut Surface<'_>, component: &str, status: &str) {
        let (x, y, w) = Self::bounds(s);
        s.clear(Color::BLACK);
        s.fill_rounded_rect(Self::card(s), 12, Color::WHITE);
        let split = (w / 3).min(120);
        line(s, x, y, component, split);
        let right = text_width(status).min(w - split);
        line(s, x + w - right, y, status, right);
        // Pre-rendered heading keeps the separate semibold face out of firmware.
        let heading = include_bytes!("font/heading.bin");
        let stride = heading.len() / 40;
        if w as usize >= stride {
            for (row, pixels) in heading.chunks_exact(stride).enumerate() {
                for (column, &a) in pixels.iter().enumerate() {
                    if a != 0 {
                        s.blend_pixel(x + column as i32, y + 34 + row as i32, Color::BLACK, a);
                    }
                }
            }
        } else {
            line(s, x, y + 44, "mochiOS を起動できませんでした", w);
        }
        s.fill_rect(Rect::new(x, y + 86, w as u32, 1), Color::BLACK);
    }

    pub fn detail(s: &mut Surface<'_>, row: usize, label: &str, value: &str) {
        if row >= 5 {
            return;
        }
        let (x, y, w) = Self::bounds(s);
        let top = y + 103 + 34 * row as i32;
        let indent = if label.is_empty() {
            0
        } else {
            (w / 4).min(100)
        };
        line(s, x, top, label, indent);
        line(s, x + indent, top, value, w - indent);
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
            y + 237,
            "解決しない場合は、この画面を撮影してお知らせください。",
            w,
        );
    }
}

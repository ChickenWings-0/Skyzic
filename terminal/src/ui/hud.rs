//! Status bar: what is playing, how it was classified, and the keys.

use super::{text, truncate, width};
use crate::renderer::{Canvas, Rgb, TextLayer, mix};

pub const ROWS: usize = 3;
const WHITE: Rgb = [0.94, 0.95, 0.99];
const DIM: Rgb = [0.60, 0.63, 0.72];

pub struct Hud<'a> {
    pub source: &'a str,
    pub title: &'a str,
    pub artist: &'a str,
    pub scene: String,
    pub bpm: Option<f32>,
    pub offset: f64,
    pub lyrics: &'a str,
    pub position: f64,
    pub duration: Option<f64>,
    pub playing: bool,
    pub accent: Rgb,
    /// Beat strength, lights up the play symbol.
    pub beat: f32,
    pub warning: Option<&'a str>,
}

impl Hud<'_> {
    pub fn draw(&self, canvas: &mut Canvas, layer: &mut TextLayer, alpha: f32) {
        let (cols, rows) = (layer.cols, layer.rows);
        if rows < 6 || cols < 24 || alpha <= 0.02 {
            return;
        }
        canvas.scrim(0.0, (rows - ROWS) as f32 + 1.0, cols as f32, ROWS as f32, 0.80 * alpha, 8.0);
        let y = rows as i32 - 2;
        let right = cols as i32 - 2;

        // Right side first: it is shorter and decides what is left for the title.
        let mut parts: Vec<(String, Rgb)> = Vec::new();
        if let Some(w) = self.warning {
            parts.push((w.to_owned(), [1.0, 0.62, 0.45]));
        }
        parts.push((self.scene.clone(), self.accent));
        parts.push((self.bpm.map_or("--- BPM".into(), |b| format!("{b:.0} BPM")), WHITE));
        if self.offset != 0.0 {
            parts.push((format!("sync {:+.2}s", self.offset), WHITE));
        }
        if !self.lyrics.is_empty() {
            parts.push((self.lyrics.to_owned(), DIM));
        }
        let total = |p: &[(String, Rgb)]| p.iter().map(|(s, _)| width(s) + 3).sum::<usize>().saturating_sub(3);
        while parts.len() > 1 && total(&parts) > cols * 55 / 100 {
            parts.pop();
        }
        let mut x = right - total(&parts) as i32;
        let left_end = x - 3;
        for (i, (s, c)) in parts.iter().enumerate() {
            if i > 0 {
                x = text(layer, x, y, " · ", DIM, 0.6 * alpha, false);
            }
            x = text(layer, x, y, s, *c, alpha, i == 0);
        }

        let mut x = 2;
        let symbol = if self.playing { "▶" } else { "‖" };
        x = text(layer, x, y, symbol, mix(self.accent, WHITE, self.beat), alpha * (0.6 + 0.4 * self.beat), true) + 1;
        if left_end - x > 4 {
            x = text(layer, x, y, &truncate(self.source, (left_end - x) as usize), self.accent, alpha, true) + 2;
        }
        if left_end - x > 6 {
            x = text(layer, x, y, &truncate(self.title, (left_end - x) as usize), WHITE, alpha, true);
        }
        if left_end - x > 8 && !self.artist.is_empty() {
            text(layer, x, y, &truncate(&format!("  {}", self.artist), (left_end - x) as usize), DIM, alpha, false);
        }

        let y = rows as i32 - 1;
        let keys = "g scene  [ ] sync  l lyrics  h hide  i identify  q quit";
        let mut end = right;
        if cols >= 110 {
            end -= width(keys) as i32;
            text(layer, end, y, keys, DIM, 0.75 * alpha, false);
            end -= 3;
        }
        let now = clock(self.position);
        let x = text(layer, 2, y, &now, WHITE, 0.9 * alpha, false) + 1;
        let Some(d) = self.duration.filter(|d| *d > 0.0) else { return };
        let total = clock(d);
        end -= width(&total) as i32;
        text(layer, end, y, &total, DIM, alpha, false);
        end -= 1;
        let len = end - x;
        if len < 4 {
            return;
        }
        let fill = (self.position / d).clamp(0.0, 1.0) * len as f64;
        for i in 0..len {
            let done = (i as f64) < fill;
            // The head is drawn in half-cell steps for smoother motion.
            let sym = match (done, i as f64 + 0.5 < fill) {
                (true, true) => "━",
                (true, false) => "╸",
                _ => "─",
            };
            let c = if done { mix(self.accent, WHITE, i as f32 / len as f32 * 0.5) } else { DIM };
            layer.put(x + i, y, sym, 1, c, if done { alpha } else { 0.45 * alpha }, done);
        }
    }
}

/// Short message in the top right corner.
pub fn toast(canvas: &mut Canvas, layer: &mut TextLayer, msg: &str, accent: Rgb, alpha: f32) {
    let s = truncate(msg, layer.cols.saturating_sub(6));
    let w = width(&s) as i32;
    let x = layer.cols as i32 - w - 3;
    if layer.rows < 3 || x < 0 || alpha <= 0.02 {
        return;
    }
    canvas.scrim(x as f32 - 1.0, 1.0, w as f32 + 2.0, 1.0, 0.75 * alpha, 3.0);
    text(layer, x, 1, &s, mix(WHITE, accent, 0.35), alpha, true);
}

fn clock(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        assert_eq!((clock(65.9), clock(3725.0), clock(-3.0)), ("1:05".into(), "1:02:05".into(), "0:00".into()));
    }

    #[test]
    fn fits_any_width() {
        for cols in [10, 24, 40, 80, 109, 110, 200] {
            let mut c = Canvas::new(cols, 10);
            let mut t = TextLayer::default();
            t.reset(cols, 10);
            let h = Hud {
                source: "YouTube (Chrome)", title: "A rather long song title that goes on", artist: "Some Artist", scene: "auto: EDM / Techno (iTunes)".into(),
                bpm: Some(128.0), offset: -0.25, lyrics: "word-synced", position: 61.0, duration: Some(200.0), playing: true, accent: [1.0; 3], beat: 1.0, warning: Some("no audio capture"),
            };
            h.draw(&mut c, &mut t, 1.0);
        }
    }
}

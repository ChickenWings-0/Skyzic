//! Everything drawn on top of the visuals.

pub mod hud;
pub mod lyrics_view;

use crate::{
    renderer::{Rgb, TextLayer},
    styles::shape::joins,
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub fn width(s: &str) -> usize {
    s.graphemes(true).map(|g| g.width()).sum()
}

/// Write one line of text; returns the x after the last cell.
pub fn text(layer: &mut TextLayer, x: i32, y: i32, s: &str, fg: Rgb, alpha: f32, bold: bool) -> i32 {
    let mut x = x;
    let mut run = String::new();
    for g in s.graphemes(true).chain([""]) {
        // Words of joined scripts go out in one piece. Terminals only shape
        // them right, and space them right, when they get them whole.
        if g.chars().any(joins) {
            run.push_str(g);
            continue;
        }
        for g in [std::mem::take(&mut run).as_str(), g] {
            let w = g.width();
            if w > 0 {
                layer.put(x, y, g, w, fg, alpha, bold);
                x += w as i32;
            }
        }
    }
    x
}

/// Cut to `max` cells, ending in an ellipsis when something was removed.
pub fn truncate(s: &str, max: usize) -> String {
    if width(s) <= max {
        return s.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for g in s.graphemes(true) {
        if used + g.width() + 1 > max {
            break;
        }
        used += g.width();
        out.push_str(g);
    }
    if max > 0 {
        out.push('…');
    }
    out
}

//! Renders demo frames without a terminal and prints them as JSON, one object
//! per frame, for visual checks:
//!
//!     cargo run --release --example snapshot -- <scene|style number|idle> <cols> <rows> <time>...
//!
//! Set SONG to an LRC file to see a style with lyrics of your own, and BEAT to a
//! tempo and a strength, as in 128x0.9, to replace the demo beat.

use beatscope::{
    app::{App, Options},
    renderer::ColorMode,
    scenes::SceneKind,
    demo::DemoAudio,
    lyrics::{Lyrics, fill_words, parse_lrc},
    styles::{Frame, StyleKind, TrackView},
};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use std::time::{Duration, Instant};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let style = a[0].trim_end_matches("idle").parse().ok().and_then(StyleKind::from_slot);
    let scene = SceneKind::ALL.into_iter().find(|s| s.id() == a[0]);
    let (cols, rows): (u16, u16) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let times: Vec<f64> = a[3..].iter().map(|t| t.parse().unwrap()).collect();

    if let Ok(path) = std::env::var("SONG") {
        return song(&std::fs::read_to_string(path).unwrap(), style.expect("SONG needs a style number"), cols, rows, &times);
    }
    let start = Instant::now();
    let mut app = App::new(Options { style, auto_style: false, scene, color: ColorMode::TrueColor, offline: true, demo: true, slant: false }, start);
    // Set KEYS=l to look at a scene without lyrics, for example.
    for k in std::env::var("KEYS").unwrap_or_default().chars() {
        app.on_key(crossterm::event::KeyCode::Char(k).into(), start);
    }
    let area = Rect::new(0, 0, cols, rows);
    let mut prev = Buffer::empty(area);
    let (mut spent, mut changed, mut frames) = (Duration::ZERO, 0, 0);
    let mut i = 0;
    for t in times {
        loop {
            let now = start + Duration::from_secs_f64(i as f64 / 60.0);
            let mut buf = Buffer::empty(area);
            let begin = Instant::now();
            // "idle" (or "1idle") leaves the app without input, which shows standby.
            if !a[0].ends_with("idle") {
                app.update(now);
            }
            app.draw(&mut buf, now);
            changed += prev.diff(&buf).len();
            spent += begin.elapsed();
            frames += 1;
            i += 1;
            prev = buf;
            if i as f64 / 60.0 > t {
                break;
            }
        }
        print(&prev, &a[0], t);
    }
    eprintln!(
        "{}: {:.2} ms per frame, {:.0}% of cells sent",
        a[0],
        spent.as_secs_f64() * 1000.0 / frames as f64,
        100.0 * changed as f64 / (frames * cols as usize * rows as usize) as f64
    );
}

fn print(b: &Buffer, scene: &str, t: f64) {
    let rgb = |c: Color| if let Color::Rgb(r, g, b) = c { [r, g, b] } else { [0; 3] };
    let cells: Vec<_> = b.content.iter().map(|c| (c.symbol(), rgb(c.fg), rgb(c.bg))).collect();
    println!("{}", serde_json::json!({ "scene": scene, "t": t, "cols": b.area.width, "rows": b.area.height, "cells": cells }));
}

/// A style on its own, singing the given lyrics to the demo beat.
fn song(lrc: &str, kind: StyleKind, cols: u16, rows: u16, times: &[f64]) {
    let (mut lines, word_synced) = parse_lrc(lrc);
    fill_words(&mut lines);
    let lyrics = Lyrics { lines, word_synced, ..Default::default() };
    let (mut style, mut audio) = (kind.build(), DemoAudio::default());
    let mut times = times.iter().peekable();
    let beat = std::env::var("BEAT").ok().and_then(|b| b.split_once('x').map(|(a, b)| (a.parse::<f64>().unwrap(), b.parse::<f32>().unwrap())));
    let begin = Instant::now();
    let mut frames = 0;
    for i in 0.. {
        let Some(next) = times.peek() else { break };
        let t = i as f64 / 60.0;
        let mut a = audio.advance(t);
        let mut hit = a.impulse.map(|v| if v > 0.97 { v } else { 0.0 });
        if let Some((bpm, strength)) = beat {
            let (now, last) = (t * bpm / 60.0, (t - 1.0 / 60.0) * bpm / 60.0);
            hit = [0.0, if now.floor() > last.floor() { strength } else { 0.0 }, 0.0, 0.0];
            a.impulse = [strength * (-now.fract() as f32 * 5.0).exp(); 4];
            a.level = a.level.map(|v| v.min(strength * 0.7));
            a.features.bpm = Some(bpm as f32);
            a.drop = 0.0;
        }
        frames += 1;
        let track = TrackView {
            title: "गाना",
            artist: "Demo",
            source: "Demo",
            lyrics: Some(&lyrics),
            lyrics_note: "line-synced",
            position: t,
            lyric_position: t,
            duration: Some(90.0),
            offset: 0.0,
            age: t as f32,
        };
        let f = Frame {
            t,
            dt: 1.0 / 60.0,
            audio: &a,
            hit,
            idle: 0.0,
            track: Some(track),
            lyrics_alpha: 1.0,
            hud_alpha: 1.0,
            toast: None,
            warning: None,
            mode: ColorMode::TrueColor,
            tolerance: 3,
        };
        let mut b = Buffer::empty(Rect::new(0, 0, cols, rows));
        style.draw(&f, &mut b);
        if t >= **next {
            print(&b, kind.name(), t);
            times.next();
        }
    }
    eprintln!("{:.2} ms per frame", begin.elapsed().as_secs_f64() * 1000.0 / frames as f64);
}

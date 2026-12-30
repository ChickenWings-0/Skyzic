//! Style 2, "Riot": a screen-printed punk gig poster in the middle of a rave.
//! Black, paper white and one loud ink that changes with every cut.
//!
//! Each composition is played by the music: speaker cones pump with the bass,
//! guitar strings carry the waveform, the light wall and the mohawk are the
//! spectrum, and every kick sends a pressure front through the whole picture.

use super::{
    Cue, Frame, LEAD, Script, Style, TrackView,
    duo::{BLACK, Duo, DuoWriter, Front, INK, Inks, PAPER, Tone},
    ease_out,
    entry::{Dealer, Move, Plan, Room},
    plate::{Place, Sprite},
    poster::{Column, Poster},
    script,
    shape::{Type, is_hindi},
    spoken, stamp,
};
use crate::{
    beat_detector::{HIGH, KICK, MID, SPECTRUM, SUB},
    lyrics::Line,
    renderer::{Rgb, TextLayer, hash2, hex, mix, smoothstep},
    ui::{text, truncate, width},
};
use ratatui::buffer::Buffer;
use std::f32::consts::{PI, TAU};

const NIGHT: Rgb = hex(0x08060B);
const WHITE: Rgb = hex(0xF7F3E8);
const GREY: Rgb = hex(0xB9B3AE);
/// Hot pink, acid, orange, cyan. Four inks over five compositions, so a pair
/// only comes back after twenty cuts.
const SPOTS: [Rgb; 4] = [hex(0xFF1F62), hex(0xD8FF00), hex(0xFF5200), hex(0x00DCFF)];

/// Titles stamp themselves at this pace, since nobody sings them.
const KEY_SECS: f64 = 0.05;
const SLAM_SECS: f32 = 0.11;
const SHATTER_SECS: f64 = 0.62;
/// Shortest time between two pressure fronts, and between two full flashes.
const FRONT_GAP: f32 = 0.22;
const LAMP_GAP: f32 = 0.36;
const FRONT_SECS: f32 = 0.85;
const FLASH_GAP: f64 = 4.0;
const HUD_ROWS: usize = 4;
/// Steps of the loudness strip along the song.
const BINS: usize = 512;

type Point = (f32, f32);

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    /// An artist on stage, seen over the crowd.
    Pit,
    /// A giant guitar under high voltage.
    Axe,
    /// A street punk with a half stack behind.
    Street,
    /// A wall of loudspeakers.
    Stack,
    /// A record deck.
    Deck,
}

struct Shot {
    scene: Scene,
    /// Middle of the subject, as fractions of width and height.
    at: Point,
    /// Left edge, right edge and middle of the type.
    text: (f32, f32, f32),
}

const SHOTS: [Shot; 5] = [
    Shot { scene: Scene::Pit, at: (0.76, 0.44), text: (0.05, 0.60, 0.38) },
    Shot { scene: Scene::Axe, at: (0.76, 0.50), text: (0.05, 0.60, 0.46) },
    Shot { scene: Scene::Street, at: (0.22, 0.50), text: (0.42, 0.95, 0.46) },
    Shot { scene: Scene::Stack, at: (0.77, 0.42), text: (0.05, 0.62, 0.42) },
    Shot { scene: Scene::Deck, at: (0.24, 0.48), text: (0.42, 0.95, 0.44) },
];

/// Arms of the front row: place, picture, height and rhythm.
const ARMS: [(f32, usize, f32, u32); 12] = [
    (0.03, 1, 0.36, 0), (0.12, 0, 0.30, 1), (0.20, 2, 0.35, 0), (0.29, 1, 0.29, 1), (0.37, 0, 0.33, 0), (0.46, 2, 0.30, 1),
    (0.54, 1, 0.34, 1), (0.62, 0, 0.28, 0), (0.71, 2, 0.31, 1), (0.81, 1, 0.33, 0), (0.90, 0, 0.35, 1), (0.98, 2, 0.31, 0),
];

struct Shock {
    /// In widths and heights.
    at: Point,
    age: f32,
    force: f32,
}

impl Shock {
    /// Centre and radius in pixels, and the strength left.
    fn reach(&self, c: &Cam) -> (Point, f32, f32) {
        let u = self.age / FRONT_SECS;
        (c.at(self.at.0, self.at.1), c.h * (0.12 + 1.75 * ease_out(u)), (1.0 - u).powf(1.4) * self.force)
    }
}

struct Bolt {
    from: Point,
    to: Point,
    age: f32,
    seed: i32,
}

struct Gone {
    poster: Poster,
    at: [i32; 2],
    pos: f64,
    since: f64,
    /// Which way the pieces go.
    way: usize,
}

/// A word on the poster: its box in the block, and when it is due.
struct Word {
    a: (i32, i32),
    b: (i32, i32),
    row: usize,
    start: f64,
}

fn words(p: &Poster) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    for g in &p.glyphs {
        let (a, b) = ((g.x, g.y), (g.x + g.w as i32, g.y + g.h as i32));
        match out.get_mut(g.word) {
            Some(w) => {
                w.a = (w.a.0.min(a.0), w.a.1.min(a.1));
                w.b = (w.b.0.max(b.0), w.b.1.max(b.1));
            }
            None => out.push(Word { a, b, row: g.row, start: g.start }),
        }
    }
    out
}

/// The moving camera: turns places in the scene into pixels.
#[derive(Clone, Copy, Default)]
struct Cam {
    w: f32,
    h: f32,
    zoom: f32,
    shake: Point,
}

impl Cam {
    fn at(&self, x: f32, y: f32) -> Point {
        ((x - 0.5) * self.w * self.zoom + self.w * 0.5 + self.shake.0, (y - 0.5) * self.h * self.zoom + self.h * 0.5 + self.shake.1)
    }
    /// A length given in heights.
    fn len(&self, v: f32) -> f32 {
        v * self.h * self.zoom
    }
}

pub struct Riot {
    punk: [Sprite; 2],
    axe: Sprite,
    crowd: Sprite,
    fans: Sprite,
    arms: [Sprite; 3],
    font: Type,
    duo: Duo,
    layer: TextLayer,
    writer: DuoWriter,
    cam: Cam,

    shot: usize,
    spot: usize,
    since: f32,

    kick: f32,
    /// The kick as large areas of light show it: never more than three pulses
    /// a second, whatever the drummer does.
    lamp: f32,
    since_lamp: f32,
    snare: f32,
    hat: f32,
    /// Fast-attack copy of the spectrum.
    bars: [f32; SPECTRUM],
    beat: u32,
    since_beat: f32,
    /// Eases from one beat's pose to the next: -1 to 1.
    pose: f32,
    turn: f32,
    slip: f32,
    flash: (f64, f64),
    shocks: Vec<Shock>,
    bolts: Vec<Bolt>,

    poster: Poster,
    /// Left edge of the lyrics, in pixels.
    left: f32,
    dealer: Dealer,
    /// How the words of the current line come in, and the dice for it.
    plan: (Plan, i32),
    gone: Option<Gone>,
    shown: ([i32; 2], f64),
    key: (String, usize, usize, usize, u64),
    typed: f64,
    line: Option<usize>,
    song: String,
    /// Loudness heard so far along the song.
    heard: Vec<f32>,
    /// The coming line, when the terminal's own letters would not do it justice.
    coming: (String, usize, Poster),
}

impl Riot {
    pub fn new() -> Self {
        macro_rules! art {
            ($n:literal) => {
                Sprite::from_png(include_bytes!(concat!("../../assets/riot/", $n, ".png")))
            };
        }
        Self {
            punk: [art!("punk"), art!("punk_ink")],
            axe: art!("axe"),
            crowd: art!("crowd"),
            fans: art!("fans"),
            arms: [art!("fist"), art!("horns"), art!("palm")],
            font: Type::new(include_bytes!("../../assets/fonts/Anton-Regular.ttf"), include_bytes!("../../assets/fonts/Khand-Bold.ttf")),
            duo: Duo::default(),
            layer: TextLayer::default(),
            writer: DuoWriter::default(),
            cam: Cam::default(),
            shot: 0,
            spot: 0,
            since: 0.0,
            kick: 0.0,
            lamp: 0.0,
            since_lamp: 9.0,
            snare: 0.0,
            hat: 0.0,
            bars: [0.0; SPECTRUM],
            beat: 0,
            since_beat: 9.0,
            pose: 0.0,
            turn: 0.0,
            slip: 0.0,
            flash: (-9.0, -9.0),
            shocks: Vec::new(),
            bolts: Vec::new(),
            poster: Poster::default(),
            left: 0.0,
            dealer: Dealer::new(),
            plan: (Plan::Plain, 0),
            gone: None,
            shown: ([0; 2], 0.0),
            key: Default::default(),
            typed: 0.0,
            line: None,
            song: String::new(),
            heard: vec![0.0; BINS],
            coming: Default::default(),
        }
    }

    fn cut(&mut self) {
        self.shot = (self.shot + 1) % SHOTS.len();
        self.spot = (self.spot + 1) % SPOTS.len();
        self.since = 0.0;
        self.slip = 0.7;
        self.bolts.clear();
        self.shocks.clear();
        self.shock(1.0);
    }

    /// Where pressure comes from in this composition.
    fn source(&self) -> Point {
        let s = &SHOTS[self.shot];
        match s.scene {
            Scene::Pit => (s.at.0, s.at.1 + 0.14),
            Scene::Axe => (s.at.0 - 0.02, s.at.1 + 0.16),
            _ => s.at,
        }
    }

    fn shock(&mut self, force: f32) {
        if self.shocks.len() < 4 {
            self.shocks.push(Shock { at: self.source(), age: 0.0, force });
        }
    }

    fn strike(&mut self, n: i32, t: f64) {
        let (x, y) = self.source();
        for i in 0..n {
            let r = |k| hash2((t * 60.0) as i32 + i * 77, k);
            // Away from the middle, to a random point on the edge.
            let angle = r(1) * TAU;
            let to = (x + angle.cos() * 0.75, y + angle.sin() * 0.95);
            self.bolts.push(Bolt { from: (x, y), to, age: -0.03 * i as f32, seed: (r(2) * 9999.0) as i32 });
        }
    }

    /// Advance the beat-driven parts and decide when to cut.
    fn step(&mut self, f: &Frame, new_line: bool) {
        let a = f.audio;
        let live = 1.0 - f.idle;
        let follow = 1.0 - (-f.dt * 30.0).exp();
        self.kick += (a.impulse[SUB].max(a.impulse[KICK]) * live - self.kick) * follow;
        self.snare += (a.impulse[MID] * live - self.snare) * follow;
        self.hat += (a.impulse[HIGH] * live - self.hat) * follow;
        for (b, v) in self.bars.iter_mut().zip(&a.spectrum) {
            let v = v * live;
            *b += (v - *b) * (1.0 - (-f.dt * if v > *b { 40.0 } else { 9.0 }).exp());
        }

        // A new pulse may only start a while after the last one did.
        self.since_lamp += f.dt;
        if self.kick > self.lamp + 0.05 && self.since_lamp > LAMP_GAP {
            self.since_lamp = 0.0;
        }
        self.lamp = if self.since_lamp < 0.10 { self.lamp.max(self.kick) } else { self.lamp * (-f.dt * 7.0).exp() };

        self.since += f.dt * live;
        self.since_beat += f.dt;
        let bass = f.hit[SUB].max(f.hit[KICK]) * live;
        let hit = bass > 0.45 && self.since_beat > FRONT_GAP;
        if hit {
            self.beat += 1;
            self.since_beat = 0.0;
            self.shock(0.35 + 0.65 * bass);
        }
        let side = if self.beat.is_multiple_of(2) { 1.0 } else { -1.0 };
        self.pose += (side * live - self.pose) * (1.0 - (-f.dt * 18.0).exp());
        self.turn += f.dt * live * (1.1 - 5.0 * self.snare * self.snare) + 0.10 * self.kick * f.dt;
        if f.hit[MID] * live > 0.6 && self.bolts.len() < 6 {
            self.strike(if f.hit[MID] > 0.85 { 2 } else { 1 }, f.t);
        }
        for s in &mut self.shocks {
            s.age += f.dt;
        }
        self.shocks.retain(|s| s.age < FRONT_SECS);
        for b in &mut self.bolts {
            b.age += f.dt;
        }
        self.bolts.retain(|b| b.age < 0.20);
        self.slip = (self.slip - f.dt * 5.0).max(0.0);

        let dropped = a.drop > 0.6 && live > 0.5;
        if dropped && f.t - self.flash.0 > FLASH_GAP {
            // One negative frame burst per drop. Never a strobe.
            self.flash = (f.t, f.t + 0.10);
            self.slip = 1.0;
            self.strike(5, f.t);
            if self.since > 1.5 {
                self.cut();
            }
        }
        let song = f.track.as_ref().map_or("", |t| t.title);
        let new_song = song != self.song;
        if new_song {
            self.song = song.to_owned();
            self.heard.fill(0.0);
        }
        if (new_line && self.since > 5.5) || (hit && self.since > 9.0) || (new_song && self.since > 1.0) {
            self.cut();
        }
        if let Some((t, d)) = f.track.as_ref().and_then(|t| Some((t.position, t.duration.filter(|d| *d > 1.0)?))) {
            let bin = &mut self.heard[((t / d).clamp(0.0, 1.0) * (BINS - 1) as f64) as usize];
            *bin = bin.max((a.level[SUB].max(a.level[KICK]) * 0.6 + a.level[MID] * 0.4) * live);
        }
    }

    // ---- compositions

    fn compose(&mut self, f: &Frame) {
        match SHOTS[self.shot].scene {
            Scene::Pit => self.pit(f),
            Scene::Axe => self.axe(),
            Scene::Street => self.street(),
            Scene::Stack => self.stack(),
            Scene::Deck => self.deck(),
        }
    }

    /// Ink glow broken into printed dots, brightest at (`x`, `y`).
    fn dots(&mut self, x: f32, y: f32, reach: f32, strength: f32) {
        let c = self.cam;
        let ((x, y), reach) = (c.at(x, y), c.len(reach));
        let pitch = (c.h / 20.0).max(5.0);
        let k = PI / pitch;
        self.duo.paint(|px, py| {
            let d = (px - x).hypot((py - y) * 1.15) / reach;
            let level = strength * (1.0 - d).max(0.0).powf(1.2);
            let screen = (((px + py) * k).cos() * ((px - py) * k).cos() + 1.0) * 0.5;
            (0.03 + 0.90 * smoothstep(-0.10, 0.10, level - 0.04 - screen * 0.96), 1.0)
        });
    }

    fn pit(&mut self, f: &Frame) {
        let c = self.cam;
        let (px, py) = SHOTS[self.shot].at;
        self.duo.paint(|_, y| (0.03 + 0.05 * y / c.h, 1.0));

        // A light wall: the spectrum in lamps.
        let columns = 26;
        let (top, end, step) = (0.05, 0.66, 0.047);
        let levels = ((end - top) / step) as i32;
        for i in 0..columns {
            // Bass in the middle, treble at both sides.
            let from = ((i as f32 + 0.5) / columns as f32 - px).abs() / px.max(1.0 - px);
            let v = self.bars[((from * 0.92) * SPECTRUM as f32) as usize % SPECTRUM].powf(0.8);
            let lit = (v * levels as f32).round() as i32;
            let (x0, x1) = (i as f32 / columns as f32 + 0.004, (i + 1) as f32 / columns as f32 - 0.004);
            for j in 0..levels {
                let y = end - (j + 1) as f32 * step;
                let (a, b) = (c.at(x0, y), c.at(x1, y + step * 0.74));
                let tone = if j < lit { (0.42 + 0.50 * j as f32 / levels as f32, 1.0) } else { (0.10, 1.0) };
                let tone = if j == lit && lit > 0 { (0.85, 0.0) } else { tone };
                self.duo.rect((a.0.round(), a.1.round()), (b.0.round(), b.1.round()), tone, 1.0);
            }
        }
        // Spotlights swing to a new place on every beat.
        for i in 0..5 {
            let x = 0.08 + 0.21 * i as f32;
            let goal = |b: u32| (hash2(b as i32 / 2 * 5 + i, 31) - 0.5) * 0.9;
            let t = smoothstep(0.0, 0.35, self.since_beat + if self.beat.is_multiple_of(2) { 0.0 } else { 1.0 });
            let before = goal(self.beat.saturating_sub(2));
            let lean = before + (goal(self.beat) - before) * t;
            let (sx, sy) = c.at(x, -0.03);
            let reach = c.len(0.95);
            let glow = 0.16 + 0.34 * self.lamp;
            self.duo.v.map_rect((sx - reach, 0.0), (sx + reach, sy + reach), |i, j, old| {
                let v = (j as f32 - sy) / reach;
                let d = ((i as f32 + 0.5 - sx) - lean * v * reach).abs() / reach;
                let edge = 0.02 + 0.13 * v;
                old + (1.0 - old) * glow * (1.0 - smoothstep(edge * 0.7, edge, d)) * (1.0 - v).max(0.0)
            });
            self.duo.disc(sx, sy + c.len(0.045), c.len(0.022), PAPER, 1.0);
        }
        // Lasers fan out from the stage on the hats.
        let origin = c.at(px, 0.60);
        for i in 0..12 {
            let spread = (i as f32 - 5.5) / 5.5;
            let angle = spread * (1.0 + 0.35 * (f.t as f32 * 0.9).sin()) - PI / 2.0;
            let on = if (i as u32 + self.beat).is_multiple_of(3) { 0.95 } else { 0.35 };
            let to = (origin.0 + angle.cos() * c.w, origin.1 + angle.sin() * c.w);
            self.duo.line(origin, to, 1.5, INK, on * (0.35 + 0.65 * self.hat));
        }
        // The stage, and the artist.
        let (a, b) = (c.at(-0.1, 0.665), c.at(1.1, 1.1));
        self.duo.rect(a, b, BLACK, 1.0);
        self.haze(px, 0.665, 0.50, 0.62 + 0.38 * self.lamp);
        self.duo.line(a, (b.0, a.1), 2.0, PAPER, 1.0);
        for side in [-1.0, 1.0] {
            let (x, y) = c.at(px, 0.54);
            self.cab(x + side * c.len(0.40), y, c.len(0.25), self.kick);
        }
        self.punk(px, py, 0.60, 0.05);

        // The crowd: a far band from a photograph, then heads, then arms.
        let bounce = |k: f32| (self.since_beat / 0.30).min(1.0).mul_add(-1.0, 1.0) * k;
        let lift = bounce(0.022) * f.audio.level[KICK].max(0.4);
        self.row(true, 0.775 - lift, 0.17, self.turn * 0.002);
        self.front(lift, 1.0);
    }

    /// Light spilling off the stage, for the crowd to stand out against. It
    /// starts at height `y` and fades over `deep`.
    fn haze(&mut self, x: f32, y: f32, deep: f32, strength: f32) {
        let c = self.cam;
        let (cx, top) = c.at(x, y);
        let deep = c.len(deep);
        self.duo.patch((0.0, top), (c.w, c.h), |i, j| {
            let d = (j - top) / deep;
            let side = 1.0 - 0.55 * smoothstep(0.2, 1.3, (i - cx).abs() / c.h);
            ((0.95 * strength.min(1.0) * side * (1.0 - 0.6 * d).max(0.0), 1.0), 1.0)
        });
    }

    /// Heads and raised arms along the bottom edge.
    fn front(&mut self, lift: f32, size: f32) {
        let c = self.cam;
        let up = 1.0 - (self.since_beat / 0.36).min(1.0);
        for (i, (x, kind, tall, beat)) in ARMS.into_iter().enumerate() {
            // Half the arms go up on each beat, and all of them when it is loud.
            let mine = (self.beat + beat).is_multiple_of(2);
            let raise = 0.10 * up * if mine { 1.0 } else { 0.35 } + 0.03 * self.kick;
            let sway = 0.10 * self.pose * if i % 2 == 0 { 1.0 } else { -1.0 } + 0.10 * (hash2(i as i32, 3) - 0.5);
            let (px, py) = c.at(x, 0.93 - self.sill() - raise * size);
            let place = Place { x: px, y: py, size: c.len(tall * size), angle: sway, flip: i % 3 == 0 };
            self.duo.sprite(&self.arms[kind], Place { size: place.size * 1.02, ..place }, 1.0, 0.0, |v| 0.02 + 0.95 * smoothstep(0.15, 0.8, v));
        }
        self.row(false, 0.945 - lift, 0.30 * size, 0.0);
    }

    /// How much further up the crowd stands in small windows, where the status
    /// strip takes a larger share.
    fn sill(&self) -> f32 {
        (14.0 / self.cam.h.max(1.0) - 0.07).clamp(0.0, 0.10)
    }

    /// A strip of people that repeats across the window.
    fn row(&mut self, far: bool, y: f32, tall: f32, slide: f32) {
        let c = self.cam;
        let s = if far { &self.crowd } else { &self.fans };
        let size = c.len(tall);
        let wide = size * s.w as f32 / s.h as f32;
        let (x, y) = c.at(slide.fract(), y - self.sill());
        for i in -1..=(c.w / wide) as i32 + 1 {
            let place = Place { x: x + (i as f32 + 0.5) * wide - c.w * 0.03, y, size: size + 0.5, angle: 0.0, flip: false };
            let rim = if far { 0.25 } else { 0.95 };
            self.duo.sprite(s, place, 1.0, 0.0, |v| 0.02 + rim * smoothstep(0.1, 0.8, v));
        }
        let (a, b) = (y + size * 0.48, c.h);
        self.duo.rect((0.0, a), (c.w, b), BLACK, 1.0);
    }

    /// The punk, dancing like a paper cut-out: a hop and a new tilt per beat.
    fn punk(&mut self, x: f32, y: f32, size: f32, hop: f32) {
        let c = self.cam;
        let air = (self.since_beat / 0.30).min(1.0);
        let hop = hop * 4.0 * air * (1.0 - air);
        let (px, py) = c.at(x, y - hop);
        let (tall, tilt) = (c.len(size), 0.055 * self.pose);
        let place = Place { x: px, y: py, size: tall, angle: tilt, flip: false };
        // The mohawk grows spikes out of the spectrum.
        let turn = |u: f32, v: f32| (px + (u * tilt.cos() - v * tilt.sin()) * tall, py + (u * tilt.sin() + v * tilt.cos()) * tall);
        let (hx, hy) = (-0.035, -0.31);
        for pass in 0..2 {
            for i in 0..9 {
                let a = (-168.0 + 146.0 * i as f32 / 8.0).to_radians();
                let v = self.bars[3 + i * 6];
                let far = 0.20 + 0.15 * v + if pass == 0 { 0.018 } else { 0.0 };
                let half = if pass == 0 { 0.050 } else { 0.036 };
                let (sin, cos) = a.sin_cos();
                let tip = turn(hx + cos * far, hy + sin * far);
                let l = turn(hx + cos * 0.06 - sin * half, hy + sin * 0.06 + cos * half);
                let r = turn(hx + cos * 0.06 + sin * half, hy + sin * 0.06 - cos * half);
                self.duo.tri([tip, l, r], if pass == 0 { PAPER } else { INK }, 1.0);
            }
        }
        self.duo.v.shadow(&self.punk[0], Place { x: px + tall * 0.025, y: py + tall * 0.02, ..place }, tall * 0.02, 0.8);
        self.duo.sprite_two(&self.punk[0], &self.punk[1], place, 1.0, |v| smoothstep(0.03, 0.90, v) * 0.97);
    }

    fn axe(&mut self) {
        let c = self.cam;
        let (x, y) = SHOTS[self.shot].at;
        self.dots(x, y, 0.95, 0.62 + 0.42 * self.lamp);
        let tilt = 0.52 + 0.03 * self.pose;
        let (px, py) = c.at(x, y);
        let tall = c.len(1.38 + 0.05 * self.kick);
        let place = Place { x: px, y: py, size: tall, angle: tilt, flip: false };
        // Black halo, then the ink printed off register, then the guitar.
        for (dx, dy) in [(-0.02, 0.0), (0.02, 0.0), (0.0, -0.02), (0.0, 0.02)] {
            self.duo.sprite(&self.axe, Place { x: px + dx * c.h, y: py + dy * c.h, ..place }, 1.0, 0.0, |_| 0.02);
        }
        let off = 0.022 + 0.03 * self.snare;
        self.duo.sprite(&self.axe, Place { x: px - c.len(off), y: py + c.len(off * 0.6), ..place }, 1.0, 1.0, |_| 0.95);
        self.duo.sprite(&self.axe, place, 1.0, 0.0, |v| 0.02 + 0.96 * smoothstep(0.05, 0.90, v));
        self.strings(place);
    }

    /// Strings from bridge to nut, swinging with the sound.
    fn strings(&mut self, p: Place) {
        let (sw, sh) = (self.axe.w as f32, self.axe.h as f32);
        let k = p.size / sh;
        let (sin, cos) = p.angle.sin_cos();
        let at = |x: f32, y: f32| {
            let (u, v) = ((x - sw * 0.5) * k, (y - sh * 0.5) * k);
            (p.x + u * cos - v * sin, p.y + u * sin + v * cos)
        };
        const N: usize = 28;
        for s in 0..6 {
            let across = s as f32 / 2.5 - 1.0;
            let band = self.bars[4 + s * 8];
            let swing = 26.0 * band * band + 5.0 * self.snare;
            let point = |i: usize| {
                let u = i as f32 / N as f32;
                let (x0, x1) = (150.0 + across * 25.0, 146.0 + across * 15.0);
                let shape = (u * PI).sin() * (u * PI * (2.0 + s as f32) + self.turn * (31.0 + 7.0 * s as f32)).sin();
                at(x0 + (x1 - x0) * u + shape * swing, 765.0 - 598.0 * u)
            };
            for i in 0..N {
                let tone = if band > 0.45 { INK } else { PAPER };
                self.duo.line(point(i), point(i + 1), 1.0 + 0.7 * band, tone, 0.9);
            }
        }
    }

    fn street(&mut self) {
        let c = self.cam;
        let (x, y) = SHOTS[self.shot].at;
        // A sunburst sprayed on a brick wall. It jumps a step on every beat.
        let step = ease_out((self.since_beat / 0.14).min(1.0));
        let turn = (self.beat as f32 - 1.0 + step) * TAU / 72.0;
        let (px, py) = c.at(x, y - 0.12);
        let (bw, bh) = (c.len(0.19), c.len(0.078));
        let floor = c.at(0.0, 0.86).1;
        let light = 0.10 * self.lamp;
        self.duo.paint(|i, j| {
            if j > floor {
                // Pavement, printed in lines.
                let d = (j - floor) / (c.h - floor).max(1.0);
                return if d < 0.06 { BLACK } else { (0.05 + 0.10 * (1.0 - d), 0.0) };
            }
            let (dx, dy) = (i - px, j - py);
            let ray = ((dy.atan2(dx) + turn) * 12.0 / PI).rem_euclid(2.0);
            let near = dx.hypot(dy) / c.h;
            let v = if ray < 1.0 { 0.88 + light } else { 0.50 + light };
            let row = (j / bh).floor();
            let (u, w) = ((i / bw + if row as i32 % 2 == 0 { 0.0 } else { 0.5 }).fract() * bw, (j / bh).fract() * bh);
            let mortar = u < 1.3 || w < 1.3;
            // Bricks weather unevenly.
            let worn = 0.10 * hash2((i / bw + if row as i32 % 2 == 0 { 0.0 } else { 0.5 }) as i32, row as i32 + 900);
            let v = (v - worn) * if mortar { 0.55 } else { 1.0 };
            (v * (1.0 - 0.35 * smoothstep(0.6, 1.8, near)), 1.0)
        });
        // Half stacks on both sides, and a cable to one of them.
        let s = c.len(0.34);
        for (ax, stack) in [(x - 0.30 * c.h / c.w * 1.55, 2), (x + 0.30 * c.h / c.w * 1.55, 1)] {
            let (cx, cy) = c.at(ax, 0.86);
            for i in 0..stack {
                self.cab(cx, cy - s * (0.5 + i as f32), s, if i == 0 { self.kick } else { self.snare });
            }
        }
        let (a, b) = (c.at(x - 0.02, 0.64), c.at(x + 0.30 * c.h / c.w * 1.55, 0.72));
        let mut last = a;
        for i in 1..=14 {
            let u = i as f32 / 14.0;
            let sag = (u * PI).sin() * c.len(0.22);
            let p = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u + sag);
            self.duo.line(last, p, c.len(0.014).max(1.4), BLACK, 1.0);
            last = p;
        }
        self.punk(x, y + 0.01, 0.94, 0.045);
    }

    /// One loudspeaker, `s` pixels wide, its cone driven by `pump`.
    fn cab(&mut self, x: f32, y: f32, s: f32, pump: f32) {
        if s < 4.0 {
            return;
        }
        let half = s * 0.5;
        let fine = 1.2 / (s * 0.42);
        self.duo.patch((x - half, y - half), (x + half, y + half), |i, j| {
            let (dx, dy) = (i - x, j - y);
            let edge = half - dx.abs().max(dy.abs());
            let r = dx.hypot(dy) / (s * 0.42);
            // Light falls from the top left, so the cone reads as a hollow.
            let side = (-(dx + dy) / dx.hypot(dy).max(1.0) * 0.7).clamp(-1.0, 1.0);
            let band = |a: f32, b: f32| smoothstep(a - fine, a + fine, r) * (1.0 - smoothstep(b - fine, b + fine, r));
            let mut t: Tone = if edge < 1.5 { (0.42, 0.0) } else { (0.09, 0.0) };
            let mut lay = |tone: Tone, a: f32| t = (t.0 + (tone.0 - t.0) * a, t.1 + (tone.1 - t.1) * a);
            lay((0.62 + 0.25 * side, 0.0), band(0.93, 1.0));
            lay((0.03, 0.0), band(-1.0, 0.93));
            let grow = 1.0 + 0.13 * pump;
            lay((0.30 + 0.66 * pump, 1.0), band(0.66 * grow, 0.86));
            lay(((0.20 - 0.16 * side) * (0.7 + 0.5 * r), 0.0), band(-1.0, 0.62 * grow));
            lay((0.40, 0.0), band(0.43 * grow, 0.45 * grow));
            lay((0.62 + 0.30 * side + 0.2 * pump, if pump > 0.5 { 1.0 } else { 0.0 }), band(-1.0, 0.20 * grow));
            (t, 1.0)
        });
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.duo.disc(x + sx * s * 0.42, y + sy * s * 0.42, s * 0.022, (0.6, 0.0), 1.0);
        }
    }

    fn stack(&mut self) {
        let c = self.cam;
        self.duo.paint(|_, _| BLACK);
        let (x, y) = SHOTS[self.shot].at;
        let (cx, cy) = c.at(x, y);
        // One huge cone, and smaller ones packed around it by a fixed plan.
        let big = c.len(0.72);
        let small = big / 2.0;
        let across = (c.w / small) as i32 + 2;
        for i in -across..=across {
            for j in -2..=2 {
                let (px, py) = (cx + (i as f32 + 0.5) * small, cy + (j as f32 + 0.5) * small);
                let hidden = (-1..=0).contains(&i) && (-1..=0).contains(&j);
                if hidden || px < -small || px > c.w + small || py < -small || py > c.h + small {
                    continue;
                }
                // Every cone listens to its own part of the spectrum.
                let r = hash2(i, j + 70);
                let own = self.bars[(r * 50.0) as usize + 4];
                if r > 0.72 {
                    for q in 0..4 {
                        let (ox, oy) = ((q % 2) as f32 - 0.5, (q / 2) as f32 - 0.5);
                        let v = self.bars[34 + q * 6];
                        self.cab(px + ox * small * 0.5, py + oy * small * 0.5, small * 0.5, v);
                    }
                } else {
                    self.cab(px, py, small, own.max(self.kick * 0.5));
                }
            }
        }
        self.cab(cx, cy, big, self.kick);
        // Floor light, so the crowd is not lost against black boxes.
        let (fx, top) = c.at(x, 0.62);
        let light = 0.55 + 0.45 * self.lamp;
        let glow = |i: f32, j: f32| {
            let d = ((j - top) / (c.h - top).max(1.0)).clamp(0.0, 1.0);
            light * smoothstep(0.0, 0.7, d) * (1.0 - 0.5 * smoothstep(0.3, 1.5, (i - fx).abs() / c.h))
        };
        self.duo.patch((0.0, top), (c.w, c.h), |i, j| ((0.92, 1.0), glow(i, j) * 0.85));
        let lift = 0.022 * (1.0 - (self.since_beat / 0.30).min(1.0));
        self.front(lift, 0.92);
    }

    fn deck(&mut self) {
        let c = self.cam;
        let (x, y) = SHOTS[self.shot].at;
        self.dots(x, y, 1.25, 0.60 + 0.45 * self.lamp);
        let (px, py) = c.at(x, y);
        let r = c.len(0.58);
        let bars = self.bars;
        let turn = self.turn * 1.6;
        let label = 0.33 + 0.02 * self.kick;
        self.duo.patch((px - r - 1.0, py - r - 1.0), (px + r + 1.0, py + r + 1.0), |i, j| {
            let (dx, dy) = (i - px, j - py);
            let d = dx.hypot(dy) / r;
            if d > 1.0 {
                return (BLACK, 0.0);
            }
            let angle = dy.atan2(dx);
            if d > 0.975 {
                return (PAPER, 1.0);
            }
            if d < label {
                let hole = d < 0.03;
                let ring = (d - label * 0.90).abs() < 0.012;
                return (if hole || ring { BLACK } else { INK }, 1.0);
            }
            // Grooves light up with the part of the spectrum they carry.
            let u = (d - label) / (0.975 - label);
            let band = bars[((1.0 - u) * (SPECTRUM - 8) as f32) as usize];
            let groove = 0.5 + 0.5 * (d * r * 1.55).sin();
            let sheen = (angle * 2.0 + 0.9).cos().max(0.0).powi(10) * 0.5;
            // A chalk mark shows the record turning.
            let mark = (angle - turn).cos() > 0.9985;
            if mark {
                return (PAPER, 1.0);
            }
            let glow = band * band * (0.35 + 0.65 * groove);
            let shine = 0.05 + 0.06 * groove + sheen * (0.4 + 0.6 * groove);
            ((shine.max(glow), smoothstep(0.10, 0.30, glow - sheen)), 1.0)
        });
        // The label's bolt turns with the record.
        let (sin, cos) = turn.sin_cos();
        let k = r * label * 0.78;
        let p = |u: f32, v: f32| (px + (u * cos - v * sin) * k, py + (u * sin + v * cos) * k);
        self.duo.tri([p(0.25, -0.95), p(-0.55, 0.15), p(0.12, 0.10)], BLACK, 1.0);
        self.duo.tri([p(-0.25, 0.95), p(0.55, -0.15), p(-0.12, -0.10)], BLACK, 1.0);
        self.duo.disc(px, py, r * 0.028, PAPER, 1.0);
        // Tone arm, trembling with the bass.
        let (ax, ay) = c.at(x + 0.62 * c.h / c.w, y - 0.52);
        let tip = (px + r * 0.52, py - r * (0.30 - 0.02 * self.kick));
        let bend = (ax + (tip.0 - ax) * 0.25, ay + (tip.1 - ay) * 0.62);
        for (width, tone) in [(c.len(0.052), BLACK), (c.len(0.026), PAPER)] {
            self.duo.line((ax, ay), bend, width, tone, 1.0);
            self.duo.line(bend, tip, width, tone, 1.0);
        }
        self.duo.disc(ax, ay, c.len(0.075), BLACK, 1.0);
        self.duo.ring(ax, ay, c.len(0.055), c.len(0.02), PAPER, 1.0);
        self.duo.line((tip.0 + r * 0.02, tip.1 - r * 0.05), (tip.0 - r * 0.05, tip.1 + r * 0.08), c.len(0.055), BLACK, 1.0);
        self.duo.line(tip, (tip.0 - r * 0.045, tip.1 + r * 0.07), c.len(0.03), INK, 1.0);
    }

    // ---- effects over the whole picture

    /// Lightning between two points in pixels.
    fn zap(&mut self, a: Point, b: Point, seed: i32, width: f32, alpha: f32) {
        let mut p = vec![a, b];
        let mut jag = (b.0 - a.0).hypot(b.1 - a.1) * 0.16;
        for depth in 0..5 {
            if jag < 1.0 {
                break;
            }
            let mut next = Vec::with_capacity(p.len() * 2);
            for (i, q) in p.windows(2).enumerate() {
                let (dx, dy) = (q[1].0 - q[0].0, q[1].1 - q[0].1);
                let len = dx.hypot(dy).max(1.0);
                let r = (hash2(seed + i as i32 * 7, depth + 40) - 0.5) * 2.0 * jag;
                next.push(q[0]);
                next.push(((q[0].0 + q[1].0) * 0.5 - dy / len * r, (q[0].1 + q[1].1) * 0.5 + dx / len * r));
            }
            next.push(b);
            p = next;
            jag *= 0.52;
        }
        for (w, t, k) in [(width * 2.6, INK, 0.75), (width, PAPER, 1.0)] {
            for q in p.windows(2) {
                self.duo.line(q[0], q[1], w, t, k * alpha);
            }
        }
    }

    fn lightning(&mut self) {
        let c = self.cam;
        for i in 0..self.bolts.len() {
            let b = &self.bolts[i];
            if b.age < 0.0 {
                continue;
            }
            // A bolt takes two or three shapes before it dies.
            let seed = b.seed + (b.age * 22.0) as i32 * 131;
            let alpha = 1.0 - smoothstep(0.10, 0.20, b.age);
            let (from, to) = (c.at(b.from.0, b.from.1), c.at(b.to.0, b.to.1));
            self.zap(from, to, seed, (c.h * 0.009).max(1.2), alpha);
            // One branch.
            let u = 0.3 + 0.3 * hash2(seed + 77, 5);
            let mid = (from.0 + (to.0 - from.0) * u, from.1 + (to.1 - from.1) * u);
            let turn = 0.7 * if hash2(seed + 77, 6) > 0.5 { 1.0 } else { -1.0 };
            let (dx, dy) = ((to.0 - from.0) * 0.35, (to.1 - from.1) * 0.35);
            let end = (mid.0 + dx * f32::cos(turn) - dy * f32::sin(turn), mid.1 + dx * f32::sin(turn) + dy * f32::cos(turn));
            self.zap(mid, end, seed + 9, (c.h * 0.006).max(1.0), alpha * 0.9);
        }
    }

    /// Pressure fronts bend the picture around them by `strength`.
    fn fronts(&mut self, strength: f32) {
        let c = self.cam;
        let bends: Vec<Front> = self
            .shocks
            .iter()
            .map(|s| {
                let ((x, y), r, fade) = s.reach(&c);
                Front { x, y, r, width: c.h * 0.12, push: c.h * 0.065 * fade * strength }
            })
            .collect();
        self.duo.bend(&bends);
    }

    /// The printed ring at the edge of each front.
    fn rings(&mut self) {
        let c = self.cam;
        for s in &self.shocks {
            let ((x, y), r, fade) = s.reach(&c);
            self.duo.ring(x, y, r, 1.0 + c.h * 0.018 * fade, INK, (fade * 1.3).min(1.0));
            self.duo.ring(x, y, r * 0.90, 1.2, PAPER, fade * 0.8);
        }
    }

    fn slips(&mut self, t: f64) {
        if self.slip < 0.10 {
            return;
        }
        let tick = (t * 20.0) as i32;
        let h = self.duo.v.h;
        for i in 0..5 {
            let r = |k: i32| hash2(tick * 7 + i, k);
            if r(1) < self.slip {
                let y = (r(2) * h as f32) as usize / 4 * 4;
                let tall = (4.0 + r(3) * h as f32 * 0.12) as usize / 4 * 4;
                let by = (r(4) - 0.5) * self.duo.v.w as f32 * 0.20 * self.slip;
                self.duo.slip(y, y + tall, by as i32 / 2 * 2);
            }
        }
    }

    // ---- type

    fn set(&mut self, line: &Line, t: f64) {
        let key = (line.text.clone(), self.duo.v.cols, self.duo.v.rows, self.shot, line.start.to_bits());
        if key == self.key {
            return;
        }
        if (&key.0, key.4) != (&self.key.0, self.key.4) {
            self.retire(t);
            self.typed = t;
            self.plan = self.dealer.deal();
        }
        self.key = key;
        let (s, fw, fh) = (&SHOTS[self.shot], self.duo.v.w as f32, self.duo.v.h as f32);
        let column = Column {
            width: (s.text.1 - s.text.0) * fw,
            height: fh * if self.duo.v.rows < 40 { 0.50 } else { 0.46 },
            max: fh * 0.36,
            min: 12.0,
            gap: (fh * 0.045).max(5.0),
            even: false,
        };
        self.poster = Poster::set(&self.font, line, &column);
        self.left = s.text.0 * fw;
        // A long line in a small window takes the whole width, over the picture.
        let height = if self.duo.v.rows >= 20 { ((self.duo.v.rows - HUD_ROWS - 3) * 4) as f32 - 8.0 } else { fh * 0.8 };
        for min in [12.0, 8.0] {
            if self.poster.cells.is_some() {
                self.poster = Poster::set(&self.font, line, &Column { width: 0.90 * fw, height, max: fh * 0.36, min, gap: 4.0, even: false });
                self.left = 0.05 * fw;
            }
        }
        if self.poster.cells.is_some() {
            self.left = s.text.0 * fw;
        }
        if line.start < 0.0 {
            for (i, g) in self.poster.glyphs.iter_mut().enumerate() {
                g.start = 0.2 + i as f64 * KEY_SECS;
            }
            if let Some(b) = &mut self.poster.cells {
                for (i, l) in b.letters.iter_mut().enumerate() {
                    l.start = i as f64 * KEY_SECS;
                }
            }
        }
    }

    /// Let go of the current line, which then breaks.
    fn retire(&mut self, t: f64) {
        self.key = Default::default();
        let poster = std::mem::take(&mut self.poster);
        if !poster.glyphs.is_empty() {
            let (at, pos) = self.shown;
            self.gone = Some(Gone { poster, at, pos, since: t, way: (hash2(self.plan.1, 71) * 5.0) as usize });
        }
    }

    /// The previous line in pieces, thrown away from the last pressure front.
    fn debris(&mut self, f: &Frame, alpha: f32) {
        let Some(g) = &self.gone else { return };
        let u = ((f.t - g.since) / SHATTER_SECS) as f32;
        if !(0.0..1.0).contains(&u) {
            self.gone = None;
            return;
        }
        let fh = self.duo.v.h as f32;
        let (cx, cy) = (g.poster.w as f32 * 0.5, g.poster.h as f32 * 0.5);
        for (i, l) in g.poster.glyphs.iter().enumerate().filter(|(_, l)| l.start <= g.pos) {
            let (dx, dy) = ((l.mid - cx) / cx.max(1.0), (l.y as f32 + l.h as f32 * 0.5 - cy) / cy.max(1.0));
            let size = (l.h / 5).max(3);
            l.shatter(&mut self.duo, g.at, size, INK, alpha * (1.0 - smoothstep(0.55, 1.0, u)), |shard| {
                let r = |k| hash2(shard + i as i32 * 101, k) - 0.5;
                let go = ease_out(u) * fh;
                let (x, y) = ((dx * 0.26 + r(1) * 0.34) * go, (dy * 0.12 + r(2) * 0.30 - 0.05) * go + 0.55 * fh * u * u);
                // Blown apart, swept off to a side, thrown up, or crumbling.
                let late = (u - 0.25 * (r(3) + 0.5)).max(0.0);
                let (x, y) = match g.way {
                    1 => (1.9 * fh * late * late + x * 0.2, y * 0.35),
                    2 => (-1.9 * fh * late * late + x * 0.2, y * 0.35),
                    3 => (x * 0.6, -1.5 * fh * late * late + r(2) * 0.10 * go),
                    4 => (x * 0.12, 2.2 * fh * late * late),
                    _ => (x, y),
                };
                (x as i32, y as i32)
            });
        }
    }

    /// The space a word crosses on its way in.
    fn room(&self, w: &Word, [ox, oy]: [i32; 2]) -> Room {
        let (fw, fh) = (self.duo.v.w as f32, self.duo.v.h as f32);
        let (vx, vy) = self.cam.at(self.source().0, self.source().1);
        Room {
            left: (ox + w.b.0) as f32 + 4.0,
            right: fw - (ox + w.a.0) as f32 + 4.0,
            above: (oy + w.b.1) as f32 + 4.0,
            below: fh - (oy + w.a.1) as f32 + 4.0,
            // Out of the heart of the picture.
            far: (vx - ox as f32 - (w.a.0 + w.b.0) as f32 * 0.5, vy - oy as f32 - (w.a.1 + w.b.1) as f32 * 0.5),
            height: fh,
        }
    }

    /// Print the current line; returns its rectangle in pixels.
    fn print(&mut self, mid: f32, pos: f64, f: &Frame, alpha: f32) -> [i32; 4] {
        let (fw, fh) = (self.duo.v.w as f32, self.duo.v.h as f32);
        let rows = self.duo.v.rows as i32;
        // The type thumps with the bass, all of it by the same whole pixels.
        let thump = (self.kick * fh * 0.012).round() as i32;
        let ox = self.left as i32 / 2 * 2;
        let mut y = (mid * fh - self.poster.h as f32 * 0.5) as i32;
        if rows >= 20 {
            y = y.max(18).min((rows - HUD_ROWS as i32 - 3) * 4 - self.poster.h).max(4);
        }
        let oy = y.div_euclid(4) * 4;
        let rect = [ox, oy, ox + self.poster.w, oy + self.poster.h];
        if alpha <= 0.01 {
            return rect;
        }
        if self.poster.cells.is_some() {
            self.print_cells(ox, oy, pos, alpha);
            return rect;
        }
        self.shown = ([ox, oy], pos);
        let poster = std::mem::take(&mut self.poster);
        let age = (f.t - self.typed) as f32;
        let pad = (fh * 0.018).max(2.0);

        let words = words(&poster);
        let rows_of: Vec<usize> = words.iter().map(|w| w.row).collect();
        let moves = self.plan.0.moves(&rows_of, self.plan.1);
        let progress: Vec<f32> =
            words.iter().zip(&moves).map(|(w, m)| if *m == Move::Slam { 1.0 } else { Move::progress((pos - w.start) as f32) }).collect();
        // Letters of a word still on its way have not arrived, sung or not.
        let here = |g: &super::poster::Glyph| progress[g.word] >= 1.0;

        // Spikes stand up from the first row like a mohawk, one per letter.
        if let Some(row) = poster.rows.first() {
            let top = (oy + row.top) as f32 - pad;
            let cap = (row.base - row.top) as f32;
            for g in poster.glyphs.iter().filter(|g| g.row == 0 && g.start <= pos && here(g)) {
                let grow = ease_out(((pos - g.start) as f32 / 0.22).min(1.0));
                let u = g.mid / poster.w.max(1) as f32;
                let v = self.bars[(4.0 + u * 44.0) as usize % SPECTRUM];
                let tall = (cap * 0.10 + fh * 0.15 * v) * grow;
                let half = (g.w as f32 * 0.46).max(1.5);
                let x = ox as f32 + g.mid;
                let lean = half * 0.9 * (hash2(g.x, 17) - 0.5);
                self.duo.tri([(x - half, top + 2.0), (x + half, top + 2.0), (x + lean, top - tall)], INK, alpha);
            }
        }
        // Torn strips of black paper, slapped on one after the other.
        let seed = self.key.0.len() as i32;
        for (i, row) in poster.rows.iter().enumerate() {
            let k = ease_out(((age - 0.05 * i as f32) / 0.16).clamp(0.0, 1.0));
            if k <= 0.0 {
                continue;
            }
            let i = i as i32;
            let shift = (hash2(seed, i + 7) - 0.5) * fw * 0.012;
            let (x0, y0) = (ox as f32 - pad * 2.0 + shift, (oy + row.top) as f32 - pad);
            let (wide, y1) = (row.x1 as f32 + pad * 4.0, (oy + row.base) as f32 + pad);
            // Pulled out from either end.
            let (x0, x1) = if hash2(self.plan.1 + i * 17, 72) > 0.5 { (x0, x0 + wide * k) } else { (x0 + wide * (1.0 - k), x0 + wide) };
            self.duo.patch((x0 - 3.0, y0 - 2.0), (x1 + 3.0, y1 + 4.0), |x, y| {
                let tear = |k: i32, at: f32| (hash2((at / 3.0) as i32 + seed, k + i * 9) - 0.5) * 2.6;
                let inside = (x - x0 - tear(1, y)).min(x1 + tear(2, y) - x).min(y - y0 - tear(3, x) * 0.5).min(y1 + tear(4, x) * 0.7 - y);
                // Torn paper shows its white core along the lower edge.
                let core = y > y1 - 1.0 && inside < 1.6;
                (if core { (0.88, 0.0) } else { BLACK }, (inside + 0.5).clamp(0.0, 1.0) * alpha * 0.96)
            });
        }
        // Paint runs down from the last row for as long as the line stands.
        if let Some(last) = poster.rows.len().checked_sub(1) {
            let y0 = (oy + poster.rows[last].base) as f32;
            for g in poster.glyphs.iter().filter(|g| g.row == last && g.start <= pos) {
                let r = |k| hash2(g.x + seed * 13, k);
                if r(1) < 0.45 {
                    continue;
                }
                let run = (pos - g.start) as f32 - 0.25 - 0.5 * r(2);
                let len = pad + fh * (0.05 + 0.13 * r(3)) * (1.0 - (-run.max(0.0) * 0.9).exp());
                if run > 0.0 {
                    let x = ox as f32 + g.x as f32 + g.w as f32 * (0.25 + 0.5 * r(4));
                    let w = (fh * 0.009).max(1.3);
                    self.duo.line((x, y0 - 1.0), (x, y0 + len), w, INK, alpha);
                    self.duo.disc(x, y0 + len, w * 0.95, INK, alpha);
                }
            }
        }
        // The loudest word sits in a block of ink that follows the voice. Small
        // letters would clog, so there the word itself takes the ink.
        let caps = poster.rows.iter().map(|r| r.base - r.top).min().unwrap_or(0);
        let boxed = poster.star.filter(|_| caps >= 24);
        if let Some(star) = boxed {
            let word: Vec<_> = poster.glyphs.iter().filter(|g| g.word == star).collect();
            // Words that land whole fill their box at once.
            let whole = moves[star] != Move::Slam;
            let end = word.iter().rfind(|g| if whole { here(g) } else { g.start <= pos });
            if let (Some(a), Some(b)) = (word.first(), end) {
                let row = &poster.rows[a.row];
                let side = pad * if a.joined { 0.6 } else { 0.9 };
                let x0 = (ox + a.x) as f32 - side;
                let x1 = (ox + b.x + b.w as i32) as f32 + side;
                self.duo.rect((x0, (oy + row.top) as f32 - pad * 0.8), (x1, (oy + row.base) as f32 + pad * 0.8), INK, alpha);
            }
        }
        self.debris(f, alpha);

        // Off register for a moment, then in place; every kick loosens it. The ink
        // goes down first, so it never lies over a neighbouring letter.
        for g in poster.glyphs.iter().filter(|g| boxed != Some(g.word) && here(g)) {
            let since = (pos - g.start) as f32 - SLAM_SECS * 0.5;
            let off = (fh * (0.022 * (1.0 - smoothstep(0.0, 0.25, since)) + 0.008 * self.kick)).round() as i32;
            if since >= 0.0 && off > 0 {
                g.print(&mut self.duo, [ox - off, oy + off / 2], INK, alpha * 0.95);
            }
        }
        let mut landed: Vec<(Point, f32, i32)> = Vec::new();
        let waiting = if moves.iter().all(|m| *m == Move::Slam) { 0.34 } else { 0.19 };
        for (i, g) in poster.glyphs.iter().enumerate() {
            let since = (pos - g.start) as f32 + SLAM_SECS * 0.5;
            let starred = boxed == Some(g.word);
            let flies = moves[g.word] != Move::Slam;
            if !here(g) || since <= 0.0 && !flies {
                // Waiting letters are printed weakly, more so in lines
                // with words still to come from elsewhere.
                let a = smoothstep(0.0, 0.12, age - 0.08 - 0.012 * i as f32) * alpha;
                // The place empties as the word sets off, or it would show twice.
                let gap = if flies { 1.0 - smoothstep(-0.3, 0.1, progress[g.word]) } else { 1.0 };
                g.print(&mut self.duo, [ox, oy], (waiting, 0.0), a * gap);
                continue;
            }
            let rest: Tone = if starred {
                (0.03, 0.0)
            } else if poster.star == Some(g.word) {
                INK
            } else {
                (0.97, 1.0 - smoothstep(0.10, 0.60, since))
            };
            if flies {
                // In place, but its letters still light up one by one.
                let w = &words[g.word];
                let p = moves[g.word].pose(progress[g.word], &self.room(w, [ox, oy]));
                let at = [ox + p.dx.round() as i32, oy + p.dy.round() as i32];
                let wait = if starred { (0.40, 1.0) } else { (0.62, 0.0) };
                g.print(&mut self.duo, at, if since > 0.0 { rest } else { wait }, alpha);
                if since > 0.0 {
                    landed.push((((ox as f32 + g.mid), oy as f32 + g.middle().1), since, i as i32));
                }
                continue;
            }
            if since < SLAM_SECS {
                // Down from close to the eye, and slightly turned.
                let u = since / SLAM_SECS;
                let k = 1.0 + 1.1 * (1.0 - u * u);
                let lean = (hash2(i as i32, 5) - 0.5) * 0.9 * (1.0 - u);
                g.stamp(&mut self.duo, [ox, oy], k, lean, if starred { PAPER } else { INK }, alpha * (0.45 + 0.55 * u));
                continue;
            }
            let middle = (ox as f32 + g.mid, oy as f32 + g.y as f32 + g.h as f32 * 0.5);
            landed.push((middle, since - SLAM_SECS, i as i32));
            // Joined letters move as a word, or their headline would break.
            let part = if g.joined { g.word } else { i };
            let jolt = if hash2(part as i32 + self.beat as i32 * 3, 9) > 0.5 { thump } else { -thump };
            g.print(&mut self.duo, [ox, oy + jolt], rest, alpha);
        }
        // Words on their way pass over everything that is already there.
        for (wi, w) in words.iter().enumerate() {
            let u = progress[wi];
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let room = self.room(w, [ox, oy]);
            let (cx, cy) = ((w.a.0 + w.b.0) as f32 * 0.5, (w.a.1 + w.b.1) as f32 * 0.5);
            let straight = matches!(moves[wi], Move::Left | Move::Right | Move::Drop | Move::Rise);
            // Echoes of the ink trail behind.
            for echo in (0..4).rev() {
                let p = moves[wi].pose((u - echo as f32 * 0.07).max(0.0), &room);
                let a = alpha * [1.0, 0.45, 0.28, 0.16][echo] * if straight { 1.0 } else { smoothstep(0.0, 0.25, u) };
                let tone = if echo == 0 && u > 0.45 { PAPER } else { INK };
                for g in poster.glyphs.iter().filter(|g| g.word == wi) {
                    if straight {
                        g.print(&mut self.duo, [ox + p.dx as i32, oy + p.dy as i32], tone, a);
                    } else if echo < 3 {
                        let (gx, gy) = g.middle();
                        let (sin, cos) = p.angle.sin_cos();
                        let (x, y) = ((gx - cx) * p.k, (gy - cy) * p.k);
                        let at = (ox as f32 + cx + p.dx + x * cos - y * sin, oy as f32 + cy + p.dy + x * sin + y * cos);
                        g.place(&mut self.duo, at, p.k, p.angle, tone, a);
                    }
                }
            }
        }
        // Sparks fly off each letter as it lands, and a current jumps to it
        // from the ones before.
        for &(p, age, i) in landed.iter().rev().take(8) {
            if age < 0.20 {
                let u = age / 0.20;
                for q in 0..6 {
                    let r = |k| hash2(i * 11 + q, k);
                    let (s, c) = (r(21) * TAU).sin_cos();
                    let (a, b) = (fh * (0.05 + 0.12 * ease_out(u)), fh * (0.05 + (0.12 + 0.06 * r(22)) * ease_out(u).sqrt()));
                    let tone = if q % 2 == 0 { INK } else { PAPER };
                    self.duo.line((p.0 + c * a, p.1 + s * a), (p.0 + c * b, p.1 + s * b), (fh * 0.010).max(1.3), tone, alpha * (1.0 - u));
                }
            }
        }
        if let [.., from, to] = landed[..]
            && to.1 < 0.22 {
                let seed = to.2 * 17 + (f.t * 24.0) as i32;
                let back = landed[landed.len().saturating_sub(4)].0;
                let fade = alpha * (1.0 - to.1 / 0.22);
                self.zap(back, to.0, seed, (fh * 0.004).max(0.8), fade);
                let up = (to.0.0 + (to.0.0 - from.0.0) * 1.5, to.0.1 - fh * (0.12 + 0.10 * hash2(seed, 4)));
                self.zap(to.0, up, seed + 3, (fh * 0.004).max(0.8), fade);
            }
        self.poster = poster;
        rect
    }

    /// Lyrics in the terminal's own letters, on black strips.
    fn print_cells(&mut self, ox: i32, oy: i32, pos: f64, alpha: f32) {
        let Some(b) = self.poster.cells.take() else { return };
        let spot = SPOTS[self.spot];
        for l in &b.letters {
            let (x, y) = ((ox + l.x) as f32, (oy + l.y) as f32);
            self.duo.rect((x - 4.0, y - 2.0), (x + l.w as f32 + 4.0, y + 6.0), BLACK, 0.94 * alpha);
        }
        for l in &b.letters {
            let since = (pos - l.start) as f32;
            let color = if since < 0.0 { GREY } else { mix(spot, WHITE, smoothstep(0.15, 0.7, since)) };
            let a = if since < 0.0 { 0.45 } else { 1.0 };
            self.layer.put((ox + l.x) / 2, (oy + l.y) / 4, l.sym.clone(), l.w / 2, color, a * alpha, true);
        }
        self.poster.cells = Some(b);
    }

    /// Terminal text on a solid label.
    fn label(&mut self, x: i32, y: i32, s: &str, color: Rgb, back: Tone, alpha: f32) {
        if alpha <= 0.02 || s.is_empty() || y < 0 || y as usize >= self.duo.v.rows {
            return;
        }
        let end = x + width(s) as i32;
        self.duo.rect((x as f32 * 2.0 - 2.0, y as f32 * 4.0), (end as f32 * 2.0 + 2.0, y as f32 * 4.0 + 4.0), back, alpha);
        text(&mut self.layer, x, y, s, color, alpha, true);
    }

    fn lyrics(&mut self, tr: &TrackView, f: &Frame, alpha: f32) {
        let s = &SHOTS[self.shot];
        let Script { cue, next } = script(tr);
        // Without lyrics the title comes back with every cut and then makes room.
        let card = matches!(cue, Cue::Card);
        let brief = tr.lyrics.is_none_or(|l| l.lines.is_empty()) && self.since > 5.0 && tr.age > 6.0;
        let words = match cue {
            Cue::Card if brief => None,
            Cue::Card => Some(spoken(tr.title)),
            Cue::Count(n) => Some(spoken(&n.to_string())),
            Cue::Line(l) => Some(l.clone()).filter(|l| !l.text.is_empty()),
            Cue::Nothing => None,
        };
        let typed = !matches!(cue, Cue::Line(_));
        let Some(l) = words else {
            self.retire(f.t);
            return self.debris(f, alpha);
        };
        self.set(&l, f.t);
        let pos = if typed { f.t - self.typed } else { tr.lyric_position };
        let rect = self.print(s.text.2, pos, f, alpha);

        // What comes next, on a label under the line.
        let rows = self.duo.v.rows as i32;
        if rows < 14 {
            return;
        }
        let room = ((s.text.1 - s.text.0) * self.duo.v.cols as f32) as usize;
        let y = ((rect[3] + 3).div_euclid(4) + if rows < 40 { 2 } else { 4 }).min(rows - HUD_ROWS as i32 - 1);
        let x = rect[0] / 2;
        if card {
            let who = if tr.artist.is_empty() { tr.source } else { tr.artist };
            self.label(x, y, &truncate(&who.to_uppercase(), room), NIGHT, INK, alpha);
        } else if let Some(n) = next.filter(|n| n.text.chars().any(is_hindi)) {
            self.coming(rect, y, &n.text, room, alpha);
        } else if let Some(n) = next.filter(|_| y * 4 >= rect[3]) {
            self.label(x, y, &truncate(&n.text.to_uppercase(), room), WHITE, BLACK, alpha * 0.95);
        }
    }

    /// The next line in small drawn letters, if there is room under the current
    /// one. Terminals space Hindi badly.
    fn coming(&mut self, over: [i32; 4], y: i32, line: &str, room: usize, alpha: f32) {
        if self.coming.0 != line || self.coming.1 != room {
            let c = Column { width: room as f32 * 2.0, height: 22.0, max: 22.0, min: 8.0, gap: 40.0, even: false };
            self.coming = (line.into(), room, Poster::set(&self.font, &spoken(line), &c));
        }
        let p = std::mem::take(&mut self.coming.2);
        let (ox, oy) = (over[0], (y * 4).min((self.duo.v.rows as i32 - HUD_ROWS as i32) * 4 - p.h - 2));
        if p.cells.is_none() && oy >= over[3] + 6 {
            self.duo.rect((ox as f32 - 4.0, oy as f32 - 2.0), ((ox + p.w) as f32 + 4.0, (oy + p.h) as f32 + 2.0), BLACK, alpha * 0.95);
            for g in &p.glyphs {
                g.print(&mut self.duo, [ox, oy], (0.86, 0.0), alpha);
            }
        }
        self.coming.2 = p;
    }

    // ---- the frame around it

    /// The song as the loudness heard so far, above a line of facts.
    fn strip(&mut self, f: &Frame, alpha: f32) {
        let (cols, rows) = (self.duo.v.cols, self.duo.v.rows);
        if rows < 10 || cols < 30 || alpha <= 0.02 {
            return;
        }
        let (fw, fh) = (self.duo.v.w as f32, self.duo.v.h as f32);
        let top = fh - 14.0;
        self.duo.patch((0.0, top - 3.0), (fw, fh), |x, y| {
            let tear = (hash2((x / 3.0) as i32, 55) - 0.5) * 3.0;
            let d = y - top - tear;
            (if d < 1.0 { (0.88, 0.0) } else { BLACK }, (d + 0.5).clamp(0.0, 1.0) * alpha)
        });
        let track = f.track.as_ref();
        if let Some((tr, d)) = track.and_then(|t| Some((t, t.duration.filter(|d| *d > 1.0)?))) {
            let played = (tr.position / d).clamp(0.0, 1.0) as f32;
            let (left, right) = (stamp(tr.position), stamp(d));
            let (x0, x1) = ((3 + width(&left) + 2) as i32, (cols - 5 - width(&right)) as i32);
            let y = rows as i32 - 2;
            text(&mut self.layer, 3, y, &left, WHITE, alpha, true);
            text(&mut self.layer, x1 + 2, y, &right, GREY, alpha * 0.9, false);
            let n = (x1 - x0).max(1);
            let mid = y as f32 * 4.0;
            let heard = &self.heard;
            let kick = self.kick;
            self.duo.patch((x0 as f32 * 2.0, mid - 4.5), (x1 as f32 * 2.0, mid + 4.5), |px, py| {
                let i = (px / 2.0) as i32 - x0;
                // Bars one pixel wide with one between.
                if px as i32 % 2 == 1 {
                    return (BLACK, 0.0);
                }
                let u = (i as f32 + 0.5) / n as f32;
                let (a, b) = ((i as usize * BINS) / n as usize, ((i + 1) as usize * BINS) / n as usize);
                let loud = heard[a.min(BINS - 1)..b.clamp(a + 1, BINS)].iter().copied().fold(0.0, f32::max);
                let now = (u - played).abs() * n as f32 <= 0.75;
                let half = if now { 3.0 + 0.6 * kick } else if u < played { 0.6 + 2.9 * loud } else { 0.6 };
                let tone = if now { PAPER } else if u < played { INK } else { (0.38, 0.0) };
                (tone, (half + 0.5 - (py - mid).abs()).clamp(0.0, 1.0) * alpha)
            });
        }

        let y = rows as i32 - 1;
        let mut facts = Vec::new();
        facts.extend(f.warning.map(str::to_uppercase));
        if let Some(t) = track {
            if t.offset != 0.0 {
                facts.push(format!("SYNC {:+.2}S", t.offset));
            }
            facts.extend(Some(t.lyrics_note.to_uppercase()).filter(|s| !s.is_empty()));
        }
        if cols >= 150 {
            facts.push("1-9 STYLE   A AUTO   [ ] SYNC   L LYRICS   H HIDE   Q QUIT".into());
        }
        while facts.len() > 1 && width(&facts.join("  /  ")) > cols * 60 / 100 {
            facts.pop();
        }
        let right = truncate(&facts.join("  /  "), cols * 60 / 100);
        let x = cols as i32 - 3 - width(&right) as i32;
        text(&mut self.layer, x, y, &right, GREY, 0.85 * alpha, false);
        let room = (x - 6).max(0) as usize;
        let name = match track {
            Some(t) if t.artist.is_empty() => format!("{}  /  {}", t.source, t.title),
            Some(t) => format!("{}  /  {} - {}", t.source, t.title, t.artist),
            None if f.idle < 0.5 => "Unknown track  /  press I".into(),
            None => String::new(),
        };
        text(&mut self.layer, 3, y, &truncate(&name.to_uppercase(), room), SPOTS[self.spot], alpha, true);
    }

    fn standby(&mut self, f: &Frame) {
        let paused = f.track.as_ref();
        self.set(&spoken(if paused.is_some() { "Paused" } else { "Make some noise" }), f.t);
        let s = &SHOTS[self.shot];
        let r = self.print(s.text.2, f.t - self.typed, f, f.idle);
        let note = paused.map_or("Play something in any app".into(), |t| {
            if t.artist.is_empty() { t.title.to_owned() } else { format!("{} - {}", t.title, t.artist) }
        });
        let room = ((s.text.1 - s.text.0) * self.duo.v.cols as f32) as usize;
        let y = (r[3] + 3).div_euclid(4) + if self.duo.v.rows < 40 { 2 } else { 4 };
        self.label(r[0] / 2, y, &truncate(&note.to_uppercase(), room), NIGHT, INK, f.idle);
    }
}

impl Style for Riot {
    fn draw(&mut self, f: &Frame, buf: &mut Buffer) {
        let (cols, rows) = (buf.area.width as usize, buf.area.height as usize);
        self.duo.resize(cols, rows);
        self.layer.reset(cols, rows);
        if cols == 0 || rows == 0 {
            return;
        }
        let line = f.track.as_ref().and_then(|t| t.lyrics?.index_at(t.lyric_position + LEAD));
        let new_line = line != self.line;
        self.line = line;
        self.step(f, new_line);

        // Each cut lands with a punch of the zoom, each kick with a nudge.
        let (w, h) = (self.duo.v.w as f32, self.duo.v.h as f32);
        let jolt = (self.kick - 0.55).max(0.0) * h * 0.016;
        let r = |k| hash2(self.beat as i32, k) - 0.5;
        self.cam = Cam { w, h, zoom: 1.0 + 0.22 * (-self.since * 11.0).exp() + 0.020 * self.kick, shake: (r(1) * 2.0 * jolt, r(2) * 2.0 * jolt) };

        self.compose(f);
        self.lightning();
        self.fronts(1.0);
        self.rings();
        if f.idle > 0.0 {
            let dim = 1.0 - 0.5 * f.idle;
            self.duo.v.map(|_, _, v| v * dim);
        }
        if let Some(t) = &f.track
            && f.idle < 0.5 {
                self.lyrics(t, f, (1.0 - f.idle * 2.0) * f.lyrics_alpha);
            }
        if f.idle >= 0.5 {
            self.standby(f);
        }
        // The words feel the pressure too, but have to stay readable.
        self.fronts(0.28);
        self.slips(f.t);
        if f.t < self.flash.1 {
            self.duo.v.map(|_, _, v| 1.0 - v);
        }

        let hud = (1.0 - f.idle) * f.hud_alpha;
        self.strip(f, hud);
        if let Some((msg, a)) = f.toast {
            let s = truncate(&msg.to_uppercase(), cols.saturating_sub(8));
            self.label(cols as i32 / 2 - width(&s) as i32 / 2, 1, &s, NIGHT, PAPER, a);
        }
        let inks = Inks { black: NIGHT, paper: WHITE, spot: SPOTS[self.spot] };
        self.writer.write(&self.duo, &self.layer, &inks, f.mode, f.tolerance, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{beat_detector::AudioFrame, renderer::ColorMode};

    /// Long lines used to fall back to the terminal's letters, which break Hindi
    /// apart and skip every entrance.
    #[test]
    fn long_lines_are_drawn_in_small_windows() {
        for text in ["वो ओ देखे CROWD में औ चाहती जाना ALL IN (AAH)", "Louder than the falling rain on every roof in town"] {
            for (cols, rows) in [(80, 24), (100, 30), (120, 30), (200, 50)] {
                for shot in 0..SHOTS.len() {
                    let mut r = Riot::new();
                    r.duo.resize(cols, rows);
                    r.shot = shot;
                    r.set(&spoken(text), 0.0);
                    let p = &r.poster;
                    assert!(p.cells.is_none() && !p.glyphs.is_empty(), "{text} at {cols}x{rows}");
                    assert!(r.left as i32 + p.w <= r.duo.v.w as i32, "{text} leaves the window at {cols}x{rows}");
                    assert!(p.h <= ((rows - HUD_ROWS - 3) * 4) as i32, "{text} is too tall at {cols}x{rows}");
                }
            }
        }
    }

    /// Even with twelve kicks a second, large lights stay below three pulses.
    #[test]
    fn fast_drums_do_not_turn_into_a_strobe() {
        let mut r = Riot::new();
        let (mut last, mut rising, mut pulses, mut fronts) = (0.0, false, 0, 0);
        for i in 0..600 {
            let mut audio = AudioFrame::default();
            let kick = i % 5 == 0;
            audio.impulse[KICK] = 1.0 - (i % 5) as f32 * 0.2;
            let hit = [0.0, if kick { 1.0 } else { 0.0 }, 0.0, 0.0];
            let f = Frame {
                t: i as f64 / 60.0,
                dt: 1.0 / 60.0,
                audio: &audio,
                hit,
                idle: 0.0,
                track: None,
                lyrics_alpha: 1.0,
                hud_alpha: 1.0,
                toast: None,
                warning: None,
                mode: ColorMode::TrueColor,
                tolerance: 3,
            };
            r.step(&f, false);
            // A pulse is a rise after a fall; a pause on the way up is not a new one.
            if r.lamp > last + 1e-4 {
                pulses += !rising as i32;
                rising = true;
            } else if r.lamp < last - 1e-4 {
                rising = false;
            }
            fronts += (r.since_beat == 0.0) as i32;
            last = r.lamp;
        }
        assert!((10..=30).contains(&pulses), "{pulses} pulses in ten seconds");
        assert!(fronts > pulses, "the beat itself keeps going");
    }
}

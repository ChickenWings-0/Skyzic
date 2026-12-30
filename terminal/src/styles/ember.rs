//! Style 3, "Ember": love songs. Drawn moments of a girl and a boy in gradients
//! of pink and red, changing on the beat; lyrics typed in golden embers with vines
//! and roses on them; and, while the beat is small, flowers all over the window.

use super::{
    Cue, Frame, Script, Style, TrackView,
    briar::{Briar, Growth},
    couple::{Eye, Pen},
    ease_out,
    garden::Garden,
    pace::{Mood, Pace},
    plate::Plate,
    scenery::{self, Hour, Moment, SCENES, Scene},
    script,
    shape::{Type, is_hindi},
    spoken, stamp,
    tint::TintWriter,
    type_setter::{Block, Limits},
};
use crate::{
    beat_detector::{HIGH, KICK, MID, SPECTRUM, SUB},
    lyrics::Line,
    renderer::{Rgb, TextLayer, gradient, hash2, hex, mix, noise2, smoothstep},
    ui::{text, truncate, width},
};
use ratatui::buffer::Buffer;
use rayon::prelude::*;
use std::f32::consts::TAU;

/// Brightness to colour. Every picture runs from one of the two to the other.
const PINK: [Rgb; 6] = [hex(0x26071C), hex(0x74204F), hex(0xC43E7C), hex(0xF4709F), hex(0xFFAAC6), hex(0xFFEDF2)];
const RED: [Rgb; 6] = [hex(0x1C0308), hex(0x660A1C), hex(0xB4142C), hex(0xE93A42), hex(0xFF8674), hex(0xFFE6DA)];
/// Vines, leaves and roses on the lyrics.
const BRIAR: [Rgb; 6] = [hex(0x14020A), hex(0x6A0C26), hex(0xBE2246), hex(0xEE5276), hex(0xFFA0B6), hex(0xFFEFF2)];
const GOLD: [Rgb; 5] = [hex(0x5E1E04), hex(0xC75A06), hex(0xFFB010), hex(0xFFCB2E), hex(0xFFF3B8)];
const NIGHT: Rgb = hex(0x1A0410);
const CREAM: Rgb = hex(0xFFE9C9);
const ROSE: Rgb = hex(0xFFC4D2);

/// Titles are typed at this pace, since nobody sings them.
const KEY_SECS: f64 = 0.07;
const WITHER_SECS: f64 = 0.50;
/// Lyrics stay on their side of the picture for at least this long.
const SIDE_SECS: f64 = 11.0;
const HUD_ROWS: usize = 3;
const MAX_EMBERS: usize = 260;

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    r: f32,
    seed: f32,
}

/// A petal on its way down from the lyrics.
struct Petal {
    x: f32,
    y: f32,
    life: f32,
    seed: i32,
}

struct Gone {
    block: Block,
    briar: Briar,
    at: [i32; 2],
    pos: f64,
    since: f64,
}

/// One picture: a scene with its hour, side, camera and colours.
#[derive(Clone, Copy)]
struct Take {
    scene: Scene,
    hour: Hour,
    mirror: bool,
    seed: i32,
    age: f32,
    /// Way of the camera: closer or further, left or right.
    way: f32,
    /// Direction of the gradient, and which end is red.
    angle: f32,
    /// Shift of the gradient over time.
    phase: f32,
}

/// How one picture turns into the next.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Turn {
    Dissolve,
    /// A soft edge passes over, along this angle.
    Sweep(f32),
    /// Opens from the couple in the shape of a heart.
    Heart,
    /// Clouds over.
    Cloud,
}

/// A layer with coverage. Everything is drawn twice, onto black and onto white;
/// what differs afterwards is what was left uncovered.
#[derive(Default)]
struct Veil {
    ink: Plate,
    clear: Plate,
}

impl Veil {
    fn reset(&mut self, cols: usize, rows: usize) {
        self.ink.resize(cols, rows);
        self.clear.resize(cols, rows);
        self.ink.v.fill(0.0);
        self.clear.v.fill(1.0);
    }
    fn draw(&mut self, f: impl Fn(&mut Plate)) {
        f(&mut self.ink);
        f(&mut self.clear);
    }
    /// Coverage and brightness.
    fn at(&self, i: usize) -> (f32, f32) {
        let a = 1.0 - (self.clear.v[i] - self.ink.v[i]);
        (a, if a > 0.003 { self.ink.v[i] / a } else { 0.0 })
    }
}

pub struct Ember {
    font: Type,
    small: Type,
    picture: Plate,
    /// The picture that is leaving.
    before: Plate,
    /// How much of a pixel is gold, how hot it is, and light on its surroundings.
    gold: Plate,
    heat: Plate,
    halo: Plate,
    /// Darkness behind the words.
    shade: Plate,
    /// Plants behind and in front of the words.
    under: Veil,
    over: Veil,
    garden: Garden,
    px: Vec<Rgb>,
    layer: TextLayer,
    writer: TintWriter,

    pace: Pace,
    /// Scenes still to come before any is shown again.
    deck: Vec<Scene>,
    take: Take,
    /// The take before, the way it turns, and how long that takes.
    leaving: Option<(Take, Turn, f32)>,
    count: usize,
    dice: i32,
    /// 1 during a flashback.
    rush: f32,
    /// Side of the lyrics, and since when.
    mirror: bool,
    sided: f64,

    bass: f32,
    warm: f32,
    air: f32,
    kick: f32,
    bars: [f32; SPECTRUM],
    beat: f32,

    block: Block,
    briar: Briar,
    wide: bool,
    gone: Option<Gone>,
    shown: ([i32; 2], f64),
    /// Rectangle of the lyrics on the last frame.
    rect: [i32; 4],
    key: (String, usize, usize, bool, u64),
    typed: f64,
    struck: (usize, f64),
    caret: Option<(f32, f32)>,
    petals: Vec<Petal>,
    sparks: Vec<Spark>,
    /// Sparks owed, so their number does not depend on the frame rate.
    owed: f32,
    coming: (String, usize, Block),
}

impl Ember {
    pub fn new() -> Self {
        Self::with(super::dice())
    }

    fn with(dice: i32) -> Self {
        let khand = include_bytes!("../../assets/fonts/Khand-Bold.ttf");
        let mut e = Self {
            font: Type::new(include_bytes!("../../assets/fonts/CourierPrime-Bold.ttf"), khand),
            small: Type::new(khand, khand),
            picture: Plate::default(),
            before: Plate::default(),
            gold: Plate::default(),
            heat: Plate::default(),
            halo: Plate::default(),
            shade: Plate::default(),
            under: Veil::default(),
            over: Veil::default(),
            garden: Garden::new(dice),
            px: Vec::new(),
            layer: TextLayer::default(),
            writer: TintWriter::default(),
            pace: Pace::new(),
            deck: Vec::new(),
            take: Take { scene: Scene::River, hour: Hour::Sunset, mirror: false, seed: 0, age: 0.0, way: 1.0, angle: 0.4, phase: 0.0 },
            leaving: None,
            count: 0,
            dice,
            rush: 0.0,
            mirror: false,
            sided: 0.0,
            bass: 0.0,
            warm: 0.0,
            air: 0.0,
            kick: 0.0,
            bars: [0.0; SPECTRUM],
            beat: 0.0,
            block: Block::default(),
            briar: Briar::default(),
            wide: false,
            gone: None,
            shown: ([0; 2], 0.0),
            rect: [0; 4],
            key: Default::default(),
            typed: 0.0,
            struck: (0, 0.0),
            caret: None,
            petals: Vec::new(),
            sparks: Vec::new(),
            owed: 0.0,
            coming: Default::default(),
        };
        e.take = e.next_take();
        e
    }

    fn roll(&self, k: i32) -> f32 {
        hash2(self.dice + self.count as i32 * 101, k)
    }

    /// Draw the next scene from the shuffled deck.
    fn next_take(&mut self) -> Take {
        self.count += 1;
        if self.deck.is_empty() {
            let mut all = SCENES.to_vec();
            for i in (1..all.len()).rev() {
                all.swap(i, (self.roll(40 + i as i32) * (i + 1) as f32) as usize % (i + 1));
            }
            // The next one is taken from the end.
            if self.count > 1 && all.last() == Some(&self.take.scene) {
                all.swap(0, SCENES.len() - 1);
            }
            self.deck = all;
        }
        Take {
            scene: self.deck.pop().unwrap(),
            hour: [Hour::Sunset, Hour::Dusk, Hour::Morning][(self.roll(3) * 3.0) as usize % 3],
            mirror: self.mirror,
            seed: self.dice % 997 + self.count as i32,
            age: 0.0,
            way: if self.roll(5) > 0.5 { 1.0 } else { -1.0 },
            angle: self.roll(6) * TAU,
            phase: self.roll(7) * TAU,
        }
    }

    fn cut(&mut self, secs: f32) {
        let turn = if secs < 0.3 {
            // Quick ones stay simple.
            if self.roll(8) < 0.6 { Turn::Dissolve } else { Turn::Sweep(self.roll(9) * TAU) }
        } else {
            match (self.roll(8) * 4.0) as usize {
                0 => Turn::Dissolve,
                1 => Turn::Sweep(self.roll(9) * TAU),
                2 => Turn::Heart,
                _ => Turn::Cloud,
            }
        };
        let old = self.take;
        self.take = self.next_take();
        self.leaving = Some((old, turn, secs));
    }

    fn step(&mut self, f: &Frame) {
        let a = f.audio;
        let live = 1.0 - f.idle;
        let ease = |old: &mut f32, to: f32, up: f32, down: f32| *old += (to - *old) * (1.0 - (-f.dt * if to > *old { up } else { down }).exp());
        ease(&mut self.bass, a.level[SUB].max(a.level[KICK]) * live, 6.0, 2.2);
        ease(&mut self.warm, a.level[MID] * live, 5.0, 2.0);
        ease(&mut self.air, a.level[HIGH] * live, 5.0, 2.0);
        ease(&mut self.kick, a.impulse[KICK].max(a.impulse[SUB]) * live, 30.0, 5.0);
        for (b, v) in self.bars.iter_mut().zip(&a.spectrum) {
            ease(b, v * live, 9.0, 3.5);
        }
        self.beat += f.dt * a.features.bpm.map_or(1.5, |b| b / 60.0).clamp(0.9, 2.4) * live.max(0.3);
        let beat = self.pace.hear(f);
        // Lyrics that changed sides want a picture to match.
        let asked = self.take.mirror != self.mirror;
        if beat.is_some() && let Some(secs) = self.pace.cut(f.t, asked) {
            self.cut(secs);
        }
        self.take.age += f.dt;
        let age = self.take.age;
        if let Some((old, _, secs)) = &mut self.leaving {
            old.age += f.dt;
            if age >= *secs {
                self.leaving = None;
            }
        }
        ease(&mut self.rush, (self.pace.mood == Mood::Flash) as i32 as f32 * live, 3.0, 2.0);
        self.garden.step(f.t as f32, f.dt, (self.picture.w, self.picture.h), self.pace.mood == Mood::Soft, beat, self.rect);
    }

    fn eye(&self, t: &Take) -> Eye {
        let (w, h) = (self.picture.w as f32, self.picture.h as f32);
        // The camera is always on its way, a little, and pushes in on quick cuts.
        let drift = (t.age * 0.4).min(3.0) - 0.4;
        let push = 0.10 * self.rush * (-t.age * 5.0).exp();
        Eye {
            w,
            h,
            zoom: 1.03 + 0.030 * drift * t.way.max(0.0) + 0.012 * drift.max(0.0) + push,
            pan: (0.022 * drift * t.way, 0.0),
            // Narrow windows push the subject inwards, wide ones leave it air.
            at: if w < h * 1.25 { 0.5 } else if t.scene == Scene::Close { 0.71 } else { 0.72 },
            mirror: t.mirror,
        }
    }

    fn paint(&mut self, f: &Frame) {
        for (take, old) in [(Some(self.take), false), (self.leaving.map(|l| l.0), true)] {
            let Some(t) = take else { continue };
            let eye = self.eye(&t);
            let m = Moment { t: f.t as f32, age: t.age, hour: t.hour, seed: t.seed, bass: self.bass, bars: &self.bars, beat: self.beat };
            scenery::draw(t.scene, &mut Pen { plate: if old { &mut self.before } else { &mut self.picture }, eye }, &m);
        }
    }

    // ---- golden type

    fn set(&mut self, line: &Line, t: f64) {
        let (cols, rows) = (self.gold.cols, self.gold.rows);
        let fresh = (&line.text, line.start.to_bits()) != (&self.key.0, self.key.4);
        // Lyrics move to the other side now and then, but never in mid-line.
        if fresh && t - self.sided > SIDE_SECS && line.start >= 0.0 {
            self.mirror = !self.mirror;
            self.sided = t;
        }
        let key = (line.text.clone(), cols, rows, self.mirror, line.start.to_bits());
        if key == self.key {
            return;
        }
        if fresh {
            self.retire(t);
            self.typed = t;
        }
        self.key = key;
        let (fw, fh) = (self.gold.w as f32, self.gold.h as f32);
        let floor = if rows >= 16 { ((rows - HUD_ROWS - 2) * 4) as f32 - 6.0 } else { fh * 0.8 };
        let hindi = line.text.chars().any(is_hindi);
        let lead = if rows < 40 { 0.98 } else { 1.14 };
        let limits = Limits { width: 0.44 * fw, height: floor.min(fh * if rows < 40 { 0.76 } else { 0.66 }), max: fh * if rows >= 40 { 0.20 } else if hindi { 0.36 } else { 0.24 }, min: 15.0, lead, right: self.mirror };
        self.block = Block::set(&self.font, line, &limits);
        self.wide = false;
        // Long lines in small windows use the whole width, over the picture.
        if self.block.cells || rows < 40 && (hindi || self.block.em < 24.0) {
            for min in [14.0, 9.0] {
                let limits = Limits { width: 0.90 * fw, height: floor, min, ..limits };
                let block = Block::set(if min < 14.0 { &self.small } else { &self.font }, line, &limits);
                if !block.cells && (self.block.cells || block.em > self.block.em * 1.15) {
                    (self.block, self.wide) = (block, true);
                }
            }
        }
        if line.start < 0.0 {
            for (i, l) in self.block.letters.iter_mut().enumerate() {
                l.start = 0.2 + i as f64 * KEY_SECS;
            }
        }
        let seed = line.text.bytes().fold(line.start as i32, |h, b| h.wrapping_mul(31).wrapping_add(b as i32));
        self.briar = Briar::plant(&self.block, seed);
    }

    /// Let the current line wither, with sparks and petals.
    fn retire(&mut self, t: f64) {
        self.key = Default::default();
        self.caret = None;
        let (block, briar) = (std::mem::take(&mut self.block), std::mem::take(&mut self.briar));
        if block.letters.is_empty() {
            return;
        }
        let (at, pos) = self.shown;
        for (i, (x, y)) in briar.blooms(&block, pos).enumerate() {
            for k in 0..2 {
                let r = |n| hash2(i as i32 * 5 + k, n) - 0.5;
                self.petals.push(Petal {
                    x: at[0] as f32 + x + r(1) * block.em * 0.3,
                    y: at[1] as f32 + y + r(2) * block.em * 0.3,
                    life: 1.9 + 1.4 * r(3),
                    seed: i as i32 * 5 + k,
                });
            }
        }
        for (i, l) in block.letters.iter().enumerate().filter(|(_, l)| l.start <= pos && !block.cells) {
            for k in 0..2 {
                let r = |n| hash2(i as i32 * 7 + k, n + (t * 10.0) as i32);
                self.spark((at[0] + l.x) as f32 + r(1) * l.w as f32, (at[1] + l.base) as f32 - r(2) * block.em * 0.6, -0.45 * r(3), 1.3 + 1.5 * r(4));
            }
        }
        self.gone = Some(Gone { block, briar, at, pos, since: t });
    }

    fn spark(&mut self, x: f32, y: f32, delay: f32, life: f32) {
        if self.sparks.len() >= MAX_EMBERS {
            return;
        }
        let h = self.gold.h as f32;
        let seed = hash2(x as i32 * 31 + self.sparks.len() as i32, y as i32);
        let r = (0.35 + 0.65 * hash2(y as i32, x as i32)) * (h * 0.0052).clamp(0.8, 1.7);
        self.sparks.push(Spark { x, y, vx: (seed - 0.45) * h * 0.05, vy: -h * (0.035 + 0.075 * hash2(x as i32, 77)), age: delay, life, r, seed });
    }

    /// Embers in the air: a few rise all the time, more with the music.
    fn embers(&mut self, f: &Frame, alpha: f32) {
        let (w, h) = (self.gold.w as f32, self.gold.h as f32);
        self.owed += f.dt * (5.0 + 13.0 * self.warm + 6.0 * self.air) * (1.0 - 0.6 * f.idle);
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            let r = |k| hash2((f.t * 997.0) as i32 + self.sparks.len() as i32 * 3, k);
            let (x, y) = (r(1) * w, h * (0.72 + 0.26 * r(2)));
            self.spark(x, y, 0.0, 2.6 + 2.6 * r(3));
        }
        let t = f.t as f32;
        for s in &mut self.sparks {
            s.age += f.dt;
            if s.age > 0.0 {
                s.x += (s.vx + h * 0.030 * (t * 1.3 + s.seed * 40.0).sin()) * f.dt;
                s.y += s.vy * f.dt;
            }
        }
        self.sparks.retain(|s| s.age < s.life && s.y > -4.0);
        for s in &self.sparks {
            if s.age <= 0.0 {
                continue;
            }
            let u = s.age / s.life;
            let a = smoothstep(0.0, 0.12, u) * (1.0 - smoothstep(0.55, 1.0, u)) * (0.75 + 0.25 * (t * 7.0 + s.seed * 50.0).sin()) * alpha;
            self.gold.disc(s.x, s.y, s.r, 1.0, a);
            self.heat.disc(s.x, s.y, s.r + 1.0, 0.95 - 0.55 * u, 1.0);
            let g = s.r * 4.5;
            self.halo.map_rect((s.x - g, s.y - g), (s.x + g, s.y + g), |x, y, old| {
                let d = ((x as f32 + 0.5 - s.x).hypot(y as f32 + 0.5 - s.y) / g).min(1.0);
                old + 0.42 * a * (1.0 - d) * (1.0 - d)
            });
        }
    }

    /// Darken what lies behind words, with soft edges.
    fn calm(&mut self, a: (f32, f32), b: (f32, f32), strength: f32, feather: f32) {
        self.shade.map_rect((a.0 - feather, a.1 - feather), (b.0 + feather, b.1 + feather), |x, y, old| {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = (a.0 - px).max(px - b.0).max(0.0).hypot((a.1 - py).max(py - b.1).max(0.0));
            old.max(strength * (1.0 - smoothstep(0.0, feather, d)))
        });
    }

    /// What is left of the line before, and petals on their way down.
    fn remains(&mut self, f: &Frame, alpha: f32) {
        if let Some(g) = &self.gone {
            let k = ((f.t - g.since) / WITHER_SECS) as f32;
            if (0.0..1.0).contains(&k) {
                let growth = Growth { ox: g.at[0] as f32, oy: g.at[1] as f32, pos: g.pos, t: f.t as f32, gust: self.kick * 0.6, life: 1.0 - ease_out(k), alpha };
                self.under.draw(|p| g.briar.draw(p, &g.block, &growth, false));
                for (i, l) in g.block.letters.iter().enumerate().filter(|(_, l)| l.start <= g.pos) {
                    // Letters burn out one by one.
                    let u = k - 0.40 * hash2(i as i32, 77);
                    let a = 1.0 - smoothstep(0.05, 0.32, u);
                    if g.block.cells {
                        self.layer.put((g.at[0] + l.x) / 2, (g.at[1] + l.y) / 4, l.sym.clone(), l.w / 2, GOLD[3], a * alpha, true);
                    } else {
                        l.print(&mut self.gold, g.at[0], g.at[1], 1.0, a * alpha);
                        l.print(&mut self.heat, g.at[0], g.at[1], 0.66 - 0.5 * smoothstep(-0.15, 0.25, u), 1.0);
                    }
                }
                self.over.draw(|p| g.briar.draw(p, &g.block, &growth, true));
            } else {
                self.gone = None;
            }
        }
        let (dt, t) = (f.dt, f.t as f32);
        for p in &mut self.petals {
            p.life -= dt;
            let r = hash2(p.seed, 61);
            p.y += dt * (16.0 + 14.0 * r);
            p.x += dt * 14.0 * (t * (2.0 + r) + p.seed as f32).sin();
            let turn = (t * (3.0 + 2.0 * r) + p.seed as f32).sin();
            let a = (p.life * 1.5).clamp(0.0, 1.0) * alpha;
            self.over.draw(|q| q.line((p.x - 1.6, p.y - turn), (p.x + 1.6, p.y + turn), 1.9, 0.72 + 0.2 * r, a));
        }
        self.petals.retain(|p| p.life > 0.0);
    }

    /// Type the current line; returns its rectangle in pixels.
    fn print(&mut self, pos: f64, f: &Frame, alpha: f32) -> [i32; 4] {
        let (rows, t) = (self.gold.rows as i32, f.t);
        let (fw, h) = (self.gold.w as f32, self.gold.h as f32);
        let (w, tall) = (self.block.w as f32, self.block.h);
        // In the middle of the free side, leaning outwards.
        let margin = if self.wide { (fw - w) * 0.5 } else { 0.06 * fw + ((0.44 * fw - w) * 0.30).max(0.0) };
        let ox = if self.mirror && !self.wide { fw - margin - w } else { margin }.max(0.0) as i32 / 2 * 2;
        let floor = if rows >= 16 { (rows - HUD_ROWS as i32 - 2) * 4 } else { rows * 4 };
        let mid = floor / 2 + if rows >= 30 { 4 } else { 2 };
        // Roses stand on the first row.
        let head = if self.block.em > 24.0 { (self.block.em * 0.34) as i32 } else { 3 };
        let y = (mid - tall / 2).max(head).min(floor - tall).max(3);
        let oy = y.div_euclid(4) * 4;
        let rect = [ox, oy, ox + self.block.w, oy + tall];
        self.remains(f, alpha);
        if alpha <= 0.01 || self.block.letters.is_empty() {
            return rect;
        }
        // Dusk settles behind the words, deeper when flowers stand there.
        let since = (t - self.typed) as f32;
        let deep = if self.garden.bare() { 0.52 } else { 0.70 };
        let deep = deep * alpha * smoothstep(0.0, 0.4, since);
        // Row by row, so the dusk follows the shape of the text.
        for (x0, x1, base) in rows_of(&self.block) {
            let (y0, y1) = ((oy + base) as f32 - self.block.em * 0.62, (oy + base) as f32);
            self.calm(((ox + x0) as f32, y0), ((ox + x1) as f32, y1), deep, h * if self.wide { 0.13 } else { 0.26 });
        }
        self.shown = ([ox, oy], pos);
        let mut fresh = Vec::new();
        let b = &self.block;
        let growth = Growth { ox: ox as f32, oy: oy as f32, pos, t: t as f32, gust: self.kick * 0.6, life: 1.0, alpha };
        self.under.draw(|p| self.briar.draw(p, b, &growth, false));
        let drop = b.h / 60 + 1;
        // Light of the burning words on their surroundings, row by row.
        let far = h * 0.12;
        let mut row = 0;
        while row < b.letters.len() && !b.cells {
            let base = b.letters[row].base;
            let n = b.letters[row..].iter().take_while(|l| l.base == base).count();
            let sung = b.letters[row..row + n].iter().filter(|l| l.start <= pos);
            let (x0, x1) = sung.fold((f32::MAX, f32::MIN), |s, l| (s.0.min((ox + l.x) as f32), s.1.max((ox + l.x) as f32 + l.w as f32)));
            if x0 < x1 {
                let (y0, y1) = ((oy + base) as f32 - b.em * 0.6, (oy + base) as f32);
                let glow = (0.24 + 0.16 * self.bass) * alpha;
                self.halo.map_rect((x0 - far, y0 - far), (x1 + far, y1 + far), |x, y, old| {
                    let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
                    let d = (x0 - x).max(x - x1).max(0.0).hypot((y0 - y).max(y - y1).max(0.0)) / far;
                    old.max(glow * (1.0 - d.min(1.0)).powi(2))
                });
            }
            row += n;
        }
        for (i, l) in b.letters.iter().enumerate() {
            let since = (pos - l.start) as f32;
            let sung = smoothstep(-0.02, 0.03, since);
            // Words to come wait as dim embers, lit in a scattered order.
            let ghost = 0.34 * smoothstep(0.0, 0.10, (t - self.typed) as f32 - 0.18 - hash2(i as i32, 401) * 0.30);
            let a = (ghost + (1.0 - ghost) * sung) * alpha;
            if a <= 0.01 {
                continue;
            }
            if b.cells {
                self.layer.put((ox + l.x) / 2, (oy + l.y) / 4, l.sym.clone(), l.w / 2, mix(GOLD[1], GOLD[3], sung), a.max(0.55 * alpha), true);
                continue;
            }
            // The hammer: a letter lands from slightly above, white hot, and cools.
            let lift = if sung > 0.0 { (b.em * 0.14 * (1.0 - smoothstep(0.0, 0.075, since))) as i32 / 2 * 2 } else { 0 };
            let hot = 0.42 + sung * (0.24 + 0.34 * (-since.max(0.0) * 2.6).exp());
            self.under.draw(|p| l.print(p, ox + drop, oy + drop - lift, 0.02, 0.88 * a.sqrt() * alpha));
            l.print(&mut self.gold, ox, oy - lift, 1.0, a);
            l.print(&mut self.heat, ox, oy - lift, hot, 1.0);
            if (0.0..f.dt).contains(&since) {
                fresh.push(((ox + l.x) as f32 + l.w as f32 * 0.5, (oy + l.base) as f32 - b.em * 0.3));
            }
        }
        self.over.draw(|p| self.briar.draw(p, b, &growth, true));

        // A caret follows the voice, and blinks while it rests.
        let sung = b.letters.iter().take_while(|l| l.start <= pos).count();
        if sung != self.struck.0 {
            self.struck = (sung, t);
        }
        if !b.cells && sung > 0 {
            let l = &b.letters[sung - 1];
            let goal = ((ox + l.end) as f32, (oy + l.base) as f32);
            let (x, y) = self.caret.filter(|c| c.1 == goal.1).unwrap_or(goal);
            let x = x + (goal.0 - x) * (1.0 - (-f.dt * 22.0).exp());
            self.caret = Some((x, goal.1));
            let rest = t - self.struck.1;
            if rest < 0.5 || (rest / 0.53) as i64 % 2 == 0 {
                let x = x.floor() + 0.5;
                let wide = (b.em * 0.05).max(1.0);
                self.gold.line((x, y + 1.0), (x, y - b.em * 0.68), wide, 1.0, alpha);
                self.heat.line((x, y + 1.0), (x, y - b.em * 0.68), wide + 1.0, 0.92, 1.0);
            }
        }
        // Every key throws a few sparks.
        for (i, (x, y)) in fresh.into_iter().enumerate() {
            for k in 0..3 {
                let r = |n| hash2((t * 60.0) as i32 + i as i32 * 17 + k, n);
                self.spark(x + (r(1) - 0.5) * h * 0.04, y + (r(2) - 0.5) * h * 0.04, -0.2 * r(3), 1.1 + 1.4 * r(4));
            }
        }
        rect
    }

    fn lyrics(&mut self, tr: &TrackView, f: &Frame, alpha: f32) {
        let Script { cue, next } = script(tr);
        let card = matches!(cue, Cue::Card);
        // Without lyrics the title comes back now and then.
        let brief = tr.lyrics.is_none_or(|l| l.lines.is_empty()) && tr.age > 7.0 && tr.age % 24.0 > 6.0;
        let typed = !matches!(cue, Cue::Line(_));
        let words = match cue {
            Cue::Card if brief => None,
            Cue::Card => Some(spoken(tr.title)),
            Cue::Count(n) => Some(spoken(&n.to_string())),
            Cue::Line(l) => Some(l.clone()).filter(|l| !l.text.is_empty()),
            Cue::Nothing => None,
        };
        let Some(l) = words else {
            self.retire(f.t);
            self.rect = [0; 4];
            return self.remains(f, alpha);
        };
        self.set(&l, f.t);
        let pos = if typed { f.t - self.typed } else { tr.lyric_position };
        self.rect = self.print(pos, f, alpha);
        let who = if tr.artist.is_empty() { tr.source } else { tr.artist };
        let under = if card { Some((who, true)) } else { next.map(|n| (n.text.as_str(), false)) };
        if let Some((s, strong)) = under {
            self.under(self.rect, s, strong, alpha * smoothstep(0.3, 0.9, (f.t - self.typed) as f32));
        }
    }

    /// A quiet line below the type: the artist, or the words to come.
    fn under(&mut self, over: [i32; 4], s: &str, strong: bool, alpha: f32) {
        let (cols, rows) = (self.gold.cols, self.gold.rows as i32);
        let floor = rows - HUD_ROWS as i32 - 1;
        // Leaves hang a little below the last row of type.
        let y = (over[3] + 3).div_euclid(4) + if rows < 40 { 1 } else { 3 };
        let mid = (over[0] + over[2]) / 2;
        let room = (cols * 44 / 100).max(12);
        if rows < 14 || alpha <= 0.02 || y > floor {
            return;
        }
        if s.chars().any(is_hindi) {
            // Terminals space Hindi badly, so it is drawn.
            if self.coming.0 != s || self.coming.1 != room {
                let l = Limits { width: room as f32 * 2.0, height: 24.0, max: 22.0, min: 9.0, lead: 1.1, right: false };
                self.coming = (s.into(), room, Block::set(&self.small, &spoken(s), &l));
            }
            let b = std::mem::take(&mut self.coming.2);
            let (ox, oy) = ((mid - b.w / 2).clamp(4, (cols as i32 * 2 - b.w - 4).max(4)), y * 4);
            if !b.cells && oy + b.h <= (floor + 1) * 4 {
                self.calm((ox as f32, oy as f32), ((ox + b.w) as f32, (oy + b.h) as f32), 0.66 * alpha, 8.0);
                self.under.draw(|p| b.letters.iter().for_each(|l| l.print(p, ox, oy, 0.86, 0.92 * alpha)));
            }
            self.coming.2 = b;
            return;
        }
        let s = truncate(s, room);
        let x = (mid / 2 - width(&s) as i32 / 2).clamp(1, (cols as i32 - width(&s) as i32 - 1).max(1));
        self.calm((x as f32 * 2.0, y as f32 * 4.0), ((x + width(&s) as i32) as f32 * 2.0, y as f32 * 4.0 + 4.0), 0.80 * alpha, 7.0);
        text(&mut self.layer, x, y, &s, if strong { GOLD[3] } else { ROSE }, alpha, strong);
    }

    /// The song as a thread that glows up to a small heart.
    fn thread(&mut self, f: &Frame, alpha: f32) {
        let (cols, rows) = (self.gold.cols, self.gold.rows);
        if rows < 10 || cols < 30 || alpha <= 0.02 {
            return;
        }
        let (fw, fh) = (self.gold.w as f32, self.gold.h as f32);
        let deep = (HUD_ROWS as f32 + 2.0) * 4.0;
        self.shade.map_rect((0.0, fh - deep), (fw, fh), |_, y, v| v.max(0.88 * smoothstep(0.0, 0.62, (y as f32 - (fh - deep)) / deep) * alpha));
        let y = rows as i32 - 1;
        if let Some(tr) = &f.track {
            if let Some(d) = tr.duration.filter(|d| *d > 1.0) {
                let u = (tr.position / d).clamp(0.0, 1.0) as f32;
                let (x0, x1) = (6.0, fw - 6.0);
                let line = fh - 7.0;
                let x = x0 + (x1 - x0) * u;
                self.under.draw(|p| p.map_rect((x0, line - 0.5), (x1, line + 0.5), |_, _, v| v + (0.62 - v) * 0.7 * alpha));
                self.gold.line((x0, line), (x, line), 1.2, 1.0, alpha);
                self.heat.map_rect((x0 - 1.0, line - 2.0), (x + 5.0, line + 3.0), |i, _, _| 0.35 + 0.35 * (i as f32 - x0) / (x - x0).max(1.0));
                let s = 3.1 + 1.0 * self.bass;
                self.gold.map_rect((x - s * 2.0, line - s * 2.0), (x + s * 2.0, line + s * 2.0), |i, j, old| {
                    let (a, b) = ((i as f32 + 0.5 - x) / s, (line - j as f32 - 0.5) / s + 0.15);
                    let q = a * a + (b - a.abs().sqrt() * 0.72).powi(2) - 1.0;
                    old.max((0.5 - q * s * 0.5).clamp(0.0, 1.0) * alpha)
                });
                self.heat.map_rect((x - s * 2.0, line - s * 2.0), (x + s * 2.0, line + s * 2.0), |_, _, _| 0.86);
                let end = stamp(d);
                text(&mut self.layer, cols as i32 - 3 - width(&end) as i32, y, &end, ROSE, 0.8 * alpha, false);
            }
            let at = stamp(tr.position);
            text(&mut self.layer, 3, y, &at, CREAM, alpha, true);
            let name = if tr.artist.is_empty() { tr.title.to_owned() } else { format!("{} \u{b7} {}", tr.title, tr.artist) };
            let name = truncate(&name, cols.saturating_sub(24));
            text(&mut self.layer, (cols as i32 - width(&name) as i32) / 2, y, &name, ROSE, 0.95 * alpha, false);
        }
        if let Some(w) = f.warning {
            let s = truncate(w, cols.saturating_sub(8));
            text(&mut self.layer, (cols as i32 - width(&s) as i32) / 2, y - 2, &s, GOLD[3], alpha, true);
        }
    }

    fn standby(&mut self, f: &Frame) {
        let paused = f.track.as_ref();
        self.set(&spoken(if paused.is_some() { "Just a moment" } else { "Play our song" }), f.t);
        self.rect = self.print(f.t - self.typed, f, f.idle);
        let note = paused.map_or("Play something in any app".into(), |t| {
            if t.artist.is_empty() { t.title.to_owned() } else { format!("{} \u{b7} {}", t.title, t.artist) }
        });
        self.under(self.rect, &note, true, f.idle);
    }

    /// Mix the layers: pictures, flowers, dusk, vines, gold, and roses on top.
    fn develop(&mut self, t: f32, dim: f32) {
        let (w, h) = (self.picture.w, self.picture.h);
        self.px.resize(w * h, [0.0; 3]);
        const N: usize = 256;
        let ramp = |c: &[Rgb]| -> Vec<Rgb> { (0..N).map(|i| gradient(c, i as f32 / (N - 1) as f32)).collect() };
        let (pink, red, plant, gold) = (ramp(&PINK), ramp(&RED), ramp(&BRIAR), ramp(&GOLD));
        let at = |c: &[Rgb], v: f32| c[(v.clamp(0.0, 1.0) * (N - 1) as f32) as usize];
        let (fw, fh) = (w as f32, h as f32);
        let half = fw.hypot(fh) * 0.5;
        // Share of red across the window: from none on one side to all on the
        // other, with an edge that wanders like silk.
        let blush = |k: &Take| {
            let (s, c) = (k.angle + 0.12 * (t * 0.23 + k.phase).sin()).sin_cos();
            let shift = 0.10 * (t * 0.31 + k.phase).sin();
            move |x: f32, y: f32| {
                let (x, y) = ((x - fw * 0.5) / half, (y - fh * 0.5) / half);
                let u = x * c + y * s + shift + 0.10 * ((x * s - y * c) * 4.0 + t * 0.4).sin();
                smoothstep(-0.62, 0.62, u)
            }
        };
        let now = blush(&self.take);
        let old = self.leaving.as_ref().map(|l| blush(&l.0));
        let eye = self.eye(&self.take);
        let core = eye.px((0.0, 0.5));
        // How far the new picture has come at a point, 0 to 1.
        let arrived = self.leaving.map(|(_, turn, secs)| {
            // It starts with the beat and comes to rest gently.
            let u = 1.0 - (1.0 - (self.take.age / secs).clamp(0.0, 1.0)).powf(1.7);
            move |x: f32, y: f32| {
                let (order, soft) = match turn {
                    Turn::Dissolve => return smoothstep(0.0, 1.0, u),
                    Turn::Sweep(a) => (0.5 + 0.5 * ((x - fw * 0.5) * a.cos() + (y - fh * 0.5) * a.sin()) / half, 0.45),
                    Turn::Heart => {
                        let (a, b) = ((x - core.0) / fh, (core.1 - y) / fh);
                        ((a.hypot(b + 0.10 - a.abs().sqrt() * 0.42) / 1.75).min(1.0), 0.16)
                    }
                    Turn::Cloud => (smoothstep(0.12, 0.88, 0.65 * noise2(x / fh * 4.0, y / fh * 4.0) + 0.35 * noise2(x / fh * 11.0 + 9.0, y / fh * 11.0)), 0.55),
                };
                smoothstep(0.0, 1.0, (u * (1.0 + soft) - order) / soft)
            }
        });
        // During a flashback the corners darken, and light leaks in after a cut.
        let rush = self.rush;
        let leak = rush * 0.30 * (-self.take.age * 7.0).exp();
        let leak_x = if self.take.way > 0.0 { 0.0 } else { fw };
        let bare = self.garden.bare();
        let (new, before) = (&self.picture.v, &self.before.v);
        let (g, heat, halo, shade) = (&self.gold.v, &self.heat.v, &self.halo.v, &self.shade.v);
        let (under, over, garden, warm) = (&self.under, &self.over, &self.garden.ink, self.warm);
        self.px.par_chunks_mut(w.max(1)).enumerate().for_each(|(y, row)| {
            let fy = y as f32 + 0.5;
            for (x, p) in row.iter_mut().enumerate() {
                let i = y * w + x;
                let fx = x as f32 + 0.5;
                let (mut v, mut share) = (new[i], now(fx, fy));
                if let (Some(k), Some(old)) = (&arrived, &old) {
                    let k = k(fx, fy);
                    v = before[i] + (v - before[i]) * k;
                    let was = old(fx, fy);
                    share = was + (share - was) * k;
                }
                v *= dim;
                if rush > 0.01 {
                    let d = ((fx / fw - 0.5) * 2.0).hypot((fy / fh - 0.5) * 2.0);
                    v *= 1.0 - 0.60 * rush * smoothstep(0.75, 1.45, d);
                }
                // Dusk darkens the ink before it is coloured, so light places turn
                // to deep pink and not to grey, and highlights more than shadows.
                let k = shade[i];
                v *= (1.0 - k) / (1.0 + 1.5 * k * v);
                let mut c = mix(at(&pink, v), at(&red, v), share);
                if leak > 0.01 {
                    let l = leak * (-(fx - leak_x).abs() / fw * 3.2).exp();
                    c = std::array::from_fn(|k| c[k] + PINK[4][k] * l * (1.0 - c[k]));
                }
                if !bare {
                    let q = garden[i];
                    let l = (1.0 - k) / (1.0 + 1.2 * k);
                    let tint = [1.0, 1.0 - 0.70 * k, 1.0 - 0.42 * k];
                    c = std::array::from_fn(|n| (q[n] * l * tint[n] + NIGHT[n] * k * q[3]) * dim + c[n] * (1.0 - q[3]));
                }
                let l = halo[i].min(0.9);
                if l > 0.004 {
                    c = std::array::from_fn(|k| c[k] + GOLD[2][k] * l * (1.0 - c[k] * 0.75) * 0.62);
                }
                let (a, tone) = under.at(i);
                if a > 0.003 {
                    c = mix(c, at(&plant, tone), a.min(1.0));
                }
                if g[i] > 0.003 {
                    // Embers never burn quite evenly.
                    let grain = 0.16 * (noise2(fx * 0.13 + t * 0.7, fy * 0.13 - t * 1.1) - 0.5) + 0.05 * warm;
                    c = mix(c, at(&gold, heat[i] + grain), g[i].min(1.0));
                }
                let (a, tone) = over.at(i);
                *p = if a > 0.003 { mix(c, at(&plant, tone), a.min(1.0)) } else { c };
            }
        });
    }
}

/// Left end, right end and baseline of every row, relative to the block.
fn rows_of(b: &Block) -> Vec<(i32, i32, i32)> {
    let mut rows: Vec<(i32, i32, i32)> = Vec::new();
    for l in &b.letters {
        match rows.last_mut() {
            Some(r) if r.2 == l.base => (r.0, r.1) = (r.0.min(l.x), r.1.max(l.x + l.w as i32)),
            _ => rows.push((l.x, l.x + l.w as i32, l.base)),
        }
    }
    rows
}

impl Style for Ember {
    fn draw(&mut self, f: &Frame, buf: &mut Buffer) {
        let (cols, rows) = (buf.area.width as usize, buf.area.height as usize);
        for p in [&mut self.picture, &mut self.before, &mut self.gold, &mut self.heat, &mut self.halo, &mut self.shade] {
            p.resize(cols, rows);
        }
        self.under.reset(cols, rows);
        self.over.reset(cols, rows);
        self.layer.reset(cols, rows);
        if cols == 0 || rows == 0 {
            return;
        }
        for p in [&mut self.gold, &mut self.heat, &mut self.halo, &mut self.shade] {
            p.v.fill(0.0);
        }
        self.step(f);
        self.paint(f);
        if !self.garden.bare() {
            self.garden.paint(f.t as f32);
        }
        if let Some(t) = &f.track
            && f.idle < 0.5 {
                self.lyrics(t, f, (1.0 - f.idle * 2.0) * f.lyrics_alpha);
            }
        if f.idle >= 0.5 {
            self.standby(f);
        }
        self.embers(f, 1.0);
        self.thread(f, (1.0 - f.idle) * f.hud_alpha);
        if let Some((msg, a)) = f.toast {
            let s = truncate(msg, cols.saturating_sub(8));
            let x = cols as i32 / 2 - width(&s) as i32 / 2;
            self.calm((x as f32 * 2.0 - 4.0, 3.0), ((x + width(&s) as i32) as f32 * 2.0 + 4.0, 9.0), 0.8 * a, 6.0);
            text(&mut self.layer, x, 1, &s, GOLD[3], a, true);
        }
        self.develop(f.t as f32, 1.0 - 0.25 * f.idle);
        self.writer.write(&self.px, (cols, rows), &self.layer, f.mode, f.tolerance, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{beat_detector::AudioFrame, renderer::ColorMode};
    use ratatui::layout::Rect;

    const FPS: f64 = 30.0;

    /// A song without lyrics whose kick falls every `every` frames.
    fn play(e: &mut Ember, i: usize, every: usize, strength: f32, size: (u16, u16)) {
        let mut audio = AudioFrame { level: [strength * 0.7; 4], ..Default::default() };
        audio.features.bpm = Some((60.0 * FPS / every as f64) as f32);
        let mut hit = [0.0; 4];
        if i.is_multiple_of(every) {
            hit[KICK] = strength;
        }
        let f = Frame {
            t: i as f64 / FPS, dt: 1.0 / FPS as f32, audio: &audio, hit, idle: 0.0, track: None, lyrics_alpha: 1.0, hud_alpha: 1.0,
            toast: None, warning: None, mode: ColorMode::TrueColor, tolerance: 3,
        };
        e.draw(&f, &mut Buffer::empty(Rect::new(0, 0, size.0, size.1)));
    }

    #[test]
    fn every_scene_is_shown_before_any_comes_back() {
        let mut e = Ember::with(77);
        let mut order = vec![e.take.scene];
        for i in 0..30 * 60 {
            let n = e.count;
            play(&mut e, i, 14, 0.9, (30, 12));
            if e.count != n {
                order.push(e.take.scene);
            }
        }
        assert!(order.len() > 70, "{} pictures in a fast minute", order.len());
        for round in order.as_chunks::<{ SCENES.len() }>().0 {
            assert!(SCENES.iter().all(|s| round.contains(s)), "{round:?}");
        }
        assert!(order.windows(2).all(|w| w[0] != w[1]));
        let mut other = Ember::with(78);
        assert_ne!((0..5).map(|_| other.next_take().scene).collect::<Vec<_>>(), order[1..6], "another order every time");
    }

    #[test]
    fn pictures_are_pink_and_red_and_never_grey() {
        for dice in 0..3 {
            let mut e = Ember::with(dice);
            for i in 0..30 * 12 {
                play(&mut e, i, 18, 0.8, (80, 24));
                if i % 20 != 19 {
                    continue;
                }
                let (mut pink, mut red) = (0, 0);
                for c in e.px.iter().filter(|c| (0.35..0.95).contains(&c[0])) {
                    assert!(c[0] - c[1] > 0.04, "{c:?} has no colour");
                    if c[2] > c[1] + 0.10 { pink += 1 } else { red += 1 }
                }
                let share = red as f32 / (pink + red).max(1) as f32;
                assert!(pink + red < 200 || (0.02..0.98).contains(&share), "{:?}: {share} red", e.take.scene);
            }
        }
    }

    #[test]
    fn long_lines_are_drawn_in_small_windows() {
        for text in ["वो ओ देखे CROWD में औ चाहती जाना ALL IN (AAH)", "Hold my hand and stay with me a little while longer"] {
            for (cols, rows) in [(80, 24), (100, 30), (120, 30), (200, 50)] {
                for mirror in [false, true] {
                    let mut e = Ember::new();
                    e.gold.resize(cols, rows);
                    e.mirror = mirror;
                    e.set(&spoken(text), 0.0);
                    let b = &e.block;
                    assert!(!b.cells && !b.letters.is_empty(), "{text} at {cols}x{rows}");
                    assert!(b.w <= cols as i32 * 2 && b.h <= ((rows - HUD_ROWS - 2) * 4) as i32, "{text} leaves the window at {cols}x{rows}");
                }
            }
        }
    }

    /// Writes every scene as a picture to the folder GALLERY, for a look at them.
    #[test]
    #[ignore]
    fn gallery() {
        let dir = std::env::var("GALLERY").expect("GALLERY names a folder");
        let size = std::env::var("SIZE").unwrap_or("200x50".into());
        let (cols, rows) = size.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
        SCENES.par_iter().enumerate().for_each(|(n, s)| {
            let mut e = Ember::with(n as i32 * 7);
            e.take.scene = *s;
            e.take.hour = [Hour::Sunset, Hour::Dusk, Hour::Morning][n % 3];
            for i in 0..std::env::var("FRAMES").map_or(40, |n| n.parse().unwrap()) {
                play(&mut e, i, 1000, 0.6, (cols, rows));
            }
            let mut out = format!("P6 {} {} 255\n", e.picture.w, e.picture.h).into_bytes();
            out.extend(e.px.iter().flatten().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            std::fs::write(format!("{dir}/{n:02}-{s:?}.ppm"), out).unwrap();
        });
    }
}

//! A style as one moving film: a world of scenes, a camera that travels between
//! them, and lyrics that stand in the scenes where they cover nothing. The style
//! itself is a `Film`: its places, its people and its letters.

use super::{
    Cue, Frame, LEAD, Style, TrackView,
    actor::{self, Body},
    couple::{Eye, P, lerp},
    director::{Director, Force, Plan, Say, around, score},
    groove::{Groove, Tempo},
    lettering::{Lettering, Put},
    paint::{Paint, light},
    place::{APART, Ask, Layout, Shot, Taken, find},
    poster::{Column, Extent, measure},
    script,
    shape::Type,
    spoken,
    stamp,
    tint::TintWriter,
};
use crate::{
    lyrics::Line,
    renderer::{Rgb, TextLayer, mix, smoothstep},
    ui::{text, truncate, width},
};
use ratatui::buffer::Buffer;
use std::f32::consts::PI;

const HUD_ROWS: usize = 3;
/// The fixed choices of a style.
pub struct Look {
    pub face: fn() -> Type,
    pub tempo: Tempo,
    /// Height of large capitals as a share of the window, and the space between rows.
    pub size: f32,
    pub gap: f32,
    /// All rows in one size, instead of each filling its place.
    pub even: bool,
    /// Lines sung faster than this many words a second come in short phrases.
    pub flow: f32,
    /// Seconds a sung line takes to leave.
    pub leave: f64,
    /// Largest turn of a line in radians.
    pub tilt: f32,
    /// Whether strong moments may whip the camera around.
    pub whip: bool,
    /// Darkness behind the status line, and colours of terminal text.
    pub night: Rgb,
    pub ink: Rgb,
    pub soft: Rgb,
    pub upper: bool,
    /// Shown in standby: nothing playing, and paused.
    pub ready: &'static str,
    pub paused: &'static str,
}

/// The moment a scene is drawn in.
pub struct Moment<'a> {
    pub g: &'a Groove,
    pub t: f32,
    /// Seconds since the scene began.
    pub age: f32,
    /// Different for every showing of a scene.
    pub seed: i32,
}

/// A line of lyrics in its place.
pub struct Set<'a> {
    pub l: &'a Lettering,
    pub put: Put,
    pub pos: f64,
    /// Seconds since it appeared.
    pub age: f32,
    pub alpha: f32,
    pub seed: i32,
}

/// Parts of a scene from back to front. The further away, the slower they pass.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Layer {
    Sky,
    Far,
    /// Walls and floors: words may stand on them.
    Base,
    /// Everything words must not cover.
    Things,
    /// Rain, reflections and light over all of it.
    Glaze,
}

impl Layer {
    const ALL: [Self; 5] = [Self::Sky, Self::Far, Self::Base, Self::Things, Self::Glaze];
    fn depth(self) -> f32 {
        match self {
            Self::Sky => 0.35,
            Self::Far => 0.68,
            _ => 1.0,
        }
    }
}

/// A way into another scene: an opening in this one.
pub struct Door {
    pub to: usize,
    pub at: P,
    /// Half its width and height.
    pub size: P,
    pub round: bool,
}

/// One scene of the world.
pub struct Spot {
    #[cfg_attr(not(test), expect(dead_code, reason = "for the messages of tests"))]
    pub name: &'static str,
    /// Its place on the map: further right, further down.
    pub at: (i32, i32),
    pub shots: &'static [Shot],
    pub doors: &'static [Door],
}

/// The figure that leads through the film.
#[derive(Clone, Copy)]
pub struct Hero {
    pub at: P,
    pub size: f32,
    pub body: Body,
    /// What it holds or wears here, as the film counts such things.
    pub prop: usize,
}

pub trait Film: Send {
    fn look(&self) -> Look;
    /// A new song begins.
    fn song(&mut self, _seed: i32) {}
    fn hear(&mut self, _g: &Groove, _dt: f32) {}
    fn spots(&self) -> &'static [Spot];
    fn paint(&self, scene: usize, layer: Layer, p: &mut Paint, m: &Moment);
    fn hero(&self, _scene: usize, _m: &Moment) -> Option<Hero> {
        None
    }
    fn cast(&self, _p: &mut Paint, _h: &Hero, _m: &Moment) {}
    /// What stands between two neighbouring scenes: upright at `x = at`, or lying
    /// at `y = at`, in pixels.
    fn seam(&self, p: &mut Paint, at: f32, upright: bool, seed: i32, m: &Moment);
    /// Something close to the lens rushes past at `x`, in pixels.
    fn passer(&self, _p: &mut Paint, _x: f32, _seed: i32, _m: &Moment) {}
    /// Adjust the camera.
    fn camera(&self, _e: &mut Eye, _m: &Moment) {}
    /// A link between the words and the picture, behind the figures. `to` is
    /// where the leading figure stands, in pixels.
    fn tie(&self, _p: &mut Paint, _s: &Set, _to: P, _m: &Moment) {}
    fn write(&self, p: &mut Paint, s: &Set, m: &Moment);
    /// A line on its way out; `u` runs from 0 to 1.
    fn leave(&self, p: &mut Paint, s: &Set, u: f32, m: &Moment);
    /// The song from `a` to `b` in pixels, played up to `u`.
    fn bar(&self, p: &mut Paint, a: P, b: P, u: f32, m: &Moment);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// Another view of the same scene.
    Glance,
    /// Along the street: to the right if positive.
    Side(f32),
    /// Up or down through the city: down if positive.
    Lift(f32),
    /// The leading figure stays in view while the place changes.
    Around(f32),
    /// Into door `n` of the old scene, or out of door `n` of the new one.
    Into(usize),
    Out(usize),
}

/// One showing of a scene.
#[derive(Clone, Copy)]
struct Take {
    id: i32,
    scene: usize,
    mirror: bool,
    /// When the camera arrives.
    at: f64,
}

/// Paint takes a moment to cover a letter, so it starts this much before the word.
const AHEAD: f64 = 0.04;
/// Seconds for words that have to make way at once.
const QUICKLY: f64 = 0.10;

/// A move of the camera under way.
#[derive(Clone, Copy)]
struct Go {
    kind: Kind,
    at: f64,
    secs: f32,
    from: (Take, Shot),
    force: Force,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
    Title,
    Ready,
    Count(usize),
    Say(usize),
}

struct Part {
    l: Lettering,
    /// Its middle in pixels, as seen by the view it was made for.
    mid: P,
    turn: f32,
}

/// Words standing in a scene.
struct Text {
    key: Key,
    take: i32,
    view: Eye,
    parts: Vec<Part>,
    born: f64,
    /// Its rhythm is its own, not the singer's.
    typed: bool,
    /// When it starts to leave.
    gone: Option<f64>,
    /// It makes way at once, because other words follow right behind.
    quick: bool,
    pos: f64,
    seed: i32,
    /// A quiet line next to it: its words and the middle of its first row.
    note: Option<(String, P)>,
}

/// Something to say: its key, words and layout, whether it is typed, and when it
/// should be there.
struct Words<'a> {
    key: Key,
    line: &'a Line,
    typed: bool,
    layout: Layout,
    due: f64,
    grow: f32,
    note: Option<String>,
}

/// Two scenes and their views, how far the way is done, and its direction.
type Walker = ((Take, Shot), (Take, Shot), f32, f32);

pub struct Cinema<F> {
    pub film: F,
    look: Look,
    face: Type,
    pub groove: Groove,
    director: Director,
    out: Paint,
    inner: Paint,
    probe: Paint,
    layer: TextLayer,
    writer: TintWriter,

    song: String,
    seed: i32,
    score: Vec<Say>,
    scored: (String, usize, u64, u32),
    /// Words a second in this song.
    rate: f32,
    /// Choruses with their scene and how often they were sung.
    hooks: Vec<(u32, usize, u32)>,

    take: Take,
    shot: Shot,
    go: Option<Go>,
    count: i32,
    left: Vec<usize>,
    last_kind: Kind,
    taken: Taken,
    plan: Option<(usize, Plan)>,
    texts: Vec<Text>,
    on: Option<Key>,
    recent: Vec<P>,
    /// When the camera last came to rest.
    rest: f64,
    /// The leading figure on its way between two scenes, drawn over the words.
    walker: Option<Walker>,
    /// Where the camera is in every scene that can be seen now.
    eyes: Vec<(Take, Eye)>,
}

/// Starts and stops softly; the middle is fast.
fn ease(t: f32, force: Force) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match force {
        Force::Quiet => t * t * t * (t * (t * 6.0 - 15.0) + 10.0),
        Force::Normal => if t < 0.5 { 4.0 * t.powi(3) } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 },
        Force::Strong => if t < 0.5 { 8.0 * t.powi(4) } else { 1.0 - (2.0 - 2.0 * t).powi(4) / 2.0 },
    }
}

impl<F: Film> Cinema<F> {
    pub fn new(film: F) -> Self {
        Self::with(film, super::dice())
    }

    fn with(film: F, dice: i32) -> Self {
        let look = film.look();
        let mut s = Self {
            face: (look.face)(),
            groove: Groove::new(look.tempo),
            director: Director::new(dice, look.whip),
            look,
            film,
            out: Paint::default(),
            inner: Paint::default(),
            probe: Paint::default(),
            layer: TextLayer::default(),
            writer: TintWriter::default(),
            song: String::new(),
            seed: dice,
            score: Vec::new(),
            scored: Default::default(),
            rate: 2.0,
            hooks: Vec::new(),
            take: Take { id: 0, scene: 0, mirror: false, at: 0.0 },
            shot: Shot { at: (0.0, 0.5), zoom: 1.0 },
            go: None,
            count: 0,
            left: Vec::new(),
            last_kind: Kind::Glance,
            taken: Taken::default(),
            plan: None,
            texts: Vec::new(),
            on: None,
            recent: Vec::new(),
            rest: 0.0,
            walker: None,
            eyes: Vec::new(),
        };
        s.take = s.deal(None, Force::Normal, 0.0).0;
        s.shot = s.film.spots()[s.take.scene].shots[0];
        s
    }

    fn moment<'a>(g: &'a Groove, t: &Take, now: f64) -> Moment<'a> {
        Moment { g, t: now as f32, age: (now - t.at) as f32, seed: t.id }
    }

    // ---- where to go

    /// Pick the next scene, and how to get there. `home` is the scene of a chorus.
    fn deal(&mut self, home: Option<usize>, force: Force, at: f64) -> (Take, Kind) {
        let spots = self.film.spots();
        if self.left.len() < 2 {
            let old = std::mem::take(&mut self.left);
            self.left = (0..spots.len()).filter(|n| !old.contains(n)).chain(old.iter().copied()).collect();
        }
        let from = self.take.scene;
        let first = self.count == 0;
        let scene = home.filter(|h| *h != from).unwrap_or_else(|| {
            let mut best = (f32::MIN, self.left[0]);
            for n in self.left.clone().into_iter().filter(|n| *n != from || first) {
                let kind = self.road(from, n, 0.5);
                // Doors are the finest way to travel, the same way twice the dullest.
                let v = self.director.roll()
                    + if matches!(kind, Kind::Into(_) | Kind::Out(_)) { 0.45 } else { 0.0 }
                    - if std::mem::discriminant(&kind) == std::mem::discriminant(&self.last_kind) { 0.22 } else { 0.0 };
                if v > best.0 {
                    best = (v, n);
                }
            }
            best.1
        });
        self.left.retain(|n| *n != scene);
        let r = if force == Force::Strong { 1.0 } else { self.director.roll() };
        let kind = self.road(from, scene, r);
        self.last_kind = kind;
        self.count += 1;
        let mirror = self.director.roll() < 0.4;
        (Take { id: self.count + self.seed % 991, scene, mirror, at }, kind)
    }

    /// The way from one scene to another, given by the map. `r` below 0.4 lets the
    /// leading figure walk there.
    fn road(&self, a: usize, b: usize, r: f32) -> Kind {
        let spots = self.film.spots();
        if let Some(n) = spots[a].doors.iter().position(|d| d.to == b) {
            return Kind::Into(n);
        }
        if let Some(n) = spots[b].doors.iter().position(|d| d.to == a) {
            return Kind::Out(n);
        }
        let ((x0, y0), (x1, y1)) = (spots[a].at, spots[b].at);
        if y0 != y1 {
            return Kind::Lift((y1 - y0).signum() as f32);
        }
        let way = if x1 >= x0 { 1.0 } else { -1.0 };
        let m = Self::moment(&self.groove, &self.take, 0.0);
        if r < 0.4 && self.film.hero(a, &m).is_some() && self.film.hero(b, &m).is_some() { Kind::Around(way) } else { Kind::Side(way) }
    }

    /// Draw a scene in small at several moments and see what it takes up.
    fn survey(&mut self, take: &Take) -> Taken {
        const K: f32 = 60.0;
        const BLANK: Rgb = [0.46, 0.44, 0.48];
        self.probe.resize(116, 23);
        let p = &mut self.probe;
        let (w, h) = p.size();
        p.eye = Eye { w, h: K, zoom: 1.0, pan: (0.0, (K - h) * 0.5 / K), at: 0.5, mirror: false };
        let from = p.eye.back(0.0, 0.0);
        let mut busy = vec![false; p.px.len()];
        let mut g = self.groove.clone();
        for k in 0..8 {
            g.beat = self.groove.beat.floor() + k as f32 * 0.55;
            g.count = self.groove.count + k as u32;
            (g.kick, g.snare, g.lamp) = if k % 2 == 0 { (1.0, 0.0, 0.0) } else { (0.0, 1.0, 0.0) };
            let m = Moment { g: &g, t: k as f32 * 1.7, age: 60.0 + k as f32 * 2.3, seed: take.id };
            p.px.fill(BLANK);
            self.film.paint(take.scene, Layer::Things, p, &m);
            if let Some(h) = self.film.hero(take.scene, &m) {
                self.film.cast(p, &h, &m);
            }
            for (b, c) in busy.iter_mut().zip(&p.px) {
                *b |= (0..3).any(|i| (c[i] - BLANK[i]).abs() > 0.13);
            }
        }
        Taken::new(&busy, w as usize, from, K)
    }

    /// Views of a scene for this window, each with a bonus.
    fn views(&mut self, take: &Take, taken: &Taken, force: Force) -> Vec<(Shot, f32)> {
        let size = self.out.size();
        let shape = size.0 / size.1.max(1.0);
        // Narrow windows see everything smaller.
        let fit = (shape / 1.9).clamp(0.62, 1.12);
        let here = (take.id == self.take.id).then_some(self.shot);
        // The leading figure is whole or not there at all.
        let hero = self.film.hero(take.scene, &Self::moment(&self.groove, take, take.at + 9.0)).map(|h| (h.at.0, 0.21 * h.size));
        let mut out = Vec::new();
        for s in self.film.spots()[take.scene].shots {
            let base = Shot { at: s.at, zoom: s.zoom * fit };
            let seen = |s: &Shot| {
                let e = s.eye(size, false);
                taken.count(e.back(0.0, 0.0), e.back(size.0, size.1)) as f32
            };
            let all = seen(&base).max(1.0);
            let r = self.director.roll();
            for (dx, z) in [(0.0, 1.0), (0.26, 1.0), (-0.26, 1.0), (0.16, 0.86), (-0.16, 0.86), (0.0, 0.76), (0.34, 0.66), (-0.34, 0.66)] {
                let v = Shot { at: (base.at.0 + dx / base.zoom, base.at.1), zoom: base.zoom * z };
                let half = size.0 / (2.0 * size.1.max(1.0) * v.zoom);
                let cut = |s: &Shot, half: f32| hero.is_some_and(|(x, r)| (x - s.at.0).abs() + r > half);
                if (dx, z) != (0.0, 1.0) && seen(&v) < all * 0.74 || cut(&v, half) {
                    continue;
                }
                let mut bonus = 0.5 * r - dx.abs() * 0.3 - (1.0 - z) * 1.2;
                bonus += match force {
                    Force::Quiet => (1.1 - s.zoom) * 0.5,
                    Force::Normal => 0.0,
                    Force::Strong => (s.zoom - 1.1) * 0.5,
                };
                if let Some(h) = here {
                    let far = (h.at.0 - v.at.0).hypot(h.at.1 - v.at.1) + (h.zoom / v.zoom).ln().abs() * 0.7;
                    // Move enough to be seen, but do not jump about.
                    bonus += if far < 0.08 { -0.25 } else { 0.30 - (far - 0.5).max(0.0) * 0.8 };
                }
                out.push((v, bonus));
            }
        }
        out
    }

    // ---- moves

    fn moving(&self, t: f64) -> bool {
        self.go.is_some_and(|g| t < g.at + g.secs as f64)
    }

    /// The view between two scenes or views at this moment.
    fn here(&self, t: f64) -> Shot {
        match self.go {
            Some(g) if g.kind == Kind::Glance && self.moving(t) => g.from.1.to(&self.shot, ease((t - g.at) as f32 / g.secs, g.force)),
            _ => self.shot,
        }
    }

    /// Move the camera, change the words, or both.
    fn act(&mut self, plan: Option<Plan>, words: Option<Words>, hook: Option<u32>, f: &Frame) {
        let t = f.t;
        let mut plan = plan.filter(|p| !p.still && !self.moving(t));
        let force = plan.map_or(Force::Normal, |p| p.force);
        let travel = plan.is_some_and(|p| p.travel);
        let (mut take, mut kind) = (self.take, Kind::Glance);
        if let Some(p) = plan.filter(|p| p.travel) {
            // A chorus comes home to the scene it was first sung in.
            let home = hook.and_then(|h| self.hooks.iter().find(|k| k.0 == h)).map(|k| k.1);
            (take, kind) = self.deal(home, force, t + p.secs as f64);
            if let Some(h) = hook {
                match self.hooks.iter_mut().find(|k| k.0 == h) {
                    Some(k) if home == Some(k.1) => k.2 += 1,
                    None => self.hooks.push((h, take.scene, 0)),
                    _ => {}
                }
            }
        }
        if travel || self.taken_is_empty() {
            self.taken = self.survey(&take);
        }
        let taken = std::mem::take(&mut self.taken);
        let mut views = if plan.is_some() { self.views(&take, &taken, force) } else { vec![(self.shot, 0.0)] };
        if views.is_empty() {
            views.push((self.shot, 0.0));
        }
        let mut shot = None;
        // Older words make way.
        for x in self.texts.iter_mut().filter(|x| x.gone.is_none()) {
            let rest = match x.key {
                // Until its last word is over, or the next line has begun.
                Key::Say(i) => {
                    let s = self.score.get(i);
                    let next = self.score.get(i + 1).map_or(f64::MAX, |n| n.line.start + 0.10);
                    s.map_or(0.0, |s| (s.last + 0.30).max(s.end.min(next))) - f.track.as_ref().map_or(0.0, |t| t.lyric_position)
                }
                _ => 0.0,
            };
            x.gone = Some(t + rest.clamp(0.0, 2.5));
            // A long goodbye would only stand in the way of the next words.
            x.quick = !travel && words.as_ref().is_some_and(|w| w.due < t + rest.max(0.0) + 1.2);
        }
        if let Some(w) = words {
            let (mut text, mut n) = self.set(&w, &take, &views, &taken, f);
            // No room to read it here: the camera steps aside after all.
            if plan.is_none() && !self.moving(t) && matches!(w.key, Key::Say(_)) && text.parts.iter().any(|q| q.l.cells.is_none() && q.l.cap < self.least()) {
                let wider = self.views(&take, &taken, force);
                if !wider.is_empty() {
                    self.recent.pop();
                    views = wider;
                    (text, n) = self.set(&w, &take, &views, &taken, f);
                    let secs = ((w.due - t) as f32).clamp(super::director::QUICK, 0.8);
                    plan = Some(Plan { depart: t, secs, travel: false, force, still: false });
                }
            }
            shot = Some(views[n].0);
            self.on = Some(w.key);
            let mut born: f64 = if travel { t } else { (w.due - 0.30).max(t) };
            // Never two texts in one place: the old one goes first.
            let new = bounds(&text);
            for x in self.texts.iter_mut().filter(|x| x.take == text.take) {
                let old = bounds(x);
                if new.0.0 < old.1.0 && old.0.0 < new.1.0 && new.0.1 < old.1.1 && old.0.1 < new.1.1 {
                    // Hand over just before the first new word.
                    born = born.max(if w.due > t { w.due + LEAD - 0.04 } else { t + QUICKLY });
                    x.gone = Some(x.gone.unwrap_or(born).min(born - QUICKLY));
                    x.quick = true;
                }
            }
            self.texts.push(Text { born, ..text });
        }
        self.taken = taken;
        let shot = shot.unwrap_or_else(|| {
            let best = views.iter().map(|v| v.1 + self.director.roll()).enumerate().fold((0, f32::MIN), |b, v| if v.1 > b.1 { v } else { b }).0;
            views[best].0
        });
        if let Some(p) = plan {
            self.go = Some(Go { kind, at: t, secs: p.secs, from: (self.take, self.shot), force });
            (self.take, self.shot) = (take, shot);
        }
    }

    fn taken_is_empty(&self) -> bool {
        self.taken.count((-9.0, -9.0), (9.0, 9.0)) == 0
    }

    // ---- words

    fn floor(&self) -> f32 {
        let rows = self.out.rows;
        if rows >= 16 { ((rows - HUD_ROWS - 1) * 4) as f32 } else { (rows * 4) as f32 }
    }

    /// Letters should be at least this high, in pixels, to be read with ease.
    fn least(&self) -> f32 {
        (self.out.rows as f32 * 0.36).clamp(6.0, 17.0)
    }

    /// Letters that fit into one phrase; small windows take less.
    fn most(&self) -> usize {
        (self.out.cols * self.out.rows / 330).clamp(16, 32)
    }

    /// Choose a place for the words, and the view that goes with it.
    fn set(&mut self, w: &Words, take: &Take, views: &[(Shot, f32)], taken: &Taken, f: &Frame) -> (Text, usize) {
        let size = self.out.size();
        let floor = self.floor() - 2.0;
        let eyes: Vec<(Eye, f32)> = views.iter().map(|(s, b)| (s.eye(size, take.mirror), *b)).collect();
        let measured = measure(&self.face, w.line);
        let small = self.out.rows < 40;
        let k: f32 = match w.layout {
            Layout::Whole => 1.0,
            Layout::Around => 0.95,
            Layout::Small => 0.66,
        };
        // Marks above and below the letters need room of their own to be read.
        let joined = self.face.joins(&w.line.text);
        let (k, more) = if joined { (k.max(0.8) * 1.32, 1.25) } else { (k, 1.0) };
        let cap = (size.1 * self.look.size * if small { 1.15 } else { 1.0 } * k * w.grow).max(10.0);
        let dice = (self.director.roll() * 1e6) as i32;
        let mut text = Text { key: w.key, take: take.id, view: eyes[0].0, parts: Vec::new(), born: f.t, typed: w.typed, gone: None, quick: false, pos: 0.0, seed: dice & 0xFFFF, note: None };
        let recent: Vec<P> = self.recent.iter().rev().take(3).copied().collect();
        let mut chosen = 0;
        // Lines that are still leaving this scene keep their place for now.
        let old: Vec<(P, P)> = self.texts.iter().filter(|x| x.take == take.id).flat_map(|x| x.parts.iter().map(|q| {
            let half = (q.l.w as f32 * 0.5 + 0.2 * q.l.cap, q.l.h as f32 * 0.5 + 0.2 * q.l.cap);
            (x.view.back(q.mid.0 - half.0, q.mid.1 - half.1), x.view.back(q.mid.0 + half.0, q.mid.1 + half.1))
        })).collect();
        let crowded = if old.is_empty() { None } else { Some(taken.plus(&old)) };
        if let Some((words, space)) = &measured {
            let least = self.least() * more;
            // Rather take the place of a line that is leaving than become small.
            let tries = [(least, w.layout), (least, w.layout), (least, Layout::Whole), (least, Layout::Whole), (least * 0.8, Layout::Whole), (8.0, Layout::Whole), (6.0, Layout::Whole)];
            'fit: for (n, (min, layout)) in tries.into_iter().enumerate() {
                let (recent, dice) = (&recent[..], dice + n as i32 * 77);
                let ask = Ask { words, space: *space, layout, cap, min, gap: (size.1 * self.look.gap).max(4.0), tilt: if joined { 0.0 } else { self.look.tilt }, size, floor, recent, dice, big: if joined { 4.5 } else { 3.0 } };
                let Some(placed) = find(crowded.as_ref().filter(|_| n < 3).unwrap_or(taken), &eyes, &ask) else { continue };
                let mut parts = Vec::new();
                for r in &placed.rooms {
                    let line = if placed.rooms.len() == 1 { w.line.clone() } else { slice(w.line, r.words.clone(), words.len()) };
                    let one = placed.rooms.len() > 1;
                    let c = Column {
                        width: r.w * 1.02 + 1.0,
                        height: if one { r.h * 1.05 + 2.0 } else { (r.h * 1.3).min(r.b.1 - r.a.1 - 0.4 * r.cap) + 1.0 },
                        max: if one { r.h * 1.05 + 2.0 } else { cap * 1.5 },
                        min: (r.cap * 0.6).max(5.0),
                        gap: ask.gap,
                        even: self.look.even || one,
                    };
                    let mut l = Lettering::set(&self.face, &line, &c);
                    if l.cells.is_some() || l.parts.is_empty() {
                        continue 'fit;
                    }
                    if n + 1 < tries.len() && (l.w as f32 > r.b.0 - r.a.0 + 1.0 || l.h as f32 > r.b.1 - r.a.1 + 1.0) {
                        continue 'fit;
                    }
                    if w.typed {
                        l.pace(0.15, 0.05);
                    }
                    // Keep it inside its room, whatever its rows became.
                    let half = (l.w as f32 * 0.5 + 0.2 * l.cap, l.h as f32 * 0.5 + 0.2 * l.cap);
                    let keep = |v: f32, a: f32, b: f32, h: f32| if b - a > 2.0 * h { v.clamp(a + h, b - h) } else { (a + b) * 0.5 };
                    let mut mid = (keep(r.mid.0, r.a.0, r.b.0, half.0), keep(r.mid.1, r.a.1, r.b.1, half.1));
                    // Marks below the last row may reach out of the block.
                    let deep = l.parts.iter().map(|q| q.ends().1.1).fold(0.0, f32::max) - l.h as f32 * 0.5;
                    mid.1 = mid.1.min(floor - deep);
                    parts.push(Part { mid, l, turn: r.turn });
                }
                // Blocks may turn out smaller than their room and end up elsewhere.
                let mid = middle(&parts, size, floor);
                let near = recent.iter().take(2).any(|r| (r.0 - mid.0).hypot(r.1 - mid.1) < APART);
                if near && n + 1 < tries.len() {
                    // Keep it in case nothing better turns up.
                    if text.parts.is_empty() {
                        (text.parts, chosen) = (parts, placed.shot);
                    }
                    continue;
                }
                (text.parts, chosen) = (parts, placed.shot);
                break;
            }
        }
        if text.parts.is_empty() {
            // Terminal text, for scripts without a font. A cell is two by four
            // pixels, so it counts as letters four pixels high.
            let cells: Vec<Extent> = w.line.text.split_whitespace().map(|s| Extent { wide: width(s) as f32 + 0.5, up: 0.0, down: 0.0 }).collect();
            let ask = Ask { words: &cells, space: 1.5, layout: Layout::Whole, cap: 4.0, min: 4.0, gap: 4.0, tilt: 0.0, size, floor, recent: &recent, dice, big: 3.0 };
            let (mid, room, shot) = find(taken, &eyes, &ask).map_or(((size.0 * 0.5, floor - 8.0), (size.0 * 0.9, 20.0), 0), |p| (p.rooms[0].mid, (p.rooms[0].w + 4.0, p.rooms[0].h + 6.0), p.shot));
            let c = Column { width: room.0, height: room.1, max: 0.0, min: 1e9, gap: 4.0, even: true };
            let mut l = Lettering::set(&self.face, w.line, &c);
            if w.typed {
                l.pace(0.15, 0.05);
            }
            chosen = shot;
            text.parts = vec![Part { mid, l, turn: 0.0 }];
        }
        text.view = eyes[chosen].0;
        self.recent.push(middle(&text.parts, size, floor));
        if self.recent.len() > 8 {
            self.recent.remove(0);
        }
        if let (Some(s), Some(p)) = (&w.note, text.parts.last()) {
            text.note = self.beside(p, s, &text.view, taken).map(|at| (s.clone(), at));
        }
        (text, chosen)
    }

    /// Room for a quiet line below or above some words.
    fn beside(&self, p: &Part, s: &str, view: &Eye, taken: &Taken) -> Option<P> {
        if self.out.rows < 14 {
            return None;
        }
        let half = (width(s) as f32 + 2.0).min(self.out.w as f32 * 0.4);
        let lean = p.l.w as f32 * 0.5 * p.turn.sin().abs();
        let gap = p.l.h as f32 * 0.5 + p.l.cap * 0.3 + lean + 6.0;
        [p.mid.1 + gap, p.mid.1 - gap].into_iter().map(|y| (p.mid.0.clamp(half + 4.0, (self.out.w as f32 - half - 4.0).max(half + 4.0)), y)).find(|(x, y)| {
            *y > 4.0 && *y + 6.0 < self.floor() && taken.count(view.back(x - half, y - 4.0), view.back(x + half, y + 5.0)) == 0
        })
    }

    // ---- one frame

    fn step(&mut self, f: &Frame) {
        let song = f.track.as_ref().map_or("", |t| t.title);
        if song != self.song {
            self.song = song.to_owned();
            self.seed = song.bytes().fold(7, |h: i32, b| h.wrapping_mul(31).wrapping_add(b as i32)) & 0xFFFF;
            self.film.song(self.seed);
            self.director.song(self.groove.beat, f.t);
            self.hooks.clear();
            self.scored = Default::default();
        }
        self.groove.hear(f, false);
        self.film.hear(&self.groove, f.dt);
        self.director.hear(&self.groove, f.dt);
        if !self.moving(f.t) && self.go.take().is_some() {
            self.rest = f.t;
        }
        let lyrics = f.track.as_ref().and_then(|t| t.lyrics).filter(|l| !l.lines.is_empty());
        let id = lyrics.map_or((String::new(), 0, 0, 0), |l| (self.song.clone(), l.lines.len() * 2 + l.word_synced as usize, l.lines[0].start.to_bits() ^ l.lines[l.lines.len() - 1].start.to_bits(), l.edition));
        if id != self.scored {
            let new = lyrics.map_or(Vec::new(), |l| score(l, self.look.flow, self.most()));
            let old = std::mem::replace(&mut self.score, new);
            self.rate = if self.score.is_empty() { 2.0 } else { self.score.iter().map(|s| s.rate).sum::<f32>() / self.score.len() as f32 };
            self.scored = id;
            self.plan = None;
            // Better times for the same words: what is on screen goes on.
            let twin = |k: Key| match k {
                Key::Say(i) => {
                    let was = &old.get(i)?.line;
                    let near = |s: &Say| s.line.text == was.text && (s.line.start - was.start).abs() < 0.6;
                    (0..self.score.len()).filter(|n| near(&self.score[*n])).min_by_key(|n| n.abs_diff(i)).map(Key::Say)
                }
                _ => None,
            };
            self.on = self.on.and_then(twin);
            for x in &mut self.texts {
                x.key = twin(x.key).unwrap_or(x.key);
            }
        }
        match &f.track {
            Some(tr) if f.idle < 0.5 => self.follow(tr, f),
            other => {
                let words = if other.is_some() { self.look.paused } else { self.look.ready };
                let note = other.as_ref().map_or("Play something in any app".into(), byline);
                if self.on != Some(Key::Ready) {
                    self.say(Key::Ready, words, Some(note), None, f);
                }
            }
        }
        let leave = self.look.leave;
        self.texts.retain(|x| x.gone.is_none_or(|g| f.t < g + if x.quick { QUICKLY } else { leave }));
    }

    /// Words that nobody sings.
    fn say(&mut self, key: Key, s: &str, note: Option<String>, plan: Option<Plan>, f: &Frame) {
        let w = Words { key, line: &spoken(s), typed: true, layout: Layout::Whole, due: f.t, grow: if matches!(key, Key::Count(_)) { 1.7 } else { 1.2 }, note };
        self.act(plan, Some(w), None, f);
    }

    fn follow(&mut self, tr: &TrackView, f: &Frame) {
        let cue = script(tr).cue;
        let pos = tr.lyric_position;
        let (now, next) = around(&self.score, pos);
        let room = next.map_or(f64::MAX, |n| self.score[n].line.start - pos);
        // Get ready for the next words.
        if let Some(n) = next {
            let s = &self.score[n];
            let prev = now.map(|i| &self.score[i]);
            // The title makes room late, but in time for the first word.
            let card = matches!(cue, Cue::Card);
            let open = prev.map_or(f64::MIN, |p| p.last + 0.12).max(s.line.start - if card { 1.8 } else { 4.2 });
            if self.plan.is_none_or(|p| p.0 != n) && pos >= open.min(s.line.start - 0.5) && (!card || tr.age > 1.2) {
                let force = self.director.force(&self.groove, Some((s, self.rate)));
                let p = self.director.follow(prev, s, pos, force, &self.groove);
                self.plan = Some((n, p));
            }
            if let Some((_, p)) = self.plan.filter(|p| p.0 == n)
                && pos >= p.depart && self.on != Some(Key::Say(n)) && !self.moving(f.t) {
                    let secs = ((s.line.start - 0.03 - pos) as f32).clamp(super::director::QUICK, 4.2);
                    return self.sing(n, Some(Plan { secs, ..p }), pos, f);
                }
        }
        let ahead = matches!((self.on, next), (Some(Key::Say(a)), Some(b)) if a == b);
        match cue {
            Cue::Line(_) if ahead => {}
            Cue::Line(_) => {
                if let Some(i) = now && self.on != Some(Key::Say(i)) {
                    // The plan came too late, or the song was wound on.
                    let force = self.director.force(&self.groove, Some((&self.score[i], self.rate)));
                    let first = !matches!(self.on, Some(Key::Say(_)));
                    self.sing(i, Some(Plan { depart: pos, secs: 0.55, travel: first, force, still: false }), pos, f);
                }
            }
            _ if ahead => {}
            cue => {
                let force = self.director.force(&self.groove, None);
                // The title of a song with lyrics stays until they begin.
                let title = matches!(cue, Cue::Card) && !self.score.is_empty();
                let plan = if self.moving(f.t) || title { None } else { self.director.roam(f.t, room, force, &self.groove) };
                if let Some(p) = &plan {
                    self.director.moved(p, f.t, false, &self.groove);
                }
                // Without lyrics the title comes back now and then.
                let brief = self.score.is_empty() && tr.age > 7.0 && tr.age % 24.0 > 6.0;
                let new = |k: Key| self.on != Some(k) || plan.is_some_and(|p| p.travel);
                match cue {
                    Cue::Card if !brief => {
                        if new(Key::Title) {
                            let who = if tr.artist.is_empty() { tr.source } else { tr.artist };
                            self.say(Key::Title, tr.title, Some(who.to_owned()), plan, f);
                        }
                    }
                    Cue::Count(n) => {
                        if new(Key::Count(n)) {
                            let note = next.map(|n| self.score[n].line.text.clone());
                            self.say(Key::Count(n), &n.to_string(), note, plan, f);
                        }
                    }
                    _ => {
                        if self.on.take().is_some() || plan.is_some() {
                            self.act(plan, None, None, f);
                        }
                    }
                }
            }
        }
    }

    fn sing(&mut self, n: usize, plan: Option<Plan>, pos: f64, f: &Frame) {
        let r = self.director.roll();
        let s = &self.score[n];
        let force = plan.map_or(Force::Normal, |p| p.force);
        let layout = match force {
            Force::Quiet if s.hook.is_none() => if r < 0.75 { Layout::Small } else { Layout::Whole },
            Force::Strong => if r < 0.72 { Layout::Around } else { Layout::Whole },
            _ if s.hook.is_some() => if r < 0.60 { Layout::Around } else { Layout::Whole },
            _ => if r < 0.24 { Layout::Around } else { Layout::Whole },
        };
        let hook = s.hook;
        let again = hook.and_then(|h| self.hooks.iter().find(|k| k.0 == h)).map_or(0, |k| k.2);
        let grow = (1.0 + 0.10 * again as f32).min(1.3) * if hook.is_some() { 1.05 } else { 1.0 };
        let line = s.line.clone();
        let w = Words { key: Key::Say(n), line: &line, typed: false, layout, due: f.t + (line.start - LEAD - pos).max(0.0), grow, note: None };
        let home = hook.filter(|_| s.part);
        if let Some(p) = &plan.filter(|p| !p.still && !self.moving(f.t)) {
            self.director.moved(p, f.t, true, &self.groove);
        }
        self.act(plan, Some(w), home, f);
    }

    // ---- the camera

    /// The eye for one layer: a view, moved by `off` pixels. The hand that holds
    /// the camera is never quite still.
    fn eye(&self, take: &Take, shot: &Shot, off: P, depth: f32, now: f64) -> Eye {
        let (w, h) = self.out.size();
        let t = now as f32;
        let zoom = shot.zoom * (1.0 + 0.012 * (t * 0.21).sin());
        // Close to something, the same hand would shake the picture more.
        let calm = 1.0 / shot.zoom.max(1.0);
        let sway = (0.016 * calm * (t * 0.31).sin(), 0.007 * calm * (t * 0.43 + 1.0).sin());
        let zoom = 1.0 + (zoom - 1.0) * (0.3 + 0.7 * depth);
        let way = if take.mirror { -1.0 } else { 1.0 };
        let k = h * zoom;
        let pan = ((shot.at.0 + sway.0) * depth - way * off.0 * depth / k, (shot.at.1 - 0.5 + sway.1) * depth - off.1 * depth / k);
        let mut e = Eye { w, h, zoom, pan, at: 0.5, mirror: take.mirror };
        self.film.camera(&mut e, &Self::moment(&self.groove, take, now));
        e.pan = (pan.0 + (e.pan.0 - pan.0) * calm, pan.1 + (e.pan.1 - pan.1) * calm);
        e
    }

    /// Draw a scene from back to front into `p`.
    fn scene(&self, p: &mut Paint, take: &Take, shot: &Shot, off: P, hero: bool, f: &Frame) {
        let m = Self::moment(&self.groove, take, f.t);
        for layer in Layer::ALL {
            p.eye = self.eye(take, shot, off, layer.depth(), f.t);
            if layer == Layer::Glaze && hero && let Some(h) = self.film.hero(take.scene, &m) {
                self.film.cast(p, &h, &m);
            }
            self.film.paint(take.scene, layer, p, &m);
            if layer == Layer::Base {
                let e = p.eye;
                let to = self.film.hero(take.scene, &m).map_or(e.px((0.0, 0.7)), |h| e.px((h.at.0, h.at.1 - h.size * 0.45)));
                for x in self.texts.iter().filter(|x| x.take == take.id) {
                    self.sets(x, &e, f, |s| self.film.tie(p, s, to, &m));
                }
            }
        }
    }

    fn paint(&mut self, f: &Frame) {
        let mut out = std::mem::take(&mut self.out);
        let mut inner = std::mem::take(&mut self.inner);
        // `eye` needs the size of the window.
        (self.out.w, self.out.h, self.out.cols, self.out.rows) = (out.w, out.h, out.cols, out.rows);
        let (w, h) = out.size();
        let (new, view) = (self.take, self.here(f.t));
        self.eyes.clear();
        match self.go.filter(|g| g.kind != Kind::Glance) {
            None => {
                self.eyes.push((new, self.eye(&new, &view, (0.0, 0.0), 1.0, f.t)));
                self.scene(&mut out, &new, &view, (0.0, 0.0), true, f);
            }
            Some(g) => {
                let u = (f.t - g.at) as f32 / g.secs;
                let e = ease(u, g.force);
                let (old, was) = g.from;
                let shutter = 0.010 / g.secs;
                let speed = ease(u + shutter * 0.5, g.force) - ease(u - shutter * 0.5, g.force);
                match g.kind {
                    Kind::Into(n) | Kind::Out(n) => {
                        // The scene with the door, the one behind it, and how close the door is.
                        let into = matches!(g.kind, Kind::Into(_));
                        let ((a, sa), (b, sb), q) = if into { ((old, was), (new, view), e) } else { ((new, view), (old, was), 1.0 - e) };
                        let door = &self.film.spots()[a.scene].doors[n];
                        let still = self.eye(&a, &sa, (0.0, 0.0), 1.0, f.t);
                        let (s0, half) = (still.px(door.at), (still.len(door.size.0), still.len(door.size.1)));
                        let far = if door.round { w.hypot(h) * 0.56 / half.0 } else { (w * 0.56 / half.0).max(h * 0.56 / half.1) };
                        let k = far.max(1.0).powf(q);
                        let at = lerp(s0, (w * 0.5, h * 0.5), q);
                        let zoom = still.zoom * k;
                        let way = if a.mirror { -1.0 } else { 1.0 };
                        let near = Shot { at: (door.at.0 - way * (at.0 - w * 0.5) / (zoom * h), door.at.1 - (at.1 - h * 0.5) / (zoom * h)), zoom };
                        let inside = Shot { zoom: sb.zoom * (0.55 + 0.45 * q), ..sb };
                        self.eyes.push((a, self.eye(&a, &near, (0.0, 0.0), 1.0, f.t)));
                        self.eyes.push((b, self.eye(&b, &inside, (0.0, 0.0), 1.0, f.t)));
                        self.scene(&mut out, &a, &near, (0.0, 0.0), true, f);
                        self.scene(&mut inner, &b, &inside, (0.0, 0.0), true, f);
                        let door_eye = self.eyes[0].1;
                        let (c, half) = (door_eye.px(door.at), (door_eye.len(door.size.0), door_eye.len(door.size.1)));
                        let show = smoothstep(0.0, 0.10, q);
                        let seen = &inner;
                        let round = door.round;
                        out.map_rect((c.0 - half.0, c.1 - half.1), (c.0 + half.0, c.1 + half.1), |x, y, old| {
                            let d = if round { half.0 - (x - c.0).hypot(y - c.1) } else { (half.0 - (x - c.0).abs()).min(half.1 - (y - c.1).abs()) };
                            let k = (d * 0.6).clamp(0.0, 1.0) * show;
                            if k > 0.0 { mix(old, seen.at(x, y), k) } else { old }
                        });
                    }
                    kind => {
                        let (way, upright) = match kind {
                            Kind::Lift(d) => (d, false),
                            Kind::Side(d) | Kind::Around(d) => (d, true),
                            _ => (1.0, true),
                        };
                        let walk = matches!(kind, Kind::Around(_));
                        let far = if upright { (w * 1.35).max(h * 1.6) } else { h * 1.45 };
                        let side = |v: f32| if upright { (v, 0.0) } else { (0.0, v) };
                        let (oa, ob) = (side(-way * far * e), side(way * far * (1.0 - e)));
                        // Both ends share height and closeness, so the ground runs on.
                        let mid = was.to(&view, e);
                        let back = 1.0 - 0.10 * (PI * e).sin();
                        let (va, vb) = if upright {
                            (Shot { at: (was.at.0, mid.at.1), zoom: mid.zoom * back }, Shot { at: (view.at.0, mid.at.1), zoom: mid.zoom * back })
                        } else {
                            (Shot { zoom: mid.zoom * back, ..was }, Shot { zoom: mid.zoom * back, ..view })
                        };
                        let long = if upright { w } else { h };
                        let seam = long * 0.5 + way * far * (0.5 - e);
                        let (first, second) = if way > 0.0 { ([0.0, seam], [seam, long]) } else { ([seam, long], [0.0, seam]) };
                        let cut = |v: [f32; 2]| if upright { [v[0], 0.0, v[1], h] } else { [0.0, v[0], w, v[1]] };
                        self.eyes.push((old, self.eye(&old, &va, oa, 1.0, f.t)));
                        self.eyes.push((new, self.eye(&new, &vb, ob, 1.0, f.t)));
                        for (take, shot, off, view) in [(old, va, oa, first), (new, vb, ob, second)] {
                            if view[1] > 0.0 && view[0] < long {
                                out.clip(Some(cut(view)));
                                self.scene(&mut out, &take, &shot, off, !walk, f);
                            }
                        }
                        out.clip(None);
                        let m = Self::moment(&self.groove, &new, f.t);
                        self.film.seam(&mut out, seam, upright, new.id, &m);
                        let v = speed * far * way;
                        if upright && !walk {
                            self.film.passer(&mut out, w * (0.5 + way * (1.25 - 2.5 * e)), new.id, &m);
                            out.smear(v, 0.0);
                        } else if upright {
                            out.smear(v * 0.8, 0.0);
                            self.walker = Some(((old, va), (new, vb), e, way));
                        } else {
                            out.smear(0.0, v);
                        }
                    }
                }
            }
        }
        (self.out, self.inner) = (out, inner);
    }

    /// The leading figure walks from one scene into the next, always in view.
    fn walk(&self, p: &mut Paint, a: (Take, Shot), b: (Take, Shot), e: f32, way: f32, f: &Frame) {
        let ends = [a, b].map(|(take, shot)| {
            let eye = self.eye(&take, &shot, (0.0, 0.0), 1.0, f.t);
            let h = self.film.hero(take.scene, &Self::moment(&self.groove, &take, f.t))?;
            Some((eye.px(h.at), eye.len(h.size), if take.mirror { actor::flip(&h.body) } else { h.body }))
        });
        let [Some(x), Some(y)] = ends else { return };
        let (w, h) = p.size();
        p.eye = Eye { w, h, zoom: 1.0, pan: (0.0, 0.0), at: 0.5, mirror: false };
        let size = (x.1 + (y.1 - x.1) * e) / h;
        let at = lerp(x.0, y.0, e);
        let step = actor::blend(&actor::blend(&x.2, &y.2, e), &actor::walk(self.groove.beat * 1.0 + e * 2.0, way), smoothstep(0.02, 0.2, e) * (1.0 - smoothstep(0.8, 0.98, e)));
        let hero = Hero { at: p.eye.back(at.0, at.1), size, body: step, prop: 0 };
        self.film.cast(p, &hero, &Self::moment(&self.groove, &b.0, f.t));
    }

    // ---- words on the picture

    /// Give every part of some words to `each`, where the camera sees it now.
    fn sets(&self, x: &Text, eye: &Eye, f: &Frame, mut each: impl FnMut(&Set)) {
        let pos = if x.gone.is_some_and(|g| f.t >= g) { x.pos } else { self.clock(x, f) };
        let firm = self.firm(x, f.t);
        let k = eye.zoom / x.view.zoom;
        let k = k + (1.0 - k) * firm;
        for (i, q) in x.parts.iter().enumerate().filter(|(_, q)| q.l.cells.is_none()) {
            let c = x.view.back(q.mid.0, q.mid.1);
            let hub = (q.l.w as f32 * 0.5, q.l.h as f32 * 0.5);
            // Edges on the edges of quarter blocks are the sharpest.
            let snap = |v: f32, h: f32| ((v - h) * 0.5).round() * 2.0 + h;
            let to = lerp(eye.px(c), (snap(q.mid.0, hub.0), snap(q.mid.1, hub.1)), firm);
            let put = Put::standing(hub, to, q.turn, k);
            each(&Set { l: &q.l, put, pos, age: (f.t - x.born) as f32, alpha: 1.0, seed: x.seed + (i as i32 % 2) * 5 });
        }
    }

    /// How firmly words stand on the pixels, 0 to 1. While the camera rests they
    /// do not follow the hand that holds it, which would blur their edges.
    fn firm(&self, x: &Text, t: f64) -> f32 {
        let made = |take: &Take, shot: &Shot| {
            let v = shot.eye(self.out.size(), take.mirror);
            x.take == take.id && (v.zoom - x.view.zoom).abs() < 1e-3 && (v.pan.0 - x.view.pan.0).hypot(v.pan.1 - x.view.pan.1) < 1e-3
        };
        match self.go {
            None if made(&self.take, &self.shot) => smoothstep(0.0, 0.35, (t - self.rest) as f32),
            Some(g) if x.born < g.at && made(&g.from.0, &g.from.1) => 1.0 - smoothstep(0.0, 0.18, (t - g.at) as f32 / g.secs),
            _ => 0.0,
        }
    }

    fn clock(&self, x: &Text, f: &Frame) -> f64 {
        if x.typed { f.t - x.born } else { f.track.as_ref().map_or(x.pos, |t| t.lyric_position + AHEAD) }
    }

    /// How visible the words of a scene are while the camera travels.
    fn seen(&self, take: i32, t: f64) -> f32 {
        let Some(g) = self.go else { return 1.0 };
        let u = (t - g.at) as f32 / g.secs;
        match g.kind {
            Kind::Into(_) | Kind::Out(_) if take == self.take.id => smoothstep(0.62, 0.92, u),
            Kind::Into(_) | Kind::Out(_) => 1.0 - smoothstep(0.30, 0.62, u),
            _ => 1.0,
        }
    }

    fn print(&mut self, f: &Frame, alpha: f32) {
        let mut out = std::mem::take(&mut self.out);
        let mut texts = std::mem::take(&mut self.texts);
        // The camera left these behind.
        texts.retain(|x| self.eyes.iter().any(|e| e.0.id == x.take));
        for x in &mut texts {
            let Some((take, eye)) = self.eyes.iter().find(|e| e.0.id == x.take).copied() else { continue };
            let m = Self::moment(&self.groove, &take, f.t);
            let gone = x.gone.filter(|g| f.t >= *g);
            if gone.is_none() {
                x.pos = self.clock(x, f);
            }
            let a = alpha * self.seen(x.take, f.t) * smoothstep(0.0, 0.10, (f.t - x.born) as f32);
            if a <= 0.01 {
                continue;
            }
            self.sets(x, &eye, f, |s| {
                let s = Set { alpha: a, ..*s };
                match gone {
                    Some(g) if x.quick => self.film.write(&mut out, &Set { alpha: a * (1.0 - ((f.t - g) / QUICKLY) as f32).max(0.0), ..s }, &m),
                    Some(g) => self.film.leave(&mut out, &s, ((f.t - g) / self.look.leave) as f32, &m),
                    None => self.film.write(&mut out, &s, &m),
                }
            });
            let calm = a * if gone.is_some() || self.moving(f.t) && self.go.is_some_and(|g| g.kind != Kind::Glance) { 0.0 } else { 1.0 };
            for q in &x.parts {
                let Some(b) = &q.l.cells else { continue };
                let c = eye.px(x.view.back(q.mid.0, q.mid.1));
                let (x0, y0) = ((c.0 - q.l.w as f32 * 0.5) as i32, (c.1 - q.l.h as f32 * 0.5) as i32);
                for l in &b.letters {
                    let on = smoothstep(-0.02, 0.10, (x.pos - l.start) as f32);
                    self.layer.put((x0 + l.x).div_euclid(2), (y0 + l.y).div_euclid(4), l.sym.clone(), l.w / 2, mix(self.look.soft, self.look.ink, on), (0.5 + 0.5 * on) * calm, true);
                }
            }
            if let Some((s, at)) = &x.note {
                let c = eye.px(x.view.back(at.0, at.1));
                self.note(&mut out, s, c, calm * smoothstep(0.25, 0.8, (f.t - x.born) as f32));
            }
        }
        if let Some((a, b, e, way)) = self.walker.take() {
            self.walk(&mut out, a, b, e, way, f);
        }
        (self.out, self.texts) = (out, texts);
    }

    /// A quiet line: the artist, or the words to come.
    fn note(&mut self, out: &mut Paint, s: &str, at: P, alpha: f32) {
        let cols = out.cols;
        if alpha <= 0.02 {
            return;
        }
        let (ink, night) = (self.look.ink, self.look.night);
        if self.face.joins(s) {
            // Terminals space joined scripts badly, so they are drawn.
            let c = Column { width: cols as f32 * 0.8, height: 20.0, max: 12.0, min: 6.0, gap: 40.0, even: true };
            let l = Lettering::set(&self.face, &spoken(s), &c);
            let put = Put::at((at.0 - l.w as f32 * 0.5, at.1 - l.h as f32 * 0.5));
            l.draw(out, put, 0.0, |d, old| mix(mix(old, night, 0.8 * d.ink(2.0) * alpha), ink, d.ink(0.0) * alpha));
            return;
        }
        let s = truncate(&self.cased(s), (cols as f32 * 0.8) as usize);
        let x = (at.0 as i32 / 2 - width(&s) as i32 / 2).clamp(1, (cols as i32 - width(&s) as i32 - 1).max(1));
        let y = (at.1 as i32).div_euclid(4);
        out.dusk((x as f32 * 2.0, y as f32 * 4.0), ((x + width(&s) as i32) as f32 * 2.0, y as f32 * 4.0 + 4.0), night, 0.8 * alpha, 5.0);
        text(&mut self.layer, x, y, &s, ink, alpha, true);
    }

    fn cased(&self, s: &str) -> String {
        if self.look.upper { s.to_uppercase() } else { s.to_owned() }
    }

    // ---- the frame around it

    fn status(&mut self, f: &Frame, alpha: f32) {
        let (cols, rows) = (self.out.cols, self.out.rows);
        if rows < 10 || cols < 30 || alpha <= 0.02 {
            return;
        }
        let (fw, fh) = self.out.size();
        let deep = (HUD_ROWS as f32 + 2.0) * 4.0;
        let night = self.look.night;
        self.out.map_rect((0.0, fh - deep), (fw, fh), |_, y, c| mix(c, night, 0.90 * smoothstep(0.0, 0.62, (y - (fh - deep)) / deep) * alpha));
        let y = rows as i32 - 1;
        let (ink, soft) = (self.look.ink, self.look.soft);
        if let Some(tr) = &f.track {
            if let Some(d) = tr.duration.filter(|d| *d > 1.0) {
                let u = (tr.position / d).clamp(0.0, 1.0) as f32;
                let m = Self::moment(&self.groove, &self.take, f.t);
                if alpha > 0.5 {
                    self.film.bar(&mut self.out, (6.0, fh - 7.0), (fw - 6.0, fh - 7.0), u, &m);
                }
                let end = stamp(d);
                text(&mut self.layer, cols as i32 - 3 - width(&end) as i32, y, &end, soft, 0.85 * alpha, false);
            }
            text(&mut self.layer, 3, y, &stamp(tr.position), ink, alpha, true);
            let name = truncate(&self.cased(&byline(tr)), cols.saturating_sub(24));
            text(&mut self.layer, (cols as i32 - width(&name) as i32) / 2, y, &name, soft, 0.95 * alpha, false);
        }
        if let Some(w) = f.warning {
            let s = truncate(w, cols.saturating_sub(8));
            text(&mut self.layer, (cols as i32 - width(&s) as i32) / 2, y - 2, &s, ink, alpha, true);
        }
    }
}

/// The ground of all letters, so that they read on any picture: a soft shadow, a
/// solid dark edge, and the words to come in `wait`. Every part has its own
/// `Put`. Returns the width of the edge.
pub fn ground(p: &mut Paint, s: &Set, puts: &[Put], night: Rgb, wait: Rgb) -> f32 {
    let cap = s.l.cap * s.put.k;
    let age = smoothstep(-0.02, 0.06, s.age) * s.alpha;
    let (edge, far, deep) = if s.l.joined { ((cap * 0.12).max(2.2), cap * 0.24, 0.80) } else { ((cap * 0.10).max(1.6), cap * 0.20, 0.55) };
    for (q, put) in s.l.parts.iter().zip(puts) {
        q.draw(p, *put, s.pos, |d, old| {
            let near = (1.0 - (d.sd - edge) / far).clamp(0.0, 1.0);
            mix(old, night, deep * near * near * age)
        });
    }
    for (q, put) in s.l.parts.iter().zip(puts) {
        q.draw(p, *put, s.pos, |d, old| mix(old, night, d.ink(edge) * age));
    }
    for (q, put) in s.l.parts.iter().zip(puts) {
        q.draw(p, *put, s.pos, |d, old| mix(old, wait, d.ink(0.0) * age));
    }
    edge
}

/// Fade a letter's light into its surroundings: strength at `sd` pixels from its
/// edge for a glow that reaches `far`.
pub fn halo(old: Rgb, c: Rgb, sd: f32, far: f32, strength: f32) -> Rgb {
    let k = (1.0 - sd.max(0.0) / far.max(1.0)).max(0.0);
    if k > 0.0 { light(old, c, strength * k * k) } else { old }
}

/// A colour for letters. Fine Hindi and Punjabi letters need it lighter.
pub fn clearer(s: &Set, c: Rgb) -> Rgb {
    if s.l.joined { mix(c, [1.0, 0.99, 0.96], 0.45) } else { c }
}

/// The room some words take in their scene, with their outlines.
fn bounds(x: &Text) -> (P, P) {
    x.parts.iter().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |s, q| {
        let half = (q.l.w as f32 * 0.5 + 0.15 * q.l.cap, q.l.h as f32 * 0.5 + 0.15 * q.l.cap);
        let (a, b) = (x.view.back(q.mid.0 - half.0, q.mid.1 - half.1), x.view.back(q.mid.0 + half.0, q.mid.1 + half.1));
        ((s.0.0.min(a.0).min(b.0), s.0.1.min(a.1)), (s.1.0.max(a.0).max(b.0), s.1.1.max(b.1)))
    })
}

/// Middle of some words, as shares of the window.
fn middle(parts: &[Part], size: P, floor: f32) -> P {
    let n = parts.len().max(1) as f32;
    parts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.mid.0 / size.0 / n, s.1 + p.mid.1 / floor.max(1.0) / n))
}

fn byline(t: &TrackView) -> String {
    if t.artist.is_empty() { t.title.to_owned() } else { format!("{} \u{b7} {}", t.title, t.artist) }
}

/// Some words of a line, `r` out of `n` as the type setter counts them.
fn slice(l: &Line, r: std::ops::Range<usize>, n: usize) -> Line {
    // Usually its own words; otherwise it is cut at the spaces.
    if l.words.len() == n {
        let words = l.words[r].to_vec();
        let text = words.iter().map(|w| w.text.as_str()).collect::<String>().trim().to_owned();
        return Line { start: words[0].start, end: words[words.len() - 1].end, text, words };
    }
    let all: Vec<&str> = l.text.split_whitespace().collect();
    let text = all[r.start.min(all.len())..r.end.min(all.len())].join(" ");
    let at = |i: usize| l.start + (l.end - l.start) * i as f64 / n.max(1) as f64;
    let mut one = vec![Line { start: at(r.start), end: at(r.end), text, words: Vec::new() }];
    crate::lyrics::fill_words(&mut one);
    one.remove(0)
}

impl<F: Film> Style for Cinema<F> {
    fn draw(&mut self, f: &Frame, buf: &mut Buffer) {
        let (cols, rows) = (buf.area.width as usize, buf.area.height as usize);
        if (cols, rows) != (self.out.cols, self.out.rows) {
            self.out.resize(cols, rows);
            self.inner.resize(cols, rows);
            // Everything has to find a new place.
            (self.texts, self.on, self.plan, self.go) = (Vec::new(), None, None, None);
            self.scored = Default::default();
            let fit = ((cols * 2) as f32 / (rows * 4).max(1) as f32 / 1.9).clamp(0.62, 1.12);
            let s = self.film.spots()[self.take.scene].shots[0];
            self.shot = Shot { zoom: s.zoom * fit, ..s };
        }
        self.layer.reset(cols, rows);
        if cols == 0 || rows == 0 {
            return;
        }
        self.step(f);
        self.paint(f);
        if f.idle > 0.0 {
            let (night, k) = (self.look.night, 0.35 * f.idle);
            self.out.map(|_, _, c| mix(c, night, k));
        }
        let alpha = if f.idle >= 0.5 { f.idle } else { (1.0 - f.idle * 2.0) * f.lyrics_alpha };
        self.print(f, alpha);
        self.status(f, (1.0 - f.idle) * f.hud_alpha);
        if let Some((msg, a)) = f.toast {
            let s = truncate(&self.cased(msg), cols.saturating_sub(8));
            let x = cols as i32 / 2 - width(&s) as i32 / 2;
            self.out.dusk((x as f32 * 2.0 - 4.0, 3.0), ((x + width(&s) as i32) as f32 * 2.0 + 4.0, 9.0), self.look.night, 0.9 * a, 6.0);
            text(&mut self.layer, x, 1, &s, self.look.ink, a, true);
        }
        self.writer.write(&self.out.px, (cols, rows), &self.layer, f.mode, f.tolerance, buf);
    }
}

/// The tests every film has to pass, and its tools. They need the name of the
/// film and a way to make it.
#[cfg(test)]
macro_rules! rules {
    ($name:literal, $make:expr) => {
        const LINES: [&str; 7] = [
            "वो ओ देखे CROWD में औ चाहती जाना ALL IN (AAH)", "Louder than the falling rain on every roof in town", "Hold on", "ਤੇਰੇ ਨਾਲ ਨੱਚਣਾ ਏ ਸਾਰੀ ਰਾਤ",
            "चोदे पाले लेकिन पाले नहीं कोई lost cause (दिल है जवाँ, woo, brr)", "वो उसका loss-loss", "कहती, चलता सिक्का, वो बस हो रही है toss-toss",
        ];

        #[test]
        fn keeps_the_rules() {
            crate::styles::film::tests::check($make, &LINES[..4]);
        }

        #[test]
        fn moves_follow_the_song() {
            crate::styles::film::tests::timing($make);
        }

        #[test]
        fn words_stay_clear() {
            crate::styles::film::tests::clear($make, &[LINES[4], LINES[5], LINES[6], LINES[1]]);
        }

        #[test]
        fn pictures_stay_whole() {
            crate::styles::film::tests::whole($make);
        }

        #[test]
        fn the_first_line_is_on_time() {
            crate::styles::film::tests::first($make);
        }

        #[test]
        #[ignore]
        fn sync() {
            crate::styles::film::tests::sync($make);
        }

        #[test]
        #[ignore]
        fn speed() {
            crate::styles::film::tests::speed($make);
        }

        #[test]
        #[ignore]
        fn gallery() {
            crate::styles::film::tests::gallery($name, $make);
        }
    };
}
#[cfg(test)]
pub(super) use rules;

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{lyrics::{Lyrics, fill_words}, renderer::ColorMode, styles::groove::tests::drum};
    use ratatui::layout::Rect;
    use rayon::prelude::*;

    fn song(lines: &[(f64, f64, &str)]) -> Lyrics {
        let mut lines: Vec<Line> = lines.iter().map(|(a, b, s)| Line { start: *a, end: *b, text: (*s).into(), words: vec![] }).collect();
        fill_words(&mut lines);
        Lyrics { lines, word_synced: true, ..Default::default() }
    }

    fn save<F>(s: &Cinema<F>, path: String) {
        let mut out = format!("P6 {} {} 255\n", s.out.w, s.out.h).into_bytes();
        out.extend(s.out.px.iter().flatten().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
        std::fs::write(path, out).unwrap();
    }

    fn view(lyrics: Option<&Lyrics>, t: f64) -> TrackView<'_> {
        TrackView { title: "Sound and Light", artist: "Demo", source: "Demo", lyrics, lyrics_note: "", position: t, lyric_position: t, duration: Some(96.0), offset: 0.0, age: t as f32 + 9.0 }
    }

    /// What every film has to do: draw long lines at every size without covering
    /// what is in the picture, and never put two lines in one place.
    pub fn check<F: Film>(make: fn() -> F, texts: &[&str]) {
        let n = make().spots().len();
        (0..n).into_par_iter().for_each(|scene| {
            for (cols, rows) in [(80u16, 24u16), (120, 30), (200, 50)] {
                let mut s = Cinema::with(make(), 5 + scene as i32);
                s.out.resize(cols as usize, rows as usize);
                let (mut covered, mut all, mut last) = (0, 0, None::<P>);
                for k in 0..12 {
                    let text = texts[k % texts.len()];
                    let take = Take { id: k as i32 * 3 + 1, scene, mirror: k % 2 == 1, at: 0.0 };
                    let taken = s.survey(&take);
                    (s.take, s.taken) = (take, taken.clone());
                    let views = s.views(&take, &taken, [Force::Quiet, Force::Normal, Force::Strong][k % 3]);
                    let layout = [Layout::Whole, Layout::Around, Layout::Small][k / 2 % 3];
                    let says = score(&song(&[(0.0, 6.0, text)]), 0.0, s.most());
                    let w = Words { key: Key::Say(0), line: &says[k / texts.len() % says.len()].line, typed: false, layout, due: 0.0, grow: 1.0, note: None };
                    let name = make().spots()[scene].name;
                    drum(90.0, 0.8, 1, |f| {
                        if f.t > 0.0 {
                            return;
                        }
                        let (x, _) = s.set(&w, &take, &views, &taken, f);
                        for q in &x.parts {
                            assert!(q.l.cells.is_none(), "{text} is not drawn in {name} at {cols}x{rows}");
                            assert!(q.l.cap >= 5.0, "{text} is too small in {name} at {cols}x{rows}: {}", q.l.cap);
                            let put = Put::standing((q.l.w as f32 * 0.5, q.l.h as f32 * 0.5), q.mid, q.turn, 1.0);
                            for g in &q.l.parts {
                                let (a, b) = g.ends();
                                let c = [a, (b.0, a.1), b, (a.0, b.1)].map(|c| put.out(c));
                                let low = c.iter().fold((f32::MAX, f32::MAX), |s, p| (s.0.min(p.0), s.1.min(p.1)));
                                let high = c.iter().fold((f32::MIN, f32::MIN), |s, p| (s.0.max(p.0), s.1.max(p.1)));
                                assert!(low.0 >= -1.0 && low.1 >= -1.0 && high.0 <= s.out.w as f32 + 1.0 && high.1 <= s.floor() + 1.0, "{text} leaves the window in {name} at {cols}x{rows}: {low:?} {high:?}");
                                covered += (taken.count(x.view.back(low.0, low.1), x.view.back(high.0, high.1)) > 0) as i32;
                                all += 1;
                            }
                        }
                        let now = *s.recent.last().unwrap();
                        assert!(last.is_none_or(|l| (l.0 - now.0).hypot(l.1 - now.1) > APART * 0.5), "two lines in one place in {name}: {last:?} {now:?}");
                        last = Some(now);
                    });
                }
                assert!(covered * 100 <= all, "{covered} of {all} letters cover something in {} at {cols}x{rows}", make().spots()[scene].name);
            }
        });
    }

    /// One move of the camera: when it left, how long it took, and where to.
    #[derive(Debug, Clone)]
    struct Shift {
        at: f64,
        secs: f32,
        kind: Kind,
        force: Force,
        to: usize,
        sung: bool,
    }

    /// A made-up song in a tiny window; every move the camera makes.
    fn shifts<F: Film>(make: fn() -> F, lyrics: &Lyrics, bpm: f64, secs: usize, dice: i32) -> Vec<Shift> {
        let mut s = Cinema::with(make(), dice);
        let mut buf = Buffer::empty(Rect::new(0, 0, 60, 16));
        let (mut out, mut seen, mut eye) = (Vec::<Shift>::new(), None::<f64>, None::<(i32, P, f32)>);
        drum(bpm, 0.8, secs, |f| {
            let mut a = f.audio.clone();
            // Verses are quieter than what comes after half a minute.
            let k = if f.t < secs as f64 * 0.35 { 0.45 } else if f.t < secs as f64 * 0.7 { 1.0 } else { 0.75 };
            a.level.iter_mut().for_each(|v| *v *= k);
            let f = Frame { audio: &a, track: Some(view(Some(lyrics), f.t)), ..*f };
            // Painting takes most of the time, and only the camera matters here.
            if s.out.cols == 0 || f.t < 9.0 {
                s.draw(&f, &mut buf);
            } else {
                s.step(&f);
                s.eyes = vec![(s.take, s.eye(&s.take, &s.here(f.t), (0.0, 0.0), 1.0, f.t))];
            }
            if let Some(g) = s.go && seen != Some(g.at) {
                seen = Some(g.at);
                out.push(Shift { at: g.at, secs: g.secs, kind: g.kind, force: g.force, to: s.take.scene, sung: matches!(s.on, Some(Key::Say(_))) });
            }
            // The camera never jumps within a scene.
            let (take, e) = *s.eyes.last().unwrap();
            let at = e.px((0.0, 0.5));
            if let Some((id, p, zoom)) = eye && id == take.id && !(8.98..9.02).contains(&f.t) {
                let (w, h) = s.out.size();
                assert!((at.0 - p.0).abs() < w * 0.30 && (at.1 - p.1).abs() < h * 0.30 && (e.zoom / zoom).ln().abs() < 0.35, "a jump at {:.2}: {p:?} {at:?} {zoom} {}", f.t, e.zoom);
            }
            eye = Some((take.id, at, e.zoom));
        });
        out
    }

    /// Moves have to land on the first word of a line or on a beat, and leave the
    /// singer alone; a song needs both quick and slow ones.
    pub fn timing<F: Film>(make: fn() -> F) {
        let verse = ["Streetlights hum a tired tune", "Shadows learn to dance alone", "Every corner has a story", "Every window has a light"];
        let hook = ["Turn it up and let it ride", "We are made of sound tonight"];
        let write = |every: f64, long: f64| {
            let mut l = Vec::new();
            let mut t = 4.0;
            for part in [&verse[..], &hook, &verse, &hook, &verse, &hook] {
                for s in part {
                    l.push((t, t + long, *s));
                    t += every;
                }
                t += every * 0.8;
            }
            song(&l)
        };
        [("slow", 66.0, 5.0, 3.4), ("normal", 90.0, 60.0 / 90.0 * 5.0, 2.5), ("fast", 104.0, 60.0 / 104.0 * 3.0, 1.55)].into_par_iter().for_each(|(name, bpm, every, long)| {
            let l = write(every, long);
            let secs = l.lines.last().unwrap().end as usize + 12;
            let all = shifts(make, &l, bpm, secs, 9);
            // Fast lines come in phrases, each with a first and a last word.
            let says = score(&l, make().look().flow, 16);
            if std::env::var("SHOW").is_ok() {
                println!("-- {name}, {bpm} bpm");
                for m in &all {
                    let land = m.at + m.secs as f64;
                    let line = l.lines.iter().min_by(|a, b| (a.start - land).abs().total_cmp(&(b.start - land).abs())).unwrap();
                    println!("{:6.2} +{:.2} {:?} -> {} {:?}{}", m.at, m.secs, m.kind, make().spots()[m.to].name, m.force, if m.sung { format!("  lands {:+.2} before \"{}\"", line.start - land, line.text) } else { "  no words".into() });
                }
            }
            let beat = 60.0 / bpm;
            for m in all.iter().filter(|m| m.at > 1.0) {
                let land = m.at + m.secs as f64;
                if m.sung {
                    let near = says.iter().map(|x| (x.line.start - land).abs()).fold(9.0, f64::min);
                    assert!(near < 0.25, "{name}: {m:?} lands {near} away from a first word");
                    assert!(!says.iter().any(|x| m.at > x.line.start + 0.1 && m.at < x.last - 0.02), "{name}: {m:?} leaves while a line is sung");
                } else {
                    let off = (land / beat - (land / beat).round()).abs() * beat;
                    assert!(off < 0.30, "{name}: {m:?} lands {off} away from a beat");
                }
            }
            assert!(all.windows(2).all(|w| w[1].at - w[0].at >= 0.36), "{name}: more than three changes a second");
            let (mut quick, mut slow) = (f32::MAX, 0.0f32);
            all.iter().for_each(|m| (quick, slow) = (quick.min(m.secs), slow.max(m.secs)));
            assert!(slow > quick * 1.8, "{name}: all moves alike, {quick} to {slow}");
            let scenes: std::collections::HashSet<usize> = all.iter().map(|m| m.to).collect();
            // Calm films stay longer, and every line of this song comes back to its own scene.
            let few = if make().look().tempo.calm { 5 } else { 6 };
            assert!(scenes.len() >= few, "{name}: only {scenes:?}");
        });
    }

    /// Fast lines, one right after the other: no text covers another one or
    /// anything that is in the picture, and all are large enough to read.
    pub fn clear<F: Film>(make: fn() -> F, texts: &[&str]) {
        [(100u16, 28u16), (120, 30), (160, 42), (200, 50)].into_par_iter().for_each(|(cols, rows)| {
            for (dice, every) in [(3, 1.9), (8, 2.7)] {
                let lines: Vec<_> = (0..14).map(|i| (5.0 + i as f64 * every, 4.9 + (i + 1) as f64 * every, texts[i % texts.len()])).collect();
                let l = song(&lines);
                let mut s = Cinema::with(make(), dice);
                s.out.resize(cols as usize, rows as usize);
                let (mut seen, mut covered, mut all, mut small) = (0, 0, 0, 0);
                drum(96.0, 0.8, (5.0 + 14.0 * every) as usize, |f| {
                    s.step(&Frame { track: Some(view(Some(&l), f.t)), ..*f });
                    let shown: Vec<&Text> = s.texts.iter().filter(|x| f.t >= x.born && x.gone.is_none_or(|g| f.t < g + if x.quick { QUICKLY } else { 0.0 })).collect();
                    for (i, x) in shown.iter().enumerate() {
                        for y in &shown[i + 1..] {
                            let ((a, b), (c, d)) = (bounds(x), bounds(y));
                            let apart = x.take != y.take || a.0 >= d.0 || c.0 >= b.0 || a.1 >= d.1 || c.1 >= b.1;
                            assert!(apart, "{cols}x{rows} at {:.2}: {:?} is written over {:?}", f.t, y.key, x.key);
                        }
                    }
                    let Some(x) = s.texts.last().filter(|x| x.seed != seen && x.take == s.take.id && matches!(x.key, Key::Say(_))) else { return };
                    seen = x.seed;
                    for q in &x.parts {
                        all += 1;
                        small += (q.l.cap < rows as f32 * 0.22) as i32;
                        if q.l.cap < rows as f32 * 0.22 && std::env::var("SHOW").is_ok() {
                            println!("{cols}x{rows} {:.1} px in {}: {:?}", q.l.cap, make().spots()[s.take.scene].name, s.on.map(|k| match k { Key::Say(i) => s.score[i].line.text.clone(), _ => String::new() }));
                        }
                        let half = (q.l.w as f32 * 0.5, q.l.h as f32 * 0.5);
                        covered += (s.taken.count(x.view.back(q.mid.0 - half.0, q.mid.1 - half.1), x.view.back(q.mid.0 + half.0, q.mid.1 + half.1)) > 0) as i32;
                    }
                });
                assert!(all > 20 && covered == 0, "{cols}x{rows}: {covered} of {all} texts cover something");
                assert!(small * 12 <= all, "{cols}x{rows}: {small} of {all} texts are small");
            }
        });
    }

    /// No pixel is lost on the way from one scene to another: a single number
    /// that is none would turn half of the picture black in the motion blur.
    pub fn whole<F: Film>(make: fn() -> F) {
        let n = make().spots().len();
        let l = song(&[(0.3, 1.1, "Hold on"), (2.4, 3.6, "Every window starts to glow")]);
        (0..n * 2).into_par_iter().for_each(|i| {
            let (a, b) = (i % n, (i % n + 1 + i / n * 4) % n);
            let mut s = Cinema::with(make(), 31 + i as i32 * 5);
            (s.left, s.take.scene) = (vec![a, a], (a + n / 2) % n);
            let mut buf = Buffer::empty(Rect::new(0, 0, 80, 24));
            drum(120.0, 0.8, 4, |f| {
                s.draw(&Frame { track: Some(view(Some(&l), f.t)), ..*f }, &mut buf);
                if f.t > 1.0 && s.plan.is_none_or(|p| p.0 != 1 || p.1.secs != 0.9) {
                    s.plan = Some((1, Plan { depart: 1.5, secs: 0.9, travel: true, still: false, force: [Force::Normal, Force::Strong][i / n] }));
                    s.left = vec![b, b];
                }
                let bad = s.out.px.iter().position(|c| !c.iter().all(|v| v.is_finite()));
                assert!(bad.is_none(), "a hole at {:?} from {} to {} at {:.2}", bad.map(|k| (k % 160, k / 160)), make().spots()[a].name, make().spots()[b].name, f.t);
            });
        });
    }

    /// A song that has only just started: its title makes room in time.
    pub fn first<F: Film>(make: fn() -> F) {
        for start in [2.4, 3.0, 3.7, 4.6, 6.0, 9.5] {
            let l = song(&[(start, start + 2.0, "Streetlights hum a tired tune"), (start + 2.6, start + 4.6, "Shadows learn to dance alone")]);
            let mut s = Cinema::with(make(), 5);
            s.out.resize(60, 16);
            let (mut title, mut seen) = (0, 0);
            drum(92.0, 0.8, 12, |f| {
                let f = Frame { track: Some(TrackView { age: f.t as f32, ..view(Some(&l), f.t) }), ..*f };
                s.step(&f);
                title += (s.on == Some(Key::Title)) as u32;
                if f.t > start && f.t < start + 0.1 {
                    seen += 1;
                    assert!(s.on == Some(Key::Say(0)) && !s.moving(f.t), "at {:.2} the first line of {start} is not there: {:?}, {:?}", f.t, s.on, s.go.map(|g| (g.at, g.secs)));
                }
            });
            assert!(seen > 0 && title > 60, "{start}: the title was there for {title} frames");
        }
    }

    /// How well the words of real songs meet the voice. SONGS names a folder with
    /// lyrics as the cache keeps them.
    pub fn sync<F: Film>(make: fn() -> F) {
        let Ok(dir) = std::env::var("SONGS") else { return };
        let bpm: f64 = std::env::var("BPM").map_or(96.0, |b| b.parse().unwrap());
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).collect();
        files.sort();
        let rows: Vec<String> = files.par_iter().map(|p| {
            let mut l: Lyrics = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
            l.refresh();
            let mut s = Cinema::with(make(), 5);
            s.out.resize(160, 45);
            // For each phrase: when it is there with the camera at rest, and when it goes.
            let (mut there, mut away) = (std::collections::BTreeMap::<usize, f64>::new(), std::collections::BTreeMap::<usize, f64>::new());
            let secs = (l.lines.last().unwrap().end + 3.0).min(150.0) as usize;
            drum(bpm, 0.8, secs, |f| {
                s.step(&Frame { track: Some(TrackView { age: f.t as f32, ..view(Some(&l), f.t) }), ..*f });
                if let Some(Key::Say(i)) = s.on && !s.moving(f.t) {
                    there.entry(i).or_insert(f.t);
                }
                for x in &s.texts {
                    if let (Key::Say(i), Some(g)) = (x.key, x.gone) {
                        away.entry(i).or_insert(g);
                    }
                }
            });
            let says: Vec<_> = s.score.iter().enumerate().filter(|(_, x)| x.line.start > 4.5 && x.line.start < secs as f64 - 4.0).collect();
            let n = says.len().max(1) as f64;
            let late: Vec<f64> = says.iter().map(|(i, x)| there.get(i).map_or(9.0, |t| t - x.line.start)).collect();
            let early: Vec<f64> = says.iter().filter_map(|(i, x)| away.get(i).map(|g| s.score.get(i + 1).map_or(x.end, |n| x.end.min(n.line.start)) - g)).collect();
            let share = |v: &[f64], k: f64| 100.0 * v.iter().filter(|x| **x > k).count() as f64 / n;
            if std::env::var("SHOW").is_ok() {
                says.iter().zip(&late).filter(|(_, d)| **d > 0.10).for_each(|((_, x), d)| println!("{:7.2} late {d:+.2} head {} rate {:.1} {}", x.line.start, x.head, x.rate, x.line.text));
            }
            format!("{:<28} words {:<5} {:3} phrases: late by >0.1 s {:3.0} %, >0.3 s {:3.0} %, never {}; gone before the last word ends {:3.0} %, by >0.3 s {:3.0} %", l.title.chars().take(26).collect::<String>(), l.word_synced, says.len(), share(&late, 0.1), share(&late, 0.3), late.iter().filter(|d| **d > 8.9).count(), share(&early, 0.02), share(&early, 0.3))
        }).collect();
        rows.iter().for_each(|r| println!("{r}"));
    }

    /// Milliseconds for a frame, at rest and on the way, for a window of 200x50.
    pub fn speed<F: Film>(make: fn() -> F) {
        let l = crate::demo::lyrics();
        let mut s = Cinema::with(make(), 5);
        let mut buf = Buffer::empty(Rect::new(0, 0, 200, 50));
        let mut p = Paint::default();
        p.resize(200, 50);
        s.out.resize(200, 50);
        s.groove.lamp = 0.5;
        for (n, spot) in s.film.spots().iter().enumerate() {
            let take = Take { id: 3, scene: n, mirror: false, at: -9.0 };
            let ms: Vec<String> = Layer::ALL.iter().map(|l| {
                p.eye = s.eye(&take, &spot.shots[0], (0.0, 0.0), l.depth(), 1.0);
                let m = Cinema::<F>::moment(&s.groove, &take, 1.0);
                let from = std::time::Instant::now();
                (0..40).for_each(|_| s.film.paint(n, *l, &mut p, &m));
                format!("{l:?} {:.2}", from.elapsed().as_secs_f32() * 25.0)
            }).collect();
            println!("{:>9}: {}", spot.name, ms.join("  "));
        }
        s.out = Paint::default();
        let (mut still, mut gone) = (Vec::new(), Vec::new());
        drum(124.0, 0.8, 40, |f| {
            let f = Frame { track: Some(view(Some(&l), f.t)), ..*f };
            let from = std::time::Instant::now();
            s.draw(&f, &mut buf);
            let ms = from.elapsed().as_secs_f32() * 1000.0;
            if s.go.is_some_and(|g| g.kind != Kind::Glance) { gone.push(ms) } else { still.push(ms) }
        });
        for (name, mut v) in [("at rest", still), ("travelling", gone)] {
            v.sort_by(f32::total_cmp);
            println!("{name}: {} frames, half below {:.2} ms, 95 % below {:.2}, longest {:.2}", v.len(), v[v.len() / 2], v[v.len() * 95 / 100], v[v.len() - 1]);
        }
    }

    /// Pictures for the folder GALLERY. MOVES="a-b,c-d" shows journeys between
    /// scenes as strips; SONG=1 shows the demo song at the moments AT; otherwise
    /// every scene with TEXT in three layouts.
    pub fn gallery<F: Film>(name: &str, make: fn() -> F) {
        let dir = std::env::var("GALLERY").expect("GALLERY names a folder");
        let var = |n: &str, or: &str| std::env::var(n).unwrap_or(or.into());
        let size = var("SIZE", "200x50");
        let (cols, rows): (u16, u16) = size.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
        let bpm: f64 = var("BPM", "90").parse().unwrap();
        let text = var("TEXT", "We are made of sound and light");
        let list = |s: String| -> Vec<f64> { s.split(',').filter_map(|v| v.parse().ok()).collect() };
        let run = |s: &mut Cinema<F>, lyrics: Option<&Lyrics>, secs: usize, from: f64, each: &mut dyn FnMut(&mut Cinema<F>, f64)| {
            let mut audio = crate::demo::DemoAudio::default();
            let mut buf = Buffer::empty(Rect::new(0, 0, cols, rows));
            drum(bpm, 0.8, secs, |f| {
                let mut a = audio.advance(f.t);
                (a.impulse, a.features) = (f.audio.impulse, f.audio.features);
                let f = Frame { audio: &a, track: Some(view(lyrics, f.t + from)), ..*f };
                s.draw(&f, &mut buf);
                each(s, f.t);
            });
        };
        if let Ok(m) = std::env::var("MOVES") {
            let secs: f32 = var("SECS", "1.2").parse().unwrap();
            let moves: Vec<(usize, usize)> = m.split(',').filter_map(|v| v.split_once('-').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).collect();
            moves.into_par_iter().enumerate().for_each(|(i, (a, b))| {
                let mut s = Cinema::with(make(), 21 + i as i32);
                let l = song(&[(0.3, 1.9, &text), (3.2, 5.0, "Every window starts to glow")]);
                let walk = std::env::var("WALK").is_ok();
                let mut frames = 0;
                // The first line goes to one scene, the second to the other.
                (s.left, s.take.scene) = (vec![a, a], (a + 6) % 12);
                run(&mut s, Some(&l), 5, 0.0, &mut |s, t| {
                    let at = 3.2 - secs as f64;
                    if t > 1.0 && s.plan.is_none_or(|p| p.0 != 1 || p.1.secs != secs) {
                        s.plan = Some((1, Plan { depart: at, secs, travel: true, still: false, force: if secs < 0.8 { Force::Strong } else { Force::Normal } }));
                        s.left = vec![b, b];
                    }
                    if let Some(g) = &mut s.go && g.kind == Kind::Side(1.0) && walk { g.kind = Kind::Around(1.0); }
                    let u = (t - at + 0.15) / (secs as f64 + 0.3) * 11.0;
                    if u >= frames as f64 && frames < 12 {
                        save(s, format!("{dir}/{name}-{i}-{frames:02}.ppm"));
                        frames += 1;
                    }
                });
            });
        } else if std::env::var("SONG").is_ok() {
            let at = list(var("AT", "8,12,16,20,24,28,32,36"));
            at.par_iter().enumerate().for_each(|(i, at)| {
                let l = crate::demo::lyrics();
                let mut s = Cinema::with(make(), var("DICE", "5").parse().unwrap());
                run(&mut s, Some(&l), *at as usize + 1, 0.0, &mut |s, t| if (t - at).abs() < 0.5 / 60.0 { save(s, format!("{dir}/{name}-{i:02}.ppm")) });
            });
        } else {
            let only = list(var("ONLY", ""));
            let scenes: Vec<usize> = (0..make().spots().len()).filter(|n| only.is_empty() || only.contains(&(*n as f64))).collect();
            let dices = list(var("DICE", "0,1,2"));
            scenes.into_par_iter().for_each(|n| {
                for (k, d) in dices.iter().enumerate() {
                    let mut s = Cinema::with(make(), 40 + *d as i32 * 7 + n as i32);
                    let l = song(&[(0.2, 2.4, &text)]);
                    let at = list(var("AT", "3.3"))[0];
                    run(&mut s, Some(&l), at as usize + 1, 0.0, &mut |s, t| {
                        if t < 0.01 {
                            let mirror = *d as i32 % 2 == 1;
                            s.take = Take { id: 3 + *d as i32, scene: n, mirror, at: -1.0 };
                            let take = s.take;
                            let taken = s.survey(&take);
                            let force = [Force::Normal, Force::Strong, Force::Quiet][k % 3];
                            let views = s.views(&take, &taken, force);
                            let layout = [Layout::Whole, Layout::Around, Layout::Small][k % 3];
                            let w = Words { key: Key::Say(0), line: &l.lines[0], typed: false, layout, due: 0.0, grow: 1.0, note: None };
                            let audio = crate::beat_detector::AudioFrame::default();
                            let f = Frame { t, dt: 0.016, audio: &audio, hit: [0.0; 4], idle: 0.0, track: None, lyrics_alpha: 1.0, hud_alpha: 1.0, toast: None, warning: None, mode: ColorMode::TrueColor, tolerance: 3 };
                            let (x, i) = s.set(&w, &take, &views, &taken, &f);
                            (s.texts, s.shot, s.on, s.go, s.taken) = (vec![x], views[i].0, Some(Key::Say(0)), None, taken);
                        }
                        if (t - at).abs() < 0.5 / 60.0 { save(s, format!("{dir}/{name}-{n:02}-{k}.ppm")) }
                    });
                }
            });
        }
    }
}

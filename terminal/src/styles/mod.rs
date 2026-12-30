//! Style presets on keys 1 to 9. A style draws the whole screen, including the
//! lyrics and status line, so each one can have its own typography.

use crate::{
    beat_detector::AudioFrame,
    lyrics::{Line, Lyrics, Word},
    renderer::ColorMode,
    scenes::SceneKind,
};
use ratatui::buffer::Buffer;
use std::hash::{BuildHasher, Hasher, RandomState};

mod actor;
mod aria;
mod briar;
mod carnival;
mod couple;
mod cypher;
mod director;
mod drift;
mod duo;
mod ember;
mod entry;
mod film;
mod garden;
mod groove;
mod lettering;
mod memories;
mod neon;
mod pace;
mod paint;
mod place;
mod plate;
mod poster;
mod props;
mod pulse;
mod relic;
mod riot;
mod scenery;
pub(crate) mod shape;
mod tint;
mod type_setter;

pub const SLOTS: usize = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleKind {
    /// Slow, calm and sad songs.
    Relic,
    /// Electronic, rock and anything loud.
    Riot,
    /// Love songs.
    Ember,
    /// Hip-hop.
    Cypher,
    /// Pop, synthwave, disco.
    Neon,
    /// Lo-fi, jazz, R&B.
    Drift,
    /// Latin, reggae, Afrobeats, Punjabi, Bollywood dance.
    Carnival,
    /// Classical, sufi, devotional.
    Aria,
    /// House, techno, phonk.
    Pulse,
}

impl StyleKind {
    pub const ALL: [Self; 9] = [Self::Relic, Self::Riot, Self::Ember, Self::Cypher, Self::Neon, Self::Drift, Self::Carnival, Self::Aria, Self::Pulse];

    /// The key that selects this style.
    pub fn slot(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap() + 1
    }

    /// `None` for slots that have no style yet.
    pub fn from_slot(slot: usize) -> Option<Self> {
        Self::ALL.get(slot.checked_sub(1)?).copied()
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Relic => "Relic",
            Self::Riot => "Riot",
            Self::Ember => "Ember",
            Self::Cypher => "Cypher",
            Self::Neon => "Neon",
            Self::Drift => "Drift",
            Self::Carnival => "Carnival",
            Self::Aria => "Aria",
            Self::Pulse => "Pulse",
        }
    }

    /// The style that suits a song. `genre` is its label, if a source knew one.
    /// Love songs are known by their title or genre, unless they are loud.
    /// `None` means the tempo has to decide and is not known yet.
    pub fn for_song(title: &str, genre: &str, scene: SceneKind, bpm: Option<f32>) -> Option<Self> {
        const PUNJABI: &[&str] = &["punjabi", "bhangra"];
        const INDIAN: &[&str] = &["bollywood", "indian", "tollywood", "kollywood", "desi", "filmi"];
        const COURT: &[&str] = &[
            "classical", "orchestral", "orchestra", "opera", "baroque", "chamber", "symphony", "piano", "soundtrack", "score", "carnatic",
            "hindustani", "sufi", "ghazal", "ghazals", "qawwali", "bhajan", "kirtan", "devotional",
        ];
        const QUIET: &[&str] = &["sad", "indie", "folk", "acoustic", "songwriter", "ballad", "slowcore", "dream pop", "bedroom", "country", "bluegrass"];
        const MELLOW: &[&str] = &[
            "lo fi", "lofi", "jazz", "bossa nova", "chill", "chillout", "chillhop", "r b", "rnb", "soul", "blues", "ambient", "sleep",
            "downtempo", "trip hop", "lounge", "easy listening", "new age",
        ];
        const GLITTER: &[&str] = &["disco", "funk", "synthwave", "retrowave", "outrun"];
        const STREET: &[&str] = &[
            "latin", "latino", "reggaeton", "urbano", "salsa", "samba", "cumbia", "bachata", "merengue", "reggae", "dancehall", "ska", "soca",
            "calypso", "afrobeats", "afrobeat", "afropop", "amapiano", "world", "worldwide",
        ];
        const LOVE: &[&str] = &[
            "love", "lover", "loving", "darling", "sweetheart", "valentine", "honey", "crush", "kiss", "romance", "romantic", "perfect", "heart",
            "pyaar", "pyar", "ishq", "ishk", "mohabbat", "dil", "sanam", "janam", "saathiya", "raabta", "humsafar", "mehboob",
            "प्यार", "इश्क़", "इश्क", "मोहब्बत", "दिल", "सनम", "साथिया", "ਪਿਆਰ", "ਇਸ਼ਕ", "ਦਿਲ",
        ];
        const SAD: &[&str] = &["sad", "broken", "breakup", "lost", "hate", "without", "goodbye", "bewafa", "judaai", "alvida", "tanha"];
        let genre = genre.to_lowercase();
        let title = title.to_lowercase();
        let is = |list: &[&str]| crate::genre::names(&genre, list);
        let words = |list: &[&str]| title.split(|c: char| !c.is_alphanumeric() && !shape::is_hindi(c) && !shape::is_gurmukhi(c)).any(|w| list.contains(&w));
        let tender = genre.contains("romantic") || genre.contains("romance") || genre.contains("love") || words(LOVE);
        let hard = genre.contains("metal") || genre.contains("punk") || genre.contains("hard rock") || genre.contains("hardcore");
        let punjabi = is(PUNJABI);
        // "Indian Classical" is classical.
        let filmi = is(INDIAN) && !is(COURT);
        if tender && !hard && scene != SceneKind::Edm && !genre.contains("sad") && !words(SAD) {
            // Many of these are for dancing.
            return if punjabi || filmi { bpm.map(|b| if b < 110.0 { Self::Ember } else { Self::Carnival }) } else { Some(Self::Ember) };
        }
        if punjabi {
            return Some(Self::Carnival);
        }
        if filmi {
            return bpm.map(|b| if b < 100.0 { Self::Relic } else { Self::Carnival });
        }
        let pop = |b| if b < 92.0 { Self::Relic } else { Self::Neon };
        for (list, style) in [(COURT, Self::Aria), (QUIET, Self::Relic), (MELLOW, Self::Drift), (STREET, Self::Carnival), (GLITTER, Self::Neon)] {
            if hard && !matches!(style, Self::Aria) {
                return Some(Self::Riot);
            }
            if is(list) {
                return Some(style);
            }
        }
        match scene {
            SceneKind::Edm => Some(Self::Pulse),
            SceneKind::HipHop => Some(Self::Cypher),
            // Pop and rock come both ways.
            SceneKind::Rock => bpm.map(|b| if b < 96.0 { Self::Relic } else { Self::Riot }),
            SceneKind::Synthwave => bpm.map(pop),
            SceneKind::Lofi | SceneKind::Classical => Some(Self::Relic),
        }
    }

    pub fn build(self) -> Box<dyn Style> {
        match self {
            Self::Relic => Box::new(relic::Relic::new()),
            Self::Riot => Box::new(riot::Riot::new()),
            Self::Ember => Box::new(ember::Ember::new()),
            Self::Cypher => Box::new(film::Cinema::new(cypher::Cypher::new())),
            Self::Neon => Box::new(film::Cinema::new(neon::Neon::new())),
            Self::Drift => Box::new(film::Cinema::new(drift::Drift::new())),
            Self::Carnival => Box::new(film::Cinema::new(carnival::Carnival::new())),
            Self::Aria => Box::new(film::Cinema::new(aria::Aria::new())),
            Self::Pulse => Box::new(film::Cinema::new(pulse::Pulse::new())),
        }
    }
}

pub struct TrackView<'a> {
    pub title: &'a str,
    pub artist: &'a str,
    pub source: &'a str,
    pub lyrics: Option<&'a Lyrics>,
    /// Short note such as "word-synced".
    pub lyrics_note: &'a str,
    /// Position in the song, and the same with lyric offset and stretch applied.
    pub position: f64,
    pub lyric_position: f64,
    pub duration: Option<f64>,
    pub offset: f64,
    /// Seconds since the track appeared.
    pub age: f32,
}

/// Everything a style needs to draw one frame.
pub struct Frame<'a> {
    pub t: f64,
    pub dt: f32,
    pub audio: &'a AudioFrame,
    /// Impulse strength on the frame an onset arrives, otherwise 0.
    pub hit: [f32; 4],
    /// 0 while music plays, 1 in standby.
    pub idle: f32,
    pub track: Option<TrackView<'a>>,
    /// Opacity of the lyrics, of the status line, and of a short message.
    pub lyrics_alpha: f32,
    pub hud_alpha: f32,
    pub toast: Option<(&'a str, f32)>,
    pub warning: Option<&'a str>,
    pub mode: ColorMode,
    pub tolerance: u8,
}

pub trait Style: Send {
    fn draw(&mut self, f: &Frame, buf: &mut Buffer);
}

/// Lines settle slightly early, so they are readable when sung.
const LEAD: f64 = 0.18;
/// A break at least this long clears the old line and counts down.
const BREAK_SECS: f64 = 6.0;

/// What the type should say.
enum Cue<'a> {
    /// The title of the song.
    Card,
    Line(&'a Line),
    /// Seconds until the singing returns.
    Count(usize),
    Nothing,
}

struct Script<'a> {
    cue: Cue<'a>,
    /// The line to announce, if it is close enough.
    next: Option<&'a Line>,
}

fn script<'a>(tr: &TrackView<'a>) -> Script<'a> {
    let pos = tr.lyric_position;
    let Some(l) = tr.lyrics.filter(|l| !l.lines.is_empty()) else { return Script { cue: Cue::Card, next: None } };
    let active = l.index_at(pos + LEAD);
    let line = active.map(|i| &l.lines[i]);
    let next = l.lines[active.map_or(0, |i| i + 1)..].iter().find(|l| !l.text.is_empty());

    let singing = line.is_some_and(|l| !l.text.is_empty() && pos < l.end + 1.0);
    if tr.age < if singing { 2.0 } else { 4.5 } {
        return Script { cue: Cue::Card, next: None };
    }
    let done = line.is_none_or(|l| l.text.is_empty() || pos > l.end + 0.6);
    let last = line.map_or(0.0, |l| if l.text.is_empty() { l.start } else { l.end });
    let left = next.map_or(f64::MAX, |n| n.start - pos);
    if done && next.map_or(f64::MAX, |n| n.start - last) > BREAK_SECS {
        let cue = if left <= 4.0 { Cue::Count(left.ceil().max(1.0) as usize) } else { Cue::Nothing };
        return Script { cue, next: next.filter(|_| left < 12.0) };
    }
    Script { cue: line.map_or(Cue::Nothing, Cue::Line), next }
}

/// Text that is already fully sung.
fn spoken(s: &str) -> Line {
    let word = Word { start: -1e6, end: -1e6 + 1.0, text: s.into() };
    Line { start: -1e6, end: -1e6 + 1.0, text: s.into(), words: vec![word] }
}

fn stamp(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Something else every time, except where a test asks for the same again.
fn dice() -> i32 {
    #[cfg(test)]
    if let Some(n) = tests::LOADED.get() {
        return n;
    }
    RandomState::new().build_hasher().finish() as i32 & 0xF_FFFF
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::{self, DemoAudio};
    use ratatui::layout::Rect;
    use rayon::prelude::*;

    thread_local! {
        pub static LOADED: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
    }

    #[test]
    fn slots() {
        for s in StyleKind::ALL {
            assert_eq!(StyleKind::from_slot(s.slot()), Some(s));
        }
        assert_eq!(StyleKind::from_slot(0), None);
        assert_eq!(StyleKind::from_slot(SLOTS + 1), None);
    }

    #[test]
    fn songs_get_a_fitting_style() {
        use StyleKind::*;
        let pick = |genre: &str, bpm| {
            let scene = crate::genre::scene_for(genre).unwrap_or_else(|| panic!("{genre} is not known"));
            StyleKind::for_song("Untitled", genre, scene, bpm)
        };
        for (style, genres) in [
            (Relic, &["Indie Rock", "Indie Pop", "Singer/Songwriter", "Folk", "Acoustic", "Country"][..]),
            (Riot, &["Hard Rock", "Metal", "Punk", "Folk Metal", "Hardcore"]),
            (Ember, &["Romantic Pop", "Love Pop"]),
            (Cypher, &["Hip-Hop/Rap", "Trap", "UK Drill"]),
            (Neon, &["Synthwave", "Disco", "Funk"]),
            (Drift, &["Lo-Fi", "Jazz", "R&B/Soul", "Blues", "Ambient", "Chillout"]),
            (Carnival, &["Punjabi", "Punjabi Pop", "Bhangra", "Latin", "Reggaeton", "Reggae", "Afrobeats", "Salsa y Tropical", "Worldwide"]),
            (Aria, &["Classical", "Indian Classical", "Sufi", "Ghazal", "Ghazals", "Qawwali", "Devotional & Spiritual", "Bhajan", "Soundtrack"]),
            (Pulse, &["Dance", "Techno", "Brazilian Phonk", "Drum & Bass", "House", "Dubstep", "Hardstyle"]),
        ] {
            for g in genres {
                assert_eq!(pick(g, None), Some(style), "{g}");
            }
        }
        for (genre, bpm, style) in [
            ("Pop", 72.0, Relic), ("Pop", 120.0, Neon), ("K-Pop", 126.0, Neon), ("Rock", 80.0, Relic), ("Rock", 130.0, Riot),
            ("Bollywood", 84.0, Relic), ("Indian Pop", 128.0, Carnival),
        ] {
            assert_eq!((pick(genre, Some(bpm)), pick(genre, None)), (Some(style), None), "{genre} at {bpm}");
        }
        // Known only by ear, without a genre.
        let heard = |scene| StyleKind::for_song("Untitled", "", scene, Some(120.0));
        assert_eq!(SceneKind::ALL.map(heard).iter().filter(|s| s.is_none()).count(), 0);
        assert_eq!((heard(SceneKind::Lofi), heard(SceneKind::Classical), heard(SceneKind::HipHop)), (Some(Relic), Some(Relic), Some(Cypher)));
        let named = |title, scene| StyleKind::for_song(title, "Pop", scene, Some(120.0));
        assert_eq!(named("Tum Hi Ho (Mera Pyaar)", SceneKind::Synthwave), Some(Ember));
        assert_eq!(named("तेरा प्यार", SceneKind::Synthwave), Some(Ember));
        assert_eq!(named("ਮੇਰਾ ਪਿਆਰ", SceneKind::Synthwave), Some(Ember));
        assert_eq!(named("Can You Feel the Love", SceneKind::Edm), Some(Pulse), "loud songs stay loud");
        assert_eq!(named("Lost Without Love", SceneKind::Synthwave), Some(Neon), "sad words win");
        assert_eq!(named("Glove Compartment", SceneKind::Synthwave), Some(Neon), "only whole words count");
        let dil = |bpm| StyleKind::for_song("Dil Le Gayi", "Punjabi", SceneKind::Synthwave, bpm);
        assert_eq!((dil(None), dil(Some(84.0)), dil(Some(124.0))), (None, Some(Ember), Some(Carnival)), "the tempo tells a slow dance from a fast one");
    }

    /// Every style, through a whole song, at sizes from nothing to large.
    #[test]
    fn styles_draw_every_moment_at_every_size() {
        let lyrics = demo::lyrics();
        StyleKind::ALL.into_par_iter().for_each(|kind| {
            let mut style = kind.build();
            let mut audio = DemoAudio::default();
            let sizes = [(120, 34), (0, 0), (1, 1), (200, 50), (7, 60), (240, 3), (40, 12)];
            for i in 0..220 {
                let (w, h) = sizes[i / 4 % sizes.len()];
                let t = i as f64 * 0.45;
                let a = audio.advance(t);
                let track = TrackView {
                    title: if i % 3 == 0 { "केसरिया 사랑 …" } else { "Sound and Light" },
                    artist: if i % 5 == 0 { "" } else { "Demo" },
                    source: "Demo",
                    lyrics: (i % 7 != 0).then_some(&lyrics),
                    lyrics_note: "word-synced",
                    position: t,
                    lyric_position: t,
                    duration: (i % 4 != 0).then_some(demo::DURATION),
                    offset: 0.25,
                    age: t as f32,
                };
                let f = Frame {
                    t,
                    dt: 0.1,
                    audio: &a,
                    hit: a.impulse,
                    idle: if i > 200 { 1.0 } else { 0.0 },
                    track: (i % 11 != 0).then_some(track),
                    lyrics_alpha: 1.0,
                    hud_alpha: 1.0,
                    toast: Some(("Lyric sync +0.25s", 1.0)),
                    warning: Some("no audio capture"),
                    mode: if i % 2 == 0 { ColorMode::TrueColor } else { ColorMode::Ansi256 },
                    tolerance: 3,
                };
                style.draw(&f, &mut Buffer::empty(Rect::new(0, 0, w, h)));
            }
        });
    }

    /// Draws a song twice, the second time with one word somewhat later. Where the
    /// two pictures differ is that word, so this sees when it lights up.
    #[test]
    fn words_light_up_when_they_are_sung() {
        const COLS: u16 = 110;
        let line = |start: f64, texts: &[&str], late: f64| {
            let words: Vec<Word> = texts.iter().enumerate().map(|(i, w)| {
                let at = start + i as f64 * 0.9 + if i == 1 { late } else { 0.0 };
                Word { start: at, end: at + 0.3, text: (*w).into() }
            }).collect();
            Line { start, end: start + 3.2, text: texts.join(" "), words }
        };
        let song = |late: f64| Lyrics { lines: vec![line(5.0, &["Carry", "me", "over", "there"], 0.0), line(9.5, &["Follow", "every", "river", "home"], late)], word_synced: true, ..Default::default() };
        let off: Vec<(StyleKind, f64, f64)> = StyleKind::ALL.into_par_iter().map(|kind| {
            let run = |l: &Lyrics| {
                LOADED.set(Some(4711));
                let mut style = kind.build();
                LOADED.set(None);
                let mut out = Vec::new();
                groove::tests::drum(96.0, 0.6, 12, |f| {
                    let track = TrackView { title: "Rivers", artist: "Demo", source: "Demo", lyrics: Some(l), lyrics_note: "", position: f.t, lyric_position: f.t, duration: Some(60.0), offset: 0.0, age: f.t as f32 };
                    let mut b = Buffer::empty(Rect::new(0, 0, COLS, 32));
                    style.draw(&Frame { track: Some(track), ..*f }, &mut b);
                    if f.t > 10.0 && f.t < 10.92 {
                        out.push((f.t, b));
                    }
                });
                out
            };
            let (a, b) = (run(&song(0.0)), run(&song(0.7)));
            let light = |c: ratatui::style::Color| if let ratatui::style::Color::Rgb(r, g, b) = c { r as i32 + g as i32 + b as i32 } else { 0 };
            let apart: Vec<(f64, i32)> = a.iter().zip(&b).map(|((t, a), (_, b))| {
                (*t, a.content.iter().zip(&b.content).map(|(a, b)| (light(a.fg) - light(b.fg)).abs().max((light(a.bg) - light(b.bg)).abs())).filter(|d| *d > 40).sum())
            }).collect();
            // The word with all it brings along, a quarter of a second later.
            let full = apart.iter().rfind(|(t, _)| *t < 10.66).unwrap().1;
            assert!(full > 500, "{}: the word is hardly there", kind.name());
            let when = |part: i32| apart.iter().find(|(_, d)| *d * 100 > full * part).unwrap().0 - 10.4;
            (kind, when(20), when(50))
        }).collect();
        for (kind, first, half) in off {
            println!("{:<9} first seen {:+4.0} ms, half there {:+4.0} ms", kind.name(), first * 1000.0, half * 1000.0);
            assert!((-0.08..0.07).contains(&first) && half < 0.15, "{}: a word starts {first:.3} s and is half there {half:.3} s after it is sung", kind.name());
        }
    }
}

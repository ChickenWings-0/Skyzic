//! Ties the parts together: follows the current track, looks up its lyrics and
//! genre in the background, and draws each frame.

use crate::{
    audio_loopback::AudioLoopback,
    delay::Delays,
    beat_detector::{AudioFrame, KICK, SUB},
    clock::PlaybackClock,
    demo::{self, DemoAudio},
    genre::{self, GenreInfo},
    identify::{self, Match},
    listen::{self, Heard, Order, Timed},
    lyrics::{self, Lyrics},
    media_detector::{MediaDetector, MediaInfo, Status},
    metadata_cleaner::{self, Cleaned, Query},
    net::{Cache, unix_now},
    renderer::{Canvas, ColorMode, Compositor, TextLayer, smoothstep},
    scenes::{FrameCtx, SceneKind, SceneManager},
    styles::{self, Style, StyleKind, TrackView},
    ui::{
        self,
        hud::{self, Hud},
        lyrics_view::{LyricsView, ViewCtx},
    },
};
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    time::{Duration, Instant},
};

const OFFSET_STEP: f64 = 0.05;
const DELAY_STEP: i32 = 10;
/// From a frame being computed until it can be seen.
const SCREEN: Duration = Duration::from_millis(20);
/// Players update title and artist one after the other; wait for both.
const SETTLE: Duration = Duration::from_millis(350);
/// Lyrics lookups that fail (offline, server trouble) are repeated this often.
const RETRY_AFTER: Duration = Duration::from_secs(15);
const MAX_RETRIES: u32 = 4;
const TITLE_CARD_SECS: f32 = 4.0;

#[derive(Clone, Debug)]
pub struct Options {
    /// Style preset to start with; `None` shows the genre scenes.
    pub style: Option<StyleKind>,
    /// Let each song pick its own style.
    pub auto_style: bool,
    pub scene: Option<SceneKind>,
    pub color: ColorMode,
    /// Never contact lyrics or genre services.
    pub offline: bool,
    pub demo: bool,
    /// Use the slanted FIGlet font for lyrics.
    pub slant: bool,
}

enum Input {
    Live { media: MediaDetector, audio: AudioLoopback },
    Demo { audio: Box<DemoAudio>, start: Instant },
}

enum LyricsState {
    Searching,
    Found(Arc<Lyrics>),
    Missing,
    Failed,
}

impl LyricsState {
    fn note(&self) -> &'static str {
        match self {
            Self::Searching => "finding lyrics",
            Self::Missing => "no synced lyrics",
            Self::Failed => "lyrics unavailable",
            Self::Found(l) if l.lines.is_empty() => "instrumental",
            Self::Found(l) if l.word_synced => "word-synced",
            Self::Found(_) => "line-synced",
        }
    }
}

struct Track {
    info: MediaInfo,
    cleaned: Cleaned,
    /// Key for the disk cache, and for matching answers to the current track.
    id: String,
    lyrics: LyricsState,
    /// The lyrics with the times at which they are sung here.
    timed: Option<Timed>,
    heard: Option<Heard>,
    genre: Option<GenreInfo>,
    genre_pending: bool,
    offset: f64,
    since: Instant,
    /// When to start the lookups; `None` once started.
    lookup_at: Option<Instant>,
    retries: u32,
}

impl Track {
    /// Where in the lyrics the song is when the player is at `position`.
    fn lyric_position(&self, position: f64) -> f64 {
        self.timed.as_ref().map_or(position - self.offset, |x| x.at(position - self.offset))
    }

    fn note(&self) -> &'static str {
        match &self.timed {
            Some(x) if x.known => "synced by ear",
            Some(x) if x.sure => "syncing by ear",
            _ => self.lyrics.note(),
        }
    }
}

enum Msg {
    Lyrics(String, Result<Option<Lyrics>>),
    Genre(String, Result<Option<GenreInfo>>),
    Heard(String, Heard),
    Identified(Result<Option<Match>>),
}

pub struct App {
    opts: Options,
    input: Input,
    cache: Cache,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,

    track: Option<Track>,
    clock: PlaybackClock,
    delays: Delays,
    /// Name of the device that plays, and how late it is heard.
    device: String,
    delay: Duration,
    /// Tells the ear what plays.
    order: Arc<Mutex<Order>>,
    /// When the player last jumped, paused or went on, and where it was then.
    steady: Instant,
    seen: (Instant, f64, bool),
    /// Track named by fingerprint while the OS reports nothing.
    identified: Option<MediaInfo>,
    identifying: bool,
    paused_since: Option<Instant>,
    active: bool,
    unknown_audio: bool,

    manual_scene: Option<SceneKind>,
    guess: Option<SceneKind>,
    guess_votes: (SceneKind, u32),
    next_guess: Instant,

    show_lyrics: bool,
    show_hud: bool,
    hud_alpha: f32,
    lyrics_alpha: f32,
    toast: Option<(String, Instant)>,
    quit: bool,

    start: Instant,
    last: Instant,
    frame: AudioFrame,
    seen_onsets: [u64; 4],
    audio_warning: Option<String>,
    scenes: SceneManager,
    style: Option<(StyleKind, Box<dyn Style>)>,
    auto_style: bool,
    /// The song a style was last chosen for.
    styled: Option<String>,
    view: LyricsView,
    title_view: LyricsView,
    canvas: Canvas,
    layer: TextLayer,
    pub compositor: Compositor,
}

impl App {
    pub fn new(opts: Options, now: Instant) -> Self {
        let (tx, rx) = channel();
        let input = if opts.demo {
            Input::Demo { audio: Box::default(), start: now }
        } else {
            Input::Live { media: MediaDetector::spawn(), audio: AudioLoopback::spawn() }
        };
        let cache = if opts.demo { Cache::disabled() } else { Cache::open() };
        let order = Arc::<Mutex<Order>>::default();
        if let Input::Live { audio, .. } = &input {
            let (tx, cache) = (tx.clone(), cache.clone());
            listen::spawn(audio.ring(), Arc::downgrade(&order), move |id, heard| {
                cache.update(&id, |e| e.heard = Some(heard.clone()));
                let _ = tx.send(Msg::Heard(id, heard));
            });
        }
        let first = opts.scene.unwrap_or(SceneKind::Synthwave);
        Self {
            input,
            cache,
            tx,
            rx,
            track: None,
            clock: PlaybackClock::new(now),
            delays: if opts.demo { Delays::none() } else { Delays::open() },
            device: String::new(),
            delay: Duration::ZERO,
            order,
            steady: now,
            seen: (now, 0.0, false),
            identified: None,
            identifying: false,
            paused_since: Some(now),
            active: false,
            unknown_audio: false,
            manual_scene: opts.scene,
            guess: None,
            guess_votes: (first, 0),
            next_guess: now,
            show_lyrics: true,
            show_hud: true,
            hud_alpha: 1.0,
            lyrics_alpha: 1.0,
            toast: None,
            quit: false,
            start: now,
            last: now,
            frame: AudioFrame::default(),
            seen_onsets: [0; 4],
            audio_warning: None,
            scenes: SceneManager::new(first),
            style: opts.style.map(|s| (s, s.build())),
            auto_style: opts.auto_style,
            styled: None,
            view: LyricsView::default(),
            title_view: LyricsView::default(),
            canvas: Canvas::default(),
            layer: TextLayer::default(),
            compositor: Compositor::new(opts.color),
            opts,
        }
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    /// True while there is nothing to animate quickly.
    pub fn is_idle(&self) -> bool {
        !self.active && self.scenes.idle() >= 1.0
    }

    pub fn on_key(&mut self, key: KeyEvent, now: Instant) {
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char(c @ '1'..='9') => {
                let slot = c as usize - '0' as usize;
                match StyleKind::from_slot(slot) {
                    Some(s) => {
                        self.auto_style = false;
                        self.wear(s);
                        self.say(format!("Style {slot}: {}", s.name()), now);
                    }
                    None => self.say(format!("Style {slot} is still empty"), now),
                }
            }
            KeyCode::Char('a' | 'A') => {
                (self.auto_style, self.styled) = (true, None);
                if self.style.is_none() {
                    self.wear(StyleKind::Relic);
                }
                self.say("Style: Auto", now);
            }
            KeyCode::Char('0') => {
                (self.style, self.auto_style) = (None, false);
                self.say("Genre scenes", now);
            }
            // From a style, the first press only brings the genre scenes back.
            KeyCode::Char('g' | 'G') | KeyCode::Tab if self.style.is_some() => {
                (self.style, self.auto_style) = (None, false);
                self.say(format!("Scene: {}", self.manual_scene.map_or("Auto", SceneKind::name)), now);
            }
            KeyCode::Char('g' | 'G') | KeyCode::Tab => {
                let all = SceneKind::ALL;
                self.manual_scene = match self.manual_scene {
                    None => Some(all[0]),
                    Some(s) => all.iter().position(|k| *k == s).and_then(|i| all.get(i + 1)).copied(),
                };
                let name = self.manual_scene.map_or("Auto", SceneKind::name);
                self.say(format!("Scene: {name}"), now);
            }
            KeyCode::Char('[') => self.nudge(-OFFSET_STEP, now),
            KeyCode::Char(']') => self.nudge(OFFSET_STEP, now),
            KeyCode::Char(',') => self.wait(-DELAY_STEP, now),
            KeyCode::Char('.') => self.wait(DELAY_STEP, now),
            KeyCode::Char('l' | 'L') => {
                self.show_lyrics = !self.show_lyrics;
                self.say(format!("Lyrics {}", if self.show_lyrics { "on" } else { "off" }), now);
            }
            KeyCode::Char('h' | 'H') => self.show_hud = !self.show_hud,
            KeyCode::Char('i' | 'I') => self.identify(now),
            _ => {}
        }
    }

    fn wear(&mut self, s: StyleKind) {
        if self.style.as_ref().is_none_or(|(now, _)| *now != s) {
            self.style = Some((s, s.build()));
        }
    }

    fn say(&mut self, msg: impl Into<String>, now: Instant) {
        self.toast = Some((msg.into(), now));
    }

    fn nudge(&mut self, by: f64, now: Instant) {
        let Some(t) = &mut self.track else { return self.say("No track to adjust", now) };
        t.offset = ((t.offset + by) * 100.0).round() / 100.0;
        let (id, offset) = (t.id.clone(), t.offset);
        self.cache.update(&id, |e| e.offset = offset);
        let hint = match offset {
            o if o > 0.0 => " (lyrics later)",
            o if o < 0.0 => " (lyrics earlier)",
            _ => "",
        };
        self.say(format!("Lyric sync {offset:+.2}s{hint}"), now);
    }

    /// Set how much later than the computer plays it the sound is heard.
    fn wait(&mut self, by: i32, now: Instant) {
        if self.device.is_empty() {
            return self.say("No sound device to adjust", now);
        }
        let ms = (self.delays.of(&self.device).0 + by).clamp(0, crate::delay::LONGEST);
        self.delays.set(&self.device, ms);
        self.delay = Duration::from_millis(ms as u64);
        self.say(format!("Sound arrives {ms} ms late on {}", self.device), now);
    }

    /// When the sound that is heard as this frame is seen was sent.
    fn heard_at(&self, now: Instant) -> Instant {
        now + SCREEN - self.delay
    }

    /// `i`: look everything up again. When lyrics are missing or there is no
    /// metadata at all, also fingerprint a few seconds of audio if allowed.
    fn identify(&mut self, now: Instant) {
        let Input::Live { media, audio } = &self.input else { return self.say("Not available in the demo", now) };
        media.refresh();
        let known = self.track.is_some() && !self.unknown_audio;
        let has_lyrics = matches!(self.track, Some(Track { lyrics: LyricsState::Found(_), .. }));
        if known {
            if let Some(t) = &mut self.track {
                self.cache.update(&t.id, |e| (e.lyrics, e.lyrics_missing, e.genre, e.words_sought, e.heard) = (None, None, None, None, None));
                (t.lyrics, t.genre, t.genre_pending, t.lookup_at) = (LyricsState::Searching, None, true, Some(now));
                (t.timed, t.heard) = (None, None);
            }
            if has_lyrics || identify::token().is_none() {
                return self.say("Looking up this track again", now);
            }
        }
        if self.opts.offline {
            return self.say("Offline mode: lookups are off", now);
        }
        let Some(token) = identify::token() else {
            return self.say("No track info. Set AUDD_API_TOKEN to identify by sound", now);
        };
        if self.identifying {
            return;
        }
        // The ring already holds the last few seconds, so there is no wait.
        let (samples, rate) = audio.snippet(identify::SNIPPET_SECS);
        if self.frame.audible < 1.0 || samples.len() < rate as usize * 2 {
            return self.say("Nothing audible to identify", now);
        }
        self.identifying = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Identified(identify::identify(&samples, rate, now, &token)));
        });
        self.say("Listening to identify this track...", now);
    }

    /// Advance everything to `now`.
    pub fn update(&mut self, now: Instant) {
        let at = self.heard_at(now);
        let mut other = None;
        let info = match &mut self.input {
            Input::Live { media, audio } => {
                self.frame = audio.frame(at);
                let status = audio.status();
                other = status.as_ref().ok().filter(|d| **d != self.device).cloned();
                self.audio_warning = status.err().filter(|_| now - self.start > Duration::from_secs(3));
                media.latest()
            }
            Input::Demo { audio, start } => {
                let t = (now - *start).as_secs_f64();
                self.frame = audio.advance(t);
                Some(demo_track(t, now))
            }
        };
        if let Some(device) = other {
            let (ms, measured) = self.delays.of(&device);
            self.delay = Duration::from_millis(ms as u64);
            if ms > 0 && !measured {
                self.say(format!("Wireless sound: screen waits {ms} ms. Adjust with , and ."), now);
            }
            self.device = device;
        }
        while let Ok(msg) = self.rx.try_recv() {
            self.on_msg(msg, now);
        }
        self.follow(info, now);
        self.tell_ear(now);
        self.start_lookups(now);
        self.choose_scene(now);
    }

    /// Keep the times of the lyrics up to date, and the ear informed.
    fn tell_ear(&mut self, now: Instant) {
        let (then, place, playing) = self.seen;
        let run = if playing { (now - then).as_secs_f64() * self.clock.rate() } else { 0.0 };
        let is = self.clock.position(now);
        if (is - place - run).abs() > 0.15 || playing != self.clock.is_playing() {
            self.steady = now;
        }
        self.seen = (now, is, self.clock.is_playing());

        let at = self.clock.position(self.heard_at(now));
        let known = self.track.as_mut().filter(|_| !self.unknown_audio || self.identified.is_some());
        let song = known.and_then(|t| {
            let LyricsState::Found(l) = &t.lyrics else {
                t.timed = None;
                return None;
            };
            let stretch = if t.cleaned.tempo_changed { lyrics::stretch(l, t.info.duration) } else { 1.0 };
            match &mut t.timed {
                Some(x) if Arc::ptr_eq(&x.base, l) && x.stretch == stretch => x.follow(at),
                _ => t.timed = Some(Timed::new(l.clone(), stretch, t.heard.as_ref())),
            }
            (!l.lines.is_empty()).then(|| (t.id.clone(), l.clone(), stretch, t.info.duration))
        });
        let mut o = self.order.lock().unwrap();
        (o.clock, o.steady) = (Some(self.clock.clone()), Some(self.steady));
        match song {
            None => o.words = None,
            Some((id, l, stretch, length)) => {
                if o.id != id || o.words.as_ref().is_none_or(|w| !Arc::ptr_eq(&w.0, &l) || w.1 != stretch) {
                    o.words = Some((l, stretch, self.track.as_ref().and_then(|t| t.heard.clone())));
                }
                (o.id, o.length) = (id, length);
            }
        }
    }

    fn follow(&mut self, info: Option<MediaInfo>, now: Instant) {
        let (audible, silence) = (self.frame.audible, self.frame.silence);
        let mut info = info;
        if let Some(i) = info.as_mut().filter(|i| i.inferred && silence > 1.2) {
            i.status = Status::Paused;
        }
        let playing = info.as_ref().is_some_and(|i| i.status == Status::Playing);
        if playing || silence > 3.0 {
            self.identified = None;
        }
        // Another app without a media session may be making the sound. Give the
        // paused app a moment to fall silent before believing that.
        if playing {
            self.paused_since = None;
        } else {
            self.paused_since.get_or_insert(now);
        }
        let settled = self.paused_since.is_some_and(|p| now - p > Duration::from_millis(1500));
        self.unknown_audio = !playing && settled && silence < 0.6 && audible > 1.0;
        self.active = playing || self.unknown_audio;
        if self.unknown_audio
            && let Some(m) = &self.identified {
                info = Some(m.clone());
            }

        let Some(info) = info else {
            if self.track.is_some() && !self.unknown_audio {
                self.track = None;
                self.view.reset();
            }
            return;
        };
        let report = info.report();
        let same = self.track.as_ref().is_some_and(|t| t.info.track_key() == info.track_key());
        if !same {
            self.clock.start_track(&report, now);
            self.steady = now;
            self.view.reset();
            self.title_view.reset();
            self.track = Some(self.new_track(info, now));
        } else {
            if info.inferred {
                if playing { self.clock.resume(now) } else { self.clock.freeze(silence as f64, now) }
            } else {
                self.clock.update(&report, now);
            }
            self.track.as_mut().unwrap().info = info;
        }
    }

    fn new_track(&self, info: MediaInfo, now: Instant) -> Track {
        let cleaned = metadata_cleaner::clean(&info.title, &info.artist, info.trusted);
        self.build_track(info, cleaned, now)
    }

    fn build_track(&self, info: MediaInfo, mut cleaned: Cleaned, now: Instant) -> Track {
        // The raw title is part of the key: a video, a slowed edit and the album
        // cut all clean up to the same name but need their own sync offset.
        let id = format!(
            "{}|{}|{}|{}",
            metadata_cleaner::normalized(&cleaned.artist),
            metadata_cleaner::normalized(&cleaned.title),
            metadata_cleaner::normalized(&info.title),
            metadata_cleaner::normalized(&info.artist)
        );
        let entry = self.cache.load(&id);
        let lyrics = match entry.lyrics.clone() {
            _ if self.opts.demo => LyricsState::Found(Arc::new(demo::lyrics())),
            Some(mut l) => {
                l.refresh();
                if !cleaned.trusted {
                    adopt_names(&mut cleaned, &l);
                }
                LyricsState::Found(Arc::new(l))
            }
            None if entry.lyrics_known_missing() || self.opts.offline => LyricsState::Missing,
            None => LyricsState::Searching,
        };
        Track {
            info,
            cleaned,
            id,
            lyrics,
            timed: None,
            heard: entry.heard,
            genre_pending: entry.genre.is_none() && !self.opts.offline && !self.opts.demo,
            genre: entry.genre,
            offset: entry.offset,
            since: now,
            lookup_at: Some(now + SETTLE),
            retries: 0,
        }
    }

    fn start_lookups(&mut self, now: Instant) {
        let Some(t) = &mut self.track else { return };
        if t.lookup_at.is_none_or(|at| now < at) {
            return;
        }
        t.lookup_at = None;
        if self.opts.offline || self.opts.demo {
            return;
        }
        let duration = t.info.duration.filter(|_| !t.cleaned.tempo_changed);
        let guess = (!t.cleaned.trusted)
            .then_some(genre::Guess { duration, tempo_changed: t.cleaned.tempo_changed });
        let context = format!("{} {} {} {}", t.info.title, t.info.artist, t.info.album, t.cleaned.artist);
        if matches!(t.lyrics, LyricsState::Searching) {
            let req = lyrics::Request {
                queries: t.cleaned.queries.clone(),
                title: t.info.title.clone(),
                album: if t.cleaned.trusted { t.info.album.clone() } else { String::new() },
                duration,
                context: context.clone(),
                guess,
            };
            let (tx, cache, id) = (self.tx.clone(), self.cache.clone(), t.id.clone());
            std::thread::spawn(move || {
                let r = lyrics::fetch(&req);
                match &r {
                    Ok(Some(l)) => cache.update(&id, |e| (e.lyrics, e.heard) = (Some(l.clone()), None)),
                    Ok(None) => cache.update(&id, |e| e.lyrics_missing = Some(unix_now())),
                    Err(_) => {}
                }
                let _ = tx.send(Msg::Lyrics(id.clone(), r));
                sharpen(&cache, &tx, id);
            });
        } else if matches!(t.lyrics, LyricsState::Found(_)) {
            let (tx, cache, id) = (self.tx.clone(), self.cache.clone(), t.id.clone());
            std::thread::spawn(move || sharpen(&cache, &tx, id));
        }
        if t.genre_pending {
            let req = genre::Request {
                queries: t.cleaned.queries.clone(),
                raw_title: t.info.title.clone(),
                context,
                tag: t.info.genre.clone(),
                guess,
            };
            let (tx, cache, id) = (self.tx.clone(), self.cache.clone(), t.id.clone());
            std::thread::spawn(move || {
                let r = genre::lookup(&req);
                if let Ok(Some(g)) = &r {
                    cache.update(&id, |e| e.genre = Some(g.clone()));
                }
                let _ = tx.send(Msg::Genre(id, r));
            });
        }
    }

    fn on_msg(&mut self, msg: Msg, now: Instant) {
        match msg {
            Msg::Lyrics(id, r) => {
                let Some(t) = self.track.as_mut().filter(|t| t.id == id) else { return };
                t.lyrics = match r {
                    Ok(Some(l)) => {
                        // Better times for the same words change nothing for the ear.
                        let words = |l: &Lyrics| l.lines.iter().map(|l| (l.text.clone(), l.words.len())).collect::<Vec<_>>();
                        if !matches!(&t.lyrics, LyricsState::Found(old) if words(old) == words(&l)) {
                            t.heard = None;
                        }
                        if !t.cleaned.trusted {
                            adopt_names(&mut t.cleaned, &l);
                        }
                        LyricsState::Found(Arc::new(l))
                    }
                    Ok(None) => LyricsState::Missing,
                    Err(_) if t.retries < MAX_RETRIES => {
                        t.retries += 1;
                        t.lookup_at = Some(now + RETRY_AFTER);
                        LyricsState::Searching
                    }
                    Err(_) => LyricsState::Failed,
                };
            }
            Msg::Genre(id, r) => {
                let Some(t) = self.track.as_mut().filter(|t| t.id == id) else { return };
                t.genre = r.ok().flatten();
                t.genre_pending = false;
            }
            Msg::Heard(id, heard) => {
                let at = self.clock.position(self.heard_at(now));
                let Some(t) = self.track.as_mut().filter(|t| t.id == id) else { return };
                if let Some(x) = &mut t.timed {
                    x.news(&heard, at);
                }
                t.heard = Some(heard);
            }
            Msg::Identified(r) => {
                self.identifying = false;
                match r {
                    Ok(Some(m)) => {
                        self.say(format!("Identified: {} - {}", m.artist, m.title), now);
                        self.apply_match(m, now);
                    }
                    Ok(None) => self.say("Could not identify this track", now),
                    Err(e) => self.say(format!("{e:#}"), now),
                }
            }
        }
    }

    fn apply_match(&mut self, m: Match, now: Instant) {
        let mut cleaned = metadata_cleaner::clean(&m.title, &m.artist, true);
        cleaned.queries.push(Query { artist: None, title: m.title.clone() });
        match self.track.take().filter(|_| !self.unknown_audio) {
            // Correct the names but keep following the player's own session.
            Some(mut old) => {
                old.info.genre = m.genre.clone();
                if old.info.position.is_none()
                    && let Some(p) = m.position {
                        self.clock.set(p + (now - m.at).as_secs_f64(), now);
                    }
                self.track = Some(self.build_track(old.info, cleaned, now));
            }
            None => {
                self.identified = Some(MediaInfo {
                    title: m.title,
                    artist: m.artist,
                    album: m.album,
                    genre: m.genre,
                    trusted: true,
                    status: Status::Playing,
                    position: m.position,
                    at: m.at,
                    stamp: 1,
                    ..MediaInfo::new("identified", "System audio")
                });
            }
        }
        self.view.reset();
    }

    fn choose_scene(&mut self, now: Instant) {
        // Keep a running guess from the sound for tracks nobody could classify.
        if now >= self.next_guess {
            self.next_guess = now + Duration::from_secs(2);
            if self.frame.audible > 5.0 && self.frame.silence < 1.0 {
                let g = genre::classify(&self.frame.features);
                self.guess_votes = if self.guess_votes.0 == g { (g, self.guess_votes.1 + 1) } else { (g, 1) };
                if self.guess.is_none() || self.guess_votes.1 >= 5 {
                    self.guess = Some(g);
                }
            } else {
                self.guess = None;
            }
        }
        let auto = match &self.track {
            Some(t) if !self.unknown_audio || self.identified.is_some() => match (&t.genre, t.genre_pending) {
                (Some(g), _) => Some(g.scene),
                // Hold the current scene until the answer is in.
                (None, true) => None,
                (None, false) => self.guess,
            },
            _ => self.guess,
        };
        if self.auto_style {
            self.choose_style(auto, now);
        }
        if let Some(kind) = self.manual_scene.or(auto).filter(|_| self.active) {
            self.scenes.switch(kind);
        }
    }

    /// Pick a style once per song, as soon as enough is known about it.
    fn choose_style(&mut self, scene: Option<SceneKind>, now: Instant) {
        let (id, title, genre, age) = match &self.track {
            Some(t) if !self.unknown_audio || self.identified.is_some() => {
                (t.id.as_str(), t.cleaned.title.as_str(), t.genre.as_ref().map_or("", |g| &g.label), now - t.since)
            }
            _ => ("", "", "", Duration::MAX),
        };
        if !self.active || self.styled.as_deref() == Some(id) {
            return;
        }
        // The tempo settles after a few seconds of the song itself.
        let heard = age > Duration::from_secs(7) && self.frame.audible > 7.0;
        let bpm = self.frame.features.bpm.filter(|_| heard);
        if let Some(s) = scene.and_then(|scene| StyleKind::for_song(title, genre, scene, bpm)) {
            self.styled = Some(id.to_owned());
            self.wear(s);
        }
    }

    /// Draw the current state into `buf`.
    pub fn draw(&mut self, buf: &mut Buffer, now: Instant) {
        let (cols, rows) = (buf.area.width as usize, buf.area.height as usize);
        if cols == 0 || rows == 0 {
            return;
        }
        let t = (now - self.start).as_secs_f64();
        let dt = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        let mut hit = [0.0; 4];
        for (i, h) in hit.iter_mut().enumerate() {
            if self.frame.onsets[i] != self.seen_onsets[i] {
                *h = self.frame.impulse[i];
            }
        }
        self.seen_onsets = self.frame.onsets;
        let fade = |a: &mut f32, on: bool| *a = (*a + dt * if on { 4.0 } else { -4.0 }).clamp(0.0, 1.0);
        fade(&mut self.hud_alpha, self.show_hud);
        fade(&mut self.lyrics_alpha, self.show_lyrics);
        if self.style.is_some() {
            self.scenes.tick(dt, self.active);
            return self.draw_style(buf, now, t, dt, hit);
        }

        self.canvas.resize(cols, rows);
        self.layer.reset(cols, rows);
        let ctx = FrameCtx { t: t as f32, dt, audio: &self.frame, hit };
        self.scenes.render(&mut self.canvas, &ctx, self.active);
        self.canvas.bloom(0.55);

        let awake = 1.0 - self.scenes.idle();
        let reserved = if self.hud_alpha > 0.5 && rows >= 6 { hud::ROWS } else { 0 };
        let kind = self.scenes.kind();
        let playing_track = self.track.as_ref().filter(|_| !self.unknown_audio || self.identified.is_some());

        if let Some(tr) = playing_track {
            let age = (now - tr.since).as_secs_f32();
            let found = tr.timed.as_ref().map(|x| x.shown.clone()).filter(|l| !l.lines.is_empty());
            let pos = tr.lyric_position(self.clock.position(self.heard_at(now)));
            // The title card gives way as soon as somebody starts singing.
            let singing = found.as_ref().is_some_and(|l| {
                l.index_at(pos + 0.4).is_some_and(|i| pos < l.lines[i].end + 1.0 && !l.lines[i].text.is_empty())
            });
            let card_secs = if singing { 2.0 } else { TITLE_CARD_SECS };
            let card = smoothstep(0.0, 0.4, age) * (1.0 - smoothstep(card_secs, card_secs + 0.6, age));
            let base = awake * self.lyrics_alpha;
            let mut v = ViewCtx { audio: &self.frame, scene: kind, t, pos, reserved, alpha: card * base, slant: self.opts.slant };
            if card > 0.02 {
                self.title_view.draw_title(&mut self.canvas, &mut self.layer, &tr.cleaned.title, &tr.cleaned.artist, &v);
            }
            if let Some(l) = found.filter(|_| card < 0.5) {
                v.alpha = (1.0 - card * 2.0).max(0.0) * base;
                self.view.draw(&mut self.canvas, &mut self.layer, &l, &v);
            }
        }

        let idle = self.scenes.idle();
        if idle > 0.02 {
            let breath = 0.72 + 0.28 * (t as f32 * 1.4).sin();
            let y = rows as i32 / 2 - 1;
            let msg = "Listening for music...";
            let spaced = msg.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
            let msg = if ui::width(&spaced) + 4 <= cols { spaced } else { ui::truncate(msg, cols) };
            let x = (cols as i32 - ui::width(&msg) as i32) / 2;
            ui::text(&mut self.layer, x, y, &msg, [0.78, 0.86, 1.0], idle * breath, false);
            if let Some(tr) = &self.track {
                let s = ui::truncate(&format!("paused: {}", label(&tr.cleaned)), cols.saturating_sub(4));
                let x = (cols as i32 - ui::width(&s) as i32) / 2;
                ui::text(&mut self.layer, x, y + 2, &s, [0.55, 0.62, 0.78], idle * 0.8, false);
            }
        }

        let palette = kind.palette();
        if awake > 0.02 {
            self.draw_hud(kind, now, self.hud_alpha * awake);
        }
        if let Some((msg, at)) = &self.toast {
            let age = (now - *at).as_secs_f32();
            if age < 3.0 {
                hud::toast(&mut self.canvas, &mut self.layer, msg, palette.accent, 1.0 - smoothstep(2.4, 3.0, age));
            } else {
                self.toast = None;
            }
        }
        self.compositor.compose(&self.canvas, &self.layer, buf);
    }

    /// Hand the frame to the selected style preset.
    fn draw_style(&mut self, buf: &mut Buffer, now: Instant, t: f64, dt: f32, hit: [f32; 4]) {
        if self.toast.as_ref().is_some_and(|(_, at)| now - *at > Duration::from_secs(3)) {
            self.toast = None;
        }
        let idle = self.scenes.idle();
        // Unknown sound has no track to show, but a paused one stays on screen.
        let track = self.track.as_ref().filter(|_| !self.unknown_audio || self.identified.is_some()).map(|tr| {
            let position = self.clock.position(self.heard_at(now));
            TrackView {
                title: &tr.cleaned.title,
                artist: &tr.cleaned.artist,
                source: &tr.info.source,
                lyrics: tr.timed.as_ref().map(|x| &*x.shown),
                lyrics_note: tr.note(),
                position,
                lyric_position: tr.lyric_position(position),
                duration: tr.info.duration,
                offset: tr.offset,
                age: (now - tr.since).as_secs_f32(),
            }
        });
        let frame = styles::Frame {
            t,
            dt,
            audio: &self.frame,
            hit,
            idle,
            track,
            lyrics_alpha: self.lyrics_alpha,
            hud_alpha: self.hud_alpha,
            toast: self.toast.as_ref().map(|(s, at)| (s.as_str(), 1.0 - smoothstep(2.4, 3.0, (now - *at).as_secs_f32()))),
            warning: self.audio_warning.as_deref(),
            mode: self.compositor.mode,
            tolerance: self.compositor.tolerance,
        };
        if let Some((_, style)) = &mut self.style {
            style.draw(&frame, buf);
        }
    }

    fn draw_hud(&mut self, kind: SceneKind, now: Instant, alpha: f32) {
        let track = self.track.as_ref().filter(|_| !self.unknown_audio || self.identified.is_some());
        let scene = match (self.manual_scene, track.and_then(|t| t.genre.as_ref())) {
            (Some(_), _) => format!("{} (manual)", kind.name()),
            (None, Some(g)) => format!("{} → {}", g.label, kind.name()),
            (None, None) if track.is_some_and(|t| t.genre_pending) => format!("{} (checking genre)", kind.name()),
            (None, None) => format!("{} (by ear)", kind.name()),
        };
        let lyrics = track.map_or("", Track::note);
        let hud = Hud {
            source: track.map_or("System audio", |t| &t.info.source),
            title: track.map_or("Unknown track (press i)", |t| &t.cleaned.title),
            artist: track.map_or("", |t| &t.cleaned.artist),
            scene,
            bpm: self.frame.bpm,
            offset: track.map_or(0.0, |t| t.offset),
            lyrics,
            position: if track.is_some() { self.clock.position(now) } else { self.frame.audible as f64 },
            duration: track.and_then(|t| t.info.duration),
            playing: self.active,
            accent: kind.palette().accent,
            beat: self.frame.impulse[SUB].max(self.frame.impulse[KICK]),
            warning: self.audio_warning.as_deref(),
        };
        hud.draw(&mut self.canvas, &mut self.layer, alpha);
    }
}

/// Take over the database's names where the video title gave something else, such
/// as the uploader for an artist. Names that already agree stay as they are.
fn adopt_names(c: &mut Cleaned, l: &Lyrics) {
    use metadata_cleaner::{base_title, coverage, similarity};
    if similarity(&base_title(&c.title), &base_title(&l.title)) < 0.95 {
        c.title = base_title(&l.title);
    }
    if coverage(&c.artist, &l.artist).max(coverage(&l.artist, &c.artist)) < 0.99 {
        c.artist = l.artist.clone();
    }
}

fn label(c: &Cleaned) -> String {
    if c.artist.is_empty() { c.title.clone() } else { format!("{} - {}", c.artist, c.title) }
}

fn demo_track(t: f64, now: Instant) -> MediaInfo {
    let l = demo::lyrics();
    MediaInfo {
        title: l.title,
        artist: l.artist,
        trusted: true,
        status: Status::Playing,
        position: Some(t % demo::DURATION),
        at: now,
        // A new stamp only when the song loops, so the clock does the rest.
        stamp: (t / demo::DURATION) as u64,
        duration: Some(demo::DURATION),
        ..MediaInfo::new("demo", "Demo")
    }
}

/// Lyrics are on screen as soon as they are found. If only their lines have
/// times, look for the words too and send better lyrics after them.
fn sharpen(cache: &Cache, tx: &Sender<Msg>, id: String) {
    let entry = cache.load(&id);
    let Some(mut l) = entry.lyrics.clone().filter(|_| entry.wants_words()) else { return };
    l.refresh();
    let Ok(found) = lyrics::sharpen(&l) else { return };
    cache.update(&id, |e| {
        e.words_sought = Some(unix_now());
        if let Some(l) = &found {
            e.lyrics = Some(l.clone());
        }
    });
    if let Some(l) = found {
        let _ = tx.send(Msg::Lyrics(id, Ok(Some(l))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    fn offline_app(now: Instant) -> App {
        App::new(Options { style: None, auto_style: false, scene: None, color: ColorMode::TrueColor, offline: true, demo: true, slant: false }, now)
    }
    fn sound(app: &mut App, audible: f32, silence: f32) {
        app.frame.audible = audible;
        app.frame.silence = silence;
    }
    fn info(title: &str, status: Status, position: f64, at: Instant, stamp: u64) -> MediaInfo {
        MediaInfo { title: title.into(), status, position: Some(position), at, stamp, ..MediaInfo::new("app", "App") }
    }
    const S: Duration = Duration::from_secs(1);

    #[test]
    fn standby_pause_and_unknown_audio() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        sound(&mut a, 0.0, 99.0);
        a.follow(None, t0);
        assert!(!a.active);

        sound(&mut a, 5.0, 0.0);
        a.follow(Some(info("One", Status::Playing, 3.0, t0, 1)), t0);
        assert!(a.active && a.track.is_some());
        // Pausing goes idle right away, even while the last buffers still sound.
        a.follow(Some(info("One", Status::Paused, 3.0, t0, 1)), t0 + S);
        assert!(!a.active);
        assert!((a.clock.position(t0 + S * 9) - 4.0).abs() < 1e-6);
        // Something else keeps playing: show it as unknown audio.
        a.follow(Some(info("One", Status::Paused, 3.0, t0, 1)), t0 + S * 3);
        assert!(a.active && a.unknown_audio);
        a.follow(Some(info("Two", Status::Playing, 0.0, t0 + S * 4, 2)), t0 + S * 4);
        assert!(a.active && !a.unknown_audio);
        assert_eq!(a.track.as_ref().unwrap().cleaned.title, "Two");
    }

    #[test]
    fn window_title_players_pause_on_silence() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        let vlc = || MediaInfo { title: "Song".into(), inferred: true, status: Status::Playing, ..MediaInfo::new("vlc", "VLC") };
        sound(&mut a, 5.0, 0.0);
        a.follow(Some(vlc()), t0);
        a.follow(Some(vlc()), t0 + S * 10);
        sound(&mut a, 15.0, 1.5);
        a.follow(Some(vlc()), t0 + S * 10);
        assert!(!a.active);
        assert!((a.clock.position(t0 + S * 60) - 8.5).abs() < 1e-3);
    }

    #[test]
    fn keys() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        a.update(t0 + S);
        let mut press = |c| a.on_key(KeyEvent::new(c, KeyModifiers::NONE), t0 + S);
        press(KeyCode::Char(']'));
        press(KeyCode::Char(']'));
        press(KeyCode::Char('['));
        press(KeyCode::Char('l'));
        press(KeyCode::Char('h'));
        for _ in 0..6 {
            press(KeyCode::Tab);
        }
        assert_eq!(a.track.as_ref().unwrap().offset, OFFSET_STEP);
        assert!(!a.show_lyrics && !a.show_hud);
        assert_eq!(a.manual_scene, Some(SceneKind::Classical));
        a.on_key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE), t0 + S);
        assert_eq!(a.manual_scene, None);
        for k in [KeyCode::Char('q'), KeyCode::Esc] {
            a.quit = false;
            a.on_key(KeyEvent::new(k, KeyModifiers::NONE), t0 + S);
            assert!(a.should_quit());
        }
    }

    #[test]
    fn number_keys_pick_styles() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        let mut press = |c: char| {
            a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE), t0);
            a.style.as_ref().map(|s| s.0)
        };
        assert_eq!(press('1'), Some(StyleKind::Relic));
        assert_eq!(press('9'), Some(StyleKind::Pulse));
        assert_eq!(press('g'), None);
        assert_eq!(press('1'), Some(StyleKind::Relic));
        assert_eq!(press('0'), None);
        assert_eq!(a.manual_scene, None);
    }

    #[test]
    fn songs_choose_the_style_until_a_key_does() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        a.update(t0);
        let press = |a: &mut App, c| a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE), t0);
        let hear = |a: &mut App, label: &str, scene| {
            a.track.as_mut().unwrap().genre = Some(GenreInfo { scene, label: label.into(), source: String::new() });
            a.choose_scene(t0);
            a.style.as_ref().map(|s| s.0)
        };
        assert_eq!(hear(&mut a, "Dance", SceneKind::Edm), None, "genre scenes stay until asked");
        press(&mut a, 'a');
        assert_eq!(hear(&mut a, "Dance", SceneKind::Edm), Some(StyleKind::Pulse));
        a.styled = Some("the song before".into());
        assert_eq!(hear(&mut a, "Indie Pop", SceneKind::Synthwave), Some(StyleKind::Relic));
        press(&mut a, '2');
        a.styled = None;
        assert_eq!(hear(&mut a, "Folk", SceneKind::Classical), Some(StyleKind::Riot), "a key wins over the song");
    }

    #[test]
    fn styles_survive_live_resizing() {
        for s in StyleKind::ALL {
            resize_all(Some(s));
        }
    }

    #[test]
    fn survives_live_resizing() {
        resize_all(None);
    }

    fn resize_all(style: Option<StyleKind>) {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        a.style = style.map(|s| (s, s.build()));
        for (i, (w, h)) in [(120, 40), (20, 5), (1, 1), (0, 0), (200, 60), (80, 24)].into_iter().cycle().take(60).enumerate() {
            let now = t0 + Duration::from_millis(i as u64 * 400);
            a.update(now);
            a.draw(&mut Buffer::empty(Rect::new(0, 0, w, h)), now);
        }
    }

    #[test]
    fn failed_lookups_are_retried_then_given_up() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        a.update(t0);
        let id = a.track.as_ref().unwrap().id.clone();
        for _ in 0..MAX_RETRIES {
            a.on_msg(Msg::Lyrics(id.clone(), Err(anyhow::anyhow!("offline"))), t0);
            let t = a.track.as_ref().unwrap();
            assert!(matches!(t.lyrics, LyricsState::Searching) && t.lookup_at == Some(t0 + RETRY_AFTER));
        }
        a.on_msg(Msg::Lyrics(id, Err(anyhow::anyhow!("offline"))), t0);
        assert!(matches!(a.track.as_ref().unwrap().lyrics, LyricsState::Failed));
    }

    #[test]
    fn database_names_only_fill_gaps() {
        let names = |title: &str, artist: &str| {
            let mut c = Cleaned { title: title.into(), artist: artist.into(), ..Default::default() };
            adopt_names(&mut c, &Lyrics { title: "Numb (Numb)".into(), artist: "Linkin Park".into(), ..Default::default() });
            (c.title, c.artist)
        };
        assert_eq!(names("Numb", "Linkin Park"), ("Numb".into(), "Linkin Park".into()));
        assert_eq!(names("Numb", "uploader_42"), ("Numb".into(), "Linkin Park".into()));
    }

    #[test]
    fn stale_answers_are_ignored() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        a.update(t0);
        a.track.as_mut().unwrap().lyrics = LyricsState::Searching;
        a.on_msg(Msg::Lyrics("another track".into(), Ok(Some(demo::lyrics()))), t0);
        assert!(matches!(a.track.as_ref().unwrap().lyrics, LyricsState::Searching));
    }

    /// What the ear learns moves the lyrics, and the delay of the headphones moves
    /// everything.
    #[test]
    fn lyrics_follow_the_voice_as_it_is_heard() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        a.update(t0);
        let t = t0 + S * 20;
        a.update(t);
        let place = |a: &App| a.track.as_ref().unwrap().lyric_position(a.clock.position(a.heard_at(t)));
        let plain = place(&a);
        assert!((plain - 20.0 - SCREEN.as_secs_f64()).abs() < 1e-6);
        a.device = "Some Buds".into();
        a.on_key(KeyEvent::new(KeyCode::Char('.'), KeyModifiers::NONE), t);
        let wait = 0.21;
        assert!((place(&a) - plain + wait).abs() < 1e-6, "usual delay and one step more");

        let track = a.track.as_ref().unwrap();
        let (id, l) = (track.id.clone(), demo::lyrics());
        let mut heard = Heard { shift: 7.5, lines: vec![None; l.lines.len()], ..Default::default() };
        a.on_msg(Msg::Heard("another track".into(), heard.clone()), t);
        assert_eq!(a.track.as_ref().unwrap().note(), "word-synced");
        a.on_msg(Msg::Heard(id.clone(), heard.clone()), t);
        assert!((place(&a) - plain + wait + 7.5).abs() < 1e-6);
        assert_eq!(a.track.as_ref().unwrap().note(), "syncing by ear");
        for (h, l) in heard.lines.iter_mut().zip(&l.lines) {
            *h = Some((l.words.iter().map(|w| (w.start + 7.6, w.end + 7.6)).collect(), -2.5));
        }
        a.on_msg(Msg::Heard(id, heard), t);
        let x = a.track.as_ref().unwrap();
        assert_eq!(x.note(), "synced by ear");
        let last = &x.timed.as_ref().unwrap().shown.lines[l.lines.len() - 1];
        assert!((last.start - l.lines[l.lines.len() - 1].start - 0.1).abs() < 1e-6);
        assert!(a.order.lock().unwrap().words.is_some());
    }

    /// Only jumps of the player make the ear start over.
    #[test]
    fn the_ear_knows_when_the_player_jumps() {
        let t0 = Instant::now();
        let mut a = offline_app(t0);
        let mut at = |s: f64, i: MediaInfo| {
            let now = t0 + Duration::from_secs_f64(s);
            a.follow(Some(i), now);
            a.tell_ear(now);
            (a.steady - t0).as_secs_f64()
        };
        let play = |p, s: f64, stamp| info("One", Status::Playing, p, t0 + Duration::from_secs_f64(s), stamp);
        assert_eq!(at(1.0, play(0.0, 1.0, 1)), 1.0);
        assert_eq!(at(5.0, play(0.0, 1.0, 1)), 1.0);
        assert_eq!(at(9.0, play(90.0, 9.0, 2)), 9.0);
        assert_eq!(at(12.0, play(90.0, 9.0, 2)), 9.0);
        assert_eq!(at(14.0, info("One", Status::Paused, 95.0, t0 + S * 14, 3)), 14.0);
    }
}

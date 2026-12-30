//! Watches the operating system's media sessions and reports what is playing.
//!
//! Each platform module implements [`Backend`]: it lists the sessions that exist
//! right now. The choice of which one to follow is shared and lives in [`Picker`].

use crate::clock::Report;
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::{Duration, Instant},
};

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

/// Longest gap between polls. Platform events wake the detector sooner.
const POLL: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Paused,
    Stopped,
}

#[derive(Clone, Debug)]
pub struct MediaInfo {
    /// Stable id of the session, used to tell apps apart.
    pub session: String,
    /// Name shown to the user, e.g. "Spotify" or "YouTube (Chrome)".
    pub source: String,
    /// The artist and title fields are real metadata, not a video title.
    pub trusted: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub status: Status,
    pub position: Option<f64>,
    pub at: Instant,
    pub rate: f64,
    pub duration: Option<f64>,
    pub stamp: u64,
    /// Read from a window title: there is no play state or timeline, so the app
    /// infers pauses from silence.
    pub inferred: bool,
}

impl MediaInfo {
    pub fn new(session: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            session: session.into(),
            source: source.into(),
            trusted: false,
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            genre: String::new(),
            status: Status::Stopped,
            position: None,
            at: Instant::now(),
            rate: 1.0,
            duration: None,
            stamp: 0,
            inferred: false,
        }
    }

    /// Identifies the track; changes exactly when a different one starts.
    pub fn track_key(&self) -> String {
        format!("{}\u{1f}{}\u{1f}{}", self.session, self.title, self.artist)
    }

    pub fn report(&self) -> Report {
        Report {
            position: self.position,
            at: self.at,
            rate: self.rate,
            playing: self.status == Status::Playing,
            duration: self.duration,
            stamp: self.stamp,
        }
    }
}

pub(crate) fn stamp(parts: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    parts.hash(&mut h);
    h.finish()
}

pub(crate) trait Backend {
    fn sessions(&mut self) -> Vec<MediaInfo>;
}

/// Chooses which session to follow: whichever started playing most recently.
/// When nothing plays it stays on the last one, so pausing keeps the track.
#[derive(Default)]
pub struct Picker {
    started: HashMap<String, u64>,
    counter: u64,
    current: Option<String>,
}

impl Picker {
    pub fn pick(&mut self, mut sessions: Vec<MediaInfo>) -> Option<MediaInfo> {
        sessions.retain(|s| !s.title.trim().is_empty());
        self.started.retain(|id, _| sessions.iter().any(|s| s.session == *id && s.status == Status::Playing));
        // On the first pass several may already be playing; the backend lists the
        // system's preferred session first, so number them in reverse.
        for s in sessions.iter().rev().filter(|s| s.status == Status::Playing) {
            if !self.started.contains_key(&s.session) {
                self.counter += 1;
                self.started.insert(s.session.clone(), self.counter);
            }
        }
        let playing = sessions.iter().max_by_key(|s| self.started.get(&s.session).copied().unwrap_or(0));
        let chosen = match playing {
            Some(s) if self.started.contains_key(&s.session) => Some(s),
            _ => sessions
                .iter()
                .find(|s| Some(&s.session) == self.current.as_ref())
                .or_else(|| sessions.iter().find(|s| s.status == Status::Paused)),
        };
        self.current = chosen.map(|s| s.session.clone());
        chosen.cloned()
    }
}

/// Handle to the detector thread.
pub struct MediaDetector {
    latest: Arc<Mutex<Option<MediaInfo>>>,
    wake: Sender<()>,
}

impl MediaDetector {
    pub fn spawn() -> Self {
        let latest = Arc::new(Mutex::new(None));
        let (wake, woken) = channel();
        let (out, tx) = (latest.clone(), wake.clone());
        std::thread::Builder::new()
            .name("media".into())
            .spawn(move || run(out, tx, woken))
            .expect("spawn media thread");
        Self { latest, wake }
    }

    pub fn latest(&self) -> Option<MediaInfo> {
        self.latest.lock().unwrap().clone()
    }

    /// Look again now instead of at the next poll.
    pub fn refresh(&self) {
        let _ = self.wake.send(());
    }
}

fn run(out: Arc<Mutex<Option<MediaInfo>>>, wake: Sender<()>, woken: Receiver<()>) {
    let mut backend = platform::Platform::new(wake);
    let mut picker = Picker::default();
    loop {
        let picked = picker.pick(backend.sessions());
        *out.lock().unwrap() = picked;
        match woken.recv_timeout(POLL) {
            // Players fire events in bursts; answer a burst once.
            Ok(()) => while woken.try_recv().is_ok() {},
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// One listing of all sessions, for `--doctor`.
pub fn list_sessions() -> Vec<MediaInfo> {
    platform::Platform::new(channel().0).sessions()
}

/// Friendly name for an application id, plus whether its metadata can be trusted.
pub(crate) fn app_name(id: &str) -> (String, bool) {
    let l = id.to_lowercase();
    const APPS: &[(&str, &str, bool)] = &[
        ("spotify", "Spotify", true),
        ("applemusic", "Apple Music", true),
        ("com.apple.music", "Apple Music", true),
        ("itunes", "iTunes", true),
        ("tidal", "TIDAL", true),
        ("deezer", "Deezer", true),
        ("qobuz", "Qobuz", true),
        ("amazonmusic", "Amazon Music", true),
        ("amazon music", "Amazon Music", true),
        ("ytmdesktop", "YouTube Music", true),
        ("youtube-music", "YouTube Music", true),
        ("youtube music", "YouTube Music", true),
        ("vlc", "VLC", false),
        ("foobar2000", "foobar2000", false),
        ("musicbee", "MusicBee", false),
        ("aimp", "AIMP", false),
        ("winamp", "Winamp", false),
        ("mpc-hc", "MPC-HC", false),
        ("mpc-be", "MPC-BE", false),
        ("mpv", "mpv", false),
        ("zunemusic", "Media Player", false),
        ("quicktime", "QuickTime", false),
        ("chrome", "Chrome", false),
        ("chromium", "Chromium", false),
        ("msedge", "Edge", false),
        ("edgemac", "Edge", false),
        ("microsoftedge", "Edge", false),
        ("308046b0af4a39cb", "Firefox", false),
        ("firefox", "Firefox", false),
        ("brave", "Brave", false),
        ("opera", "Opera", false),
        ("vivaldi", "Vivaldi", false),
        ("zen", "Zen", false),
        ("thebrowser", "Arc", false),
        ("safari", "Safari", false),
        ("webkit", "Safari", false),
    ];
    for (needle, name, trusted) in APPS {
        if l.contains(needle) {
            return ((*name).into(), *trusted);
        }
    }
    // "Vendor.App_hash!App" / "app.exe" / "org.mpris.MediaPlayer2.app"
    let tail = id.rsplit(['!', '\\', '/']).next().unwrap_or(id);
    let tail = tail.strip_suffix(".exe").unwrap_or(tail);
    let tail = tail.rsplit('.').next().unwrap_or(tail);
    (if tail.is_empty() { "Unknown app".into() } else { tail.to_owned() }, false)
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
pub(crate) fn is_browser(name: &str) -> bool {
    matches!(name, "Chrome" | "Chromium" | "Edge" | "Firefox" | "Brave" | "Opera" | "Vivaldi" | "Zen" | "Arc" | "Safari")
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
/// Name of the site a browser is playing, judged from a URL or window title.
pub(crate) fn site_name(text: &str) -> Option<&'static str> {
    let l = text.to_lowercase();
    [
        ("music.youtube.", "YouTube Music"),
        ("youtube music", "YouTube Music"),
        ("youtube.", "YouTube"),
        ("youtu.be", "YouTube"),
        ("youtube", "YouTube"),
        ("spotify", "Spotify Web"),
        ("soundcloud", "SoundCloud"),
        ("bandcamp", "Bandcamp"),
        ("music.apple.", "Apple Music Web"),
        ("tidal", "TIDAL Web"),
        ("deezer", "Deezer Web"),
        ("jiosaavn", "JioSaavn"),
        ("gaana", "Gaana"),
        ("twitch", "Twitch"),
    ]
    .iter()
    .find(|(n, _)| l.contains(n))
    .map(|(_, s)| *s)
}

/// Sites that fill in real artist and title fields.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub(crate) fn site_is_trusted(site: &str) -> bool {
    !matches!(site, "YouTube" | "SoundCloud" | "Twitch")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(id: &str, status: Status) -> MediaInfo {
        MediaInfo { title: format!("{id} song"), status, ..MediaInfo::new(id, id) }
    }
    fn pick(p: &mut Picker, v: Vec<MediaInfo>) -> String {
        p.pick(v).map(|s| s.session).unwrap_or_default()
    }

    #[test]
    fn follows_the_app_that_started_last() {
        use Status::*;
        let mut p = Picker::default();
        assert_eq!(pick(&mut p, vec![s("spotify", Playing), s("chrome", Paused)]), "spotify");
        assert_eq!(pick(&mut p, vec![s("spotify", Playing), s("chrome", Playing)]), "chrome");
        assert_eq!(pick(&mut p, vec![s("spotify", Playing), s("chrome", Playing)]), "chrome");
        assert_eq!(pick(&mut p, vec![s("spotify", Playing), s("chrome", Paused)]), "spotify");
        assert_eq!(pick(&mut p, vec![s("spotify", Paused), s("chrome", Paused)]), "spotify");
        assert_eq!(pick(&mut p, vec![s("chrome", Paused)]), "chrome");
        assert_eq!(pick(&mut p, vec![]), "");
    }

    #[test]
    fn system_preferred_session_wins_at_startup() {
        let mut p = Picker::default();
        assert_eq!(pick(&mut p, vec![s("a", Status::Playing), s("b", Status::Playing)]), "a");
    }

    #[test]
    fn names() {
        assert_eq!(app_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), ("Spotify".into(), true));
        assert_eq!(app_name("308046B0AF4A39CB").0, "Firefox");
        assert_eq!(app_name("cool-player.exe").0, "cool-player");
        assert_eq!(site_name("Song - YouTube - Google Chrome"), Some("YouTube"));
        assert_eq!(site_name("Song - YouTube Music"), Some("YouTube Music"));
        assert_eq!(site_name("Some page"), None);
    }
}

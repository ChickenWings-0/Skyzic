//! macOS: `media-control` (works on 15.4+ through mediaremote-adapter), then
//! `nowplaying-cli` for older systems, then AppleScript for Spotify and Music.

use super::{Backend, MediaInfo, Status, app_name, stamp};
use serde_json::Value;
use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    sync::{Arc, Mutex, mpsc::Sender},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Spawning a process per poll is costly, so the fallbacks run at this pace.
const SLOW_POLL: Duration = Duration::from_millis(1000);

pub struct Platform {
    streamed: Arc<Mutex<Option<MediaInfo>>>,
    streaming: bool,
    has_nowplaying: bool,
    cached: Vec<MediaInfo>,
    polled: Option<Instant>,
}

impl Platform {
    pub fn new(wake: Sender<()>) -> Self {
        let streamed = Arc::new(Mutex::new(None));
        let streaming = start_stream(streamed.clone(), wake);
        if streaming {
            // Give the stream a moment to deliver the current track.
            std::thread::sleep(Duration::from_millis(400));
        }
        let has_nowplaying = !streaming && run("nowplaying-cli", &["get", "title"]).is_some();
        Self { streamed, streaming, has_nowplaying, cached: Vec::new(), polled: None }
    }
}

impl Backend for Platform {
    fn sessions(&mut self) -> Vec<MediaInfo> {
        if self.streaming {
            return self.streamed.lock().unwrap().clone().into_iter().collect();
        }
        if self.polled.is_none_or(|t| t.elapsed() >= SLOW_POLL) {
            self.polled = Some(Instant::now());
            self.cached = if self.has_nowplaying { nowplaying().into_iter().collect() } else { Vec::new() };
            if self.cached.is_empty() {
                self.cached = ["Spotify", "Music", "VLC"].iter().filter_map(|a| applescript(a)).collect();
            }
        }
        self.cached.clone()
    }
}

fn start_stream(out: Arc<Mutex<Option<MediaInfo>>>, wake: Sender<()>) -> bool {
    let child = Command::new("media-control")
        .args(["stream", "--no-diff", "--no-artwork", "--micros"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    let Some(stdout) = child.stdout.take() else { return false };
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
            *out.lock().unwrap() = parse_payload(&v["payload"]);
            if wake.send(()).is_err() {
                break;
            }
        }
        *out.lock().unwrap() = None;
        let _ = child.kill();
        let _ = child.wait();
    });
    true
}

fn parse_payload(p: &Value) -> Option<MediaInfo> {
    let s = |k: &str| p[k].as_str().unwrap_or_default().to_owned();
    let title = s("title");
    if title.is_empty() {
        return None;
    }
    let bundle = s("bundleIdentifier");
    let parent = s("parentApplicationBundleIdentifier");
    let (name, trusted) = app_name(if parent.is_empty() { &bundle } else { &parent });
    let mut m = MediaInfo::new(bundle, name);
    m.trusted = trusted;
    m.title = title;
    m.artist = s("artist");
    m.album = s("album");
    m.genre = s("genre");
    m.status = if p["playing"].as_bool() == Some(true) { Status::Playing } else { Status::Paused };
    m.rate = p["playbackRate"].as_f64().filter(|r| *r > 0.0).unwrap_or(1.0);
    m.duration = p["durationMicros"].as_f64().map(|d| d / 1e6).filter(|d| *d > 0.0);
    m.position = p["elapsedTimeMicros"].as_f64().map(|e| e / 1e6);
    if let Some(ts) = p["timestampEpochMicros"].as_f64() {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64();
        let age = (now - ts / 1e6).clamp(0.0, 86_400.0);
        m.at = Instant::now().checked_sub(Duration::from_secs_f64(age)).unwrap_or_else(Instant::now);
        m.stamp = stamp((ts as i64, p["elapsedTimeMicros"].as_i64()));
    }
    Some(m)
}

fn nowplaying() -> Option<MediaInfo> {
    let out = run("nowplaying-cli", &["get", "title", "artist", "album", "duration", "elapsedTime", "playbackRate"])?;
    let mut lines = out.lines().map(|l| if l.trim() == "null" { "" } else { l.trim() });
    let mut next = || lines.next().unwrap_or_default().to_owned();
    let (title, artist, album, duration, elapsed, rate) = (next(), next(), next(), next(), next(), next());
    if title.is_empty() {
        return None;
    }
    let mut m = MediaInfo::new("nowplaying", "Now Playing");
    m.title = title;
    m.artist = artist;
    m.album = album;
    m.duration = duration.parse().ok().filter(|d| *d > 0.0);
    m.position = elapsed.parse().ok();
    // This tool reports the last known elapsed time, not the live one, so only a
    // changed value counts as a new timeline.
    m.stamp = stamp(&elapsed);
    let rate: f64 = rate.parse().unwrap_or(0.0);
    m.status = if rate > 0.0 { Status::Playing } else { Status::Paused };
    m.rate = if rate > 0.0 { rate } else { 1.0 };
    Some(m)
}

fn applescript(app: &str) -> Option<MediaInfo> {
    let body = if app == "VLC" {
        r#"set o to (playing as text) & linefeed & (name of current item) & linefeed & "" & linefeed & "" & linefeed & (duration of current item as text) & linefeed & (current time as text)"#
    } else {
        r#"set o to (player state as text) & linefeed & (name of current track) & linefeed & (artist of current track) & linefeed & (album of current track) & linefeed & (duration of current track as text) & linefeed & (player position as text)"#
    };
    // The outer check keeps the script from launching an app that is closed.
    let script = format!(
        "if application \"{app}\" is running then\ntell application \"{app}\"\ntry\n{body}\nreturn o\nend try\nend tell\nend if"
    );
    let out = run("osascript", &["-e", &script])?;
    let l: Vec<&str> = out.lines().map(str::trim).collect();
    if l.len() < 6 || l[1].is_empty() {
        return None;
    }
    let num = |s: &str| s.replace(',', ".").parse::<f64>().ok();
    let mut m = MediaInfo::new(app, if app == "Music" { "Apple Music" } else { app });
    m.trusted = app != "VLC";
    m.status = if matches!(l[0], "playing" | "true") { Status::Playing } else { Status::Paused };
    m.title = l[1].to_owned();
    m.artist = l[2].to_owned();
    m.album = l[3].to_owned();
    // Spotify reports milliseconds, the others seconds.
    m.duration = num(l[4]).map(|d| if app == "Spotify" { d / 1000.0 } else { d }).filter(|d| *d > 0.0);
    m.position = num(l[5]);
    m.stamp = stamp(l[5]);
    Some(m)
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

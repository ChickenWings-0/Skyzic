//! Windows: System Media Transport Controls, plus window titles for players
//! that never register with it (VLC 3, mpv, MPC-HC, Winamp).

use super::{Backend, MediaInfo, Status, app_name, is_browser, site_is_trusted, site_name, stamp};
use std::{
    collections::HashMap,
    sync::mpsc::Sender,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows::{
    Foundation::TypedEventHandler,
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as WinStatus,
    },
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        System::{
            Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW},
            WinRT::{RO_INIT_MULTITHREADED, RoInitialize},
        },
        UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible},
    },
    core::{BOOL, PWSTR},
};

/// Seconds between 1601-01-01 (FILETIME) and 1970-01-01 (Unix).
const FILETIME_UNIX_OFFSET: f64 = 11_644_473_600.0;
const WINDOW_SCAN: Duration = Duration::from_millis(1000);

/// Players whose window title names the file, and the suffix they append.
const TITLE_PLAYERS: &[(&str, &str)] = &[
    ("vlc.exe", "VLC"),
    ("mpv.exe", "mpv"),
    ("mpvnet.exe", "mpv"),
    ("mpc-hc64.exe", "MPC-HC"),
    ("mpc-hc.exe", "MPC-HC"),
    ("mpc-be64.exe", "MPC-BE"),
    ("winamp.exe", "Winamp"),
    ("potplayermini64.exe", "PotPlayer"),
    ("smplayer.exe", "SMPlayer"),
];

pub struct Platform {
    manager: Option<Manager>,
    wake: Sender<()>,
    /// Sessions we already listen to. Holding the object keeps its events alive.
    hooked: HashMap<String, Session>,
    windows: Vec<(String, String)>,
    exe_names: HashMap<u32, String>,
    scanned: Option<Instant>,
    /// Site found for a browser track. A background tab drops out of the window
    /// title, so remember the answer for as long as the track lasts.
    sites: HashMap<String, (String, &'static str)>,
}

impl Platform {
    pub fn new(wake: Sender<()>) -> Self {
        // Fails harmlessly if this thread is already initialised.
        let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
        let mut p = Self {
            manager: None,
            wake,
            hooked: HashMap::new(),
            windows: Vec::new(),
            exe_names: HashMap::new(),
            scanned: None,
            sites: HashMap::new(),
        };
        p.connect();
        p
    }

    fn connect(&mut self) {
        let Ok(m) = Manager::RequestAsync().and_then(|op| op.join()) else { return };
        let (a, b) = (self.wake.clone(), self.wake.clone());
        let _ = m.SessionsChanged(&TypedEventHandler::new(move |_, _| {
            let _ = a.send(());
            Ok(())
        }));
        let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
            let _ = b.send(());
            Ok(())
        }));
        self.manager = Some(m);
    }

    fn hook(&mut self, id: &str, s: &Session) {
        if self.hooked.get(id).is_some_and(|old| old == s) {
            return;
        }
        let (a, b, c) = (self.wake.clone(), self.wake.clone(), self.wake.clone());
        let _ = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
            let _ = a.send(());
            Ok(())
        }));
        let _ = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            let _ = b.send(());
            Ok(())
        }));
        let _ = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
            let _ = c.send(());
            Ok(())
        }));
        self.hooked.insert(id.to_owned(), s.clone());
    }

    fn scan_windows(&mut self) {
        if self.scanned.is_some_and(|t| t.elapsed() < WINDOW_SCAN) {
            return;
        }
        self.scanned = Some(Instant::now());
        let mut found: Vec<(u32, String)> = Vec::new();
        unsafe extern "system" fn each(hwnd: HWND, param: LPARAM) -> BOOL {
            unsafe {
                let found = &mut *(param.0 as *mut Vec<(u32, String)>);
                if IsWindowVisible(hwnd).as_bool() {
                    let mut buf = [0u16; 512];
                    let n = GetWindowTextW(hwnd, &mut buf);
                    if n > 0 {
                        let mut pid = 0;
                        GetWindowThreadProcessId(hwnd, Some(&mut pid));
                        found.push((pid, String::from_utf16_lossy(&buf[..n as usize])));
                    }
                }
                true.into()
            }
        }
        unsafe {
            let _ = EnumWindows(Some(each), LPARAM(&mut found as *mut _ as isize));
        }
        self.exe_names.retain(|pid, _| found.iter().any(|(p, _)| p == pid));
        self.windows = found
            .into_iter()
            .map(|(pid, title)| {
                let exe = self.exe_names.entry(pid).or_insert_with(|| exe_name(pid).unwrap_or_default());
                (exe.clone(), title)
            })
            .collect();
    }

    fn read(&mut self, id: &str, s: &Session) -> windows::core::Result<MediaInfo> {
        let (name, trusted) = app_name(id);
        let props = s.TryGetMediaPropertiesAsync()?.join()?;
        let info = s.GetPlaybackInfo()?;
        let mut m = MediaInfo::new(id, name);
        m.trusted = trusted;
        m.title = props.Title()?.to_string_lossy();
        m.artist = props.Artist()?.to_string_lossy();
        if m.artist.trim().is_empty() {
            m.artist = props.AlbumArtist()?.to_string_lossy();
        }
        m.album = props.AlbumTitle()?.to_string_lossy();
        if let Ok(genres) = props.Genres() {
            m.genre = genres.into_iter().map(|g| g.to_string_lossy()).collect::<Vec<_>>().join(", ");
        }
        m.status = match info.PlaybackStatus()? {
            WinStatus::Playing => Status::Playing,
            // "Changing" shows up between tracks; treating it as a pause avoids
            // jumping to another app for an instant.
            WinStatus::Paused | WinStatus::Changing | WinStatus::Opened => Status::Paused,
            _ => Status::Stopped,
        };
        m.rate = info.PlaybackRate().and_then(|r| r.Value()).ok().filter(|r| *r > 0.0).unwrap_or(1.0);

        if let Ok(t) = s.GetTimelineProperties() {
            let secs = |d: i64| d as f64 / 1e7;
            let (pos, start, end) = (t.Position()?.duration, t.StartTime()?.duration, t.EndTime()?.duration);
            let updated = t.LastUpdatedTime()?.universal_time;
            if end > start {
                m.duration = Some(secs(end - start));
            }
            // Players without a timeline leave the update time at its epoch.
            let updated_unix = secs(updated) - FILETIME_UNIX_OFFSET;
            if updated_unix > 0.0 {
                let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64();
                let age = (now - updated_unix).clamp(0.0, 86_400.0);
                m.position = Some(secs(pos - start).max(0.0));
                m.at = Instant::now().checked_sub(Duration::from_secs_f64(age)).unwrap_or_else(Instant::now);
                m.stamp = stamp((updated, pos));
            }
        }
        if is_browser(&m.source) {
            self.label_site(&mut m);
        }
        Ok(m)
    }

    fn label_site(&mut self, m: &mut MediaInfo) {
        let key = m.track_key();
        let known = self.sites.get(&m.session).filter(|(k, _)| *k == key).map(|(_, s)| *s);
        let site = known.or_else(|| {
            let title = m.title.trim();
            self.windows
                .iter()
                .find(|(_, w)| w.contains(title) && title.len() > 1)
                .and_then(|(_, w)| site_name(&w.replacen(title, "", 1)))
        });
        if let Some(site) = site {
            self.sites.insert(m.session.clone(), (key, site));
            m.source = format!("{site} ({})", m.source);
            m.trusted = site_is_trusted(site);
        }
    }

    fn title_players(&self, sessions: &[MediaInfo]) -> Vec<MediaInfo> {
        let mut out: Vec<MediaInfo> = Vec::new();
        for (exe, title) in &self.windows {
            let Some((_, name)) = TITLE_PLAYERS.iter().find(|(e, _)| e.eq_ignore_ascii_case(exe)) else { continue };
            if sessions.iter().chain(&out).any(|s| s.source == *name) {
                continue;
            }
            if let Some(track) = track_from_window_title(title, name) {
                let mut m = MediaInfo::new(format!("window:{exe}"), *name);
                m.title = track;
                m.status = Status::Playing;
                m.inferred = true;
                out.push(m);
            }
        }
        out
    }
}

impl Backend for Platform {
    fn sessions(&mut self) -> Vec<MediaInfo> {
        self.scan_windows();
        if self.manager.is_none() {
            self.connect();
        }
        let mut out = Vec::new();
        if let Some(manager) = self.manager.clone() {
            let current = manager.GetCurrentSession().and_then(|s| s.SourceAppUserModelId()).ok();
            let list: Vec<Session> = match manager.GetSessions() {
                Ok(v) => v.into_iter().collect(),
                Err(_) => {
                    self.manager = None;
                    Vec::new()
                }
            };
            let mut seen: HashMap<String, usize> = HashMap::new();
            for s in list {
                let Ok(app) = s.SourceAppUserModelId() else { continue };
                // One app can own several sessions (browser profiles).
                let name = app.to_string_lossy();
                let n = seen.entry(name.clone()).or_insert(0);
                let id = if *n == 0 { name } else { format!("{name}#{n}") };
                *n += 1;
                self.hook(&id, &s);
                if let Ok(m) = self.read(&id, &s) {
                    if Some(&app) == current.as_ref() { out.insert(0, m) } else { out.push(m) }
                }
            }
            self.hooked.retain(|id, _| out.iter().any(|m| m.session == *id));
        }
        let extra = self.title_players(&out);
        out.extend(extra);
        out
    }
}

fn exe_name(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        ok.ok()?;
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().map(str::to_owned)
    }
}

/// "Artist - Song - VLC media player" -> "Artist - Song". `None` while idle.
fn track_from_window_title(title: &str, player: &str) -> Option<String> {
    let title = title.trim();
    let is_player = |s: &str| s.trim().to_lowercase().starts_with(&player.to_lowercase());
    match title.rsplit_once(" - ") {
        Some((track, tail)) if is_player(tail) => Some(track.trim().to_owned()),
        _ if is_player(title) => None,
        // MPC-HC shows just the file name; require something file-like.
        _ => title.contains('.').then(|| title.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_titles() {
        let f = |t| track_from_window_title(t, "VLC");
        assert_eq!(f("Daft Punk - Aerodynamic - VLC media player").as_deref(), Some("Daft Punk - Aerodynamic"));
        assert_eq!(f("song.mp3 - VLC media player").as_deref(), Some("song.mp3"));
        assert_eq!(f("VLC media player"), None);
        assert_eq!(f("Preferences"), None);
        assert_eq!(track_from_window_title("clip.mkv", "MPC-HC").as_deref(), Some("clip.mkv"));
    }
}

//! Linux: MPRIS players on the D-Bus session bus.

use super::{Backend, MediaInfo, Status, app_name, is_browser, site_is_trusted, site_name, stamp};
use std::{collections::HashMap, sync::mpsc::Sender, time::Instant};
use zbus::{
    MatchRule,
    blocking::{Connection, MessageIterator, Proxy, fdo::DBusProxy},
    message::Type,
    zvariant::{OwnedValue, Value},
};

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";

pub struct Platform {
    conn: Option<Connection>,
    wake: Sender<()>,
}

impl Platform {
    pub fn new(wake: Sender<()>) -> Self {
        let mut p = Self { conn: None, wake };
        p.connect();
        p
    }

    fn connect(&mut self) {
        let Ok(conn) = Connection::session() else { return };
        // PropertiesChanged (track, status) and Seeked both come from this path.
        // The subscription gets its own connection so it never blocks polling.
        if let Ok(events) = Connection::session() {
            let wake = self.wake.clone();
            std::thread::spawn(move || {
                let Ok(rule) = MatchRule::builder().msg_type(Type::Signal).path(PATH).map(|b| b.build()) else { return };
                let Ok(iter) = MessageIterator::for_match_rule(rule, &events, Some(64)) else { return };
                for _ in iter {
                    if wake.send(()).is_err() {
                        return;
                    }
                }
            });
        }
        self.conn = Some(conn);
    }
}

impl Backend for Platform {
    fn sessions(&mut self) -> Vec<MediaInfo> {
        if self.conn.is_none() {
            self.connect();
        }
        let Some(conn) = &self.conn else { return Vec::new() };
        let Ok(names) = DBusProxy::new(conn).and_then(|p| p.list_names().map_err(Into::into)) else {
            self.conn = None;
            return Vec::new();
        };
        names
            .iter()
            .map(|n| n.as_str())
            // playerctld mirrors another player and would show up twice.
            .filter(|n| n.starts_with(PREFIX) && !n.ends_with(".playerctld"))
            .filter_map(|n| read(conn, n).ok())
            .collect()
    }
}

fn read(conn: &Connection, bus: &str) -> zbus::Result<MediaInfo> {
    let props = Proxy::new(conn, bus, PATH, "org.freedesktop.DBus.Properties")?;
    let all: HashMap<String, OwnedValue> = props.call("GetAll", &("org.mpris.MediaPlayer2.Player",))?;
    let at = Instant::now();

    let id = bus.trim_start_matches(PREFIX);
    let (name, trusted) = app_name(id);
    let mut m = MediaInfo::new(id, name);
    m.trusted = trusted;
    m.at = at;
    m.status = match all.get("PlaybackStatus").and_then(|v| text(v)).as_deref() {
        Some("Playing") => Status::Playing,
        Some("Paused") => Status::Paused,
        _ => Status::Stopped,
    };
    m.rate = all.get("Rate").and_then(|v| f64::try_from(&**v).ok()).filter(|r| *r > 0.0).unwrap_or(1.0);
    if let Some(p) = all.get("Position").and_then(|v| number(v)) {
        m.position = Some(p / 1e6);
        m.stamp = stamp(p as i64);
    }
    let mut url = String::new();
    if let Some(Value::Dict(meta)) = all.get("Metadata").map(|v| &**v) {
        for (k, v) in meta.iter() {
            let Value::Str(k) = k else { continue };
            match k.as_str() {
                "xesam:title" => m.title = text(v).unwrap_or_default(),
                "xesam:artist" => m.artist = text(v).unwrap_or_default(),
                "xesam:album" => m.album = text(v).unwrap_or_default(),
                "xesam:genre" => m.genre = text(v).unwrap_or_default(),
                "xesam:url" => url = text(v).unwrap_or_default(),
                "mpris:length" => m.duration = number(v).map(|l| l / 1e6).filter(|l| *l > 0.0),
                _ => {}
            }
        }
    }
    if m.title.is_empty() {
        // Players without tags still expose the file they are playing.
        m.title = url.rsplit('/').next().unwrap_or_default().replace("%20", " ");
    }
    if is_browser(&m.source) {
        if let Some(site) = site_name(&url) {
            m.trusted = site_is_trusted(site);
            m.source = format!("{site} ({})", m.source);
        }
    }
    Ok(m)
}

/// A string, or a list of strings joined with commas.
fn text(v: &Value) -> Option<String> {
    match v {
        Value::Str(s) => Some(s.to_string()),
        Value::Value(inner) => text(inner),
        Value::Array(a) => Some(a.iter().filter_map(text).collect::<Vec<_>>().join(", ")),
        _ => None,
    }
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::I64(n) => Some(*n as f64),
        Value::U64(n) => Some(*n as f64),
        Value::I32(n) => Some(*n as f64),
        Value::U32(n) => Some(*n as f64),
        Value::F64(n) => Some(*n),
        Value::Value(inner) => number(inner),
        _ => None,
    }
}

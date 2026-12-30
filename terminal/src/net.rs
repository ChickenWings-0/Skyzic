//! HTTP client and the on-disk per-track cache.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    path::PathBuf,
    sync::OnceLock,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

const USER_AGENT: &str = concat!("beatscope/", env!("CARGO_PKG_VERSION"));

pub fn agent() -> &'static Agent {
    static AGENT: OnceLock<Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        let tls = if cfg!(target_os = "linux") {
            TlsConfig::builder().provider(TlsProvider::Rustls).root_certs(RootCerts::WebPki).build()
        } else {
            TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build()
        };
        Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(Duration::from_secs(30)))
            .user_agent(USER_AGENT)
            .build()
            .into()
    })
}

/// GET JSON. `Ok(None)` means the server answered "not found".
pub fn get_json<T: DeserializeOwned>(url: &str, params: &[(&str, &str)]) -> Result<Option<T>> {
    get_json_within(url, params, Duration::from_secs(30), 2)
}

pub fn get_json_within<T: DeserializeOwned>(
    url: &str,
    params: &[(&str, &str)],
    timeout: Duration,
    attempts: u32,
) -> Result<Option<T>> {
    let mut last = None;
    for attempt in 0..attempts {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(800));
        }
        let mut req = agent().get(url).config().timeout_global(Some(timeout)).build();
        for (k, v) in params {
            req = req.query(k, v);
        }
        match req.call() {
            Ok(mut res) => {
                let body = res.body_mut().read_to_string().context("read response")?;
                return Ok(Some(serde_json::from_str(&body).context("parse response")?));
            }
            Err(ureq::Error::StatusCode(404)) => return Ok(None),
            Err(ureq::Error::StatusCode(c)) if c < 500 && c != 429 => bail!("HTTP {c}"),
            Err(e) => last = Some(e),
        }
    }
    Err(last.map(Into::into).unwrap_or_else(|| anyhow::anyhow!("request failed")))
}

/// Everything remembered about one track.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub lyrics: Option<crate::lyrics::Lyrics>,
    /// Unix time of the last lookup that found no lyrics.
    pub lyrics_missing: Option<u64>,
    pub genre: Option<crate::genre::GenreInfo>,
    /// Unix time of the last search for word times.
    pub words_sought: Option<u64>,
    /// Where the singer was heard; belongs to `lyrics`.
    pub heard: Option<crate::listen::Heard>,
    pub offset: f64,
}

/// How long to go without word times before asking again.
const WORDS_TTL: u64 = 14 * 24 * 3600;
/// How long "no lyrics found" is believed before asking again.
const MISSING_TTL: u64 = 24 * 3600;

impl Entry {
    pub fn lyrics_known_missing(&self) -> bool {
        self.lyrics_missing.is_some_and(|t| unix_now().saturating_sub(t) < MISSING_TTL)
    }

    /// Whether to look for a version of the lyrics with word times.
    pub fn wants_words(&self) -> bool {
        self.lyrics.as_ref().is_some_and(|l| !l.word_synced && !l.lines.is_empty())
            && self.words_sought.is_none_or(|t| unix_now().saturating_sub(t) >= WORDS_TTL)
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

#[derive(Clone, Debug)]
pub struct Cache {
    dir: Option<PathBuf>,
}

impl Cache {
    pub fn open() -> Self {
        let dir = dirs::cache_dir().map(|d| d.join("beatscope").join("tracks"));
        let dir = dir.filter(|d| std::fs::create_dir_all(d).is_ok());
        Self { dir }
    }

    /// Keeps nothing, for the demo and tests.
    pub fn disabled() -> Self {
        Self { dir: None }
    }

    pub fn dir(&self) -> Option<&PathBuf> {
        self.dir.as_ref()
    }

    fn path(&self, key: &str) -> Option<PathBuf> {
        // FNV-1a: stable across runs and Rust versions, unlike DefaultHasher.
        let h = key.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        Some(self.dir.as_ref()?.join(format!("{h:016x}.json")))
    }

    pub fn load(&self, key: &str) -> Entry {
        self.path(key)
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Read, change and write back one entry. Writes go through a temporary file
    /// so a crash cannot leave half an entry behind.
    pub fn update(&self, key: &str, change: impl FnOnce(&mut Entry)) {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let Some(path) = self.path(key) else { return };
        let _guard = LOCK.lock().unwrap();
        let mut e = self.load(key);
        change(&mut e);
        if let Ok(json) = serde_json::to_vec(&e) {
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }
}

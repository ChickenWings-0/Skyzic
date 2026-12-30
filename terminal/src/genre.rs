//! Picks a visual scene for a track: online genre lookup first, then a guess
//! from the sound itself.

use crate::{
    beat_detector::Features,
    metadata_cleaner::{Query, base_title, coverage, similarity},
    net,
    scenes::SceneKind,
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenreInfo {
    pub scene: SceneKind,
    pub label: String,
    /// Where the answer came from, shown in the HUD.
    pub source: String,
}

/// Keyword table, checked in order: specific styles before broad ones.
const RULES: &[(SceneKind, &[&str])] = &[
    (SceneKind::Lofi, &["lo fi", "lofi", "chillhop", "chillout", "slowed reverb", "sleep", "study beats", "ambient", "downtempo"]),
    (SceneKind::Edm, &["phonk", "techno", "dubstep", "trance", "drum bass", "drum n bass", "dnb", "hardstyle", "house", "edm", "future bass", "psytrance", "garage", "breakbeat", "rave", "eurodance", "big room"]),
    (SceneKind::Synthwave, &["synthwave", "retrowave", "vaporwave", "outrun", "synthpop", "synth pop", "electropop", "city pop", "k pop", "j pop", "new wave"]),
    (SceneKind::HipHop, &["hip hop", "rap", "trap", "drill", "grime", "boom bap", "r b", "rnb", "soul", "reggaeton", "urbano"]),
    (SceneKind::Classical, &["classical", "orchestral", "orchestra", "opera", "baroque", "chamber", "symphony", "piano", "acoustic", "folk", "singer songwriter", "soundtrack", "score", "carnatic", "hindustani", "ghazal", "ghazals", "qawwali", "sufi", "devotional", "bhajan", "kirtan", "country", "bluegrass"]),
    (SceneKind::Rock, &["metal", "rock", "punk", "grunge", "hardcore", "metalcore", "emo", "alternative", "shoegaze", "djent", "thrash"]),
    (SceneKind::Lofi, &["jazz", "bossa nova", "blues", "chill", "new age", "lounge", "easy listening", "trip hop"]),
    (SceneKind::Edm, &["electronic", "electronica", "electro", "dance", "club"]),
    (SceneKind::Synthwave, &["pop", "disco", "funk", "bollywood", "indian", "latin", "latino", "salsa", "samba", "cumbia", "bachata", "merengue", "afrobeats", "afrobeat", "afropop", "amapiano", "reggae", "ska", "soca", "calypso", "world", "worldwide", "bhangra", "dancehall", "anime", "punjabi", "tollywood", "kollywood"]),
];

pub fn scene_for(genre: &str) -> Option<SceneKind> {
    RULES.iter().find(|(_, keys)| names(genre, keys)).map(|(s, _)| *s)
}

/// Whether a genre label contains one of `keys` as whole words.
pub fn names(genre: &str, keys: &[&str]) -> bool {
    let words: String = genre.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let hay = format!(" {words} ");
    keys.iter().any(|k| hay.contains(&format!(" {k} ")))
}

/// Titles often name the style outright: "sad lofi mix", "BRAZILIAN PHONK".
/// Only unambiguous words count, since "House" or "Rock" can be a song title.
fn scene_from_title(raw: &str) -> Option<GenreInfo> {
    const TELLING: &[(&str, &str)] = &[
        ("lofi", "Lo-Fi"), ("lo-fi", "Lo-Fi"), ("lo fi", "Lo-Fi"), ("slowed + reverb", "Lo-Fi"), ("slowed & reverb", "Lo-Fi"),
        ("phonk", "Phonk"), ("dubstep", "Dubstep"), ("synthwave", "Synthwave"), ("retrowave", "Synthwave"),
        ("type beat", "Hip-Hop"), ("symphony", "Classical"), ("sonata", "Classical"), ("concerto", "Classical"), ("nocturne", "Classical"),
        ("bhangra", "Bhangra"), ("qawwali", "Qawwali"), ("bhajan", "Bhajan"),
    ];
    let l = raw.to_lowercase();
    let label = TELLING.iter().find(|(k, _)| l.contains(k))?.1;
    Some(GenreInfo { scene: scene_for(label)?, label: label.into(), source: "title".into() })
}

pub struct Request {
    pub queries: Vec<Query>,
    pub raw_title: String,
    pub context: String,
    /// Genre tag from the player, if it had one.
    pub tag: String,
    /// See [`Guess`].
    pub guess: Option<Guess>,
}

/// What is needed to work out the artist of a video whose uploader is not the
/// performer. Only used when nothing else matched.
#[derive(Clone, Copy, Debug)]
pub struct Guess {
    pub duration: Option<f64>,
    pub tempo_changed: bool,
}

struct Release {
    title: String,
    artist: String,
    genre: String,
    secs: Option<f64>,
}

/// The best-known song with this title, and its genre.
pub fn guess_original(title: &str, g: Guess) -> Result<Option<(Query, String)>> {
    let title = base_title(title);
    let params = [("term", title.as_str()), ("entity", "song"), ("limit", "100")];
    let v: Value = net::get_json("https://itunes.apple.com/search", &params)?.unwrap_or_default();
    let releases: Vec<Release> = v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            let s = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
            let secs = r["trackTimeMillis"].as_f64().map(|ms| ms / 1000.0);
            Release { title: s("trackName"), artist: s("artistName"), genre: s("primaryGenreName"), secs }
        })
        .collect();
    Ok(most_likely(&title, g, &releases)
        .map(|r| (Query { artist: Some(r.artist.clone()), title: base_title(&r.title) }, r.genre.clone())))
}

/// Search rank alone puts covers and remixes first now and then. The original also
/// tends to be on several releases, so add up rank scores per artist.
fn most_likely<'a>(title: &str, g: Guess, releases: &'a [Release]) -> Option<&'a Release> {
    // Many songs share a short title, so those also need a matching length.
    let distinctive = crate::metadata_cleaner::tokens(title).len() >= 3 || g.tempo_changed;
    let mut totals: Vec<(f32, &Release)> = Vec::new();
    for (rank, r) in releases.iter().enumerate() {
        let base = base_title(&r.title);
        let same_length = matches!((r.secs, g.duration), (Some(a), Some(b)) if (a - b).abs() < 4.0);
        if similarity(&base, title) < 0.95 || !(distinctive || same_length) {
            continue;
        }
        let mut score = 1.0 / (2.0 + rank as f32);
        if base != r.title {
            score *= 0.5; // "(Remix)", "(Live)", "(Country Version)"
        }
        if same_length {
            score *= 2.0;
        }
        match totals.iter_mut().find(|t| t.1.artist == r.artist) {
            Some(t) => t.0 += score,
            None => totals.push((score, r)),
        }
    }
    totals.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
}

/// Ok(None): every service answered and none knew the track.
pub fn lookup(req: &Request) -> Result<Option<GenreInfo>> {
    if let Some(scene) = scene_for(&req.tag) {
        return Ok(Some(GenreInfo { scene, label: req.tag.clone(), source: "player".into() }));
    }
    if let Some(g) = scene_from_title(&req.raw_title) {
        return Ok(Some(g));
    }
    let mut error = None;
    type Source = fn(&Request) -> Result<Option<GenreInfo>>;
    let sources: [Source; 3] = [lastfm, itunes, musicbrainz];
    for source in sources {
        match source(req) {
            Ok(Some(g)) => return Ok(Some(g)),
            Ok(None) => {}
            Err(e) => error = Some(e),
        }
    }
    if let (Some(g), Some(q)) = (req.guess, req.queries.last()) {
        match guess_original(&q.title, g) {
            Ok(Some((_, name))) => {
                if let Some(scene) = scene_for(&name) {
                    return Ok(Some(GenreInfo { scene, label: name, source: "iTunes".into() }));
                }
            }
            Ok(None) => {}
            Err(e) => error = Some(e),
        }
    }
    error.map_or(Ok(None), Err)
}

fn itunes(req: &Request) -> Result<Option<GenreInfo>> {
    let mut failed = None;
    for q in req.queries.iter().take(3) {
        let term = format!("{} {}", q.artist.as_deref().unwrap_or(""), base_title(&q.title));
        let params = [("term", term.trim()), ("entity", "song"), ("limit", "8")];
        let v: Value = match net::get_json("https://itunes.apple.com/search", &params) {
            Ok(v) => v.unwrap_or_default(),
            Err(e) => {
                failed = Some(e);
                continue;
            }
        };
        for r in v["results"].as_array().into_iter().flatten() {
            let s = |k: &str| r[k].as_str().unwrap_or_default();
            let title_ok = similarity(&base_title(s("trackName")), &base_title(&q.title)) >= 0.6;
            let artist = s("artistName");
            let artist_ok = coverage(artist, &req.context) >= 0.5 || q.artist.as_deref().is_some_and(|a| coverage(a, artist) >= 0.6);
            if title_ok && artist_ok
                && let Some(scene) = scene_for(s("primaryGenreName")) {
                    return Ok(Some(GenreInfo { scene, label: s("primaryGenreName").into(), source: "iTunes".into() }));
                }
        }
    }
    failed.map_or(Ok(None), Err)
}

/// Artist tags: recordings are rarely tagged, artists nearly always are.
fn musicbrainz(req: &Request) -> Result<Option<GenreInfo>> {
    // With an uploader for an artist this could find an unrelated act.
    if req.guess.is_some_and(|g| g.tempo_changed) {
        return Ok(None);
    }
    let Some(artist) = req.queries.iter().find_map(|q| q.artist.as_deref()) else { return Ok(None) };
    let query = format!("artist:\"{}\"", artist.replace(['"', '\\'], " "));
    let params = [("query", query.as_str()), ("fmt", "json"), ("limit", "3")];
    let v: Value = net::get_json("https://musicbrainz.org/ws/2/artist", &params)?.unwrap_or_default();
    for a in v["artists"].as_array().into_iter().flatten() {
        if similarity(a["name"].as_str().unwrap_or_default(), artist) < 0.7 {
            continue;
        }
        let mut tags: Vec<(i64, &str)> = a["tags"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| Some((t["count"].as_i64()?, t["name"].as_str()?)))
            .collect();
        tags.sort_by_key(|t| -t.0);
        return Ok(from_tags(tags.iter().map(|t| t.1), "MusicBrainz"));
    }
    Ok(None)
}

/// Needs a free key in LASTFM_API_KEY; skipped without one.
fn lastfm(req: &Request) -> Result<Option<GenreInfo>> {
    let Some(key) = std::env::var("LASTFM_API_KEY").ok().filter(|k| !k.is_empty()) else { return Ok(None) };
    let Some(q) = req.queries.iter().find(|q| q.artist.is_some()) else { return Ok(None) };
    let params = [
        ("method", "track.gettoptags"),
        ("artist", q.artist.as_deref().unwrap_or("")),
        ("track", &q.title),
        ("autocorrect", "1"),
        ("api_key", &key),
        ("format", "json"),
    ];
    let v: Value = net::get_json("https://ws.audioscrobbler.com/2.0/", &params)?.unwrap_or_default();
    let tags = v["toptags"]["tag"].as_array().into_iter().flatten().filter_map(|t| t["name"].as_str());
    Ok(from_tags(tags, "Last.fm"))
}

/// The scene most of the top tags agree on, with earlier tags counting more.
fn from_tags<'a>(tags: impl Iterator<Item = &'a str>, source: &str) -> Option<GenreInfo> {
    let mut votes: Vec<(SceneKind, f32, &str)> = Vec::new();
    for (i, tag) in tags.take(8).enumerate() {
        let Some(scene) = scene_for(tag) else { continue };
        let w = 1.0 / (1.0 + i as f32 * 0.5);
        match votes.iter_mut().find(|v| v.0 == scene) {
            Some(v) => v.1 += w,
            None => votes.push((scene, w, tag)),
        }
    }
    let (scene, _, tag) = votes.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let label = tag.split(' ').map(capitalize).collect::<Vec<_>>().join(" ");
    Some(GenreInfo { scene, label, source: source.into() })
}

fn capitalize(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// Best guess from sound alone. Every scene gets a score from the tempo, bass
/// weight, brightness and how often the drums hit.
pub fn classify(f: &Features) -> SceneKind {
    let near = |x: f32, target: f32, width: f32| (-((x - target) / width).powi(2)).exp();
    let bpm = f.bpm.unwrap_or(100.0);
    // Trap is often counted at half or double time.
    let tempo = |t: f32, w: f32| near(bpm, t, w).max(near(bpm * 2.0, t, w) * 0.7).max(near(bpm / 2.0, t, w) * 0.7);
    let (bass, bright, hits, noise) = (f.bass_ratio, f.brightness, f.onset_rate, f.flatness);
    let scores = [
        (SceneKind::Edm, 1.1 * near(bpm, 130.0, 16.0) + 0.9 * near(bass, 0.55, 0.22) + 0.7 * near(hits, 5.0, 2.5) + 0.5 * near(bright, 0.5, 0.2)),
        (SceneKind::HipHop, 0.8 * tempo(85.0, 16.0) + 1.3 * near(bass, 0.75, 0.2) + 0.5 * near(hits, 3.5, 2.0) + 0.5 * near(bright, 0.35, 0.18)),
        (SceneKind::Lofi, 0.6 * near(bpm, 78.0, 16.0) + 0.6 * near(bass, 0.45, 0.25) + 0.8 * near(hits, 1.8, 1.4) + 1.2 * near(bright, 0.15, 0.13)),
        (SceneKind::Rock, 0.5 * near(bpm, 135.0, 35.0) + 0.8 * near(bass, 0.28, 0.16) + 0.6 * near(hits, 5.0, 3.0) + 1.4 * near(noise, 0.55, 0.2)),
        (SceneKind::Synthwave, 0.9 * near(bpm, 112.0, 14.0) + 0.8 * near(bass, 0.42, 0.18) + 0.7 * near(hits, 3.8, 2.0) + 0.6 * near(bright, 0.4, 0.18)),
        (SceneKind::Classical, 1.3 * near(bass, 0.1, 0.15) + 1.2 * near(hits, 0.8, 1.2) + 0.6 * near(noise, 0.08, 0.15) + 0.2),
    ];
    scores.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genre_names() {
        for (name, want) in [
            ("Hip-Hop/Rap", SceneKind::HipHop),
            ("R&B/Soul", SceneKind::HipHop),
            ("Dance", SceneKind::Edm),
            ("Electronic", SceneKind::Edm),
            ("Brazilian Phonk", SceneKind::Edm),
            ("Drum & Bass", SceneKind::Edm),
            ("Alternative", SceneKind::Rock),
            ("Hard Rock", SceneKind::Rock),
            ("Jazz", SceneKind::Lofi),
            ("Pop", SceneKind::Synthwave),
            ("K-Pop", SceneKind::Synthwave),
            ("Bollywood", SceneKind::Synthwave),
            ("Singer/Songwriter", SceneKind::Classical),
            ("Classical", SceneKind::Classical),
            ("Qawwali", SceneKind::Classical),
            ("Bhangra", SceneKind::Synthwave),
        ] {
            assert_eq!(scene_for(name), Some(want), "{name}");
        }
        assert_eq!(scene_for("Therapy"), None);
        assert_eq!(scene_for(""), None);
    }

    #[test]
    fn original_beats_remixes_and_covers() {
        let r = |t: &str, a: &str, secs: f64| Release { title: t.into(), artist: a.into(), genre: "Pop".into(), secs: Some(secs) };
        let mut list = vec![r("Night Song (Remix)", "Star & Guest", 216.0), r("Night Song", "Cover Act", 214.0), r("Other", "Star", 100.0)];
        list.extend((0..8).map(|_| r("Night Song", "Star", 200.0)));
        let guess = |duration, tempo_changed| most_likely("Night Song", Guess { duration, tempo_changed }, &list).map(|r| r.artist.as_str());
        assert_eq!(guess(None, true), Some("Star"));
        assert_eq!(guess(Some(214.5), false), Some("Cover Act"), "length settles it for normal uploads");
        assert_eq!(guess(None, false), None, "a short title alone proves nothing");
    }

    #[test]
    fn tags_vote() {
        let g = from_tags(["seen live", "rock", "pop", "alternative rock"].into_iter(), "x").unwrap();
        assert_eq!(g.scene, SceneKind::Rock);
        assert!(from_tags(["seen live"].into_iter(), "x").is_none());
    }

    #[test]
    fn heuristics() {
        let f = |bpm, bass_ratio, brightness, onset_rate, flatness| Features { bpm: Some(bpm), bass_ratio, brightness, onset_rate, flatness };
        assert_eq!(classify(&f(128.0, 0.55, 0.5, 5.0, 0.3)), SceneKind::Edm);
        assert_eq!(classify(&f(80.0, 0.8, 0.3, 3.0, 0.2)), SceneKind::HipHop);
        assert_eq!(classify(&f(75.0, 0.4, 0.12, 1.5, 0.1)), SceneKind::Lofi);
        assert_eq!(classify(&f(150.0, 0.25, 0.55, 5.0, 0.6)), SceneKind::Rock);
        assert_eq!(classify(&f(90.0, 0.08, 0.3, 0.5, 0.05)), SceneKind::Classical);
    }
}

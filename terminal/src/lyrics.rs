//! Time-synced lyrics from LRCLIB, with word timing when it exists.

use crate::{
    genre::{Guess, guess_original},
    metadata_cleaner::{Query, base_title, coverage, is_tempo_edit, normalized, similarity},
    net,
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const API: &str = "https://lrclib.net/api";
/// A result scoring below this is assumed to be another song.
const MIN_SCORE: f32 = 0.55;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub start: f64,
    pub end: f64,
    /// Includes its trailing space, if any.
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub start: f64,
    /// When the singing ends, which may be well before the next line.
    pub end: f64,
    pub text: String,
    pub words: Vec<Word>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lyrics {
    pub lines: Vec<Line>,
    pub word_synced: bool,
    pub instrumental: bool,
    /// Database spelling, used to tidy up what a video title gave us.
    pub title: String,
    pub artist: String,
    pub duration: f64,
    /// Goes up when the times of a song change while it plays.
    #[serde(skip)]
    pub edition: u32,
}

/// Factor that maps lyric time onto a slowed or sped-up version of the song.
pub fn stretch(lyrics: &Lyrics, duration: Option<f64>) -> f64 {
    match duration {
        // A result that is itself the edited version already has the right times.
        Some(d) if d > 0.0 && lyrics.duration > 0.0 && !is_tempo_edit(&lyrics.title) => {
            let k = d / lyrics.duration;
            if (0.55..=1.9).contains(&k) { k } else { 1.0 }
        }
        _ => 1.0,
    }
}

impl Lyrics {
    /// Estimate word times again, in case they were stored by an older version.
    pub fn refresh(&mut self) {
        if !self.word_synced {
            self.lines.iter_mut().for_each(|l| (l.end, l.words) = (0.0, Vec::new()));
            fill_words(&mut self.lines);
        }
    }

    /// Index of the last line that has started at `t`.
    pub fn index_at(&self, t: f64) -> Option<usize> {
        self.lines.partition_point(|l| l.start <= t).checked_sub(1)
    }
}

/// What is known about the track when looking for lyrics.
#[derive(Clone, Debug)]
pub struct Request {
    pub queries: Vec<Query>,
    /// The title as the player reported it.
    pub title: String,
    pub album: String,
    pub duration: Option<f64>,
    /// All raw text the player gave us, used to confirm the artist.
    pub context: String,
    /// Allows guessing the artist from the title when nothing matches.
    pub guess: Option<Guess>,
}

#[derive(Deserialize, Default, Debug, Clone)]
#[serde(rename_all = "camelCase", default)]
struct Record {
    track_name: String,
    artist_name: String,
    duration: Option<f64>,
    instrumental: bool,
    synced_lyrics: Option<String>,
    lyricsfile: Option<String>,
}

pub fn fetch(req: &Request) -> Result<Option<Lyrics>> {
    let by_title = || -> Result<Option<Lyrics>> {
        let (Some(g), Some(q)) = (req.guess, req.queries.last()) else { return Ok(None) };
        let Some((q, _)) = guess_original(&q.title, g)? else { return Ok(None) };
        let context = format!("{} {}", req.context, q.artist.as_deref().unwrap_or(""));
        search(&Request { queries: vec![q], context, ..req.clone() })
    };
    // Whoever uploads a slowed edit is hardly ever the artist, and the title names
    // the artist only sometimes, so look for the original song first.
    let named = req.queries.first().is_some_and(|q| q.artist.as_deref().is_some_and(|a| coverage(a, &req.title) > 0.9));
    if req.guess.is_some_and(|g| g.tempo_changed) && !named {
        if let Ok(Some(l)) = by_title() {
            return Ok(Some(l));
        }
        return search(req);
    }
    match search(req)? {
        Some(l) => Ok(Some(l)),
        None => by_title(),
    }
}

fn search(req: &Request) -> Result<Option<Lyrics>> {
    let mut error = None;
    let mut best: Option<(f32, Record)> = None;
    let mut consider = |r: Record, q: &Query| {
        let s = score(&r, q, req);
        if s >= MIN_SCORE && best.as_ref().is_none_or(|(b, _)| s > *b) {
            best = Some((s, r));
        }
        s
    };

    // The exact endpoint needs an artist, and matches duration within 2 s.
    let duration = req.duration.map(|d| format!("{}", d.round() as i64));
    if let Some(q) = req.queries.first().filter(|q| q.artist.is_some()) {
        let mut params = vec![("artist_name", q.artist.as_deref().unwrap_or("")), ("track_name", q.title.as_str())];
        if let Some(d) = &duration {
            params.push(("duration", d));
        }
        if !req.album.is_empty() {
            params.push(("album_name", &req.album));
        }
        // LRCLIB is sometimes very slow here while search still answers.
        match net::get_json_within::<Record>(&format!("{API}/get"), &params, Duration::from_secs(10), 1) {
            Ok(Some(r)) => {
                let good = r.synced_lyrics.is_some() || r.lyricsfile.is_some() || r.instrumental;
                if consider(r, q) > 0.8 && good {
                    return Ok(best.and_then(|(_, r)| convert(r)));
                }
            }
            Ok(None) => {}
            Err(e) => error = Some(e),
        }
    }

    'search: for q in req.queries.iter().take(5) {
        let free = format!("{} {}", q.artist.as_deref().unwrap_or(""), base_title(&q.title));
        let mut attempts: Vec<Vec<(&str, &str)>> = Vec::new();
        if let Some(a) = &q.artist {
            attempts.push(vec![("track_name", &q.title), ("artist_name", a)]);
        }
        attempts.push(vec![("q", free.trim())]);
        let url = format!("{API}/search");
        let answers: Vec<_> = std::thread::scope(|s| {
            let running: Vec<_> =
                attempts.iter().map(|p| s.spawn(|| net::get_json::<Vec<Record>>(&url, p))).collect();
            running.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        for answer in answers {
            match answer {
                Ok(list) => {
                    let top = list.unwrap_or_default().into_iter().map(|r| consider(r, q)).fold(0.0, f32::max);
                    if top > 0.98 {
                        break 'search;
                    }
                }
                Err(e) => error = Some(e),
            }
        }
    }
    match (best, error) {
        (Some((_, r)), _) => Ok(convert(r)),
        // Report the failure instead of caching "no lyrics" while offline.
        (None, Some(e)) => Err(e),
        (None, None) => Ok(None),
    }
}

/// Up to ~1.3. Title and artist must both agree; duration and timing break ties.
fn score(r: &Record, q: &Query, req: &Request) -> f32 {
    let word = r.lyricsfile.as_deref().is_some_and(|f| f.contains("words:"));
    if r.synced_lyrics.as_deref().unwrap_or("").is_empty() && r.lyricsfile.is_none() && !r.instrumental {
        return 0.0;
    }
    let title = similarity(&base_title(&r.track_name), &base_title(&q.title))
        .max(similarity(&r.track_name, &q.title))
        .max(if normalized(&r.track_name) == normalized(&q.title) { 1.0 } else { 0.0 });
    if title < 0.5 {
        return 0.0;
    }
    // Extra artists on the record cost a little, so the original beats a remix.
    let by_query = q
        .artist
        .as_deref()
        .map_or(0.0, |a| 0.25 * similarity(a, &r.artist_name) + 0.75 * coverage(a, &r.artist_name));
    let artist = by_query.max(coverage(&r.artist_name, &req.context));
    if artist < 0.34 {
        return 0.0;
    }
    let timing = match (req.duration, r.duration) {
        (Some(a), Some(b)) if b > 0.0 => match (a - b).abs() {
            d if d <= 2.5 => 0.25,
            d if d <= 8.0 => 0.12,
            // Videos carry intros and outros, so a gap is no proof of a mismatch.
            d if d <= 45.0 => 0.0,
            _ => -0.2,
        },
        _ => 0.0,
    };
    let bonus = if word { 0.08 } else { 0.0 } + if r.instrumental { -0.15 } else { 0.0 };
    0.55 * title + 0.45 * artist + timing + bonus
}

fn convert(r: Record) -> Option<Lyrics> {
    let mut out = Lyrics {
        title: r.track_name,
        artist: r.artist_name,
        duration: r.duration.unwrap_or(0.0),
        instrumental: r.instrumental,
        ..Default::default()
    };
    if let Some(lines) = r.lyricsfile.as_deref().and_then(parse_lyricsfile).filter(|l| !l.is_empty()) {
        out.word_synced = lines.iter().any(|l| l.words.len() > 1);
        out.lines = lines;
    }
    if !out.word_synced
        && let Some((lines, words)) = r.synced_lyrics.as_deref().map(parse_lrc).filter(|(l, _)| !l.is_empty()) {
            out.lines = lines;
            out.word_synced = words;
        }
    fill_words(&mut out.lines);
    (out.instrumental || out.lines.iter().any(|l| !l.text.is_empty())).then_some(out)
}

/// Parse `.lrc` text. Returns the lines and whether they had word tags.
/// Lines come back with `end <= start` where the end still has to be estimated.
pub fn parse_lrc(src: &str) -> (Vec<Line>, bool) {
    let mut lines = Vec::new();
    let mut offset = 0.0;
    let mut has_words = false;
    for raw in src.lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some((tag, tail)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some(t) = parse_time(tag) {
                stamps.push(t);
            } else if let Some(ms) = tag.strip_prefix("offset:").and_then(|v| v.trim().parse::<f64>().ok()) {
                // Positive values make lyrics appear sooner.
                offset = ms / 1000.0;
            } else if stamps.is_empty() && !tag.contains(':') {
                break;
            }
            rest = tail.trim_start();
        }
        for start in &stamps {
            let words = parse_word_tags(rest, *start);
            has_words |= words.len() > 1;
            let text = match words.is_empty() {
                true => rest.trim().to_owned(),
                false => words.iter().map(|w| w.text.as_str()).collect::<String>().trim().to_owned(),
            };
            let end = words.last().map_or(0.0, |w| w.end);
            lines.push(Line { start: *start, end, text, words });
        }
    }
    for l in &mut lines {
        l.start = (l.start - offset).max(0.0);
        l.end -= offset;
        for w in &mut l.words {
            w.start -= offset;
            w.end -= offset;
        }
    }
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    (lines, has_words)
}

/// `<00:12.00> word <00:12.40> next`
fn parse_word_tags(s: &str, line_start: f64) -> Vec<Word> {
    if !s.contains('<') {
        return Vec::new();
    }
    let mut words: Vec<Word> = Vec::new();
    let mut time = line_start;
    let mut rest = s;
    let mut tagged = false;
    loop {
        let next = rest.char_indices().filter(|(_, c)| *c == '<').find_map(|(i, _)| {
            let body = &rest[i + 1..];
            let e = body.find('>')?;
            Some((i, i + e + 2, parse_time(&body[..e])?))
        });
        let (text, after, t) = match next {
            Some((i, j, t)) => (&rest[..i], &rest[j..], Some(t)),
            None => (rest, "", None),
        };
        if !text.trim().is_empty() {
            let end = t.unwrap_or(time + 0.4).max(time);
            words.push(Word { start: time, end, text: format!("{} ", text.trim()) });
        }
        match t {
            Some(t) => (time, tagged) = (t, true),
            None => break,
        }
        rest = after;
    }
    if tagged { words } else { Vec::new() }
}

/// "mm:ss.xx", "mm:ss:xx", "mm:ss" or "hh:mm:ss.xx"
fn parse_time(tag: &str) -> Option<f64> {
    let mut parts: Vec<&str> = tag.trim().split(':').collect();
    if parts.len() < 2 || !parts.iter().all(|p| p.starts_with(|c: char| c.is_ascii_digit())) {
        return None;
    }
    let mut extra = 0.0;
    if parts.len() == 3 && parts[2].len() == 2 && !parts[2].contains('.') {
        extra = parts.pop()?.parse::<f64>().ok()? / 100.0;
    }
    let mut t = 0.0;
    for p in parts {
        t = t * 60.0 + p.parse::<f64>().ok()?;
    }
    Some(t + extra)
}

/// LRCLIB's YAML format, which carries per-word start and end times.
fn parse_lyricsfile(src: &str) -> Option<Vec<Line>> {
    #[derive(Deserialize)]
    struct File {
        #[serde(default)]
        lines: Vec<FLine>,
    }
    #[derive(Deserialize)]
    struct FLine {
        #[serde(default)]
        text: String,
        start_ms: Option<f64>,
        end_ms: Option<f64>,
        #[serde(default)]
        words: Vec<FWord>,
    }
    #[derive(Deserialize)]
    struct FWord {
        #[serde(default)]
        text: String,
        start_ms: Option<f64>,
        end_ms: Option<f64>,
    }
    let file: File = serde_yaml_ng::from_str(src).ok()?;
    let mut lines: Vec<Line> = Vec::new();
    for l in file.lines {
        let start = l.start_ms? / 1000.0;
        let end = l.end_ms.map_or(0.0, |e| e / 1000.0);
        let words: Option<Vec<Word>> = l
            .words
            .into_iter()
            .filter(|w| !w.text.trim().is_empty())
            .map(|w| {
                let s = w.start_ms? / 1000.0;
                Some(Word { start: s, end: w.end_ms.map_or(s + 0.3, |e| e / 1000.0).max(s), text: w.text })
            })
            .collect();
        lines.push(Line { start, end, text: l.text.trim().to_owned(), words: words.unwrap_or_default() });
    }
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    Some(lines)
}

/// Share of the gap to the next line that a line may fill.
const FILL: f64 = 0.94;

/// Estimate line ends and word times where the source had none.
pub fn fill_words(lines: &mut [Line]) {
    let weights: Vec<Vec<f64>> = lines.iter().map(|l| split_words(&l.text).iter().map(|w| weight(w)).collect()).collect();
    let room: Vec<Option<f64>> = (0..lines.len()).map(|i| lines.get(i + 1).map(|n| n.start - lines[i].start)).collect();
    // The tightest lines of a song tell how fast all of it is sung: whoever has
    // more room than that rests after the line, and hardly ever stretches it.
    let mut paces: Vec<f64> = weights.iter().zip(&room).filter(|(w, _)| w.len() > 2).filter_map(|(w, r)| r.filter(|r| *r > 0.3).map(|r| w.iter().sum::<f64>() / r)).collect();
    paces.sort_by(f64::total_cmp);
    let pace = paces.get(paces.len().saturating_sub(1) * 95 / 100).map_or(4.5, |p| p.clamp(2.5, 11.0));
    for ((line, weights), room) in lines.iter_mut().zip(weights).zip(room) {
        let total: f64 = weights.iter().sum();
        if line.end <= line.start {
            line.end = line.start + (total / pace).max(0.5).min(room.map_or(f64::MAX, |r| r * FILL));
        }
        if line.words.is_empty() && total > 0.0 {
            let span = line.end - line.start;
            let mut t = line.start;
            for (w, k) in split_words(&line.text).into_iter().zip(weights) {
                let end = t + span * k / total;
                line.words.push(Word { start: t, end, text: w });
                t = end;
            }
        }
    }
}

/// Give `have`, whose words are only estimated, the word times of `from`, the
/// same song in another version. Every line keeps its own start, so an intro or
/// a break that only one version has does no harm. Returns the lines that found
/// their words, or `None` if the songs differ too much.
pub fn graft(have: &Lyrics, from: &Lyrics) -> Option<Vec<Option<Line>>> {
    let a: Vec<(usize, usize, String)> = have.lines.iter().enumerate().flat_map(|(i, l)| l.words.iter().enumerate().map(move |(k, w)| (i, k, normalized(&w.text)))).collect();
    let b: Vec<(&Word, String)> = from.lines.iter().flat_map(|l| &l.words).map(|w| (w, normalized(&w.text))).collect();
    // Longest common run of words.
    let (n, m) = (a.len(), b.len());
    if n == 0 || m == 0 || n * m > 9_000_000 {
        return None;
    }
    let same = |i: usize, j: usize| alike(&a[i].2, &b[j].1);
    let mut best = vec![0u16; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            best[at(i, j)] = if same(i, j) { best[at(i + 1, j + 1)] + 1 } else { best[at(i + 1, j)].max(best[at(i, j + 1)]) };
        }
    }
    let mut found: Vec<Vec<Option<&Word>>> = have.lines.iter().map(|l| vec![None; l.words.len()]).collect();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if same(i, j) {
            found[a[i].0][a[i].1] = Some(b[j].0);
            (i, j) = (i + 1, j + 1);
        } else if best[at(i + 1, j)] >= best[at(i, j + 1)] {
            i += 1;
        } else {
            j += 1;
        }
    }
    let next = |i: usize| have.lines.get(i + 1).map_or(f64::MAX, |l| l.start);
    let out: Vec<Option<Line>> = have.lines.iter().zip(&found).enumerate().map(|(i, (l, found))| {
        let words = if l.words.is_empty() { None } else { fit(l, found, next(i)) }?;
        Some(Line { end: words[words.len() - 1].end, words, ..l.clone() })
    }).collect();
    let all = have.lines.iter().filter(|l| !l.words.is_empty()).count();
    (out.iter().flatten().count() * 10 >= all * 4).then_some(out)
}

/// The same word, give or take its spelling: songs are written down by many hands.
fn alike(a: &str, b: &str) -> bool {
    if a == b {
        return !a.is_empty();
    }
    let (x, y): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let long = x.len().max(y.len());
    if long < 4 || x.len().abs_diff(y.len()) > 2 || x[0] != y[0] {
        return false;
    }
    let mut row: Vec<usize> = (0..=y.len()).collect();
    for (i, p) in x.iter().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for j in 0..y.len() {
            let cost = (last + (*p != y[j]) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            last = std::mem::replace(&mut row[j + 1], cost);
        }
    }
    row[y.len()] * 4 <= long
}

/// The words of a line at the times of their counterparts, moved to where the
/// line starts. Words without one are spread between their neighbours.
fn fit(line: &Line, found: &[Option<&Word>], next: f64) -> Option<Vec<Word>> {
    let n = found.len();
    let first = found[0]?;
    if found.iter().flatten().count() * 10 < n * 6 {
        return None;
    }
    let shift = line.start - first.start;
    let weights: Vec<f64> = line.words.iter().map(|w| weight(&w.text)).collect();
    let known: Vec<usize> = (0..n).filter(|k| found[*k].is_some()).collect();
    let time = |k: usize| found[k].map_or(0.0, |w| w.start + shift);
    let (a, z) = (known[0], known[known.len() - 1]);
    let pace = if z > a { ((time(z) - time(a)) / weights[a..z].iter().sum::<f64>()).clamp(0.08, 0.5) } else { 0.2 };
    let mut words = line.words.clone();
    for k in 0..n {
        words[k].start = if found[k].is_some() { time(k) } else {
            let from = known[known.partition_point(|x| *x < k) - 1];
            let since: f64 = weights[from..k].iter().sum();
            match known.iter().find(|x| **x > k) {
                Some(&to) => time(from) + (time(to) - time(from)) * since / weights[from..to].iter().sum::<f64>(),
                None => time(from) + since * pace,
            }
        };
    }
    if words.windows(2).any(|w| w[1].start < w[0].start) || words[n - 1].start > next {
        return None;
    }
    for k in 0..n {
        let to = words.get(k + 1).map_or(next, |w| w.start);
        let long = found[k].map_or(weights[k] * pace, |w| w.end - w.start);
        words[k].end = (words[k].start + long).min(to);
    }
    Some(words)
}

/// Look for a version of the song with word times, and take them over.
pub fn sharpen(have: &Lyrics) -> Result<Option<Lyrics>> {
    let url = format!("{API}/search");
    let title = base_title(&have.title);
    let free = format!("{} {title}", have.artist);
    let mut found: Vec<(f32, Vec<Option<Line>>)> = Vec::new();
    let mut error = None;
    for params in [vec![("track_name", have.title.as_str()), ("artist_name", have.artist.as_str())], vec![("q", free.trim())]] {
        let list = match net::get_json::<Vec<Record>>(&url, &params) {
            Ok(l) => l.unwrap_or_default(),
            Err(e) => {
                error = Some(e);
                continue;
            }
        };
        let timed = |r: &Record| r.lyricsfile.as_deref().is_some_and(|f| f.contains("words:")) || r.synced_lyrics.as_deref().is_some_and(|s| s.contains('<'));
        let same = |r: &Record| similarity(&base_title(&r.track_name), &title) >= 0.5 && coverage(&have.artist, &r.artist_name).max(coverage(&r.artist_name, &have.artist)) >= 0.34;
        for r in list.into_iter().filter(|r| timed(r) && same(r)).take(8) {
            let Some(from) = convert(r).filter(|l| l.word_synced) else { continue };
            if let Some(lines) = graft(have, &from) {
                found.push((likeness(have, &from) - 0.002 * (from.duration - have.duration).abs().min(60.0) as f32, lines));
            }
        }
        if !found.is_empty() {
            break;
        }
    }
    if let (true, Some(e)) = (found.is_empty(), error) {
        return Err(e);
    }
    // The closest version first; the others fill in what it lacks.
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out = have.clone();
    let mut done = 0;
    for (i, l) in out.lines.iter_mut().enumerate() {
        if let Some(new) = found.iter().find_map(|(_, lines)| lines[i].clone()) {
            *l = new;
            done += 1;
        }
    }
    out.word_synced = done * 10 >= have.lines.iter().filter(|l| !l.words.is_empty()).count() * 6 && done > 0;
    Ok(out.word_synced.then_some(out))
}

/// Share of words that two versions have in common.
fn likeness(a: &Lyrics, b: &Lyrics) -> f32 {
    let all = |l: &Lyrics| l.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
    similarity(&all(a), &all(b))
}

fn split_words(text: &str) -> Vec<String> {
    let n = text.split_whitespace().count();
    text.split_whitespace().enumerate().map(|(i, w)| if i + 1 < n { format!("{w} ") } else { w.into() }).collect()
}

/// Rough singing length of a word: mostly its syllables, and a little for every
/// letter.
pub(crate) fn weight(w: &str) -> f64 {
    let (mut beats, mut letters, mut open) = (0, 0, false);
    for c in w.chars().flat_map(char::to_lowercase) {
        match c as u32 {
            // Indian scripts: a letter is a syllable, unless a stroke below joins
            // it to the next one. Marks on it add little.
            0x900..=0xDFF if is_combining_mark(c) => {
                letters += 1;
                beats -= (c as u32 & 0x7F == 0x4D) as i32;
            }
            0x900..=0xDFF if c.is_alphanumeric() => (beats, letters) = (beats + 1, letters + 1),
            0x2E80.. if c.is_alphanumeric() => (beats, letters) = (beats + 1, letters + 2),
            _ if c.is_numeric() => (beats, letters) = (beats + 1, letters + 1),
            _ => {
                let vowel = matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') || !c.is_ascii() && c.nfd().next().is_some_and(|c| "aeiouy".contains(c));
                beats += (vowel && !open) as i32;
                open = vowel;
                letters += c.is_alphanumeric() as i32;
            }
        }
    }
    let word = w.trim().to_lowercase();
    // The last letter of "made" is silent.
    if beats > 1 && word.ends_with('e') && !word.ends_with("le") && word.is_ascii() {
        beats -= 1;
    }
    0.3 + beats.max(1) as f64 + 0.12 * letters as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_lrc() {
        let (l, words) = parse_lrc("[ar:Someone]\n[00:10.50]First line\n[00:20.00][00:40.00]Chorus\n[01:00:25]\n");
        assert!(!words);
        let got: Vec<_> = l.iter().map(|l| (l.start, l.text.as_str())).collect();
        assert_eq!(got, [(10.5, "First line"), (20.0, "Chorus"), (40.0, "Chorus"), (60.25, "")]);
    }

    #[test]
    fn enhanced_lrc_and_offset() {
        let (l, words) = parse_lrc("[offset:+500]\n[00:10.00]<00:10.00>Hello <00:10.50>big <00:11.00>world<00:12.00>");
        assert!(words);
        assert_eq!(l[0].text, "Hello big world");
        assert_eq!((l[0].words[1].start, l[0].words[1].end), (10.0, 10.5));
        assert_eq!((l[0].start, l[0].end), (9.5, 11.5));
    }

    #[test]
    fn heart_emoticon_is_not_a_tag() {
        let (l, words) = parse_lrc("[00:01.00]I <3 you");
        assert_eq!((l[0].text.as_str(), words), ("I <3 you", false));
    }

    #[test]
    fn lyricsfile() {
        let src = "version: \"1.0\"\nlines:\n- text: \"We're no \"\n  start_ms: 18834\n  end_ms: 22088\n  words:\n  - text: \"We're \"\n    start_ms: 18834\n    end_ms: 19086\n  - text: \"no \"\n    start_ms: 19086\n    end_ms: 22088\n";
        let l = parse_lyricsfile(src).unwrap();
        assert_eq!(l[0].text, "We're no");
        assert_eq!(l[0].words.len(), 2);
        assert_eq!(l[0].words[1].end, 22.088);
    }

    #[test]
    fn estimated_words_cover_the_line_in_order() {
        let (mut l, _) = parse_lrc("[00:10.00]one three seventeen\n[00:13.00]next\n[01:00.00]after a break");
        fill_words(&mut l);
        assert!(l[0].end < 13.0 && l[0].end > 12.0);
        assert!(l[1].end < 20.0, "a long gap is not one slow word");
        for line in &l {
            assert_eq!(line.words.first().unwrap().start, line.start);
            assert!((line.words.last().unwrap().end - line.end).abs() < 1e-9);
            assert!(line.words.windows(2).all(|w| w[0].end <= w[1].start + 1e-9));
        }
    }

    #[test]
    fn scoring_rejects_other_songs() {
        let q = Query { artist: Some("Queen".into()), title: "Under Pressure".into() };
        let req = Request { queries: vec![q.clone()], title: "Under Pressure".into(), album: String::new(), duration: Some(248.0), context: "Queen Under Pressure".into(), guess: None };
        let rec = |t: &str, a: &str, d| Record { track_name: t.into(), artist_name: a.into(), duration: Some(d), synced_lyrics: Some("[00:01.00]x".into()), ..Default::default() };
        let right = score(&rec("Under Pressure", "Queen & David Bowie", 248.0), &q, &req);
        assert!(right > 1.0);
        assert!(score(&rec("Under Pressure", "Queen", 300.0), &q, &req) < right);
        assert_eq!(score(&rec("Under Pressure", "Someone Else", 248.0), &q, &req), 0.0);
        let no_length = Request { duration: None, ..req.clone() };
        assert!(score(&rec("Under Pressure", "Queen", 248.0), &q, &no_length) > score(&rec("Under Pressure", "Queen & Someone", 248.0), &q, &no_length));
        assert_eq!(score(&rec("We Will Rock You", "Queen", 248.0), &q, &req), 0.0);
    }

    #[test]
    fn slowed_versions_stretch() {
        let l = Lyrics { duration: 200.0, title: "Song".into(), ..Default::default() };
        assert_eq!(stretch(&l, Some(240.0)), 1.2);
        assert_eq!(stretch(&l, Some(2000.0)), 1.0, "an hour-long loop is not a slowed song");
        assert_eq!(stretch(&l, None), 1.0);
        assert_eq!(stretch(&Lyrics { title: "Song (Slowed)".into(), ..l }, Some(240.0)), 1.0);
    }

    #[test]
    fn index_lookup() {
        let (lines, _) = parse_lrc("[00:10.00]a\n[00:20.00]b");
        let l = Lyrics { lines, ..Default::default() };
        assert_eq!([l.index_at(5.0), l.index_at(10.0), l.index_at(99.0)], [None, Some(0), Some(1)]);
    }

    #[test]
    fn word_times_come_from_another_version() {
        let have = |s: &str| {
            let (mut lines, _) = parse_lrc(s);
            fill_words(&mut lines);
            Lyrics { lines, ..Default::default() }
        };
        // The video starts ten seconds later and says one word differently.
        let mut video = have("[00:20.00]We run this town tonight\n[00:24.00]Hands up, hands up\n[00:30.00]");
        let album = have("[00:10.00]<00:10.00>We <00:10.20>run <00:10.40>this <00:11.90>city <00:12.30>tonight<00:13.00>\n[00:14.00]<00:14.00>Hands <00:14.10>up <00:15.00>hands <00:15.10>up<00:15.60>");
        let got: Vec<Line> = graft(&video, &album).unwrap().into_iter().flatten().collect();
        let at = |i: usize| got[i].words.iter().map(|w| (w.start * 100.0).round() / 100.0).collect::<Vec<_>>();
        assert_eq!(at(1), [24.0, 24.1, 25.0, 25.1]);
        let first = at(0);
        assert_eq!((first[0], first[1], first[2], first[4]), (20.0, 20.2, 20.4, 22.3));
        assert!(first[3] > 20.4 && first[3] < 22.3);
        assert_eq!(got[0].text, "We run this town tonight");
        assert!(alike("ख़ौफ़", "ख़ौफ") && !alike("foreign", "foriegn") && !alike("loss", "boss") && !alike("", ""));
        // Another song has nothing to give.
        video.lines.iter_mut().for_each(|l| l.words.iter_mut().for_each(|w| w.text = "la ".into()));
        assert!(graft(&video, &album).is_none());
    }

    #[test]
    fn estimated_words_keep_the_pace_of_the_song() {
        let (mut l, _) = parse_lrc("[00:10.00]One two three four five six\n[00:12.00]One two three four five six\n[00:14.00]One two three four five six\n[00:24.00]Next");
        fill_words(&mut l);
        assert!((l[0].end - 11.88).abs() < 0.2, "{}", l[0].end);
        // Ten seconds of room are no reason to sing five times slower.
        assert!(l[2].end < 18.5, "{}", l[2].end);
    }
}

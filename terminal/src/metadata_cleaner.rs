//! Turns whatever a player calls a track ("Artist - Song (Official Video) [4K]")
//! into something a lyrics or genre database can match.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Bracketed groups containing one of these are dropped from titles.
const NOISE: &[&str] = &[
    "official", "video", "audio", "lyric", "lyrics", "lyrical", "visualizer", "visualiser", "4k", "8k", "hd", "hq",
    "uhd", "1080p", "720p", "2160p", "60fps", "mv", "m/v", "remaster", "remastered", "remasterd", "explicit", "clean",
    "uncensored", "full song", "full album", "music video", "clip officiel", "videoclip", "color coded", "eng sub",
    "sub español", "letra", "letras", "legendado", "traducida", "subtitulada", "karaoke", "with lyrics", "out now",
    "free download", "ncs release", "prod", "prod.", "dolby atmos", "mono", "stereo", "bonus track", "deluxe",
    "album version", "single version", "radio edit", "original mix", "tiktok", "slowed", "reverb", "sped up", "speed up",
    "nightcore", "daycore", "bass boosted", "8d", "studio quality", "high quality", "best quality",
];

/// Phrases dropped from the end of a title even without brackets.
const TRAILING: &[&str] = &[
    "official music video", "official lyric video", "official lyrics video", "official hd video", "official video",
    "official audio", "official visualizer", "official visualiser", "official mv", "official m/v", "music video",
    "lyric video", "lyrics video", "lyrical video", "full video song", "video song", "full song", "full audio",
    "full video", "with lyrics", "lyrical", "lyrics", "lyric", "audio", "visualizer", "official", "mv", "m/v", "hd",
    "hq", "4k", "8k", "1080p", "720p", "slowed + reverb", "slowed and reverb", "slowed & reverb", "slowed reverb",
    "slowed", "sped up", "speed up", "nightcore", "bass boosted",
];

const EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "m4a", "ogg", "opus", "aac", "wma", "aiff", "alac", "mp4", "mkv", "webm", "avi", "mov",
    "m4v",
];

/// Words that mark a channel as a label or uploader instead of the performer.
const LABEL_WORDS: &[&str] = &[
    "records", "recordings", "music", "official", "lyrics", "channel", "entertainment", "nation", "company", "label",
    "sounds", "series", "tv", "vibes", "media", "studios", "films", "playlist", "beats", "mix", "radio", "nightcore",
    "trap", "promotion", "network", "production", "productions", "yrf", "tips", "saregama", "topic",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    pub artist: Option<String>,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Cleaned {
    pub title: String,
    pub artist: String,
    /// Lookup attempts, best guess first.
    pub queries: Vec<Query>,
    /// The player gave real artist/title fields, so they beat any database guess.
    pub trusted: bool,
    /// A slowed or sped-up edit, so timings from the original need rescaling.
    pub tempo_changed: bool,
}

/// `trusted_source` is true for music apps whose artist field really is the
/// artist (Spotify, Apple Music) and false for browsers and file players.
pub fn clean(raw_title: &str, raw_artist: &str, trusted_source: bool) -> Cleaned {
    let raw_title = squash(&plain_letters(raw_title));
    let raw_artist = squash(&plain_letters(raw_artist));
    let tempo_changed = is_tempo_edit(&raw_title);
    let topic = strip_suffix_ci(&raw_artist, "- topic").is_some();
    let artist = clean_artist(&raw_artist);
    let generic = is_generic(&raw_artist);

    if (trusted_source || topic) && !generic {
        let title = clean_title(&raw_title);
        let mut c = Cleaned { title: title.clone(), artist: artist.clone(), queries: vec![], trusted: true, tempo_changed };
        push(&mut c.queries, Some(&artist), &title);
        push(&mut c.queries, Some(&primary_artist(&artist)), &base_title(&title));
        return c;
    }

    let title = clean_title(&strip_track_number(&strip_extension(&raw_title)));
    let segments: Vec<String> =
        title.split(['|', '｜', '•']).map(|s| clean_title(s.trim())).filter(|s| !s.is_empty()).collect();
    let head = segments.first().cloned().unwrap_or_else(|| title.clone());
    // "Song | slowed + bass boosted | HQ" credits nobody.
    let credits: Vec<String> = segments.iter().skip(1).filter(|s| !is_noise(s)).cloned().collect();
    let channel = (!generic && !looks_like_label(&raw_artist)).then(|| artist.clone());

    let mut queries = Vec::new();
    let (best_title, best_artist);

    if let Some((left, right)) = split_dash(&head) {
        let channel_is_right = channel.as_ref().is_some_and(|c| similar_name(c, &right));
        let channel_is_left = channel.as_ref().is_some_and(|c| similar_name(c, &left));
        // "Song - Film | Actor | Singer | Composer" puts the song first.
        let song_first = channel_is_right || (!channel_is_left && credits.len() >= 2);
        let (a, t) = if song_first { (right, left) } else { (left, right) };
        let (a, t) = (clean_artist(&a), clean_title(&t));
        if song_first && !channel_is_right {
            for credit in credits.iter().rev().take(3) {
                push(&mut queries, Some(credit), &t);
            }
        }
        push(&mut queries, Some(&a), &t);
        push(&mut queries, Some(&primary_artist(&a)), &base_title(&t));
        push(&mut queries, Some(&t), &a);
        (best_title, best_artist) = (t, a);
    } else if let Some((a, t)) = split_quoted(&head) {
        push(&mut queries, Some(&a), &t);
        push(&mut queries, Some(&base_title(&a)), &t);
        (best_title, best_artist) = (t, a);
    } else {
        let t = head.clone();
        if let Some(c) = &channel {
            push(&mut queries, Some(c), &t);
            push(&mut queries, Some(&primary_artist(c)), &base_title(&t));
        }
        for credit in credits.iter().take(3) {
            push(&mut queries, Some(credit), &t);
        }
        best_artist = channel.clone().or_else(|| credits.first().cloned()).unwrap_or_default();
        best_title = t;
    }
    push(&mut queries, None, &base_title(&best_title));
    Cleaned { title: best_title, artist: best_artist, queries, trusted: false, tempo_changed }
}

/// Undo decorative Unicode lettering such as "𝙱𝚘𝚕𝚍", "Ｗｉｄｅ" or "ꜱᴍᴀʟʟ ᴄᴀᴘꜱ".
fn plain_letters(s: &str) -> String {
    const SMALL_CAPS: &str = "ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘꞯʀꜱᴛᴜᴠᴡxʏᴢ";
    let small = |c: char| SMALL_CAPS.chars().position(|s| s == c).map(|i| (b'a' + i as u8) as char);
    s.nfkc().map(|c| small(c).unwrap_or(c)).collect()
}

/// Slowed, sped-up and nightcore edits.
pub fn is_tempo_edit(title: &str) -> bool {
    let l = title.to_lowercase();
    ["slowed", "sped up", "speed up", "spedup", "nightcore", "daycore"].iter().any(|w| contains_word(&l, w))
}

fn push(list: &mut Vec<Query>, artist: Option<&str>, title: &str) {
    let artist = artist.map(str::trim).filter(|a| !a.is_empty()).map(str::to_owned);
    let title = title.trim().to_owned();
    let q = Query { artist, title };
    if !q.title.is_empty() && !list.contains(&q) {
        list.push(q);
    }
}

pub fn clean_title(raw: &str) -> String {
    let mut s = strip_brackets(raw, |inner| is_noise(inner) || is_feature(inner));
    s = strip_feature_tail(&s);
    loop {
        let before = s.clone();
        s = s.trim_matches(|c: char| c.is_whitespace() || "-–—|:~,_♪♫▶►•".contains(c)).to_owned();
        // "Song - Remastered 2011", "Song - Radio Edit"
        if let Some((head, tail)) = rsplit_dash(&s)
            && is_all_noise(&tail) {
                s = head;
                continue;
            }
        for phrase in TRAILING {
            if let Some(rest) = strip_suffix_ci(&s, phrase) {
                // Whole words only, and never the entire title.
                if rest.ends_with([' ', '-', '|', ':']) && !rest.trim_matches([' ', '-', '|', ':']).is_empty() {
                    s = rest.trim_end().to_owned();
                    break;
                }
            }
        }
        if s == before {
            break;
        }
    }
    if s.is_empty() { squash(raw) } else { squash(&s) }
}

/// Title with every bracketed part gone: "Song (From "Film")" -> "Song".
pub fn base_title(title: &str) -> String {
    let s = squash(&strip_brackets(title, |_| true));
    if s.is_empty() { title.to_owned() } else { s }
}

pub fn clean_artist(raw: &str) -> String {
    let mut s = squash(raw);
    for suffix in ["- topic", "– topic"] {
        if let Some(r) = strip_suffix_ci(&s, suffix) {
            s = r.trim().to_owned();
        }
    }
    if let Some(r) = strip_suffix_ci(&s, "vevo") {
        s = split_camel(r.trim());
    }
    if let Some(r) = strip_suffix_ci(&s, " official") {
        s = r.trim().to_owned();
    }
    strip_feature_tail(&s)
}

/// First credited artist: "A, B & C" -> "A".
pub fn primary_artist(artist: &str) -> String {
    let mut end = artist.len();
    for sep in [", ", " & ", " x ", " X ", " feat", " ft", ";", " / "] {
        if let Some(i) = artist.find(sep) {
            end = end.min(i);
        }
    }
    let s = artist[..end].trim();
    if s.is_empty() { artist.to_owned() } else { s.to_owned() }
}

pub fn is_generic(artist: &str) -> bool {
    let a = artist.trim().to_lowercase();
    matches!(
        a.as_str(),
        "" | "unknown" | "unknown artist" | "<unknown>" | "various artists" | "various" | "youtube" | "vlc"
            | "vlc media player" | "google chrome" | "chrome" | "firefox" | "mozilla firefox" | "microsoft edge"
            | "null" | "n/a"
    )
}

fn looks_like_label(channel: &str) -> bool {
    let c = channel.to_lowercase();
    if c.ends_with("vevo") || c.ends_with("- topic") {
        return false;
    }
    let words: Vec<&str> = c.split(|ch: char| !ch.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // "Coldplay Official" is a performer; "Tips Official" is not.
    let words = if words.len() > 1 && words.last() == Some(&"official") { &words[..words.len() - 1] } else { &words[..] };
    words.iter().any(|w| LABEL_WORDS.contains(w))
}

fn contains_word(hay: &str, needle: &str) -> bool {
    let mut from = 0;
    while let Some(i) = hay[from..].find(needle) {
        let (a, b) = (from + i, from + i + needle.len());
        let left = hay[..a].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let right = hay[b..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if left && right {
            return true;
        }
        from = b;
    }
    false
}

fn is_noise(inner: &str) -> bool {
    let l = inner.to_lowercase();
    NOISE.iter().any(|n| contains_word(&l, n))
}

/// True when nothing in `s` looks like a real title: "Remastered 2011".
fn is_all_noise(s: &str) -> bool {
    let filler = |w: &str| {
        w.chars().all(|c| c.is_ascii_digit()) || ["version", "edit", "mix", "the", "new", "original", "in"].contains(&w)
    };
    let l = s.to_lowercase();
    is_noise(&l)
        && l.split(|c: char| c.is_whitespace() || c == '/')
            .filter(|w| !w.is_empty())
            .all(|w| filler(w) || NOISE.iter().any(|n| n.split(' ').any(|p| p == w)))
}

fn is_feature(inner: &str) -> bool {
    let l = inner.trim().to_lowercase();
    ["feat ", "feat.", "ft ", "ft.", "featuring ", "with "].iter().any(|p| l.starts_with(p))
}

fn strip_feature_tail(s: &str) -> String {
    let l = s.to_lowercase();
    if l.len() != s.len() {
        return s.to_owned();
    }
    for p in [" feat. ", " feat ", " ft. ", " ft ", " featuring "] {
        if let Some(i) = l.find(p) {
            // Keep "Artist ft. Guest - Title" intact past the dash.
            let tail = &s[i..];
            let keep = [" - ", " – ", " — ", " | "].iter().filter_map(|d| tail.find(d)).min();
            return match keep {
                Some(k) => format!("{}{}", &s[..i], &tail[k..]),
                None => s[..i].to_owned(),
            };
        }
    }
    s.to_owned()
}

fn strip_brackets(s: &str, drop: impl Fn(&str) -> bool) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some((i, open)) = rest.char_indices().find(|(_, c)| "([{【（「".contains(*c)) {
        let close = match open {
            '(' => ')',
            '[' => ']',
            '{' => '}',
            '【' => '】',
            '（' => '）',
            _ => '」',
        };
        let body = &rest[i + open.len_utf8()..];
        let mut depth = 1;
        let end = body.char_indices().find(|(_, c)| {
            if *c == open {
                depth += 1;
            } else if *c == close {
                depth -= 1;
            }
            depth == 0
        });
        let Some((e, _)) = end else { break };
        out.push_str(&rest[..i]);
        if drop(&body[..e]) {
            out.push(' ');
        } else {
            out.push_str(&rest[i..i + open.len_utf8() + e + close.len_utf8()]);
        }
        rest = &body[e + close.len_utf8()..];
    }
    out.push_str(rest);
    out
}

fn split_dash(s: &str) -> Option<(String, String)> {
    let (i, d) = [" - ", " – ", " — ", " ‐ ", " ー ", " -", "- "]
        .iter()
        .find_map(|d| s.find(d).map(|i| (i, *d)))?;
    let (a, b) = (s[..i].trim(), s[i + d.len()..].trim());
    (!a.is_empty() && !b.is_empty()).then(|| (a.to_owned(), b.to_owned()))
}

fn rsplit_dash(s: &str) -> Option<(String, String)> {
    let (i, d) = [" - ", " – ", " — "].iter().filter_map(|d| s.rfind(d).map(|i| (i, *d))).max()?;
    let (a, b) = (s[..i].trim(), s[i + d.len()..].trim());
    (!a.is_empty() && !b.is_empty()).then(|| (a.to_owned(), b.to_owned()))
}

/// `BTS (방탄소년단) 'Dynamite'` -> ("BTS (방탄소년단)", "Dynamite")
fn split_quoted(s: &str) -> Option<(String, String)> {
    for (o, c) in [('"', '"'), ('“', '”'), ('‘', '’'), ('\'', '\'')] {
        let Some(i) = s.find(o) else { continue };
        let before = &s[..i];
        // An apostrophe inside a word is not a quote.
        if before.trim().is_empty() || !before.ends_with(|ch: char| ch.is_whitespace() || ch == ')') {
            continue;
        }
        let body = &s[i + o.len_utf8()..];
        if let Some(e) = body.rfind(c).filter(|e| *e > 0) {
            return Some((before.trim().to_owned(), body[..e].trim().to_owned()));
        }
    }
    None
}

fn strip_extension(s: &str) -> String {
    if let Some((head, ext)) = s.rsplit_once('.')
        && EXTENSIONS.contains(&ext.trim().to_lowercase().as_str()) && !head.is_empty() {
            // File names tend to use underscores for spaces.
            return if head.contains(' ') { head.to_owned() } else { head.replace('_', " ") };
        }
    s.to_owned()
}

/// "03 - Song", "03. Song"
fn strip_track_number(s: &str) -> String {
    let digits = s.chars().take_while(char::is_ascii_digit).count();
    if (1..=2).contains(&digits) {
        let rest = &s[digits..];
        for p in [". ", " - ", ") ", "_"] {
            if let Some(r) = rest.strip_prefix(p)
                && !r.trim().is_empty() {
                    return r.trim().to_owned();
                }
        }
    }
    s.to_owned()
}

fn strip_suffix_ci<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    let cut = s.len().checked_sub(suffix.len())?;
    (s.is_char_boundary(cut) && s[cut..].eq_ignore_ascii_case(suffix)).then(|| &s[..cut])
}

fn split_camel(s: &str) -> String {
    if s.contains(' ') {
        return s.to_owned();
    }
    let mut out = String::new();
    let mut prev_lower = false;
    for c in s.chars() {
        if c.is_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = c.is_lowercase();
        out.push(c);
    }
    out
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lowercase alphanumeric tokens with accents removed, for fuzzy matching.
pub fn tokens(s: &str) -> Vec<String> {
    let folded: String = s
        .nfkd()
        // Strip Latin accents only; marks in Indic scripts are vowels.
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect::<String>()
        .to_lowercase()
        .replace(['\'', '’', '`'], "");
    folded
        .split(|c: char| !c.is_alphanumeric() && !is_combining_mark(c))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn normalized(s: &str) -> String {
    tokens(s).join(" ")
}

/// Token overlap (Dice coefficient), 0..=1.
pub fn similarity(a: &str, b: &str) -> f32 {
    let (a, b) = (tokens(a), tokens(b));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mut pool = b.clone();
    let mut hits = 0;
    for t in &a {
        if let Some(i) = pool.iter().position(|x| x == t) {
            pool.swap_remove(i);
            hits += 1;
        }
    }
    2.0 * hits as f32 / (a.len() + b.len()) as f32
}

/// Share of `needle`'s tokens that appear somewhere in `hay`.
pub fn coverage(needle: &str, hay: &str) -> f32 {
    let (n, h) = (tokens(needle), tokens(hay));
    if n.is_empty() {
        return 0.0;
    }
    n.iter().filter(|t| h.contains(t)).count() as f32 / n.len() as f32
}

fn similar_name(a: &str, b: &str) -> bool {
    let squish = |s: &str| tokens(s).concat();
    let (x, y) = (squish(a), squish(b));
    !x.is_empty() && !y.is_empty() && (x == y || x.contains(&y) || y.contains(&x) || similarity(a, b) > 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn yt(title: &str, channel: &str, want_artist: &str, want_title: &str) {
        let c = clean(title, channel, false);
        assert_eq!((c.artist.as_str(), c.title.as_str()), (want_artist, want_title), "{c:?}");
        assert!(!c.queries.is_empty());
    }

    #[test]
    fn youtube_titles() {
        yt("Rick Astley - Never Gonna Give You Up (Official Video) (4K Remaster)", "Rick Astley", "Rick Astley", "Never Gonna Give You Up");
        yt("The Weeknd - Blinding Lights (Official Audio)", "TheWeekndVEVO", "The Weeknd", "Blinding Lights");
        yt("Coldplay - Yellow [4K] HD", "Coldplay Official", "Coldplay", "Yellow");
        yt("Alan Walker - Faded (Lyrics)", "7clouds", "Alan Walker", "Faded");
        yt("Calvin Harris ft. Rihanna - This Is What You Came For (Official Video)", "CalvinHarrisVEVO", "Calvin Harris", "This Is What You Came For");
        yt("Bohemian Rhapsody", "Queen - Topic", "Queen", "Bohemian Rhapsody");
        yt("Numb Official Music Video", "Linkin Park", "Linkin Park", "Numb");
        yt("Blue Monday - New Order", "New Order", "New Order", "Blue Monday");
        yt("BTS (방탄소년단) 'Dynamite' Official MV", "HYBE LABELS", "BTS (방탄소년단)", "Dynamite");
        yt("Don't Stop Me Now", "Queen", "Queen", "Don't Stop Me Now");
    }

    #[test]
    fn label_channels_are_not_artists() {
        let c = clean("Kesariya - Brahmāstra | Ranbir Kapoor | Alia Bhatt | Pritam | Arijit Singh", "Sony Music India", false);
        assert_eq!(c.title, "Kesariya");
        assert_eq!(c.queries[0], Query { artist: Some("Arijit Singh".into()), title: "Kesariya".into() });
        assert!(c.queries.iter().all(|q| q.artist.as_deref() != Some("Sony Music India")));
        assert!(looks_like_label("Tips Official") && !looks_like_label("Coldplay Official"));
    }

    #[test]
    fn decorated_reuploads() {
        yt("𝙵𝚊𝚍𝚎𝚍 𝙰𝚠𝚊𝚢 | 𝚜𝚕𝚘𝚠𝚎𝚍 + 𝚋𝚊𝚜𝚜 𝚋𝚘𝚘𝚜𝚝𝚎𝚍 | 𝚜𝚝𝚞𝚍𝚒𝚘 𝚚𝚞𝚊𝚕𝚒𝚝𝚢", "some_uploader", "some_uploader", "Faded Away");
        yt("Alan Walker - Faded (slowed + reverb)", "nightvibes", "Alan Walker", "Faded");
        yt("ᴀʟᴀɴ ᴡᴀʟᴋᴇʀ - ꜰᴀᴅᴇᴅ", "x", "alan walker", "faded");
        assert!(clean("Alan Walker - Faded sped up", "", false).tempo_changed);
        assert!(!clean("Alan Walker - Faded", "", false).tempo_changed);
    }

    #[test]
    fn local_files() {
        yt("Daft Punk - One More Time.mp3", "", "Daft Punk", "One More Time");
        yt("03 - Pink Floyd - Time.flac", "Unknown Artist", "Pink Floyd", "Time");
        yt("some_song_name.ogg", "", "", "some song name");
    }

    #[test]
    fn trusted_players_keep_their_fields() {
        let c = clean("Heroes - 2017 Remaster", "David Bowie", true);
        assert_eq!((c.artist.as_str(), c.title.as_str()), ("David Bowie", "Heroes"));
        let c = clean("Ob-La-Di, Ob-La-Da - Remastered 2009", "The Beatles", true);
        assert_eq!(c.title, "Ob-La-Di, Ob-La-Da");
        let c = clean("Sunflower (feat. Swae Lee)", "Post Malone, Swae Lee", true);
        assert_eq!(c.title, "Sunflower");
        assert_eq!(c.queries[1].artist.as_deref(), Some("Post Malone"));
        // Not noise: a version that really is a different recording.
        assert_eq!(clean("Alive (Live)", "Pearl Jam", true).title, "Alive (Live)");
    }

    #[test]
    fn titles_made_of_noise_words_survive() {
        assert_eq!(clean_title("Video"), "Video");
        assert_eq!(clean_title("Lyrics"), "Lyrics");
        assert_eq!(clean_title("(Official Video)"), "(Official Video)");
        assert_eq!(clean_title("Clean (HD"), "Clean (HD");
    }

    #[test]
    fn fuzzy() {
        assert!(similarity("Beyoncé – Déjà Vu", "beyonce deja vu") > 0.99);
        assert_eq!(coverage("Arijit Singh", "Kesariya | Pritam | Arijit Singh"), 1.0);
        assert_eq!(tokens("केसरिया तेरा").len(), 2);
    }
}

use super::{net::RATE, *};
use crate::lyrics::{Line, fill_words};
use rayon::prelude::*;

fn lyrics(lines: &[(f64, &str)]) -> Lyrics {
    let mut l: Vec<Line> = lines.iter().map(|(t, s)| Line { start: *t, end: 0.0, text: (*s).into(), words: vec![] }).collect();
    fill_words(&mut l);
    Lyrics { lines: l, ..Default::default() }
}

#[test]
fn heard_words_move_the_rest_along() {
    let base = lyrics(&[(10.0, "one two three"), (14.0, "four five six"), (18.0, "seven eight nine"), (22.0, "ten")]);
    let words = |t: f64| Some((vec![(t, t + 0.3), (t + 0.4, t + 0.7), (t + 0.9, t + 1.4)], -2.0));
    let h = Heard { shift: 5.0, lines: vec![words(15.2), None, words(23.2), None], drift: 0.2 };
    let l = retime(&base, 1.0, &h);
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} is not {b}");
    near(l.lines[0].start, 10.2);
    near(l.lines[0].words[2].start, 11.1);
    near(l.lines[1].start, 14.2);
    near(l.lines[3].start, 22.2);
    assert!(starts(&l).windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn news_do_not_disturb_the_line_being_sung() {
    let base = Arc::new(lyrics(&[(10.0, "one two three"), (14.0, "four five six"), (18.0, "seven eight nine"), (22.0, "ten eleven twelve"), (26.0, "end")]));
    let mut t = Timed::new(base.clone(), 1.0, None);
    let mut h = Heard { shift: 3.0, lines: vec![None; 5], drift: 0.0 };
    t.news(&h, 13.5);
    assert!((t.at(13.5) - 10.5).abs() < 1e-9 && t.sure);
    let before = t.shown.clone();
    (h.drift, h.lines[0]) = (0.4, Some((vec![(13.1, 13.2), (13.3, 13.5), (13.6, 13.9)], -2.0)));
    t.news(&h, 14.0);
    assert!(t.shown.lines[..2] == before.lines[..2] && t.shown.edition > before.edition);
    assert!((t.shown.lines[3].start - 22.4).abs() < 1e-6);
    // Back to the start: now the first line has its true times.
    t.follow(20.0);
    t.follow(11.0);
    assert!((t.shown.lines[0].start - 10.1).abs() < 1e-6);
}

struct Case {
    name: String,
    /// Left and right of the whole thing, with something else in front.
    mid: Vec<f32>,
    side: Vec<f32>,
    intro: f64,
    truth: Lyrics,
    /// What the net makes of the whole, to try things out quickly.
    rows: Option<Vec<Row>>,
}

/// With `TAPES` set, songs are heard once and kept in that folder.
fn tape(name: &str, mid: &[f32], side: &[f32]) -> Option<Vec<Row>> {
    let file = std::path::Path::new(&std::env::var_os("TAPES")?).join(format!("{name}.rows"));
    if let Ok(b) = std::fs::read(&file) {
        return Some(b.as_chunks::<{ net::SOUNDS * 4 }>().0.iter().map(|r| std::array::from_fn(|i| f32::from_le_bytes(r[i * 4..][..4].try_into().unwrap()))).collect());
    }
    let mut ear = Ear::default();
    ear.song(Arc::default(), 1.0, None, None, Tape::default());
    let (n, look) = (mid.len() / STEP, (10.0 / ROW) as usize);
    let edge = (MARGIN / ROW) as usize;
    let mut from = 0;
    while from + look <= n {
        ear.listen(from, &mid[from * STEP..(from + look) * STEP], &side[from * STEP..(from + look) * STEP]);
        from += look - 2 * edge;
    }
    let rows = ear.take().rows().to_vec();
    std::fs::write(&file, rows.iter().flatten().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    Some(rows)
}

fn cases() -> Vec<Case> {
    let dir = std::env::var("JAM").expect("JAM names a folder with songs");
    let only = std::env::var("ONLY").unwrap_or_default();
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    names.sort();
    let pcm = |p: &std::path::Path| -> Vec<[f32; 2]> { std::fs::read(p.with_extension("pcm")).unwrap().as_chunks::<4>().0.iter().map(|b| [0, 2].map(|i| i16::from_le_bytes([b[i], b[i + 1]]) as f32 / 32768.0)).collect() };
    (0..names.len()).into_par_iter().filter(|i| names[*i].to_string_lossy().contains(&only)).map(|i| {
        // The end of another song stands for the scene before a video's music.
        let intro: f64 = [12.4, 0.0, 27.3, 5.6, -0.7][i % 5];
        let (own, other) = (pcm(&names[i]), pcm(&names[(i + 7) % names.len()]));
        let n = (intro.abs() * RATE as f64) as usize;
        let all: Vec<[f32; 2]> = if intro > 0.0 { other[other.len() - n - RATE as usize * 20..][..n].iter().chain(&own).copied().collect() } else { own[n..].to_vec() };
        let name = names[i].file_stem().unwrap().to_string_lossy().into_owned();
        let mid: Vec<f32> = all.iter().map(|s| 0.5 * (s[0] + s[1])).collect();
        let side: Vec<f32> = all.iter().map(|s| 0.5 * (s[0] - s[1])).collect();
        Case {
            rows: tape(&name, &mid, &side),
            name,
            mid,
            side,
            intro,
            truth: serde_json::from_slice(&std::fs::read(&names[i]).unwrap()).unwrap(),
        }
    }).collect()
}

/// Play a song and note for every word when it lit up, if it was off by less
/// than ten seconds. Returns that, when the shift was found, and what was learned.
fn play(ear: &mut Ear, c: &Case, given: &Arc<Lyrics>, known: Option<Heard>) -> (Vec<f64>, Option<f64>, Option<Heard>) {
    let mut timed = Timed::new(given.clone(), 1.0, known.as_ref());
    // Some more follows after the song.
    let length = (given.duration > 0.0).then(|| given.duration + c.intro + 6.0);
    ear.song(given.clone(), 1.0, length, known.clone(), Tape::default());
    let (mut found, mut heard) = (known.is_some().then_some(0.0), known);
    let truth: Vec<f64> = starts(&c.truth).iter().map(|t| t + c.intro).collect();
    let mut lit = vec![f64::NAN; truth.len().max(starts(given).len())];
    let secs = c.mid.len() as f64 / RATE as f64;
    let mut done = 0usize;
    let mut t = 0.0;
    let mut mind = 0;
    while t < secs {
        // The same steps as in `attend`, with half a second to think.
        let from = done.saturating_sub(2 * (MARGIN / ROW) as usize);
        let rows = ((ear.span() + 2.0 * MARGIN) / ROW) as usize;
        if (from + rows) as f64 * ROW <= t - 0.5 {
            match &c.rows {
                Some(r) => ear.note(from, &r[from.min(r.len())..(from + rows).min(r.len())]),
                None => ear.listen(from, &c.mid[from * STEP..(from + rows) * STEP], &c.side[from * STEP..(from + rows) * STEP]),
            }
            done = from + rows;
            if let Some(h) = ear.think() {
                found = if h.shift == 0.0 { None } else { found.or(Some(t)) };
                timed.news(h, t);
                if std::env::var_os("SHOW").is_some() && c.name.contains(&std::env::var("ONLY").unwrap()) && std::ptr::eq(&*given.lines[0].text, &*given.lines[0].text) {
                    let k = timed.shown.index_at(timed.at(t)).unwrap_or(0);
                    let tr = starts(&c.truth);
                    let off: Vec<String> = (k..(k + 6).min(c.truth.lines.len())).map(|i| format!("{:+.2}", timed.shown.lines[i].start + timed.shift - c.truth.lines[i].start - c.intro)).collect();
                    println!("{t:.1} line {k} shift {:+.2} drift {:+.2} known {} shown {off:?} {}", h.shift - c.intro, h.drift, h.lines.iter().flatten().count(), tr.len());
                }
                heard = Some(h.clone());
            }
        }
        timed.follow(t);
        // A word counts from the moment it is lit on screen.
        let now = timed.at(t);
        for (w, s) in starts(&timed.shown).iter().enumerate().skip(mind) {
            if *s > now {
                break;
            }
            if lit[w].is_nan() {
                lit[w] = t + (s - now).max(-0.05);
            }
            mind = w;
        }
        t += 0.05;
    }
    (lit.iter().zip(&truth).map(|(a, b)| if a.is_nan() { 10.0 } else { (a - b).clamp(-10.0, 10.0) }).collect(), found, heard)
}

fn report(e: &[f64]) -> String {
    let mut a: Vec<f64> = e.iter().map(|v| v.abs()).collect();
    let mut s = e.to_vec();
    a.sort_by(f64::total_cmp);
    s.sort_by(f64::total_cmp);
    let n = a.len().max(1);
    let under = |k: f64| 100 * a.iter().filter(|v| **v < k).count() / n;
    format!("typical {:4.0} ms (lean {:+4.0}), <0.1 s {:2} %, <0.2 s {:2} %, <0.3 s {:2} %", a[n / 2] * 1000.0, s[n / 2] * 1000.0, under(0.1), under(0.2), under(0.3))
}

/// How close the words come to the voice in songs whose word times are known.
#[test]
#[ignore]
fn hears_real_songs() {
    let cases = cases();
    let from = Instant::now();
    let rows: Vec<_> = cases.par_iter().enumerate().map(|(i, c)| {
        let mut ear = Ear::default();
        // Lyrics as they are found: lines a little off, no times for words.
        let mut lines = c.truth.lines.clone();
        for (k, l) in lines.iter_mut().enumerate() {
            l.start += (((k * 7919 + i * 104_729) % 1000) as f64 / 1000.0 - 0.5) * 0.4;
            (l.end, l.words) = (0.0, vec![]);
        }
        lines.sort_by(|a, b| a.start.total_cmp(&b.start));
        fill_words(&mut lines);
        let given = Arc::new(Lyrics { lines, word_synced: false, ..c.truth.clone() });
        let before: Vec<f64> = starts(&given).iter().zip(starts(&c.truth)).map(|(a, b)| a - b - c.intro).collect();
        let (first, at, heard) = play(&mut ear, c, &given, None);
        // The next time the player starts 0.12 s later.
        let known = heard.clone().map(|mut h| {
            h.shift -= 0.12;
            h.lines.iter_mut().flatten().flat_map(|l| &mut l.0).for_each(|w| (w.0, w.1) = (w.0 - 0.12, w.1 - 0.12));
            h
        });
        let (again, ..) = play(&mut ear, c, &given, known);
        // Somebody else's words must never be believed.
        let wrong = &cases[(i + 1) % cases.len()];
        let fooled = cases.len() > 1 && play(&mut ear, c, &Arc::new(Lyrics { word_synced: false, ..wrong.truth.clone() }), None).1.is_some();
        (c, before, first, at, heard, again, fooled)
    }).collect();
    let (mut all, mut n) = ([vec![], vec![], vec![], vec![]], 0);
    for (c, before, first, at, heard, again, fooled) in &rows {
        let ok = heard.as_ref().is_some_and(|h| (h.shift + h.drift - c.intro).abs() < 0.4);
        n += ok as usize;
        let since = c.truth.lines[0].start + c.intro;
        println!("{:<27} intro {:+5.1}: {} {:4.0} s after the first word, {:3.0} % of lines{}", c.name, c.intro, if ok { "found" } else if at.is_some() { "WRONG" } else { "never" }, at.map_or(f64::NAN, |t| t - since), 100.0 * heard.as_ref().map_or(0.0, Heard::share), if *fooled { "  FOOLED by other lyrics" } else { "" });
        println!("    first time {}\n    next time  {}", report(first), report(again));
        let late = starts(&c.truth).iter().map(|t| t + c.intro > at.unwrap_or(1e9) + 8.0).collect::<Vec<_>>();
        all[0].extend(before);
        all[1].extend(first);
        all[2].extend(first.iter().zip(late).filter(|(_, l)| *l).map(|(e, _)| e));
        all[3].extend(again);
    }
    println!("intro right in {n} of {}, fooled {} times, {:.0} s", rows.len(), rows.iter().filter(|r| r.6).count(), from.elapsed().as_secs_f32());
    for (name, e) in ["without listening", "first time, all", "first time, once found", "next time"].iter().zip(&all) {
        println!("{name:<23} {}", report(e));
    }
}

/// Votes as a song goes on, with its own lyrics and with others.
#[test]
#[ignore]
fn votes() {
    let cases = cases();
    let out: Vec<String> = cases.par_iter().enumerate().map(|(i, c)| {
        let mut s = String::new();
        for (own, k) in [(true, i), (false, (i + 1) % cases.len()), (false, (i + 5) % cases.len()), (false, (i + 11) % cases.len())] {
            let l = &cases[k].truth;
            let words: Vec<Vec<&str>> = l.lines.iter().map(|l| l.words.iter().map(|w| w.text.trim()).collect()).collect();
            let snd = sounds::read(&words);
            let lines: Vec<Wanted> = l.lines.iter().zip(&snd).enumerate().filter(|(_, (l, _))| !l.words.is_empty()).map(|(k, (l, w))| {
                let j = (((k * 7919 + i * 104_729) % 1000) as f64 / 1000.0 - 0.5) * 0.4;
                Wanted { words: w.clone(), starts: l.words.iter().map(|w| w.start + j).collect() }
            }).collect();
            let first = l.lines[0].start + if own { c.intro } else { 0.0 };
            let rows = c.rows.as_ref().unwrap();
            for t in [20.0, 30.0, 40.0, 50.0, 60.0, 80.0, 100.0, 130.0, 160.0] {
                let n = (t / ROW) as usize;
                if n > rows.len() { break }
                let mut tape = Tape::default();
                tape.put(0, &rows[..n]);
                let Some(v) = find::shift(&tape, &lines, REACH, None) else { continue };
                let mut fits = vec![];
                for w in &lines {
                    let w = Wanted { words: w.words.clone(), starts: w.starts.iter().map(|s| s + v.by).collect() };
                    let e = *w.starts.last().unwrap() + 1.0;
                    if e < t && w.starts[0] > 1.0 && let Some(f) = find::place(&tape, &w, w.starts[0] - 0.6, e, 0.4, 1.0) { fits.push(f.score) }
                }
                fits.sort_by(f32::total_cmp);
                let clear = fits.iter().filter(|f| **f > CLEAR).count();
                s += &format!("{} {i} {t} {:.0} {} margin {:.1} by {:.2} lines {} clear {} mid {:.2}\n", if own { "own" } else { "other" }, t - first, if own && (v.by - c.intro).abs() < 0.5 { "right" } else { "wrong" }, v.margin, v.by, fits.len(), clear, fits.get(fits.len() / 2).unwrap_or(&-9.0));
            }
        }
        s
    }).collect();
    println!("{}", out.join(""));
}

/// The whole way, as in the program: sound arrives in packets while the song
/// plays, and the ear follows the player's clock. Takes as long as the music.
#[test]
#[ignore]
fn hears_live() {
    let secs: f64 = std::env::var("SECS").map_or(75.0, |s| s.parse().unwrap());
    let cases = cases();
    std::thread::scope(|scope| {
        for c in &cases {
            scope.spawn(move || {
                let ring = Arc::new(Mutex::new(Ring::filled(48_000, Instant::now() - Duration::from_secs(3), 3.0, |_| 0.0)));
                let begin = Instant::now();
                let mut clock = PlaybackClock::new(begin);
                clock.resume(begin);
                let mut lines = c.truth.lines.clone();
                lines.iter_mut().for_each(|l| (l.end, l.words) = (0.0, vec![]));
                fill_words(&mut lines);
                let given = Arc::new(Lyrics { lines, word_synced: false, ..c.truth.clone() });
                let order = Arc::new(Mutex::new(Order { id: c.name.clone(), words: Some((given, 1.0, None)), length: None, clock: Some(clock), steady: Some(begin) }));
                let heard = Arc::new(Mutex::new(None));
                let (h, r) = (heard.clone(), ring.clone());
                spawn(r, Arc::downgrade(&order), move |_, x| {
                    h.lock().unwrap().get_or_insert((begin.elapsed().as_secs_f64(), Heard::default())).1 = x;
                });
                let mut sent = 0usize;
                while begin.elapsed().as_secs_f64() < secs {
                    std::thread::sleep(Duration::from_millis(9));
                    let now = Instant::now();
                    let due = ((now - begin).as_secs_f64() * 48_000.0) as usize;
                    let n = (due - sent) / 480 * 480;
                    let at = |x: &[f32], i: usize| {
                        let t = i as f64 * RATE as f64 / 48_000.0;
                        let (k, f) = (t as usize, t.fract() as f32);
                        x.get(k + 1).map_or(0.0, |b| x[k] * (1.0 - f) + b * f)
                    };
                    let mut ring = ring.lock().unwrap();
                    ring.arrive(n, now);
                    ring.push_interleaved((sent..sent + n).flat_map(|i| [at(&c.mid, i) + at(&c.side, i), at(&c.mid, i) - at(&c.side, i)]), 2);
                    sent += n;
                }
                let (at, h) = heard.lock().unwrap().clone().unwrap_or((f64::NAN, Heard::default()));
                let e: Vec<f64> = h.lines.iter().zip(&c.truth.lines).filter_map(|(h, l)| Some((h.as_ref()?, l))).flat_map(|(h, l)| h.0.iter().zip(&l.words).map(|(a, b)| a.0 - b.start - c.intro)).collect();
                println!("{:<27} intro {:+5.1}: found {:+5.1} after {at:4.0} s, {} words {}", c.name, c.intro, h.shift, e.len(), if e.is_empty() { String::new() } else { report(&e) });
            });
        }
    });
}

//! `--calibrate`: measures how late a pair of headphones plays, by ear.
//!
//! Clicks go to the default output. Their times are taken where beatscope hears
//! all music, so whatever is found here is exactly what the screen has to wait.

use crate::{
    audio_loopback::{AudioLoopback, Ring},
    delay::{Delays, LONGEST},
    listen::net::RATE,
    skyzic,
};
use anyhow::{Result, bail};
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate},
};
use std::{
    io::{Write, stdout},
    time::{Duration, Instant},
};

/// Seconds from click to click: longer than any delay.
const PERIOD: f64 = 0.75;
const TAPS: usize = 12;
/// Taps while finding the rhythm do not count.
const WARM_UP: usize = 4;
/// From a frame being computed until it can be seen.
const SCREEN: f64 = 0.02;

/// Finds the clicks in what is being played.
struct Clicks {
    next: Instant,
    times: Vec<Instant>,
}

impl Clicks {
    const STEP: f64 = 0.02;

    fn listen(&mut self, ring: &Ring, now: Instant) {
        while now > self.next + Duration::from_millis(80) {
            let Some((x, _)) = ring.stereo(self.next, (Self::STEP * RATE as f64) as usize, 1.0) else { break };
            if let Some(i) = x.iter().position(|v| v.abs() > 0.05) {
                let at = self.next + Duration::from_secs_f64(i as f64 / RATE as f64);
                if self.times.last().is_none_or(|t| at > *t + Duration::from_millis(120)) {
                    self.times.push(at);
                }
            }
            self.next += Duration::from_secs_f64(Self::STEP);
        }
    }

    /// The latest click, if nothing else is playing.
    fn last(&self) -> Option<Instant> {
        let t = self.times.last_chunk::<3>()?;
        t.windows(2).all(|w| ((w[1] - w[0]).as_secs_f64() - PERIOD).abs() < 0.02).then_some(t[2])
    }
}

/// How long after a click `at` is, a little before it included.
fn after(click: Instant, at: Instant) -> f64 {
    let d = if at >= click { (at - click).as_secs_f64() } else { -(click - at).as_secs_f64() };
    (d + 0.1).rem_euclid(PERIOD) - 0.1
}

fn typical(taps: &[f64]) -> i32 {
    let mut t = taps[WARM_UP.min(taps.len() - 1)..].to_vec();
    t.sort_by(f64::total_cmp);
    ((t[t.len() / 2] * 100.0).round() as i32 * 10).clamp(0, LONGEST)
}

/// Returns what to tell when the screen is back to normal.
pub fn run() -> Result<String> {
    let audio = AudioLoopback::spawn();
    let ring = audio.ring();
    let _sound = click()?;
    let mut delays = Delays::open();
    let mut clicks = Clicks { next: Instant::now() + Duration::from_millis(300), times: vec![] };
    let mut taps: Vec<f64> = Vec::new();
    let mut found: Option<i32> = None;
    let begin = Instant::now();
    loop {
        if skyzic::asked_to_close() {
            return Ok("Nothing was changed.".into());
        }
        let now = Instant::now();
        clicks.listen(&ring.lock().unwrap(), now);
        let device = audio.status().unwrap_or_default();
        let last = clicks.last();
        while event::poll(Duration::ZERO)? {
            let Event::Key(k) = event::read()? else { continue };
            if k.kind != KeyEventKind::Press && !(k.kind == KeyEventKind::Repeat && found.is_some()) {
                continue;
            }
            match (k.code, &mut found) {
                (KeyCode::Esc | KeyCode::Char('q'), _) => return Ok("Nothing was changed.".into()),
                (KeyCode::Char('c'), _) if k.modifiers.contains(KeyModifiers::CONTROL) => return Ok("Nothing was changed.".into()),
                (KeyCode::Char(' '), None) => {
                    if let Some(c) = last {
                        taps.push(after(c, Instant::now()));
                        if taps.len() == TAPS {
                            found = Some(typical(&taps));
                        }
                    }
                }
                (KeyCode::Left, Some(ms)) => *ms = (*ms - 10).max(0),
                (KeyCode::Right, Some(ms)) => *ms = (*ms + 10).min(LONGEST),
                (KeyCode::Char('r'), Some(_)) => (taps, found) = (vec![], None),
                (KeyCode::Enter, Some(ms)) if !device.is_empty() => {
                    delays.set(&device, *ms);
                    // The window may close with the program, so say it here too.
                    draw(&device, &format!("Saved: {ms} ms"), &["The words now wait for these headphones.", ""], false)?;
                    std::thread::sleep(Duration::from_millis(1800));
                    return Ok(format!("Saved: {device} is heard {ms} ms late. beatscope now waits that long."));
                }
                _ => {}
            }
        }
        let flash = found.zip(last).is_some_and(|(ms, c)| {
            let d = after(c, now + Duration::from_secs_f64(SCREEN)) - ms as f64 / 1000.0;
            (0.0..0.09).contains(&d.rem_euclid(PERIOD))
        });
        let (title, text) = match (found, last) {
            _ if device.is_empty() => ("Waiting for the sound device".to_owned(), ["", ""]),
            (_, None) if begin.elapsed() > Duration::from_secs(5) => ("Something else is playing".into(), ["Pause the music, so only the clicks are left.", "ESC  leave"]),
            (_, None) => ("Get ready".into(), ["Put on the headphones you listen with.", "Soft clicks are on their way."]),
            (None, _) => (format!("Tap SPACE with every click   {} / {TAPS}", taps.len()), ["Close your eyes if that helps.", "ESC  leave"]),
            (Some(ms), _) => (format!("Delay {ms} ms"), ["LEFT / RIGHT until flash and click come together", "ENTER  save     R  tap again     ESC  leave"]),
        };
        draw(&device, &title, &text, flash)?;
        std::thread::sleep(Duration::from_millis(4));
    }
}

fn draw(device: &str, title: &str, text: &[&str; 2], flash: bool) -> Result<()> {
    let (cols, rows) = terminal::size()?;
    let mut out = stdout().lock();
    queue!(out, BeginSynchronizedUpdate, ResetColor, Clear(ClearType::All))?;
    let mid = rows / 2;
    let mut put = |y: u16, s: &str, c: Color| -> Result<()> {
        let s: String = s.chars().take(cols as usize).collect();
        queue!(out, MoveTo(cols.saturating_sub(s.chars().count() as u16) / 2, y.min(rows.saturating_sub(1))), SetForegroundColor(c), Print(s))?;
        Ok(())
    };
    put(1, device, Color::DarkGrey)?;
    put(mid + 3, title, Color::White)?;
    put(mid + 5, text[0], Color::Grey)?;
    put(mid + 7, text[1], Color::DarkGrey)?;
    if flash {
        queue!(out, SetBackgroundColor(Color::White))?;
        let w = 14.min(cols);
        for y in mid.saturating_sub(5)..mid {
            queue!(out, MoveTo((cols - w) / 2, y), Print(" ".repeat(w as usize)))?;
        }
    }
    queue!(out, ResetColor, EndSynchronizedUpdate)?;
    out.flush()?;
    Ok(())
}

/// Clicks on the default output for as long as the result lives.
#[cfg(not(target_os = "linux"))]
fn click() -> Result<cpal::Stream> {
    use anyhow::Context;
    use cpal::{
        SampleFormat,
        traits::{DeviceTrait, HostTrait, StreamTrait},
    };
    let out = cpal::default_host().default_output_device().context("no audio output device")?;
    let cfg = out.default_output_config()?;
    if cfg.sample_format() != SampleFormat::F32 {
        bail!("this sound device takes an unusual format; set the delay with , and . while music plays");
    }
    let (rate, channels) = (cfg.sample_rate() as f64, cfg.channels() as usize);
    let mut n = 0u64;
    let fill = move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
        for f in data.chunks_mut(channels) {
            f.fill(sample((n as f64 / rate) % PERIOD));
            n += 1;
        }
    };
    let s = out.build_output_stream(cfg.into(), fill, |_| {}, None).context("open the sound device")?;
    s.play()?;
    Ok(s)
}

#[cfg(target_os = "linux")]
fn click() -> Result<()> {
    bail!("not available on Linux; set the delay with , and . while music plays")
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
fn sample(t: f64) -> f32 {
    (0.3 * (-t * 220.0).exp() * (t * 1600.0 * std::f64::consts::TAU).cos()) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taps_tell_the_delay() {
        let t0 = Instant::now() + Duration::from_secs(5);
        let ms = |v: i64| if v < 0 { t0 - Duration::from_millis(-v as u64) } else { t0 + Duration::from_millis(v as u64) };
        assert!((after(t0, ms(210)) - 0.21).abs() < 1e-9);
        assert!((after(t0, ms(750 + 210)) - 0.21).abs() < 1e-9);
        assert!((after(t0, ms(-30)) + 0.03).abs() < 1e-9, "a tap may come early");
        // The first ones are wild, one is missed.
        let taps = [0.5, 0.02, 0.4, 0.3, 0.20, 0.23, 0.21, 0.22, 0.60, 0.19, 0.21, 0.22];
        assert_eq!(typical(&taps), 220);
        assert_eq!(typical(&[-0.04; TAPS]), 0);
    }

    #[test]
    fn clicks_are_found_unless_music_plays() {
        let t0 = Instant::now();
        let find = |noise: f32| {
            let ring = Ring::filled(48_000, t0, 4.0, |t| sample(t % PERIOD) + noise * ((t * 330.0).sin() as f32));
            let mut c = Clicks { next: t0 + Duration::from_millis(300), times: vec![] };
            c.listen(&ring, t0 + Duration::from_secs_f64(3.9));
            c.last()
        };
        let c = find(0.0).expect("clicks");
        assert!(after(t0, c).abs() < 0.002, "{:?}", c - t0);
        assert!(find(0.4).is_none());
    }
}

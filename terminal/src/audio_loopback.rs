//! Captures what the computer is playing, whichever app plays it.
//!
//! * Windows: WASAPI loopback on the default output device.
//! * macOS: a Core Audio process tap (14.6+), else a virtual device like BlackHole.
//! * Linux: the default sink's monitor, through `parec` or `pw-record`.
//!
//! A capture thread follows default-device changes and restarts after errors. An
//! analysis thread feeds fixed-size hops to the beat detector.

use crate::{
    beat_detector::{AudioFrame, BeatDetector, HOP},
    listen::{net, voice},
};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// Long enough for a fingerprint snippet, and for the ear to take its time.
const RING_SECS: usize = 20;
/// Longest delay between the sound we capture and the one that is heard.
pub const MAX_DELAY: Duration = Duration::from_millis(800);

/// Most recent audio: the sum of both sides, and their difference.
pub struct Ring {
    buf: Vec<f32>,
    side: Vec<f32>,
    /// When sample 0 was, or would have been, played.
    origin: Option<Instant>,
    /// Total samples ever written; `written % len` is the write index.
    written: u64,
    rate: u32,
}

impl Ring {
    fn new(rate: u32) -> Self {
        let n = rate as usize * RING_SECS;
        Self { buf: vec![0.0; n], side: vec![0.0; n], origin: None, written: 0, rate }
    }

    fn reset(&mut self, rate: u32) {
        if self.rate != rate {
            *self = Self::new(rate);
        }
    }

    fn push(&mut self, mid: f32, side: f32) {
        let i = (self.written % self.buf.len() as u64) as usize;
        let sane = |s: f32| if s.is_finite() { s } else { 0.0 };
        (self.buf[i], self.side[i]) = (sane(mid), sane(side));
        self.written += 1;
    }

    /// `samples` more are about to be pushed, the last of them played just now.
    /// Nothing is captured while nothing plays, so silence is filled in: samples
    /// always count the time.
    pub(crate) fn arrive(&mut self, samples: usize, now: Instant) {
        let secs = |n: u64| Duration::from_secs_f64(n as f64 / self.rate as f64);
        let from = now - secs(samples as u64);
        match self.origin {
            None => self.origin = from.checked_sub(secs(self.written)),
            Some(o) => {
                let due = o + secs(self.written);
                if from > due + Duration::from_millis(80) {
                    let gap = ((from - due).as_secs_f64() * self.rate as f64) as u64;
                    let fill = gap.min(self.buf.len() as u64);
                    self.written += gap - fill;
                    (0..fill).for_each(|_| self.push(0.0, 0.0));
                } else if from < due {
                    // Packets may be late but never early: the earliest is right.
                    self.origin = o.checked_sub((due - from).min(Duration::from_millis(250)));
                } else {
                    // The clock of the sound card is not quite ours.
                    self.origin = Some(o + (from - due) / 2000);
                }
            }
        }
    }

    /// A ring that heard `sound` for `secs` from `at` on.
    #[cfg(test)]
    pub fn filled(rate: u32, at: Instant, secs: f64, sound: impl Fn(f64) -> f32) -> Self {
        let mut r = Self::new(rate);
        r.origin = Some(at);
        (0..(secs * rate as f64) as u64).for_each(|i| r.push(sound(i as f64 / rate as f64), 0.0));
        r
    }

    /// When sample `i` was played.
    fn time(&self, i: u64) -> Option<Instant> {
        Some(self.origin? + Duration::from_secs_f64(i as f64 / self.rate as f64))
    }

    /// `n` samples for the ear, of music that started at `at` and plays `speed`
    /// times as fast as it should.
    pub fn stereo(&self, at: Instant, n: usize, speed: f64) -> Option<(Vec<f32>, Vec<f32>)> {
        let rate = self.rate as f64 / speed;
        let first = at.checked_duration_since(self.origin?)?.as_secs_f64() * self.rate as f64;
        // Some more for the filter on both sides.
        let from = (first as u64).checked_sub(64)?;
        let long = (n as f64 * rate / net::RATE as f64) as usize + 128;
        let mut x = vec![0.0; long];
        let mut part = |b: &[f32]| self.read_from(b, from, &mut x).then(|| voice::resample(&x, rate, first - from as f64, n));
        Some((part(&self.buf)?, part(&self.side)?))
    }

    pub(crate) fn push_interleaved(&mut self, data: impl Iterator<Item = f32>, channels: usize) {
        let ch = channels.max(1);
        let (mut sum, mut diff, mut n) = (0.0, 0.0, 0);
        for s in data {
            sum += s;
            // Front left and right; what surround speakers play is hardly sung.
            match n {
                0 => diff = s,
                1 => diff = (diff - s) * 0.5,
                _ => {}
            }
            n += 1;
            if n == ch {
                self.push(sum / ch as f32, if ch > 1 { diff } else { 0.0 });
                (sum, n) = (0.0, 0);
            }
        }
    }

    /// Copy the samples from `from` on into `out`; returns how many were ready.
    fn read(&self, from: u64, out: &mut [f32]) -> bool {
        self.read_from(&self.buf, from, out)
    }

    fn read_from(&self, buf: &[f32], from: u64, out: &mut [f32]) -> bool {
        let n = buf.len() as u64;
        if from + out.len() as u64 > self.written || self.written - from > n {
            return false;
        }
        for (i, o) in out.iter_mut().enumerate() {
            *o = buf[((from + i as u64) % n) as usize];
        }
        true
    }
}

pub struct AudioLoopback {
    ring: Arc<Mutex<Ring>>,
    frames: Arc<Mutex<VecDeque<(Instant, AudioFrame)>>>,
    status: Arc<Mutex<Result<String, String>>>,
}

impl AudioLoopback {
    pub fn spawn() -> Self {
        let me = Self {
            ring: Arc::new(Mutex::new(Ring::new(48_000))),
            frames: Arc::default(),
            status: Arc::new(Mutex::new(Err("starting".into()))),
        };
        let (ring, status) = (me.ring.clone(), me.status.clone());
        std::thread::Builder::new()
            .name("capture".into())
            .spawn(move || {
                loop {
                    let r = capture::run(&ring, &status);
                    if let Err(e) = r {
                        *status.lock().unwrap() = Err(e.to_string());
                        std::thread::sleep(Duration::from_millis(1500));
                    }
                }
            })
            .expect("spawn capture thread");
        let (ring, frames) = (me.ring.clone(), me.frames.clone());
        std::thread::Builder::new()
            .name("analysis".into())
            .spawn(move || analyse(&ring, &frames))
            .expect("spawn analysis thread");
        me
    }

    /// What sounded at `at`, or the latest there is.
    pub fn frame(&self, at: Instant) -> AudioFrame {
        let f = self.frames.lock().unwrap();
        let i = f.partition_point(|(t, _)| *t <= at);
        f.get(i.saturating_sub(1)).map(|f| f.1.clone()).unwrap_or_default()
    }

    /// The sound itself, for the ear.
    pub fn ring(&self) -> Arc<Mutex<Ring>> {
        self.ring.clone()
    }

    /// Name of the captured device, or why capture is not running.
    pub fn status(&self) -> Result<String, String> {
        self.status.lock().unwrap().clone()
    }

    /// The last `secs` seconds of audio and their sample rate.
    pub fn snippet(&self, secs: f32) -> (Vec<f32>, u32) {
        let r = self.ring.lock().unwrap();
        let n = ((secs * r.rate as f32) as u64).min(r.written).min(r.buf.len() as u64);
        let mut out = vec![0.0; n as usize];
        r.read(r.written - n, &mut out);
        (out, r.rate)
    }
}

/// An onset is noticed about this long after it, when it reaches the middle of
/// the analysis window.
const NOTICE: Duration = Duration::from_millis(20);

fn analyse(ring: &Mutex<Ring>, frames: &Mutex<VecDeque<(Instant, AudioFrame)>>) {
    let keep = |at: Instant, f: &AudioFrame| {
        let mut q = frames.lock().unwrap();
        let old = |q: &VecDeque<(Instant, AudioFrame)>| q.get(1).is_some_and(|f| f.0 + MAX_DELAY < at);
        while old(&q) {
            q.pop_front();
        }
        let at = at.checked_sub(NOTICE).unwrap_or(at);
        let at = q.back().map_or(at, |f| f.0.max(at));
        q.push_back((at, f.clone()));
    };
    let mut rate = ring.lock().unwrap().rate;
    let mut det = BeatDetector::new(rate as f32);
    let mut cursor = 0u64;
    let mut hop = vec![0.0f32; HOP];
    let mut last_data = Instant::now();
    let mut last_step = Instant::now();
    loop {
        let mut got = false;
        loop {
            let at = {
                let r = ring.lock().unwrap();
                if r.rate != rate {
                    rate = r.rate;
                    det = BeatDetector::new(rate as f32);
                    cursor = r.written;
                }
                // Too far behind to be in sync (system sleep, stall): catch up.
                if r.written.saturating_sub(cursor) > rate as u64 / 4 || cursor > r.written {
                    cursor = r.written.saturating_sub(HOP as u64);
                }
                if !r.read(cursor, &mut hop) {
                    break;
                }
                r.time(cursor + HOP as u64)
            };
            cursor += HOP as u64;
            det.process(&hop);
            keep(at.unwrap_or_else(Instant::now), det.frame());
            got = true;
        }
        let now = Instant::now();
        if got {
            (last_data, last_step) = (now, now);
        } else if now - last_data > Duration::from_millis(80) {
            // WASAPI sends nothing at all during silence. Feed zeros at the real
            // rate so impulses decay and silence is noticed.
            hop.fill(0.0);
            let step = Duration::from_secs_f32(HOP as f32 / rate as f32);
            let mut budget = 32;
            while now - last_step >= step && budget > 0 {
                det.process(&hop);
                last_step += step;
                budget -= 1;
                keep(last_step, det.frame());
            }
            if budget == 0 {
                last_step = now;
            }
        }
        std::thread::sleep(Duration::from_millis(3));
    }
}

#[cfg(not(target_os = "linux"))]
mod capture {
    use super::*;
    use anyhow::{Context, Result, anyhow};
    use cpal::{
        Data, Device, ErrorKind, FromSample, Sample, SampleFormat, SizedSample, SupportedStreamConfig,
        traits::{DeviceTrait, HostTrait, StreamTrait},
    };

    /// Virtual loopback drivers people install on macOS.
    #[cfg(target_os = "macos")]
    const VIRTUAL: &[&str] = &["blackhole", "loopback", "soundflower", "vb-cable"];

    /// Runs until the default device changes or the stream fails.
    pub fn run(ring: &Arc<Mutex<Ring>>, status: &Mutex<Result<String, String>>) -> Result<()> {
        let host = cpal::default_host();
        let output = host.default_output_device().context("no audio output device")?;
        let id = output.id().ok();
        let failed = Arc::new(AtomicBool::new(false));

        let direct = output
            .default_output_config()
            .map_err(Into::into)
            .and_then(|c| start(&output, c, ring, &failed).map(|s| (s, name(&output))));
        #[cfg(target_os = "macos")]
        let direct = direct.or_else(|e| virtual_device(&host, ring, &failed).ok_or(e));
        let (_stream, device) = direct?;
        *status.lock().unwrap() = Ok(device);

        loop {
            std::thread::sleep(Duration::from_millis(500));
            if failed.load(Ordering::Relaxed) {
                return Err(anyhow!("audio stream stopped, reconnecting"));
            }
            let now = cpal::default_host().default_output_device().and_then(|d| d.id().ok());
            if now != id {
                return Ok(());
            }
        }
    }

    fn name(d: &Device) -> String {
        d.description().map(|d| d.name().to_owned()).unwrap_or_else(|_| "output device".into())
    }

    #[cfg(target_os = "macos")]
    fn virtual_device(host: &cpal::Host, ring: &Arc<Mutex<Ring>>, failed: &Arc<AtomicBool>) -> Option<(cpal::Stream, String)> {
        host.input_devices().ok()?.find_map(|d| {
            let n = name(&d);
            let l = n.to_lowercase();
            if !VIRTUAL.iter().any(|v| l.contains(v)) {
                return None;
            }
            let cfg = d.default_input_config().ok()?;
            start(&d, cfg, ring, failed).ok().map(|s| (s, n))
        })
    }

    /// cpal turns an input stream on an output device into a loopback capture.
    fn start(d: &Device, cfg: SupportedStreamConfig, ring: &Arc<Mutex<Ring>>, failed: &Arc<AtomicBool>) -> Result<cpal::Stream> {
        ring.lock().unwrap().reset(cfg.sample_rate());
        let channels = cfg.channels() as usize;
        let format = cfg.sample_format();
        let (ring, failed) = (ring.clone(), failed.clone());
        let on_data = move |data: &Data, _: &cpal::InputCallbackInfo| match format {
            SampleFormat::F32 => feed::<f32>(&ring, data, channels),
            SampleFormat::F64 => feed::<f64>(&ring, data, channels),
            SampleFormat::I16 => feed::<i16>(&ring, data, channels),
            SampleFormat::I24 => feed::<cpal::I24>(&ring, data, channels),
            SampleFormat::I32 => feed::<i32>(&ring, data, channels),
            SampleFormat::U8 => feed::<u8>(&ring, data, channels),
            SampleFormat::U16 => feed::<u16>(&ring, data, channels),
            _ => {}
        };
        let on_error = move |e: cpal::Error| {
            // These are notices; the stream keeps running.
            if !matches!(e.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied) {
                failed.store(true, Ordering::Relaxed);
            }
        };
        let stream = d
            .build_input_stream_raw(cfg.into(), format, on_data, on_error, Some(Duration::from_secs(3)))
            .context("open loopback stream")?;
        stream.play().context("start loopback stream")?;
        Ok(stream)
    }

    fn feed<T: SizedSample>(ring: &Mutex<Ring>, data: &Data, channels: usize)
    where
        f32: FromSample<T>,
    {
        if let Some(s) = data.as_slice::<T>() {
            let now = Instant::now();
            let mut r = ring.lock().unwrap();
            r.arrive(s.len() / channels.max(1), now);
            r.push_interleaved(s.iter().map(|x| f32::from_sample(*x)), channels);
        }
    }
}

#[cfg(target_os = "linux")]
mod capture {
    use super::*;
    use anyhow::{Result, bail};
    use std::{
        io::Read,
        process::{Child, Command, Stdio},
    };

    const RATE: u32 = 48_000;

    /// The stock command-line recorders avoid linking against PulseAudio or
    /// PipeWire, and both follow the default sink on their own.
    const RECORDERS: &[(&str, &[&str])] = &[
        ("parec", &["--device=@DEFAULT_MONITOR@", "--format=float32le", "--rate=48000", "--channels=2", "--latency-msec=20", "--client-name=beatscope"]),
        ("pw-record", &["-P", "{ stream.capture.sink=true }", "--format=f32", "--rate=48000", "--channels=2", "--latency=20ms", "-"]),
    ];

    struct Kill(Child);
    impl Drop for Kill {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    pub fn run(ring: &Arc<Mutex<Ring>>, status: &Mutex<Result<String, String>>) -> Result<()> {
        ring.lock().unwrap().reset(RATE);
        // Set when a recorder has produced audio, so its exit is a reconnect and
        // not a reason to try the next one.
        let worked = AtomicBool::new(false);
        for (cmd, args) in RECORDERS {
            let spawned = Command::new(cmd).args(*args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
            let Ok(child) = spawned else { continue };
            let mut child = Kill(child);
            let Some(mut out) = child.0.stdout.take() else { continue };
            let mut buf = [0u8; 4096];
            let mut filled = 0;
            loop {
                let n = out.read(&mut buf[filled..]).unwrap_or(0);
                if n == 0 {
                    break;
                }
                if !worked.swap(true, Ordering::Relaxed) {
                    *status.lock().unwrap() = Ok(format!("default sink monitor ({cmd})"));
                }
                filled += n;
                let whole = filled / 8 * 8;
                let now = Instant::now();
                let mut r = ring.lock().unwrap();
                r.arrive(whole / 8, now);
                r.push_interleaved(buf[..whole].chunks_exact(4).map(|s| f32::from_le_bytes(s.try_into().unwrap())), 2);
                drop(r);
                buf.copy_within(whole..filled, 0);
                filled -= whole;
            }
            if worked.load(Ordering::Relaxed) {
                bail!("{cmd} stopped, reconnecting");
            }
        }
        bail!("no system audio: install parec (pulseaudio-utils) or pw-record (pipewire)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_mixes_and_wraps() {
        let mut r = Ring::new(10);
        r.push_interleaved((0..800).map(|i| (i / 2) as f32), 2);
        assert_eq!(r.written, 400);
        let mut out = [0.0; 4];
        assert!(r.read(396, &mut out));
        assert_eq!(out, [396.0, 397.0, 398.0, 399.0]);
        assert!(!r.read(398, &mut out), "not enough yet");
        assert!(!r.read(0, &mut out), "already overwritten");
    }

    /// Packets arrive late by a few milliseconds and stop during silence; still
    /// every sample is found at the time it was played.
    #[test]
    fn samples_keep_their_time() {
        let rate = 48_000u32;
        let mut r = Ring::new(rate);
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        // A click every half second; from 3 to 4.5 s nothing is captured.
        let click = |i: u64| if i % (rate as u64 / 2) < 48 { 1.0 } else { 0.0 };
        for p in 0..800u64 {
            if (300..450).contains(&p) {
                continue;
            }
            r.arrive(480, t0 + ms((p + 1) * 10 + p * 7 % 5));
            (0..480).for_each(|k| r.push(click(p * 480 + k), 0.0));
        }
        for at in [1.0, 2.5, 5.0, 7.5] {
            let (mid, side) = r.stereo(t0 + Duration::from_secs_f64(at - 0.1), net::RATE as usize / 5, 1.0).unwrap();
            let first = mid.iter().position(|v| *v > 0.5).unwrap() as f64 / net::RATE as f64;
            assert!((first - 0.1).abs() < 0.006, "the click at {at} is {:.1} ms off", (first - 0.1) * 1000.0);
            assert!(side.iter().all(|v| *v == 0.0));
        }
        assert!(r.stereo(t0 + ms(7950), net::RATE as usize, 1.0).is_none(), "not played yet");
    }
}

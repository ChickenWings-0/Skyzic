//! Brings the singer forward. Voices are mixed into the middle and hold their
//! notes, so what differs between left and right, and what only clicks, is
//! turned down before the net listens.

use super::net::RATE;
use rustfft::{FftPlanner, num_complex::Complex};
use std::f32::consts::{PI, TAU};

const FFT: usize = 2048;
const HOP: usize = 512;
const BINS: usize = FFT / 2 + 1;

/// Two views of the same voice, which fail in different places: the soft one also
/// loses the drums, the plain one keeps more of the consonants.
pub struct Views {
    pub soft: Vec<f32>,
    pub plain: Vec<f32>,
}

pub fn isolate(mid: &[f32], side: &[f32]) -> Views {
    let n = mid.len();
    let mut plan = FftPlanner::new();
    let (go, back) = (plan.plan_fft_forward(FFT), plan.plan_fft_inverse(FFT));
    let window: Vec<f32> = (0..FFT).map(|i| 0.5 - 0.5 * (TAU * i as f32 / FFT as f32).cos()).collect();
    let frames = n / HOP + 1;
    let half = (FFT / 2) as isize;
    let get = |s: &[f32], i: isize| if (0..n as isize).contains(&i) { s[i as usize] } else { 0.0 };

    let mut middle = vec![Complex::<f32>::default(); frames * BINS];
    let mut keep = vec![0.0f32; frames * BINS];
    let mut buf = vec![Complex::default(); FFT];
    for f in 0..frames {
        // Both real signals in one transform.
        for (k, b) in buf.iter_mut().enumerate() {
            let i = (f * HOP + k) as isize - half;
            *b = Complex::new(get(mid, i), get(side, i)) * window[k];
        }
        go.process(&mut buf);
        for k in 0..BINS {
            let (a, b) = (buf[k], buf[(FFT - k) % FFT].conj());
            let (m, s) = ((a + b) * 0.5, (a - b) * Complex::new(0.0, -0.5));
            let (l, r) = ((m + s).norm(), (m - s).norm());
            let hz = k as f32 * RATE as f32 / FFT as f32;
            let sung = if hz > 90.0 && hz < 9000.0 { 1.0 } else { 0.05 };
            middle[f * BINS + k] = m;
            keep[f * BINS + k] = (1.0 - 2.0 * s.norm() / (l + r + 1e-9)).clamp(0.0, 1.0) * sung;
        }
    }
    // How much a cell is part of a held note: compare its neighbours in time
    // with those in pitch.
    let loud: Vec<f32> = middle.iter().zip(&keep).map(|(m, k)| m.norm() * k).collect();
    let mut held = vec![0.0f32; loud.len()];
    let mut sum = vec![0.0f32; BINS];
    for f in 0..frames + 8 {
        if f < frames {
            sum.iter_mut().zip(&loud[f * BINS..]).for_each(|(s, v)| *s += v);
        }
        if f >= 17 {
            sum.iter_mut().zip(&loud[(f - 17) * BINS..]).for_each(|(s, v)| *s -= v);
        }
        if f >= 8 {
            held[(f - 8) * BINS..][..BINS].iter_mut().zip(&sum).for_each(|(h, s)| *h = s.max(0.0) / 17.0);
        }
    }
    let mut soft = vec![0.0f32; loud.len()];
    let mut plain = vec![0.0f32; loud.len()];
    for f in 0..frames {
        let row = &loud[f * BINS..][..BINS];
        let mut near: f32 = row[..15].iter().sum();
        for k in 0..BINS {
            if k + 15 < BINS {
                near += row[k + 15];
            }
            if k > 15 {
                near -= row[k - 16];
            }
            let (t, v, i) = (held[f * BINS + k].powi(2), (near.max(0.0) / 31.0).powi(2), f * BINS + k);
            soft[i] = keep[i] * (t / (t + v + 1e-9)).clamp(0.1, 1.0).sqrt();
            plain[i] = keep[i] * keep[i];
        }
    }
    let mut out = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut weight = vec![1e-6f32; n];
    for f in 0..frames {
        // Again two at once: one comes back as the real part, one as the other.
        for k in 0..FFT {
            let (j, m) = if k < BINS { (k, middle[f * BINS + k]) } else { (FFT - k, middle[f * BINS + FFT - k].conj()) };
            let i = f * BINS + j;
            buf[k] = m * soft[i] + Complex::new(0.0, 1.0) * m * plain[i];
        }
        back.process(&mut buf);
        for (k, b) in buf.iter().enumerate() {
            let i = (f * HOP + k) as isize - half;
            if (0..n as isize).contains(&i) {
                let i = i as usize;
                out[0][i] += b.re * window[k] / FFT as f32;
                out[1][i] += b.im * window[k] / FFT as f32;
                weight[i] += window[k] * window[k];
            }
        }
    }
    let [mut soft, mut plain] = out;
    for v in [&mut soft, &mut plain] {
        v.iter_mut().zip(&weight).for_each(|(v, w)| *v /= w);
    }
    Views { soft, plain }
}

/// Reach of the resampling filter in samples of the slower rate.
const REACH: f64 = 12.0;

/// `n` samples at the rate of the net, the first at `from` samples of `x`.
pub fn resample(x: &[f32], rate: f64, from: f64, n: usize) -> Vec<f32> {
    let step = rate / RATE as f64;
    let cut = 0.92 * (1.0 / step).min(1.0);
    let wide = REACH / cut;
    // The filter, finely sampled.
    let fine = 256.0;
    let table: Vec<f32> = (0..(wide * fine) as usize + 2)
        .map(|i| {
            let t = i as f64 / fine;
            let u = (t / wide).min(1.0);
            let a = PI as f64 * t * cut;
            let sinc = if a < 1e-9 { 1.0 } else { a.sin() / a };
            (cut * sinc * (0.42 + 0.5 * (PI as f64 * u).cos() + 0.08 * (2.0 * PI as f64 * u).cos())) as f32
        })
        .collect();
    (0..n)
        .map(|i| {
            let at = from + i as f64 * step;
            let (a, b) = ((at - wide).ceil().max(0.0) as usize, ((at + wide).floor() + 1.0).clamp(0.0, x.len() as f64) as usize);
            (a..b.max(a)).map(|k| x[k] * table[((k as f64 - at).abs() * fine + 0.5) as usize]).sum()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, rate: u32, n: usize) -> Vec<f32> {
        (0..n).map(|i| (TAU * hz * i as f32 / rate as f32).sin()).collect()
    }
    fn power(x: &[f32]) -> f32 {
        x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32
    }

    #[test]
    fn the_middle_stays_and_the_sides_go() {
        let n = RATE as usize * 2;
        let (voice, guitar) = (tone(440.0, RATE, n), tone(1250.0, RATE, n));
        // The voice is in the middle; the guitar only on the left.
        let mid: Vec<f32> = voice.iter().zip(&guitar).map(|(a, b)| a + b * 0.5).collect();
        let side: Vec<f32> = guitar.iter().map(|b| b * 0.5).collect();
        let v = isolate(&mid, &side);
        for (x, name) in [(&v.soft, "soft"), (&v.plain, "plain")] {
            let x = &x[4000..n - 4000];
            let part = |t: &[f32]| 2.0 * x.iter().zip(&t[4000..]).map(|(a, b)| a * b).sum::<f32>() / x.len() as f32;
            assert!(part(&voice) > 0.85, "{name}: {}", part(&voice));
            assert!(part(&guitar).abs() < 0.05, "{name}: {}", part(&guitar));
        }
    }

    #[test]
    fn resampling_keeps_music_and_its_time() {
        let x = tone(1000.0, 48_000, 48_000);
        let y = resample(&x, 48_000.0, 4800.0, 15_000);
        let want: Vec<f32> = (0..15_000).map(|i| (TAU as f64 * 1000.0 * (0.1 + i as f64 / RATE as f64)).sin() as f32).collect();
        let off: Vec<f32> = y.iter().zip(&want).map(|(a, b)| a - b).collect();
        assert!(power(&off) < 1e-4, "{}", power(&off));
        // Sounds too high for the lower rate must not fold back.
        let y = resample(&tone(15_000.0, 48_000, 48_000), 48_000.0, 4800.0, 15_000);
        assert!(power(&y) < 1e-4, "{}", power(&y));
    }
}

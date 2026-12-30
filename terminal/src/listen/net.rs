//! A small neural network that hears which speech sounds are sung: the model of
//! Huang & Benetos, "LyricsAlignment-Multilingual" (MIT), with its matrices
//! packed into 8 bits. It runs on the processor, about 30 times a second of music.

use rustfft::{Fft, FftPlanner, num_complex::Complex};
use std::{f32::consts::TAU, sync::Arc};

/// Samples a second the net expects.
pub const RATE: u32 = 22_050;
/// Samples from one answer to the next.
pub const STEP: usize = 768;
/// Speech sounds, then a space between words, "unknown" and "nothing new".
pub const SOUNDS: usize = 72;
pub const BLANK: usize = 71;

const FFT: usize = 512;
const HOP: usize = 256;
const MELS: usize = 128;
const CH: usize = 32;
const WIDE: usize = 256;

static WEIGHTS: &[u8] = include_bytes!("../../assets/listen/voice.bin");

struct Matrix {
    rows: usize,
    cols: usize,
    w: Vec<f32>,
}

struct Norm {
    k: Vec<f32>,
    b: Vec<f32>,
}

struct Conv {
    w: Vec<f32>,
    b: Vec<f32>,
}

struct Lstm {
    input: Matrix,
    /// Only the first pair remembers; the net was trained so that the others see
    /// one moment at a time.
    back: Option<Matrix>,
    b: Vec<f32>,
}

struct Reader(&'static [u8]);

impl Reader {
    fn take(&mut self, n: usize) -> &'static [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    fn small(&mut self, n: usize) -> Vec<f32> {
        self.take(n * 4).as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
    }
    fn big(&mut self, rows: usize, cols: usize) -> Matrix {
        let scale = self.small(rows);
        let q = self.take(rows * cols);
        Matrix { rows, cols, w: q.iter().enumerate().map(|(i, v)| *v as i8 as f32 * scale[i / cols]).collect() }
    }
}

pub struct Net {
    first: Conv,
    blocks: [(Norm, Conv); 2],
    join: (Matrix, Vec<f32>),
    layers: [[Lstm; 2]; 3],
    last: (Matrix, Vec<f32>),
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    mels: Vec<(usize, Vec<f32>)>,
}

impl Default for Net {
    fn default() -> Self {
        let mut r = Reader(WEIGHTS);
        assert_eq!(r.take(4), b"BSV1");
        let first = Conv { w: r.small(CH * 9), b: r.small(CH) };
        let blocks = std::array::from_fn(|_| {
            let norm = Norm { k: r.small(MELS), b: r.small(MELS) };
            (norm, Conv { w: r.small(CH * CH * 9), b: r.small(CH) })
        });
        let join = (r.big(WIDE, CH * MELS / 2), r.small(WIDE));
        let layers = std::array::from_fn(|l| {
            std::array::from_fn(|_| Lstm {
                input: r.big(WIDE * 4, if l == 0 { WIDE } else { WIDE * 2 }),
                back: (l == 0).then(|| r.big(WIDE * 4, WIDE)),
                b: r.small(WIDE * 4),
            })
        });
        let last = (r.big(SOUNDS, WIDE * 2), r.small(SOUNDS));
        assert!(r.0.is_empty());
        Self {
            first,
            blocks,
            join,
            layers,
            last,
            fft: FftPlanner::new().plan_fft_forward(FFT),
            window: (0..FFT).map(|i| 0.5 - 0.5 * (TAU * i as f32 / FFT as f32).cos()).collect(),
            mels: filters(),
        }
    }
}

/// Triangles on the mel scale: the first bin and the weights of each.
fn filters() -> Vec<(usize, Vec<f32>)> {
    let top = 2595.0 * (1.0 + 11_025.0f64 / 700.0).log10();
    let f: Vec<f64> = (0..MELS + 2).map(|i| 700.0 * (10f64.powf(top * i as f64 / (MELS + 1) as f64 / 2595.0) - 1.0)).collect();
    let bin = 11_025.0 / (FFT / 2) as f64;
    (0..MELS)
        .map(|m| {
            let w = |k: usize| ((k as f64 * bin - f[m]) / (f[m + 1] - f[m])).min((f[m + 2] - k as f64 * bin) / (f[m + 2] - f[m + 1])).max(0.0) as f32;
            let a = (0..=FFT / 2).find(|k| w(*k) > 0.0).unwrap_or(0);
            (a, (a..=FFT / 2).map(w).take_while(|v| *v > 0.0).collect())
        })
        .collect()
}

impl Net {
    /// Log likelihood of every sound, one row for each [`STEP`] samples.
    pub fn hear(&self, samples: &[f32]) -> Vec<[f32; SOUNDS]> {
        let t = samples.len() / HOP + 1;
        let n = t / 3;
        if n == 0 || samples.len() < FFT {
            return Vec::new();
        }
        let x = self.spectrum(samples, t);
        let mut x = convolve(&self.first, &x, 1, t);
        x.iter_mut().for_each(|v| *v = v.max(0.0));
        let rest = x.clone();
        for (norm, conv) in &self.blocks {
            normalise(norm, &mut x, t);
            x.iter_mut().for_each(|v| *v = gelu(*v));
            x = convolve(conv, &x, CH, t);
        }
        x.iter_mut().zip(&rest).for_each(|(a, b)| *a += b);

        // The loudest of each 2 x 3 cells, then everything about a moment in one row.
        let mut rows = vec![0.0f32; n * WIDE];
        let mut cells = vec![0.0f32; CH * MELS / 2];
        for (i, row) in rows.as_chunks_mut::<WIDE>().0.iter_mut().enumerate() {
            for c in 0..CH {
                for m in 0..MELS / 2 {
                    let at = |f: usize| &x[(c * MELS + f) * t + i * 3..][..3];
                    cells[c * MELS / 2 + m] = at(m * 2).iter().chain(at(m * 2 + 1)).fold(f32::MIN, |a, b| a.max(*b));
                }
            }
            multiply(&self.join.0, &cells, row);
            row.iter_mut().zip(&self.join.1).for_each(|(a, b)| *a += b);
        }
        let mut wide = WIDE;
        for pair in &self.layers {
            let mut out = vec![0.0f32; n * WIDE * 2];
            for (d, l) in pair.iter().enumerate() {
                l.run(&rows, wide, d == 1, &mut out, d * WIDE);
            }
            (rows, wide) = (out, WIDE * 2);
        }
        rows.chunks_exact(wide)
            .map(|row| {
                let mut o = [0.0f32; SOUNDS];
                multiply(&self.last.0, row, &mut o);
                o.iter_mut().zip(&self.last.1).for_each(|(a, b)| *a += b);
                let top = o.iter().fold(f32::MIN, |a, b| a.max(*b));
                let sum = top + o.iter().map(|v| (v - top).exp()).sum::<f32>().ln();
                o.map(|v| v - sum)
            })
            .collect()
    }

    /// Mel spectrum, laid out as [mel][time].
    fn spectrum(&self, s: &[f32], t: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; MELS * t];
        let mut buf = vec![Complex::default(); FFT];
        let mut scratch = vec![Complex::default(); self.fft.get_inplace_scratch_len()];
        let last = s.len() as isize - 1;
        for i in 0..t {
            for (k, b) in buf.iter_mut().enumerate() {
                // The ends are mirrored, as they were when the net learned.
                let j = ((i * HOP + k) as isize - (FFT / 2) as isize).abs();
                let j = if j > last { 2 * last - j } else { j };
                *b = Complex::new(s[j.clamp(0, last) as usize] * self.window[k], 0.0);
            }
            self.fft.process_with_scratch(&mut buf, &mut scratch);
            for (m, (a, w)) in self.mels.iter().enumerate() {
                out[m * t + i] = w.iter().zip(&buf[*a..]).map(|(w, c)| w * c.norm_sqr()).sum();
            }
        }
        out
    }
}

impl Lstm {
    fn run(&self, rows: &[f32], wide: usize, backwards: bool, out: &mut [f32], at: usize) {
        let n = rows.len() / wide;
        let (mut h, mut c) = (vec![0.0f32; WIDE], vec![0.0f32; WIDE]);
        let (mut g, mut m) = (vec![0.0f32; WIDE * 4], vec![0.0f32; WIDE * 4]);
        let sigmoid = |x: f32| 1.0 / (1.0 + (-x).exp());
        for i in 0..n {
            let i = if backwards { n - 1 - i } else { i };
            multiply(&self.input, &rows[i * wide..][..wide], &mut g);
            if let Some(back) = &self.back {
                multiply(back, &h, &mut m);
                g.iter_mut().zip(&m).for_each(|(a, b)| *a += b);
            } else {
                c.fill(0.0);
            }
            g.iter_mut().zip(&self.b).for_each(|(a, b)| *a += b);
            for k in 0..WIDE {
                c[k] = sigmoid(g[WIDE + k]) * c[k] + sigmoid(g[k]) * g[WIDE * 2 + k].tanh();
                h[k] = sigmoid(g[WIDE * 3 + k]) * c[k].tanh();
            }
            out[i * WIDE * 2 + at..][..WIDE].copy_from_slice(&h);
        }
    }
}

fn gelu(x: f32) -> f32 {
    // Abramowitz and Stegun 7.1.26 for the error function.
    let z = x.abs() * std::f32::consts::FRAC_1_SQRT_2;
    let k = 1.0 / (1.0 + 0.327_591_1 * z);
    let poly = k * (0.254_829_6 + k * (-0.284_496_74 + k * (1.421_413_7 + k * (-1.453_152 + k * 1.061_405_4))));
    let erf = (1.0 - poly * (-z * z).exp()).copysign(x);
    0.5 * x * (1.0 + erf)
}

/// Bring the mels of each channel and moment to a common scale.
fn normalise(n: &Norm, x: &mut [f32], t: usize) {
    let (mut mean, mut var) = (vec![0.0f32; t], vec![0.0f32; t]);
    for ch in x.chunks_exact_mut(MELS * t) {
        mean.fill(0.0);
        var.fill(0.0);
        for row in ch.chunks_exact(t) {
            mean.iter_mut().zip(row).for_each(|(m, v)| *m += v);
        }
        mean.iter_mut().for_each(|m| *m /= MELS as f32);
        for row in ch.chunks_exact(t) {
            var.iter_mut().zip(row).zip(&mean).for_each(|((a, v), m)| *a += (v - m) * (v - m));
        }
        var.iter_mut().for_each(|v| *v = 1.0 / (*v / MELS as f32 + 1e-5).sqrt());
        for (row, (k, b)) in ch.chunks_exact_mut(t).zip(n.k.iter().zip(&n.b)) {
            for ((v, m), s) in row.iter_mut().zip(&mean).zip(&var) {
                *v = (*v - m) * s * k + b;
            }
        }
    }
}

/// A 3 x 3 convolution with zeros around the edges.
fn convolve(c: &Conv, x: &[f32], from: usize, t: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; CH * MELS * t];
    for (o, plane) in out.chunks_exact_mut(MELS * t).enumerate() {
        plane.fill(c.b[o]);
        for i in 0..from {
            let k = &c.w[(o * from + i) * 9..][..9];
            for f in 0..MELS {
                let row = &mut plane[f * t..][..t];
                for df in 0..3usize {
                    let g = f + df;
                    if (1..=MELS).contains(&g) {
                        blend(row, &x[(i * MELS + g - 1) * t..][..t], [k[df * 3], k[df * 3 + 1], k[df * 3 + 2]]);
                    }
                }
            }
        }
    }
    out
}

macro_rules! fast {
    ($(#[$m:meta])* fn $name:ident / $slow:ident ($($a:ident: $t:ty),*) $body:block) => {
        #[inline(always)]
        fn $slow($($a: $t),*) $body
        $(#[$m])*
        #[inline]
        fn $name($($a: $t),*) {
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma")]
                unsafe fn wide($($a: $t),*) { $slow($($a),*) }
                if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
                    // Safe: the processor was just asked.
                    return unsafe { wide($($a),*) };
                }
            }
            $slow($($a),*)
        }
    };
}

fast! {
    /// row[t] += k0 x[t-1] + k1 x[t] + k2 x[t+1]
    fn blend / blend_plain(row: &mut [f32], x: &[f32], k: [f32; 3]) {
        let t = row.len();
        for (r, x) in row.iter_mut().zip(x) {
            *r += k[1] * x;
        }
        for (r, x) in row[1..].iter_mut().zip(x) {
            *r += k[0] * x;
        }
        for (r, x) in row[..t - 1].iter_mut().zip(&x[1..]) {
            *r += k[2] * x;
        }
    }
}

fast! {
    /// out = m x
    fn multiply / multiply_plain(m: &Matrix, x: &[f32], out: &mut [f32]) {
        debug_assert!(x.len() == m.cols && out.len() == m.rows);
        for (o, row) in out.iter_mut().zip(m.w.chunks_exact(m.cols)) {
            let mut sum = [0.0f32; 32];
            for (a, b) in row.as_chunks::<32>().0.iter().zip(x.as_chunks::<32>().0) {
                for k in 0..32 {
                    sum[k] += a[k] * b[k];
                }
            }
            *o = sum.iter().sum();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_likelihoods() {
        let net = Net::default();
        let s: Vec<f32> = (0..RATE as usize).map(|i| (i as f32 * 0.05).sin() * 0.1 + (i as f32 * 0.31).sin() * 0.05).collect();
        let out = net.hear(&s);
        assert_eq!(out.len(), (RATE as usize / HOP + 1) / 3);
        assert!(out.iter().all(|r| (r.iter().map(|v| v.exp()).sum::<f32>() - 1.0).abs() < 1e-3));
        assert!(net.hear(&s[..100]).is_empty());
    }

    /// The same music through the original: REF names a folder with both.
    #[test]
    #[ignore]
    fn agrees_with_the_original() {
        let dir = std::env::var("REF").unwrap();
        let read = |n: &str| -> Vec<f32> { std::fs::read(format!("{dir}/{n}")).unwrap().as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect() };
        let (x, y) = (read("ref_in.f32"), read("ref_out.f32"));
        let net = Net::default();
        let from = std::time::Instant::now();
        let out = net.hear(&x);
        println!("{:.0} ms for {:.0} s of music", from.elapsed().as_secs_f32() * 1000.0, x.len() as f32 / RATE as f32);
        let worst = out.iter().flatten().zip(&y).map(|(a, b)| (a.exp() - b.exp()).abs()).fold(0.0, f32::max);
        println!("{} rows, largest difference {worst}", out.len());
        assert!(out.len() * SOUNDS == y.len() && worst < 0.01);
    }
}

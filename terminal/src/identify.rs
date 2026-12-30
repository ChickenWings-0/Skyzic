//! Optional fingerprinting through AudD, for audio with no usable metadata.
//! Runs only when the user presses `i` and has set AUDD_API_TOKEN.

use crate::net;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::time::Instant;

pub const SNIPPET_SECS: f32 = 5.0;

#[derive(Clone, Debug)]
pub struct Match {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    /// Song position at `at`, when the service reported one.
    pub position: Option<f64>,
    pub at: Instant,
}

pub fn token() -> Option<String> {
    std::env::var("AUDD_API_TOKEN").ok().filter(|t| !t.trim().is_empty())
}

/// `captured` is when the snippet ended.
pub fn identify(samples: &[f32], rate: u32, captured: Instant, token: &str) -> Result<Option<Match>> {
    let wav = encode_wav(samples, rate);
    let boundary = "----beatscope7f3a91c2";
    let mut body = Vec::with_capacity(wav.len() + 512);
    for (name, value) in [("api_token", token), ("return", "apple_music")] {
        body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").bytes());
    }
    body.extend(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"clip.wav\"\r\nContent-Type: audio/wav\r\n\r\n").bytes(),
    );
    body.extend(&wav);
    body.extend(format!("\r\n--{boundary}--\r\n").bytes());

    let mut res = net::agent()
        .post("https://api.audd.io/")
        .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
        .send(&body[..])
        .context("contact AudD")?;
    let v: Value = serde_json::from_str(&res.body_mut().read_to_string()?).context("parse AudD response")?;
    parse(&v, samples.len() as f64 / rate as f64, captured)
}

fn parse(v: &Value, snippet: f64, captured: Instant) -> Result<Option<Match>> {
    if v["status"] != "success" {
        bail!("AudD: {}", v["error"]["error_message"].as_str().unwrap_or("request rejected"));
    }
    let r = &v["result"];
    let s = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
    if s("title").is_empty() {
        return Ok(None);
    }
    // "timecode" is where in the song the snippet starts, as mm:ss.
    let position = r["timecode"].as_str().and_then(|t| {
        t.split(':').try_fold(0.0, |acc, p| p.parse::<f64>().ok().map(|n| acc * 60.0 + n))
    });
    Ok(Some(Match {
        title: s("title"),
        artist: s("artist"),
        album: s("album"),
        genre: r["apple_music"]["genreNames"][0].as_str().unwrap_or_default().to_owned(),
        position: position.map(|p| p + snippet),
        at: captured,
    }))
}

/// 16-bit mono WAV.
fn encode_wav(samples: &[f32], rate: u32) -> Vec<u8> {
    // Quiet system volume should not hurt recognition.
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let gain = if peak > 1e-5 { 0.9 / peak } else { 1.0 };
    let len = samples.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + len as usize);
    w.extend(b"RIFF");
    w.extend((36 + len).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(rate.to_le_bytes());
    w.extend((rate * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(len.to_le_bytes());
    for s in samples {
        w.extend((((s * gain).clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_matches_data() {
        let w = encode_wav(&[0.0, 0.5, -0.5], 48_000);
        assert_eq!(w.len(), 44 + 6);
        assert_eq!(&w[40..44], 6u32.to_le_bytes());
        assert_eq!(i16::from_le_bytes([w[46], w[47]]), (0.9f32 * 32767.0).round() as i16);
    }

    #[test]
    fn audd_responses() {
        let now = Instant::now();
        let ok = serde_json::json!({"status":"success","result":{"artist":"A","title":"T","timecode":"01:05","apple_music":{"genreNames":["Pop","Music"]}}});
        let m = parse(&ok, 5.0, now).unwrap().unwrap();
        assert_eq!((m.position, m.genre.as_str()), (Some(70.0), "Pop"));
        assert!(parse(&serde_json::json!({"status":"success","result":null}), 5.0, now).unwrap().is_none());
        assert!(parse(&serde_json::json!({"status":"error","error":{"error_message":"bad token"}}), 5.0, now).is_err());
    }
}

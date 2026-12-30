//! How words sound: spelling to the speech sounds the net was taught.

use super::net::{BLANK, SOUNDS};
use std::{collections::HashMap, io::Read, sync::OnceLock};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// The sounds of the net in its own order.
const NAMES: [&str; 70] = [
    "a", "aɪ", "aʊ", "b", "d", "dʒ", "e", "ee", "eɪ", "eː", "f", "h", "i", "iː", "j", "k", "l", "m", "n", "o", "oʊ", "oː", "p", "r", "s", "ss", "t", "ts", "tʃ", "tː", "u", "uː", "v",
    "w", "x", "y", "z", "æ", "ç", "ð", "ŋ", "ɐ", "ɑː", "ɑːɹ", "ɑ̃", "ɔ", "ɔː", "ɔ̃", "ə", "ɚ", "ɛ", "ɛ̃", "ɜ", "ɜː", "ɡ", "ɣ", "ɪ", "ɲ", "ɹ", "ɾ", "ʁ", "ʃ", "ʊ", "ʊɹ", "ʌ", "ʒ", "ʝ",
    "β", "θ", " ",
];
/// Between two words.
pub const SPACE: u8 = 69;
/// Something that cannot be read aloud.
pub const UNKNOWN: u8 = 70;
const _: () = assert!(SOUNDS == 72 && BLANK == 71);

/// Romanised Hindi and Punjabi words that English does not have, or hardly.
const DESI: &str = " hai hain tu tum mai mein mera meri mere tera teri tere ka ki ke ko kaa nahi nahin nai na kya kyu kyun jo ye yeh woh wo aur bhi dil pyar pyaar ishq raat raatein din jaan jab tab kab \
 hoon hu hun toh se sa pe si da di de nu ni nu vich kude jatt sohni sohniye mainu tainu tenu menu kar karke karo karta kare karde haan gaya gayi gaye raha rahi rahe tha thi thhe hoga hogi apna apni apne \
 sab kuch koi kaise kaisa kahan yahan wahan yaar yaara baby chal chalo aaja aja aa ja jaa le lena dekh dekho dekha bol bolo saath bina zindagi duniya aankhen aankhon nazar mujhe tujhe mujhko tujhko humko \
 humne tune maine usne isne uski iski uska iska unka mere rab rabba ohdi ohda ohnu saari sara saara vi hi ek do teen char paisa ladki kudi munda gabru akh akhiyan ghar gaddi kali kala ";

fn id(name: &str) -> u8 {
    NAMES.iter().position(|n| *n == name).expect("a sound of the net") as u8
}

fn ids(names: &str, out: &mut Vec<u8>) {
    out.extend(names.split_whitespace().map(id));
}

/// The CMU Pronouncing Dictionary, one character for each sound.
fn english() -> &'static HashMap<String, Vec<u8>> {
    static BOOK: OnceLock<HashMap<String, Vec<u8>>> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut s = String::new();
        flate2::read::GzDecoder::new(&include_bytes!("../../assets/listen/english.gz")[..]).read_to_string(&mut s).expect("the dictionary is whole");
        s.lines().filter_map(|l| l.split_once(' ')).map(|(w, p)| (w.to_owned(), p.bytes().map(|b| b - b'0').collect())).collect()
    })
}

/// A word without the marks around it, in small letters.
fn bare(w: &str) -> String {
    w.nfc().flat_map(char::to_lowercase).map(|c| if c == '’' { '\'' } else { c }).filter(|c| c.is_alphanumeric() || is_combining_mark(*c) || *c == '\'').collect::<String>().trim_matches('\'').to_owned()
}

/// The sounds of every word of a song. What a word is taken for depends on the
/// words around it: "main" is one thing in English and another in Hindi.
pub fn read(lines: &[Vec<&str>]) -> Vec<Vec<Vec<u8>>> {
    let book = english();
    let desi = |w: &str| DESI.contains(&format!(" {w} "));
    let latin = |w: &str| w.chars().next().is_some_and(|c| c.is_alphabetic() && (c as u32) < 0x250);
    let all: Vec<Vec<String>> = lines.iter().map(|l| l.iter().map(|w| bare(w)).collect()).collect();
    let words: Vec<&String> = all.iter().flatten().filter(|w| latin(w)).collect();
    let share = |f: &dyn Fn(&str) -> bool| words.iter().filter(|w| f(w)).count() as f32 / words.len().max(1) as f32;
    let indian = share(&|w| desi(w)) > 0.18 || all.iter().flatten().any(|w| w.chars().any(|c| indic(c).is_some()));
    let foreign = !indian && share(&|w| book.contains_key(w)) < 0.75;
    all.iter()
        .map(|l| {
            let here = l.iter().filter(|w| latin(w)).count().max(1);
            let hindi = indian && l.iter().filter(|w| desi(w)).count() * 5 >= here;
            l.iter()
                .map(|w| {
                    let known = if foreign || indian && desi(w) || hindi && w.len() < 4 { None } else { book.get(w.as_str()) };
                    let s = match known {
                        Some(s) => s.clone(),
                        None if w.chars().any(|c| indic(c).is_some()) => brahmic(w),
                        None => spelled(w),
                    };
                    if s.is_empty() { vec![UNKNOWN] } else { s }
                })
                .collect()
        })
        .collect()
}

/// Place in its block of a letter of an Indian script. Devanagari, Gurmukhi and
/// seven others keep the same letters at the same places.
fn indic(c: char) -> Option<u32> {
    let c = c as u32;
    (0x900..0xD80).contains(&c).then_some(c & 0x7F)
}

fn brahmic(w: &str) -> Vec<u8> {
    #[derive(Default)]
    struct Beat {
        start: String,
        /// `None`: the short a that every consonant carries.
        vowel: Option<&'static str>,
        /// Joined to the next consonant, without a vowel.
        bare: bool,
        nasal: bool,
    }
    let consonant = |i: u32| {
        Some(match i {
            0x15 | 0x16 | 0x58 => "k",
            0x17 | 0x18 => "ɡ",
            0x19 => "ŋ",
            0x1A | 0x1B => "tʃ",
            0x1C | 0x1D => "dʒ",
            0x1E => "ɲ",
            0x1F | 0x20 | 0x24 | 0x25 => "t",
            0x21 | 0x22 | 0x26 | 0x27 => "d",
            0x23 | 0x28 | 0x29 => "n",
            0x2A | 0x2B => "p",
            0x2C | 0x2D => "b",
            0x2E => "m",
            0x2F | 0x5F => "j",
            0x30 | 0x31 => "r",
            0x32..=0x34 => "l",
            0x35 => "v",
            0x36 | 0x37 => "ʃ",
            0x38 => "s",
            0x39 => "h",
            0x59 => "x",
            0x5A => "ɣ",
            0x5B => "z",
            0x5C | 0x5D => "ɾ",
            0x5E => "f",
            _ => return None,
        })
    };
    let vowel = |i: u32| {
        Some(match i {
            0x05 => "ə",
            0x06 | 0x3E => "ɑː",
            0x07 | 0x3F => "ɪ",
            0x08 | 0x40 => "iː",
            0x09 | 0x41 => "ʊ",
            0x0A | 0x42 => "uː",
            0x0B | 0x43 => "r ɪ",
            0x0D | 0x45 => "æ",
            0x0E | 0x0F | 0x46 | 0x47 => "eː",
            0x10 | 0x48 => "ɛ",
            0x11 | 0x49 => "ɔ",
            0x12 | 0x13 | 0x4A | 0x4B => "oː",
            0x14 | 0x4C => "ɔː",
            _ => return None,
        })
    };
    let mut beats: Vec<Beat> = Vec::new();
    for i in w.chars().filter_map(indic) {
        if let Some(c) = consonant(i) {
            beats.push(Beat { start: c.into(), ..Default::default() });
        } else if let Some(v) = vowel(i) {
            match beats.last_mut() {
                Some(b) if i >= 0x3E => b.vowel = Some(v),
                _ => beats.push(Beat { vowel: Some(v), ..Default::default() }),
            }
        } else if let Some(b) = beats.last_mut() {
            match i {
                0x4D => b.bare = true,
                0x01 | 0x02 | 0x70 => b.nasal = true,
                // The dot below makes room for sounds from Persian.
                0x3C => b.start = match b.start.as_str() { "k" => "x", "ɡ" => "ɣ", "dʒ" => "z", "p" => "f", "d" => "ɾ", s => s }.into(),
                _ => {}
            }
        }
    }
    // The short a falls silent at the end of a word, and between two syllables
    // that can do without it.
    let n = beats.len();
    let voiced = |b: &Beat| b.vowel.is_some() || !b.bare;
    for i in (1..n).rev() {
        let quiet = beats[i].vowel.is_none() && !beats[i].bare && !beats[i].nasal && voiced(&beats[i - 1]) && (i + 1 == n || i + 1 < n && voiced(&beats[i + 1]) && !beats[i + 1].start.is_empty());
        if quiet {
            beats[i].bare = true;
        }
    }
    let mut out = Vec::new();
    for (i, b) in beats.iter().enumerate() {
        ids(&b.start, &mut out);
        ids(b.vowel.unwrap_or(if b.bare { "" } else { "ə" }), &mut out);
        if b.nasal {
            ids(match beats.get(i + 1).map(|n| n.start.as_str()) { Some("p" | "b" | "m") => "m", Some("k" | "ɡ") | None => "ŋ", _ => "n" }, &mut out);
        }
    }
    out
}

/// Read as it is written, which suits Hindi in Latin letters and most of Europe.
fn spelled(w: &str) -> Vec<u8> {
    const PAIRS: [(&str, &str); 24] = [
        ("chh", "tʃ"), ("sch", "ʃ"), ("aa", "ɑː"), ("ee", "iː"), ("oo", "uː"), ("ai", "ɛ"), ("au", "ɔː"), ("ou", "u"), ("ch", "tʃ"), ("sh", "ʃ"), ("kh", "k"), ("gh", "ɡ"), ("th", "t"),
        ("dh", "d"), ("ph", "f"), ("bh", "b"), ("jh", "dʒ"), ("qu", "k"), ("ng", "ŋ"), ("ck", "k"), ("ce", "s e"), ("ci", "s i"), ("x", "k s"), ("ñ", "ɲ"),
    ];
    let w: String = w.chars().map(|c| if c == 'ñ' { "ñ".into() } else { c.nfd().filter(|c| !is_combining_mark(*c)).collect::<String>() }).collect();
    let mut out = Vec::new();
    let mut rest = w.as_str();
    while let Some(c) = rest.chars().next() {
        if let Some((a, s)) = PAIRS.iter().find(|(a, _)| rest.starts_with(a)) {
            ids(s, &mut out);
            rest = &rest[a.len()..];
            continue;
        }
        let last = rest.len() == c.len_utf8();
        rest = &rest[c.len_utf8()..];
        let s = match c {
            'c' | 'q' => "k",
            'g' => "ɡ",
            'j' => "dʒ",
            'w' => "v",
            'y' if last => "iː",
            'y' => "j",
            'a' | 'b' | 'd' | 'e' | 'f' | 'h' | 'i' | 'k' | 'l' | 'm' | 'n' | 'o' | 'p' | 'r' | 's' | 't' | 'u' | 'v' | 'z' => {
                ids(c.encode_utf8(&mut [0; 4]), &mut out);
                continue;
            }
            _ => continue,
        };
        ids(s, &mut out);
    }
    // Two of a kind are one sound.
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(line: &str) -> String {
        let l: Vec<&str> = line.split(' ').collect();
        read(&[l])[0].iter().map(|w| w.iter().map(|s| NAMES.get(*s as usize).copied().unwrap_or("?")).collect::<Vec<_>>().join("·")).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn words_are_read_in_their_own_language() {
        assert_eq!(say("We are made of light!"), "w·iː ɑː·ɹ m·eɪ·d ʌ·v l·aɪ·t");
        assert_eq!(say("दिल है जवाँ"), "d·ɪ·l h·ɛ dʒ·ə·v·ɑː·ŋ");
        // The short a: heard in kamal once, not at its end, and gone in the middle of ladka.
        assert_eq!(say("कमल लड़का ख़ास क्या"), "k·ə·m·ə·l l·ə·ɾ·k·ɑː x·ɑː·s k·j·ɑː");
        assert_eq!(say("ਦਿਲ ਪੰਜਾਬੀ"), "d·ɪ·l p·ə·n·dʒ·ɑː·b·iː");
        assert_eq!(say("tere mere dil mein energy hai"), "t·e·r·e m·e·r·e d·i·l m·e·i·n ɛ·n·ɚ·dʒ·iː h·ɛ");
        assert_eq!(say("सारे talk- 36"), "s·ɑː·r·eː t·ɔː·k ?");
    }

    #[test]
    fn every_sound_exists() {
        assert!(english().len() > 120_000 && english().values().flatten().all(|s| *s < SPACE));
        assert_eq!((id(" "), id("a")), (SPACE, 0));
        assert_eq!(read(&[vec!["", "!!", "漢字"]])[0], vec![vec![UNKNOWN]; 3]);
    }
}

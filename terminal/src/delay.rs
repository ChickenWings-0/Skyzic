//! How much later than the computer thinks its sound is heard.
//!
//! Wireless headphones and speakers play 0.1 to 0.3 s after the sound was sent,
//! and the system does not know it. Everything on screen waits just as long.

use std::{collections::BTreeMap, path::PathBuf};

/// Usual delay of music over Bluetooth, until somebody measures it.
const WIRELESS: i32 = 200;
pub const LONGEST: i32 = 600;
const NAMES: &[&str] = &["bluetooth", "airpods", "buds", "earbuds", "airdopes", "wh-1000", "wf-1000", "soundcore", "hands-free", "wireless"];

pub struct Delays {
    file: Option<PathBuf>,
    /// Milliseconds by the name of the device.
    known: BTreeMap<String, i32>,
    paired: Vec<String>,
}

impl Delays {
    pub fn open() -> Self {
        let file = dirs::cache_dir().map(|d| d.join("beatscope")).filter(|d| std::fs::create_dir_all(d).is_ok()).map(|d| d.join("delays.json"));
        let known = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { file, known, paired: paired() }
    }

    /// Keeps nothing, for the demo and tests.
    pub fn none() -> Self {
        Self { file: None, known: BTreeMap::new(), paired: Vec::new() }
    }

    /// Milliseconds, and whether somebody measured them.
    pub fn of(&self, device: &str) -> (i32, bool) {
        match self.known.get(device) {
            Some(ms) => (*ms, true),
            None => (if self.is_wireless(device) { WIRELESS } else { 0 }, false),
        }
    }

    pub fn is_wireless(&self, device: &str) -> bool {
        let d = device.to_lowercase();
        self.paired.iter().any(|p| p.len() > 2 && d.contains(&p.to_lowercase())) || NAMES.iter().any(|n| d.contains(n))
    }

    pub fn set(&mut self, device: &str, ms: i32) {
        self.known.insert(device.to_owned(), ms.clamp(0, LONGEST));
        if let (Some(f), Ok(json)) = (&self.file, serde_json::to_vec_pretty(&self.known)) {
            let tmp = f.with_extension("tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, f);
            }
        }
    }
}

/// Names of paired Bluetooth devices. Windows may present them as devices of the
/// sound card, so the name is the only thing that gives them away.
#[cfg(windows)]
fn paired() -> Vec<String> {
    use windows::{
        Win32::System::Registry::{HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_BINARY, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW},
        core::{PCWSTR, PWSTR, w},
    };
    let mut out = Vec::new();
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, w!("SYSTEM\\CurrentControlSet\\Services\\BTHPORT\\Parameters\\Devices"), None, KEY_READ, &mut key).is_err() {
            return out;
        }
        for i in 0..256 {
            let mut name = [0u16; 64];
            let mut n = name.len() as u32;
            if RegEnumKeyExW(key, i, Some(PWSTR(name.as_mut_ptr())), &mut n, None, None, None, None).is_err() {
                break;
            }
            let mut value = [0u8; 512];
            let mut size = value.len() as u32;
            if RegGetValueW(key, PCWSTR(name.as_ptr()), w!("Name"), RRF_RT_REG_BINARY, None, Some(value.as_mut_ptr().cast()), Some(&mut size)).is_ok() {
                out.push(String::from_utf8_lossy(&value[..size as usize]).trim_matches('\0').trim().to_owned());
            }
        }
        let _ = RegCloseKey(key);
    }
    out
}

#[cfg(not(windows))]
fn paired() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wireless_devices_wait_until_measured() {
        let mut d = Delays { paired: vec!["NuR Partybox 180".into()], ..Delays::none() };
        assert_eq!(d.of("Speakers (Realtek(R) Audio)"), (0, false));
        assert_eq!(d.of("Headphones (NuR Partybox 180)"), (WIRELESS, false));
        assert_eq!(d.of("Headphones (Some Buds 3 Pro)"), (WIRELESS, false));
        d.set("Headphones (NuR Partybox 180)", 263);
        assert_eq!(d.of("Headphones (NuR Partybox 180)"), (263, true));
    }
}

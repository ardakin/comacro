use crate::input::{btn, PadState};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub t_ms: u32,
    pub state: PadState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Macro {
    pub version: u32,
    pub name: String,
    pub created_at: String,
    pub duration_ms: u32,
    pub frames: Vec<Frame>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("geçersiz profil dosyası: {0}")]
    BadJson(String),
    #[error("profil boş")]
    Empty,
    #[error("zaman damgaları sırasız")]
    NotMonotonic,
    #[error("desteklenmeyen profil sürümü: {0}")]
    UnsupportedVersion(u32),
    #[error("bu ad dosya adı olarak kullanılamaz")]
    BadName,
}

#[derive(Debug)]
pub struct Parsed {
    pub mac: Macro,
    pub imported_v1: bool,
}

#[derive(Deserialize)]
struct V1 {
    profile_name: String,
    #[serde(default)]
    created_at: String,
    #[serde(default = "v1_rate")]
    sample_rate: u32,
    frames: Vec<V1Frame>,
}

#[derive(Deserialize)]
struct V1Frame {
    timestamp: f64,
    #[serde(default)]
    buttons: Vec<u8>,
    #[serde(default)]
    axes: Vec<f64>,
    #[serde(default)]
    hats: Vec<(i8, i8)>,
}

fn v1_rate() -> u32 {
    20
}

/// v1 ham joystick indeksi sakladı; Xbox düzeni varsayılır.
fn v1_state(f: &V1Frame) -> PadState {
    const BUTTONS: [u16; 10] =
        [btn::A, btn::B, btn::X, btn::Y, btn::LB, btn::RB, btn::BACK, btn::START, btn::LS, btn::RS];
    let mut buttons = f
        .buttons
        .iter()
        .zip(BUTTONS)
        .filter(|(&p, _)| p != 0)
        .fold(0, |acc, (_, bit)| acc | bit);
    if let Some(&(x, y)) = f.hats.first() {
        buttons |= match y {
            1 => btn::UP,
            -1 => btn::DOWN,
            _ => 0,
        };
        buttons |= match x {
            1 => btn::RIGHT,
            -1 => btn::LEFT,
            _ => 0,
        };
    }
    let stick = |i: usize| (f.axes.get(i).copied().unwrap_or(0.0).clamp(-1.0, 1.0) * 32767.0).round() as i16;
    let trigger = |i: usize| {
        f.axes.get(i).map_or(0, |v| ((v.clamp(-1.0, 1.0) + 1.0) / 2.0 * 255.0).round() as u8)
    };
    PadState {
        buttons,
        lx: stick(0),
        ly: -stick(1),
        rx: stick(2),
        ry: -stick(3),
        lt: trigger(4),
        rt: trigger(5),
    }
}

fn bad(e: serde_json::Error) -> ProfileError {
    ProfileError::BadJson(e.to_string())
}

pub fn parse(json: &str) -> Result<Parsed, ProfileError> {
    let value: Value = serde_json::from_str(json).map_err(bad)?;
    let imported_v1 = value.get("version").is_none();
    let mac = if imported_v1 {
        let old: V1 = serde_json::from_value(value).map_err(bad)?;
        let frames: Vec<Frame> = old
            .frames
            .iter()
            .map(|f| Frame { t_ms: (f.timestamp * 1000.0).round() as u32, state: v1_state(f) })
            .collect();
        let duration_ms = frames.last().map_or(0, |f| f.t_ms.saturating_add(old.sample_rate.max(1)));
        Macro { version: VERSION, name: old.profile_name, created_at: old.created_at, duration_ms, frames }
    } else {
        let version = value["version"].as_u64().unwrap_or(0) as u32;
        if version != VERSION {
            return Err(ProfileError::UnsupportedVersion(version));
        }
        serde_json::from_value(value).map_err(bad)?
    };
    if mac.frames.is_empty() || mac.duration_ms == 0 {
        return Err(ProfileError::Empty);
    }
    let sorted = mac.frames.windows(2).all(|w| w[0].t_ms <= w[1].t_ms);
    if !sorted || mac.frames.last().is_some_and(|f| f.t_ms > mac.duration_ms) {
        return Err(ProfileError::NotMonotonic);
    }
    Ok(Parsed { mac, imported_v1 })
}

pub fn file_name(name: &str) -> Result<String, ProfileError> {
    let stem = name.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    let bad_char = |c: char| c.is_control() || "\\/:*?\"<>|".contains(c);
    if name.trim().is_empty()
        || name.chars().count() > 100
        || name.ends_with(['.', ' '])
        || name.chars().any(bad_char)
        || reserved
    {
        return Err(ProfileError::BadName);
    }
    Ok(format!("{name}.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{btn, PadState};

    fn v2(frames: &str, duration: u32, version: u32) -> String {
        format!(r#"{{"version":{version},"name":"a","created_at":"","duration_ms":{duration},"frames":{frames}}}"#)
    }
    const ONE: &str = r#"[{"t_ms":0,"state":{"buttons":0,"lt":0,"rt":0,"lx":0,"ly":0,"rx":0,"ry":0}}]"#;

    #[test]
    fn v1_import_maps_buttons_axes() {
        let p = parse(include_str!("../tests/fixtures/v1.json")).unwrap();
        let s = p.mac.frames[0].state;
        assert!(p.imported_v1);
        assert_eq!(s.buttons, btn::A | btn::UP);
        assert_eq!((s.ly, s.lt, s.rt), (32767, 255, 0));
        assert_eq!(p.mac.frames[1].state, PadState::default());
        assert_eq!((p.mac.frames[1].t_ms, p.mac.duration_ms), (500, 520));
    }
    #[test]
    fn v2_roundtrip() {
        let p = parse(&v2(ONE, 100, 2)).unwrap();
        assert!(!p.imported_v1);
        assert_eq!(parse(&serde_json::to_string(&p.mac).unwrap()).unwrap().mac, p.mac);
    }
    #[test]
    fn empty_frames_rejected() {
        assert_eq!(parse(&v2("[]", 100, 2)).unwrap_err(), ProfileError::Empty);
    }
    #[test]
    fn zero_duration_rejected() {
        assert_eq!(parse(&v2(ONE, 0, 2)).unwrap_err(), ProfileError::Empty);
    }
    #[test]
    fn unsorted_timestamps_rejected() {
        let f = ONE.replace("\"t_ms\":0", "\"t_ms\":50");
        let two = format!("[{},{}]", &f[1..f.len() - 1], &ONE[1..ONE.len() - 1]);
        assert_eq!(parse(&v2(&two, 100, 2)).unwrap_err(), ProfileError::NotMonotonic);
    }
    #[test]
    fn version_3_rejected() {
        assert_eq!(parse(&v2(ONE, 100, 3)).unwrap_err(), ProfileError::UnsupportedVersion(3));
    }
    #[test]
    fn garbage_is_bad_json() {
        assert!(matches!(parse("{oops").unwrap_err(), ProfileError::BadJson(_)));
    }
    #[test]
    fn bad_names_rejected() {
        for n in ["", "  ", "..\\x", "a/b", "a:b", "CON", "con.txt", "x.", "lpt1"] {
            assert_eq!(file_name(n), Err(ProfileError::BadName), "{n}");
        }
        assert_eq!(file_name("drift 1").unwrap(), "drift 1.json");
    }
}

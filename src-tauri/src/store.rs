//! `%APPDATA%\comacro` altındaki profiller ve ayarlar.

use comacro_core::drift::PadCal;
use comacro_core::input::PadKind;
use comacro_core::profile::{file_name, parse, Macro};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub duration_ms: u32,
    pub broken: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Loaded {
    pub name: String,
    pub mac: Macro,
    pub imported_v1: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hotkeys {
    pub record: String,
    pub play: String,
    pub stop: String,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self { record: "F8".into(), play: "F9".into(), stop: "Escape".into() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub lang: String,
    pub theme: String,
    pub kind_override: Option<PadKind>,
    pub hotkeys: Hotkeys,
    /// Kumanda adı başına kalibrasyon.
    pub cal: BTreeMap<String, PadCal>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: "tr".into(),
            theme: "dark".into(),
            kind_override: None,
            hotkeys: Hotkeys::default(),
            cal: BTreeMap::new(),
        }
    }
}

pub struct Store {
    root: PathBuf,
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Yarım yazılmış dosya bırakmamak için geçici dosya + yeniden adlandırma.
fn write_atomic(path: &Path, data: &str) -> Result<(), String> {
    fs::create_dir_all(path.parent().ok_or("geçersiz yol")?).map_err(text)?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data).map_err(text)?;
    fs::rename(&tmp, path).map_err(text)
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn profiles(&self) -> PathBuf {
        self.root.join("profiles")
    }

    fn path(&self, name: &str) -> Result<PathBuf, String> {
        Ok(self.profiles().join(file_name(name).map_err(text)?))
    }

    /// Var olanın üstüne yazmayan ad: "a", "a 2", "a 3"...
    fn free_name(&self, base: &str) -> Result<String, String> {
        if !self.path(base)?.exists() {
            return Ok(base.to_owned());
        }
        for n in 2..1000 {
            let name = format!("{base} {n}");
            if !self.path(&name)?.exists() {
                return Ok(name);
            }
        }
        Err("boş ad bulunamadı".into())
    }

    pub fn list(&self) -> Result<Vec<Entry>, String> {
        let dir = match fs::read_dir(self.profiles()) {
            Ok(dir) => dir,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(text(e)),
        };
        let mut entries: Vec<Entry> = dir
            .filter_map(|f| {
                let path = f.ok()?.path();
                if path.extension()? != "json" {
                    return None;
                }
                let name = path.file_stem()?.to_str()?.to_owned();
                let parsed = fs::read_to_string(&path).ok().and_then(|s| parse(&s).ok());
                Some(Entry {
                    name,
                    duration_ms: parsed.as_ref().map_or(0, |p| p.mac.duration_ms),
                    broken: parsed.is_none(),
                })
            })
            .collect();
        entries.sort_by_key(|e| e.name.to_lowercase());
        Ok(entries)
    }

    pub fn load(&self, name: &str) -> Result<Loaded, String> {
        let data = fs::read_to_string(self.path(name)?).map_err(text)?;
        let parsed = parse(&data).map_err(text)?;
        // Dosya adı esastır: elle yeniden adlandırılmış dosyada içerideki ad eskidir.
        let mac = Macro { name: name.to_owned(), ..parsed.mac };
        Ok(Loaded { name: name.to_owned(), mac, imported_v1: parsed.imported_v1 })
    }

    pub fn save(&self, mac: &Macro) -> Result<(), String> {
        write_atomic(&self.path(&mac.name)?, &serde_json::to_string(mac).map_err(text)?)
    }

    pub fn rename(&self, old: &str, new: &str) -> Result<(), String> {
        let target = self.path(new)?;
        // Windows'ta yalnız büyük/küçük harf değişimi aynı dosyayı gösterir.
        if target.exists() && !old.eq_ignore_ascii_case(new) {
            return Err("bu adda bir profil zaten var".into());
        }
        let mac = Macro { name: new.to_owned(), ..self.load(old)?.mac };
        fs::rename(self.path(old)?, &target).map_err(text)?;
        self.save(&mac)
    }

    pub fn duplicate(&self, name: &str) -> Result<String, String> {
        let copy = self.free_name(name)?;
        self.save(&Macro { name: copy.clone(), ..self.load(name)?.mac })?;
        Ok(copy)
    }

    pub fn delete(&self, name: &str) -> Result<(), String> {
        fs::remove_file(self.path(name)?).map_err(text)
    }

    pub fn import(&self, from: &Path) -> Result<Loaded, String> {
        let parsed = parse(&fs::read_to_string(from).map_err(text)?).map_err(text)?;
        let stem = from.file_stem().and_then(|s| s.to_str()).unwrap_or("profil");
        let wanted = if file_name(&parsed.mac.name).is_ok() { parsed.mac.name.as_str() } else { stem };
        let name = self.free_name(wanted)?;
        let mac = Macro { name: name.clone(), ..parsed.mac };
        self.save(&mac)?;
        Ok(Loaded { name, mac, imported_v1: parsed.imported_v1 })
    }

    pub fn export(&self, name: &str, to: &Path) -> Result<(), String> {
        fs::copy(self.path(name)?, to).map(drop).map_err(text)
    }

    fn settings_path(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    pub fn settings(&self) -> Settings {
        fs::read_to_string(self.settings_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let path = self.settings_path();
        if let Ok(old) = fs::read_to_string(&path) {
            if serde_json::from_str::<Settings>(&old).is_err() {
                fs::write(path.with_extension("json.bak"), old).map_err(text)?;
            }
        }
        write_atomic(&path, &serde_json::to_string_pretty(settings).map_err(text)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use comacro_core::input::PadState;
    use comacro_core::profile::{Frame, Macro};

    fn store(test: &str) -> Store {
        let root = std::env::temp_dir().join(format!("comacro-test-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        Store::new(root)
    }
    fn mac(name: &str, buttons: u16) -> Macro {
        let state = PadState { buttons, ..Default::default() };
        Macro { version: 2, name: name.into(), created_at: "now".into(), duration_ms: 100, frames: vec![Frame { t_ms: 0, state }] }
    }

    #[test]
    fn save_then_load_roundtrip() {
        let s = store("roundtrip");
        s.save(&mac("drift", 1)).unwrap();
        assert_eq!(s.load("drift").unwrap().mac, mac("drift", 1));
        assert_eq!(s.list().unwrap(), vec![Entry { name: "drift".into(), duration_ms: 100, broken: false }]);
    }
    #[test]
    fn corrupt_file_is_listed_as_broken_and_untouched() {
        let s = store("corrupt");
        s.save(&mac("ok", 1)).unwrap();
        let bad = s.profiles().join("bozuk.json");
        fs::write(&bad, "{yarim").unwrap();
        let list = s.list().unwrap();
        assert!(list.iter().any(|e| e.name == "bozuk" && e.broken));
        assert!(s.load("bozuk").is_err());
        assert_eq!(fs::read_to_string(bad).unwrap(), "{yarim");
    }
    #[test]
    fn duplicate_does_not_overwrite() {
        let s = store("duplicate");
        s.save(&mac("a", 1)).unwrap();
        s.save(&mac("a 2", 2)).unwrap();
        assert_eq!(s.duplicate("a").unwrap(), "a 3");
        assert_eq!(s.load("a 2").unwrap().mac.frames[0].state.buttons, 2);
    }
    #[test]
    fn rename_refuses_existing_target_and_bad_names() {
        let s = store("rename");
        s.save(&mac("a", 1)).unwrap();
        s.save(&mac("b", 2)).unwrap();
        assert!(s.rename("a", "b").is_err());
        assert!(s.rename("a", "..\\x").is_err());
        s.rename("a", "c").unwrap();
        assert_eq!(s.load("c").unwrap().mac.name, "c");
        assert!(s.load("a").is_err());
    }
    #[test]
    fn import_keeps_existing_profile() {
        let s = store("import");
        s.save(&mac("eski", 1)).unwrap();
        let v1 = s.root.join("v1.json");
        fs::write(&v1, include_str!("../../crates/core/tests/fixtures/v1.json")).unwrap();
        let got = s.import(&v1).unwrap();
        assert_eq!((got.name.as_str(), got.imported_v1), ("eski 2", true));
    }
    #[test]
    fn corrupt_settings_fall_back_and_are_backed_up() {
        let s = store("settings");
        fs::create_dir_all(&s.root).unwrap();
        assert_eq!(s.settings(), Settings::default());
        fs::write(s.root.join("settings.json"), "nope").unwrap();
        assert_eq!(s.settings(), Settings::default());
        s.save_settings(&Settings { lang: "en".into(), ..Default::default() }).unwrap();
        assert_eq!(fs::read_to_string(s.root.join("settings.json.bak")).unwrap(), "nope");
        assert_eq!(s.settings().lang, "en");
    }
}

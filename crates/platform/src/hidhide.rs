//! Fiziksel kumandayı HidHide ile diğer uygulamalardan gizler (çift girdiyi önler).

use crate::Hider;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// `\\?\HID#a#b#{guid}` biçimindeki yolu `HID\A\B` aygıt kimliğine çevirir.
pub fn instance_id(device_path: &str) -> Option<String> {
    let mut parts = device_path.strip_prefix(r"\\?\")?.split('#');
    let (class, device, instance) = (parts.next()?, parts.next()?, parts.next()?);
    class.eq_ignore_ascii_case("hid").then(|| format!(r"{class}\{device}\{instance}").to_uppercase())
}

/// `HidHideCLI.exe` çağrısı; testlerde sahtesi kullanılır.
pub trait Cli {
    fn run(&self, args: &[&str]) -> Result<String, String>;
}

pub struct Exe {
    path: PathBuf,
    /// CLI takılırsa girdi döngüsü de takılır; bu süre sonunda öldürülür.
    timeout: Duration,
}

impl Cli for Exe {
    fn run(&self, args: &[&str]) -> Result<String, String> {
        let mut command = std::process::Command::new(&self.path);
        command.args(args).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let failed = |e: std::io::Error| format!("HidHide: {e}");
        let mut child = command.spawn().map_err(failed)?;
        let deadline = Instant::now() + self.timeout;
        // Çıktı birkaç satır; boru dolup süreci bekletmez.
        while child.try_wait().map_err(failed)?.is_none() {
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("HidHide {}: yanıt vermedi", args[0]));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let out = child.wait_with_output().map_err(failed)?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            let message = String::from_utf8_lossy(&out.stderr);
            Err(format!("HidHide {}: {} {}", args[0], out.status, message.trim()))
        }
    }
}

/// Neyi geri alacağımız; çökme sonrası için diske yazılır.
#[derive(Serialize, Deserialize)]
struct Undo {
    id: String,
    unhide: bool,
    cloak_off: bool,
}

/// Elektrik kesilirse yarım dosya kalmasın: yaz, diske indir, sonra adını değiştir.
fn write_durably(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let temp = path.with_extension("tmp");
    let mut file = fs::File::create(&temp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(temp, path)
}

pub struct HidHide<C> {
    cli: C,
    app: String,
    state_file: PathBuf,
}

impl HidHide<Exe> {
    /// HidHide kurulu değilse `None`.
    pub fn detect(state_file: PathBuf) -> Option<Self> {
        let exe = PathBuf::from(std::env::var_os("ProgramFiles")?)
            .join(r"Nefarius Software Solutions\HidHide\x64\HidHideCLI.exe");
        let app = std::env::current_exe().ok()?.to_str()?.to_owned();
        exe.is_file().then(|| Self::new(Exe { path: exe, timeout: Duration::from_secs(5) }, app, state_file))
    }
}

impl<C: Cli> HidHide<C> {
    pub fn new(cli: C, app: String, state_file: PathBuf) -> Self {
        Self { cli, app, state_file }
    }
}

impl<C: Cli> Hider for HidHide<C> {
    fn hide(&mut self, id: &str) -> Result<(), String> {
        self.restore()?;
        // Gizlenen kumandayı biz okumaya devam edebilelim.
        self.cli.run(&["--app-reg", &self.app])?;
        let listed = self.cli.run(&["--dev-list"])?.to_uppercase();
        let cloaked = self.cli.run(&["--cloak-state"])?.contains("--cloak-on");
        let undo = Undo { id: id.to_owned(), unhide: !listed.contains(&id.to_uppercase()), cloak_off: !cloaked };
        // Değiştirmeden önce yaz: arada çökersek açılışta geri alınır.
        if let Some(dir) = self.state_file.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string(&undo).map_err(|e| e.to_string())?;
        write_durably(&self.state_file, &json).map_err(|e| e.to_string())?;
        self.cli.run(&["--dev-hide", id])?;
        self.cli.run(&["--cloak-on"])?;
        Ok(())
    }

    fn restore(&mut self) -> Result<(), String> {
        let data = match fs::read_to_string(&self.state_file) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("HidHide: {e}")),
        };
        let Ok(undo) = serde_json::from_str::<Undo>(&data) else {
            // Neyi gizlediğimiz bilinmiyor: tüm gizlemeyi kapat ki hiçbir kumanda kayıp kalmasın.
            self.cli.run(&["--cloak-off"])?;
            fs::remove_file(&self.state_file).map_err(|e| e.to_string())?;
            return Err("HidHide: kayıt dosyası bozuktu, tüm gizleme kapatıldı".into());
        };
        if undo.unhide {
            self.cli.run(&["--dev-unhide", &undo.id])?;
        }
        if undo.cloak_off {
            self.cli.run(&["--cloak-off"])?;
        }
        fs::remove_file(&self.state_file).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    const USB: &str = r"\\?\hid#vid_054c&pid_0ce6&mi_03#8&1a2b3c&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
    const BT: &str = r"\\?\HID#{00001124-0000-1000-8000-00805f9b34fb}_VID&0002054c_PID&0ce6#a&1d396e4d&1&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";

    #[test]
    fn instance_id_from_device_path() {
        assert_eq!(instance_id(USB).as_deref(), Some(r"HID\VID_054C&PID_0CE6&MI_03\8&1A2B3C&0&0000"));
        assert_eq!(
            instance_id(BT).as_deref(),
            Some(r"HID\{00001124-0000-1000-8000-00805F9B34FB}_VID&0002054C_PID&0CE6\A&1D396E4D&1&0000")
        );
        assert_eq!(instance_id("XInput#0"), None);
    }

    #[derive(Default)]
    struct World {
        calls: Vec<String>,
        hidden: Vec<String>,
        cloak: bool,
        fail: Option<&'static str>,
    }
    #[derive(Clone, Default)]
    struct Fake(Arc<Mutex<World>>);
    impl Cli for Fake {
        fn run(&self, args: &[&str]) -> Result<String, String> {
            let mut w = self.0.lock().unwrap();
            w.calls.push(args.join(" "));
            if w.fail == Some(args[0]) {
                return Err("olmadı".into());
            }
            match args[0] {
                "--dev-list" => return Ok(w.hidden.iter().map(|d| format!("--dev-hide \"{d}\"\n")).collect()),
                "--cloak-state" => return Ok(if w.cloak { "--cloak-on\n" } else { "--cloak-off\n" }.into()),
                // Sürücü listeyi küme gibi tutar.
                "--dev-hide" if !w.hidden.iter().any(|d| d == args[1]) => w.hidden.push(args[1].into()),
                "--dev-unhide" => w.hidden.retain(|d| d != args[1]),
                "--cloak-on" => w.cloak = true,
                "--cloak-off" => w.cloak = false,
                _ => {}
            }
            Ok(String::new())
        }
    }
    fn setup(test: &str) -> (HidHide<Fake>, Fake, PathBuf) {
        let file = std::env::temp_dir().join(format!("comacro-hh-{}-{test}.json", std::process::id()));
        let _ = fs::remove_file(&file);
        let fake = Fake::default();
        (HidHide::new(fake.clone(), "C:/comacro.exe".into(), file.clone()), fake, file)
    }

    #[cfg(windows)]
    #[test]
    fn a_hung_cli_is_killed_after_the_timeout() {
        let exe = Exe { path: "ping".into(), timeout: Duration::from_millis(300) };
        let start = std::time::Instant::now();
        assert!(exe.run(&["-n", "30", "127.0.0.1"]).unwrap_err().contains("yanıt vermedi"));
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_damaged_state_file_makes_every_pad_visible_and_says_so() {
        let (mut h, fake, file) = setup("damaged");
        fake.0.lock().unwrap().cloak = true;
        fs::write(&file, "").unwrap();
        assert!(h.restore().is_err());
        assert!(!fake.0.lock().unwrap().cloak);
        assert!(!file.exists());
    }

    #[test]
    fn hide_allows_own_app_and_restore_undoes_everything() {
        let (mut h, fake, file) = setup("basic");
        h.hide("HID\\A").unwrap();
        assert!(file.exists());
        {
            let w = fake.0.lock().unwrap();
            assert_eq!(w.calls[0], "--app-reg C:/comacro.exe");
            assert!(w.cloak && w.hidden == ["HID\\A"]);
        }
        h.restore().unwrap();
        let w = fake.0.lock().unwrap();
        assert!(!w.cloak && w.hidden.is_empty());
        assert!(!file.exists());
    }
    #[test]
    fn restore_keeps_what_the_user_had_configured() {
        let (mut h, fake, _) = setup("keep");
        {
            let mut w = fake.0.lock().unwrap();
            w.cloak = true;
            w.hidden.push("HID\\A".into());
        }
        h.hide("HID\\A").unwrap();
        h.restore().unwrap();
        let w = fake.0.lock().unwrap();
        assert!(w.cloak && w.hidden == ["HID\\A"]);
    }
    #[test]
    fn state_survives_a_crash_and_a_failed_restore() {
        let (mut h, fake, file) = setup("crash");
        h.hide("HID\\A").unwrap();
        // Süreç öldü: aynı dosyayla yeni bir örnek.
        let mut again = HidHide::new(fake.clone(), "C:/comacro.exe".into(), file.clone());
        fake.0.lock().unwrap().fail = Some("--dev-unhide");
        assert!(again.restore().is_err());
        assert!(file.exists());
        fake.0.lock().unwrap().fail = None;
        again.restore().unwrap();
        assert!(fake.0.lock().unwrap().hidden.is_empty());
        assert!(!file.exists());
    }
}

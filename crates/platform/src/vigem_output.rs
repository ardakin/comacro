use crate::{OutputError, VirtualPad};
use comacro_core::input::PadState;
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};

/// Sürücü, ana bilgisayar o an rapor beklemiyorsa bunu döndürür.
const NO_MORE_ITEMS: u32 = 259;

#[derive(Default)]
pub struct VigemPad {
    target: Option<Xbox360Wired<Client>>,
}

fn failed(e: vigem_client::Error) -> OutputError {
    OutputError::Failed(e.to_string())
}

impl VirtualPad for VigemPad {
    fn available(&self) -> bool {
        Client::connect().is_ok()
    }

    fn connect(&mut self) -> Result<(), OutputError> {
        if self.target.is_some() {
            return Ok(());
        }
        let client = Client::connect().map_err(|_| OutputError::DriverMissing)?;
        let mut target = Xbox360Wired::new(client, TargetId::XBOX360_WIRED);
        target.plugin().map_err(failed)?;
        target.wait_ready().map_err(failed)?;
        self.target = Some(target);
        Ok(())
    }

    fn send(&mut self, s: &PadState) -> Result<(), OutputError> {
        let target = self.target.as_mut().ok_or_else(|| OutputError::Failed("bağlı değil".into()))?;
        let report = XGamepad {
            buttons: XButtons(s.buttons),
            left_trigger: s.lt,
            right_trigger: s.rt,
            thumb_lx: s.lx,
            thumb_ly: s.ly,
            thumb_rx: s.rx,
            thumb_ry: s.ry,
        };
        let mut result = target.update(&report);
        for _ in 0..50 {
            if !matches!(result, Err(vigem_client::Error::WinError(NO_MORE_ITEMS))) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            result = target.update(&report);
        }
        result.map_err(failed)
    }

    fn disconnect(&mut self) {
        if self.target.is_some() {
            let _ = self.send(&PadState::default());
        }
        if let Some(mut target) = self.target.take() {
            let _ = target.unplug();
        }
    }
}

impl Drop for VigemPad {
    fn drop(&mut self) {
        self.disconnect();
    }
}

pub mod convert;
pub mod own_pad;
#[cfg(windows)]
pub mod sdl_input;
#[cfg(windows)]
pub mod vigem_output;

use comacro_core::input::{PadKind, PadState};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PadInfo {
    pub id: u32,
    pub name: String,
    pub kind: PadKind,
    pub path: Option<String>,
}

pub trait PadSource {
    /// Olayları işler ve bağlı kumandaları döndürür.
    fn poll(&mut self) -> Vec<PadInfo>;
    fn read(&mut self, id: u32) -> Option<PadState>;
    fn rumble(&mut self, _id: u32, _low: u16, _high: u16, _ms: u32) -> Result<(), String> {
        Err("titreşim desteklenmiyor".into())
    }
}

pub trait VirtualPad {
    /// Sürücü erişilebilir mi (kumanda takmadan bakar).
    fn available(&self) -> bool;
    fn connect(&mut self) -> Result<(), OutputError>;
    fn send(&mut self, state: &PadState) -> Result<(), OutputError>;
    fn disconnect(&mut self);
}

pub trait Hider {
    /// Aygıtı gizler; kendi uygulamamız görmeye devam eder.
    fn hide(&mut self, instance_id: &str) -> Result<(), String>;
    /// `hide` ile değişenleri geri alır. Geri alınacak bir şey yoksa sorun değil.
    fn restore(&mut self) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutputError {
    #[error("ViGEmBus sürücüsü bulunamadı")]
    DriverMissing,
    #[error("sanal kumanda hatası: {0}")]
    Failed(String),
}
pub mod runner;
pub mod hidhide;

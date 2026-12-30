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
}

pub trait VirtualPad {
    /// Sürücü erişilebilir mi (kumanda takmadan bakar).
    fn available(&self) -> bool;
    fn connect(&mut self) -> Result<(), OutputError>;
    fn send(&mut self, state: &PadState) -> Result<(), OutputError>;
    fn disconnect(&mut self);
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutputError {
    #[error("ViGEmBus sürücüsü bulunamadı")]
    DriverMissing,
    #[error("sanal kumanda hatası: {0}")]
    Failed(String),
}
pub mod runner;

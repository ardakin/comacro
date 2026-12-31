use serde::{Deserialize, Serialize};

/// Sanal ve fiziksel kumandanın ortak durumu. Stick'lerde +y yukarıdır (XInput).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PadState {
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

/// XInput düğme bitleri.
pub mod btn {
    pub const UP: u16 = 0x0001;
    pub const DOWN: u16 = 0x0002;
    pub const LEFT: u16 = 0x0004;
    pub const RIGHT: u16 = 0x0008;
    pub const START: u16 = 0x0010;
    pub const BACK: u16 = 0x0020;
    pub const LS: u16 = 0x0040;
    pub const RS: u16 = 0x0080;
    pub const LB: u16 = 0x0100;
    pub const RB: u16 = 0x0200;
    pub const GUIDE: u16 = 0x0400;
    pub const A: u16 = 0x1000;
    pub const B: u16 = 0x2000;
    pub const X: u16 = 0x4000;
    pub const Y: u16 = 0x8000;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PadKind {
    Xbox,
    Ps4,
    Ps5,
    Generic,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_is_all_zero() {
        let s = PadState::default();
        assert_eq!(s.buttons, 0);
        assert_eq!((s.lt, s.rt, s.lx, s.ly, s.rx, s.ry), (0, 0, 0, 0, 0, 0));
    }

    #[test]
    fn padkind_serializes_lowercase() {
        assert_eq!(serde_json::to_string(&PadKind::Ps5).unwrap(), "\"ps5\"");
    }
}

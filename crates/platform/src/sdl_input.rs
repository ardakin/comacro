use crate::convert::{invert_y, trigger};
use crate::{PadInfo, PadSource};
use comacro_core::input::{btn, PadKind, PadState};
use sdl3::gamepad::{Axis, Button, Gamepad, GamepadType};
use sdl3::joystick::JoystickId;
use std::collections::HashMap;

/// SDL iş parçacığına bağlıdır: oluşturulduğu iş parçacığında kullanılmalı.
pub struct SdlSource {
    pads: sdl3::GamepadSubsystem,
    pump: sdl3::EventPump,
    open: HashMap<u32, Gamepad>,
    _sdl: sdl3::Sdl,
}

impl SdlSource {
    pub fn new() -> Result<Self, String> {
        // Oyun öndeyken de okuyabilmek için.
        sdl3::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
        let sdl = sdl3::init().map_err(|e| e.to_string())?;
        let pads = sdl.gamepad().map_err(|e| e.to_string())?;
        let pump = sdl.event_pump().map_err(|e| e.to_string())?;
        Ok(Self { pads, pump, open: HashMap::new(), _sdl: sdl })
    }
}

fn kind(t: GamepadType) -> PadKind {
    match t {
        GamepadType::PS4 => PadKind::Ps4,
        GamepadType::PS5 => PadKind::Ps5,
        GamepadType::Xbox360 | GamepadType::XboxOne => PadKind::Xbox,
        _ => PadKind::Generic,
    }
}

const BUTTONS: [(Button, u16); 15] = [
    (Button::South, btn::A),
    (Button::East, btn::B),
    (Button::West, btn::X),
    (Button::North, btn::Y),
    (Button::Back, btn::BACK),
    (Button::Guide, btn::GUIDE),
    (Button::Start, btn::START),
    (Button::LeftStick, btn::LS),
    (Button::RightStick, btn::RS),
    (Button::LeftShoulder, btn::LB),
    (Button::RightShoulder, btn::RB),
    (Button::DPadUp, btn::UP),
    (Button::DPadDown, btn::DOWN),
    (Button::DPadLeft, btn::LEFT),
    (Button::DPadRight, btn::RIGHT),
];

impl PadSource for SdlSource {
    fn poll(&mut self) -> Vec<PadInfo> {
        self.pump.pump_events();
        let ids: Vec<u32> = self.pads.gamepads().unwrap_or_default().into_iter().map(u32::from).collect();
        self.open.retain(|id, pad| ids.contains(id) && pad.connected());
        for &id in &ids {
            if !self.open.contains_key(&id) {
                if let Ok(pad) = self.pads.open(JoystickId::new(id)) {
                    self.open.insert(id, pad);
                }
            }
        }
        ids.iter()
            .filter_map(|&id| {
                let pad = self.open.get(&id)?;
                Some(PadInfo {
                    id,
                    name: pad.name().unwrap_or_else(|| "Gamepad".into()),
                    kind: kind(pad.real_type()),
                    path: pad.path(),
                })
            })
            .collect()
    }

    fn rumble(&mut self, id: u32, low: u16, high: u16, ms: u32) -> Result<(), String> {
        let pad = self.open.get_mut(&id).ok_or("kumanda bağlı değil")?;
        pad.set_rumble(low, high, ms).map_err(|e| format!("titreşim çalışmadı: {e}"))
    }

    fn read(&mut self, id: u32) -> Option<PadState> {
        let pad = self.open.get(&id).filter(|p| p.connected())?;
        let buttons = BUTTONS.iter().filter(|(b, _)| pad.button(*b)).fold(0, |acc, (_, bit)| acc | bit);
        Some(PadState {
            buttons,
            lt: trigger(pad.axis(Axis::TriggerLeft)),
            rt: trigger(pad.axis(Axis::TriggerRight)),
            lx: pad.axis(Axis::LeftX),
            ly: invert_y(pad.axis(Axis::LeftY)),
            rx: pad.axis(Axis::RightX),
            ry: invert_y(pad.axis(Axis::RightY)),
        })
    }
}

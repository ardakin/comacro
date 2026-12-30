use crate::drift::PadCal;
use crate::input::PadState;
use crate::player::Player;
use crate::profile::{Frame, Macro, VERSION};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Idle,
    Correction,
    Recording,
    Playing,
}

#[derive(Debug)]
pub struct Tick {
    /// Sanal kumandaya gönderilecek durum; `None` ise hiçbir şey gönderilmez.
    pub out: Option<PadState>,
    pub mode_changed: Option<Mode>,
}

#[derive(Debug)]
struct Recording {
    start_ms: u64,
    /// Kumanda koptuğunda dolar.
    end_ms: Option<u64>,
    frames: Vec<Frame>,
}

#[derive(Debug, Default)]
pub struct Engine {
    mode: Mode,
    reported: Mode,
    cal: PadCal,
    correction: bool,
    recording: Option<Recording>,
    player: Option<(u64, Player)>,
    driving: bool,
    force_neutral: bool,
}

impl Engine {
    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn set_cal(&mut self, cal: PadCal) {
        self.cal = cal;
    }

    fn base_mode(&self) -> Mode {
        if self.correction {
            Mode::Correction
        } else {
            Mode::Idle
        }
    }

    fn can_start(&self) -> bool {
        matches!(self.mode, Mode::Idle | Mode::Correction)
    }

    pub fn set_correction(&mut self, on: bool) {
        self.correction = on;
        if self.can_start() {
            self.mode = self.base_mode();
        }
    }

    pub fn start_recording(&mut self, now_ms: u64) {
        if self.can_start() {
            self.recording = Some(Recording { start_ms: now_ms, end_ms: None, frames: Vec::new() });
            self.mode = Mode::Recording;
        }
    }

    pub fn stop_recording(&mut self, now_ms: u64, name: &str, created_at: &str) -> Option<Macro> {
        let rec = self.recording.take()?;
        if self.mode == Mode::Recording {
            self.mode = self.base_mode();
        }
        let duration_ms = rec.end_ms.unwrap_or(now_ms).saturating_sub(rec.start_ms) as u32;
        if rec.frames.is_empty() || duration_ms == 0 {
            return None;
        }
        Some(Macro {
            version: VERSION,
            name: name.to_owned(),
            created_at: created_at.to_owned(),
            duration_ms,
            frames: rec.frames,
        })
    }

    pub fn play(&mut self, now_ms: u64, player: Player) {
        if self.can_start() {
            self.player = Some((now_ms, player));
            self.mode = Mode::Playing;
        }
    }

    /// Kaydı ve oynatmayı keser; bir sonraki tick sanal kumandayı sıfırlar.
    pub fn stop(&mut self) {
        self.player = None;
        self.force_neutral = true;
        self.mode = self.base_mode();
    }

    pub fn tick(&mut self, now_ms: u64, input: Option<PadState>) -> Tick {
        let corrected = input.map(|s| self.cal.apply(s));
        let mut out = None;

        if self.mode == Mode::Playing {
            out = self
                .player
                .as_ref()
                .and_then(|(start, p)| p.state_at(now_ms.saturating_sub(*start)));
            if out.is_none() {
                self.player = None;
                self.mode = self.base_mode();
            }
        }

        if self.mode == Mode::Recording {
            match (corrected, self.recording.as_mut()) {
                (Some(state), Some(rec)) => {
                    if rec.frames.last().is_none_or(|f| f.state != state) {
                        let t_ms = now_ms.saturating_sub(rec.start_ms) as u32;
                        rec.frames.push(Frame { t_ms, state });
                    }
                }
                (None, Some(rec)) => {
                    rec.end_ms = Some(now_ms);
                    self.force_neutral = true;
                    self.mode = self.base_mode();
                }
                _ => {}
            }
        }

        if self.mode != Mode::Playing && self.correction {
            out = corrected;
        }

        if self.force_neutral || (out.is_none() && self.driving) {
            self.force_neutral = false;
            out = Some(PadState::default());
            self.driving = false;
        } else {
            self.driving = out.is_some();
        }

        let mode_changed = (self.mode != self.reported).then_some(self.mode);
        self.reported = self.mode;
        Tick { out, mode_changed }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drift::{PadCal, StickCal};
    use crate::input::PadState;
    use crate::player::{Player, Repeat};

    fn pressed(buttons: u16) -> PadState {
        PadState { buttons, ..Default::default() }
    }
    fn recorded() -> Macro {
        let mut e = Engine::default();
        e.start_recording(0);
        e.tick(0, Some(pressed(1)));
        e.stop_recording(100, "a", "").unwrap()
    }
    fn player() -> Player {
        Player::new(recorded(), 1.0, Repeat::Forever)
    }

    #[test]
    fn idle_sends_nothing() {
        assert_eq!(Engine::default().tick(0, Some(pressed(1))).out, None);
    }
    #[test]
    fn record_stores_only_changes() {
        let mut e = Engine::default();
        e.start_recording(1000);
        for t in 0..100 {
            assert_eq!(e.tick(1000 + t, Some(pressed(1))).out, None);
        }
        let m = e.stop_recording(1100, "a", "now").unwrap();
        assert_eq!((m.frames.len(), m.frames[0].t_ms, m.duration_ms), (1, 0, 100));
    }
    #[test]
    fn record_applies_calibration() {
        let mut e = Engine::default();
        e.set_cal(PadCal { left: StickCal { center_x: 0.1, ..Default::default() }, ..Default::default() });
        e.start_recording(0);
        e.tick(0, Some(PadState { lx: 3277, ..Default::default() }));
        assert_eq!(e.stop_recording(10, "a", "").unwrap().frames[0].state.lx, 0);
    }
    #[test]
    fn correction_forwards_and_neutralizes_when_turned_off() {
        let mut e = Engine::default();
        e.set_correction(true);
        assert_eq!(e.tick(0, Some(pressed(1))).out, Some(pressed(1)));
        e.set_correction(false);
        assert_eq!(e.tick(1, Some(pressed(1))).out, Some(PadState::default()));
        assert_eq!(e.tick(2, Some(pressed(1))).out, None);
    }
    #[test]
    fn stop_during_playback_emits_neutral_once() {
        let mut e = Engine::default();
        e.play(0, player());
        assert_eq!(e.tick(0, None).out, Some(pressed(1)));
        e.stop();
        assert_eq!(e.tick(1, None).out, Some(PadState::default()));
        assert_eq!(e.tick(2, None).out, None);
    }
    #[test]
    fn finished_playback_returns_to_previous_mode() {
        let mut e = Engine::default();
        e.set_correction(true);
        e.play(0, Player::new(recorded(), 1.0, Repeat::Times(1)));
        assert_eq!(e.tick(0, Some(pressed(2))).mode_changed, Some(Mode::Playing));
        let done = e.tick(100, Some(pressed(2)));
        assert_eq!((done.mode_changed, done.out), (Some(Mode::Correction), Some(pressed(2))));
    }
    #[test]
    fn disconnect_while_recording_keeps_data_and_neutralizes() {
        let mut e = Engine::default();
        e.set_correction(true);
        e.start_recording(0);
        e.tick(0, Some(pressed(1)));
        let lost = e.tick(50, None);
        assert_eq!(lost.out, Some(PadState::default()));
        assert_eq!(e.mode(), Mode::Correction);
        let m = e.stop_recording(900, "a", "").unwrap();
        assert_eq!((m.duration_ms, m.frames.len()), (50, 1));
    }
    #[test]
    fn play_while_recording_is_ignored() {
        let mut e = Engine::default();
        e.start_recording(0);
        e.play(0, player());
        assert_eq!(e.mode(), Mode::Recording);
    }
}

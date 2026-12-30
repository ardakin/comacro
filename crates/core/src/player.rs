use crate::input::PadState;
use crate::profile::Macro;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    Forever,
    Times(u32),
}

#[derive(Debug, Clone)]
pub struct Player {
    mac: Macro,
    speed: f32,
    repeat: Repeat,
}

impl Player {
    pub fn new(mac: Macro, speed: f32, repeat: Repeat) -> Self {
        let speed = if speed.is_finite() { speed.clamp(0.25, 4.0) } else { 1.0 };
        Self { mac, speed, repeat }
    }

    /// `None`: oynatma bitti.
    pub fn state_at(&self, elapsed_ms: u64) -> Option<PadState> {
        let t = (elapsed_ms as f64 * self.speed as f64) as u64;
        let duration = u64::from(self.mac.duration_ms);
        if duration == 0 {
            return None;
        }
        if let Repeat::Times(n) = self.repeat {
            if t >= duration * u64::from(n) {
                return None;
            }
        }
        let local = t % duration;
        let next = self.mac.frames.partition_point(|f| u64::from(f.t_ms) <= local);
        Some(next.checked_sub(1).map_or_else(PadState::default, |i| self.mac.frames[i].state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::PadState;
    use crate::profile::{Frame, Macro};

    fn mac() -> Macro {
        let f = |t_ms, buttons| Frame { t_ms, state: PadState { buttons, ..Default::default() } };
        Macro { version: 2, name: "a".into(), created_at: String::new(), duration_ms: 300,
                frames: vec![f(0, 1), f(100, 2), f(200, 3)] }
    }
    fn at(p: &Player, t: u64) -> Option<u16> {
        p.state_at(t).map(|s| s.buttons)
    }

    #[test]
    fn state_at_picks_last_frame_before_time() {
        let p = Player::new(mac(), 1.0, Repeat::Forever);
        assert_eq!((at(&p, 0), at(&p, 99), at(&p, 100), at(&p, 299)), (Some(1), Some(1), Some(2), Some(3)));
    }
    #[test]
    fn speed_2_reaches_frame_at_half_time() {
        assert_eq!(at(&Player::new(mac(), 2.0, Repeat::Forever), 50), Some(2));
    }
    #[test]
    fn speed_is_clamped() {
        assert_eq!(at(&Player::new(mac(), 0.0, Repeat::Forever), 400), Some(2));
        assert_eq!(at(&Player::new(mac(), f32::NAN, Repeat::Forever), 100), Some(2));
    }
    #[test]
    fn times_2_ends_after_two_durations() {
        let p = Player::new(mac(), 1.0, Repeat::Times(2));
        assert_eq!((at(&p, 599), at(&p, 600)), (Some(3), None));
    }
    #[test]
    fn forever_wraps() {
        let p = Player::new(mac(), 1.0, Repeat::Forever);
        assert_eq!(at(&p, 310), at(&p, 10));
    }
}

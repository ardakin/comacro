use crate::input::PadState;
use serde::{Deserialize, Serialize};

pub(crate) const FULL: f32 = 32767.0;
/// Menzilin ölçüldüğü yön sayısı.
pub const DIRECTIONS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StickCal {
    pub center_x: f32,
    pub center_y: f32,
    pub inner: f32,
    /// Kenarın yüzde kaçında tam çıkış verileceği.
    pub outer: f32,
    /// Merkezden her yöne ölçülen kenar uzaklığı; ölçülmediyse kenar tam daire sayılır.
    #[serde(default)]
    pub range: Option<[f32; DIRECTIONS]>,
}

impl Default for StickCal {
    fn default() -> Self {
        Self { center_x: 0.0, center_y: 0.0, inner: 0.08, outer: 1.0, range: None }
    }
}

/// Açının yön dizisindeki yeri, 0..DIRECTIONS.
pub(crate) fn direction(x: f32, y: f32) -> f32 {
    let turn = y.atan2(x) / std::f32::consts::TAU;
    turn.rem_euclid(1.0) * DIRECTIONS as f32
}

impl StickCal {
    /// `(vx, vy)` yönünde merkezden kenara uzaklık.
    fn edge(&self, vx: f32, vy: f32, r: f32) -> f32 {
        if let Some(range) = &self.range {
            let at = direction(vx, vy);
            let low = at as usize % DIRECTIONS;
            let t = at.fract();
            return range[low] * (1.0 - t) + range[(low + 1) % DIRECTIONS] * t;
        }
        // Kayık merkezden kenara mesafe yöne göre değişir; tam itiş yine tam çıkmalı.
        let along = (self.center_x * vx + self.center_y * vy) / r;
        let rest = self.center_x.hypot(self.center_y);
        (along * along + (1.0 - rest * rest).max(0.0)).sqrt() - along
    }

    pub fn apply(&self, x: i16, y: i16) -> (i16, i16) {
        let vx = x as f32 / FULL - self.center_x;
        let vy = y as f32 / FULL - self.center_y;
        let r = vx.hypot(vy);
        if r <= self.inner || r == 0.0 {
            return (0, 0);
        }
        let span = self.outer * self.edge(vx, vy, r) - self.inner;
        let scaled = if span > 0.0 { ((r - self.inner) / span).min(1.0) } else { 1.0 };
        let k = scaled / r * FULL;
        ((vx * k).round() as i16, (vy * k).round() as i16)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct PadCal {
    pub left: StickCal,
    pub right: StickCal,
}

impl PadCal {
    pub fn apply(&self, mut s: PadState) -> PadState {
        (s.lx, s.ly) = self.left.apply(s.lx, s.ly);
        (s.rx, s.ry) = self.right.apply(s.rx, s.ry);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::PadState;

    #[test]
    fn inside_deadzone_is_zero() {
        assert_eq!(StickCal::default().apply(2000, 0), (0, 0));
    }
    #[test]
    fn full_deflection_stays_full() {
        assert_eq!(StickCal::default().apply(32767, 0).0, 32767);
    }
    #[test]
    fn min_value_does_not_overflow() {
        assert_eq!(StickCal::default().apply(i16::MIN, 0).0, -32767);
    }
    #[test]
    fn center_offset_removed() {
        let cal = StickCal { center_x: 0.1, ..Default::default() };
        assert_eq!(cal.apply(3277, 0), (0, 0));
    }
    #[test]
    fn a_drifting_stick_still_reaches_full_range() {
        for center_x in [0.1, -0.3] {
            let cal = StickCal { center_x, ..Default::default() };
            assert_eq!(cal.apply(32767, 0), (32767, 0));
            assert_eq!(cal.apply(-32767, 0), (-32767, 0));
        }
    }
    #[test]
    fn outer_below_inner_does_not_panic() {
        let cal = StickCal { inner: 0.9, outer: 0.5, ..Default::default() };
        assert_eq!(cal.apply(10000, 0), (0, 0));
        assert_eq!(cal.apply(32767, 0), (32767, 0));
    }
    #[test]
    fn pad_cal_leaves_buttons_and_triggers() {
        let s = PadState { buttons: 5, lt: 7, rt: 9, lx: 100, ..Default::default() };
        let out = PadCal::default().apply(s);
        assert_eq!((out.buttons, out.lt, out.rt, out.lx), (5, 7, 9, 0));
    }
    #[test]
    fn measured_range_makes_every_direction_reach_full() {
        // Yatayda 0.8'e, dikeyde 1.0'a varan stick.
        let mut range = [0.0; DIRECTIONS];
        for (i, edge) in range.iter_mut().enumerate() {
            let a = i as f32 / DIRECTIONS as f32 * std::f32::consts::TAU;
            *edge = 1.0 / ((a.cos() / 0.8).powi(2) + a.sin().powi(2)).sqrt();
        }
        let cal = StickCal { range: Some(range), outer: 0.97, ..Default::default() };
        for i in 0..360 {
            let a = (i as f32).to_radians();
            let (x, y) = cal.apply((a.cos() * 0.8 * FULL) as i16, (a.sin() * FULL) as i16);
            let r = (x as f32 / FULL).hypot(y as f32 / FULL);
            assert!(r > 0.995, "{i}: {r}");
        }
    }
    #[test]
    fn calibration_saved_by_an_older_version_loads() {
        let old = r#"{"center_x":0.1,"center_y":0,"inner":0.1,"outer":1}"#;
        assert_eq!(serde_json::from_str::<StickCal>(old).unwrap().range, None);
    }
}

use crate::input::PadState;
use serde::{Deserialize, Serialize};

const FULL: f32 = 32767.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StickCal {
    pub center_x: f32,
    pub center_y: f32,
    pub inner: f32,
    pub outer: f32,
}

impl Default for StickCal {
    fn default() -> Self {
        Self { center_x: 0.0, center_y: 0.0, inner: 0.08, outer: 1.0 }
    }
}

impl StickCal {
    pub fn apply(&self, x: i16, y: i16) -> (i16, i16) {
        let vx = x as f32 / FULL - self.center_x;
        let vy = y as f32 / FULL - self.center_y;
        let r = vx.hypot(vy);
        if r <= self.inner || r == 0.0 {
            return (0, 0);
        }
        // Kayık merkezden kenara mesafe yöne göre değişir; tam itiş yine tam çıkmalı.
        let along = (self.center_x * vx + self.center_y * vy) / r;
        let rest = self.center_x.hypot(self.center_y);
        let edge = (along * along + (1.0 - rest * rest).max(0.0)).sqrt() - along;
        let span = self.outer * edge - self.inner;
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

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct DriftReport {
    pub center_x: f32,
    pub center_y: f32,
    pub noise: f32,
    pub suggested_inner: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
pub enum CalError {
    #[error("yeterli örnek yok")]
    TooFewSamples,
    #[error("ölçüm sırasında stick hareket etti")]
    StickMoved,
}

pub fn measure(samples: &[(i16, i16)]) -> Result<DriftReport, CalError> {
    if samples.len() < 100 {
        return Err(CalError::TooFewSamples);
    }
    let n = samples.len() as f32;
    let norm = |v: i16| v as f32 / FULL;
    let center_x = samples.iter().map(|s| norm(s.0)).sum::<f32>() / n;
    let center_y = samples.iter().map(|s| norm(s.1)).sum::<f32>() / n;
    let noise = samples
        .iter()
        .map(|s| (norm(s.0) - center_x).hypot(norm(s.1) - center_y))
        .fold(0.0, f32::max);
    if noise > 0.15 || center_x.hypot(center_y) > 0.35 {
        return Err(CalError::StickMoved);
    }
    Ok(DriftReport { center_x, center_y, noise, suggested_inner: noise + 0.02 })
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
    fn measure_rejects_movement() {
        let mut v = vec![(0, 0); 100];
        v.extend(vec![(20000, 0); 100]);
        assert_eq!(measure(&v), Err(CalError::StickMoved));
    }
    #[test]
    fn measure_rejects_too_few_samples() {
        assert_eq!(measure(&[(0, 0); 99]), Err(CalError::TooFewSamples));
    }
    #[test]
    fn measure_constant_drift() {
        let r = measure(&vec![(3277, 0); 200]).unwrap();
        assert!((r.center_x - 0.1).abs() < 0.001);
        assert!(r.noise < 0.001);
        assert!((r.suggested_inner - 0.02).abs() < 0.002);
    }
}

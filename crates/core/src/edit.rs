use crate::input::PadState;
use crate::profile::{Frame, Macro};

fn state_at(m: &Macro, t: u32) -> PadState {
    m.frames.iter().take_while(|f| f.t_ms <= t).last().map_or_else(PadState::default, |f| f.state)
}

/// `[start, end)` aralığını tutar. Boş sonuç verecek aralık değişiklik yapmaz.
pub fn trim(m: &Macro, start_ms: u32, end_ms: u32) -> Macro {
    let end = end_ms.min(m.duration_ms);
    if start_ms >= end {
        return m.clone();
    }
    let mut frames = vec![Frame { t_ms: 0, state: state_at(m, start_ms) }];
    frames.extend(
        m.frames
            .iter()
            .filter(|f| f.t_ms > start_ms && f.t_ms < end)
            .map(|f| Frame { t_ms: f.t_ms - start_ms, state: f.state }),
    );
    Macro { duration_ms: end - start_ms, frames, ..m.clone() }
}

/// `[start, end)` aralığını siler. Her şeyi silecek aralık değişiklik yapmaz.
pub fn delete_range(m: &Macro, start_ms: u32, end_ms: u32) -> Macro {
    let end = end_ms.min(m.duration_ms);
    if start_ms >= end || end - start_ms >= m.duration_ms {
        return m.clone();
    }
    let cut = end - start_ms;
    let duration_ms = m.duration_ms - cut;
    let mut frames: Vec<Frame> = m.frames.iter().filter(|f| f.t_ms < start_ms).copied().collect();
    if start_ms < duration_ms {
        frames.push(Frame { t_ms: start_ms, state: state_at(m, end) });
    }
    frames.extend(
        m.frames.iter().filter(|f| f.t_ms > end).map(|f| Frame { t_ms: f.t_ms - cut, state: f.state }),
    );
    Macro { duration_ms, frames, ..m.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::PadState;
    use crate::profile::{Frame, Macro};

    fn sample() -> Macro {
        let frames = (0..4u32)
            .map(|i| Frame { t_ms: i * 100, state: PadState { buttons: i as u16 + 1, ..Default::default() } })
            .collect();
        Macro { version: 2, name: "a".into(), created_at: String::new(), duration_ms: 400, frames }
    }
    fn view(m: &Macro) -> Vec<(u32, u16)> {
        m.frames.iter().map(|f| (f.t_ms, f.state.buttons)).collect()
    }

    #[test]
    fn trim_rebases_to_zero() {
        let m = trim(&sample(), 100, 250);
        assert_eq!(m.duration_ms, 150);
        assert_eq!(view(&m), vec![(0, 2), (100, 3)]);
    }
    #[test]
    fn delete_range_shifts_later_frames() {
        let m = delete_range(&sample(), 100, 200);
        assert_eq!(m.duration_ms, 300);
        assert_eq!(view(&m), vec![(0, 1), (100, 3), (200, 4)]);
    }
    #[test]
    fn ranges_that_would_empty_the_macro_change_nothing() {
        assert_eq!(trim(&sample(), 300, 300), sample());
        assert_eq!(delete_range(&sample(), 0, 999), sample());
    }
}

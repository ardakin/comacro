/// SDL'de +y aşağı, `PadState`'te yukarı.
pub fn invert_y(v: i16) -> i16 {
    v.checked_neg().unwrap_or(i16::MAX)
}

/// SDL tetik aralığı 0..32767.
pub fn trigger(v: i16) -> u8 {
    (u32::from(v.max(0) as u16) * 255 / 32767) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_y_min_inverts_to_max() {
        assert_eq!(invert_y(i16::MIN), i16::MAX);
        assert_eq!(invert_y(1000), -1000);
    }
    #[test]
    fn trigger_full_is_255() {
        assert_eq!((trigger(32767), trigger(0), trigger(-5)), (255, 0, 0));
    }
}

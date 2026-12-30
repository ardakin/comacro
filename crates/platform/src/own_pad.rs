//! Kendi sanal kumandamızı girdi listesinden ayıklar.
//!
//! probe çıktısı (examples/probe.rs): sanal kumanda SDL'de `Xbox 360 Controller`,
//! 045e:028e, type=Xbox360, path="XInput#0" olarak görünüyor. Gerçek kablolu bir
//! 360 kumandası aynı alanları taşıdığı için alanlarla ayrım yapılmıyor; takma
//! sonrasında ilk beliren yeni id bizimki sayılıyor.

use std::collections::HashSet;

const WINDOW_MS: u64 = 2000;

#[derive(Debug, Default)]
pub struct OwnPadFilter {
    before: Option<HashSet<u32>>,
    since_ms: Option<u64>,
    hidden: HashSet<u32>,
}

impl OwnPadFilter {
    /// Sanal kumandayı takmadan hemen önce, o anki id'lerle çağrılır.
    pub fn before_plugin(&mut self, ids: &[u32]) {
        self.before = Some(ids.iter().copied().collect());
        self.since_ms = None;
    }

    pub fn visible(&mut self, ids: &[u32], now_ms: u64) -> Vec<u32> {
        if let Some(before) = &self.before {
            let since = *self.since_ms.get_or_insert(now_ms);
            if now_ms.saturating_sub(since) > WINDOW_MS {
                self.before = None;
            } else if let Some(own) = ids.iter().find(|id| !before.contains(id) && !self.hidden.contains(id)) {
                self.hidden.insert(*own);
                self.before = None;
            }
        }
        ids.iter().copied().filter(|id| !self.hidden.contains(id)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_id_after_plugin_is_hidden() {
        let mut f = OwnPadFilter::default();
        f.before_plugin(&[1]);
        assert_eq!(f.visible(&[1, 2], 100), vec![1]);
    }
    #[test]
    fn existing_real_360_stays_visible() {
        let mut f = OwnPadFilter::default();
        f.before_plugin(&[1, 7]);
        assert_eq!(f.visible(&[1, 7, 8], 0), vec![1, 7]);
    }
    #[test]
    fn id_appearing_after_2s_is_visible() {
        let mut f = OwnPadFilter::default();
        f.before_plugin(&[1]);
        assert_eq!(f.visible(&[1], 0), vec![1]);
        assert_eq!(f.visible(&[1, 2], 2500), vec![1, 2]);
    }
    #[test]
    fn hidden_id_stays_hidden() {
        let mut f = OwnPadFilter::default();
        f.before_plugin(&[1]);
        f.visible(&[1, 2], 0);
        assert_eq!(f.visible(&[1, 2, 3], 9000), vec![1, 3]);
    }
    #[test]
    fn only_one_id_per_plugin_is_hidden() {
        let mut f = OwnPadFilter::default();
        f.before_plugin(&[]);
        assert_eq!(f.visible(&[4, 5], 0), vec![5]);
    }
}

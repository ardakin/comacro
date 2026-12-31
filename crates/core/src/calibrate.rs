//! Üç adımlı stick kalibrasyonu: dinlenme (titreme), bırakma (merkez), kenar turu (menzil).

use crate::drift::{direction, StickCal, DIRECTIONS, FULL};
use serde::Serialize;
use std::f32::consts::{PI, TAU};

const REST_MS: u64 = 3000;
/// Dinlenirken bundan fazla oynayan stick'e dokunuluyordur.
const REST_MOVE: f32 = 0.08;
/// Merkezden bundan uzakta duran stick dinlenmiyor, tutuluyordur.
const REST_MAX: f32 = 0.35;
const PUSHED: f32 = 0.5;
const SETTLE_MS: u64 = 400;
const EDGE_MIN: f32 = 0.5;
const TURNS: f32 = 3.0;
/// Tam itiş, ölçüm payı yüzünden %100'ün altında kalmasın.
const OUTER: f32 = 0.97;
const INNER_MARGIN: f32 = 0.015;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Rest,
    Release,
    Range,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// 0 sol, 1 sağ.
    pub stick: u8,
    pub step: Step,
    /// Adımın 0..1 ilerlemesi.
    pub progress: f32,
    /// Dinlenme sırasında stick oynadı, sayım baştan başladı.
    pub moved: bool,
    /// Bırakılan yönler: sağ, yukarı, sol, aşağı.
    pub released: [bool; 4],
    /// Bulunan merkez; bırakma adımı bitene kadar ilk tahmin.
    pub center: (f32, f32),
    /// Her yönde ölçülen kenar, ölçülmediyse 0.
    pub edges: [f32; DIRECTIONS],
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub cal: StickCal,
    /// Merkezin sıfırdan uzaklığı.
    pub offset: f32,
    /// Dokunulmazken titreme.
    pub noise: f32,
    /// Bırakıldığında döndüğü noktaların merkezden en büyük uzaklığı.
    pub spread: f32,
    pub edge_min: f32,
    pub edge_max: f32,
    /// Kenarın tam daireden ortalama sapması, düzeltmeden önce ve sonra.
    pub error_before: f32,
    pub error_after: f32,
}

type Point = (f32, f32);

fn distance(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Yerinde duran noktaların toplamı; `anchor`dan uzaklaşınca baştan başlar.
#[derive(Debug, Default)]
struct Still {
    since: u64,
    anchor: Point,
    sum: Point,
    count: u32,
    noise: f32,
}

impl Still {
    /// Nokta aynı yerdeyse ne kadardır durduğunu döndürür.
    fn add(&mut self, now: u64, p: Point, tolerance: f32) -> Option<u64> {
        let same = self.count > 0 && distance(p, self.anchor) <= tolerance;
        if !same {
            *self = Self { since: now, anchor: p, sum: p, count: 1, noise: 0.0 };
            return None;
        }
        self.sum = (self.sum.0 + p.0, self.sum.1 + p.1);
        self.count += 1;
        self.noise = self.noise.max(distance(p, self.mean()));
        Some(now.saturating_sub(self.since))
    }

    fn mean(&self) -> Point {
        let n = self.count.max(1) as f32;
        (self.sum.0 / n, self.sum.1 / n)
    }
}

pub struct Session {
    stick: u8,
    step: Step,
    still: Still,
    progress: f32,
    moved: bool,
    noise: f32,
    center: Point,
    /// İtilen yön; bırakılıp durulana kadar dolu.
    pushed: Option<usize>,
    push_peak: f32,
    released: [bool; 4],
    rests: Vec<Point>,
    edges: [f32; DIRECTIONS],
    /// Her yönün en uzak ham noktası.
    points: [Point; DIRECTIONS],
    angle: Option<f32>,
    travel: f32,
}

impl Session {
    pub fn new(stick: u8) -> Self {
        Self {
            stick,
            step: Step::Rest,
            still: Still::default(),
            progress: 0.0,
            moved: false,
            noise: 0.0,
            center: (0.0, 0.0),
            pushed: None,
            push_peak: 0.0,
            released: [false; 4],
            rests: Vec::new(),
            edges: [0.0; DIRECTIONS],
            points: [(0.0, 0.0); DIRECTIONS],
            angle: None,
            travel: 0.0,
        }
    }

    pub fn stick(&self) -> u8 {
        self.stick
    }

    pub fn progress(&self) -> Progress {
        Progress {
            stick: self.stick,
            step: self.step,
            progress: self.progress,
            moved: self.moved,
            released: self.released,
            center: self.center,
            edges: self.edges,
        }
    }

    /// Yeni örneği işler; son adım bitince sonucu döndürür.
    pub fn sample(&mut self, now: u64, x: i16, y: i16) -> Option<Report> {
        let p = (x as f32 / FULL, y as f32 / FULL);
        match self.step {
            Step::Rest => self.rest(now, p),
            Step::Release => self.release(now, p),
            Step::Range => return self.range(p),
        }
        None
    }

    fn rest(&mut self, now: u64, p: Point) {
        if distance(p, (0.0, 0.0)) > REST_MAX {
            self.moved = true;
            self.still = Still::default();
            self.progress = 0.0;
            return;
        }
        let first = self.still.count == 0;
        match self.still.add(now, p, REST_MOVE) {
            None => {
                self.moved |= !first;
                self.progress = 0.0;
            }
            Some(ms) => {
                self.progress = (ms as f32 / REST_MS as f32).min(1.0);
                if ms >= REST_MS {
                    self.noise = self.still.noise;
                    self.center = self.still.mean();
                    self.step = Step::Release;
                    self.moved = false;
                    self.progress = 0.0;
                }
            }
        }
    }

    fn release(&mut self, now: u64, p: Point) {
        let v = (p.0 - self.center.0, p.1 - self.center.1);
        let r = v.0.hypot(v.1);
        if r >= PUSHED {
            // Yön, itişin en uzak noktasından okunur.
            if self.pushed.is_none() || r > self.push_peak {
                self.push_peak = r;
                self.pushed = Some((direction(v.0, v.1) / DIRECTIONS as f32 * 4.0).round() as usize % 4);
            }
            self.still = Still::default();
            return;
        }
        let Some(side) = self.pushed else { return };
        if r > REST_MAX {
            self.still = Still::default();
            return;
        }
        let tolerance = (self.noise * 3.0).max(0.03);
        if self.still.add(now, p, tolerance).is_some_and(|ms| ms >= SETTLE_MS) {
            self.rests.push(self.still.mean());
            self.released[side] = true;
            self.pushed = None;
            self.progress = self.released.iter().filter(|d| **d).count() as f32 / 4.0;
            if self.released == [true; 4] {
                let n = self.rests.len() as f32;
                let sum = self.rests.iter().fold((0.0, 0.0), |a, r| (a.0 + r.0, a.1 + r.1));
                self.center = (sum.0 / n, sum.1 / n);
                self.step = Step::Range;
                self.progress = 0.0;
            }
        }
    }

    fn range(&mut self, p: Point) -> Option<Report> {
        let v = (p.0 - self.center.0, p.1 - self.center.1);
        let r = v.0.hypot(v.1);
        if r < EDGE_MIN {
            self.angle = None;
            return None;
        }
        let i = direction(v.0, v.1).round() as usize % DIRECTIONS;
        if r > self.edges[i] {
            self.edges[i] = r;
            self.points[i] = p;
        }
        let angle = v.1.atan2(v.0);
        if let Some(last) = self.angle.replace(angle) {
            self.travel += ((angle - last + PI).rem_euclid(TAU) - PI).abs();
        }
        let seen = self.edges.iter().filter(|e| **e > 0.0).count() as f32 / DIRECTIONS as f32;
        self.progress = seen.min(self.travel / (TURNS * TAU));
        (self.progress >= 1.0).then(|| self.report())
    }

    fn report(&self) -> Report {
        let spread = self.rests.iter().map(|r| distance(*r, self.center)).fold(0.0, f32::max);
        let cal = StickCal {
            center_x: self.center.0,
            center_y: self.center.1,
            inner: (spread + self.noise + INNER_MARGIN).min(REST_MAX),
            outer: OUTER,
            range: Some(self.edges),
        };
        let error = |points: &mut dyn Iterator<Item = Point>| {
            points.map(|p| (p.0.hypot(p.1) - 1.0).abs()).sum::<f32>() / DIRECTIONS as f32
        };
        let fixed = |p: &Point| {
            let (x, y) = cal.apply((p.0 * FULL) as i16, (p.1 * FULL) as i16);
            (x as f32 / FULL, y as f32 / FULL)
        };
        Report {
            cal,
            offset: self.center.0.hypot(self.center.1),
            noise: self.noise,
            spread,
            edge_min: self.edges.iter().copied().fold(f32::MAX, f32::min),
            edge_max: self.edges.iter().copied().fold(0.0, f32::max),
            error_before: error(&mut self.points.iter().copied()),
            error_after: error(&mut self.points.iter().map(fixed)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Hand {
        session: Session,
        now: u64,
    }
    impl Hand {
        fn new() -> Self {
            Self { session: Session::new(0), now: 0 }
        }
        /// Stick'i `ms` boyunca bir noktada tutar.
        fn hold(&mut self, x: f32, y: f32, ms: u64) {
            for _ in 0..ms {
                self.now += 1;
                assert!(self.session.sample(self.now, (x * FULL) as i16, (y * FULL) as i16).is_none());
            }
        }
        /// Dört yöne itip bırakır; stick geldiği yöne doğru `lag` kadar kaymış durur.
        fn releases(&mut self, center: Point, lag: f32) {
            for (x, y) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
                self.hold(x * 0.9, y * 0.9, 50);
                self.hold(center.0 + x * lag, center.1 + y * lag, 450);
            }
        }
        /// Merkezi 0 olan `(ax, ay)` yarıçaplı elipsin kenarında tur atar.
        fn turns(&mut self, n: f32, ax: f32, ay: f32) -> Option<Report> {
            for i in 0..(n * 720.0) as u32 {
                let a = (i as f32 / 2.0).to_radians();
                self.now += 1;
                let (x, y) = ((a.cos() * ax * FULL) as i16, (a.sin() * ay * FULL) as i16);
                if let Some(r) = self.session.sample(self.now, x, y) {
                    return Some(r);
                }
            }
            None
        }
        fn step(&self) -> Step {
            self.session.step
        }
    }

    #[test]
    fn full_session_finds_center_dead_zone_and_range() {
        let mut h = Hand::new();
        h.hold(0.1, 0.0, 3100);
        assert_eq!(h.step(), Step::Release);
        h.releases((0.1, 0.0), 0.04);
        assert_eq!(h.step(), Step::Range);
        let r = h.turns(4.0, 0.8, 0.95).expect("bitmedi");
        assert!((r.cal.center_x - 0.1).abs() < 0.002 && r.cal.center_y.abs() < 0.002);
        assert!((r.spread - 0.04).abs() < 0.002);
        assert!(r.cal.inner > r.spread && r.cal.inner < 0.07);
        assert!(r.error_before > 0.08, "{}", r.error_before);
        assert!(r.error_after < 0.01, "{}", r.error_after);
        // Bırakıldığı her noktada çıkış sıfır.
        for (x, y) in [(0.14, 0.0), (0.06, 0.0), (0.1, 0.04), (0.1, -0.04)] {
            assert_eq!(r.cal.apply((x * FULL) as i16, (y * FULL) as i16), (0, 0));
        }
    }
    #[test]
    fn touching_during_rest_restarts_the_count() {
        let mut h = Hand::new();
        h.hold(0.0, 0.0, 2900);
        h.hold(0.2, 0.0, 200);
        assert_eq!(h.step(), Step::Rest);
        assert!(h.session.progress().moved);
        h.hold(0.0, 0.0, 3100);
        assert_eq!(h.step(), Step::Release);
    }
    #[test]
    fn a_held_stick_is_not_rest() {
        let mut h = Hand::new();
        h.hold(0.6, 0.0, 4000);
        assert_eq!(h.step(), Step::Rest);
        assert_eq!(h.session.progress().progress, 0.0);
    }
    #[test]
    fn a_stick_held_slightly_during_rest_does_not_become_the_center() {
        let mut h = Hand::new();
        h.hold(0.3, 0.0, 3100);
        h.releases((0.0, 0.0), 0.02);
        let r = h.turns(4.0, 1.0, 1.0).expect("bitmedi");
        assert!(r.offset < 0.002, "{}", r.offset);
        assert!(r.cal.inner < 0.06);
    }
    #[test]
    fn repeating_one_direction_does_not_finish_the_release_step() {
        let mut h = Hand::new();
        h.hold(0.0, 0.0, 3100);
        for _ in 0..6 {
            h.hold(0.9, 0.0, 50);
            h.hold(0.0, 0.0, 450);
        }
        assert_eq!(h.step(), Step::Release);
        assert_eq!(h.session.progress().released, [true, false, false, false]);
    }
    #[test]
    fn half_circles_do_not_finish_the_range_step() {
        let mut h = Hand::new();
        h.hold(0.0, 0.0, 3100);
        h.releases((0.0, 0.0), 0.0);
        for _ in 0..10 {
            assert!(h.turns(0.5, 1.0, 1.0).is_none());
        }
    }
}

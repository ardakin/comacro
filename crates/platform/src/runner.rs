//! Motoru, fiziksel girdiyi ve sanal kumandayı birbirine bağlar.

use crate::hidhide::instance_id;
use crate::own_pad::OwnPadFilter;
use crate::{Hider, PadInfo, PadSource, VirtualPad};
use comacro_core::calibrate::{Progress, Report, Session};
use comacro_core::drift::PadCal;
use comacro_core::engine::{Engine, Mode};
use comacro_core::input::PadState;
use comacro_core::player::{Player, Repeat};
use comacro_core::profile::Macro;
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

const SNAPSHOT_EVERY_MS: u64 = 16;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Cmd {
    Select { id: u32 },
    Correction { on: bool },
    RecordStart,
    RecordStop,
    Play { mac: Macro, speed: f32, repeat: Repeat },
    Stop,
    SetCal { cal: Box<PadCal> },
    /// `stick`: 0 sol, 1 sağ.
    Calibrate { stick: u8 },
    CalibrateCancel,
    /// Seçili kumandayı titretir; `low` güçlü, `high` hafif motor.
    Rumble { low: u16, high: u16, ms: u32 },
    CheckDriver,
    Shutdown,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub pads: Vec<PadInfo>,
    pub selected: Option<u32>,
    pub mode: Mode,
    pub correction: bool,
    pub raw: PadState,
    pub out: PadState,
    pub driver_ok: bool,
    pub record_ms: u32,
    /// HidHide kurulu mu.
    pub hide_available: bool,
    /// Seçili kumanda şu an diğer uygulamalardan gizli mi.
    pub hidden: bool,
    pub calibration: Option<Progress>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum Event {
    State(Box<Snapshot>),
    /// Adı ve tarihi boştur; arayüz kaydederken doldurur.
    Recorded(Macro),
    Calibrated { stick: u8, report: Box<Report> },
    Error(String),
}

pub struct Runner<S, V> {
    source: S,
    pad: V,
    clock: Box<dyn FnMut() -> u64>,
    engine: Engine,
    filter: OwnPadFilter,
    cal: PadCal,
    pads: Vec<PadInfo>,
    all_ids: Vec<u32>,
    selected: Option<u32>,
    correction: bool,
    connected: bool,
    driver_ok: bool,
    raw: PadState,
    out: PadState,
    record_started: u64,
    last_snapshot: Option<u64>,
    calibration: Option<Session>,
    hider: Option<Box<dyn Hider>>,
    /// Gizlenmeye çalışılan aygıt; başarısız denemeyi her adımda yinelememek için.
    hide_target: Option<String>,
    hidden: bool,
}

impl<S: PadSource, V: VirtualPad> Runner<S, V> {
    pub fn new(source: S, pad: V, clock: Box<dyn FnMut() -> u64>) -> Self {
        let driver_ok = pad.available();
        Self {
            source,
            pad,
            clock,
            engine: Engine::default(),
            filter: OwnPadFilter::default(),
            cal: PadCal::default(),
            pads: Vec::new(),
            all_ids: Vec::new(),
            selected: None,
            correction: false,
            connected: false,
            driver_ok,
            raw: PadState::default(),
            out: PadState::default(),
            record_started: 0,
            last_snapshot: None,
            calibration: None,
            hider: None,
            hide_target: None,
            hidden: false,
        }
    }

    pub fn set_hider(&mut self, hider: Box<dyn Hider>) {
        self.hider = Some(hider);
    }

    /// Düzeltme açıkken seçili kumanda gizli, değilken görünür olmalı.
    fn sync_hiding(&mut self, events: &mut Vec<Event>) {
        let Some(hider) = &mut self.hider else { return };
        let target = self
            .correction
            .then(|| self.pads.iter().find(|p| Some(p.id) == self.selected))
            .flatten()
            .and_then(|p| instance_id(p.path.as_deref()?));
        if target == self.hide_target {
            return;
        }
        if self.hide_target.take().is_some() {
            match hider.restore() {
                Ok(()) => self.hidden = false,
                Err(e) => events.push(Event::Error(e)),
            }
        }
        if let Some(id) = &target {
            match hider.hide(id) {
                Ok(()) => self.hidden = true,
                Err(e) => events.push(Event::Error(e)),
            }
        }
        self.hide_target = target;
    }

    /// Çıkışta, önceki deneme başarısız olduysa da gizlemeyi geri al.
    fn restore_on_exit(&mut self, events: &mut Vec<Event>) {
        let Some(hider) = &mut self.hider else { return };
        let mut result = Ok(());
        for _ in 0..3 {
            result = hider.restore();
            if result.is_ok() {
                self.hidden = false;
                return;
            }
        }
        if let Err(e) = result {
            events.push(Event::Error(e));
        }
    }

    fn connect(&mut self, events: &mut Vec<Event>) -> bool {
        if self.connected {
            return true;
        }
        self.filter.before_plugin(&self.all_ids);
        match self.pad.connect() {
            Ok(()) => {
                self.connected = true;
                self.driver_ok = true;
            }
            Err(e) => {
                self.driver_ok = self.pad.available();
                events.push(Event::Error(e.to_string()));
            }
        }
        self.connected
    }

    fn disconnect(&mut self) {
        if self.connected {
            let _ = self.pad.send(&PadState::default());
            self.pad.disconnect();
            self.connected = false;
        }
    }

    fn finish_recording(&mut self, events: &mut Vec<Event>) {
        let now = (self.clock)();
        if let Some(mac) = self.engine.stop_recording(now, "", "") {
            events.push(Event::Recorded(mac));
        }
    }

    pub fn handle(&mut self, cmd: Cmd) -> Vec<Event> {
        let mut events = Vec::new();
        match cmd {
            Cmd::Select { id } => {
                if self.pads.iter().any(|p| p.id == id) {
                    // Kayıt tek bir kumandaya aittir.
                    self.finish_recording(&mut events);
                    if self.selected != Some(id) {
                        self.calibration = None;
                    }
                    self.selected = Some(id);
                }
            }
            Cmd::Correction { on } => {
                if !on || self.connect(&mut events) {
                    self.correction = on;
                    self.engine.set_correction(on);
                }
            }
            Cmd::RecordStart => {
                if self.selected.is_none() {
                    events.push(Event::Error("kumanda bağlı değil".into()));
                } else {
                    let now = (self.clock)();
                    if matches!(self.engine.mode(), Mode::Idle | Mode::Correction) {
                        self.record_started = now;
                    }
                    self.engine.start_recording(now);
                }
            }
            Cmd::RecordStop => self.finish_recording(&mut events),
            Cmd::Play { mac, speed, repeat } => {
                // Takma süresi oynatmanın başından yemesin diye saat sonra okunur.
                if matches!(self.engine.mode(), Mode::Idle | Mode::Correction) && self.connect(&mut events) {
                    let now = (self.clock)();
                    self.engine.play(now, Player::new(mac, speed, repeat));
                }
            }
            Cmd::Stop => {
                self.calibration = None;
                self.finish_recording(&mut events);
                self.engine.stop();
            }
            Cmd::SetCal { cal } => {
                self.cal = *cal;
                self.engine.set_cal(*cal);
            }
            Cmd::Calibrate { stick } => {
                if self.selected.is_some() && self.engine.mode() != Mode::Playing {
                    self.calibration = Some(Session::new(stick));
                }
            }
            Cmd::CalibrateCancel => self.calibration = None,
            Cmd::Rumble { low, high, ms } => {
                if let Some(Err(e)) = self.selected.map(|id| self.source.rumble(id, low, high, ms)) {
                    events.push(Event::Error(e));
                }
            }
            Cmd::CheckDriver => self.driver_ok = self.pad.available(),
            Cmd::Shutdown => {
                self.engine.set_correction(false);
                self.engine.stop();
                self.correction = false;
                self.disconnect();
                self.hide_target = None;
                self.restore_on_exit(&mut events);
            }
        }
        self.sync_hiding(&mut events);
        events
    }

    fn sample_calibration(&mut self, now: u64, input: Option<PadState>, events: &mut Vec<Event>) {
        let Some(session) = &mut self.calibration else { return };
        // Kumanda koptu: yarım ölçüm başka kumandayla sürmesin.
        let Some(s) = input else {
            self.calibration = None;
            return;
        };
        let (x, y) = if session.stick() == 0 { (s.lx, s.ly) } else { (s.rx, s.ry) };
        if let Some(report) = session.sample(now, x, y) {
            events.push(Event::Calibrated { stick: session.stick(), report: Box::new(report) });
            self.calibration = None;
        }
    }

    pub fn step(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        let infos = self.source.poll();
        let now = (self.clock)();
        self.all_ids = infos.iter().map(|p| p.id).collect();
        let visible = self.filter.visible(&self.all_ids, now);
        self.pads = infos.into_iter().filter(|p| visible.contains(&p.id)).collect();

        // Seçili kumanda koptuysa bu adımda girdi yok; yenisi bir sonraki adımda okunur.
        let input = self.selected.filter(|id| visible.contains(id)).and_then(|id| self.source.read(id));
        if input.is_none() {
            self.selected = visible.first().copied();
        }
        self.raw = input.unwrap_or_default();
        self.sample_calibration(now, input, &mut events);

        let was_recording = self.engine.mode() == Mode::Recording;
        let tick = self.engine.tick(now, input);
        if was_recording && self.engine.mode() != Mode::Recording {
            self.finish_recording(&mut events);
        }
        self.out = match (self.engine.mode(), tick.out) {
            (Mode::Playing, Some(out)) => out,
            _ => self.cal.apply(self.raw),
        };

        if let (Some(out), true) = (tick.out, self.connected) {
            if let Err(e) = self.pad.send(&out) {
                events.push(Event::Error(e.to_string()));
                self.engine.set_correction(false);
                self.engine.stop();
                self.correction = false;
                self.disconnect();
            }
        }
        self.sync_hiding(&mut events);
        // Sanal kumanda yalnızca gerektiği sürece takılı kalır.
        let needed = self.correction || self.engine.mode() == Mode::Playing;
        if !needed {
            self.disconnect();
        }

        if self.last_snapshot.is_none_or(|t| now.saturating_sub(t) >= SNAPSHOT_EVERY_MS) {
            self.last_snapshot = Some(now);
            events.push(Event::State(Box::new(self.snapshot(now))));
        }
        events
    }

    fn snapshot(&self, now: u64) -> Snapshot {
        let recording = self.engine.mode() == Mode::Recording;
        Snapshot {
            pads: self.pads.clone(),
            selected: self.selected,
            mode: self.engine.mode(),
            correction: self.correction,
            raw: self.raw,
            out: self.out,
            driver_ok: self.driver_ok,
            hide_available: self.hider.is_some(),
            hidden: self.hidden,
            calibration: self.calibration.as_ref().map(Session::progress),
            record_ms: if recording { now.saturating_sub(self.record_started) as u32 } else { 0 },
        }
    }
}

/// Runner'ı kendi iş parçacığında çalıştırır. SDL iş parçacığına bağlı olduğu için
/// aygıtlar `make` ile o iş parçacığında oluşturulur.
pub fn spawn<S, V>(
    make: impl FnOnce() -> Result<(S, V), String> + Send + 'static,
    hider: Option<Box<dyn Hider + Send>>,
    commands: Receiver<Cmd>,
    events: Sender<Event>,
) -> std::thread::JoinHandle<()>
where
    S: PadSource + 'static,
    V: VirtualPad + 'static,
{
    std::thread::spawn(move || {
        let (source, pad) = match make() {
            Ok(devices) => devices,
            Err(e) => {
                let _ = events.send(Event::Error(e));
                return;
            }
        };
        #[cfg(windows)]
        // SAFETY: parametre alan basit bir Win32 çağrısı; sonda `timeEndPeriod` ile eşlenir.
        unsafe {
            windows_sys::Win32::Media::timeBeginPeriod(1);
        }
        let start = Instant::now();
        let mut runner = Runner::new(source, pad, Box::new(move || start.elapsed().as_millis() as u64));
        if let Some(hider) = hider {
            runner.set_hider(hider);
        }
        'run: loop {
            let mut out = Vec::new();
            loop {
                match commands.try_recv() {
                    Ok(cmd) => {
                        let shutdown = matches!(cmd, Cmd::Shutdown);
                        out.extend(runner.handle(cmd));
                        if shutdown {
                            break 'run;
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        runner.handle(Cmd::Shutdown);
                        break 'run;
                    }
                }
            }
            out.extend(runner.step());
            for event in out {
                let _ = events.send(event);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        #[cfg(windows)]
        // SAFETY: yukarıdaki `timeBeginPeriod(1)` çağrısının eşi.
        unsafe {
            windows_sys::Win32::Media::timeEndPeriod(1);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{OutputError, PadInfo, PadSource, VirtualPad};
    use comacro_core::calibrate::Step;
    use comacro_core::input::{PadKind, PadState};
    use comacro_core::player::Repeat;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct World {
        pads: Vec<u32>,
        state: PadState,
        sent: Vec<PadState>,
        connected: bool,
        driver_missing: bool,
        now: u64,
        hide_log: Vec<String>,
        restore_failures: u32,
        path: Option<String>,
    }
    type Shared = Arc<Mutex<World>>;
    struct Source(Shared);
    struct Pad(Shared);

    impl PadSource for Source {
        fn poll(&mut self) -> Vec<PadInfo> {
            let w = self.0.lock().unwrap();
            w.pads.iter().map(|&id| PadInfo { id, name: format!("pad{id}"), kind: PadKind::Xbox, path: w.path.clone() }).collect()
        }
        fn read(&mut self, id: u32) -> Option<PadState> {
            let w = self.0.lock().unwrap();
            w.pads.contains(&id).then_some(w.state)
        }
    }
    impl VirtualPad for Pad {
        fn available(&self) -> bool {
            !self.0.lock().unwrap().driver_missing
        }
        fn connect(&mut self) -> Result<(), OutputError> {
            let mut w = self.0.lock().unwrap();
            if w.driver_missing {
                return Err(OutputError::DriverMissing);
            }
            if !w.connected {
                w.connected = true;
                // Sanal kumanda SDL'de yeni bir id olarak belirir.
                w.pads.push(99);
            }
            Ok(())
        }
        fn send(&mut self, s: &PadState) -> Result<(), OutputError> {
            self.0.lock().unwrap().sent.push(*s);
            Ok(())
        }
        fn disconnect(&mut self) {
            let mut w = self.0.lock().unwrap();
            w.connected = false;
            w.pads.retain(|&id| id != 99);
        }
    }

    fn setup() -> (Runner<Source, Pad>, Shared) {
        let w: Shared = Arc::new(Mutex::new(World { pads: vec![1], ..Default::default() }));
        let clock = w.clone();
        let mut r = Runner::new(Source(w.clone()), Pad(w.clone()), Box::new(move || clock.lock().unwrap().now));
        r.step();
        (r, w)
    }
    /// `ms` boyunca her milisaniyede bir adım; üretilen olayları döndürür.
    fn run(r: &mut Runner<Source, Pad>, w: &Shared, ms: u64) -> Vec<Event> {
        let mut out = Vec::new();
        for _ in 0..ms {
            w.lock().unwrap().now += 1;
            out.extend(r.step());
        }
        out
    }
    fn press(w: &Shared, buttons: u16) {
        w.lock().unwrap().state = PadState { buttons, ..Default::default() };
    }
    fn last_snapshot(events: &[Event]) -> &Snapshot {
        events.iter().rev().find_map(|e| match e { Event::State(s) => Some(s), _ => None }).expect("durum yok")
    }
    fn recorded(events: &[Event]) -> Option<&Macro> {
        events.iter().find_map(|e| match e { Event::Recorded(m) => Some(m), _ => None })
    }
    fn record_one(r: &mut Runner<Source, Pad>, w: &Shared) -> Macro {
        press(w, 0x1000);
        r.handle(Cmd::RecordStart);
        run(r, w, 50);
        let ev = r.handle(Cmd::RecordStop);
        press(w, 0);
        recorded(&ev).unwrap().clone()
    }
    fn play(mac: Macro) -> Cmd {
        Cmd::Play { mac, speed: 1.0, repeat: Repeat::Forever }
    }

    #[test]
    fn play_sends_states_then_neutral_on_stop() {
        let (mut r, w) = setup();
        let mac = record_one(&mut r, &w);
        r.handle(play(mac));
        run(&mut r, &w, 10);
        assert!(w.lock().unwrap().connected);
        assert_eq!(w.lock().unwrap().sent.last().unwrap().buttons, 0x1000);
        r.handle(Cmd::Stop);
        run(&mut r, &w, 2);
        let w = w.lock().unwrap();
        assert_eq!(*w.sent.last().unwrap(), PadState::default());
        assert!(!w.connected);
    }
    #[test]
    fn missing_driver_allows_record_but_errors_on_play() {
        let (mut r, w) = setup();
        w.lock().unwrap().driver_missing = true;
        let mac = record_one(&mut r, &w);
        let ev = r.handle(play(mac));
        assert!(matches!(ev.as_slice(), [Event::Error(_)]));
        assert_eq!(last_snapshot(&run(&mut r, &w, 20)).mode, Mode::Idle);
    }
    #[test]
    fn shutdown_neutralizes_and_disconnects() {
        let (mut r, w) = setup();
        r.handle(Cmd::Correction { on: true });
        press(&w, 0x2000);
        run(&mut r, &w, 5);
        r.handle(Cmd::Shutdown);
        let w = w.lock().unwrap();
        assert_eq!(*w.sent.last().unwrap(), PadState::default());
        assert!(!w.connected);
    }
    #[test]
    fn own_virtual_pad_is_not_listed() {
        let (mut r, w) = setup();
        r.handle(Cmd::Correction { on: true });
        let ev = run(&mut r, &w, 40);
        let s = last_snapshot(&ev);
        assert_eq!(s.pads.iter().map(|p| p.id).collect::<Vec<_>>(), vec![1]);
        assert!(s.correction);
    }
    #[test]
    fn unplugging_while_recording_emits_the_recording() {
        let (mut r, w) = setup();
        press(&w, 0x1000);
        r.handle(Cmd::RecordStart);
        run(&mut r, &w, 30);
        w.lock().unwrap().pads.clear();
        let ev = run(&mut r, &w, 40);
        assert_eq!(recorded(&ev).unwrap().frames.len(), 1);
        assert_eq!(last_snapshot(&ev).selected, None);
    }
    #[test]
    fn stop_while_recording_keeps_the_recording() {
        let (mut r, w) = setup();
        r.handle(Cmd::RecordStart);
        run(&mut r, &w, 30);
        assert!(recorded(&r.handle(Cmd::Stop)).is_some());
    }
    #[test]
    fn commands_from_the_ui_deserialize() {
        for json in [
            r#"{"type":"select","id":1}"#,
            r#"{"type":"correction","on":true}"#,
            r#"{"type":"recordStart"}"#,
            r#"{"type":"checkDriver"}"#,
            r#"{"type":"calibrate","stick":1}"#,
            r#"{"type":"calibrateCancel"}"#,
            r#"{"type":"rumble","low":1,"high":65535,"ms":200}"#,
            r#"{"type":"play","speed":1.0,"repeat":{"times":3},"mac":{"version":2,"name":"","created_at":"","duration_ms":1,"frames":[]}}"#,
            r#"{"type":"setCal","cal":{"left":{"center_x":0,"center_y":0,"inner":0.1,"outer":1},"right":{"center_x":0,"center_y":0,"inner":0.1,"outer":1}}}"#,
        ] {
            serde_json::from_str::<Cmd>(json).unwrap_or_else(|e| panic!("{json}: {e}"));
        }
    }
    struct Hide(Shared);
    impl crate::Hider for Hide {
        fn hide(&mut self, id: &str) -> Result<(), String> {
            self.0.lock().unwrap().hide_log.push(format!("hide {id}"));
            Ok(())
        }
        fn restore(&mut self) -> Result<(), String> {
            let mut w = self.0.lock().unwrap();
            w.hide_log.push("restore".into());
            if w.restore_failures > 0 {
                w.restore_failures -= 1;
                return Err("zaman aşımı".into());
            }
            Ok(())
        }
    }
    fn log(w: &Shared) -> Vec<String> {
        std::mem::take(&mut w.lock().unwrap().hide_log)
    }

    #[test]
    fn correction_hides_the_selected_pad_and_restores_it() {
        let (mut r, w) = setup();
        r.set_hider(Box::new(Hide(w.clone())));
        w.lock().unwrap().path = Some(r"\\?\hid#vid_1#2#{g}".into());
        run(&mut r, &w, 2);
        r.handle(Cmd::Correction { on: true });
        let ev = run(&mut r, &w, 40);
        assert_eq!(log(&w), [r"hide HID\VID_1\2"]);
        assert!(last_snapshot(&ev).hidden);
        r.handle(Cmd::Correction { on: false });
        let ev = run(&mut r, &w, 40);
        assert_eq!(log(&w), ["restore"]);
        assert!(!last_snapshot(&ev).hidden);
    }
    #[test]
    fn shutdown_and_unplug_restore_the_pad() {
        let (mut r, w) = setup();
        r.set_hider(Box::new(Hide(w.clone())));
        w.lock().unwrap().path = Some(r"\\?\hid#vid_1#2#{g}".into());
        run(&mut r, &w, 2);
        r.handle(Cmd::Correction { on: true });
        log(&w);
        w.lock().unwrap().pads.retain(|&id| id == 99);
        run(&mut r, &w, 2);
        assert_eq!(log(&w), ["restore"]);
        w.lock().unwrap().pads.push(1);
        run(&mut r, &w, 2);
        assert_eq!(log(&w), [r"hide HID\VID_1\2"]);
        r.handle(Cmd::Shutdown);
        assert_eq!(log(&w), ["restore"]);
    }
    #[test]
    fn shutdown_retries_a_restore_that_failed_earlier() {
        let (mut r, w) = setup();
        r.set_hider(Box::new(Hide(w.clone())));
        w.lock().unwrap().path = Some(r"\\?\hid#vid_1#2#{g}".into());
        run(&mut r, &w, 2);
        r.handle(Cmd::Correction { on: true });
        log(&w);
        w.lock().unwrap().restore_failures = 2;
        r.handle(Cmd::Correction { on: false });
        assert_eq!(log(&w), ["restore"]);
        let ev = r.handle(Cmd::Shutdown);
        assert_eq!(log(&w), ["restore", "restore"]);
        assert!(!ev.iter().any(|e| matches!(e, Event::Error(_))));
    }
    #[test]
    fn pad_without_hid_path_is_not_hidden() {
        let (mut r, w) = setup();
        r.set_hider(Box::new(Hide(w.clone())));
        w.lock().unwrap().path = Some("XInput#0".into());
        run(&mut r, &w, 2);
        r.handle(Cmd::Correction { on: true });
        let ev = run(&mut r, &w, 40);
        assert!(log(&w).is_empty());
        let s = last_snapshot(&ev);
        assert!(s.correction && s.hide_available && !s.hidden);
    }
    #[test]
    fn calibration_reports_progress_and_the_measured_stick() {
        let (mut r, w) = setup();
        w.lock().unwrap().state.rx = 3277;
        r.handle(Cmd::Calibrate { stick: 1 });
        let ev = run(&mut r, &w, 3100);
        assert_eq!(last_snapshot(&ev).calibration.as_ref().unwrap().step, Step::Release);
        for (x, y) in [(32767, 0), (0, 32767), (-32767, 0), (0, -32767)] {
            w.lock().unwrap().state = PadState { rx: x, ry: y, ..Default::default() };
            run(&mut r, &w, 30);
            w.lock().unwrap().state = PadState { rx: 3277, ..Default::default() };
            run(&mut r, &w, 450);
        }
        let mut ev = Vec::new();
        for i in 0..1600 {
            let a = (i as f32).to_radians();
            w.lock().unwrap().state = PadState { rx: (a.cos() * 32767.0) as i16, ry: (a.sin() * 32767.0) as i16, ..Default::default() };
            ev.extend(run(&mut r, &w, 1));
        }
        let got = ev.iter().find_map(|e| match e { Event::Calibrated { stick, report } => Some((*stick, report.cal)), _ => None });
        let (stick, cal) = got.expect("sonuç yok");
        assert_eq!(stick, 1);
        assert!((cal.center_x - 0.1).abs() < 0.002);
        assert!(last_snapshot(&ev).calibration.is_none());
    }
    #[test]
    fn unplugging_cancels_the_calibration() {
        let (mut r, w) = setup();
        r.handle(Cmd::Calibrate { stick: 0 });
        assert!(last_snapshot(&run(&mut r, &w, 40)).calibration.is_some());
        w.lock().unwrap().pads = vec![2];
        assert!(last_snapshot(&run(&mut r, &w, 40)).calibration.is_none());
    }
    #[test]
    fn selecting_another_pad_cancels_the_calibration() {
        let (mut r, w) = setup();
        w.lock().unwrap().pads = vec![1, 2];
        run(&mut r, &w, 2);
        r.handle(Cmd::Calibrate { stick: 0 });
        r.handle(Cmd::Select { id: 2 });
        assert!(last_snapshot(&run(&mut r, &w, 40)).calibration.is_none());
    }
}

//! Sanal kumandaya bilinen bir durum gönderip SDL'den geri okur.
#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use comacro_core::input::{btn, PadState};
    use comacro_platform::{sdl_input::SdlSource, vigem_output::VigemPad, PadSource, VirtualPad};
    use std::{thread::sleep, time::Duration};

    let mut source = SdlSource::new()?;
    let before: Vec<u32> = source.poll().iter().map(|p| p.id).collect();
    for p in source.poll() {
        println!("bağlı: {p:?}");
    }
    let mut pad = VigemPad::default();
    pad.connect()?;
    let sent = PadState { buttons: btn::A | btn::UP, lt: 255, rt: 0, lx: 32767, ly: 32767, rx: 0, ry: -32767 };
    pad.send(&sent)?;
    for _ in 0..200 {
        source.poll();
        sleep(Duration::from_millis(10));
    }
    // SDL bir eksenin ilk gördüğü değerini "başlangıç" sayar; önce nötrden geçiyoruz.
    for state in [PadState::default(), sent] {
        pad.send(&state)?;
        for _ in 0..20 {
            source.poll();
            sleep(Duration::from_millis(10));
        }
    }
    for p in source.poll() {
        if !before.contains(&p.id) {
            println!("sanal: {p:?}\nokunan:  {:?}\ngiden:   {sent:?}", source.read(p.id));
        }
    }
    Ok(())
}
#[cfg(not(windows))]
fn main() {}

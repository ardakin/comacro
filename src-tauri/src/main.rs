#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod hotkeys;
mod store;

use commands::AppState;
use comacro_core::engine::Mode;
use comacro_platform::hidhide::HidHide;
use comacro_platform::runner::{self, Cmd, Event};
use comacro_platform::Hider;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;
use std::thread::JoinHandle;
use tauri::{AppHandle, Emitter, Manager, RunEvent};

fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("comacro")
}

#[cfg(windows)]
fn devices() -> Result<(comacro_platform::sdl_input::SdlSource, comacro_platform::vigem_output::VigemPad), String> {
    Ok((comacro_platform::sdl_input::SdlSource::new()?, Default::default()))
}

/// Runner olaylarını arayüze iletir ve durdurma kısayolunu moda göre açıp kapatır.
fn forward(app: AppHandle, events: Receiver<Event>) {
    let mut started = false;
    for event in events {
        match &event {
            Event::State(s) => {
                started = true;
                let busy = matches!(s.mode, Mode::Recording | Mode::Playing);
                if let Err(e) = hotkeys::set_stop_active(&app, busy) {
                    let _ = app.emit("runner", Event::Error(e));
                }
            }
            Event::Error(e) if !started => {
                app.state::<AppState>().startup_errors.lock().unwrap().push(e.clone());
            }
            _ => {}
        }
        let _ = app.emit("runner", &event);
    }
}

fn main() {
    let (command_tx, command_rx) = channel();
    let (event_tx, event_rx) = channel();
    let mut hider = HidHide::detect(data_dir().join("hidden.json"));
    // Önceki çalışma çöktüyse gizli kalan kumandayı geri getir.
    let recover_error = hider.as_mut().and_then(|h| h.restore().err());
    let hider = hider.map(|h| Box::new(h) as Box<dyn Hider + Send>);
    let worker: Mutex<Option<JoinHandle<()>>> = Mutex::new(Some(runner::spawn(devices, hider, command_rx, event_tx)));
    let shutdown = command_tx.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            commands: command_tx,
            store: store::Store::new(data_dir()),
            startup_errors: Mutex::new(recover_error.into_iter().collect()),
        })
        .manage(hotkeys::Registered::default())
        .invoke_handler(tauri::generate_handler![
            commands::send_cmd,
            commands::startup_errors,
            commands::list_profiles,
            commands::load_profile,
            commands::save_profile,
            commands::rename_profile,
            commands::duplicate_profile,
            commands::delete_profile,
            commands::import_profile,
            commands::export_profile,
            commands::trim_macro,
            commands::delete_range_macro,
            commands::get_settings,
            commands::set_settings,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let state = app.state::<AppState>();
            if let Err(e) = hotkeys::apply(&handle, &state.store.settings().hotkeys) {
                state.startup_errors.lock().unwrap().push(e);
            }
            std::thread::spawn(move || forward(handle, event_rx));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("comacro başlatılamadı")
        .run(move |_, event| {
            if let RunEvent::Exit = event {
                // Sanal kumanda sıfırlanıp çıkarılmadan süreç kapanmasın.
                let _ = shutdown.send(Cmd::Shutdown);
                if let Some(worker) = worker.lock().unwrap().take() {
                    let _ = worker.join();
                }
            }
        });
}

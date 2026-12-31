use crate::hotkeys;
use crate::store::{Entry, Loaded, Settings, Store};
use comacro_core::edit;
use comacro_core::profile::Macro;
use comacro_platform::runner::Cmd;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use tauri::{AppHandle, State};

pub struct AppState {
    pub commands: Sender<Cmd>,
    pub store: Store,
    /// Arayüz dinlemeye başlamadan önce oluşan hatalar.
    pub startup_errors: Mutex<Vec<String>>,
}

#[tauri::command]
pub fn send_cmd(state: State<AppState>, cmd: Cmd) -> Result<(), String> {
    state.commands.send(cmd).map_err(|_| "girdi iş parçacığı çalışmıyor".into())
}

#[tauri::command]
pub fn startup_errors(state: State<AppState>) -> Vec<String> {
    state.startup_errors.lock().unwrap().clone()
}

#[tauri::command]
pub fn list_profiles(state: State<AppState>) -> Result<Vec<Entry>, String> {
    state.store.list()
}

#[tauri::command]
pub fn load_profile(state: State<AppState>, name: String) -> Result<Loaded, String> {
    state.store.load(&name)
}

#[tauri::command]
pub fn save_profile(state: State<AppState>, mac: Macro) -> Result<(), String> {
    state.store.save(&mac)
}

#[tauri::command]
pub fn rename_profile(state: State<AppState>, old: String, new: String) -> Result<(), String> {
    state.store.rename(&old, &new)
}

#[tauri::command]
pub fn duplicate_profile(state: State<AppState>, name: String) -> Result<String, String> {
    state.store.duplicate(&name)
}

#[tauri::command]
pub fn delete_profile(state: State<AppState>, name: String) -> Result<(), String> {
    state.store.delete(&name)
}

#[tauri::command]
pub fn import_profile(state: State<AppState>, path: String) -> Result<Loaded, String> {
    state.store.import(Path::new(&path))
}

#[tauri::command]
pub fn export_profile(state: State<AppState>, name: String, path: String) -> Result<(), String> {
    state.store.export(&name, Path::new(&path))
}

#[tauri::command]
pub fn trim_macro(mac: Macro, start_ms: u32, end_ms: u32) -> Macro {
    edit::trim(&mac, start_ms, end_ms)
}

#[tauri::command]
pub fn delete_range_macro(mac: Macro, start_ms: u32, end_ms: u32) -> Macro {
    edit::delete_range(&mac, start_ms, end_ms)
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.store.settings()
}

#[tauri::command]
pub fn set_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> Result<(), String> {
    let old = state.store.settings();
    if old.hotkeys != settings.hotkeys {
        if let Err(e) = hotkeys::apply(&app, &settings.hotkeys) {
            // Kullanılamayan kısayol kaydedilmez.
            let _ = hotkeys::apply(&app, &old.hotkeys);
            return Err(e);
        }
    }
    state.store.save_settings(&settings)
}

/// Arayüz yeni kısayol tuşu beklerken `on`; bitince kayıtlı kısayollar geri gelir.
#[tauri::command]
pub fn capture_hotkey(app: AppHandle, state: State<AppState>, on: bool) -> Result<(), String> {
    if on {
        hotkeys::release(&app)
    } else {
        hotkeys::apply(&app, &state.store.settings().hotkeys)
    }
}

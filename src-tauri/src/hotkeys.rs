//! Genel kısayollar. Durdurma tuşu yalnızca kayıt/oynatma sırasında yakalanır,
//! diğer zamanlarda oyuna kalır.

use crate::commands::AppState;
use crate::store::Hotkeys;
use comacro_platform::runner::Cmd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Default)]
pub struct Registered {
    stop_key: Mutex<String>,
    stop_active: AtomicBool,
}

fn parse(key: &str) -> Result<Shortcut, String> {
    key.parse().map_err(|_| format!("geçersiz kısayol: {key}"))
}

fn register(app: &AppHandle, key: &str, action: &'static str) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(parse(key)?, move |app, _, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            if action == "stop" {
                // Acil durdurma arayüze bağlı kalmasın.
                let _ = app.state::<AppState>().commands.send(Cmd::Stop);
            } else {
                let _ = app.emit("hotkey", action);
            }
        })
        .map_err(|e| format!("{key} kısayolu kaydedilemedi: {e}"))
}

pub fn apply(app: &AppHandle, keys: &Hotkeys) -> Result<(), String> {
    let all = [parse(&keys.record)?, parse(&keys.play)?, parse(&keys.stop)?];
    if all[0] == all[1] || all[0] == all[2] || all[1] == all[2] {
        return Err("kısayollar birbirinden farklı olmalı".into());
    }
    app.global_shortcut().unregister_all().map_err(|e| e.to_string())?;
    let state = app.state::<Registered>();
    *state.stop_key.lock().unwrap() = keys.stop.clone();
    register(app, &keys.record, "record")?;
    register(app, &keys.play, "play")?;
    if state.stop_active.load(Ordering::SeqCst) {
        register(app, &keys.stop, "stop")?;
    }
    Ok(())
}

/// Kayıtlı tuşlar arayüze ulaşmaz; yeni tuş seçilirken hepsi bırakılır.
pub fn release(app: &AppHandle) -> Result<(), String> {
    app.global_shortcut().unregister_all().map_err(|e| e.to_string())
}

pub fn set_stop_active(app: &AppHandle, active: bool) -> Result<(), String> {
    let state = app.state::<Registered>();
    if state.stop_active.swap(active, Ordering::SeqCst) == active {
        return Ok(());
    }
    let key = state.stop_key.lock().unwrap().clone();
    if active {
        register(app, &key, "stop")
    } else {
        app.global_shortcut().unregister(parse(&key)?).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_key_codes_are_valid_shortcuts() {
        for key in ["F8", "Escape", "KeyA", "Digit1", "ArrowUp", "Numpad0", "Space", "Control+Shift+KeyM", "Alt+F2", "Pause"] {
            assert!(parse(key).is_ok(), "{key}");
        }
        assert_ne!(parse("Control+KeyM").unwrap(), parse("KeyM").unwrap());
    }
}

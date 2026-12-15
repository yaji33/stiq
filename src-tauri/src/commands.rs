use std::fs;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use crate::{
    autostart,
    shortcut::parse_shortcut,
    state::{AppState, Note, Settings},
    storage::{note_file, read_settings, valid_id, write_note, write_settings},
    windows::{attach_note_focus_listener, create_note, MIN_NOTE_HEIGHT, MIN_NOTE_WIDTH},
};

#[tauri::command]
pub fn load_note(app: AppHandle, id: String) -> Result<Note, String> {
    let path = note_file(&app, &id)?;
    if !path.exists() {
        return Ok(Note::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_note(app: AppHandle, id: String, mut note: Note) -> Result<(), String> {
    if note.text.len() > 1_000_000 {
        return Err("note exceeds 1 MB size limit".into());
    }
    if !matches!(note.dock_side.as_deref(), Some("left") | Some("right")) {
        note.dock_side = None;
        note.undocked_bounds = None;
    }
    write_note(&app, &id, &note)
}

#[tauri::command]
pub async fn new_note(app: AppHandle) -> Result<(), String> {
    create_note(&app)
}

#[tauri::command]
pub async fn reopen_note(app: AppHandle, id: String) -> Result<(), String> {
    if !valid_id(&id) {
        return Err("invalid note id".into());
    }
    let label = format!("note-{id}");
    let Some(existing) = app.get_webview_window(&label) else {
        return Ok(());
    };
    let scale = existing.scale_factor().unwrap_or(1.0);
    let pos = existing.outer_position().ok().map(|p| p.to_logical::<f64>(scale));
    let size = existing.inner_size().ok().map(|s| s.to_logical::<f64>(scale));
    let settings = read_settings(&app);

    let is_docked = app
        .state::<AppState>()
        .docked_bounds
        .lock()
        .ok()
        .map(|m| m.contains_key(&label))
        .unwrap_or(false);

    let app_clone = app.clone();
    let note_id = id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _ = existing.destroy();
        for _ in 0..30 {
            if app_clone.get_webview_window(&label).is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        if let Ok(mut set) = app_clone.state::<AppState>().focus_on_reveal.lock() {
            set.insert(label.clone());
        }
        let mut builder = WebviewWindowBuilder::new(&app_clone, &label, WebviewUrl::default())
            .title("Stiq")
            .inner_size(
                size.map(|s| s.width.max(MIN_NOTE_WIDTH)).unwrap_or(300.0),
                size.map(|s| s.height.max(MIN_NOTE_HEIGHT)).unwrap_or(300.0),
            )
            .min_inner_size(MIN_NOTE_WIDTH, MIN_NOTE_HEIGHT)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .visible(false)
            .maximizable(false)
            .skip_taskbar(is_docked)
            .always_on_top(settings.always_on_top || is_docked);
        if let Some(p) = pos {
            builder = builder.position(p.x, p.y);
        }
        if let Ok(win) = builder.build() {
            attach_note_focus_listener(&win, &app_clone, &note_id);
        }
    });
    Ok(())
}

#[tauri::command]
pub fn reveal_note(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    let label = window.label().to_string();
    let state = app.state::<AppState>();
    let is_docked = state
        .docked_bounds
        .lock()
        .ok()
        .map(|m| m.contains_key(&label))
        .unwrap_or(false);
    let is_rolled = state
        .rolled_up
        .lock()
        .ok()
        .map(|m| m.contains_key(&label))
        .unwrap_or(false);
    if !is_docked && !is_rolled {
        let scale = window.scale_factor().unwrap_or(1.0);
        if let Ok(phys) = window.inner_size() {
            let logical = phys.to_logical::<f64>(scale);
            if logical.width < MIN_NOTE_WIDTH - 4.0 || logical.height < MIN_NOTE_HEIGHT - 4.0 {
                let _ = window.set_min_size(Some(LogicalSize::new(MIN_NOTE_WIDTH, MIN_NOTE_HEIGHT)));
                let _ = window.set_size(LogicalSize::new(
                    logical.width.max(300.0),
                    logical.height.max(300.0),
                ));
            }
        }
    }
    let should_focus = state
        .focus_on_reveal
        .lock()
        .ok()
        .map(|mut set| set.remove(&label))
        .unwrap_or(false);
    if is_docked {
        let _ = window.set_always_on_top(true);
        let _ = window.set_skip_taskbar(true);
    } else {
        crate::windows::ensure_window_on_screen(&app, &window);
    }
    window.show().map_err(|e| e.to_string())?;
    if should_focus {
        let settings = read_settings(&app);
        if !settings.always_on_top && !is_docked {
            let _ = window.set_always_on_top(true);
            let _ = window.set_focus();
            let _ = window.set_always_on_top(false);
        } else {
            let _ = window.set_focus();
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_rollup_state(
    app: AppHandle,
    id: String,
    expanded: Option<(f64, f64)>,
) -> Result<(), String> {
    if !valid_id(&id) {
        return Err("invalid note id".into());
    }
    let label = format!("note-{id}");
    if let Ok(mut map) = app.state::<AppState>().rolled_up.lock() {
        match expanded {
            Some(size) => {
                map.insert(label, size);
            }
            None => {
                map.remove(&label);
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_dock_state(
    app: AppHandle,
    id: String,
    bounds: Option<(i32, i32, u32, u32)>,
) -> Result<(), String> {
    if !valid_id(&id) {
        return Err("invalid note id".into());
    }
    let label = format!("note-{id}");
    if let Ok(mut map) = app.state::<AppState>().docked_bounds.lock() {
        match bounds {
            Some(b) => {
                map.insert(label.clone(), b);
            }
            None => {
                map.remove(&label);
            }
        }
    }
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.set_skip_taskbar(bounds.is_some());
    }
    Ok(())
}

#[tauri::command]
pub fn delete_note(app: AppHandle, id: String) -> Result<(), String> {
    let path = note_file(&app, &id)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    let label = format!("note-{id}");
    let state = app.state::<AppState>();
    if let Ok(mut map) = state.rolled_up.lock() {
        map.remove(&label);
    }
    if let Ok(mut map) = state.docked_bounds.lock() {
        map.remove(&label);
    }
    if let Ok(mut set) = state.focus_on_reveal.lock() {
        set.remove(&label);
    }
    Ok(())
}

#[cfg(windows)]
#[tauri::command]
pub fn is_left_mouse_down() -> bool {
    unsafe extern "system" {
        fn GetAsyncKeyState(vkey: i32) -> i16;
    }
    unsafe { (GetAsyncKeyState(0x01) as u16 & 0x8000) != 0 }
}

#[cfg(not(windows))]
#[tauri::command]
pub fn is_left_mouse_down() -> bool {
    false
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Settings {
    let mut s = read_settings(&app);
    s.launch_at_login = autostart::is_enabled(&app).unwrap_or(s.launch_at_login);
    s
}

#[tauri::command]
pub fn set_settings(app: AppHandle, mut settings: Settings) -> Result<(), String> {
    settings.font_size = settings.font_size.clamp(10, 32);
    let next_shortcut = parse_shortcut(&settings.new_note_shortcut)?;
    let state = app.state::<AppState>();
    let prev_saved = read_settings(&app);
    let active_set = state
        .active_shortcut
        .lock()
        .ok()
        .map(|g| g.is_some())
        .unwrap_or(false);

    if active_set || settings.new_note_shortcut != prev_saved.new_note_shortcut {
        let mut guard = state.active_shortcut.lock().map_err(|e| e.to_string())?;
        let prev = *guard;
        if prev != Some(next_shortcut) {
            if let Some(old) = prev {
                let _ = app.global_shortcut().unregister(old);
            }
            if let Err(e) = app.global_shortcut().register(next_shortcut) {
                if let Some(old) = prev {
                    let _ = app.global_shortcut().register(old);
                }
                return Err(format!(
                    "Could not register '{}': {e}",
                    settings.new_note_shortcut
                ));
            }
            *guard = Some(next_shortcut);
        }
    }

    let current_auto = autostart::is_enabled(&app).unwrap_or(false);
    if settings.launch_at_login != current_auto {
        autostart::set_enabled(&app, settings.launch_at_login)?;
    }
    if let Ok(guard) = state.autostart_item.lock() {
        if let Some(item) = guard.as_ref() {
            let _ = item.set_checked(settings.launch_at_login);
        }
    }

    write_settings(&app, &settings)?;
    for (label, win) in app.webview_windows() {
        if label.starts_with("note-") {
            let keep_top = state
                .docked_bounds
                .lock()
                .ok()
                .map(|m| m.contains_key(&label))
                .unwrap_or(false);
            let _ = win.set_always_on_top(settings.always_on_top || keep_top);
        }
    }
    app.emit("settings-changed", &settings)
        .map_err(|e| e.to_string())
}

mod autostart;
mod commands;
mod shortcut;
mod single_instance;
mod state;
mod storage;
mod tray;
mod windows;

use std::fs;
use tauri::{Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_window_state::{Builder as WindowStateBuilder, StateFlags};

use crate::{
    shortcut::{default_shortcut, parse_shortcut},
    state::{AppState, Note},
    storage::{list_ids, new_id, note_file, read_note, read_settings, write_note},
    windows::{create_note, open_note_window},
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let Some(instance_guard) = single_instance::acquire_or_activate() else {
        return;
    };

    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            WindowStateBuilder::default()
                .with_state_flags(StateFlags::POSITION | StateFlags::SIZE)
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let matches = app
                            .try_state::<AppState>()
                            .and_then(|s| {
                                s.active_shortcut
                                    .lock()
                                    .ok()
                                    .map(|g| *g == Some(*shortcut))
                            })
                            .unwrap_or(false);
                        if matches {
                            let app = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let _ = create_note(&app);
                            });
                        }
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let handle = app.handle().clone();
            let mut ids = list_ids(&handle)?;

            let old = handle.path().app_data_dir()?.join("note.json");
            if old.exists() && ids.is_empty() {
                let id = new_id();
                fs::rename(&old, note_file(&handle, &id)?)?;
                ids.push(id);
            }

            if ids.is_empty() {
                let id = new_id();
                write_note(&handle, &id, &Note::default())?;
                ids.push(id);
            }

            let mut opened = 0usize;
            for id in ids {
                if read_note(&handle, &id).is_none() {
                    if let Ok(corrupt_path) = note_file(&handle, &id) {
                        let backup = corrupt_path.with_extension("json.corrupt");
                        let _ = fs::rename(&corrupt_path, backup);
                    }
                    continue;
                }
                open_note_window(&handle, &id, false)?;
                opened += 1;
            }
            if opened == 0 {
                let id = new_id();
                write_note(&handle, &id, &Note::default())?;
                open_note_window(&handle, &id, false)?;
            }

            let settings = read_settings(&handle);
            let startup_shortcut =
                parse_shortcut(&settings.new_note_shortcut).unwrap_or_else(|_| default_shortcut());
            match app.global_shortcut().register(startup_shortcut) {
                Ok(()) => {
                    if let Ok(mut guard) = app.state::<AppState>().active_shortcut.lock() {
                        *guard = Some(startup_shortcut);
                    }
                }
                Err(e) => eprintln!("could not register {}: {e}", settings.new_note_shortcut),
            }

            tray::setup_tray(app)?;
            single_instance::spawn_activation_listener(instance_guard, handle);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_note,
            commands::save_note,
            commands::new_note,
            commands::reopen_note,
            commands::reveal_note,
            commands::set_rollup_state,
            commands::set_dock_state,
            commands::delete_note,
            commands::get_settings,
            commands::set_settings,
            commands::is_left_mouse_down
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| match event {
            RunEvent::ExitRequested { api, code, .. } => {
                if code.is_none() {
                    api.prevent_exit();
                } else {
                    windows::restore_transient_windows(app);
                }
            }
            RunEvent::Exit => {
                windows::restore_transient_windows(app);
            }
            _ => {}
        });
}

mod commands;
mod shortcut;
mod single_instance;
mod state;
mod storage;
mod tray;
mod update;
mod windows;

use std::{fs, sync::Mutex};
use tauri::{Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_window_state::{Builder as WindowStateBuilder, StateFlags};

use crate::{
    shortcut::{default_shortcut, parse_optional_shortcut, parse_shortcut},
    state::{AppState, Note},
    storage::{list_ids, new_id, note_file, read_note, read_settings, write_note},
    windows::{create_note, open_note_window, toggle_all_notes},
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let Some(instance_guard) = single_instance::acquire_or_activate() else {
        return;
    };

    tauri::Builder::default()
        .manage(AppState::default())
        .manage(update::UpdateState::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            WindowStateBuilder::default()
                .with_state_flags(StateFlags::POSITION | StateFlags::SIZE)
                .with_denylist(&["settings", "tip"])
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let Some(state) = app.try_state::<AppState>() else {
                            return;
                        };
                        let is = |slot: &Mutex<Option<Shortcut>>| {
                            slot.lock().map(|g| *g == Some(*shortcut)).unwrap_or(false)
                        };
                        let app = app.clone();
                        if is(&state.active_shortcut) {
                            tauri::async_runtime::spawn(async move {
                                let _ = create_note(&app);
                            });
                        } else if is(&state.toggle_shortcut) {
                            tauri::async_runtime::spawn(async move {
                                toggle_all_notes(&app);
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
            if let Ok(Some(toggle)) = parse_optional_shortcut(&settings.toggle_notes_shortcut) {
                match app.global_shortcut().register(toggle) {
                    Ok(()) => {
                        if let Ok(mut guard) = app.state::<AppState>().toggle_shortcut.lock() {
                            *guard = Some(toggle);
                        }
                    }
                    Err(e) => {
                        eprintln!("could not register {}: {e}", settings.toggle_notes_shortcut)
                    }
                }
            }

            tray::setup_tray(app)?;
            update::setup(&handle)?;
            single_instance::spawn_activation_listener(instance_guard, handle.clone());
            windows::start_display_watcher(handle);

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
            commands::claim_tab_slot,
            commands::note_flushed,
            commands::show_tab_tip,
            commands::hide_tab_tip,
            commands::current_tab_tip,
            commands::tab_tip_faded,
            commands::delete_note,
            commands::list_trash,
            commands::restore_trash_note,
            commands::purge_trash_note,
            commands::empty_trash,
            commands::get_settings,
            commands::set_settings,
            commands::is_left_mouse_down,
            commands::drag_note,
            commands::prepare_resize,
            commands::open_pro_page,
            update::update_status,
            update::check_for_update,
            update::install_update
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

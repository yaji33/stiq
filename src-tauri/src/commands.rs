use std::{fs, sync::Mutex};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::{
    shortcut::{parse_optional_shortcut, parse_shortcut},
    state::{free_slot, AppState, Note, Settings, TabSlot, TabTip, TrashItem},
    storage::{
        clear_trash, list_trash as list_trash_items, move_note_to_trash, note_file,
        purge_trashed_note, read_settings, restore_trashed_note, valid_id, write_note,
        write_settings,
    },
    windows::{
        attach_note_focus_listener, create_note, open_note_window, MIN_NOTE_HEIGHT, MIN_NOTE_WIDTH,
    },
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
                if let Ok(mut slots) = app.state::<AppState>().tab_slots.lock() {
                    slots.remove(&label);
                }
            }
        }
    }
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.set_skip_taskbar(bounds.is_some());
    }
    Ok(())
}

/// Reserves room on a screen edge for a note's sticker so stickers never cover each other. Returns
/// the y position to use.
#[tauri::command]
pub fn claim_tab_slot(
    app: AppHandle,
    id: String,
    edge: i32,
    y: i32,
    height: i32,
    gap: i32,
    top: i32,
    bottom: i32,
) -> Result<i32, String> {
    if !valid_id(&id) {
        return Err("invalid note id".into());
    }
    let label = format!("note-{id}");
    let state = app.state::<AppState>();
    let mut slots = state.tab_slots.lock().map_err(|e| e.to_string())?;
    let taken: Vec<TabSlot> = slots
        .iter()
        .filter(|(other, slot)| **other != label && slot.edge == edge)
        .map(|(_, slot)| *slot)
        .collect();
    let y = free_slot(y, height, gap, top, bottom, &taken);
    slots.insert(label, TabSlot { edge, y, height });
    Ok(y)
}

/// A note reports that its latest text is on disk.
#[tauri::command]
pub fn note_flushed(app: AppHandle, window: tauri::WebviewWindow) {
    if let Ok(mut pending) = app.state::<AppState>().pending_flush.lock() {
        pending.remove(window.label());
    }
}

#[tauri::command]
pub fn delete_note(app: AppHandle, id: String) -> Result<(), String> {
    move_note_to_trash(&app, &id)?;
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
    if let Ok(mut map) = state.tab_slots.lock() {
        map.remove(&label);
    }
    let _ = app.emit("trash-changed", ());
    Ok(())
}

#[tauri::command]
pub fn list_trash(app: AppHandle) -> Result<Vec<TrashItem>, String> {
    list_trash_items(&app)
}

#[tauri::command]
pub async fn restore_trash_note(app: AppHandle, id: String) -> Result<(), String> {
    restore_trashed_note(&app, &id)?;
    open_note_window(&app, &id, true).map_err(|e| e.to_string())?;
    let _ = app.emit("trash-changed", ());
    Ok(())
}

#[tauri::command]
pub fn purge_trash_note(app: AppHandle, id: String) -> Result<(), String> {
    purge_trashed_note(&app, &id)?;
    let _ = app.emit("trash-changed", ());
    Ok(())
}

#[tauri::command]
pub fn empty_trash(app: AppHandle) -> Result<(), String> {
    clear_trash(&app)?;
    let _ = app.emit("trash-changed", ());
    Ok(())
}

#[tauri::command]
pub async fn show_tab_tip(
    app: AppHandle,
    window: tauri::WebviewWindow,
    side: String,
    text: String,
    width: f64,
) -> Result<(), String> {
    let tip = TabTip {
        owner: window.label().to_string(),
        side,
        text,
    };
    if let Ok(mut guard) = app.state::<AppState>().tab_tip.lock() {
        *guard = Some(tip.clone());
    }
    crate::windows::show_tip_window(&app, &window, &tip.side, width.clamp(24.0, 480.0))
        .map_err(|e| e.to_string())?;
    let _ = app.emit_to("tip", "tab-tip", Some(tip));
    Ok(())
}

/// Only the sticker that owns the label may hide it, so a late leave from one sticker can't close
/// the label of the next.
#[tauri::command]
pub async fn hide_tab_tip(app: AppHandle, window: tauri::WebviewWindow) {
    if let Ok(mut guard) = app.state::<AppState>().tab_tip.lock() {
        if guard.as_ref().map(|t| t.owner.as_str()) != Some(window.label()) {
            return;
        }
        *guard = None;
    }
    let _ = app.emit_to("tip", "tab-tip", None::<TabTip>);
}

/// Called by the label itself after it has faded out. `expired` is set when it timed out on its own.
#[tauri::command]
pub fn tab_tip_faded(app: AppHandle, expired: bool) -> Result<(), String> {
    if expired {
        if let Ok(mut guard) = app.state::<AppState>().tab_tip.lock() {
            *guard = None;
        }
    }
    crate::windows::hide_tip_window(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn current_tab_tip(app: AppHandle) -> Option<TabTip> {
    app.state::<AppState>().tab_tip.lock().ok().and_then(|g| g.clone())
}

/// Starts moving a note with the mouse.
#[tauri::command]
pub fn drag_note(window: tauri::WebviewWindow) -> Result<(), String> {
    clear_stuck_drag(&window);
    window.start_dragging().map_err(|e| e.to_string())
}

/// Call before resizing a note with the mouse.
#[tauri::command]
pub fn prepare_resize(window: tauri::WebviewWindow) {
    clear_stuck_drag(&window);
}

/// The window library ignores every drag while it thinks one is running, and only forgets a drag when
/// Windows says it ended. A quick click is over before Windows starts moving the window, so that word
/// never comes and the note stays stuck. Saying it ourselves frees the note.
#[cfg(windows)]
fn clear_stuck_drag(window: &tauri::WebviewWindow) {
    use std::ffi::c_void;

    #[repr(C)]
    struct GuiThreadInfo {
        size: u32,
        flags: u32,
        windows: [*mut c_void; 6],
        caret: [i32; 4],
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn GetGUIThreadInfo(thread: u32, info: *mut GuiThreadInfo) -> i32;
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    }
    const GUI_INMOVESIZE: u32 = 0x2;
    const WM_EXITSIZEMOVE: u32 = 0x0232;

    let Ok(hwnd) = window.hwnd() else { return };
    let hwnd = hwnd.0 as *mut c_void;
    let mut info = GuiThreadInfo {
        size: std::mem::size_of::<GuiThreadInfo>() as u32,
        flags: 0,
        windows: [std::ptr::null_mut(); 6],
        caret: [0; 4],
    };
    unsafe {
        let thread = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
        // Leave a drag that really is running alone.
        if GetGUIThreadInfo(thread, &mut info) != 0 && info.flags & GUI_INMOVESIZE == 0 {
            SendMessageW(hwnd, WM_EXITSIZEMOVE, 0, 0);
        }
    }
}

#[cfg(not(windows))]
fn clear_stuck_drag(_window: &tauri::WebviewWindow) {}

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
    s.launch_at_login = app.autolaunch().is_enabled().unwrap_or(s.launch_at_login);
    s
}

/// A shortcut, where the running app keeps it, and how the user wrote it.
type ShortcutChange<'a> = (&'a Mutex<Option<Shortcut>>, Option<Shortcut>, &'a str);

/// Switches every changed shortcut at once, or puts the old ones back if one is taken.
fn apply_shortcuts(app: &AppHandle, changes: &[ShortcutChange]) -> Result<(), String> {
    let keys = app.global_shortcut();
    let mut changed = Vec::new();
    for (slot, next, raw) in changes {
        let before = *slot.lock().map_err(|e| e.to_string())?;
        if before != *next {
            changed.push((slot, before, *next, raw));
        }
    }
    for (_, before, _, _) in &changed {
        if let Some(old) = before {
            let _ = keys.unregister(*old);
        }
    }
    for (i, (_, _, next, raw)) in changed.iter().enumerate() {
        let Some(next) = next else { continue };
        if keys.register(*next).is_err() {
            for (_, _, done, _) in &changed[..i] {
                if let Some(done) = done {
                    let _ = keys.unregister(*done);
                }
            }
            for (_, before, _, _) in &changed {
                if let Some(old) = before {
                    let _ = keys.register(*old);
                }
            }
            return Err(format!("{raw} is already used by another app."));
        }
    }
    for (slot, _, next, _) in &changed {
        if let Ok(mut guard) = slot.lock() {
            *guard = *next;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_settings(app: AppHandle, mut settings: Settings) -> Result<(), String> {
    settings.font_size = settings.font_size.clamp(10, 32);
    settings.toggle_notes_shortcut = settings.toggle_notes_shortcut.trim().to_string();
    let next_new = parse_shortcut(&settings.new_note_shortcut)?;
    let next_toggle = parse_optional_shortcut(&settings.toggle_notes_shortcut)?;
    if next_toggle == Some(next_new) {
        return Err("Already used by your other shortcut.".into());
    }
    let state = app.state::<AppState>();
    let saved = read_settings(&app);
    let is_set = |slot: &Mutex<Option<Shortcut>>| slot.lock().map(|g| g.is_some()).unwrap_or(false);

    // One that another app already held at startup is left alone until the user changes it.
    let mut changes: Vec<ShortcutChange> = Vec::new();
    if is_set(&state.active_shortcut) || settings.new_note_shortcut != saved.new_note_shortcut {
        changes.push((&state.active_shortcut, Some(next_new), &settings.new_note_shortcut));
    }
    if is_set(&state.toggle_shortcut)
        || settings.toggle_notes_shortcut != saved.toggle_notes_shortcut
    {
        changes.push((&state.toggle_shortcut, next_toggle, &settings.toggle_notes_shortcut));
    }
    apply_shortcuts(&app, &changes)?;

    let auto = app.autolaunch();
    let current_auto = auto.is_enabled().unwrap_or(false);
    if settings.launch_at_login != current_auto {
        if settings.launch_at_login {
            auto.enable().map_err(|_| "Couldn't change that. Try again.")?;
        } else {
            auto.disable().map_err(|_| "Couldn't change that. Try again.")?;
        }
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

#[tauri::command]
pub async fn open_pro_page(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url("https://stiqnotes.com/pro", None::<&str>)
        .map_err(|e| e.to_string())
}

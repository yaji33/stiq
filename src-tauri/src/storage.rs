use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::state::{Note, Settings, TrashItem};

static SEQ: AtomicU64 = AtomicU64::new(0);
const MAX_TRASH_ITEMS: usize = 50;

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{seq}.tmp"));
    if let Err(e) = fs::write(&tmp, content) {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}

fn settings_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("settings.json"))
}

pub fn read_settings(app: &AppHandle) -> Settings {
    settings_file(app)
        .ok()
        .filter(|p| p.exists())
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn write_settings(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = settings_file(app)?;
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    write_atomic(&path, &json)
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric())
}

pub fn new_id() -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed) & 0xfff;
    format!("{ms:x}{seq:03x}")
}

fn notes_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("notes");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

pub fn note_file(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("invalid note id".into());
    }
    Ok(notes_dir(app)?.join(format!("{id}.json")))
}

pub fn list_ids(app: &AppHandle) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    for entry in fs::read_dir(notes_dir(app)?).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                if valid_id(stem) {
                    ids.push(stem.to_string());
                }
            }
        }
    }
    Ok(ids)
}

pub fn read_note(app: &AppHandle, id: &str) -> Option<Note> {
    let path = note_file(app, id).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Note>(&raw).ok()
}

pub fn write_note(app: &AppHandle, id: &str, note: &Note) -> Result<(), String> {
    let path = note_file(app, id)?;
    let json = serde_json::to_string(note).map_err(|e| e.to_string())?;
    write_atomic(&path, &json)
}

/// A deleted note on disk. The note is kept exactly as it was saved.
#[derive(Serialize, Deserialize)]
struct TrashedNote {
    id: String,
    deleted_at_ms: u64,
    note: Value,
}

fn trash_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("trash");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn trash_file(dir: &Path, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("invalid note id".into());
    }
    Ok(dir.join(format!("{id}.json")))
}

/// Newest first. Files that can't be read are skipped, never deleted.
fn read_trash(dir: &Path) -> Result<Vec<TrashedNote>, String> {
    let mut items = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Some(item) = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<TrashedNote>(&raw).ok())
        else {
            continue;
        };
        if path.file_stem().and_then(|s| s.to_str()) == Some(item.id.as_str()) && valid_id(&item.id)
        {
            items.push(item);
        }
    }
    items.sort_by_key(|item| std::cmp::Reverse(item.deleted_at_ms));
    Ok(items)
}

fn is_blank(note: &Value) -> bool {
    let has_text = note["text"].as_str().is_some_and(|t| !t.trim().is_empty());
    let has_images = note["media_ids"].as_array().is_some_and(|m| !m.is_empty());
    !has_text && !has_images
}

fn trash_note(note_path: &Path, dir: &Path, id: &str, now_ms: u64) -> Result<(), String> {
    let target = trash_file(dir, id)?;
    if !note_path.exists() {
        return Ok(());
    }
    let raw = fs::read_to_string(note_path).map_err(|e| e.to_string())?;
    let Ok(note) = serde_json::from_str::<Value>(&raw) else {
        // Damaged files are set aside, the same way they are at startup.
        return fs::rename(note_path, note_path.with_extension("json.corrupt"))
            .map_err(|e| e.to_string());
    };
    if !is_blank(&note) {
        let item = TrashedNote {
            id: id.to_string(),
            deleted_at_ms: now_ms,
            note,
        };
        let json = serde_json::to_string(&item).map_err(|e| e.to_string())?;
        write_atomic(&target, &json)?;
    }
    fs::remove_file(note_path).map_err(|e| e.to_string())?;
    for old in read_trash(dir)?.iter().skip(MAX_TRASH_ITEMS) {
        let _ = fs::remove_file(trash_file(dir, &old.id)?);
    }
    Ok(())
}

fn untrash_note(note_path: &Path, dir: &Path, id: &str) -> Result<(), String> {
    let source = trash_file(dir, id)?;
    let raw = fs::read_to_string(&source).map_err(|e| e.to_string())?;
    let mut item: TrashedNote = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    // It comes back as an open note, not tucked into the edge.
    if let Some(note) = item.note.as_object_mut() {
        note.remove("dock_side");
        note.remove("undocked_bounds");
    }
    let json = serde_json::to_string(&item.note).map_err(|e| e.to_string())?;
    write_atomic(note_path, &json)?;
    fs::remove_file(&source).map_err(|e| e.to_string())
}

/// Moves a note to the Trash, which keeps the latest 50. Blank notes are simply removed.
pub fn move_note_to_trash(app: &AppHandle, id: &str) -> Result<(), String> {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    trash_note(&note_file(app, id)?, &trash_dir(app)?, id, now_ms)
}

pub fn list_trash(app: &AppHandle) -> Result<Vec<TrashItem>, String> {
    let text = |note: &Value, field: &str| note[field].as_str().unwrap_or_default().to_string();
    Ok(read_trash(&trash_dir(app)?)?
        .into_iter()
        .map(|item| TrashItem {
            text: text(&item.note, "text"),
            color: text(&item.note, "color"),
            id: item.id,
            deleted_at_ms: item.deleted_at_ms,
        })
        .collect())
}

pub fn restore_trashed_note(app: &AppHandle, id: &str) -> Result<(), String> {
    untrash_note(&note_file(app, id)?, &trash_dir(app)?, id)
}

pub fn purge_trashed_note(app: &AppHandle, id: &str) -> Result<(), String> {
    let path = trash_file(&trash_dir(app)?, id)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn clear_trash(app: &AppHandle) -> Result<(), String> {
    let dir = trash_dir(app)?;
    for item in read_trash(&dir)? {
        fs::remove_file(trash_file(&dir, &item.id)?).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{new_id, read_trash, trash_note, untrash_note, valid_id, MAX_TRASH_ITEMS};
    use std::{collections::HashSet, fs, path::PathBuf};

    /// A throwaway folder with a place for notes and a place for the Trash.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!("stiq-test-{}", new_id()));
            fs::create_dir_all(dir.join("trash")).expect("test folder");
            Self(dir)
        }
        fn note(&self, id: &str) -> PathBuf {
            self.0.join(format!("{id}.json"))
        }
        fn trash(&self) -> PathBuf {
            self.0.join("trash")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn deleted_note_comes_back_whole() {
        let f = Folder::new();
        let saved = r#"{"text":"milk ☕","color":"mint","theme":"classic","sticker":"frog","dock_side":"left","undocked_bounds":[1,2,3,4],"from_pro":"kept"}"#;
        fs::write(f.note("a1"), saved).unwrap();
        trash_note(&f.note("a1"), &f.trash(), "a1", 10).unwrap();
        assert!(!f.note("a1").exists());
        assert_eq!(read_trash(&f.trash()).unwrap().len(), 1);

        untrash_note(&f.note("a1"), &f.trash(), "a1").unwrap();
        let back: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(f.note("a1")).unwrap()).unwrap();
        assert_eq!(back["text"], "milk ☕");
        assert_eq!(back["sticker"], "frog");
        assert_eq!(back["from_pro"], "kept");
        assert!(back.get("dock_side").is_none());
        assert!(read_trash(&f.trash()).unwrap().is_empty());
    }

    #[test]
    fn blank_notes_skip_the_trash() {
        let f = Folder::new();
        fs::write(f.note("a1"), r#"{"text":"  \n","color":"mint"}"#).unwrap();
        trash_note(&f.note("a1"), &f.trash(), "a1", 10).unwrap();
        assert!(!f.note("a1").exists());
        assert!(read_trash(&f.trash()).unwrap().is_empty());

        fs::write(f.note("a2"), r#"{"text":"","media_ids":["m1"]}"#).unwrap();
        trash_note(&f.note("a2"), &f.trash(), "a2", 11).unwrap();
        assert_eq!(read_trash(&f.trash()).unwrap().len(), 1);
    }

    #[test]
    fn trash_keeps_the_newest() {
        let f = Folder::new();
        for i in 0..(MAX_TRASH_ITEMS + 3) {
            let id = format!("n{i}");
            fs::write(f.note(&id), r#"{"text":"hi"}"#).unwrap();
            trash_note(&f.note(&id), &f.trash(), &id, i as u64).unwrap();
        }
        let items = read_trash(&f.trash()).unwrap();
        assert_eq!(items.len(), MAX_TRASH_ITEMS);
        assert_eq!(items[0].id, format!("n{}", MAX_TRASH_ITEMS + 2));
        assert!(items.iter().all(|item| item.id != "n0"));
    }

    #[test]
    fn unreadable_note_is_not_lost() {
        let f = Folder::new();
        fs::write(f.note("a1"), "not json").unwrap();
        trash_note(&f.note("a1"), &f.trash(), "a1", 10).unwrap();
        assert!(!f.note("a1").exists());
        assert_eq!(fs::read_to_string(f.0.join("a1.json.corrupt")).unwrap(), "not json");
        assert!(trash_note(&f.note("a1"), &f.trash(), "../a1", 10).is_err());
    }

    #[test]
    fn valid_id_rejects_traversal_and_oversized() {
        assert!(valid_id("1950f4a12ab"));
        assert!(!valid_id(""));
        assert!(!valid_id("../secret"));
        assert!(!valid_id("a/b"));
        assert!(!valid_id("a\\b"));
        assert!(!valid_id("note-1"));
        assert!(!valid_id(&"a".repeat(65)));
    }

    #[test]
    fn new_id_is_unique_within_same_millisecond() {
        let ids: HashSet<String> = (0..100).map(|_| new_id()).collect();
        assert_eq!(ids.len(), 100);
        assert!(ids.iter().all(|id| valid_id(id)));
    }
}

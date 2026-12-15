use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};

use crate::state::{Note, Settings};

static SEQ: AtomicU64 = AtomicU64::new(0);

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

/// Fields Core owns. Anything else in the file belongs to another edition.
const NOTE_FIELDS: &[&str] = &[
    "text", "color", "theme", "sticker", "dock_side", "undocked_bounds",
];
const SETTINGS_FIELDS: &[&str] = &[
    "default_color", "default_theme", "font_size", "always_on_top", "animations",
    "launch_at_login", "new_note_shortcut",
];

/// Serializes `value`, carrying over fields in the existing file that this
/// edition does not know. Core and Pro share one data folder, so without this
/// Core would drop Pro's pinned app and screenshots on every save.
fn merge_unknown<T: serde::Serialize>(
    existing: Option<&str>,
    value: &T,
    known: &[&str],
) -> Result<serde_json::Value, String> {
    let mut next = serde_json::to_value(value).map_err(|e| e.to_string())?;
    let previous = existing.and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok());
    if let (Some(serde_json::Value::Object(old)), Some(new)) = (previous, next.as_object_mut()) {
        for (key, val) in old {
            if !known.contains(&key.as_str()) {
                new.entry(key).or_insert(val);
            }
        }
    }
    Ok(next)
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
    let existing = fs::read_to_string(&path).ok();
    let merged = merge_unknown(existing.as_deref(), settings, SETTINGS_FIELDS)?;
    let json = serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?;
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
    let existing = fs::read_to_string(&path).ok();
    let merged = merge_unknown(existing.as_deref(), note, NOTE_FIELDS)?;
    let json = serde_json::to_string(&merged).map_err(|e| e.to_string())?;
    write_atomic(&path, &json)
}

#[cfg(test)]
mod tests {
    use super::{merge_unknown, new_id, valid_id, NOTE_FIELDS, SETTINGS_FIELDS};
    use crate::state::{Note, Settings};
    use std::collections::HashSet;

    #[test]
    fn saving_keeps_pro_fields_but_clears_core_fields() {
        let existing = r#"{"text":"old","color":"butter","theme":"classic","sticker":"stiq",
            "dock_side":"left","undocked_bounds":[1,2,3,4],
            "glue_app":"code","glue_label":"VS Code","media_ids":["a1","b2"]}"#;
        let note = Note { text: "new".into(), ..Note::default() };
        let merged = merge_unknown(Some(existing), &note, NOTE_FIELDS).unwrap();
        assert_eq!(merged["text"], "new");
        assert_eq!(merged["glue_app"], "code");
        assert_eq!(merged["glue_label"], "VS Code");
        assert_eq!(merged["media_ids"], serde_json::json!(["a1", "b2"]));
        assert!(merged.get("dock_side").is_none());
        assert!(merged.get("undocked_bounds").is_none());
    }

    #[test]
    fn merge_survives_missing_or_broken_files() {
        for existing in [None, Some(""), Some("{oops"), Some("[1]")] {
            let merged = merge_unknown(existing, &Note::default(), NOTE_FIELDS).unwrap();
            assert_eq!(merged["theme"], "classic");
        }
    }

    #[test]
    fn known_field_lists_match_the_structs() {
        let note = Note {
            dock_side: Some("left".into()),
            undocked_bounds: Some((1, 2, 3, 4)),
            ..Note::default()
        };
        let check = |value: serde_json::Value, known: &[&str]| {
            let mut keys: Vec<_> = value.as_object().unwrap().keys().cloned().collect();
            let mut known: Vec<_> = known.iter().map(|k| k.to_string()).collect();
            keys.sort();
            known.sort();
            assert_eq!(keys, known);
        };
        check(serde_json::to_value(note).unwrap(), NOTE_FIELDS);
        check(serde_json::to_value(Settings::default()).unwrap(), SETTINGS_FIELDS);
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

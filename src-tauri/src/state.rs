use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::Mutex,
};
use tauri::menu::CheckMenuItem;
use tauri_plugin_global_shortcut::Shortcut;

use crate::shortcut::DEFAULT_SHORTCUT;

#[derive(Default)]
pub struct AppState {
    pub active_shortcut: Mutex<Option<Shortcut>>,
    pub toggle_shortcut: Mutex<Option<Shortcut>>,
    pub autostart_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    pub focus_on_reveal: Mutex<HashSet<String>>,
    pub rolled_up: Mutex<HashMap<String, (f64, f64)>>,
    pub docked_bounds: Mutex<HashMap<String, (i32, i32, u32, u32)>>,
    pub tab_tip: Mutex<Option<TabTip>>,
    pub tab_slots: Mutex<HashMap<String, TabSlot>>,
    pub pending_flush: Mutex<HashSet<String>>,
}

/// The stretch of a screen edge an edge sticker sits on, in physical pixels.
#[derive(Clone, Copy)]
pub struct TabSlot {
    pub edge: i32,
    pub y: i32,
    pub height: i32,
}

/// The free spot closest to `want` that overlaps none of `taken`, or `want` when the edge is full.
pub fn free_slot(want: i32, height: i32, gap: i32, top: i32, bottom: i32, taken: &[TabSlot]) -> i32 {
    let last = (bottom - height).max(top);
    let want = want.clamp(top, last);
    let fits = |y: i32| {
        y >= top
            && y <= last
            && taken
                .iter()
                .all(|t| y + height + gap <= t.y || t.y + t.height + gap <= y)
    };
    taken
        .iter()
        .flat_map(|t| [t.y - height - gap, t.y + t.height + gap])
        .chain([want])
        .filter(|y| fits(*y))
        .min_by_key(|y| ((y - want).abs(), *y < want))
        .unwrap_or(want)
}

/// The label shown beside a hovered edge sticker.
#[derive(Serialize, Clone)]
pub struct TabTip {
    pub owner: String,
    pub side: String,
    pub text: String,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub text: String,
    pub color: String,
    pub theme: String,
    pub sticker: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dock_side: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undocked_bounds: Option<(i32, i32, u32, u32)>,
}

impl Default for Note {
    fn default() -> Self {
        Self {
            text: String::new(),
            color: "yellow".into(),
            theme: "classic".into(),
            sticker: "stiq".into(),
            dock_side: None,
            undocked_bounds: None,
        }
    }
}

/// A deleted note as the Trash list shows it.
#[derive(Serialize, Clone)]
pub struct TrashItem {
    pub id: String,
    pub deleted_at_ms: u64,
    pub text: String,
    pub color: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub default_color: String,
    pub default_theme: String,
    pub font_size: u16,
    pub always_on_top: bool,
    pub animations: bool,
    pub launch_at_login: bool,
    pub new_note_shortcut: String,
    /// Shows or hides all notes. Empty until the user picks one.
    pub toggle_notes_shortcut: String,
    pub check_updates: bool,
    pub sounds: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_color: "butter".into(),
            default_theme: "classic".into(),
            font_size: 15,
            always_on_top: false,
            animations: true,
            launch_at_login: false,
            new_note_shortcut: DEFAULT_SHORTCUT.into(),
            toggle_notes_shortcut: String::new(),
            check_updates: true,
            sounds: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{free_slot, Note, TabSlot};

    fn slot(y: i32) -> TabSlot {
        TabSlot { edge: 0, y, height: 60 }
    }

    #[test]
    fn sticker_keeps_its_spot_when_free() {
        assert_eq!(free_slot(300, 60, 6, 8, 800, &[]), 300);
        assert_eq!(free_slot(300, 60, 6, 8, 800, &[slot(100)]), 300);
    }

    #[test]
    fn stickers_never_overlap() {
        let mut taken = vec![];
        for _ in 0..8 {
            let y = free_slot(300, 60, 6, 8, 800, &taken);
            assert!(taken.iter().all(|t: &TabSlot| (t.y - y).abs() >= 66), "{y}");
            assert!((8..=740).contains(&y));
            taken.push(slot(y));
        }
    }

    #[test]
    fn full_edge_falls_back_to_the_wanted_spot() {
        assert_eq!(free_slot(10, 60, 6, 8, 80, &[slot(8)]), 10);
    }

    #[test]
    fn note_emoji_utf8_round_trip() {
        let original = Note {
            text: "✅ Buy ☕ & 🌿 — ✨🚀👩‍💻❤️".into(),
            color: "butter".into(),
            theme: "classic".into(),
            sticker: "cat".into(),
            dock_side: None,
            undocked_bounds: None,
        };
        let json = serde_json::to_string(&original).expect("serialize note with emojis");
        let restored: Note = serde_json::from_str(&json).expect("deserialize note with emojis");
        assert_eq!(restored.text, original.text);
        assert_eq!(restored.color, original.color);
        assert_eq!(restored.theme, original.theme);
        assert_eq!(restored.sticker, original.sticker);
    }

    #[test]
    fn note_dock_state_round_trip() {
        let legacy: Note = serde_json::from_str(r#"{"text":"hi","color":"butter","theme":"classic"}"#)
            .expect("legacy json deserializes");
        assert_eq!(legacy.sticker, "stiq");
        assert_eq!(legacy.dock_side, None);
        assert_eq!(legacy.undocked_bounds, None);

        let docked = Note {
            text: "docked".into(),
            color: "butter".into(),
            theme: "stickers".into(),
            sticker: "stiq".into(),
            dock_side: Some("left".into()),
            undocked_bounds: Some((100, 140, 300, 300)),
        };
        let json = serde_json::to_string(&docked).expect("serialize docked note");
        let restored: Note = serde_json::from_str(&json).expect("deserialize docked note");
        assert_eq!(restored.dock_side.as_deref(), Some("left"));
        assert_eq!(restored.undocked_bounds, Some((100, 140, 300, 300)));
    }
}

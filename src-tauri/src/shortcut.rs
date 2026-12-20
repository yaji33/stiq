use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

pub const DEFAULT_SHORTCUT: &str = "Ctrl+Alt+N";

pub fn default_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyN)
}

fn has_primary_modifier(mods: Modifiers) -> bool {
    mods.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER)
}

fn is_reserved_ctrl_combo(parsed: &Shortcut) -> bool {
    parsed.mods == Modifiers::CONTROL
        && matches!(
            parsed.key,
            Code::KeyC | Code::KeyV | Code::KeyX | Code::KeyZ | Code::KeyA | Code::KeyS
        )
}

pub fn parse_shortcut(raw: &str) -> Result<Shortcut, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Pick a shortcut.".into());
    }
    let parsed = trimmed
        .parse::<Shortcut>()
        .map_err(|_| "That shortcut can't be used.".to_string())?;
    if !has_primary_modifier(parsed.mods) {
        return Err("Add Ctrl, Alt or Win.".into());
    }
    if is_reserved_ctrl_combo(&parsed) {
        return Err("That one is already used for editing.".into());
    }
    Ok(parsed)
}

/// For shortcuts that are off until the user picks one.
pub fn parse_optional_shortcut(raw: &str) -> Result<Option<Shortcut>, String> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    parse_shortcut(raw).map(Some)
}

#[cfg(test)]
mod tests {
    use super::{parse_optional_shortcut, parse_shortcut};

    #[test]
    fn optional_shortcut_can_be_off_but_not_wrong() {
        assert!(parse_optional_shortcut("  ").is_ok_and(|s| s.is_none()));
        assert!(parse_optional_shortcut("Ctrl+Alt+H").is_ok_and(|s| s.is_some()));
        assert!(parse_optional_shortcut("H").is_err());
    }

    #[test]
    fn parse_shortcut_validates_empty_and_modifiers() {
        assert!(parse_shortcut("").is_err());
        assert!(parse_shortcut("   ").is_err());
        assert!(parse_shortcut("N").is_err());
        assert!(parse_shortcut("Shift+A").is_err());
        assert!(parse_shortcut("Ctrl+V").is_err());
        assert!(parse_shortcut("Ctrl+C").is_err());
        assert!(parse_shortcut("Ctrl+Alt+N").is_ok());
        assert!(parse_shortcut("Ctrl+Shift+K").is_ok());
    }
}

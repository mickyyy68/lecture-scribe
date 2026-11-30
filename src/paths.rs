//! Where the app keeps its files.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const APP_NAME: &str = "Transcribe Lecture";
/// The app's name before it was open-sourced. Its data folder is used when it exists and the new
/// one doesn't, so glossaries, course PDFs and settings carry over.
const LEGACY_NAME: &str = "Lecture Scribe";

/// `~/Library/Application Support/Transcribe Lecture`: settings, themes, glossaries, course PDFs.
pub fn data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(std::env::temp_dir);
    let (new, old) = (base.join(APP_NAME), base.join(LEGACY_NAME));
    if !new.exists() && old.is_dir() { old } else { new }
}

/// `~/Documents/Lecture Transcripts`: transcripts, audio and decks.
pub fn out_dir() -> PathBuf {
    dirs::document_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_else(std::env::temp_dir)).join("Lecture Transcripts")
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn load_settings() -> Value {
    std::fs::read_to_string(settings_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({}))
}

pub fn save_settings(settings: &Value) -> std::io::Result<()> {
    let path = settings_path();
    std::fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension("tmp");
    std::fs::write(&temp, settings.to_string())?;
    std::fs::rename(temp, path)
}

/// Read once per Claude operation, including operations with parallel calls or retries.
pub(crate) fn claude_config_dir() -> Result<Option<PathBuf>, String> {
    let settings = load_settings();
    selected_claude_folder(&settings)
        .map(|folder| resolve_claude_folder(folder, dirs::home_dir().as_deref()))
        .transpose()
}

fn selected_claude_folder(settings: &Value) -> Option<&str> {
    let folder = settings["claudeConfigDir"].as_str().filter(|p| !p.is_empty())?;
    settings["claudeProfiles"].as_array()?.iter()
        .any(|profile| profile["name"].is_string() && profile["folder"].as_str() == Some(folder))
        .then_some(folder)
}

fn resolve_claude_folder(folder: &str, home: Option<&Path>) -> Result<PathBuf, String> {
    let path = Path::new(folder);
    let resolved = if path.is_absolute() {
        path.to_path_buf()
    } else if let Some(relative) = path.strip_prefix("~").ok().filter(|p| !p.as_os_str().is_empty()) {
        home.ok_or("Couldn't find your home folder for the Claude profile.")?.join(relative)
    } else {
        return Err("Use an absolute Claude config folder path, or a path starting with ~/.".into());
    };
    if !resolved.is_dir() {
        return Err(format!("Claude config folder {folder} was not found. Update it in Settings → Claude."));
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_home_relative_profile_and_refuses_missing_or_relative_folders() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(resolve_claude_folder(home.to_str().unwrap(), None).unwrap(), home);
        assert_eq!(resolve_claude_folder("~/src", Some(home)).unwrap(), home.join("src"));
        assert!(resolve_claude_folder(".", Some(home)).is_err());
        assert!(resolve_claude_folder("~/transcribe-lecture-nonexistent-profile", Some(home)).is_err());
    }
}

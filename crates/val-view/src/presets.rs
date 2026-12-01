//! Named configuration presets ("macros"): one TOML file per test setup in `configs/`.
//! Switching a preset replaces the editable draft; Apply & rebuild runs the transport solve.

use std::{fs, path::{Path, PathBuf}};
use val_core::config::AppConfig;

pub const PRESET_DIR: &str = "configs";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresetRequest {
    Refresh,
    Load(String),
    /// Move to the previous (-1) or next (+1) preset in alphabetical order.
    Step(i32),
    Save(String),
}

/// Sorted preset names (file stems of `*.toml`) found in `dir`.
pub fn list(dir: impl AsRef<Path>) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("toml") { return None; }
            path.file_stem().and_then(|s| s.to_str()).map(str::to_owned)
        })
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names
}

/// Keep file names portable: letters, digits, '-' and '_'; whitespace becomes '-'.
pub fn sanitize(name: &str) -> String {
    name.trim()
        .chars()
        .map(|c| if c.is_whitespace() { '-' } else { c })
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

pub fn path_for(dir: impl AsRef<Path>, name: &str) -> PathBuf {
    dir.as_ref().join(format!("{}.toml", sanitize(name)))
}

pub fn load(dir: impl AsRef<Path>, name: &str) -> Result<AppConfig, String> {
    let config = AppConfig::load(path_for(dir, name))?;
    config.validate().map_err(|error| format!("preset '{name}' is invalid: {error}"))?;
    Ok(config)
}

/// Validate and write `config`; returns the sanitized preset name actually used.
pub fn save(dir: impl AsRef<Path>, name: &str, config: &AppConfig) -> Result<String, String> {
    let clean = sanitize(name);
    if clean.is_empty() {
        return Err("preset name is empty".into());
    }
    config.validate().map_err(|error| format!("cannot save invalid configuration: {error}"))?;
    fs::create_dir_all(dir.as_ref())
        .map_err(|error| format!("cannot create {}: {error}", dir.as_ref().display()))?;
    config.save_to(path_for(dir, &clean))?;
    Ok(clean)
}

/// Wrapping neighbour of `current` in `names`; with no current selection +1 gives the first, -1 the last.
pub fn neighbor(names: &[String], current: Option<&str>, delta: i32) -> Option<String> {
    if names.is_empty() { return None; }
    let len = names.len() as i32;
    let index = match current.and_then(|c| names.iter().position(|n| n == c)) {
        Some(i) => (i as i32 + delta).rem_euclid(len),
        None => if delta >= 0 { 0 } else { len - 1 },
    };
    Some(names[index as usize].clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("val-presets-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn save_list_load_round_trip() {
        let dir = temp_dir("rt");
        let config = AppConfig::default();
        let name = save(&dir, "My Test 1", &config).unwrap();
        assert_eq!(name, "My-Test-1");
        assert_eq!(list(&dir), vec!["My-Test-1".to_string()]);
        assert_eq!(load(&dir, &name).unwrap().emitters.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_config_is_not_saved() {
        let dir = temp_dir("bad");
        let mut config = AppConfig::default();
        config.emitters.clear();
        assert!(save(&dir, "bad", &config).is_err());
        assert!(list(&dir).is_empty());
    }

    #[test]
    fn neighbor_wraps_around() {
        let names: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(neighbor(&names, Some("c"), 1).as_deref(), Some("a"));
        assert_eq!(neighbor(&names, Some("a"), -1).as_deref(), Some("c"));
        assert_eq!(neighbor(&names, None, 1).as_deref(), Some("a"));
        assert_eq!(neighbor(&names, None, -1).as_deref(), Some("c"));
        assert_eq!(neighbor(&[], None, 1), None);
    }

    #[test]
    fn sanitize_strips_path_separators() {
        assert_eq!(sanitize("../evil name"), "evil-name");
    }
}

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

#[derive(Serialize, Deserialize, Default)]
pub struct Store {
    // BTreeMap keeps aliases sorted by name automatically
    #[serde(default)]
    pub aliases: BTreeMap<String, String>,
}

impl Store {
    fn path() -> Result<PathBuf> {
        let dir = dirs::config_dir().context("could not find your config directory")?;
        Ok(dir.join("alfred-alias").join("aliases.json"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(&path)
            .with_context(|| format!("could not read {}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", path.display()))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

/// Alias names end up inside shell code, so keep them strict and safe.
pub fn validate_name(name: &str) -> Result<()> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.');
    ensure!(
        ok,
        "invalid alias name `{name}`: use letters, numbers, `_`, `-` or `.`"
    );
    Ok(())
}

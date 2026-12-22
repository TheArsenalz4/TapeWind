use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::{fs, io};

/// The colors of the app.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    /// The one of the system, also when it changes
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    Es,
    En,
}

/// What the app remembers between runs.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Where to save. `None` is the Downloads folder of the system
    pub folder: Option<PathBuf>,
    pub theme: Theme,
    /// `None` until the user chooses one. The interface then follows the system
    pub language: Option<Language>,
    /// Temp folder of the download in progress. If it is here at startup, the app did
    /// not get to delete it
    pub temp_folder: Option<PathBuf>,
}

impl Settings {
    /// A missing or damaged file means starting with the defaults.
    pub fn load(file: &Path) -> Self {
        fs::read(file)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let partial = file.with_extension("new");
        fs::write(&partial, serde_json::to_vec_pretty(self)?)?;
        fs::rename(partial, file)
    }
}

//! yt-dlp changes often to keep up with YouTube, so it lives in the data folder of the
//! user, where it can update itself. Changing it inside the app would break its signature.

use crate::process::{Line, Outcome, run};
use crate::{CancelToken, Error, Tools};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::{fs, io};

const VERSION_FILE: &str = "yt-dlp.version";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Update {
    pub version: String,
    /// False if it already was the latest version
    pub updated: bool,
}

/// Copies the yt-dlp that comes with the app to `dir`, unless there is already one that is
/// as new. Returns the path of the copy.
pub fn install_yt_dlp(bundled: &Tools, dir: &Path) -> io::Result<PathBuf> {
    let name = bundled.yt_dlp.file_name().unwrap_or_default();
    let target = dir.join(name);
    let bundled_version = bundled_version(&bundled.yt_dlp).unwrap_or_default();
    let current = fs::read_to_string(dir.join(VERSION_FILE)).unwrap_or_default();
    // Versions are dates like 2026.12.12, so they can be compared as text
    if target.is_file() && !current.is_empty() && current >= bundled_version {
        return Ok(target);
    }

    fs::create_dir_all(dir)?;
    // Copy first and rename later, so an interruption never leaves half a program
    let partial = dir.join("yt-dlp.new");
    fs::copy(&bundled.yt_dlp, &partial)?;
    fs::rename(&partial, &target)?;
    fs::write(dir.join(VERSION_FILE), bundled_version)?;
    Ok(target)
}

/// Reads the record that `npm run binaries` leaves next to the programs.
fn bundled_version(yt_dlp: &Path) -> Option<String> {
    let record = fs::read(yt_dlp.with_file_name("installed.json")).ok()?;
    let record: Value = serde_json::from_slice(&record).ok()?;
    Some(record["yt-dlp"]["version"].as_str()?.to_owned())
}

/// Updates yt-dlp to the latest version. It checks the download by itself.
pub fn update(tools: &Tools) -> Result<Update, Error> {
    let output = yt_dlp(tools, "-U")?;
    let version = yt_dlp(tools, "--version")?.trim().to_owned();
    // Only a record to compare later. If it fails, the worst case is one extra copy
    let _ = fs::write(tools.yt_dlp.with_file_name(VERSION_FILE), &version);
    Ok(Update {
        version,
        updated: !output.contains("is up to date"),
    })
}

fn yt_dlp(tools: &Tools, option: &str) -> Result<String, Error> {
    let mut command = tools.bare_command();
    command.arg(option);
    let (mut out, mut errors) = (String::new(), String::new());
    let outcome = run(command, &CancelToken::default(), |line| {
        let (text, buffer) = match line {
            Line::Out(text) => (text, &mut out),
            Line::Err(text) => (text, &mut errors),
        };
        buffer.push_str(&text);
        buffer.push('\n');
    })
    .map_err(|error| Error::unexpected(format!("{}: {error}", tools.yt_dlp.display())))?;
    match outcome {
        Outcome::Success => Ok(out),
        _ => Err(Error::from_stderr(&errors)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TempDir;

    #[test]
    fn keeps_the_newest_yt_dlp() {
        let root = TempDir::new_in(&std::env::temp_dir()).unwrap();
        let (app, data) = (root.path().join("app"), root.path().join("data"));
        fs::create_dir(&app).unwrap();
        let bundled = Tools::in_dir(&app);
        let bundle = |version: &str| {
            fs::write(&bundled.yt_dlp, version).unwrap();
            let record = format!(r#"{{"yt-dlp":{{"version":"{version}"}}}}"#);
            fs::write(app.join("installed.json"), record).unwrap();
        };
        let installed = || fs::read_to_string(install_yt_dlp(&bundled, &data).unwrap()).unwrap();

        bundle("2026.10.01");
        assert_eq!(installed(), "2026.10.01", "first start");

        // The user updated it, and the app still has the old one
        fs::write(data.join(bundled.yt_dlp.file_name().unwrap()), "2026.11.05").unwrap();
        fs::write(data.join(VERSION_FILE), "2026.11.05").unwrap();
        assert_eq!(installed(), "2026.11.05", "keeps the update");

        bundle("2026.12.12");
        assert_eq!(installed(), "2026.12.12", "a newer app replaces it");

        fs::remove_file(data.join(bundled.yt_dlp.file_name().unwrap())).unwrap();
        assert_eq!(installed(), "2026.12.12", "restores a deleted program");
    }
}

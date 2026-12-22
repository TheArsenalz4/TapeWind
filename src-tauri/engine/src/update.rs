//! yt-dlp changes often to keep up with YouTube, so it lives in the data folder of the
//! user, where it can update itself. Changing it inside the app would break its signature.

#[cfg(target_os = "macos")]
use crate::TempDir;
use crate::process::{Line, Outcome, run};
use crate::{CancelToken, Error, Tools};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

const VERSION_FILE: &str = "yt-dlp.version";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Update {
    pub version: String,
    /// False if it already was the latest version
    pub updated: bool,
}

/// What has to be copied or replaced: the whole folder on Mac, and only the file elsewhere.
fn unit(yt_dlp: &Path) -> &Path {
    if cfg!(target_os = "macos") {
        yt_dlp.parent().unwrap_or(yt_dlp)
    } else {
        yt_dlp
    }
}

/// Copies the yt-dlp that comes with the app to `dir`, unless there is already one that is
/// as new. Returns the path of the copy.
pub fn install_yt_dlp(bundled: &Tools, dir: &Path) -> io::Result<PathBuf> {
    let program = Tools::in_dir(dir).yt_dlp;
    let bundled_version = bundled_version(&bundled.yt_dlp).unwrap_or_default();
    let current = fs::read_to_string(dir.join(VERSION_FILE)).unwrap_or_default();
    // Versions are dates like 2026.12.12, so they can be compared as text
    if program.is_file() && !current.is_empty() && current >= bundled_version {
        return Ok(program);
    }

    fs::create_dir_all(dir)?;
    // Copy first and rename later, so an interruption never leaves half a program
    let partial = dir.join("yt-dlp.new");
    copy(unit(&bundled.yt_dlp), &partial)?;
    replace(&partial, unit(&program))?;
    fs::write(dir.join(VERSION_FILE), bundled_version)?;
    Ok(program)
}

#[cfg(not(target_os = "macos"))]
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::copy(from, to).map(drop)
}

#[cfg(target_os = "macos")]
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    remove_folder(to)?;
    // Otherwise the copy keeps the "downloaded from the Internet" mark of the app, and macOS
    // could block it even though the user already allowed the app. --noqtn alone keeps it
    let output = Command::new("/usr/bin/ditto")
        .args(["--norsrc", "--noextattr", "--noqtn"])
        .args([from, to])
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

/// Puts `new` in the place of `target`.
fn replace(new: &Path, target: &Path) -> io::Result<()> {
    if !target.is_dir() {
        return fs::rename(new, target);
    }
    // A folder cannot be renamed over another, so the old one steps aside first
    let old = target.with_extension("old");
    remove_folder(&old)?;
    fs::rename(target, &old)?;
    if let Err(error) = fs::rename(new, target) {
        let _ = fs::rename(&old, target);
        return Err(error);
    }
    // If it stays behind, the next replacement deletes it
    let _ = remove_folder(&old);
    Ok(())
}

fn remove_folder(path: &Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Reads the record that `npm run binaries` leaves next to the programs.
fn bundled_version(yt_dlp: &Path) -> Option<String> {
    let record = fs::read(unit(yt_dlp).with_file_name("installed.json")).ok()?;
    let record: Value = serde_json::from_slice(&record).ok()?;
    Some(record["yt-dlp"]["version"].as_str()?.to_owned())
}

/// Starts yt-dlp once and forgets the result. The first time a program runs, macOS checks all
/// its files and that takes seconds, so it is better to spend them before the first search.
pub fn warm_up(tools: &Tools) {
    let _ = version(tools);
}

/// Updates yt-dlp to the latest version, checking the download.
pub fn update(tools: &Tools) -> Result<Update, Error> {
    let updated = replace_with_latest(tools)?;
    let version = version(tools)?;
    // Only a record to compare later. If it fails, the worst case is one extra copy
    let _ = fs::write(unit(&tools.yt_dlp).with_file_name(VERSION_FILE), &version);
    Ok(Update { version, updated })
}

/// yt-dlp knows how to update itself, except when it comes in a folder.
#[cfg(not(target_os = "macos"))]
fn replace_with_latest(tools: &Tools) -> Result<bool, Error> {
    let mut command = tools.bare_command();
    command.arg("-U");
    Ok(!output(command)?.contains("is up to date"))
}

/// Does the same as `yt-dlp -U`: the latest version from GitHub, checked against the
/// SHA-256 that its authors publish next to it.
#[cfg(target_os = "macos")]
fn replace_with_latest(tools: &Tools) -> Result<bool, Error> {
    const FILE: &str = "yt-dlp_macos.zip";
    const RELEASES: &str = "https://github.com/yt-dlp/yt-dlp/releases";

    // This address leads to the one of the latest version, which ends with its number
    let address = curl(&["--head", "--output", "/dev/null"], |command| {
        command.args(["--write-out", "%{url_effective}"]);
        command.arg(format!("{RELEASES}/latest"));
    })?;
    let latest = version_in(&address)
        .ok_or_else(|| Error::unexpected(format!("no version in {address}")))?;
    // If the current one is broken, replacing it is precisely what is needed
    if version(tools).is_ok_and(|current| current.as_str() >= latest) {
        return Ok(false);
    }

    let target = unit(&tools.yt_dlp);
    let temp = TempDir::new_in(target.parent().unwrap_or(target))?;
    let base = format!("{RELEASES}/download/{latest}");
    let sums = curl(&[], |command| {
        command.arg(format!("{base}/SHA2-256SUMS"));
    })?;
    let expected = checksum_of(FILE, &sums)
        .ok_or_else(|| Error::unexpected(format!("no checksum for {FILE}")))?;
    let zip = temp.path().join(FILE);
    curl(&["--output"], |command| {
        command.arg(&zip).arg(format!("{base}/{FILE}"));
    })?;
    let actual = sha256(&fs::read(&zip).map_err(Error::unexpected)?);
    if actual != expected {
        return Err(Error::unexpected(format!(
            "the checksum of {FILE} does not match: {actual}"
        )));
    }

    let new = Tools::in_dir(temp.path());
    let mut unzip = Command::new("/usr/bin/ditto");
    unzip.arg("-xk").arg(&zip).arg(unit(&new.yt_dlp));
    output(unzip)?;
    // The old one stays until the new one proves that it works
    version(&new)?;
    replace(unit(&new.yt_dlp), target).map_err(Error::unexpected)?;
    Ok(true)
}

/// The curl of macOS, only through HTTPS and without the settings of the user.
#[cfg(target_os = "macos")]
fn curl(options: &[&str], add: impl FnOnce(&mut Command)) -> Result<String, Error> {
    let mut command = Command::new("/usr/bin/curl");
    command
        .args(["--disable", "--proto", "=https", "--location", "--fail"])
        .args(["--silent", "--show-error", "--connect-timeout", "20"])
        // Gives up when it stops, not when the connection is only slow
        .args(["--speed-limit", "1", "--speed-time", "30"])
        .args(options);
    add(&mut command);
    output(command)
}

/// The version at the end of an address. It goes into other addresses, so it only
/// accepts numbers and dots.
#[cfg(target_os = "macos")]
fn version_in(address: &str) -> Option<&str> {
    let version = address.trim().rsplit('/').next()?;
    let valid = version.starts_with(|c: char| c.is_ascii_digit())
        && version.chars().all(|c| c.is_ascii_digit() || c == '.');
    valid.then_some(version)
}

/// Finds a file in a list with lines like `HASH  NAME`.
#[cfg(target_os = "macos")]
fn checksum_of<'a>(file: &str, sums: &'a str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        (name.trim() == file).then_some(hash)
    })
}

#[cfg(target_os = "macos")]
fn sha256(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn version(tools: &Tools) -> Result<String, Error> {
    let mut command = tools.bare_command();
    command.arg("--version");
    Ok(output(command)?.trim().to_owned())
}

/// Runs a program until it ends and returns what it wrote.
fn output(command: Command) -> Result<String, Error> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (mut out, mut errors) = (String::new(), String::new());
    let outcome = run(command, &CancelToken::default(), |line| {
        let (text, buffer) = match line {
            Line::Out(text) => (text, &mut out),
            Line::Err(text) => (text, &mut errors),
        };
        buffer.push_str(&text);
        buffer.push('\n');
    })
    .map_err(|error| Error::unexpected(format!("{program}: {error}")))?;
    match outcome {
        Outcome::Success => Ok(out),
        // Only yt-dlp marks its errors, and without the mark they would not be recognized
        _ if errors.contains("ERROR:") => Err(Error::from_stderr(&errors)),
        _ => Err(Error::from_stderr(&format!("ERROR: {}", errors.trim()))),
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
        let bundled = Tools::in_dir(&app);
        fs::create_dir_all(bundled.yt_dlp.parent().unwrap()).unwrap();
        let copy = Tools::in_dir(&data).yt_dlp;
        let bundle = |version: &str| {
            fs::write(&bundled.yt_dlp, version).unwrap();
            let record = format!(r#"{{"yt-dlp":{{"version":"{version}"}}}}"#);
            fs::write(app.join("installed.json"), record).unwrap();
        };
        let installed = || fs::read_to_string(install_yt_dlp(&bundled, &data).unwrap()).unwrap();

        bundle("2026.10.01");
        assert_eq!(installed(), "2026.10.01", "first start");

        // The user updated it, and the app still has the old one
        fs::write(&copy, "2026.11.05").unwrap();
        fs::write(data.join(VERSION_FILE), "2026.11.05").unwrap();
        assert_eq!(installed(), "2026.11.05", "keeps the update");

        bundle("2026.12.12");
        assert_eq!(installed(), "2026.12.12", "a newer app replaces it");

        fs::remove_file(&copy).unwrap();
        assert_eq!(installed(), "2026.12.12", "restores a deleted program");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn copies_the_whole_folder_without_the_download_mark() {
        let root = TempDir::new_in(&std::env::temp_dir()).unwrap();
        let bundled = Tools::in_dir(&root.path().join("app"));
        let library = unit(&bundled.yt_dlp).join("_internal/library");
        fs::create_dir_all(library.parent().unwrap()).unwrap();
        fs::write(&library, "x").unwrap();
        fs::write(&bundled.yt_dlp, "x").unwrap();
        let mark = |action: &[&str], file: &Path| {
            let mut command = Command::new("/usr/bin/xattr");
            command.args(action).arg(file);
            command.output().unwrap().status.success()
        };
        let quarantine = "com.apple.quarantine";
        let written = ["-w", quarantine, "0081;00000000;Safari;"];
        assert!(mark(&written, &bundled.yt_dlp));

        let copy = install_yt_dlp(&bundled, &root.path().join("data")).unwrap();
        assert!(unit(&copy).join("_internal/library").is_file());
        assert!(!mark(&["-p", quarantine], &copy));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn reads_the_version_and_its_checksum() {
        let page = "https://github.com/yt-dlp/yt-dlp/releases/tag/";
        assert_eq!(
            version_in(&format!("{page}2026.12.12\n")),
            Some("2026.12.12")
        );
        for bad in ["", "latest", "..", "2026.12.12?x=1"] {
            assert_eq!(version_in(&format!("{page}{bad}")), None, "{bad}");
        }

        let sums = "aa  yt-dlp_macos\nbb  yt-dlp_macos.zip\n";
        assert_eq!(checksum_of("yt-dlp_macos.zip", sums), Some("bb"));
        assert_eq!(checksum_of("yt-dlp.exe", sums), None);
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

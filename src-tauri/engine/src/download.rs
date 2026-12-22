use crate::process::{Line, Outcome, run};
use crate::{Analysis, CancelToken, Error, Tools, VideoId};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};
use std::{fs, process, thread};

// yt-dlp starts its lines with these, so they cannot be confused with other messages
const PROGRESS: &str = "TAPEWIND ";
const STEP: &str = "TAPEWIND_PP ";
const SAVED: &str = "TAPEWIND_FILE ";

/// What to save.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Choice {
    /// MP4 with one of the qualities of the analysis, like 1080
    Video(u32),
    Mp3,
    M4a,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "stage", rename_all = "camelCase")]
pub enum Progress {
    /// In bytes, adding video and audio together
    Downloading {
        downloaded: u64,
        total: Option<u64>,
    },
    Merging,
    Converting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    pub path: PathBuf,
    /// The file was already in the folder, so nothing was downloaded
    pub already_existed: bool,
}

/// Downloads what was chosen into `folder`. Blocks until it finishes, fails or is cancelled.
/// Partial files go to `temp`, which is deleted at the end in every case.
pub fn download(
    tools: &Tools,
    analysis: &Analysis,
    choice: Choice,
    folder: &Path,
    temp: TempDir,
    cancel: &CancelToken,
    mut on_progress: impl FnMut(Progress),
) -> Result<Saved, Error> {
    let plan = Plan::new(analysis, choice)?;
    let video = VideoId::new(&analysis.id)
        .ok_or_else(|| Error::unexpected(format!("invalid video ID: {}", analysis.id)))?;

    let mut command = tools.command();
    plan.add_options(&mut command, folder, &temp.0);
    command.args(["--", &video.watch_url()]);
    // yt-dlp unpacks itself in the temp folder of the system and only cleans up when it
    // ends normally. Here it goes away with the rest, even when cancelled.
    for name in ["TEMP", "TMP", "TMPDIR"] {
        command.env(name, &temp.0);
    }

    let mut tracker = Tracker::new(plan.download_size);
    let mut saved = None;
    let mut errors = String::new();
    let outcome = run(command, cancel, |line| match line {
        Line::Out(text) => {
            if let Some(update) = parse::<Update>(&text, PROGRESS) {
                on_progress(tracker.update(update));
            } else if let Some(path) = parse::<PathBuf>(&text, SAVED) {
                saved = Some(path);
            }
        }
        Line::Err(text) => {
            if let Some(step) = parse::<Step>(&text, STEP) {
                // yt-dlp also announces its steps when the file was already there
                if let Some(progress) = step.progress(choice).filter(|_| tracker.started) {
                    on_progress(progress);
                }
            } else {
                errors.push_str(&text);
                errors.push('\n');
            }
        }
    })
    .map_err(|error| Error::unexpected(format!("{}: {error}", tools.yt_dlp.display())))?;

    match (outcome, saved) {
        // Also when it was cancelled too late: the file is already in place
        (Outcome::Success | Outcome::Cancelled, Some(path)) => Ok(Saved {
            path,
            already_existed: !tracker.started,
        }),
        (Outcome::Cancelled, None) => Err(Error::Cancelled),
        (Outcome::Success, None) => Err(Error::unexpected(
            "yt-dlp did not say where it saved the file",
        )),
        (Outcome::Failure, _) => Err(Error::from_stderr(&errors)),
    }
}

fn parse<T: for<'a> Deserialize<'a>>(line: &str, prefix: &str) -> Option<T> {
    serde_json::from_str(line.strip_prefix(prefix)?).ok()
}

/// The yt-dlp options for a choice.
struct Plan {
    label: String,
    options: Vec<String>,
    /// What will be downloaded. For MP3 it is the original audio, not the final file.
    download_size: Option<u64>,
}

impl Plan {
    fn new(analysis: &Analysis, choice: Choice) -> Result<Self, Error> {
        // The exact formats go first, so the file matches the size that was shown.
        // The rest is a fallback in case YouTube stops offering them.
        let (label, download_size, options) = match choice {
            Choice::Video(quality) => {
                let option = analysis
                    .videos
                    .iter()
                    .find(|option| option.quality == quality)
                    .ok_or_else(|| Error::unexpected(format!("{quality}p is not available")))?;
                let codec = if quality <= crate::formats::MAX_H264_QUALITY {
                    "vcodec:h264,"
                } else {
                    ""
                };
                let options = vec![
                    "-f".to_owned(),
                    format!("{}/bv*+ba/b", option.formats),
                    "-S".to_owned(),
                    format!("res:{quality},{codec}channels:2,acodec:aac"),
                    "--merge-output-format".to_owned(),
                    "mp4".to_owned(),
                ];
                (format!("{quality}p"), option.size, options)
            }
            Choice::Mp3 | Choice::M4a => {
                let audio = analysis
                    .audio
                    .as_ref()
                    .ok_or_else(|| Error::unexpected("the video has no audio"))?;
                let (fallback, sort, format) = if choice == Choice::Mp3 {
                    ("ba/b", "channels:2", "mp3")
                } else {
                    ("ba[ext=m4a]/ba/b", "channels:2,acodec:aac", "m4a")
                };
                let mut options = vec![
                    "-f".to_owned(),
                    format!("{}/{fallback}", audio.format),
                    "-S".to_owned(),
                    sort.to_owned(),
                    "-x".to_owned(),
                    "--audio-format".to_owned(),
                    format.to_owned(),
                ];
                if choice == Choice::Mp3 {
                    options.extend(["--audio-quality".to_owned(), "192K".to_owned()]);
                }
                ("audio".to_owned(), audio.m4a_size, options)
            }
        };
        Ok(Self {
            label,
            options,
            download_size,
        })
    }

    fn add_options(&self, command: &mut Command, folder: &Path, temp: &Path) {
        let path_option = |kind: &str, path: &Path| {
            let mut option = OsString::from(kind);
            option.push(path);
            option
        };
        command
            .args(["--newline", "--progress", "--progress-delta", "0.2"])
            .args([
                "--progress-template",
                &format!("download:{PROGRESS}%(progress)j"),
            ])
            .args([
                "--progress-template",
                &format!("postprocess:{STEP}%(progress)j"),
            ])
            .args(["--print", &format!("after_move:{SAVED}%(filepath)j")])
            .arg("-P")
            .arg(path_option("home:", folder))
            .arg("-P")
            .arg(path_option("temp:", temp))
            .args(["-o", &format!("%(title).150B ({}).%(ext)s", self.label)])
            .args(&self.options);
    }
}

#[derive(Deserialize)]
struct Update {
    filename: String,
    downloaded_bytes: Option<f64>,
}

#[derive(Deserialize)]
struct Step {
    status: String,
    postprocessor: String,
}

impl Step {
    fn progress(&self, choice: Choice) -> Option<Progress> {
        match (self.status.as_str(), self.postprocessor.as_str()) {
            ("started", "Merger") => Some(Progress::Merging),
            // For M4A this step only repackages the audio, which is instant
            ("started", "ExtractAudio") if choice == Choice::Mp3 => Some(Progress::Converting),
            _ => None,
        }
    }
}

/// yt-dlp downloads video and audio one after the other, and counts each from zero.
/// This joins them into a single progress.
struct Tracker {
    expected: Option<u64>,
    finished_files: u64,
    file: String,
    current: u64,
    started: bool,
}

impl Tracker {
    fn new(expected: Option<u64>) -> Self {
        Self {
            expected,
            finished_files: 0,
            file: String::new(),
            current: 0,
            started: false,
        }
    }

    fn update(&mut self, update: Update) -> Progress {
        if update.filename != self.file {
            self.finished_files += self.current;
            self.current = 0;
            self.file = update.filename;
        }
        if let Some(bytes) = update.downloaded_bytes {
            self.current = bytes as u64;
        }
        self.started = true;
        let downloaded = self.finished_files + self.current;
        Progress::Downloading {
            downloaded,
            // The estimate can fall short, but progress must never go past 100 %
            total: self.expected.map(|total| total.max(downloaded)),
        }
    }
}

const TEMP_PREFIX: &str = ".tapewind-";

/// A new folder that is deleted with everything inside when it goes out of scope.
#[derive(Debug)]
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new_in(folder: &Path) -> Result<Self, Error> {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        // The clock of macOS is not precise enough to tell apart two folders made together
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = folder.join(format!("{TEMP_PREFIX}{}-{now}-{number}", process::id()));
        // Fails if it exists, so it can never delete a folder that was already there
        fs::create_dir(&path).map_err(|error| match error.kind() {
            ErrorKind::StorageFull => Error::NoSpace,
            _ => Error::CannotWrite,
        })?;
        Ok(Self(path))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Takes charge of a folder left by a run that ended suddenly, to delete it.
    /// Returns `None` if it does not look like one of ours.
    pub fn leftover(path: PathBuf) -> Option<Self> {
        let ours = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(TEMP_PREFIX));
        // symlink_metadata, so a link to another folder does not count as a folder
        let is_folder = fs::symlink_metadata(&path).is_ok_and(|data| data.is_dir());
        // Not then_some: it would create the value even when false, and dropping it deletes
        (ours && is_folder).then(|| Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // Windows, or an antivirus, can hold a file for a moment after its process ends
        for _ in 0..30 {
            match fs::remove_dir_all(&self.0) {
                Err(error) if error.kind() != ErrorKind::NotFound => {
                    thread::sleep(Duration::from_millis(100));
                }
                _ => return,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn analysis() -> Analysis {
        Analysis::from_json(include_bytes!("../tests/fixtures/big-buck-bunny.json")).unwrap()
    }

    fn options(choice: Choice) -> String {
        Plan::new(&analysis(), choice).unwrap().options.join(" ")
    }

    #[test]
    fn builds_the_options_for_each_choice() {
        assert_eq!(
            options(Choice::Video(1080)),
            "-f 299+140/bv*+ba/b -S res:1080,vcodec:h264,channels:2,acodec:aac --merge-output-format mp4"
        );
        assert_eq!(
            options(Choice::Video(2160)),
            "-f 401+140/bv*+ba/b -S res:2160,channels:2,acodec:aac --merge-output-format mp4"
        );
        assert_eq!(
            options(Choice::Mp3),
            "-f 140/ba/b -S channels:2 -x --audio-format mp3 --audio-quality 192K"
        );
        assert_eq!(
            options(Choice::M4a),
            "-f 140/ba[ext=m4a]/ba/b -S channels:2,acodec:aac -x --audio-format m4a"
        );
    }

    #[test]
    fn rejects_a_quality_the_video_does_not_have() {
        assert!(Plan::new(&analysis(), Choice::Video(4320)).is_err());
    }

    #[test]
    fn joins_video_and_audio_in_one_progress() {
        let mut tracker = Tracker::new(Some(110));
        let mut seen = vec![];
        for (file, bytes) in [("v", 0), ("v", 60), ("v", 100), ("a", 5), ("a", 12)] {
            let line = format!(r#"TAPEWIND {{"filename":"{file}","downloaded_bytes":{bytes}}}"#);
            let Progress::Downloading { downloaded, total } =
                tracker.update(parse(&line, PROGRESS).unwrap())
            else {
                unreachable!()
            };
            seen.push((downloaded, total.unwrap()));
        }
        assert_eq!(
            seen,
            [(0, 110), (60, 110), (100, 110), (105, 110), (112, 112)]
        );
    }

    #[test]
    fn deletes_leftovers_only_if_they_are_ours() {
        let parent = TempDir::new_in(&std::env::temp_dir()).unwrap();
        let ours = parent.0.join(".tapewind-1-2");
        let other = parent.0.join("Fotos");
        fs::create_dir_all(ours.join("inside")).unwrap();
        fs::create_dir(&other).unwrap();
        for path in [&ours, &other, &parent.0.join(".tapewind-missing")] {
            drop(TempDir::leftover(path.clone()));
        }
        assert!(!ours.exists());
        assert!(other.exists());
    }

    #[test]
    fn explains_when_the_folder_is_gone() {
        let missing = std::env::temp_dir().join("tapewind-does-not-exist");
        assert_eq!(TempDir::new_in(&missing).unwrap_err(), Error::CannotWrite);
    }

    #[test]
    fn temp_folder_deletes_only_itself() {
        let parent = TempDir::new_in(&std::env::temp_dir()).unwrap();
        fs::write(parent.0.join("mine.txt"), "keep").unwrap();
        let temp = TempDir::new_in(&parent.0).unwrap();
        fs::write(temp.0.join("video.part"), "x").unwrap();
        drop(temp);
        let left: Vec<_> = fs::read_dir(&parent.0)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, ["mine.txt"]);
    }
}

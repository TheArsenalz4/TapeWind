use crate::{Analysis, Error, VideoId};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Without this, Windows opens a black console window for each program.
#[cfg(windows)]
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Where the programs are.
#[derive(Debug, Clone)]
pub struct Tools {
    pub yt_dlp: PathBuf,
    pub deno: PathBuf,
    pub ffmpeg_dir: PathBuf,
}

impl Tools {
    /// The layout that `npm run binaries` creates.
    pub fn in_dir(dir: &Path) -> Self {
        // The single file for Mac unpacks itself every time it starts, and macOS checks it
        // again each time, which takes 10 seconds. In a folder that happens only once.
        let yt_dlp = if cfg!(target_os = "macos") {
            dir.join("yt-dlp").join("yt-dlp_macos")
        } else {
            dir.join(format!("yt-dlp{}", std::env::consts::EXE_SUFFIX))
        };
        Self {
            yt_dlp,
            deno: dir.join(format!("deno{}", std::env::consts::EXE_SUFFIX)),
            ffmpeg_dir: dir.join("ffmpeg"),
        }
    }

    /// yt-dlp with the options every run needs.
    pub(crate) fn command(&self) -> Command {
        let mut command = self.bare_command();
        command
            .args(["--no-playlist", "--windows-filenames"])
            .args(["--encoding", "utf-8"])
            .arg("--js-runtimes")
            .arg(format!("deno:{}", self.deno.display()))
            .arg("--ffmpeg-location")
            .arg(&self.ffmpeg_dir);
        command
    }

    /// yt-dlp with only what it needs to start and use the network.
    pub(crate) fn bare_command(&self) -> Command {
        let mut command = Command::new(&self.yt_dlp);
        command.arg("--ignore-config").stdin(Stdio::null());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(CREATE_NO_WINDOW);
            // Trust the certificates of Windows instead of the list inside yt-dlp. Some
            // antivirus programs inspect HTTPS with their own. Verification stays on.
            command.args(["--compat-options", "no-certifi"]);
        }
        command
    }
}

/// Gets the title and the available qualities of a video, without downloading it.
/// Blocks until yt-dlp finishes, so do not call it from the interface thread.
pub fn analyze(tools: &Tools, video: &VideoId) -> Result<Analysis, Error> {
    // output() reads stdout and stderr at the same time, so neither can fill up and block
    let output = tools
        .command()
        .args(["-J", "--", &video.watch_url()])
        .output()
        .map_err(|error| Error::unexpected(format!("{}: {error}", tools.yt_dlp.display())))?;

    if !output.status.success() {
        return Err(Error::from_stderr(&String::from_utf8_lossy(&output.stderr)));
    }
    Analysis::from_json(&output.stdout)
}

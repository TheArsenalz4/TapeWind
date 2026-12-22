//! The download engine: checks links, runs yt-dlp and reads its answers.
//! It does not depend on Tauri, so it can be tested without opening a window.

mod download;
mod error;
mod formats;
mod link;
mod process;
mod update;
mod ytdlp;

pub use download::{Choice, Progress, Saved, TempDir, download};
pub use error::Error;
pub use formats::{Analysis, AudioOption, VideoOption};
pub use link::VideoId;
pub use process::CancelToken;
pub use update::{Update, install_yt_dlp, update, warm_up};
pub use ytdlp::{Tools, analyze};

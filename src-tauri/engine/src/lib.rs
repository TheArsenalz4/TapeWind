//! The download engine: checks links, runs yt-dlp and reads its answers.
//! It does not depend on Tauri, so it can be tested without opening a window.

mod link;

pub use link::VideoId;

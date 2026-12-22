//! Try the engine from a terminal:
//! cargo run -p tapewind-engine --example analyze -- https://youtu.be/aqz-KE-bpKQ

use std::path::Path;
use tapewind_engine::{Error, Tools, VideoId, analyze};

fn main() -> Result<(), Error> {
    let link = std::env::args().nth(1).unwrap_or_default();
    let video = VideoId::from_link(&link).ok_or(Error::InvalidLink)?;
    let tools = Tools::in_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../binaries"));
    let info = analyze(&tools, &video)?;

    println!("{} ({} s)", info.title, info.duration.unwrap_or_default());
    for option in &info.videos {
        println!(
            "  {}p  {}  [{}]",
            option.quality,
            size(option.size),
            option.formats
        );
    }
    if let Some(audio) = &info.audio {
        println!("  MP3  {}  [{}]", size(audio.mp3_size), audio.format);
        println!("  M4A  {}  [{}]", size(audio.m4a_size), audio.format);
    }
    Ok(())
}

fn size(bytes: Option<u64>) -> String {
    bytes.map_or("?".into(), |b| format!("{:.1} MB", b as f64 / 1e6))
}

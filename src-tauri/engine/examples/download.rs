//! Try a download from a terminal. FOLDER must exist. The last value cancels after some seconds:
//! cargo run -p carrete-engine --example download -- LINK 1080|mp3|m4a FOLDER [SECONDS]

use carrete_engine::{CancelToken, Choice, Error, Progress, Tools, VideoId, analyze, download};
use std::path::Path;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [link, choice, folder, rest @ ..] = args.as_slice() else {
        eprintln!("LINK 1080|mp3|m4a FOLDER [SECONDS]");
        std::process::exit(2);
    };
    let choice = match choice.as_str() {
        "mp3" => Choice::Mp3,
        "m4a" => Choice::M4a,
        quality => Choice::Video(quality.parse().expect("a quality like 1080")),
    };
    let video = VideoId::from_link(link).ok_or(Error::InvalidLink)?;
    let tools = Tools::in_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../binaries"));
    let info = analyze(&tools, &video)?;

    let cancel = CancelToken::default();
    if let Some(seconds) = rest.first() {
        let seconds = seconds.parse().expect("a number of seconds");
        let cancel = cancel.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(seconds));
            println!("cancelling");
            cancel.cancel();
        });
    }

    let mut last = None;
    let saved = download(
        &tools,
        &info,
        choice,
        Path::new(folder),
        &cancel,
        |progress| {
            let text = match progress {
                Progress::Downloading {
                    downloaded,
                    total: Some(total),
                } => {
                    format!("{} %", downloaded * 10 / total.max(1) * 10)
                }
                other => format!("{other:?}"),
            };
            if last.as_ref() != Some(&text) {
                println!("{text}");
                last = Some(text);
            }
        },
    )?;
    println!(
        "{} (already existed: {})",
        saved.path.display(),
        saved.already_existed
    );
    Ok(())
}

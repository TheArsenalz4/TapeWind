//! What the interface can ask for. It never sends paths or yt-dlp options, only
//! a link and a choice, so it cannot run anything else.

use carrete_engine::{
    Analysis, CancelToken, Choice, Error, Progress, Saved, TempDir, Tools, VideoId,
};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use tauri::async_runtime::spawn_blocking;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

pub struct Engine {
    tools: Tools,
    session: Mutex<Session>,
}

#[derive(Default)]
struct Session {
    analysis: Option<Analysis>,
    /// Present only while something is downloading
    running: Option<CancelToken>,
    saved: Option<PathBuf>,
}

impl Engine {
    pub fn new(tools: Tools) -> Self {
        Self {
            tools,
            session: Mutex::default(),
        }
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn cancel(&self) {
        if let Some(token) = &self.session().running {
            token.cancel();
        }
    }

    /// Cancels and waits until the partial files are gone. For when the app closes.
    pub fn shut_down(&self) {
        self.cancel();
        let limit = Instant::now() + Duration::from_secs(5);
        while self.session().running.is_some() && Instant::now() < limit {
            thread::sleep(Duration::from_millis(50));
        }
    }
}

fn unexpected(detail: impl ToString) -> Error {
    Error::Unexpected {
        detail: detail.to_string(),
    }
}

#[tauri::command]
pub async fn analyze(link: String, engine: State<'_, Engine>) -> Result<Analysis, Error> {
    let video = VideoId::from_link(&link).ok_or(Error::InvalidLink)?;
    let tools = engine.tools.clone();
    let analysis = spawn_blocking(move || carrete_engine::analyze(&tools, &video))
        .await
        .map_err(unexpected)??;
    engine.session().analysis = Some(analysis.clone());
    Ok(analysis)
}

#[tauri::command]
pub async fn download(
    choice: Choice,
    on_progress: Channel<Progress>,
    app: AppHandle,
) -> Result<Saved, Error> {
    let folder = app.path().download_dir().map_err(unexpected)?;
    let temp = TempDir::new_in(&folder)?;
    let cancel = CancelToken::default();
    let analysis = {
        let engine = app.state::<Engine>();
        let mut session = engine.session();
        if session.running.is_some() {
            return Err(unexpected("another download is running"));
        }
        let analysis = session
            .analysis
            .clone()
            .ok_or_else(|| unexpected("no video was analyzed"))?;
        session.running = Some(cancel.clone());
        analysis
    };

    spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let result = carrete_engine::download(
            &engine.tools,
            &analysis,
            choice,
            &folder,
            temp,
            &cancel,
            // It only fails if the window is gone, and then nobody is looking
            |progress| drop(on_progress.send(progress)),
        );
        let mut session = engine.session();
        session.running = None;
        if let Ok(saved) = &result {
            session.saved = Some(saved.path.clone());
        }
        result
    })
    .await
    .map_err(unexpected)?
}

#[tauri::command]
pub fn cancel(engine: State<'_, Engine>) {
    engine.cancel();
}

/// Opens the folder of the last saved file, with the file selected.
#[tauri::command]
pub async fn open_folder(engine: State<'_, Engine>) -> Result<(), Error> {
    let path = engine.session().saved.clone();
    let path = path.ok_or_else(|| unexpected("nothing was saved yet"))?;
    tauri_plugin_opener::reveal_item_in_dir(path).map_err(unexpected)
}

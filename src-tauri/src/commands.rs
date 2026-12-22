//! What the interface can ask for. It never sends paths or yt-dlp options, only
//! a link and a choice, so it cannot run anything else.

use crate::settings::{Language, Settings, Theme};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use tapewind_engine::{
    Analysis, CancelToken, Choice, Error, Progress, Saved, TempDir, Tools, Update, VideoId,
};
use tauri::async_runtime::spawn_blocking;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

pub struct Engine {
    tools: Tools,
    settings_file: PathBuf,
    /// The Downloads folder of the system
    downloads: PathBuf,
    session: Mutex<Session>,
}

#[derive(Default)]
struct Session {
    settings: Settings,
    /// Where to save now. It can differ from the settings if that folder was missing
    /// at startup, for example in a disk that was not connected
    folder: PathBuf,
    analysis: Option<Analysis>,
    /// Present only while something is downloading
    running: Option<CancelToken>,
    updating: bool,
    saved: Option<PathBuf>,
}

/// Where files are saved, to show it.
#[derive(Serialize)]
pub struct Folder {
    /// `None` for Downloads, which the interface names in its own language
    name: Option<String>,
    path: PathBuf,
}

impl Engine {
    pub fn new(tools: Tools, settings_file: PathBuf, downloads: PathBuf) -> Self {
        let mut settings = Settings::load(&settings_file);
        if let Some(path) = settings.temp_folder.take() {
            // In the background, because it can hold gigabytes
            thread::spawn(move || drop(TempDir::leftover(path)));
            let _ = settings.save(&settings_file);
        }
        let folder = settings.folder.clone().filter(|path| path.is_dir());
        Self {
            tools,
            settings_file,
            session: Mutex::new(Session {
                settings,
                folder: folder.unwrap_or_else(|| downloads.clone()),
                ..Session::default()
            }),
            downloads,
        }
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the settings and saves them. If saving fails the app keeps working,
    /// it only forgets the change when it closes.
    fn change_settings(&self, session: &mut Session, change: impl FnOnce(&mut Settings)) {
        change(&mut session.settings);
        if let Err(error) = session.settings.save(&self.settings_file) {
            eprintln!("could not save the settings: {error}");
        }
    }

    fn folder(&self, session: &Session) -> Folder {
        let path = session.folder.clone();
        let name = (path != self.downloads).then(|| display_name(&path));
        Folder { name, path }
    }

    pub fn theme(&self) -> Theme {
        self.session().settings.theme
    }

    fn cancel(&self) {
        if let Some(token) = &self.session().running {
            token.cancel();
        }
    }

    fn is_busy(&self) -> bool {
        let session = self.session();
        session.running.is_some() || session.updating
    }

    /// Cancels and waits until the partial files are gone. For when the app closes.
    pub fn shut_down(&self) {
        self.cancel();
        let limit = Instant::now() + Duration::from_secs(5);
        while self.is_busy() && Instant::now() < limit {
            thread::sleep(Duration::from_millis(50));
        }
    }
}

/// The last part of the path, or all of it for a disk like `D:\`.
fn display_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy())
        .into_owned()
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
    let analysis = spawn_blocking(move || tapewind_engine::analyze(&tools, &video))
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
    let cancel = CancelToken::default();
    let (analysis, folder, temp) = {
        let engine = app.state::<Engine>();
        let mut session = engine.session();
        if session.running.is_some() || session.updating {
            return Err(unexpected("the engine is busy"));
        }
        let analysis = session
            .analysis
            .clone()
            .ok_or_else(|| unexpected("no video was analyzed"))?;
        let folder = session.folder.clone();
        let temp = TempDir::new_in(&folder)?;
        // Written down before downloading, to find it if the computer turns off
        engine.change_settings(&mut session, |settings| {
            settings.temp_folder = Some(temp.path().to_owned());
        });
        session.running = Some(cancel.clone());
        (analysis, folder, temp)
    };

    spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let result = tapewind_engine::download(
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
        engine.change_settings(&mut session, |settings| {
            // If something held it, the next start tries again
            settings.temp_folder.take_if(|path| !path.exists());
        });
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

#[tauri::command]
pub fn current_folder(engine: State<'_, Engine>) -> Folder {
    engine.folder(&engine.session())
}

/// Changes the title bar and what the interface sees as the theme of the system,
/// so its colors only need to follow `prefers-color-scheme`.
pub fn apply_theme(app: &AppHandle, theme: Theme) {
    app.set_theme(match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    });
}

#[tauri::command]
pub fn current_theme(engine: State<'_, Engine>) -> Theme {
    engine.theme()
}

#[tauri::command]
pub fn set_theme(theme: Theme, app: AppHandle, engine: State<'_, Engine>) {
    apply_theme(&app, theme);
    let mut session = engine.session();
    engine.change_settings(&mut session, |settings| settings.theme = theme);
}

#[tauri::command]
pub fn current_language(engine: State<'_, Engine>) -> Option<Language> {
    engine.session().settings.language
}

#[tauri::command]
pub fn set_language(language: Language, engine: State<'_, Engine>) {
    let mut session = engine.session();
    engine.change_settings(&mut session, |settings| settings.language = Some(language));
}

/// Shows the folder dialog of the system. Closing it without choosing changes nothing.
#[tauri::command]
pub async fn choose_folder(
    title: String,
    app: AppHandle,
    window: WebviewWindow,
) -> Result<Folder, Error> {
    spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let current = engine.session().folder.clone();
        let chosen = app
            .dialog()
            .file()
            .set_parent(&window)
            .set_title(title)
            .set_directory(current)
            .blocking_pick_folder();
        let mut session = engine.session();
        if let Some(path) = chosen {
            let path = path.into_path().map_err(unexpected)?;
            session.folder.clone_from(&path);
            engine.change_settings(&mut session, |settings| settings.folder = Some(path));
        }
        Ok(engine.folder(&session))
    })
    .await
    .map_err(unexpected)?
}

#[tauri::command]
pub async fn update_engine(app: AppHandle) -> Result<Update, Error> {
    {
        let engine = app.state::<Engine>();
        let mut session = engine.session();
        if session.running.is_some() || session.updating {
            return Err(unexpected("the engine is busy"));
        }
        session.updating = true;
    }
    spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let result = tapewind_engine::update(&engine.tools);
        engine.session().updating = false;
        result
    })
    .await
    .map_err(unexpected)?
}

/// Opens the folder of the last saved file, with the file selected.
#[tauri::command]
pub async fn open_folder(engine: State<'_, Engine>) -> Result<(), Error> {
    let path = engine.session().saved.clone();
    let path = path.ok_or_else(|| unexpected("nothing was saved yet"))?;
    tauri_plugin_opener::reveal_item_in_dir(path).map_err(unexpected)
}

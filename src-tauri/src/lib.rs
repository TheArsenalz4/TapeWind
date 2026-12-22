mod commands;
mod settings;

use commands::Engine;
use std::path::Path;
use std::thread;
use tapewind_engine::{Tools, install_yt_dlp, warm_up};
use tauri::{Manager, RunEvent};

pub fn run() {
    tauri::Builder::default()
        // Two copies of the app would delete each other's partial files. It must go first
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // In development the programs are where `npm run binaries` leaves them
            let bundled = if cfg!(debug_assertions) {
                Path::new(env!("CARGO_MANIFEST_DIR")).join("binaries")
            } else {
                app.path().resource_dir()?.join("binaries")
            };
            let data = app.path().app_local_data_dir()?;
            let mut tools = Tools::in_dir(&bundled);
            match install_yt_dlp(&tools, &data.join("engine")) {
                Ok(copy) => tools.yt_dlp = copy,
                // The bundled one also works, it just cannot be updated
                Err(error) => eprintln!("could not copy yt-dlp: {error}"),
            }
            if cfg!(target_os = "macos") {
                let tools = tools.clone();
                thread::spawn(move || warm_up(&tools));
            }
            let engine = Engine::new(
                tools,
                data.join("settings.json"),
                app.path().download_dir()?,
            );
            commands::apply_theme(app.handle(), engine.theme());
            app.manage(engine);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::analyze,
            commands::download,
            commands::cancel,
            commands::current_folder,
            commands::choose_folder,
            commands::current_theme,
            commands::set_theme,
            commands::current_language,
            commands::set_language,
            commands::update_engine,
            commands::open_folder,
        ])
        .build(tauri::generate_context!())
        .expect("error while starting Tapewind")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Engine>().shut_down();
            }
        });
}

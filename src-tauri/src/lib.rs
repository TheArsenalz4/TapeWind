mod commands;

use carrete_engine::Tools;
use commands::Engine;
use std::path::Path;
use tauri::{Manager, RunEvent};

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // In development the programs are where `npm run binaries` leaves them
            let dir = if cfg!(debug_assertions) {
                Path::new(env!("CARGO_MANIFEST_DIR")).join("binaries")
            } else {
                app.path().resource_dir()?.join("binaries")
            };
            app.manage(Engine::new(Tools::in_dir(&dir)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::analyze,
            commands::download,
            commands::cancel,
            commands::open_folder,
        ])
        .build(tauri::generate_context!())
        .expect("error while starting Carrete")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Engine>().shut_down();
            }
        });
}

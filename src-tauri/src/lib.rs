use state::AppState;
use std::sync::RwLock;
use tauri::{App, Manager};

use crate::collection::CollectionManager;

mod commands;
mod common;
mod state;

mod collection;

fn app_setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    app.manage(AppState {
        active_collection: RwLock::new(None),
        collection_manager: CollectionManager {},
    });

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(app_setup)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::pick_collection,
            commands::import_images,
            commands::get_active_collection_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

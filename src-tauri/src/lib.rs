use rusqlite::Connection;
use state::AppState;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use tauri::{App, Manager, State};

mod state;

#[tauri::command]
async fn db_init(state: State<'_, AppState>, db_path: &str) -> Result<String, ()> {
    println!("Opener");
    let db_dir = Path::new(db_path).join(".imager");

    fs::create_dir_all(&db_dir).expect("Failed to create directory");

    let db_path = db_dir.join("data.db");

    let conn = Connection::open(&db_path).expect("Couldn't open database");

    let mut sql = state.sql.lock().expect("Couldn't grap mutex");

    *sql = Some(conn);

    Ok(db_path.to_string_lossy().to_string())
}

#[tauri::command]
async fn db_close(state: State<'_, AppState>) -> Result<String, ()> {
    let mut sql = state.sql.lock().expect("Couldn't get a lock");

    if let Some(conn) = sql.take() {
        conn.close().expect("Couldn't close the db");
    }

    Ok(String::from("Ok!"))
}

fn app_setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    app.manage(AppState {
        sql: Mutex::new(None),
    });

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(app_setup)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![db_init, db_close])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

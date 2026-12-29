use rusqlite::{Connection, params};
use serde::Serialize;
use state::AppState;
use std::fs::{self, metadata};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use tauri::{App, Manager, State};

mod state;

#[derive(Debug, Serialize)]
struct ImagerAppError {
    cause: String,
}

#[derive(Debug)]
struct Collection {
    path: PathBuf,
    db_connection: Mutex<Connection>,
}

#[derive(Debug)]
struct CollectionManager {}

const IMAGER_CACHE_DIR: &str = ".imager";
const DB_NAME: &str = "imager.db";

impl CollectionManager {
    pub fn collection_exists(&self, path: &Path) -> bool {
        path.join(IMAGER_CACHE_DIR).exists()
    }

    pub fn create_collection(&self, path: &Path) -> Result<Collection, ImagerAppError> {
        println!("CREATE COLLECTION");
        let cache_path = path.join(IMAGER_CACHE_DIR);

        fs::create_dir_all(&cache_path).map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

        let db_path = cache_path.join(DB_NAME);
        let sqlite_connection = Connection::open(db_path).map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

        sqlite_connection
            .execute(
                "CREATE TABLE files (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                filename TEXT NOT NULL,
                filesize INTEGER NOT NULL
            )",
                [],
            )
            .map_err(|err| ImagerAppError {
                cause: err.to_string(),
            })?;

        Ok(Collection {
            path: path.to_path_buf(),
            db_connection: Mutex::new(sqlite_connection),
        })
    }

    pub fn open_collection(&self, path: &Path) -> Result<Collection, ImagerAppError> {
        println!("OPEN COLLECTION");
        let db_path = path.join(IMAGER_CACHE_DIR).join(DB_NAME);

        let sqlite_connection = Connection::open(db_path).map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

        let table: String = sqlite_connection
            .query_row(
                "SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name",
                [],
                |row| row.get(0),
            )
            .map_err(|err| ImagerAppError {
                cause: err.to_string(),
            })?;

        println!("Table: {}", table);

        Ok(Collection {
            path: path.to_path_buf(),
            db_connection: Mutex::new(sqlite_connection),
        })
    }
}

#[tauri::command]
async fn pick_collection(state: State<'_, AppState>, path: &str) -> Result<(), ImagerAppError> {
    let path = Path::new(path);

    let active_collection = if state.collection_manager.collection_exists(path) {
        state.collection_manager.open_collection(path)?
    } else {
        state.collection_manager.create_collection(path)?
    };

    let mut state_collection = state
        .active_collection
        .write()
        .map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

    *state_collection = Some(Arc::new(active_collection));
    drop(state_collection);

    Ok(())
}

#[tauri::command]
async fn import_images(state: State<'_, AppState>, paths: Vec<&str>) -> Result<(), ImagerAppError> {
    let active_collection = state
        .active_collection
        .write()
        .map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

    if let Some(col) = active_collection.clone() {
        let db_conn = col.db_connection.lock().map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

        let mut stmt = db_conn
            .prepare("INSERT INTO files (filename, filesize) VALUES (?1, ?2)")
            .map_err(|err| ImagerAppError {
                cause: err.to_string(),
            })?;

        for p in paths {
            let mtd = metadata(p).map_err(|err| ImagerAppError {
                cause: err.to_string(),
            })?;
            let filetype = mtd.file_type();

            if filetype.is_file() {
                println!("Metadata {p}: {}B", mtd.size());
            }

            let result = stmt
                .execute(params![p, mtd.size().cast_signed()])
                .map_err(|err| ImagerAppError {
                    cause: err.to_string(),
                })?;

            println!("Result: {result}");
        }
    }

    Ok(())
}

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
        .invoke_handler(tauri::generate_handler![pick_collection, import_images])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

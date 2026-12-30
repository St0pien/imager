use std::{fs, path::Path, sync::Arc};

use rusqlite::params;
use tauri::State;

use crate::{
    collection::{CollectionManager, sqlite::SqliteCollectionManager},
    common::ImagerAppError,
    state::AppState,
};

pub type ActiveManager = SqliteCollectionManager;

#[tauri::command]
pub async fn pick_collection(
    state: State<'_, AppState<ActiveManager>>,
    path: &str,
) -> Result<Option<String>, ImagerAppError> {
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

    Ok(path.to_str().map(String::from))
}

#[tauri::command]
pub async fn import_images(
    state: State<'_, AppState<ActiveManager>>,
    paths: Vec<&str>,
) -> Result<(), ImagerAppError> {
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
            let mtd = fs::metadata(p).map_err(|err| ImagerAppError {
                cause: err.to_string(),
            })?;
            let filetype = mtd.file_type();

            if filetype.is_file() {
                println!("Metadata {p}: {}B", mtd.len());
            }

            let result = stmt
                .execute(params![p, mtd.len().cast_signed()])
                .map_err(|err| ImagerAppError {
                    cause: err.to_string(),
                })?;

            println!("Result: {result}");
        }
    }

    Ok(())
}

#[tauri::command]
pub async fn get_active_collection_path(
    state: State<'_, AppState<ActiveManager>>,
) -> Result<Option<String>, ImagerAppError> {
    let col = state
        .active_collection
        .read()
        .map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

    let result = col
        .clone()
        .map(|active| {
            active
                .path
                .to_str()
                .map(String::from)
                .ok_or(ImagerAppError {
                    cause: "Couldn't grab the active path".to_string(),
                })
        })
        .transpose()?;

    Ok(result)
}

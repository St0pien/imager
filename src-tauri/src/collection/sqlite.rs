use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use rusqlite::Connection;

use crate::{
    collection::{Collection, CollectionManager},
    common::{DB_NAME, IMAGER_CACHE_DIR, ImagerAppError},
};

#[derive(Debug)]
pub struct SqliteCollection {
    pub path: PathBuf,
    pub db_connection: Mutex<Connection>,
}

impl Collection for SqliteCollection {}

#[derive(Debug)]
pub struct SqliteCollectionManager {}

impl CollectionManager for SqliteCollectionManager {
    type Collection = SqliteCollection;

    fn collection_exists(&self, path: &Path) -> bool {
        path.join(IMAGER_CACHE_DIR).exists()
    }

    fn create_collection(&self, path: &Path) -> Result<SqliteCollection, ImagerAppError> {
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

        Ok(SqliteCollection {
            path: path.to_path_buf(),
            db_connection: Mutex::new(sqlite_connection),
        })
    }

    fn open_collection(&self, path: &Path) -> Result<SqliteCollection, ImagerAppError> {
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

        Ok(SqliteCollection {
            path: path.to_path_buf(),
            db_connection: Mutex::new(sqlite_connection),
        })
    }
}

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use rusqlite::{Connection, params};

use crate::{
    collection::{Collection, CollectionManager},
    common::{DB_NAME, IMAGER_CACHE_DIR, ImagerAppError},
};

#[derive(Debug)]
pub struct SqliteCollection {
    pub path: PathBuf,
    pub db_connection: Mutex<Connection>,
}

impl Collection for SqliteCollection {
    fn import_images(&self, paths: Vec<&str>) -> Result<(), ImagerAppError> {
        let db_conn = self.db_connection.lock().map_err(|err| ImagerAppError {
            cause: err.to_string(),
        })?;

        let mut stmt = db_conn
            .prepare("INSERT INTO files (filename, type, filesize) VALUES (?1, ?2, ?3)")
            .map_err(|err| ImagerAppError {
                cause: err.to_string(),
            })?;

        for p in paths {
            let meta = fs::metadata(p).map_err(|err| ImagerAppError {
                cause: err.to_string(),
            })?;

            if meta.is_file() {
                let kind = infer::get_from_path(Path::new(p))
                    .map_err(|err| ImagerAppError {
                        cause: err.to_string(),
                    })?
                    .ok_or(ImagerAppError {
                        cause: String::from("Unkown filetype"),
                    })?;

                if kind.matcher_type() == infer::MatcherType::Image {
                    let result = stmt
                        .execute(params![p, kind.mime_type(), meta.len().cast_signed()])
                        .map_err(|err| ImagerAppError {
                            cause: err.to_string(),
                        })?;

                    println!("Result: {result}");
                }
            }
        }

        Ok(())
    }
}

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
            .execute_batch(
                "
                CREATE TABLE files (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    filename TEXT NOT NULL,
                    type TEXT NOT NULL,
                    filesize INTEGER NOT NULL
                );

                CREATE TABLE tags (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL UNIQUE
                );

                CREATE TABLE filetag (
                    file_id INTEGER NOT NULL,
                    tag_id INTEGER NOT NULL,

                    PRIMARY KEY (file_id, tag_id),

                    FOREIGN KEY (file_id) REFERENCES files(id) ON DELETE CASCADE,
                    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
                );
            ",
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

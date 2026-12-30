use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ImagerAppError {
    pub cause: String,
}

pub const IMAGER_CACHE_DIR: &str = ".imager";
pub const DB_NAME: &str = "imager.db";
